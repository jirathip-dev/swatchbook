use std::collections::BTreeSet;

use swatchbook::{Book, Entry, Reference, State};
use swatchbook_story::{BUILT, CARD, CHAPTER, Groups, ONLY_IF, SCENES, SIDE, WANTS};
use swatchbook_wire::Edition;

use crate::features::desk::Desk;

const LOOSE: &str = "Not in a chapter";

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Scene {
    pub(crate) at: Reference,
    pub(crate) aside: Option<String>,
    pub(crate) chapter: usize,
}

impl Scene {
    pub(crate) fn planned(&self) -> bool {
        self.at.kind() == CARD
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Chapter {
    pub(crate) title: String,
    pub(crate) text: String,
    wants: String,
    pub(crate) number: Option<usize>,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Telling {
    pub(crate) told: bool,
    pub(crate) chapters: Vec<Chapter>,
    pub(crate) scenes: Vec<Scene>,
}

fn aside(note: &str) -> Option<String> {
    let aside = note == SIDE || note.starts_with(ONLY_IF);
    aside.then(|| note.to_owned())
}

fn wants(entry: &Entry) -> Option<String> {
    let own = entry.fields.iter().find(|field| field.label == WANTS);
    own.map(|field| field.value.words())
}

fn built(book: &Book, at: &Reference) -> Option<Reference> {
    let card = book.get(at).filter(|_| at.kind() == CARD)?;
    let mut links = card.links().filter(|(field, _)| field.label == BUILT);
    let (_, link) = links.find(|(_, link)| book.get(&link.to).is_some())?;
    Some(link.to.clone())
}

impl Telling {
    pub(crate) fn new(edition: &Edition, groups: &Groups) -> Self {
        let mut telling = Self::default();
        telling.tell(edition);
        telling.told = !telling.chapters.is_empty();
        let known: BTreeSet<_> = telling
            .scenes
            .iter()
            .map(|scene| scene.at.clone())
            .collect();
        if telling.told {
            let stops = groups.all.iter().flat_map(|group| &group.stops);
            let cards = edition.book.of(CARD).map(|(at, _)| at);
            let cards = cards.filter(|at| built(&edition.book, at).is_none());
            let loose = stops.chain(cards).filter(|at| !known.contains(at));
            let loose: Vec<_> = loose.cloned().collect();
            if !loose.is_empty() {
                telling.group(LOOSE, loose);
            }
        } else {
            for group in &groups.all {
                telling.group(&group.name, group.stops.clone());
            }
        }
        telling
    }

    fn tell(&mut self, edition: &Edition) {
        let book = &edition.book;
        let chapters = book.of(CHAPTER).flat_map(|(_, entry)| entry.links());
        let named: BTreeSet<_> = chapters.map(|(_, link)| &link.to).collect();
        for (at, entry) in book.of(CHAPTER) {
            let chapter = self.chapters.len();
            let title = if entry.title.is_empty() {
                at.name()
            } else {
                &entry.title
            };
            self.chapters.push(Chapter {
                title: title.to_owned(),
                text: entry.text.clone(),
                wants: wants(entry).unwrap_or_default(),
                number: Some(chapter + 1),
            });
            let links = entry.links().filter(|(field, _)| field.label == SCENES);
            let links = links.map(|(_, link)| link);
            let links = links.filter(|link| book.get(&link.to).is_some());
            for link in links {
                let real = built(book, &link.to);
                if real.as_ref().is_some_and(|real| named.contains(real)) {
                    continue;
                }
                self.scenes.push(Scene {
                    at: real.unwrap_or_else(|| link.to.clone()),
                    aside: aside(&link.note),
                    chapter,
                });
            }
        }
    }

    fn group(&mut self, title: &str, stops: Vec<Reference>) {
        let chapter = self.chapters.len();
        self.chapters.push(Chapter {
            title: title.to_owned(),
            ..Chapter::default()
        });
        let scene = |at| Scene {
            at,
            aside: None,
            chapter,
        };
        self.scenes.extend(stops.into_iter().map(scene));
    }

    fn numbered(&self, place: usize) -> Option<bool> {
        let scene = self.scenes.get(place)?;
        let chapter = self.chapters.get(scene.chapter)?;
        Some(chapter.number.is_some())
    }

    fn joined(&self, one: usize, other: usize) -> bool {
        self.numbered(one).is_some() && self.numbered(one) == self.numbered(other)
    }

    pub(crate) fn next(&self, place: usize) -> Option<usize> {
        let mut after = self.scenes.iter().enumerate().skip(place + 1);
        let next = after.find(|(_, scene)| scene.aside.is_none())?.0;
        self.joined(place, next).then_some(next)
    }

    pub(crate) fn sides(&self, place: usize) -> Vec<usize> {
        if self
            .scenes
            .get(place)
            .is_none_or(|scene| scene.aside.is_some())
        {
            return Vec::new();
        }
        let after = self.scenes.iter().enumerate().skip(place + 1);
        let sides = after.take_while(|(_, scene)| scene.aside.is_some());
        sides.map(|(at, _)| at).collect()
    }

    pub(crate) fn find(&self, at: &Reference) -> Option<usize> {
        self.scenes.iter().position(|scene| scene.at == *at)
    }

    pub(crate) fn first(&self, chapter: usize) -> Option<usize> {
        let first = |scene: &Scene| scene.chapter == chapter;
        self.scenes.iter().position(first)
    }

    fn planned(&self, chapter: usize) -> impl Iterator<Item = &Scene> {
        let own = self.scenes.iter();
        own.filter(move |scene| scene.chapter == chapter && scene.planned())
    }

    pub(crate) fn ideas(&self, desk: &Desk, chapter: usize) -> Vec<Reference> {
        let planned = self.planned(chapter).map(|scene| &scene.at);
        let ideas = planned.filter(|at| desk.state(at) != State::Fine);
        ideas.cloned().collect()
    }

    pub(crate) fn tally(&self, desk: &Desk, chapter: usize) -> String {
        let all = self.scenes.iter().filter(|own| own.chapter == chapter);
        let (all, planned) = (all.count(), self.planned(chapter).count());
        if planned == 0 {
            return format!("{all} {}", if all == 1 { "scene" } else { "scenes" });
        }
        let ideas = self.ideas(desk, chapter).len();
        let named = match ideas {
            0 => String::new(),
            1 => "1 idea".to_owned(),
            more => format!("{more} ideas"),
        };
        let count = |count: usize, word: &str| match count {
            0 => String::new(),
            count => format!("{count} {word}"),
        };
        let told = [
            count(all - planned, "built"),
            count(planned - ideas, "approved"),
            named,
        ];
        let told: Vec<_> = told.into_iter().filter(|own| !own.is_empty()).collect();
        told.join(", ")
    }

    pub(crate) fn whereabouts(&self, desk: &Desk, at: &Reference) -> Vec<String> {
        let Some(scene) = self.find(at).and_then(|place| self.scenes.get(place)) else {
            return Vec::new();
        };
        let Some(chapter) = self.chapters.get(scene.chapter) else {
            return Vec::new();
        };
        let count = self.chapters.iter().filter(|own| own.number.is_some());
        let first = match chapter.number {
            Some(number) => format!("Chapter {number} of {}: {}", count.count(), chapter.title),
            None => chapter.title.clone(),
        };
        let entry = desk.edition.book.get(at);
        let group = entry.map(|entry| entry.group.as_str());
        let group = group.filter(|group| scene.planned() && !group.is_empty());
        let place = desk.places.name_of(at).or(group);
        let place = place.filter(|name| *name != chapter.title);
        let own = entry.and_then(wants);
        let wants = own.unwrap_or_else(|| chapter.wants.clone());
        let wants = (!wants.is_empty()).then(|| format!("You want: {wants}"));
        let place = place.map(ToOwned::to_owned);
        [Some(first), place, wants].into_iter().flatten().collect()
    }
}

#[cfg(test)]
mod tests;
