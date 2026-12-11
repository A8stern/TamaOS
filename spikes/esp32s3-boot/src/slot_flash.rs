use esp_bootloader_esp_idf::partitions::{PARTITION_TABLE_MAX_LEN, read_partition_table};
use esp_storage::FlashStorage;
use tama_ui::{Game, SAVE_LEN, SLOT_COUNT, SlotStatus};

use crate::save_record::{self, BODY, COMMITTED, Record, SIZE, SectorScan, Snapshot};

const LEGACY_BASE: u32 = 0xfb0000;
const SECTOR: u32 = FlashStorage::SECTOR_SIZE;
const PARTITION_LEN: u32 = SECTOR * (2 * SLOT_COUNT) as u32;
const BASE: u32 = LEGACY_BASE + PARTITION_LEN;
const END: u32 = BASE + PARTITION_LEN;
const _: () = assert!(SECTOR as usize == save_record::SECTOR_BYTES);
const _: () = assert!(SAVE_LEN < save_record::PAYLOAD);

#[repr(align(4))]
struct Aligned<T>(T);

#[derive(Clone, Copy)]
struct Slot {
    status: SlotStatus,
    newest: Option<Record>,
    active_bank: Option<usize>,
    next_page: [usize; 2],
}

impl Slot {
    const UNAVAILABLE: Self = Self {
        status: SlotStatus::Unavailable,
        newest: None,
        active_bank: None,
        next_page: [0; 2],
    };

    fn recover(flash: &mut FlashStorage<'_>, slot: usize) -> Self {
        Self::scan(flash, slot).unwrap_or(Self::UNAVAILABLE)
    }

    fn scan(flash: &mut FlashStorage<'_>, slot: usize) -> Option<Self> {
        let current = scan_slot(flash, BASE, slot, save_record::decode)?;
        let save_record::RecoveredSlot {
            newest,
            active_bank,
            next_page,
            erased,
        } = save_record::recover_slot(current, || {
            scan_slot(flash, LEGACY_BASE, slot, save_record::decode_legacy)
        })?;
        Some(Self {
            newest,
            active_bank,
            status: Self::record_status(newest, erased),
            next_page,
        })
    }

    fn record_status(newest: Option<Record>, erased: bool) -> SlotStatus {
        match newest {
            Some(Record {
                snapshot: Some(snapshot),
                ..
            }) if Game::restore(snapshot.bytes()).is_some() => SlotStatus::Ready,
            Some(Record {
                snapshot: Some(snapshot),
                ..
            }) if Game::unsupported_save_version(snapshot.bytes()) => SlotStatus::Unsupported,
            Some(Record { snapshot: None, .. }) => SlotStatus::Empty,
            None if erased => SlotStatus::Empty,
            _ => SlotStatus::Corrupt,
        }
    }

    fn sequence(self) -> u32 {
        self.newest.map_or(0, |record| record.sequence)
    }
}

const fn address(base: u32, slot: usize, copy: usize) -> u32 {
    base + (slot as u32 * 2 + copy as u32) * SECTOR
}

fn scan_slot<const N: usize>(
    flash: &mut FlashStorage<'_>,
    base: u32,
    slot: usize,
    decode: fn(&[u8; N], u8) -> Option<Record>,
) -> Option<[SectorScan; 2]> {
    Some([
        scan_sector(flash, address(base, slot, 0), slot as u8, decode)?,
        scan_sector(flash, address(base, slot, 1), slot as u8, decode)?,
    ])
}

fn scan_sector<const N: usize>(
    flash: &mut FlashStorage<'_>,
    base: u32,
    slot: u8,
    decode: fn(&[u8; N], u8) -> Option<Record>,
) -> Option<SectorScan> {
    const BATCH: usize = 8;
    let mut buffer = Aligned([[0; N]; BATCH]);
    let pages = SECTOR as usize / N;
    let mut scan = SectorScan::default();
    for start in (0..pages).step_by(BATCH) {
        let records = &mut buffer.0[..(pages - start).min(BATCH)];
        flash
            .read_nor(base + (start * N) as u32, records.as_flattened_mut())
            .ok()?;
        for (index, record) in records.iter().enumerate() {
            scan.observe(start + index, record, slot, decode);
        }
    }
    Some(scan)
}

pub struct Store<'d> {
    pub(crate) flash: FlashStorage<'d>,
    pub(crate) album_available: bool,
    slots: [Slot; SLOT_COUNT],
}

impl<'d> Store<'d> {
    pub fn new(mut flash: FlashStorage<'d>) -> Option<Self> {
        let mut buffer = Aligned([0; PARTITION_TABLE_MAX_LEN]);
        let table = read_partition_table(&mut flash, &mut buffer.0).ok()?;
        let mut legacy_matches = 0;
        let mut current_matches = 0;
        for entry in table.iter() {
            let save_partition = entry.raw_type() == 1
                && entry.raw_subtype() == 0x06
                && entry.len() == PARTITION_LEN
                && entry.flags() == 0;
            if save_partition
                && entry.offset() == LEGACY_BASE
                && entry.label().starts_with(b"tama_saves\0")
            {
                legacy_matches += 1;
            } else if save_partition
                && entry.offset() == BASE
                && entry.label().starts_with(b"tama_saves_v2\0")
            {
                current_matches += 1;
            } else if entry.offset() < END
                && LEGACY_BASE < entry.offset().checked_add(entry.len())?
            {
                return None;
            }
        }
        if legacy_matches != 1
            || current_matches != 1
            || flash.capacity() < END as usize
            || esp_storage::flash_encryption()
        {
            return None;
        }
        let album_available = crate::album_flash::has_partition(&table);
        let slots = core::array::from_fn(|slot| Slot::recover(&mut flash, slot));
        Some(Self {
            flash,
            slots,
            album_available,
        })
    }

    pub fn statuses(&self) -> [SlotStatus; SLOT_COUNT] {
        self.slots.map(|slot| slot.status)
    }

    pub fn preferred(&self) -> usize {
        save_record::preferred_slot(self.slots.iter().map(|slot| {
            (slot.status == SlotStatus::Ready)
                .then(|| (slot.active_bank.is_some(), slot.sequence()))
        }))
    }

    pub fn snapshot(&self, slot: usize) -> Option<&[u8]> {
        let slot = self.slots.get(slot)?;
        if slot.status == SlotStatus::Ready {
            Some(slot.newest.as_ref()?.snapshot.as_ref()?.bytes())
        } else {
            None
        }
    }

    pub fn generation(&self, slot: usize) -> Option<u8> {
        let slot = self.slots.get(slot)?;
        (slot.status == SlotStatus::Ready).then_some(slot.newest?.generation)
    }

    pub fn assign_generation(
        &mut self,
        slot: usize,
        snapshot: &[u8; SAVE_LEN],
        generation: u8,
    ) -> Result<(), &'static str> {
        if self.generation(slot) != Some(0) || generation == 0 {
            return Err("invalid album generation");
        }
        self.commit_record(slot, Some(snapshot), generation)
    }

    pub fn commit(
        &mut self,
        slot: usize,
        snapshot: Option<[u8; SAVE_LEN]>,
        replace: bool,
    ) -> Result<(), &'static str> {
        let generation = if replace || snapshot.is_none() {
            0
        } else {
            self.generation(slot).unwrap_or(0)
        };
        self.commit_record(slot, snapshot.as_ref(), generation)
    }

    fn commit_record(
        &mut self,
        slot: usize,
        snapshot: Option<&[u8; SAVE_LEN]>,
        generation: u8,
    ) -> Result<(), &'static str> {
        let state = *self.slots.get(slot).ok_or("invalid slot")?;
        if state.status == SlotStatus::Unavailable {
            return Err("slot unavailable");
        }
        let sequence = self
            .slots
            .iter()
            .filter(|slot| slot.active_bank.is_some())
            .map(|slot| slot.sequence())
            .max()
            .unwrap_or(0)
            .checked_add(1)
            .ok_or("save sequence exhausted")?;
        let snapshot = match snapshot {
            Some(bytes) => Some(Snapshot::new(bytes).ok_or("invalid snapshot length")?),
            None => None,
        };
        let record = Record {
            sequence,
            snapshot,
            generation,
        };
        let (bank, index, full) = save_record::write_plan(state.active_bank, state.next_page);
        let base = address(BASE, slot, bank);
        let offset = base + (index * SIZE) as u32;
        let result = self.write_record(base, offset, full, record, slot as u8);
        if result.is_ok() {
            let state = &mut self.slots[slot];
            state.next_page[bank] = index + 1;
            state.newest = Some(record);
            state.active_bank = Some(bank);
            state.status = Slot::record_status(state.newest, false);
            return Ok(());
        }
        self.slots[slot] = Slot::recover(&mut self.flash, slot);
        if self.slots[slot].active_bank == Some(bank) && self.slots[slot].newest == Some(record) {
            return Ok(());
        }
        result
    }

    fn write_record(
        &mut self,
        base: u32,
        offset: u32,
        erase: bool,
        record: Record,
        slot: u8,
    ) -> Result<(), &'static str> {
        let page = Aligned(save_record::encode(record, slot));
        if erase {
            self.flash
                .erase(base, base + SECTOR)
                .map_err(|_| "erase failed")?;
        }
        self.flash
            .write_nor(offset, &page.0[..BODY])
            .map_err(|_| "body write failed")?;
        let mut readback = Aligned([0; SIZE]);
        self.flash
            .read_nor(offset, &mut readback.0)
            .map_err(|_| "body read failed")?;
        if readback.0 != page.0 {
            return Err("body verification failed");
        }
        let marker = Aligned(COMMITTED);
        self.flash
            .write_nor(offset + BODY as u32, &marker.0)
            .map_err(|_| "commit write failed")?;
        self.flash
            .read_nor(offset, &mut readback.0)
            .map_err(|_| "commit read failed")?;
        if save_record::decode(&readback.0, slot) != Some(record) {
            return Err("commit verification failed");
        }
        Ok(())
    }
}
