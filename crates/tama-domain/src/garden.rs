use crate::ElapsedMillis;

const EMPTY: u32 = u32::MAX;
const DRY: u32 = u32::MAX - 1;

#[derive(Clone, Copy)]
pub enum Plant {
    Flower,
    Tree,
}

impl Plant {
    pub const ALL: [Self; 2] = [Self::Flower, Self::Tree];

    fn milestones(self) -> (u32, u32) {
        match self {
            Self::Flower => (15_000, 45_000),
            Self::Tree => (30_000, 90_000),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Growth {
    Empty,
    Dry,
    Watered,
    Sprout,
    Mature,
}

/// Two fixed ornamental plots. Each stores the elapsed play time since first watering.
pub struct Garden {
    elapsed: [u32; 2],
}

impl Default for Garden {
    fn default() -> Self {
        Self {
            elapsed: [EMPTY; 2],
        }
    }
}

impl Garden {
    pub const SAVE_LEN: usize = 8;

    pub fn snapshot(&self) -> [u8; Self::SAVE_LEN] {
        let mut bytes = [0; Self::SAVE_LEN];
        for (encoded, age) in bytes.as_chunks_mut::<4>().0.iter_mut().zip(self.elapsed) {
            let value = match age {
                EMPTY => 0,
                DRY => 1,
                age => age + 2,
            };
            *encoded = value.to_le_bytes();
        }
        bytes
    }

    pub fn restore(bytes: [u8; Self::SAVE_LEN]) -> Option<Self> {
        let mut garden = Self::default();
        for (plant, encoded) in Plant::ALL.into_iter().zip(bytes.as_chunks::<4>().0) {
            garden.elapsed[plant as usize] = match u32::from_le_bytes(*encoded) {
                0 => EMPTY,
                1 => DRY,
                value if value - 2 <= plant.milestones().1 => value - 2,
                _ => return None,
            };
        }
        Some(garden)
    }

    pub fn tend(&mut self, plant: Plant) {
        let elapsed = &mut self.elapsed[plant as usize];
        match *elapsed {
            EMPTY => *elapsed = DRY,
            DRY => *elapsed = 0,
            _ => {}
        }
    }

    pub fn advance(&mut self, elapsed: ElapsedMillis) {
        for plant in Plant::ALL {
            let age = &mut self.elapsed[plant as usize];
            let (_, mature) = plant.milestones();
            if *age < mature {
                *age = age.saturating_add(elapsed.get()).min(mature);
            }
        }
    }

    pub fn growth(&self) -> [Growth; 2] {
        Plant::ALL.map(|plant| {
            let (sprout, mature) = plant.milestones();
            match self.elapsed[plant as usize] {
                EMPTY => Growth::Empty,
                DRY => Growth::Dry,
                age if age < sprout => Growth::Watered,
                age if age < mature => Growth::Sprout,
                _ => Growth::Mature,
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_plant_grows_only_after_water_and_keeps_its_own_timing() {
        for (plant, sprout_at, mature_at) in [
            (Plant::Flower, 15_000, 45_000),
            (Plant::Tree, 30_000, 90_000),
        ] {
            let mut garden = Garden::default();
            let index = plant as usize;
            assert_eq!(garden.growth()[index], Growth::Empty);
            garden.tend(plant);
            garden.advance(ElapsedMillis::new(u32::MAX));
            assert_eq!(garden.growth()[index], Growth::Dry);
            garden.tend(plant);
            garden.advance(ElapsedMillis::new(sprout_at - 1));
            assert_eq!(garden.growth()[index], Growth::Watered);
            garden.tend(plant);
            garden.advance(ElapsedMillis::new(1));
            assert_eq!(garden.growth()[index], Growth::Sprout);
            garden.advance(ElapsedMillis::new(mature_at - sprout_at - 1));
            assert_eq!(garden.growth()[index], Growth::Sprout);
            garden.advance(ElapsedMillis::new(1));
            garden.tend(plant);
            garden.advance(ElapsedMillis::new(u32::MAX));
            assert_eq!(garden.growth()[index], Growth::Mature);
            assert_eq!(garden.growth()[1 - index], Growth::Empty);
        }
    }
}
