#[cfg(target_os = "macos")]
mod mcp;
#[cfg(target_os = "macos")]
mod scenario;

#[cfg(not(target_os = "macos"))]
fn main() -> std::process::ExitCode {
    eprintln!("tama-test is available on macOS");
    std::process::ExitCode::FAILURE
}

#[cfg(target_os = "macos")]
fn main() -> std::process::ExitCode {
    use std::{env, fs::File, io, io::Write, process::ExitCode};

    fn run() -> Result<bool, Box<dyn std::error::Error>> {
        let mut args = env::args_os().skip(1);
        match args.next().as_deref().and_then(|arg| arg.to_str()) {
            Some("mcp") if args.next().is_none() => {
                mcp::serve(io::stdin().lock(), io::stdout().lock())?;
                Ok(true)
            }
            Some("run") => {
                let mut cases = Vec::new();
                for path in args {
                    use io::Read;
                    let mut data = Vec::new();
                    File::open(&path)?
                        .take(scenario::MAX_MESSAGE + 1)
                        .read_to_end(&mut data)?;
                    if data.len() as u64 > scenario::MAX_MESSAGE {
                        return Err("scenario file exceeds 1 MiB".into());
                    }
                    let batch: scenario::Batch = serde_json::from_slice(&data)?;
                    scenario::validate_case_count(batch.scenarios.len())?;
                    cases.extend(batch.scenarios);
                    scenario::validate_case_count(cases.len())?;
                }
                let summary = scenario::Batch { scenarios: cases }.run()?;
                let mut output = io::stdout().lock();
                serde_json::to_writer(&mut output, &summary)?;
                writeln!(output)?;
                Ok(summary.failures.is_empty())
            }
            _ => Err("usage: tama-test run <batch.json>... | tama-test mcp".into()),
        }
    }

    match run() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(2)
        }
    }
}
