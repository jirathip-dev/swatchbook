use std::collections::{BTreeSet, VecDeque};

use swatchbook::{Book, Reference};

use crate::features::walk::replies;
use crate::{Fact, World};

/// The gap that [`Survey::report`] adds.
pub const NEVER: &str = "Never happens";

/// Every way through the story, tried by the game's own rules.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Survey {
    /// The talks, lines, replies and endings that some way comes to.
    pub seen: BTreeSet<Reference>,
    /// Whether it tried every way before it came to its limit.
    pub whole: bool,
}

/// Tries every choice from here on, and stops after so many different states of the story.
pub fn survey<'a, W: World + Clone>(
    book: &Book,
    world: &W,
    kinds: impl IntoIterator<Item = &'a str>,
    limit: usize,
) -> Survey {
    let kinds = kinds.into_iter().flat_map(|kind| book.of(kind));
    let talks: Vec<_> = kinds.map(|(at, _)| at.clone()).collect();
    let mut seen = BTreeSet::new();
    let mut known: BTreeSet<(Vec<Fact>, Option<Reference>)> = BTreeSet::new();
    let mut next = VecDeque::from([(world.clone(), None::<Reference>)]);
    while let Some((world, at)) = next.pop_front() {
        if !known.insert((world.facts(), at.clone())) {
            continue;
        }
        if known.len() > limit {
            return Survey { seen, whole: false };
        }
        let choices = at.as_ref().map(|at| replies(book, at));
        for choice in choices.as_ref().unwrap_or(&talks) {
            if world.open(choice) {
                seen.insert(choice.clone());
                for (then, to) in ends(&world, choice) {
                    seen.extend(to.clone());
                    next.push_back((then, to));
                }
            }
        }
        if at.is_some() && choices.is_none_or(|choices| choices.is_empty()) {
            let mut out = world;
            out.leave();
            next.push_back((out, None));
        }
    }
    Survey { seen, whole: true }
}

fn ends<W: World + Clone>(world: &W, choice: &Reference) -> Vec<(W, Option<Reference>)> {
    let after = |choose: &dyn Fn(&mut W) -> Option<Reference>| {
        let mut then = world.clone();
        let to = choose(&mut then);
        (then, to)
    };
    let outcomes = world.outcomes(choice);
    if outcomes.is_empty() {
        return vec![after(&|then| then.choose(choice))];
    }
    let each = outcomes.iter();
    each.map(|own| after(&|then| then.choose_as(choice, &own.id)))
        .collect()
}

impl Survey {
    /// Adds a gap for everything in these kinds that no way comes to. Without the whole story it can't say.
    pub fn report<'a>(&self, book: &mut Book, kinds: impl IntoIterator<Item = &'a str>) {
        if !self.whole {
            return;
        }
        let mut never = Vec::new();
        for (home, _) in kinds.into_iter().flat_map(|kind| book.of(kind)) {
            let parts = book.parts(home).map(|(at, _)| at);
            let lost: BTreeSet<_> = parts.filter(|at| !self.seen.contains(at)).collect();
            let top = |at: &&Reference| at.whole().is_none_or(|whole| !lost.contains(&whole));
            never.extend(lost.iter().filter(top).cloned());
        }
        for at in never {
            book.report(at, NEVER, "No way through the story comes to it");
        }
    }
}

#[cfg(test)]
mod tests;
