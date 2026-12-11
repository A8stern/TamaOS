pub const PAYLOAD: usize = 68;
const HEADER: usize = 12;
const CRC_START: usize = HEADER + PAYLOAD;
pub const BODY: usize = CRC_START + 4;
pub const SIZE: usize = BODY + 4;
pub const LEGACY_SIZE: usize = 72;
pub const COMMITTED: [u8; 4] = *b"OKAY";
pub const SECTOR_BYTES: usize = 4096;
pub const PAGES_PER_SECTOR: usize = SECTOR_BYTES / SIZE;

pub fn write_plan(active_bank: Option<usize>, next_page: [usize; 2]) -> (usize, usize, bool) {
    let bank = usize::from(active_bank == Some(0));
    let full = next_page[bank] >= PAGES_PER_SECTOR;
    (bank, if full { 0 } else { next_page[bank] }, full)
}

pub fn latest(scans: &[SectorScan; 2]) -> Option<(usize, usize, Record)> {
    scans
        .iter()
        .enumerate()
        .filter_map(|(bank, scan)| scan.newest.map(|(index, record)| (bank, index, record)))
        .max_by_key(|(_, _, record)| record.sequence)
}

pub fn preferred_slot(ready: impl Iterator<Item = Option<(bool, u32)>>) -> usize {
    // Legacy sequence numbers can advance independently on downgraded firmware.
    ready
        .enumerate()
        .filter_map(|(slot, priority)| priority.map(|priority| (priority, slot)))
        .max()
        .map_or(0, |(_, slot)| slot)
}

pub struct RecoveredSlot {
    pub newest: Option<Record>,
    pub active_bank: Option<usize>,
    pub next_page: [usize; 2],
    pub erased: bool,
}

pub fn recover_slot(
    current: [SectorScan; 2],
    read_legacy: impl FnOnce() -> Option<[SectorScan; 2]>,
) -> Option<RecoveredSlot> {
    let newest = latest(&current);
    let next_page = current.map(|scan| scan.next_page);
    let (active_bank, newest, erased) = if let Some((bank, _, record)) = newest {
        (Some(bank), Some(record), false)
    } else {
        let legacy = read_legacy()?;
        let record = latest(&legacy).map(|(_, _, record)| record);
        let erased = next_page == [0; 2] && legacy.iter().all(|scan| scan.next_page == 0);
        (None, record, erased)
    };
    Some(RecoveredSlot {
        newest,
        active_bank,
        next_page,
        erased,
    })
}

#[derive(Default)]
pub struct SectorScan {
    pub next_page: usize,
    pub newest: Option<(usize, Record)>,
}

impl SectorScan {
    pub fn observe<const N: usize>(
        &mut self,
        index: usize,
        bytes: &[u8; N],
        slot: u8,
        decode: fn(&[u8; N], u8) -> Option<Record>,
    ) {
        if bytes.iter().any(|&byte| byte != 0xff) {
            self.next_page = index + 1;
            if let Some(record) = decode(bytes, slot)
                && self
                    .newest
                    .is_none_or(|(_, previous)| record.sequence > previous.sequence)
            {
                self.newest = Some((index, record));
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Record {
    pub sequence: u32,
    pub generation: u8,
    pub snapshot: Option<Snapshot>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Snapshot {
    bytes: [u8; PAYLOAD],
    len: usize,
}

impl Snapshot {
    pub fn new(source: &[u8]) -> Option<Self> {
        let len = source.len();
        let mut bytes = [0; PAYLOAD];
        bytes.get_mut(..len)?.copy_from_slice(source);
        (len != 0).then_some(Self { bytes, len })
    }

    pub fn bytes(&self) -> &[u8] {
        &self.bytes[..self.len]
    }
}

pub fn encode(record: Record, slot: u8) -> [u8; SIZE] {
    let mut bytes = [0; SIZE];
    bytes[..4].copy_from_slice(b"TSV2");
    bytes[4..8].copy_from_slice(&record.sequence.to_le_bytes());
    bytes[8] = slot;
    if let Some(snapshot) = record.snapshot {
        bytes[9] = 1;
        bytes[10..HEADER].copy_from_slice(&(snapshot.len as u16).to_le_bytes());
        bytes[HEADER..CRC_START].copy_from_slice(&snapshot.bytes);
        // Keep the page layout and snapshot length. The unclaimed padding byte is covered by CRC.
        if snapshot.len < PAYLOAD {
            bytes[CRC_START - 1] = record.generation;
        }
    }
    let checksum = crc(&bytes[..CRC_START]);
    bytes[CRC_START..BODY].copy_from_slice(&checksum.to_le_bytes());
    bytes[BODY..].fill(0xff);
    bytes
}

pub fn decode(bytes: &[u8; SIZE], slot: u8) -> Option<Record> {
    if bytes[..4] != *b"TSV2"
        || bytes[8] != slot
        || bytes[BODY..] != COMMITTED
        || bytes[CRC_START..BODY] != crc(&bytes[..CRC_START]).to_le_bytes()
    {
        return None;
    }
    let sequence = u32::from_le_bytes(bytes[4..8].try_into().ok()?);
    if sequence == 0 {
        return None;
    }
    let len = usize::from(u16::from_le_bytes([bytes[10], bytes[11]]));
    let snapshot = match (bytes[9], len) {
        (0, 0) => None,
        (1, 1..=PAYLOAD) => Some(Snapshot::new(&bytes[HEADER..HEADER + len])?),
        _ => return None,
    };
    let generation = if snapshot.is_some() && len < PAYLOAD {
        bytes[CRC_START - 1]
    } else {
        0
    };
    Some(Record {
        sequence,
        generation,
        snapshot,
    })
}

pub fn decode_legacy(bytes: &[u8; LEGACY_SIZE], slot: u8) -> Option<Record> {
    if bytes[..4] != *b"TSV1"
        || bytes[8] != slot
        || bytes[68..] != COMMITTED
        || bytes[64..68] != crc(&bytes[..64]).to_le_bytes()
    {
        return None;
    }
    let sequence = u32::from_le_bytes(bytes[4..8].try_into().ok()?);
    if sequence == 0 {
        return None;
    }
    let snapshot = match bytes[9] {
        0 => None,
        1 => Some(Snapshot::new(&bytes[12..62])?),
        _ => return None,
    };
    Some(Record {
        sequence,
        generation: 0,
        snapshot,
    })
}

pub fn crc(bytes: &[u8]) -> u32 {
    let mut crc = !0u32;
    for &byte in bytes {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = (crc >> 1) ^ (0xedb8_8320 & (0u32.wrapping_sub(crc & 1)));
        }
    }
    !crc
}

#[cfg(test)]
mod tests {
    use super::*;

    fn legacy_record(sequence: u32, slot: u8, snapshot: Option<[u8; 50]>) -> [u8; LEGACY_SIZE] {
        let mut bytes = [0; LEGACY_SIZE];
        bytes[..4].copy_from_slice(b"TSV1");
        bytes[4..8].copy_from_slice(&sequence.to_le_bytes());
        bytes[8] = slot;
        if let Some(snapshot) = snapshot {
            bytes[9] = 1;
            bytes[12..62].copy_from_slice(&snapshot);
        }
        let checksum = crc(&bytes[..64]);
        bytes[64..68].copy_from_slice(&checksum.to_le_bytes());
        bytes[68..].copy_from_slice(&COMMITTED);
        bytes
    }

    fn scans<const N: usize>(
        first: &[u8; N],
        second: &[u8; N],
        slot: u8,
        decode: fn(&[u8; N], u8) -> Option<Record>,
    ) -> [SectorScan; 2] {
        [first, second].map(|bytes| {
            let mut scan = SectorScan::default();
            scan.observe(0, bytes, slot, decode);
            scan
        })
    }

    #[test]
    fn first_upgrade_recovers_legacy_after_interruption_in_every_slot() {
        for slot in 0..3 {
            let legacy = legacy_record(7, slot, Some([slot; 50]));
            let old = decode_legacy(&legacy, slot).unwrap();
            assert_eq!(old.snapshot.unwrap().bytes(), &[slot; 50]);
            assert!(decode_legacy(&legacy, (slot + 1) % 3).is_none());
            let new = Record {
                sequence: 8,
                generation: 0,
                snapshot: Snapshot::new(&[slot; 67]),
            };
            let mut encoded = encode(new, slot);
            encoded[BODY..].copy_from_slice(&COMMITTED);
            for written in [0, BODY / 2, BODY, BODY + 2, SIZE] {
                let mut bank = [0xff; SIZE];
                bank[..written].copy_from_slice(&encoded[..written]);
                let recovered = recover_slot(scans(&bank, &[0xff; SIZE], slot, decode), || {
                    Some(scans(&legacy, &[0xff; LEGACY_SIZE], slot, decode_legacy))
                })
                .unwrap();
                if written == SIZE {
                    assert_eq!(recovered.newest, Some(new));
                    assert_eq!(recovered.active_bank, Some(0));
                } else {
                    assert_eq!(recovered.newest, Some(old));
                    assert_eq!(recovered.active_bank, None);
                    assert_eq!(
                        write_plan(recovered.active_bank, recovered.next_page),
                        (0, usize::from(written != 0), false),
                    );
                }
            }
        }
    }

    #[test]
    fn reupgrade_prefers_migrated_progress_and_deletions_over_legacy_writes() {
        let rollback = legacy_record(30, 0, Some([2; 50]));
        let legacy = || Some(scans(&rollback, &[0xff; LEGACY_SIZE], 0, decode_legacy));
        let migrated = Record {
            sequence: 11,
            generation: 0,
            snapshot: Snapshot::new(&[7; 67]),
        };
        let deletion = Record {
            sequence: 12,
            generation: 0,
            snapshot: None,
        };
        let mut records = [migrated, deletion].map(|record| encode(record, 0));
        for record in &mut records {
            record[BODY..].copy_from_slice(&COMMITTED);
        }
        let recovered = recover_slot(scans(&records[0], &[0xff; SIZE], 0, decode), legacy).unwrap();
        assert_eq!(recovered.newest, Some(migrated));
        let recovered = recover_slot(scans(&records[0], &records[1], 0, decode), legacy).unwrap();
        assert_eq!(recovered.newest, Some(deletion));
        assert_eq!(recovered.active_bank, Some(1));
        assert!(!recovered.erased);
        assert_eq!(decode_legacy(&rollback, 0).unwrap().sequence, 30);
    }

    #[test]
    fn continue_orders_each_journal_independently() {
        assert_eq!(
            preferred_slot([Some((false, 31)), Some((true, 2)), Some((true, 3))].into_iter()),
            2
        );
        assert_eq!(
            preferred_slot([Some((false, 31)), Some((false, 30)), None].into_iter()),
            0
        );
    }

    #[test]
    fn checks_length_even_with_a_valid_record_checksum() {
        let record = Record {
            sequence: 1,
            generation: 0,
            snapshot: Snapshot::new(&[0; 67]),
        };
        let mut bytes = encode(record, 0);
        bytes[BODY..].copy_from_slice(&COMMITTED);
        for length in [0u16, PAYLOAD as u16 + 1] {
            bytes[10..HEADER].copy_from_slice(&length.to_le_bytes());
            let checksum = crc(&bytes[..CRC_START]);
            bytes[CRC_START..BODY].copy_from_slice(&checksum.to_le_bytes());
            assert!(decode(&bytes, 0).is_none());
        }
    }

    #[test]
    fn interrupted_replacement_cannot_supersede_the_old_save() {
        let old = Record {
            sequence: 1,
            generation: 0,
            snapshot: Snapshot::new(&[7; PAYLOAD]),
        };
        let new = Record {
            sequence: 2,
            generation: 0,
            snapshot: Snapshot::new(&[9; PAYLOAD]),
        };
        let mut a = encode(old, 0);
        let mut b = encode(new, 0);
        a[BODY..].copy_from_slice(&COMMITTED);
        assert_eq!(decode(&a, 0), Some(old));
        assert_eq!(decode(&b, 0), None);
        b[BODY..].copy_from_slice(&COMMITTED);
        assert_eq!(decode(&b, 0), Some(new));
        assert_eq!(decode(&b, 1), None);
        b[4] ^= 1;
        assert_eq!(decode(&b, 0), None);
    }

    #[test]
    fn album_generation_commits_without_changing_the_v5_payload() {
        let v5 = [5; 67];
        let before_album = Record {
            sequence: 10,
            generation: 0,
            snapshot: Snapshot::new(&v5),
        };
        let attached = Record {
            sequence: 11,
            generation: 4,
            ..before_album
        };
        let replacement = Record {
            sequence: 12,
            ..before_album
        };
        let mut existing = encode(before_album, 0);
        let mut page = encode(attached, 0);
        existing[BODY..].copy_from_slice(&COMMITTED);
        assert_eq!(decode(&existing, 0), Some(before_album));
        assert_eq!(page[10..12], 67u16.to_le_bytes());
        assert_eq!(page[HEADER..HEADER + v5.len()], v5);
        assert_eq!(page[CRC_START - 1], 4);
        let mut scan = SectorScan::default();
        scan.observe(0, &existing, 0, decode);
        scan.observe(1, &page, 0, decode);
        assert_eq!(scan.newest, Some((0, before_album)));
        page[BODY..].copy_from_slice(&COMMITTED);
        scan.observe(1, &page, 0, decode);
        assert_eq!(scan.newest, Some((1, attached)));

        let mut page = encode(replacement, 0);
        scan.observe(2, &page, 0, decode);
        assert_eq!(scan.newest, Some((1, attached)));
        page[BODY..].copy_from_slice(&COMMITTED);
        scan.observe(2, &page, 0, decode);
        assert_eq!(scan.newest, Some((2, replacement)));
    }

    #[test]
    fn distinguishes_a_committed_deletion_from_erased_flash() {
        let deleted = Record {
            sequence: 3,
            generation: 0,
            snapshot: None,
        };
        let mut bytes = encode(deleted, 1);
        bytes[BODY..].copy_from_slice(&COMMITTED);
        assert_eq!(decode(&bytes, 1), Some(deleted));
        assert_eq!(decode(&[0xff; SIZE], 1), None);
    }

    #[test]
    fn append_scan_recovers_existing_first_page_and_skips_torn_pages() {
        let old = Record {
            sequence: 4,
            generation: 0,
            snapshot: Snapshot::new(&[7; PAYLOAD]),
        };
        let new = Record {
            sequence: 5,
            generation: 0,
            snapshot: Snapshot::new(&[9; PAYLOAD]),
        };
        let mut a = encode(old, 0);
        a[BODY..].copy_from_slice(&COMMITTED);
        let mut b = encode(new, 0);
        let mut scan = SectorScan::default();
        scan.observe(0, &a, 0, decode);
        scan.observe(1, &b, 0, decode);
        scan.observe(2, &[0xff; SIZE], 0, decode);
        assert_eq!(scan.next_page, 2);
        assert_eq!(scan.newest, Some((0, old)));
        b[BODY..].copy_from_slice(&COMMITTED);
        scan.observe(2, &b, 0, decode);
        assert_eq!(scan.next_page, 3);
        assert_eq!(scan.newest, Some((2, new)));
    }

    #[test]
    fn interrupted_rollover_preserves_latest_record_and_other_slots() {
        type Banks = [[u8; SECTOR_BYTES]; 2];
        fn recover(banks: &Banks, slot: u8) -> [SectorScan; 2] {
            core::array::from_fn(|bank| {
                let mut scan = SectorScan::default();
                for (page, bytes) in banks[bank].as_chunks::<SIZE>().0.iter().enumerate() {
                    scan.observe(page, bytes, slot, decode);
                }
                scan
            })
        }
        fn append(banks: &mut Banks, slot: u8, record: Record) -> (usize, bool) {
            let scans = recover(banks, slot);
            let (bank, index, full) = write_plan(
                latest(&scans).map(|(bank, _, _)| bank),
                scans.map(|s| s.next_page),
            );
            if full {
                banks[bank].fill(0xff);
            }
            let mut page = encode(record, slot);
            page[BODY..].copy_from_slice(&COMMITTED);
            banks[bank][index * SIZE..(index + 1) * SIZE].copy_from_slice(&page);
            (bank, full)
        }

        let mut flash = [[[0xff; SECTOR_BYTES]; 2]; 3];
        let other = Record {
            sequence: 1,
            generation: 0,
            snapshot: Snapshot::new(&[9; PAYLOAD]),
        };
        append(&mut flash[1], 1, other);
        append(&mut flash[2], 2, other);
        let other_slots = [flash[1], flash[2]];
        let last = (PAGES_PER_SECTOR * 2) as u32;
        for sequence in 1..=last {
            let result = append(
                &mut flash[0],
                0,
                Record {
                    sequence,
                    generation: 0,
                    snapshot: Snapshot::new(&[sequence as u8; PAYLOAD]),
                },
            );
            assert_eq!(result, (((sequence - 1) % 2) as usize, false));
        }

        let scans = recover(&flash[0], 0);
        assert_eq!(latest(&scans).unwrap().2.sequence, last);
        let plan = write_plan(
            latest(&scans).map(|(bank, _, _)| bank),
            scans.map(|s| s.next_page),
        );
        assert_eq!(plan, (0, 0, true));

        let next = Record {
            sequence: last + 1,
            generation: 0,
            snapshot: Snapshot::new(&[7; PAYLOAD]),
        };
        let mut page = encode(next, 0);
        page[BODY..].copy_from_slice(&COMMITTED);
        for phase in 0..3 {
            let mut interrupted = flash[0];
            if phase == 0 {
                interrupted[0][..SECTOR_BYTES / 2].fill(0xff);
            } else {
                interrupted[0].fill(0xff);
                let written = if phase == 1 { BODY / 2 } else { BODY + 2 };
                interrupted[0][..written].copy_from_slice(&page[..written]);
            }
            assert_eq!(latest(&recover(&interrupted, 0)).unwrap().2.sequence, last);
        }
        assert_eq!(append(&mut flash[0], 0, next), (0, true));
        assert_eq!(latest(&recover(&flash[0], 0)).unwrap().2, next);
        assert_eq!(
            append(
                &mut flash[0],
                0,
                Record {
                    sequence: last + 2,
                    generation: 0,
                    snapshot: None
                }
            ),
            (1, true)
        );
        assert_eq!(latest(&recover(&flash[0], 0)).unwrap().2.snapshot, None);
        assert_eq!([flash[1], flash[2]], other_slots);
    }
}
