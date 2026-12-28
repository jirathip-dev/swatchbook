use std::time::Duration;

const AHEAD: u64 = 2;
const LIVELY: Duration = Duration::from_millis(700);
const CALM: Duration = Duration::from_millis(40);
const AWAY: Duration = Duration::from_millis(500);
const LOST: Duration = Duration::from_secs(2);
const HIDDEN: Duration = Duration::from_secs(1);

#[derive(Default)]
pub(super) struct Pace {
    number: u64,
    answered: u64,
    asked: Duration,
    moved: Duration,
    painted: Duration,
    back: Duration,
}

impl Pace {
    pub(super) fn stir(&mut self, now: Duration) {
        self.moved = now;
    }

    pub(super) fn paint(&mut self, came: Option<u64>, now: Duration) {
        if now.saturating_sub(self.painted) > HIDDEN {
            self.back = now;
        }
        self.painted = now;
        self.answered = self.answered.max(came.unwrap_or(0));
        if now.saturating_sub(self.asked) > LOST {
            self.answered = self.number;
        }
    }

    pub(super) fn may_ask(&self) -> bool {
        self.number.saturating_sub(self.answered) < AHEAD
    }

    pub(super) fn ask(&mut self, now: Duration) -> u64 {
        self.number += 1;
        self.asked = now;
        self.number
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
