use std::collections::{BTreeMap, BTreeSet};
use std::hash::{BuildHasher, RandomState};

use super::content::{ITEMS, Line, PLACES, Place, QUESTS, ROLLS, Reply, Roll, Step, TALKS, Talk};

#[derive(Clone, Copy, Debug)]
pub(crate) enum When {
    Knows(&'static str),
    Has(&'static str),
    Least(&'static str, i64),
    Not(&'static Self),
    Any(&'static [Self]),
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum Then {
    Learn(&'static str),
    Set(&'static str, i64),
    Give(&'static str),
    Take(&'static str),
    End(&'static str),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct World {
    pub(crate) place: &'static str,
    pub(crate) talk: Option<(&'static str, &'static str)>,
    pub(crate) ending: Option<&'static str>,
    facts: BTreeMap<&'static str, i64>,
    bag: BTreeSet<&'static str>,
    taken: BTreeSet<&'static str>,
}

impl World {
    pub(crate) fn new() -> Self {
        Self {
            place: "lighthouse",
            talk: None,
            ending: None,
            facts: BTreeMap::new(),
            bag: BTreeSet::new(),
            taken: BTreeSet::new(),
        }
    }

    pub(crate) fn holds(&self, when: &[When]) -> bool {
        when.iter().all(|when| match when {
            When::Knows(fact) => self.value(fact) > 0,
            When::Least(fact, least) => self.value(fact) >= *least,
            When::Has(item) => self.bag.contains(item),
            When::Not(other) => !self.holds(std::slice::from_ref(*other)),
            When::Any(others) => others
                .iter()
                .any(|one| self.holds(std::slice::from_ref(one))),
        })
    }

    fn happens(&mut self, then: &[Then]) {
        for then in then {
            match then {
                Then::Learn(fact) => self.know(fact, 1),
                Then::Set(fact, value) => self.know(fact, *value),
                Then::Give(item) => drop(self.bag.insert(item)),
                Then::Take(item) => drop(self.bag.remove(item)),
                Then::End(ending) => self.ending = Some(ending),
            }
        }
    }

    pub(crate) fn place(&self) -> Option<&'static Place> {
        PLACES.iter().find(|place| place.id == self.place)
    }

    pub(crate) fn bag(&self) -> impl Iterator<Item = &'static str> {
        let items = ITEMS.iter().map(|item| item.id);
        items.filter(|item| self.bag.contains(item))
    }

    pub(crate) fn lies(&self) -> impl Iterator<Item = &'static str> {
        let lies = self.place().map_or(&[][..], |place| place.lies);
        lies.iter()
            .copied()
            .filter(|item| !self.taken.contains(item))
    }

    pub(crate) fn pick(&mut self, item: &'static str) {
        if self.lies().any(|own| own == item) {
            self.taken.insert(item);
            self.bag.insert(item);
        }
    }

    pub(crate) fn roads(&self) -> impl Iterator<Item = &'static str> {
        let roads = self.place().map_or(&[][..], |place| place.roads);
        let open = roads.iter().filter(|(_, when)| self.holds(when));
        open.map(|(to, _)| *to)
    }

    #[cfg(feature = "dev")]
    pub(crate) fn reaches(&self, to: &str) -> bool {
        let mut known = BTreeSet::from([self.place]);
        while !known.contains(to) {
            let roads = PLACES.iter().filter(|place| known.contains(place.id));
            let open = roads.flat_map(|place| place.roads);
            let open = open.filter(|(_, when)| self.holds(when)).map(|(to, _)| *to);
            let new: BTreeSet<_> = open.filter(|to| !known.contains(to)).collect();
            if new.is_empty() {
                return false;
            }
            known.extend(new);
        }
        true
    }

    pub(crate) fn value(&self, fact: &str) -> i64 {
        self.facts.get(fact).copied().unwrap_or(0)
    }

    pub(crate) fn know(&mut self, fact: &'static str, value: i64) {
        self.facts.insert(fact, value);
        self.facts.retain(|_, value| *value != 0);
    }

    #[cfg(feature = "dev")]
    pub(crate) fn carry(&mut self, item: &'static str, on: bool) {
        if on {
            self.bag.insert(item);
        } else {
            self.bag.remove(item);
        }
    }

    pub(crate) fn go(&mut self, to: &'static str) {
        if self.roads().any(|own| own == to) {
            self.place = to;
            self.talk = None;
        }
    }

    pub(crate) fn talks(&self) -> impl Iterator<Item = &'static Talk> {
        let here = TALKS.iter().filter(|talk| talk.at == self.place);
        here.filter(|talk| self.holds(talk.when))
    }

    pub(crate) fn begin(&mut self, talk: &'static Talk) {
        self.talk = talk.lines.first().map(|line| (talk.id, line.id));
    }

    pub(crate) fn line(&self) -> Option<(&'static Talk, &'static Line)> {
        let (talk, line) = self.talk?;
        let talk = TALKS.iter().find(|own| own.id == talk)?;
        Some((talk, talk.lines.iter().find(|own| own.id == line)?))
    }

    pub(crate) fn replies(&self) -> impl Iterator<Item = &'static Reply> {
        let replies = self.line().map_or(&[][..], |(_, line)| line.replies);
        replies.iter().filter(|reply| self.holds(reply.when))
    }

    pub(crate) fn answer(&mut self, reply: &'static Reply) {
        let Some((talk, line)) = self.line() else {
            return;
        };
        let rolls: Vec<_> = rolls([talk.id, line.id, reply.id]).collect();
        if let Some(roll) = rolls.get(die(rolls.len())) {
            return self.fall(roll);
        }
        self.happens(reply.then);
        self.talk = (!reply.to.is_empty()).then_some((talk.id, reply.to));
    }

    pub(crate) fn fall(&mut self, roll: &'static Roll) {
        let [talk, line, _] = roll.reply;
        if self.talk == Some((talk, line)) {
            self.happens(roll.then);
            self.talk = Some((talk, roll.to));
        }
    }

    pub(crate) fn tasks(&self) -> impl Iterator<Item = &'static Step> {
        let begun = QUESTS.iter().filter(|quest| self.value(quest.from) > 0);
        begun.filter_map(|quest| {
            let done = |step: &&Step| self.holds(step.done);
            if quest.steps.last().is_some_and(|step| done(&step)) {
                return None;
            }
            quest.steps.iter().find(|step| !done(step))
        })
    }
}

pub(crate) fn rolls(reply: [&str; 3]) -> impl Iterator<Item = &'static Roll> {
    ROLLS.iter().filter(move |roll| roll.reply == reply)
}

fn die(sides: usize) -> usize {
    let thrown = usize::try_from(RandomState::new().hash_one(0) >> 40).unwrap_or(0);
    thrown.checked_rem(sides).unwrap_or(0)
}

#[cfg(test)]
mod tests;
