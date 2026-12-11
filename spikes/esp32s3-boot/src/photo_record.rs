pub const PIXELS: usize = 240 * 320 * 2;
pub const SIZE: usize = 24;
pub const BODY: usize = SIZE - 4;
pub const COMMITTED: [u8; 4] = *b"SHOT";
pub const HASH_SEED: u32 = 0x811c_9dc5;

pub fn hash_extend(initial: u32, bytes: &[u8]) -> u32 {
    bytes.iter().fold(initial, |hash, &byte| {
        (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193)
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Header {
    pub generation: u32,
    pub sequence: u32,
    pub pixels: u32,
}

impl Header {
    pub fn uncommitted(self) -> [u8; SIZE] {
        let mut bytes = [0xff; SIZE];
        bytes[..4].copy_from_slice(b"TPH1");
        bytes[4..8].copy_from_slice(&self.generation.to_le_bytes());
        bytes[8..12].copy_from_slice(&self.sequence.to_le_bytes());
        bytes[12..16].copy_from_slice(&self.pixels.to_le_bytes());
        let hash = hash_extend(HASH_SEED, &bytes[..16]);
        bytes[16..BODY].copy_from_slice(&hash.to_le_bytes());
        bytes
    }

    pub fn recover(bytes: &[u8; SIZE], generation: u32) -> Option<Self> {
        if generation == 0
            || bytes[..4] != *b"TPH1"
            || bytes[BODY..] != COMMITTED
            || bytes[16..BODY] != hash_extend(HASH_SEED, &bytes[..16]).to_le_bytes()
            || bytes[4..8] != generation.to_le_bytes()
        {
            return None;
        }
        let sequence = u32::from_le_bytes(bytes[8..12].try_into().ok()?);
        if sequence == 0 {
            return None;
        }
        Some(Self {
            generation,
            sequence,
            pixels: u32::from_le_bytes(bytes[12..16].try_into().ok()?),
        })
    }
}

pub fn next_generation<const N: usize>(retired: [Option<Header>; N]) -> Option<u8> {
    (1..=u8::try_from(N + 1).ok()?).find(|&tag| {
        retired
            .iter()
            .flatten()
            .all(|header| header.generation != u32::from(tag))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_slot_uses_a_generation_unclaimed_by_retired_photos() {
        let retired = [1, 2, 3].map(|generation| {
            Some(Header {
                generation,
                sequence: 1,
                pixels: 0,
            })
        });
        assert_eq!(next_generation(retired), Some(4));
        assert_eq!(next_generation([None, retired[1], retired[2]]), Some(1));
    }

    #[test]
    fn header_is_visible_after_the_entire_commit_marker_and_only_for_its_slot_generation() {
        let photo = Header {
            generation: 4,
            sequence: 2,
            pixels: hash_extend(HASH_SEED, b"photo"),
        };
        let mut bytes = photo.uncommitted();
        for (index, marker) in COMMITTED.into_iter().enumerate() {
            assert_eq!(Header::recover(&bytes, 4), None);
            bytes[BODY + index] = marker;
        }
        assert_eq!(Header::recover(&bytes, 4), Some(photo));
        assert_eq!(Header::recover(&bytes, 5), None);
        bytes[10] ^= 1;
        assert_eq!(Header::recover(&bytes, 4), None);
        assert!(SIZE + PIXELS <= 152 * 1024);
    }
}
