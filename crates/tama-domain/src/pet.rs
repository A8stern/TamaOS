use crate::{ElapsedMillis, Meal};

const NEEDS_STEP_MS: u32 = 15 * 60 * 1_000;
const MAX_NEED: u8 = 100;
const START_NEED: u8 = 80;

/// The pet's needs and the powered time accumulated toward their next change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PetState {
    satiety: u8,
    mood: u8,
    cleanliness: u8,
    remainder_ms: u32,
}

impl Default for PetState {
    fn default() -> Self {
        Self {
            satiety: START_NEED,
            mood: START_NEED,
            cleanliness: START_NEED,
            remainder_ms: 0,
        }
    }
}

impl PetState {
    pub const fn satiety(&self) -> u8 {
        self.satiety
    }

    pub const fn mood(&self) -> u8 {
        self.mood
    }

    pub const fn cleanliness(&self) -> u8 {
        self.cleanliness
    }

    pub fn wash(&mut self) {
        self.cleanliness = self.cleanliness.saturating_add(30).min(MAX_NEED);
    }

    pub fn feed(&mut self) {
        self.satiety = (self.satiety + 20).min(MAX_NEED);
    }

    pub fn feed_meal(&mut self) {
        self.satiety = (self.satiety + Meal::SATIETY).min(MAX_NEED);
    }

    pub fn reward(&mut self, mood: u8) {
        self.mood = self.mood.saturating_add(mood).min(MAX_NEED);
    }

    pub const fn snapshot(&self) -> [u8; 7] {
        let [a, b, c, d] = self.remainder_ms.to_le_bytes();
        [self.satiety, self.mood, self.cleanliness, a, b, c, d]
    }

    pub fn from_snapshot([satiety, mood, cleanliness, a, b, c, d]: [u8; 7]) -> Option<Self> {
        let remainder_ms = u32::from_le_bytes([a, b, c, d]);
        (satiety <= MAX_NEED
            && mood <= MAX_NEED
            && cleanliness <= MAX_NEED
            && remainder_ms < NEEDS_STEP_MS)
            .then_some(Self {
                satiety,
                mood,
                cleanliness,
                remainder_ms,
            })
    }

    pub fn from_legacy_snapshot([satiety, mood, a, b, c, d]: [u8; 6]) -> Option<Self> {
        Self::from_snapshot([satiety, mood, START_NEED, a, b, c, d])
    }

    pub fn advance(&mut self, elapsed: ElapsedMillis) {
        let ms = elapsed.get();
        if ms < NEEDS_STEP_MS - self.remainder_ms {
            self.remainder_ms += ms;
            return;
        }
        // Split before adding so even u32::MAX milliseconds can be accepted.
        let remainder = self.remainder_ms + ms % NEEDS_STEP_MS;
        let steps = ms / NEEDS_STEP_MS + remainder / NEEDS_STEP_MS;
        self.remainder_ms = remainder % NEEDS_STEP_MS;

        let bounded_steps = steps.min(u32::from(MAX_NEED)) as u8;
        self.satiety = self.satiety.saturating_sub(2 * bounded_steps);
        self.mood = self.mood.saturating_sub(bounded_steps);
        self.cleanliness = self.cleanliness.saturating_sub(bounded_steps);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_ticks_preserve_remainder_and_match_a_single_tick() {
        let mut pet = PetState::default();
        pet.advance(ElapsedMillis::new(NEEDS_STEP_MS - 1));
        assert_eq!((pet.satiety(), pet.mood()), (80, 80));
        pet.advance(ElapsedMillis::new(NEEDS_STEP_MS + 8));

        let mut single = PetState::default();
        single.advance(ElapsedMillis::new(2 * NEEDS_STEP_MS + 7));
        assert_eq!(pet, single);
        assert_eq!((pet.satiety(), pet.mood()), (76, 78));
    }

    #[test]
    fn a_long_interval_empties_needs_and_the_pet_can_still_be_fed() {
        let mut pet = PetState::default();
        pet.advance(ElapsedMillis::new(NEEDS_STEP_MS - 1));
        pet.advance(ElapsedMillis::new(u32::MAX));
        assert_eq!((pet.satiety(), pet.mood()), (0, 0));
        pet.feed();
        assert_eq!((pet.satiety(), pet.mood()), (20, 0));
    }

    #[test]
    fn feeding_caps_satiety_and_preserves_mood() {
        let mut pet = PetState::default();
        pet.advance(ElapsedMillis::new(NEEDS_STEP_MS));
        pet.feed();
        assert_eq!((pet.satiety(), pet.mood()), (98, 79));
        pet.feed();
        assert_eq!((pet.satiety(), pet.mood()), (100, 79));
    }

    #[test]
    fn a_meal_restores_more_satiety_than_a_snack_and_preserves_other_needs() {
        let hungry = PetState::from_snapshot([0, 44, 58, 0, 0, 0, 0]).unwrap();
        let mut snack = hungry;
        let mut meal = hungry;
        snack.feed();
        meal.feed_meal();
        assert_eq!((snack.satiety(), meal.satiety()), (20, 50));
        assert_eq!((meal.mood(), meal.cleanliness()), (44, 58));
        meal.feed_meal();
        meal.feed_meal();
        assert_eq!(meal.satiety(), 100);
    }

    #[test]
    fn cleanliness_ages_and_washing_only_changes_cleanliness() {
        let mut pet = PetState::default();
        pet.advance(ElapsedMillis::new(NEEDS_STEP_MS));
        assert_eq!(pet.cleanliness(), 79);
        pet.wash();
        assert_eq!(
            (pet.satiety(), pet.cleanliness(), pet.mood()),
            (78, 100, 79)
        );
        assert_eq!(PetState::from_snapshot(pet.snapshot()), Some(pet));
    }
}
