use std::collections::BTreeMap;

use crate::{Book, Kind, Reference};

/// One sort of gap, and how to find it among the entries of a kind.
#[derive(Clone, Copy, Debug)]
pub struct Check {
    pub title: &'static str,
    pub find: fn(&Book, &Kind) -> Vec<(Reference, String)>,
}

/// Something that is missing or wrong with an entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Gap {
    pub title: String,
    pub detail: String,
}

/// Every gap of a book, by entry or part.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Gaps(BTreeMap<Reference, Vec<Gap>>);

impl Gaps {
    /// The gaps of one entry or part, without those of the parts inside it.
    #[must_use]
    pub fn of(&self, entry: &Reference) -> &[Gap] {
        self.0.get(entry).map_or(&[], Vec::as_slice)
    }

    pub fn iter(&self) -> impl Iterator<Item = (&Reference, &Gap)> {
        let entries = self.0.iter();
        entries.flat_map(|(entry, gaps)| gaps.iter().map(move |gap| (entry, gap)))
    }
}

impl Book {
    /// Runs every check. Do it when the content changes, not once a frame.
    #[must_use]
    pub fn gaps(&self) -> Gaps {
        let mut found = Gaps::default();
        for kind in self.kinds() {
            let entries = self.of(&kind.id);
            for (reference, part) in entries.flat_map(|(at, _)| self.parts(at)) {
                for (title, detail) in &part.gaps {
                    found.put(reference.clone(), title, detail.clone());
                }
            }
            for check in &kind.checks {
                for (reference, detail) in (check.find)(self, kind) {
                    found.put(reference, check.title, detail);
                }
            }
        }
        for (at, title, detail) in self.told() {
            found.put(at.clone(), title, detail.clone());
        }
        found
    }
}

impl Gaps {
    fn put(&mut self, entry: Reference, title: &str, detail: String) {
        let title = title.to_owned();
        self.0.entry(entry).or_default().push(Gap { title, detail });
    }
}

#[cfg(test)]
mod tests;
