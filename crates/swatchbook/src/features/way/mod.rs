use std::collections::{BTreeMap, BTreeSet};

use crate::{Book, Check, Kind, Reference, Way};

/// Expects a way to each entry, from a start or another reached entry. A kind without this counts as reached.
pub const WAY: Check = Check {
    title: "No way to it",
    find: |book, kind| {
        let reached = reached(book);
        let lost = book.of(&kind.id).filter(|(at, _)| !reached.contains(at));
        lost.map(|(at, _)| (at.clone(), "A player can never come to it".to_owned()))
            .collect()
    },
};

fn expected(kind: &Kind) -> bool {
    kind.checks.iter().any(|check| check.title == WAY.title)
}

fn reached(book: &Book) -> BTreeSet<Reference> {
    let mut ways: BTreeMap<Reference, Vec<Reference>> = BTreeMap::new();
    let mut next = Vec::new();
    for kind in book.kinds() {
        let given = !expected(kind);
        for (at, entry) in book.of(&kind.id) {
            if given || entry.start {
                next.push(at.clone());
            }
            for (from, to) in steps(book, at) {
                ways.entry(from).or_default().push(to);
            }
        }
    }
    let mut reached = BTreeSet::new();
    while let Some(at) = next.pop() {
        if reached.insert(at.clone()) {
            next.extend(ways.get(&at).into_iter().flatten().cloned());
        }
    }
    reached
}

fn steps(book: &Book, at: &Reference) -> Vec<(Reference, Reference)> {
    let mut steps = Vec::new();
    for (_, part) in book.parts(at) {
        for (_, link) in part.links() {
            let Some(other) = book.home(&link.to) else {
                continue;
            };
            match link.way {
                Way::To => steps.push((at.clone(), other)),
                Way::From => steps.push((other, at.clone())),
                Way::None | Way::Needs => {}
            }
        }
    }
    steps
}

#[cfg(test)]
mod tests;
