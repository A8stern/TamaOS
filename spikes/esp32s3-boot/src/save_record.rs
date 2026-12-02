pub const PAYLOAD: usize = 50;
pub const BODY: usize = 68;
pub const SIZE: usize = BODY + 4;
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

#[derive(Default)]
pub struct SectorScan {
    pub next_page: usize,
    pub newest: Option<(usize, Record)>,
}

impl SectorScan {
    pub fn observe(&mut self, index: usize, bytes: &[u8; SIZE], slot: u8) {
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
    pub snapshot: Option<[u8; PAYLOAD]>,
}

pub fn encode(record: Record, slot: u8) -> [u8; SIZE] {
    let mut bytes = [0; SIZE];
    bytes[..4].copy_from_slice(b"TSV1");
    bytes[4..8].copy_from_slice(&record.sequence.to_le_bytes());
    bytes[8] = slot;
    if let Some(snapshot) = record.snapshot {
        bytes[9] = 1;
        bytes[12..12 + PAYLOAD].copy_from_slice(&snapshot);
    }
    let checksum = crc(&bytes[..64]);
    bytes[64..68].copy_from_slice(&checksum.to_le_bytes());
    bytes[BODY..].fill(0xff);
    bytes
}

pub fn decode(bytes: &[u8; SIZE], slot: u8) -> Option<Record> {
    if bytes[..4] != *b"TSV1"
        || bytes[8] != slot
        || bytes[BODY..] != COMMITTED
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
        1 => Some(bytes[12..12 + PAYLOAD].try_into().ok()?),
        _ => return None,
    };
    Some(Record { sequence, snapshot })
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

    #[test]
    fn interrupted_replacement_cannot_supersede_the_old_save() {
        let old = Record {
            sequence: 1,
            snapshot: Some([7; PAYLOAD]),
        };
        let new = Record {
            sequence: 2,
            snapshot: Some([9; PAYLOAD]),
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
    fn distinguishes_a_committed_deletion_from_erased_flash() {
        let deleted = Record {
            sequence: 3,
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
            snapshot: Some([7; PAYLOAD]),
        };
        let new = Record {
            sequence: 5,
            snapshot: Some([9; PAYLOAD]),
        };
        let mut a = encode(old, 0);
        a[BODY..].copy_from_slice(&COMMITTED);
        let mut b = encode(new, 0);
        let mut scan = SectorScan::default();
        scan.observe(0, &a, 0);
        scan.observe(1, &b, 0);
        scan.observe(2, &[0xff; SIZE], 0);
        assert_eq!(scan.next_page, 2);
        assert_eq!(scan.newest, Some((0, old)));
        b[BODY..].copy_from_slice(&COMMITTED);
        scan.observe(2, &b, 0);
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
                    scan.observe(page, bytes, slot);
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
            snapshot: Some([9; PAYLOAD]),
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
                    snapshot: Some([sequence as u8; PAYLOAD]),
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
            snapshot: Some([7; PAYLOAD]),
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
                    snapshot: None
                }
            ),
            (1, true)
        );
        assert_eq!(latest(&recover(&flash[0], 0)).unwrap().2.snapshot, None);
        assert_eq!([flash[1], flash[2]], other_slots);
    }
}
