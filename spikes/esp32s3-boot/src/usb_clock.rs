const MAX_LINE: usize = b"TIME 253402300799".len();
const MAX_UNIX_SECONDS: u64 = 253_402_300_799; // 9999-12-31 23:59:59 UTC

#[derive(Default)]
pub struct UsbClock {
    line: [u8; MAX_LINE],
    len: usize,
    discarding: bool,
    anchor: Option<(u64, u64)>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Reply {
    Time(Option<u64>),
    Invalid,
}

impl UsbClock {
    pub fn receive(&mut self, byte: u8, uptime_ms: u64) -> Option<Reply> {
        if matches!(byte, b'\n' | b'\r') {
            let reply = if self.discarding {
                Some(Reply::Invalid)
            } else if self.len == 0 {
                None
            } else {
                Some(self.command(uptime_ms))
            };
            self.len = 0;
            self.discarding = false;
            return reply;
        }
        if self.len == self.line.len() {
            self.discarding = true;
        } else {
            self.line[self.len] = byte;
            self.len += 1;
        }
        None
    }

    fn command(&mut self, uptime_ms: u64) -> Reply {
        let line = &self.line[..self.len];
        if line == b"TIME?" {
            return Reply::Time(
                self.anchor
                    .map(|(unix, synced_ms)| unix + uptime_ms.saturating_sub(synced_ms) / 1_000),
            );
        }
        if let Some(digits) = line.strip_prefix(b"TIME ")
            && digits.iter().all(u8::is_ascii_digit)
            && let Ok(text) = core::str::from_utf8(digits)
            && let Ok(unix) = text.parse::<u64>()
            && (1..=MAX_UNIX_SECONDS).contains(&unix)
        {
            self.anchor = Some((unix, uptime_ms));
            Reply::Time(Some(unix))
        } else {
            Reply::Invalid
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn send(clock: &mut UsbClock, message: &[u8], uptime_ms: u64) -> Option<Reply> {
        message
            .iter()
            .filter_map(|&byte| clock.receive(byte, uptime_ms))
            .last()
    }

    #[test]
    fn starts_unset_and_tracks_elapsed_time_from_a_fragmented_sync() {
        let mut clock = UsbClock::default();
        assert_eq!(send(&mut clock, b"TIME?\r\n", 0), Some(Reply::Time(None)));
        assert_eq!(send(&mut clock, b"TIME 176", 1_000), None);
        assert_eq!(
            send(&mut clock, b"0000000\r\n", 1_500),
            Some(Reply::Time(Some(1_760_000_000)))
        );
        assert_eq!(
            send(&mut clock, b"TIME?\n", 3_499),
            Some(Reply::Time(Some(1_760_000_001)))
        );
    }

    #[test]
    fn bad_input_preserves_the_clock_and_recovers_at_the_next_line() {
        let mut clock = UsbClock::default();
        send(&mut clock, b"TIME 1760000000\n", 500);
        for invalid in [
            &b"TIME 123456789012TIME 10\n"[..],
            b"TIME +12\n",
            b"TIME 253402300800\n",
            b"TIME \xff\n",
        ] {
            assert_eq!(send(&mut clock, invalid, 1_000), Some(Reply::Invalid));
        }
        assert_eq!(
            send(&mut clock, b"TIME?\n", 1_500),
            Some(Reply::Time(Some(1_760_000_001)))
        );
    }
}
