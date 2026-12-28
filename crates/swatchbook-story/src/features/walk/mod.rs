use swatchbook::{Book, Reference};

use crate::{Fact, Outcome, World};

/// A person's way through the story, one choice at a time, with a way back.
#[derive(Clone, Debug)]
pub struct Walk<W> {
    kinds: Vec<String>,
    world: W,
    at: Option<Reference>,
    steps: Vec<Step<W>>,
}

#[derive(Clone, Debug)]
struct Step<W> {
    chosen: Option<Reference>,
    world: W,
    at: Option<Reference>,
}

/// Something that can be chosen here, and whether the game lets it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choice {
    pub to: Reference,
    pub open: bool,
    /// The ways it can end, if the game rolls for it.
    pub outcomes: Vec<Outcome>,
}

/// A fact with the least and the most that a person can set it to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dial {
    pub of: Reference,
    pub value: i64,
    pub least: i64,
    pub most: i64,
}

impl<W: World + Clone> Walk<W> {
    /// Starts outside any talk. The kinds are those that a person can step into, such as `talk`.
    pub fn new<'a>(world: W, kinds: impl IntoIterator<Item = &'a str>) -> Self {
        Self {
            kinds: kinds.into_iter().map(ToOwned::to_owned).collect(),
            world,
            at: None,
            steps: Vec::new(),
        }
    }

    /// The line or the ending this is at, or nothing between two talks.
    pub fn at(&self) -> Option<&Reference> {
        self.at.as_ref()
    }

    /// The replies to a line, or every talk between two talks. The game says which are open.
    pub fn choices(&self, book: &Book) -> Vec<Choice> {
        let talks = self.kinds.iter().flat_map(|kind| book.of(kind));
        let talks = || talks.map(|(at, _)| at.clone()).collect();
        let all: Vec<_> = self.at().map_or_else(talks, |at| replies(book, at));
        let choice = |to| Choice {
            open: self.world.open(&to),
            outcomes: self.world.outcomes(&to),
            to,
        };
        all.into_iter().map(choice).collect()
    }

    /// Takes a choice, unless the game keeps it shut. If it rolls, the game rolls.
    pub fn choose(&mut self, to: &Reference) -> bool {
        if !self.world.open(to) {
            return false;
        }
        self.keep(Some(to.clone()));
        self.at = self.world.choose(to);
        true
    }

    /// Takes a choice that rolls, and lets it end like this. It refuses an outcome that the game does not name.
    pub fn choose_as(&mut self, to: &Reference, outcome: &str) -> bool {
        let known = self.world.outcomes(to);
        if !self.world.open(to) || known.iter().all(|own| own.id != outcome) {
            return false;
        }
        self.keep(Some(to.clone()));
        self.at = self.world.choose_as(to, outcome);
        true
    }

    /// Leaves a talk where it is, or an ending.
    pub fn leave(&mut self) {
        if self.at.is_some() {
            self.keep(None);
            self.world.leave();
            self.at = None;
        }
    }

    /// Changes what the story remembers, to see what it opens. The walk stays on its line.
    pub fn set(&mut self, of: &Reference, value: i64) {
        self.keep(None);
        self.world.set(of, value);
        if let Some(at) = &self.at {
            self.world.resume(at);
        }
    }

    pub fn facts(&self) -> Vec<Fact> {
        self.world.facts()
    }

    /// The facts, one kind after another, with how far each can be set.
    pub fn dials(&self) -> Vec<Dial> {
        let dial = |fact: Fact| Dial {
            least: self.world.least(&fact.of),
            of: fact.of,
            value: fact.value,
            most: fact.most,
        };
        let mut dials: Vec<_> = self.facts().into_iter().map(dial).collect();
        let mut kinds: Vec<String> = Vec::new();
        for kind in dials.iter().map(|dial| dial.of.kind()) {
            if !kinds.iter().any(|own| own == kind) {
                kinds.push(kind.to_owned());
            }
        }
        dials.sort_by_key(|dial| kinds.iter().position(|own| own == dial.of.kind()));
        dials
    }

    /// Undoes the last choice or change.
    pub fn back(&mut self) -> bool {
        let Some(step) = self.steps.pop() else {
            return false;
        };
        (self.world, self.at) = (step.world, step.at);
        true
    }

    /// Goes back to where the walk began.
    pub fn start_over(&mut self) {
        while self.back() {}
    }

    /// Whether there is something to undo.
    pub fn began(&self) -> bool {
        !self.steps.is_empty()
    }

    /// Every talk and reply chosen so far.
    pub fn path(&self) -> impl Iterator<Item = &Reference> {
        self.steps.iter().filter_map(|step| step.chosen.as_ref())
    }

    fn keep(&mut self, chosen: Option<Reference>) {
        self.steps.push(Step {
            chosen,
            world: self.world.clone(),
            at: self.at.clone(),
        });
    }
}

pub(crate) fn replies(book: &Book, at: &Reference) -> Vec<Reference> {
    let parts = book.get(at).into_iter().flat_map(|line| &line.parts);
    parts.map(|part| at.part(&part.name)).collect()
}

#[cfg(test)]
pub(crate) mod tests;
