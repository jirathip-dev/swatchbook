use std::collections::VecDeque;
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use super::Asked;

#[derive(Debug, Default)]
pub(super) struct Waiting {
    line: Mutex<VecDeque<Asked>>,
    came: Condvar,
}

fn same_thing(one: &Asked, other: &Asked) -> bool {
    matches!((one, other), (Asked::View(one), Asked::View(other)) if one.at == other.at)
}

impl Waiting {
    fn line(&self) -> MutexGuard<'_, VecDeque<Asked>> {
        self.line.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(super) fn put(&self, asked: Asked) {
        let mut line = self.line();
        if let Some(older) = line.iter_mut().find(|older| same_thing(older, &asked)) {
            *older = asked;
        } else {
            line.push_back(asked);
        }
        self.came.notify_one();
    }

    pub(super) fn next(&self) -> Option<Asked> {
        self.line().pop_front()
    }

    pub(super) fn wait(&self, longest: Duration) -> Option<Asked> {
        let line = self.line();
        let waited = self
            .came
            .wait_timeout_while(line, longest, |line| line.is_empty());
        waited.unwrap_or_else(PoisonError::into_inner).0.pop_front()
    }
}

#[cfg(test)]
mod tests;
