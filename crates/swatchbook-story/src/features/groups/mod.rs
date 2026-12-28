use std::collections::{BTreeMap, BTreeSet};

use swatchbook::{Book, Reference};

use crate::Map;
use crate::features::map::Roads;

/// The kind in the reference of a group.
pub const BESIDE: &str = "group";

/// A chapter or a place of the story, with all that belongs to it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group {
    pub at: Reference,
    pub name: String,
    pub stops: Vec<Reference>,
}

/// The groups of a map in the game's order, and how many roads go from one to another.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Groups {
    pub all: Vec<Group>,
    pub roads: BTreeMap<(Reference, Reference), usize>,
}

impl Groups {
    /// Whatever has no group of its own stands with its kind, after the others.
    #[must_use]
    pub fn new(book: &Book, map: &Map) -> Self {
        let mut groups = Self::default();
        let own = |at: &Reference| book.get(at).map_or("", |entry| entry.group.as_str());
        let (with, without): (Vec<_>, Vec<_>) = map
            .stops
            .iter()
            .map(|stop| &stop.at)
            .partition(|at| !own(at).is_empty());
        for at in with {
            groups.put(own(at), at);
        }
        for at in without {
            let kind = book.kinds().find(|kind| kind.id == at.kind());
            groups.put(kind.map_or(at.kind(), |kind| &kind.title), at);
        }
        for road in &map.roads {
            if let (Some(from), Some(to)) = (groups.of(&road.from), groups.of(&road.to))
                && from.at != to.at
            {
                let ends = (from.at.clone(), to.at.clone());
                *groups.roads.entry(ends).or_default() += 1;
            }
        }
        groups
    }

    fn put(&mut self, name: &str, stop: &Reference) {
        let at = Reference::near(BESIDE, &name.replace('/', "-"));
        if let Some(group) = self.all.iter_mut().find(|group| group.at == at) {
            group.stops.push(stop.clone());
            return;
        }
        self.all.push(Group {
            at,
            name: name.to_owned(),
            stops: vec![stop.clone()],
        });
    }

    #[must_use]
    pub fn of(&self, stop: &Reference) -> Option<&Group> {
        self.all.iter().find(|group| group.stops.contains(stop))
    }

    /// The group that a stop of [`Groups::part`] stands for.
    #[must_use]
    pub fn beside(&self, stop: &Reference) -> Option<&Group> {
        let whole = stop.whole()?;
        self.all.iter().find(|group| group.at == whole)
    }

    /// The map of one group. Each other group is one stop before it, `from`, or after it, `to`.
    #[must_use]
    pub fn part(&self, map: &Map, group: &Group) -> Map {
        let own: BTreeSet<_> = group.stops.iter().collect();
        let mut stops = group.stops.clone();
        let mut roads = Roads::default();
        for road in &map.roads {
            let ends = match (own.contains(&road.from), own.contains(&road.to)) {
                (true, true) => Some((road.from.clone(), road.to.clone())),
                (true, false) => self
                    .of(&road.to)
                    .map(|to| (road.from.clone(), to.at.part("to"))),
                (false, true) => {
                    let from = self.of(&road.from);
                    from.map(|from| (from.at.part("from"), road.to.clone()))
                }
                (false, false) => None,
            };
            if let Some((from, to)) = ends {
                for through in road.through.iter().map(Some).chain([None]) {
                    roads.add(&from, &to, through);
                }
                for end in [from, to] {
                    if !stops.contains(&end) {
                        stops.push(end);
                    }
                }
            }
        }
        let mut part = roads.map(stops);
        let own = part.stops.iter().filter(|stop| stop.at.kind() != BESIDE);
        let last = own.map(|stop| stop.column).max().unwrap_or_default() + 1;
        for stop in &mut part.stops {
            if stop.at.kind() == BESIDE && stop.at.name().ends_with("/to") {
                stop.column = last;
            }
        }
        part
    }
}

#[cfg(test)]
mod tests;
