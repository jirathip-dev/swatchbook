use std::collections::{BTreeMap, BTreeSet};

use swatchbook::{Book, Entry, Reference, Way};

fn links<'a>(book: &Book, stops: &'a [Reference]) -> Vec<(&'a Reference, Way, Reference)> {
    let mut all = Vec::new();
    for at in stops {
        for (_, part) in book.parts(at) {
            for (_, link) in part.links() {
                let other = book.home(&link.to).unwrap_or_else(|| link.to.clone());
                all.push((at, link.way, other));
            }
        }
    }
    all
}

fn needs(book: &Book, first: Reference) -> BTreeSet<Reference> {
    let mut all = BTreeSet::new();
    let mut next = vec![first];
    while let Some(at) = next.pop() {
        if all.insert(at.clone()) {
            let links = book.get(&at).into_iter().flat_map(Entry::links);
            let links = links.filter(|(_, link)| link.way == Way::Needs);
            next.extend(links.map(|(_, link)| link.to.clone()));
        }
    }
    all
}

/// A chart: what there is, what leads where, and a place for each thing.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Map {
    pub stops: Vec<Stop>,
    pub roads: Vec<Road>,
}

/// One thing on the chart. Columns go from what comes first to what comes last.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stop {
    pub at: Reference,
    pub column: u16,
    pub row: u16,
}

/// One thing that leads to another, and what makes it do so: a fact, an item, or nothing for a straight way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Road {
    pub from: Reference,
    pub to: Reference,
    pub through: BTreeSet<Reference>,
}

type Ends = (Reference, Reference);

#[derive(Default)]
pub(crate) struct Roads(BTreeMap<Ends, BTreeSet<Reference>>);

impl Roads {
    pub(crate) fn add(&mut self, from: &Reference, to: &Reference, through: Option<&Reference>) {
        if from != to {
            let road = self.0.entry((from.clone(), to.clone())).or_default();
            road.extend(through.cloned());
        }
    }

    pub(crate) fn map(self, stops: Vec<Reference>) -> Map {
        let roads = self
            .0
            .into_iter()
            .map(|((from, to), through)| Road { from, to, through });
        let roads: Vec<_> = roads.collect();
        let stops = super::layout::place(stops, &roads);
        Map { stops, roads }
    }
}

impl Map {
    /// The whole story: the entries of these kinds, and how they lead to each other.
    pub fn story<'a>(book: &Book, kinds: impl IntoIterator<Item = &'a str>) -> Self {
        let kinds = kinds.into_iter().flat_map(|kind| book.of(kind));
        let stops: Vec<_> = kinds.map(|(at, _)| at.clone()).collect();
        let known: BTreeSet<_> = stops.iter().collect();
        let mut roads = Roads::default();
        let mut gives: BTreeMap<Reference, BTreeSet<&Reference>> = BTreeMap::new();
        for (at, way, other) in links(book, &stops) {
            match (way, known.contains(&other)) {
                (Way::To, true) => roads.add(at, &other, None),
                (Way::From | Way::Needs, true) => roads.add(&other, at, None),
                (Way::To, false) => drop(gives.entry(other).or_default().insert(at)),
                _ => {}
            }
        }
        for (at, way, other) in links(book, &stops) {
            if matches!(way, Way::From | Way::Needs) && !known.contains(&other) {
                for need in needs(book, other) {
                    for giver in gives.get(&need).into_iter().flatten() {
                        roads.add(giver, at, Some(&need));
                    }
                }
            }
        }
        roads.map(stops)
    }

    /// The inside of one entry: a talk's lines and replies, or a fight and its choices.
    #[must_use]
    pub fn inside(book: &Book, entry: &Reference) -> Self {
        let deep = book
            .parts(entry)
            .any(|(at, _)| at.whole().is_some_and(|own| own != *entry));
        let parts: Vec<_> = book.parts(entry).skip(usize::from(deep)).collect();
        let stops: Vec<_> = parts.iter().map(|(at, _)| at.clone()).collect();
        let mut roads = Roads::default();
        for (at, part) in &parts {
            if let Some(whole) = at.whole().filter(|whole| stops.contains(whole)) {
                roads.add(&whole, at, None);
            }
            for (_, link) in part.links() {
                if stops.contains(&link.to) {
                    roads.add(at, &link.to, None);
                }
            }
        }
        roads.map(stops)
    }

    #[must_use]
    pub fn stop(&self, at: &Reference) -> Option<&Stop> {
        self.stops.iter().find(|stop| stop.at == *at)
    }
}

#[cfg(test)]
mod tests;
