use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use tama_domain::{ElapsedMillis, InputEvent};
use tama_ui::Game;

pub const MAX_MESSAGE: u64 = 1024 * 1024;
const MAX_CASES: usize = 64;
const MAX_STEPS: usize = 1024;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Batch {
    pub scenarios: Vec<Scenario>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scenario {
    name: String,
    #[serde(default)]
    resident: usize,
    steps: Vec<Step>,
}

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub enum Step {
    Press { key: Key },
    Tick { ms: u32 },
    Expect { state: Map<String, Value> },
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Key {
    Left,
    Right,
    Confirm,
    Back,
    Care,
    Rooms,
    Visit,
}

#[derive(Serialize)]
pub struct Summary {
    passed: usize,
    pub failures: Vec<CaseFailure>,
}

#[derive(Serialize)]
pub struct CaseFailure {
    case: usize,
    name: String,
    #[serde(flatten)]
    failure: StepFailure,
}

#[derive(Serialize)]
pub struct StepFailure {
    step: usize,
    expected: Map<String, Value>,
    actual: Value,
}

pub fn state(game: &Game) -> Value {
    let needs = game.needs();
    json!({
        "screen": game.screen_name(),
        "resident": game.active_resident(),
        "room": game.active_room(),
        "satiety": needs.satiety(),
        "mood": needs.mood(),
        "cleanliness": needs.cleanliness()
    })
}

pub fn new_game(resident: usize) -> Result<Game, String> {
    Game::new_with_resident(resident).ok_or_else(|| format!("unknown resident index {resident}"))
}

pub fn validate_case_count(count: usize) -> Result<(), String> {
    if (1..=MAX_CASES).contains(&count) {
        Ok(())
    } else {
        Err(format!("batch must contain 1–{MAX_CASES} scenarios"))
    }
}

pub fn validate_steps(steps: &[Step]) -> Result<(), String> {
    if steps.len() <= MAX_STEPS {
        Ok(())
    } else {
        Err(format!("sequence exceeds {MAX_STEPS} steps"))
    }
}

pub fn execute(game: &mut Game, steps: Vec<Step>) -> Result<Value, StepFailure> {
    for (index, step) in steps.into_iter().enumerate() {
        match step {
            Step::Press { key } => game.input(match key {
                Key::Left => InputEvent::RotateLeft,
                Key::Right => InputEvent::RotateRight,
                Key::Confirm => InputEvent::Confirm,
                Key::Back => InputEvent::Back,
                Key::Care => InputEvent::OpenCare,
                Key::Rooms => InputEvent::OpenRooms,
                Key::Visit => InputEvent::Visit,
            }),
            Step::Tick { ms } => game.input(InputEvent::Tick(ElapsedMillis::new(ms))),
            Step::Expect { state: expected } => {
                let actual = state(game);
                if expected.is_empty()
                    || expected
                        .iter()
                        .any(|(key, value)| actual.get(key) != Some(value))
                {
                    return Err(StepFailure {
                        step: index + 1,
                        expected,
                        actual,
                    });
                }
            }
        }
    }
    Ok(state(game))
}

impl Batch {
    pub fn run(self) -> Result<Summary, String> {
        validate_case_count(self.scenarios.len())?;
        let mut summary = Summary {
            passed: 0,
            failures: Vec::new(),
        };
        for (index, case) in self.scenarios.into_iter().enumerate() {
            validate_steps(&case.steps)?;
            if case.name.is_empty() || case.name.chars().count() > 100 {
                return Err(format!(
                    "case {} requires a 1–100 character name",
                    index + 1
                ));
            }
            if !case
                .steps
                .iter()
                .any(|step| matches!(step, Step::Expect { .. }))
            {
                return Err(format!("case {} requires an assertion", index + 1));
            }
            let mut game = new_game(case.resident)?;
            match execute(&mut game, case.steps) {
                Ok(_) => summary.passed += 1,
                Err(failure) => summary.failures.push(CaseFailure {
                    case: index + 1,
                    name: case.name,
                    failure,
                }),
            }
        }
        Ok(summary)
    }
}
