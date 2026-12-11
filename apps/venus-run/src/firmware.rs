use serde::Deserialize;
use serialport::SerialPortType;
use std::{
    error::Error,
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

const API: &str = "https://api.github.com/repos/A8stern/TamaOS";
const ELF: &str = "tamaos-esp32s3.elf";
const TABLE: &str = "partitions.csv";
type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Board {
    pub port: String,
    serial: String,
}

pub fn boards() -> Result<Vec<Board>> {
    let mut boards = Vec::new();
    for port in serialport::available_ports()? {
        let SerialPortType::UsbPort(info) = port.port_type else {
            continue;
        };
        // Same native USB identity as tama-usb-clock.
        if (info.vid, info.pid) == (0x303a, 0x1001) && port.port_name.starts_with("/dev/cu.") {
            if let Some(serial) = info.serial_number {
                boards.push(Board {
                    port: port.port_name,
                    serial,
                });
            }
        }
    }
    boards.sort_by(|left, right| left.port.cmp(&right.port));
    Ok(boards)
}

#[derive(Deserialize)]
struct MainRef {
    object: Commit,
}

#[derive(Deserialize)]
struct Commit {
    sha: String,
}

#[derive(Deserialize)]
struct Runs {
    workflow_runs: Vec<Run>,
}

#[derive(Deserialize)]
struct Run {
    head_sha: String,
    head_branch: String,
    event: String,
    conclusion: Option<String>,
}

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    target_commitish: String,
    draft: bool,
    assets: Vec<Asset>,
}

#[derive(Deserialize)]
struct Asset {
    name: String,
    digest: Option<String>,
}

fn valid_hex(value: &str, len: usize) -> bool {
    value.len() == len
        && value
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

fn validate_commit(commit: Commit) -> Result<String> {
    if !valid_hex(&commit.sha, 40) {
        return Err("GitHub returned an invalid commit SHA.".into());
    }
    Ok(commit.sha)
}

fn curl(url: &str, limit: u64) -> Command {
    let mut command = Command::new("/usr/bin/curl");
    command.args([
        "-q",
        "-fsSL",
        "--proto",
        "=https",
        "--proto-redir",
        "=https",
        "--connect-timeout",
        "10",
        "--max-time",
        "75",
        "--max-filesize",
    ]);
    command.arg(limit.to_string()).arg(url);
    command
}

pub fn checked(output: Output, action: &str) -> Result<Vec<u8>> {
    if output.status.success() {
        return Ok(output.stdout);
    }
    let stderr = String::from_utf8_lossy(&output.stderr);
    let stdout = String::from_utf8_lossy(&output.stdout);
    let details = if stderr.trim().is_empty() {
        stdout.trim()
    } else {
        stderr.trim()
    };
    Err(format!("{action}: {details}").into())
}

fn github<T: serde::de::DeserializeOwned>(endpoint: &str) -> Result<T> {
    let url = format!("{API}/{endpoint}");
    let bytes = checked(curl(&url, 2_000_000).output()?, "GitHub request failed")?;
    Ok(serde_json::from_slice(&bytes)?)
}

fn main_sha() -> Result<String> {
    let main: MainRef = github("git/ref/heads/main")?;
    validate_commit(main.object)
}

fn ci_passed(runs: Runs, sha: &str) -> bool {
    runs.workflow_runs.into_iter().any(|run| {
        run.head_sha == sha
            && run.head_branch == "main"
            && run.event == "push"
            && run.conclusion.as_deref() == Some("success")
    })
}

pub fn verified_main() -> Result<String> {
    let sha = main_sha()?;
    let runs = github(&format!(
        "actions/workflows/ci.yml/runs?branch=main&event=push&head_sha={sha}&status=success&per_page=10"
    ))?;
    if !ci_passed(runs, &sha) {
        return Err(format!(
            "CI for main {} is not green yet. Try again after CI finishes.",
            &sha[..12]
        )
        .into());
    }
    Ok(sha)
}

struct DownloadDir(PathBuf);

impl DownloadDir {
    fn new() -> Result<Self> {
        let template = std::env::temp_dir().join("venus-run.XXXXXXXX");
        let bytes = checked(
            Command::new("/usr/bin/mktemp")
                .arg("-d")
                .arg(template)
                .output()?,
            "Could not create download directory",
        )?;
        Ok(Self(PathBuf::from(String::from_utf8(bytes)?.trim_end())))
    }
}

impl Drop for DownloadDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn asset_digest<'a>(release: &'a Release, name: &str) -> Result<&'a str> {
    release
        .assets
        .iter()
        .find(|asset| asset.name == name)
        .and_then(|asset| asset.digest.as_deref())
        .and_then(|digest| digest.strip_prefix("sha256:"))
        .filter(|digest| valid_hex(digest, 64))
        .ok_or_else(|| format!("GitHub has no verified {name} for this build.").into())
}

fn download(release: &Release, name: &str, dir: &Path, limit: u64) -> Result<()> {
    let digest = asset_digest(release, name)?;
    let path = dir.join(name);
    let url = format!(
        "https://github.com/A8stern/TamaOS/releases/download/{}/{name}",
        release.tag_name
    );
    checked(
        curl(&url, limit).arg("-o").arg(&path).output()?,
        "Firmware download failed",
    )?;
    let actual = checked(
        Command::new("/usr/bin/shasum")
            .args(["-a", "256"])
            .arg(&path)
            .output()?,
        "Could not hash the download",
    )?;
    if String::from_utf8(actual)?.split_whitespace().next() != Some(digest) {
        return Err(format!("Checksum mismatch for {name}.").into());
    }
    Ok(())
}

fn expected_flash_size(info: &str) -> bool {
    info.lines()
        .filter_map(|line| line.strip_prefix("Flash size:"))
        .any(|value| {
            value
                .split_whitespace()
                .collect::<String>()
                .eq_ignore_ascii_case("16MB")
        })
}

pub fn flash(resources: &Path, board: &Board, progress: impl Fn(String)) -> Result<String> {
    let sha = verified_main()?;
    let short = &sha[..12];
    progress(format!("Downloading main {short}…"));
    let tag = format!("firmware-{sha}");
    let release: Release = github(&format!("releases/tags/{tag}"))
        .map_err(|error| format!("Build {short} is not available for download. {error}"))?;
    if release.draft || release.tag_name != tag || release.target_commitish != sha {
        return Err("The firmware release does not match the main commit.".into());
    }
    let dir = DownloadDir::new()?;
    download(&release, ELF, &dir.0, 40_000_000)?;
    download(&release, TABLE, &dir.0, 4096)?;

    if fs::read_to_string(dir.0.join(TABLE))?
        != include_str!("../../../spikes/esp32s3-boot/partitions.csv")
    {
        return Err(
            "The build uses a different flash layout. Check save migration before updating.".into(),
        );
    }
    if main_sha()? != sha {
        return Err("Main changed while downloading. Start again for the newest build.".into());
    }
    if !boards()?.contains(board) {
        return Err("The selected ESP32-S3 disconnected. Reconnect it and try again.".into());
    }
    progress("Checking the connected ESP32-S3…".into());
    let info = checked(
        Command::new(resources.join("espflash"))
            .args([
                "-S",
                "board-info",
                "--non-interactive",
                "--chip",
                "esp32s3",
                "--before",
                "usb-reset",
                "--port",
            ])
            .arg(&board.port)
            .output()?,
        "Could not identify the ESP32-S3",
    )?;
    if !expected_flash_size(&String::from_utf8(info)?) {
        return Err("Venus Run needs an ESP32-S3 with 16 MB of flash.".into());
    }
    if !boards()?.contains(board) {
        return Err("The selected ESP32-S3 disconnected. Reconnect it and try again.".into());
    }
    progress(format!(
        "Flashing main {short}… Keep the USB cable connected."
    ));
    checked(
        Command::new(resources.join("espflash"))
            .args([
                "-S",
                "flash",
                "--non-interactive",
                "--chip",
                "esp32s3",
                "--flash-size",
                "16mb",
                "--flash-mode",
                "dio",
                "--flash-freq",
                "40mhz",
                "--before",
                "usb-reset",
                "--port",
            ])
            .arg(&board.port)
            .arg("--partition-table")
            .arg(dir.0.join(TABLE))
            .arg(dir.0.join(ELF))
            .output()?,
        "ESP32-S3 flash failed",
    )?;
    Ok(format!("Flashed main {short}. The ESP32-S3 was reset."))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_successful_push_of_the_exact_main_commit_qualifies() {
        let make_run = |head_sha: &str, event: &str, conclusion: &str| Run {
            head_sha: head_sha.into(),
            head_branch: "main".into(),
            event: event.into(),
            conclusion: Some(conclusion.into()),
        };
        assert!(!ci_passed(
            Runs {
                workflow_runs: vec![
                    make_run("other", "push", "success"),
                    make_run("current", "pull_request", "success"),
                    make_run("current", "push", "failure"),
                ]
            },
            "current"
        ));
        assert!(ci_passed(
            Runs {
                workflow_runs: vec![make_run("current", "push", "success"),]
            },
            "current"
        ));
    }

    #[test]
    fn rejects_boards_without_the_expected_flash_size() {
        assert!(expected_flash_size(
            "Chip type: ESP32-S3
Flash size: 16 MB
"
        ));
        assert!(!expected_flash_size(
            "Chip type: ESP32-S3
Flash size: 8MB
"
        ));
        assert!(!expected_flash_size(
            "Chip type: ESP32-S3
"
        ));
    }

    #[test]
    fn missing_or_non_sha256_asset_digest_fails_closed() {
        let mut release = Release {
            tag_name: String::new(),
            target_commitish: String::new(),
            draft: false,
            assets: vec![Asset {
                name: ELF.into(),
                digest: Some("sha1:123".into()),
            }],
        };
        assert!(asset_digest(&release, TABLE).is_err());
        assert!(asset_digest(&release, ELF).is_err());
        let hash = "2".repeat(64);
        release.assets[0].digest = Some(format!("sha256:{hash}"));
        assert_eq!(asset_digest(&release, ELF).unwrap(), hash);
    }
}
