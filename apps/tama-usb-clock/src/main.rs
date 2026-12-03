use serialport::{SerialPort, SerialPortType};
use std::{
    env,
    error::Error,
    io::{self, ErrorKind},
    thread,
    time::{Duration, Instant, SystemTime},
};

const IO_TIMEOUT: Duration = Duration::from_millis(100);
const QUERY_TIMEOUT: Duration = Duration::from_millis(750);
const TOLERANCE_SECONDS: u64 = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Clock {
    Unset,
    Time(u64),
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = env::args().skip(1).collect();
    let [serial] = args.as_slice() else {
        return Err("usage: tama-usb-clock --list | USB_SERIAL_NUMBER".into());
    };
    for port in serialport::available_ports()? {
        let SerialPortType::UsbPort(info) = port.port_type else {
            continue;
        };
        if (info.vid, info.pid) != (0x303a, 0x1001) || !port.port_name.starts_with("/dev/cu.") {
            continue;
        }
        let Some(id) = info.serial_number else {
            continue;
        };
        if serial == "--list" {
            println!("{id}\t{}", port.port_name);
        } else if serial.eq_ignore_ascii_case(&id) {
            let mut connection = match serialport::new(&port.port_name, 115_200)
                .preserve_dtr_on_open()
                .timeout(IO_TIMEOUT)
                .open()
            {
                Ok(connection) => connection,
                // launchd retries on its next invocation if another process owns the port.
                Err(error) if error.kind() == serialport::ErrorKind::NoDevice => return Ok(()),
                Err(error) => return Err(error.into()),
            };
            synchronize(connection.as_mut())?;
            break;
        }
    }
    Ok(())
}

fn unix_time() -> Result<u64, Box<dyn Error>> {
    Ok(SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)?
        .as_secs())
}

fn synchronize(port: &mut dyn SerialPort) -> Result<(), Box<dyn Error>> {
    port.clear(serialport::ClearBuffer::Input)?;
    port.write_all(b"\nTIME?\n")?;
    let clock = read_clock(port, |_| true)?;
    let now = unix_time()?;
    if matches!(clock, Clock::Time(seconds) if seconds.abs_diff(now) <= TOLERANCE_SECONDS) {
        return Ok(());
    }

    writeln!(port, "TIME {now}")?;
    // A real query must have advanced beyond the set acknowledgment.
    thread::sleep(Duration::from_millis(1_100));
    port.write_all(b"TIME?\n")?;
    let current = unix_time()?;
    let Clock::Time(verified) = read_clock(
        port,
        |clock| matches!(clock, Clock::Time(seconds) if seconds > now && seconds.abs_diff(current) <= TOLERANCE_SECONDS),
    )?
    else {
        return Err("device clock is unset".into());
    };
    println!("TamaOS USB clock synchronized: {verified}");
    Ok(())
}

fn read_clock(
    port: &mut (impl io::Read + ?Sized),
    accept: impl Fn(Clock) -> bool,
) -> io::Result<Clock> {
    let deadline = Instant::now() + QUERY_TIMEOUT;
    let mut buffer = [0; 64];
    let mut line = Vec::new();
    let mut discarding = false;
    while Instant::now() < deadline {
        match port.read(&mut buffer) {
            Ok(0) => break,
            Ok(count) => {
                for &byte in &buffer[..count] {
                    if byte == b'\n' {
                        if !discarding
                            && let Some(clock) = parse_clock(&line).filter(|c| accept(*c))
                        {
                            return Ok(clock);
                        }
                        line.clear();
                        discarding = false;
                    } else if line.len() == 128 {
                        discarding = true;
                    } else {
                        line.push(byte);
                    }
                }
            }
            Err(error) if matches!(error.kind(), ErrorKind::TimedOut | ErrorKind::Interrupted) => {}
            Err(error) => return Err(error),
        }
    }
    // The device sometimes omits the newline after this fixed token at startup.
    if !discarding && line == b"TAMA_TIME UNSET" && accept(Clock::Unset) {
        return Ok(Clock::Unset);
    }
    Err(io::Error::new(
        ErrorKind::TimedOut,
        "no complete TamaOS clock reply",
    ))
}

fn parse_clock(line: &[u8]) -> Option<Clock> {
    let value = line
        .strip_suffix(b"\r")
        .unwrap_or(line)
        .strip_prefix(b"TAMA_TIME ")?;
    if value == b"UNSET" {
        return Some(Clock::Unset);
    }
    if !value.iter().all(u8::is_ascii_digit) {
        return None;
    }
    Some(Clock::Time(std::str::from_utf8(value).ok()?.parse().ok()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_only_clock_frames() {
        assert_eq!(parse_clock(b"TAMA_TIME UNSET"), Some(Clock::Unset));
        assert_eq!(
            parse_clock(b"TAMA_TIME 1796306635\r"),
            Some(Clock::Time(1_796_306_635))
        );
        assert_eq!(parse_clock(b"boot log: TAMA_TIME 123"), None);
        assert_eq!(parse_clock(b"TAMA_TIME INVALID"), None);
        assert_eq!(parse_clock(b"TAMA_TIME +12"), None);
    }

    #[test]
    fn skips_stale_and_truncated_acknowledgments() {
        let mut bytes = &b"TAMA_TIME 6635\nTAMA_TIME 1796306635\nTAMA_TIME 1796306636\n"[..];
        assert_eq!(
            read_clock(&mut bytes, |clock| matches!(clock, Clock::Time(s) if (1_796_306_636..=1_796_306_641).contains(&s))).unwrap(),
            Clock::Time(1_796_306_636)
        );
    }

    #[test]
    fn only_unset_can_be_read_without_terminator() {
        assert_eq!(
            read_clock(&mut &b"TAMA_TIME UNSET"[..], |_| true).unwrap(),
            Clock::Unset
        );
        assert!(read_clock(&mut &b"TAMA_TIME 1796306"[..], |_| true).is_err());
    }
}
