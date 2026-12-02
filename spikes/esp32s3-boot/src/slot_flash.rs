use esp_bootloader_esp_idf::partitions::{PARTITION_TABLE_MAX_LEN, read_partition_table};
use esp_storage::FlashStorage;
use tama_ui::{Game, SAVE_LEN, SLOT_COUNT, SlotStatus};

use crate::save_record::{self, BODY, COMMITTED, PAGES_PER_SECTOR, Record, SIZE, SectorScan};

const BASE: u32 = 0xfb0000;
const SECTOR: u32 = FlashStorage::SECTOR_SIZE;
const _: () = assert!(SECTOR as usize == save_record::SECTOR_BYTES);
const END: u32 = BASE + SECTOR * (2 * SLOT_COUNT) as u32;
const _: () = assert!(SAVE_LEN == save_record::PAYLOAD);

#[repr(align(4))]
struct Aligned<const N: usize>([u8; N]);

#[derive(Clone, Copy)]
struct Slot {
    status: SlotStatus,
    newest: Option<(u32, Record)>,
    next_page: [usize; 2],
}

impl Slot {
    const UNAVAILABLE: Self = Self {
        status: SlotStatus::Unavailable,
        newest: None,
        next_page: [0; 2],
    };

    fn recover(flash: &mut FlashStorage<'_>, slot: usize) -> Self {
        let (Some(first), Some(second)) = (
            scan_sector(flash, address(slot, 0), slot as u8),
            scan_sector(flash, address(slot, 1), slot as u8),
        ) else {
            return Self::UNAVAILABLE;
        };
        let scans = [first, second];
        let newest = save_record::latest(&scans)
            .map(|(bank, index, record)| (address(slot, bank) + (index * SIZE) as u32, record));
        let next_page = scans.map(|scan| scan.next_page);
        let status = Self::record_status(newest, next_page == [0; 2]);
        Self {
            newest,
            status,
            next_page,
        }
    }

    fn record_status(newest: Option<(u32, Record)>, erased: bool) -> SlotStatus {
        match newest {
            Some((
                _,
                Record {
                    snapshot: Some(bytes),
                    ..
                },
            )) if Game::restore(&bytes).is_some() => SlotStatus::Ready,
            Some((
                _,
                Record {
                    snapshot: Some(bytes),
                    ..
                },
            )) if Game::unsupported_save_version(&bytes) => SlotStatus::Unsupported,
            Some((_, Record { snapshot: None, .. })) => SlotStatus::Empty,
            None if erased => SlotStatus::Empty,
            _ => SlotStatus::Corrupt,
        }
    }

    fn sequence(self) -> u32 {
        self.newest.map_or(0, |(_, record)| record.sequence)
    }
}

const fn address(slot: usize, copy: usize) -> u32 {
    BASE + (slot as u32 * 2 + copy as u32) * SECTOR
}

fn scan_sector(flash: &mut FlashStorage<'_>, base: u32, slot: u8) -> Option<SectorScan> {
    const BATCH: usize = 8;
    let mut buffer = Aligned([0; SIZE * BATCH]);
    let mut scan = SectorScan::default();
    for start in (0..PAGES_PER_SECTOR).step_by(BATCH) {
        let count = (PAGES_PER_SECTOR - start).min(BATCH);
        let bytes = &mut buffer.0[..count * SIZE];
        flash.read_nor(base + (start * SIZE) as u32, bytes).ok()?;
        for (index, record) in bytes.as_chunks::<SIZE>().0.iter().enumerate() {
            scan.observe(start + index, record, slot);
        }
    }
    Some(scan)
}

pub struct Store<'d> {
    flash: FlashStorage<'d>,
    slots: [Slot; SLOT_COUNT],
}

impl<'d> Store<'d> {
    pub fn new(mut flash: FlashStorage<'d>) -> Option<Self> {
        let mut buffer = Aligned([0; PARTITION_TABLE_MAX_LEN]);
        let table = read_partition_table(&mut flash, &mut buffer.0).ok()?;
        let mut matches = 0;
        for entry in table.iter() {
            if entry.label().starts_with(b"tama_saves\0")
                && entry.raw_type() == 1
                && entry.raw_subtype() == 0x06
                && entry.offset() == BASE
                && entry.len() == END - BASE
                && entry.flags() == 0
            {
                matches += 1;
            } else if entry.offset() < END && BASE < entry.offset().checked_add(entry.len())? {
                return None;
            }
        }
        if matches != 1 || flash.capacity() < END as usize || esp_storage::flash_encryption() {
            return None;
        }
        let slots = core::array::from_fn(|slot| Slot::recover(&mut flash, slot));
        Some(Self { flash, slots })
    }

    pub fn statuses(&self) -> [SlotStatus; SLOT_COUNT] {
        self.slots.map(|slot| slot.status)
    }

    pub fn preferred(&self) -> usize {
        self.slots
            .iter()
            .enumerate()
            .filter(|(_, slot)| slot.status == SlotStatus::Ready)
            .max_by_key(|(_, slot)| slot.sequence())
            .map_or(0, |(index, _)| index)
    }

    pub fn snapshot(&self, slot: usize) -> Option<[u8; SAVE_LEN]> {
        let slot = self.slots.get(slot)?;
        if slot.status == SlotStatus::Ready {
            slot.newest.and_then(|(_, record)| record.snapshot)
        } else {
            None
        }
    }

    pub fn commit(
        &mut self,
        slot: usize,
        snapshot: Option<[u8; SAVE_LEN]>,
    ) -> Result<(), &'static str> {
        let state = *self.slots.get(slot).ok_or("invalid slot")?;
        if state.status == SlotStatus::Unavailable {
            return Err("slot unavailable");
        }
        let sequence = self
            .slots
            .iter()
            .map(|slot| slot.sequence())
            .max()
            .unwrap_or(0)
            .checked_add(1)
            .ok_or("save sequence exhausted")?;
        let record = Record { sequence, snapshot };
        let active = state
            .newest
            .map(|(offset, _)| usize::from(offset >= address(slot, 1)));
        let (bank, index, full) = save_record::write_plan(active, state.next_page);
        let base = address(slot, bank);
        let offset = base + (index * SIZE) as u32;
        let result = self.write_record(base, offset, full, record, slot as u8);
        if result.is_ok() {
            let state = &mut self.slots[slot];
            state.next_page[bank] = index + 1;
            state.newest = Some((offset, record));
            state.status = Slot::record_status(state.newest, false);
            return Ok(());
        }
        self.slots[slot] = Slot::recover(&mut self.flash, slot);
        if self.slots[slot].newest == Some((offset, record)) {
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
