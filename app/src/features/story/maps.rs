use std::collections::BTreeMap;

use swatchbook::{Book, Reference};
use swatchbook_story::{BESIDE, Chart, Group, Groups, Map};

use crate::features::desk::Desk;

const MANY: usize = 30;

pub(super) struct Drawn {
    pub(super) map: Map,
    pub(super) chart: Chart,
    pub(super) labels: BTreeMap<Reference, [String; 2]>,
}

#[derive(Default)]
pub(super) struct Maps {
    pub(super) map: Map,
    pub(super) groups: Groups,
    pub(super) group: Option<Reference>,
    pub(super) marked: Option<Reference>,
    inside: Option<Reference>,
    drawn: Option<Drawn>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Scope {
    Glance,
    Group(String),
    Whole,
    Inside(Reference),
}

fn label(desk: &Desk, groups: &Groups, at: &Reference) -> [String; 2] {
    if at.kind() == BESIDE {
        let name = groups.beside(at).map(|group| group.name.clone());
        let from = at.name().ends_with("/from");
        let words = if from { "From there" } else { "On to there" };
        return [name.unwrap_or_default(), words.to_owned()];
    }
    let last = at.name().rsplit_once('/').map(|(_, last)| last.to_owned());
    let text = desk
        .edition
        .book
        .get(at)
        .map_or("", |entry| entry.text.as_str());
    match last {
        Some(last) if !text.is_empty() => [text.to_owned(), last],
        Some(last) => [desk.name(at), last],
        None => [desk.name(at), at.to_string()],
    }
}

impl Drawn {
    fn new(desk: &Desk, groups: &Groups, map: Map) -> Self {
        let stops = map.stops.iter().map(|stop| &stop.at);
        let labels = stops.map(|at| (at.clone(), label(desk, groups, at)));
        Self {
            labels: labels.collect(),
            chart: Chart::new(&map),
            map,
        }
    }
}

impl Maps {
    pub(super) fn take(&mut self, desk: &Desk) {
        self.map = desk.edition.map();
        self.groups = Groups::new(&desk.edition.book, &self.map);
        let known = |at: &Reference| self.groups.all.iter().any(|group| group.at == *at);
        self.group = self.group.take().filter(known);
        self.marked = self.marked.take().filter(known);
        self.inside = self
            .inside
            .take()
            .filter(|at| desk.edition.book.get(at).is_some());
        self.draw(desk);
    }

    pub(super) fn long(&self) -> bool {
        self.groups.all.len() > 1 && self.map.stops.len() > MANY
    }

    pub(super) fn open(&self) -> Option<&Group> {
        let at = self.group.as_ref()?;
        self.groups.all.iter().find(|group| group.at == *at)
    }

    pub(super) fn scope(&self) -> Scope {
        if let Some(talk) = &self.inside {
            return Scope::Inside(talk.clone());
        }
        match self.open() {
            Some(group) => Scope::Group(group.name.clone()),
            None if self.long() => Scope::Glance,
            None => Scope::Whole,
        }
    }

    pub(super) fn drawn(&self) -> Option<&Drawn> {
        self.drawn.as_ref()
    }

    fn draw(&mut self, desk: &Desk) {
        let book: &Book = &desk.edition.book;
        let map = match (self.scope(), self.open()) {
            (Scope::Glance, _) => None,
            (Scope::Inside(talk), _) => Some(Map::inside(book, &talk)),
            (_, Some(group)) => Some(self.groups.part(&self.map, group)),
            _ => Some(self.map.clone()),
        };
        self.drawn = map.map(|map| Drawn::new(desk, &self.groups, map));
    }

    pub(super) fn go(&mut self, desk: &Desk, to: Option<&Reference>) {
        let known = |to: &&Reference| self.groups.all.iter().any(|group| group.at == **to);
        self.group = to.filter(known).cloned();
        self.marked = self.group.clone().or(self.marked.take());
        self.draw(desk);
    }

    pub(super) fn reveal(&mut self, desk: &Desk, stop: &Reference) {
        if self.long() {
            let group = self.groups.of(stop).map(|group| group.at.clone());
            if group != self.group {
                self.go(desk, group.as_ref());
            }
        }
    }

    pub(super) fn enter(&mut self, desk: &Desk, talk: Option<Reference>) {
        if self.inside != talk {
            self.inside = talk;
            self.draw(desk);
        }
    }

    pub(super) fn step(&mut self, by: isize) {
        let all = &self.groups.all;
        let now = all
            .iter()
            .position(|group| Some(&group.at) == self.marked.as_ref());
        let to = now.map_or(0, |now| now.saturating_add_signed(by));
        if let Some(group) = all.get(to.min(all.len().saturating_sub(1))) {
            self.marked = Some(group.at.clone());
        }
    }

    pub(super) fn beside(&self, stop: &Reference) -> Option<Reference> {
        self.groups.beside(stop).map(|group| group.at.clone())
    }
}

#[cfg(test)]
mod tests;
