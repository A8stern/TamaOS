#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Direction {
    Left,
    Right,
}

pub(crate) struct Encoder {
    previous: u8,
    steps: i8,
}

impl Encoder {
    pub(crate) fn new(previous: u8) -> Self {
        Self { previous, steps: 0 }
    }

    pub(crate) fn sample(&mut self, next: u8) -> Option<Direction> {
        let previous = core::mem::replace(&mut self.previous, next);
        match (previous, next) {
            (3, 1) | (1, 0) | (0, 2) | (2, 3) => self.steps += 1,
            (3, 2) | (2, 0) | (0, 1) | (1, 3) => self.steps -= 1,
            (a, b) if a == b => return None,
            _ => self.steps = 0,
        }

        // The received encoder has physical detents at both 00 and 11.
        if next == 0 || next == 3 {
            match core::mem::take(&mut self.steps) {
                2 => Some(Direction::Right),
                -2 => Some(Direction::Left),
                _ => None,
            }
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Direction::*, Encoder};

    #[test]
    fn emits_one_event_per_detent_in_both_directions() {
        let mut encoder = Encoder::new(3);
        for (sample, expected) in [
            (1, None),
            (0, Some(Right)),
            (1, None),
            (3, Some(Left)),
            (1, None),
            (0, Some(Right)),
            (2, None),
            (3, Some(Right)),
            (2, None),
            (0, Some(Left)),
            (1, None),
            (3, Some(Left)),
        ] {
            assert_eq!(encoder.sample(sample), expected, "sample {sample:02b}");
        }
    }

    #[test]
    fn ignores_bounce_duplicates_and_skipped_states() {
        let mut encoder = Encoder::new(3);
        for (sample, expected) in [
            (1, None),
            (1, None),
            (3, None),
            (0, None),
            (2, None),
            (1, None),
            (3, None),
            (1, None),
            (0, Some(Right)),
            (1, None),
            (0, None),
        ] {
            assert_eq!(encoder.sample(sample), expected, "sample {sample:02b}");
        }
    }
}
