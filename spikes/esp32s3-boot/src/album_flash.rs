use core::cmp::Reverse;
use esp_bootloader_esp_idf::partitions::PartitionTable;
use esp_storage::FlashStorage;
use tama_ui::{ALBUM_CAPACITY, HEIGHT, Region, SAVE_LEN, SLOT_COUNT, VisualFrame, WIDTH};

use crate::{
    panel::{BUFFER_BYTES, BUFFER_ROWS, Panel},
    photo_record::{
        BODY, COMMITTED, HASH_SEED, Header, PIXELS, SIZE, hash_extend, next_generation,
    },
    slot_flash::Store,
};

const BASE: u32 = 0xe30000;
const END: u32 = 0xfb0000;
const SECTOR: u32 = FlashStorage::SECTOR_SIZE;
const RECORD: u32 = 152 * 1024;
const CAPACITY: usize = ALBUM_CAPACITY as usize;
const ROW_BYTES: usize = WIDTH as usize * 2;
const _: () = assert!(PIXELS == ROW_BYTES * HEIGHT as usize);
const _: () = assert!(RECORD.is_multiple_of(SECTOR) && BASE.is_multiple_of(SECTOR));
const _: () = assert!(RECORD as usize >= SIZE + PIXELS);
const _: () = assert!(BASE + RECORD * (SLOT_COUNT * CAPACITY) as u32 <= END);

pub fn has_partition(table: &PartitionTable<'_>) -> bool {
    let mut matched = false;
    for entry in table.iter() {
        let Some(end) = entry.offset().checked_add(entry.len()) else {
            return false;
        };
        if entry.offset() >= END || end <= BASE {
            continue;
        }
        if matched
            || !entry.label().starts_with(b"tama_album\0")
            || entry.raw_type() != 1
            || entry.raw_subtype() != 0x06
            || entry.offset() != BASE
            || end != END
            || entry.flags() != 0
        {
            return false;
        }
        matched = true;
    }
    matched
}

#[repr(align(4))]
struct Aligned<const N: usize>([u8; N]);

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Entry {
    address: u32,
    header: Header,
}

impl Entry {
    pub fn read(
        self,
        store: &mut Store<'_>,
        offset: usize,
        bytes: &mut [u8],
    ) -> Result<(), &'static str> {
        if offset
            .checked_add(bytes.len())
            .is_none_or(|end| end > PIXELS)
        {
            return Err("invalid photo offset");
        }
        store
            .flash
            .read_nor(self.address + SIZE as u32 + offset as u32, bytes)
            .map_err(|_| "photo read failed")
    }
}

pub struct Index([Option<Entry>; CAPACITY]);

impl Index {
    pub fn empty() -> Self {
        Self([None; CAPACITY])
    }

    pub fn recover(
        store: &mut Store<'_>,
        slot: usize,
        scratch: &mut [u8; BUFFER_BYTES],
    ) -> Result<Self, &'static str> {
        if !store.album_available {
            return Err("photo partition unavailable");
        }
        let generation = u32::from(store.generation(slot).ok_or("save slot unavailable")?);
        let mut index = Self::empty();
        for (position, entry) in index.0.iter_mut().enumerate() {
            let address = address(slot, position);
            let mut raw = Aligned([0; SIZE]);
            store
                .flash
                .read_nor(address, &mut raw.0)
                .map_err(|_| "photo header read failed")?;
            if let Some(header) = Header::recover(&raw.0, generation) {
                let candidate = Entry { address, header };
                let mut hash = HASH_SEED;
                for offset in (0..PIXELS).step_by(BUFFER_BYTES) {
                    let bytes = &mut scratch[..(PIXELS - offset).min(BUFFER_BYTES)];
                    candidate.read(store, offset, bytes)?;
                    hash = hash_extend(hash, bytes);
                }
                if hash == header.pixels {
                    *entry = Some(candidate);
                }
            }
        }
        index
            .0
            .sort_unstable_by_key(|entry| Reverse(entry.map(|entry| entry.header.sequence)));
        Ok(index)
    }

    pub fn len(&self) -> u8 {
        self.0.iter().flatten().count() as u8
    }

    pub fn get(&self, index: usize) -> Option<Entry> {
        self.0.get(index).copied().flatten()
    }
}

const fn address(slot: usize, position: usize) -> u32 {
    BASE + RECORD * (slot * CAPACITY + position) as u32
}

enum Phase {
    Erase(u32),
    Write(u16),
    Commit,
}

pub struct Pending {
    entry: Entry,
    slot: usize,
    frame: VisualFrame,
    phase: Phase,
}

impl Pending {
    pub fn begin(
        store: &mut Store<'_>,
        slot: usize,
        frame: VisualFrame,
        snapshot: &[u8; SAVE_LEN],
        scratch: &mut [u8; BUFFER_BYTES],
    ) -> Result<Self, &'static str> {
        let index = Index::recover(store, slot, scratch)?;
        let position = (0..CAPACITY)
            .map(|position| address(slot, position))
            .find(|address| {
                index
                    .0
                    .iter()
                    .flatten()
                    .all(|entry| entry.address != *address)
            })
            .ok_or("photo album full")?;
        let sequence = index
            .get(0)
            .map_or(0, |entry| entry.header.sequence)
            .checked_add(1)
            .ok_or("photo sequence exhausted")?;
        let mut generation = store.generation(slot).ok_or("save slot unavailable")?;
        if generation == 0 {
            // At most three retired IDs occupy record positions in an empty slot.
            let mut retired = [None; CAPACITY];
            for (position, header) in retired.iter_mut().enumerate() {
                let mut raw = Aligned([0; SIZE]);
                store
                    .flash
                    .read_nor(address(slot, position), &mut raw.0)
                    .map_err(|_| "photo header read failed")?;
                *header = Header::recover(&raw.0, u32::from(raw.0[4]));
            }
            generation = next_generation(retired).ok_or("album generation unavailable")?;
            store.assign_generation(slot, snapshot, generation)?;
        }
        let generation = u32::from(generation);
        Ok(Self {
            entry: Entry {
                address: position,
                header: Header {
                    generation,
                    sequence,
                    pixels: HASH_SEED,
                },
            },
            slot,
            frame,
            phase: Phase::Erase(0),
        })
    }

    /// Erase or verify one stripe's write between gameplay iterations.
    pub fn step(
        &mut self,
        store: &mut Store<'_>,
        panel: &mut Panel<'_>,
    ) -> Result<bool, &'static str> {
        let entry = self.entry;
        if store.generation(self.slot).map(u32::from) != Some(entry.header.generation) {
            return Err("capture slot has been replaced");
        }
        match self.phase {
            Phase::Erase(offset) => {
                let start = entry.address + offset;
                store
                    .flash
                    .erase(start, start + SECTOR)
                    .map_err(|_| "photo erase failed")?;
                self.phase = if offset + SECTOR == RECORD {
                    Phase::Write(0)
                } else {
                    Phase::Erase(offset + SECTOR)
                };
            }
            Phase::Write(row) => {
                let rows = BUFFER_ROWS.min(HEIGHT - row);
                let region = Region::new(0, row, WIDTH, rows).ok_or("invalid photo stripe")?;
                let bytes = panel.encode_photo_stripe(&self.frame, region);
                let prefix = self.entry.header.pixels;
                let expected = hash_extend(prefix, bytes);
                let offset = usize::from(row) * ROW_BYTES;
                store
                    .flash
                    .write_nor(entry.address + SIZE as u32 + offset as u32, bytes)
                    .map_err(|_| "photo write failed")?;
                entry.read(store, offset, bytes)?;
                if hash_extend(prefix, bytes) != expected {
                    return Err("photo verification failed");
                }
                self.entry.header.pixels = expected;
                self.phase = if row + rows == HEIGHT {
                    Phase::Commit
                } else {
                    Phase::Write(row + rows)
                };
            }
            Phase::Commit => {
                let raw = Aligned(entry.header.uncommitted());
                store
                    .flash
                    .write_nor(entry.address, &raw.0[..BODY])
                    .map_err(|_| "photo header write failed")?;
                let mut actual = Aligned([0; SIZE]);
                store
                    .flash
                    .read_nor(entry.address, &mut actual.0)
                    .map_err(|_| "photo header read failed")?;
                if actual.0 != raw.0 {
                    return Err("photo header verification failed");
                }
                let marker = Aligned(COMMITTED);
                let result = store
                    .flash
                    .write_nor(entry.address + BODY as u32, &marker.0);
                store
                    .flash
                    .read_nor(entry.address, &mut actual.0)
                    .map_err(|_| "photo commit read failed")?;
                if Header::recover(&actual.0, entry.header.generation) != Some(entry.header) {
                    result.map_err(|_| "photo commit write failed")?;
                    return Err("photo commit verification failed");
                }
                return Ok(true);
            }
        }
        Ok(false)
    }
}
