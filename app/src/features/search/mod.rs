use std::collections::BTreeMap;

use swatchbook::{Book, Reference, State};

use super::desk::Desk;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Only {
    #[default]
    All,
    Gaps,
    Changed,
    New,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Search {
    pub(crate) words: String,
    pub(crate) kind: Option<String>,
    pub(crate) only: Only,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Row {
    Kind(String, usize),
    Entry(Reference),
}

pub(crate) type Index = BTreeMap<Reference, String>;

pub(crate) fn index(book: &Book) -> Index {
    let kinds = book.kinds().flat_map(|kind| book.of(&kind.id));
    let told = kinds.map(|(home, _)| {
        let mut words = vec![home.to_string()];
        for (_, part) in book.parts(home) {
            words.extend([part.title.clone(), part.text.clone(), part.file.clone()]);
            words.push(part.group.clone());
            words.extend(part.fields.iter().map(|field| field.value.words()));
        }
        (home.clone(), words.join("\n").to_lowercase())
    });
    told.collect()
}

pub(crate) fn fits(told: &str, words: &str) -> bool {
    let words = words.to_lowercase();
    words.split_whitespace().all(|word| told.contains(word))
}

impl Search {
    fn takes(&self, desk: &Desk, at: &Reference) -> bool {
        let state = match self.only {
            Only::All => true,
            Only::Gaps => desk.open_gaps(at) > 0,
            Only::Changed => desk.state(at) == State::Changed,
            Only::New => desk.state(at) == State::New,
        };
        let listed = desk.listed.as_ref();
        let listed = listed.is_none_or(|listed| desk.places.holds(listed, at));
        state && listed && fits(desk.told(at), &self.words)
    }

    pub(crate) fn rows(&self, desk: &Desk) -> Vec<Row> {
        let mut rows = Vec::new();
        let book = &desk.edition.book;
        for kind in book.kinds() {
            if self.kind.as_ref().is_some_and(|own| *own != kind.id) {
                continue;
            }
            let own = book.of(&kind.id).map(|(at, _)| at);
            let own = own.filter(|at| self.takes(desk, at));
            let own: Vec<_> = own.map(|at| Row::Entry(at.clone())).collect();
            if !own.is_empty() {
                rows.push(Row::Kind(kind.title.clone(), own.len()));
                rows.extend(own);
            }
        }
        rows
    }
}

pub(crate) fn step(rows: &[Row], at: Option<&Reference>, by: isize) -> Option<Reference> {
    let entries = rows.iter().filter_map(|row| match row {
        Row::Entry(entry) => Some(entry),
        Row::Kind(..) => None,
    });
    let entries: Vec<_> = entries.collect();
    let now = entries.iter().position(|entry| Some(*entry) == at);
    let to = now.map_or(0, |now| now.saturating_add_signed(by));
    let last = entries.len().checked_sub(1)?;
    entries.get(to.min(last)).map(|entry| (*entry).clone())
}

#[cfg(test)]
mod tests;
