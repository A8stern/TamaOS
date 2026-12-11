use std::{
    convert::Infallible,
    fs::{self, File},
    io::{self, Read},
    path::{Path, PathBuf},
};

use tama_ui::{PixelOutput, Region, VisualFrame, ALBUM_CAPACITY, HEIGHT, WIDTH};

use crate::write_atomic;

const PHOTO_BYTES: usize = WIDTH as usize * HEIGHT as usize * 2;
const HEADER: usize = 12;
const FILE_LEN: usize = HEADER + PHOTO_BYTES + 4;

pub(super) fn checksum(bytes: &[u8]) -> u32 {
    bytes.iter().fold(0x811c_9dc5, |hash, &byte| {
        (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193)
    })
}

struct Raster<'a>(&'a mut [u8]);

impl PixelOutput for Raster<'_> {
    type Error = Infallible;

    fn fill(&mut self, x: u16, y: u16, w: u16, h: u16, color: u16) -> Result<(), Self::Error> {
        let color = color.to_le_bytes();
        for row in y..y + h {
            let start = 2 * (usize::from(row) * usize::from(WIDTH) + usize::from(x));
            for pixel in self.0[start..start + usize::from(w) * 2]
                .as_chunks_mut::<2>()
                .0
            {
                pixel.copy_from_slice(&color);
            }
        }
        Ok(())
    }
}

pub(super) struct Shot {
    position: u8,
    generation: u32,
    sequence: u32,
    data: Vec<u8>,
}

impl Shot {
    pub fn pixels(&self) -> impl Iterator<Item = u16> + '_ {
        self.data[HEADER..HEADER + PHOTO_BYTES]
            .as_chunks::<2>()
            .0
            .iter()
            .copied()
            .map(u16::from_le_bytes)
    }
}

pub(super) struct Album(PathBuf);

impl Album {
    pub fn new(save_path: &Path) -> Self {
        Self(save_path.with_file_name("photos"))
    }

    fn path(&self, slot: usize, position: u8) -> PathBuf {
        self.0.join(format!("{}-{position}.photo", slot + 1))
    }

    fn read(&self, slot: usize, position: u8) -> io::Result<Option<Shot>> {
        let file = match File::open(self.path(slot, position)) {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error),
        };
        let mut data = Vec::new();
        file.take((FILE_LEN + 1) as u64).read_to_end(&mut data)?;
        if data.len() != FILE_LEN || data[..4] != *b"TPH1" {
            return Ok(None);
        }
        if data[FILE_LEN - 4..] != checksum(&data[..FILE_LEN - 4]).to_le_bytes() {
            return Ok(None);
        }
        let generation = u32::from_le_bytes(data[4..8].try_into().unwrap());
        let sequence = u32::from_le_bytes(data[8..12].try_into().unwrap());
        Ok(Some(Shot {
            position,
            generation,
            sequence,
            data,
        }))
    }

    pub fn list(&self, slot: usize, generation: u32) -> io::Result<Vec<Shot>> {
        if generation == 0 {
            return Ok(Vec::new());
        }
        let mut photos = Vec::new();
        for position in 0..ALBUM_CAPACITY {
            if let Some(shot) = self
                .read(slot, position)?
                .filter(|shot| shot.generation == generation)
            {
                photos.push(shot);
            }
        }
        photos.sort_by_key(|shot| std::cmp::Reverse(shot.sequence));
        Ok(photos)
    }

    pub fn next_generation(&self, slot: usize) -> io::Result<u32> {
        let mut highest = 0;
        for position in 0..ALBUM_CAPACITY {
            if let Some(shot) = self.read(slot, position)? {
                highest = highest.max(shot.generation);
            }
        }
        highest
            .checked_add(1)
            .ok_or_else(|| io::Error::other("album generations exhausted"))
    }

    pub fn capture(&self, slot: usize, generation: u32, frame: &VisualFrame) -> io::Result<()> {
        let photos = self.list(slot, generation)?;
        let position = (0..ALBUM_CAPACITY)
            .find(|position| photos.iter().all(|shot| shot.position != *position))
            .ok_or_else(|| io::Error::new(io::ErrorKind::StorageFull, "photo album is full"))?;
        let sequence = photos
            .first()
            .map_or(0, |shot| shot.sequence)
            .checked_add(1)
            .ok_or_else(|| io::Error::other("album sequence exhausted"))?;
        let mut data = vec![0; FILE_LEN];
        data[..4].copy_from_slice(b"TPH1");
        data[4..8].copy_from_slice(&generation.to_le_bytes());
        data[8..12].copy_from_slice(&sequence.to_le_bytes());
        frame
            .draw_region(
                &mut Raster(&mut data[HEADER..HEADER + PHOTO_BYTES]),
                Region::FULL,
            )
            .unwrap_or_else(|impossible| match impossible {});
        let digest = checksum(&data[..FILE_LEN - 4]);
        data[FILE_LEN - 4..].copy_from_slice(&digest.to_le_bytes());
        // The save lock lets us reclaim the one staging path after an interrupted write.
        let pending = self.0.join("pending");
        match fs::remove_file(&pending) {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
        write_atomic(&self.path(slot, position), &pending, &data)
    }
}
