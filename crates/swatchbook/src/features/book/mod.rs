use std::collections::BTreeMap;
use std::collections::btree_map::Entry as Place;

use crate::{Entry, Kind, Reference, Use};

const TWICE: &str = "Name used twice";

/// Everything in a game, kind by kind.
#[derive(Debug, Default)]
pub struct Book {
    kinds: Vec<(Kind, Vec<Reference>)>,
    entries: BTreeMap<Reference, Entry>,
    users: BTreeMap<Reference, Vec<Use>>,
    told: Vec<(Reference, String, String)>,
}

impl Book {
    /// Adds things of one kind, in the game's order. A kind that is added twice stays as it was first.
    pub fn add(&mut self, kind: Kind, entries: impl IntoIterator<Item = Entry>) {
        let id = kind.id.clone();
        let known = self.kinds.iter().position(|(own, _)| own.id == id);
        let mut names = Vec::new();
        for entry in entries {
            let reference = Reference::near(&id, &entry.name);
            if self.put(&reference, entry) {
                names.push(reference);
            }
        }
        match known.and_then(|at| self.kinds.get_mut(at)) {
            Some((_, own)) => own.extend(names),
            None => self.kinds.push((kind, names)),
        }
    }

    fn put(&mut self, reference: &Reference, mut entry: Entry) -> bool {
        if entry.title.is_empty() {
            entry.title.clone_from(&entry.name);
        }
        let names: Vec<_> = entry
            .walk(reference)
            .into_iter()
            .map(|(at, _)| at)
            .collect();
        for (n, name) in names.iter().enumerate() {
            if names.iter().take(n).any(|earlier| earlier == name) {
                entry.gaps.push((TWICE.to_owned(), name.to_string()));
            }
        }
        match self.entries.entry(reference.clone()) {
            Place::Occupied(mut first) => {
                let other = format!("Left out: `{}` {}", entry.title, entry.file);
                let gap = (TWICE.to_owned(), other.trim_end().to_owned());
                first.get_mut().gaps.push(gap);
                false
            }
            Place::Vacant(place) => {
                for (by, part) in place.insert(entry).walk(reference) {
                    for (field, link) in part.links() {
                        self.users.entry(link.to.clone()).or_default().push(Use {
                            by: by.clone(),
                            field: field.label.clone(),
                            link: link.clone(),
                        });
                    }
                }
                true
            }
        }
    }

    /// Adds a gap that somebody found by looking at the whole book, on an entry or a part.
    pub fn report(&mut self, at: Reference, title: &str, detail: &str) {
        self.told.push((at, title.to_owned(), detail.to_owned()));
    }

    pub(crate) fn told(&self) -> impl Iterator<Item = &(Reference, String, String)> {
        let told = self.told.iter();
        told.filter(|(at, ..)| self.get(at).is_some())
    }

    pub fn kinds(&self) -> impl Iterator<Item = &Kind> {
        self.kinds.iter().map(|(kind, _)| kind)
    }

    /// The entries of one kind, in the game's order.
    pub fn of(&self, kind: &str) -> impl Iterator<Item = (&Reference, &Entry)> + use<'_> {
        let own = self.kinds.iter().find(|(own, _)| own.id == kind);
        let names = own.into_iter().flat_map(|(_, names)| names);
        names.filter_map(|name| self.entries.get_key_value(name))
    }

    /// An entry, or a part of one.
    #[must_use]
    pub fn get(&self, reference: &Reference) -> Option<&Entry> {
        self.entries.get(reference).or_else(|| {
            let mut parts = self.parts(&self.home(reference)?);
            let part = parts.find(|(at, _)| at == reference);
            part.map(|(_, part)| part)
        })
    }

    /// The entry that holds a part. An entry holds itself.
    #[must_use]
    pub fn home(&self, reference: &Reference) -> Option<Reference> {
        let mut whole = Some(reference.clone());
        while let Some(at) = whole {
            if self.entries.contains_key(&at) {
                return Some(at);
            }
            whole = at.whole();
        }
        None
    }

    /// An entry and everything inside it, each with its reference.
    pub fn parts(&self, entry: &Reference) -> impl Iterator<Item = (Reference, &Entry)> + use<'_> {
        let entry = self.entries.get_key_value(entry).into_iter();
        entry.flat_map(|(at, entry)| entry.walk(at))
    }

    /// Who names an entry, whether or not there is such an entry.
    #[must_use]
    pub fn users(&self, reference: &Reference) -> &[Use] {
        self.users.get(reference).map_or(&[], Vec::as_slice)
    }
}

#[cfg(test)]
mod tests;
