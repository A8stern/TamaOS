const COOLDOWN_MS: u32 = 600_000;

#[derive(Default)]
enum Invitation {
    #[default]
    None,
    Washing(u32),
    Pending,
}

pub(crate) struct Doorstep {
    cooldown_ms: u32,
    invitation: Invitation,
    last_repeat: Option<u8>,
}

impl Default for Doorstep {
    fn default() -> Self {
        Self {
            cooldown_ms: COOLDOWN_MS,
            invitation: Invitation::None,
            last_repeat: None,
        }
    }
}

impl Doorstep {
    pub(crate) fn advance(&mut self, ms: u32) {
        self.cooldown_ms = self.cooldown_ms.saturating_sub(ms);
        if let Invitation::Washing(remaining) = &mut self.invitation {
            *remaining = remaining.saturating_sub(ms);
            if *remaining == 0 {
                self.invitation = Invitation::Pending;
            }
        }
    }

    pub(crate) fn wash(&mut self, duration_ms: u32) {
        if !matches!(self.invitation, Invitation::Pending) {
            self.invitation = Invitation::Washing(duration_ms);
        }
    }

    pub(crate) fn ready(&self) -> bool {
        self.cooldown_ms == 0 && matches!(self.invitation, Invitation::Pending)
    }

    pub(crate) fn visitor(&self, unlocked: u8, roster_size: u8, active: u8) -> u8 {
        if unlocked < roster_size {
            return unlocked;
        }
        let next = (self.last_repeat.unwrap_or(active) + 1) % roster_size;
        if next == active {
            (next + 1) % roster_size
        } else {
            next
        }
    }

    pub(crate) fn greet(&mut self, visitor: u8, unlocked: &mut u8) {
        if visitor == *unlocked {
            *unlocked += 1;
        } else {
            self.last_repeat = Some(visitor);
        }
        self.dismiss();
    }

    pub(crate) fn dismiss(&mut self) {
        self.cooldown_ms = COOLDOWN_MS;
        self.invitation = Invitation::None;
    }
}

#[cfg(test)]
mod tests;
