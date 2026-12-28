use std::collections::BTreeSet;

use swatchbook::{Book, Entry, Reference, Way};
use swatchbook_story::WANTS;

use crate::features::desk::Desk;

const SHORT: usize = 4;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Piece {
    Line(Reference),
    Choice(Reference, Option<bool>),
    Again(Reference),
}

pub(crate) type Script = Vec<(usize, Piece)>;

struct Writer<'a> {
    book: &'a Book,
    lines: Vec<Reference>,
    flipped: &'a BTreeSet<Reference>,
    seen: BTreeSet<Reference>,
    script: Script,
}

fn parts(book: &Book, at: &Reference) -> Vec<Reference> {
    let parts = book.get(at).into_iter().flat_map(|entry| &entry.parts);
    parts.map(|part| at.part(&part.name)).collect()
}

fn leads(book: &Book, lines: &[Reference], at: &Reference) -> Vec<Reference> {
    let all = book.get(at).into_iter().flat_map(Entry::links);
    let all = all.filter(|(_, link)| link.way != Way::Needs);
    let mut leads = Vec::new();
    for (_, link) in all {
        if lines.contains(&link.to) && !leads.contains(&link.to) {
            leads.push(link.to.clone());
        }
    }
    leads
}

impl Writer<'_> {
    fn line(&mut self, at: &Reference, depth: usize) {
        if !self.seen.insert(at.clone()) {
            return self.script.push((depth, Piece::Again(at.clone())));
        }
        self.script.push((depth, Piece::Line(at.clone())));
        self.choices(parts(self.book, at), depth);
    }

    fn choices(&mut self, choices: Vec<Reference>, depth: usize) {
        for choice in choices {
            let leads = leads(self.book, &self.lines, &choice);
            let short = self.lines.len() <= SHORT;
            let open = (!leads.is_empty()).then(|| short != self.flipped.contains(&choice));
            self.script.push((depth, Piece::Choice(choice, open)));
            if open == Some(true) {
                for lead in leads {
                    self.line(&lead, depth + 1);
                }
            }
        }
    }
}

pub(crate) fn script(book: &Book, scene: &Reference, flipped: &BTreeSet<Reference>) -> Script {
    let own = parts(book, scene);
    let deep = own.iter().any(|at| !parts(book, at).is_empty());
    let mut writer = Writer {
        book,
        lines: if deep { own.clone() } else { Vec::new() },
        flipped,
        seen: BTreeSet::new(),
        script: Script::new(),
    };
    if !deep {
        writer.choices(own, 0);
        return writer.script;
    }
    let choices = own.iter().flat_map(|at| parts(book, at));
    let told: BTreeSet<_> = choices.flat_map(|at| leads(book, &own, &at)).collect();
    let starts = own.iter().enumerate();
    for (_, at) in starts.filter(|(n, at)| *n == 0 || !told.contains(at)) {
        writer.line(at, 0);
    }
    writer.script
}

pub(crate) fn changes(desk: &Desk, scene: &Reference, entry: &Entry) -> Vec<String> {
    let mut all = Vec::new();
    for field in entry.fields.iter().filter(|field| field.label != WANTS) {
        let links = field.value.links();
        let real = links.iter().filter(|link| {
            let inside = desk.edition.book.home(&link.to).as_ref() == Some(scene);
            link.way != Way::Needs && !link.note.starts_with("not") && !inside
        });
        let names: Vec<_> = real
            .map(|link| match link.note.as_str() {
                "" => desk.name(&link.to),
                note => format!("{} ({note})", desk.name(&link.to)),
            })
            .collect();
        if links.is_empty() {
            all.push(format!("{}: {}", field.label, field.value.words()));
        } else if !names.is_empty() {
            all.push(format!("{}: {}", field.label, names.join(", ")));
        }
    }
    all
}

#[cfg(test)]
mod tests;
