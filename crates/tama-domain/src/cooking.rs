use crate::ElapsedMillis;

pub const STOVE_READY_MS: u32 = 1_400;
pub const STOVE_BURNS_MS: u32 = 2_400;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ingredient {
    Egg,
    Milk,
    Rice,
    Mushroom,
}

impl Ingredient {
    pub const ALL: [Self; 4] = [Self::Egg, Self::Milk, Self::Rice, Self::Mushroom];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Meal {
    Omelet,
    RicePorridge,
    MushroomRice,
}

impl Meal {
    pub const SATIETY: u8 = 50;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CookingResult {
    Meal(Meal),
    TooSoon,
    Burnt,
    UnknownRecipe,
}

/// Take a pair off the stove after the supplied powered time.
pub fn cook(first: Ingredient, second: Ingredient, elapsed: ElapsedMillis) -> CookingResult {
    use Ingredient::*;
    match elapsed.get() {
        ..STOVE_READY_MS => CookingResult::TooSoon,
        STOVE_BURNS_MS.. => CookingResult::Burnt,
        _ => match (first, second) {
            (Egg, Milk) | (Milk, Egg) => CookingResult::Meal(Meal::Omelet),
            (Milk, Rice) | (Rice, Milk) => CookingResult::Meal(Meal::RicePorridge),
            (Rice, Mushroom) | (Mushroom, Rice) => CookingResult::Meal(Meal::MushroomRice),
            _ => CookingResult::UnknownRecipe,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Ingredient::*;

    #[test]
    fn recipes_are_order_independent_and_other_pairs_are_unknown() {
        let ready = ElapsedMillis::new(STOVE_READY_MS);
        for (first, second, expected) in [
            (Egg, Milk, CookingResult::Meal(Meal::Omelet)),
            (Milk, Rice, CookingResult::Meal(Meal::RicePorridge)),
            (Rice, Mushroom, CookingResult::Meal(Meal::MushroomRice)),
            (Egg, Rice, CookingResult::UnknownRecipe),
            (Egg, Mushroom, CookingResult::UnknownRecipe),
            (Milk, Mushroom, CookingResult::UnknownRecipe),
            (Egg, Egg, CookingResult::UnknownRecipe),
        ] {
            assert_eq!(cook(first, second, ready), expected);
            assert_eq!(cook(second, first, ready), expected);
        }
    }

    #[test]
    fn stove_has_a_half_open_serving_window() {
        for (ms, expected) in [
            (STOVE_READY_MS - 1, CookingResult::TooSoon),
            (STOVE_READY_MS, CookingResult::Meal(Meal::Omelet)),
            (STOVE_BURNS_MS - 1, CookingResult::Meal(Meal::Omelet)),
            (STOVE_BURNS_MS, CookingResult::Burnt),
            (u32::MAX, CookingResult::Burnt),
        ] {
            assert_eq!(cook(Egg, Milk, ElapsedMillis::new(ms)), expected);
        }
    }
}
