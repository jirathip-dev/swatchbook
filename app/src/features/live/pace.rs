use std::time::Duration;

const AHEAD: u32 = 2;
const LIVELY: Duration = Duration::from_millis(700);
const CALM: Duration = Duration::from_millis(40);
const AWAY: Duration = Duration::from_millis(500);
const LOST: Duration = Duration::from_secs(2);
const HIDDEN: Duration = Duration::from_secs(1);

#[derive(Default)]
pub(super) struct Pace {
    open: u32,
    asked: Duration,
    moved: Duration,
    painted: Duration,
    back: Duration,
}

impl Pace {
    pub(super) fn stir(&mut self, now: Duration) {
        self.moved = now;
    }

    pub(super) fn paint(&mut self, came: u32, now: Duration) {
        if now.saturating_sub(self.painted) > HIDDEN {
            self.back = now;
        }
        self.painted = now;
        self.open = self.open.saturating_sub(came);
        if now.saturating_sub(self.asked) > LOST {
            self.open = 0;
        }
    }

    pub(super) fn may_ask(&self) -> bool {
        self.open < AHEAD
    }

    pub(super) fn ask(&mut self, now: Duration) {
        self.open += 1;
        self.asked = now;
    }

    pub(super) fn pause(&self, active: bool, empty: bool, now: Duration) -> Option<Duration> {
        let since = |then| now.saturating_sub(then);
        let lively = active && (empty || since(self.moved) < LIVELY);
        if lively || since(self.back) < LIVELY {
            return None;
        }
        Some(if active { CALM } else { AWAY })
    }
}
