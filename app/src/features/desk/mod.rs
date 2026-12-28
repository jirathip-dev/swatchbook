use std::collections::BTreeMap;
use std::sync::Arc;

use gpui::{AnyView, App, ClipboardItem, Context, Entity, FocusHandle, Window};
use swatchbook::{Gaps, Marks, Print, Reference, State};
use swatchbook_link::{Found, Joined};
use swatchbook_wire::{Edition, Mark, Message, Walked};

use super::live::Slot;
use super::places::{Listed, Places};
use super::search::{Index, index};
use super::{PAGES, things};

pub(crate) struct Sheet {
    pub(crate) place: u8,
    pub(crate) title: &'static str,
    pub(crate) make: fn(&Entity<Desk>, &mut Window, &mut App) -> (AnyView, FocusHandle),
    pub(crate) count: fn(&Desk) -> usize,
    pub(crate) keys: &'static str,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) enum Source {
    #[default]
    Nothing,
    Saved,
    Running(u32),
}

#[derive(Default)]
pub(crate) struct Desk {
    pub(crate) edition: Edition,
    pub(crate) gaps: Gaps,
    pub(crate) at: Option<Reference>,
    pub(crate) page: &'static str,
    pub(crate) source: Source,
    pub(crate) games: Vec<Found>,
    pub(crate) wanted: Option<Found>,
    pub(crate) trouble: Option<String>,
    pub(crate) said: Option<String>,
    pub(crate) joined: Option<Joined>,
    pub(crate) slot: Arc<Slot>,
    pub(crate) go: Option<String>,
    pub(crate) places: Places,
    pub(crate) listed: Option<Listed>,
    pub(crate) count_of_editions: u64,
    past: Vec<Reference>,
    prints: BTreeMap<Reference, Print>,
    states: BTreeMap<Reference, State>,
    index: Index,
}

impl Desk {
    pub(crate) fn take(&mut self, edition: Edition) {
        self.gaps = edition.book.gaps();
        self.index = index(&edition.book);
        self.places = Places::new(&edition);
        let prints = self.index.keys().filter_map(|at| {
            let print = edition.book.print(at, &self.gaps)?;
            Some((at.clone(), print))
        });
        self.prints = prints.collect();
        self.count_of_editions += 1;
        let same = edition.name == self.edition.name;
        self.edition = edition;
        let kept = |at: &Reference| same && self.prints.contains_key(at);
        self.past.retain(kept);
        self.at = self.at.take().filter(kept);
        let known = |listed: &Listed| same && self.places.place(&listed.place).is_some();
        self.listed = self.listed.take().filter(known);
        self.look();
        self.arrive();
    }

    fn arrive(&mut self) {
        let Some(go) = self.go.take() else {
            return;
        };
        let page = PAGES
            .iter()
            .find(|sheet| sheet.title.eq_ignore_ascii_case(&go));
        if let Some(sheet) = page {
            self.page = sheet.title;
        } else if let Some(home) = go.parse().ok().and_then(|at| self.edition.book.home(&at)) {
            self.at = Some(home);
            self.page = things::TITLE;
        } else if matches!(self.source, Source::Running(_)) {
            self.said = Some(format!("There is no {go}"));
        } else {
            self.go = Some(go);
        }
    }

    pub(crate) fn mark(&mut self, marks: Marks) {
        self.edition.marks = marks;
        self.look();
    }

    pub(crate) fn walked(&mut self, walked: Walked) {
        self.edition.walked = Some(walked);
    }

    fn look(&mut self) {
        let states = self.prints.iter();
        let states = states.map(|(at, print)| (at.clone(), self.edition.marks.state(at, *print)));
        self.states = states.collect();
    }

    pub(crate) fn shown(&self) -> Option<Reference> {
        let at = self.at.as_ref()?;
        let drawn = |at: &&Reference| self.edition.book.get(at).is_some_and(|own| own.drawn);
        let own = Some(at).filter(drawn);
        own.or_else(|| self.places.site_of(at).filter(drawn))
            .cloned()
    }

    pub(crate) fn told(&self, at: &Reference) -> &str {
        self.index.get(at).map_or("", String::as_str)
    }

    pub(crate) fn count(&self) -> usize {
        self.index.len()
    }

    pub(crate) fn state(&self, at: &Reference) -> State {
        self.states.get(at).copied().unwrap_or(State::New)
    }

    pub(crate) fn open_gaps(&self, at: &Reference) -> usize {
        if self.state(at) == State::Fine {
            return 0;
        }
        let parts = self.edition.book.parts(at);
        parts.map(|(part, _)| self.gaps.of(&part).len()).sum()
    }

    pub(crate) fn name(&self, at: &Reference) -> String {
        let own = self.edition.book.get(at);
        let title = own.map_or("", |entry| entry.title.as_str());
        let text = own.map_or("", |entry| entry.text.as_str());
        let last = at.name().rsplit('/').next().unwrap_or_default();
        let words = [title, text, last]
            .into_iter()
            .find(|text| !text.is_empty());
        words.unwrap_or_default().to_owned()
    }

    pub(crate) fn runs(&self) -> bool {
        self.joined.is_some()
    }

    pub(crate) fn tell<M: Message>(&mut self, message: &M) {
        if let Some(joined) = &mut self.joined {
            joined.tell(message);
        }
    }

    pub(crate) fn open(&mut self, at: &Reference, page: &'static str, cx: &mut Context<Self>) {
        if let Some(home) = self.edition.book.home(at) {
            if self.at.as_ref() != Some(&home) {
                self.past.extend(self.at.replace(home));
            }
            self.page = page;
            cx.notify();
        }
    }

    pub(crate) fn list(&mut self, listed: Listed, cx: &mut Context<Self>) {
        let place = self.places.place(&listed.place);
        let all = place.and_then(|place| place.of(&listed.kind));
        let mut own = self.edition.book.of(&listed.kind).map(|(at, _)| at);
        let first = own.find(|at| all.is_some_and(|all| all.contains(at)));
        if let Some(first) = first.cloned() {
            drop(own);
            self.listed = Some(listed);
            self.open(&first, things::TITLE, cx);
        }
    }

    pub(crate) fn back(&mut self, cx: &mut Context<Self>) {
        if let Some(at) = self.past.pop() {
            self.at = Some(at);
            cx.notify();
        }
    }

    pub(crate) fn turn_mark(&mut self, cx: &mut Context<Self>) {
        if let Some(at) = self.at.clone() {
            let fine = self.state(&at) != State::Fine;
            self.mark_as(&[at], fine, cx);
        }
    }

    pub(crate) fn mark_as(&mut self, all: &[Reference], fine: bool, cx: &mut Context<Self>) {
        if !self.runs() {
            self.said = Some("Start the game to mark things: it keeps the marks.".to_owned());
        }
        for at in all {
            if let Some(print) = self.prints.get(at).copied() {
                let (at, print) = (at.clone(), fine.then_some(print));
                self.tell(&Mark { at, print });
            }
        }
        cx.notify();
    }

    pub(crate) fn copy(&mut self, at: &Reference, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(at.to_string()));
        self.said = Some(format!("Copied {at}"));
        cx.notify();
    }
}

#[cfg(test)]
pub(crate) mod tests;
