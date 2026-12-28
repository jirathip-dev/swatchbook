mod scene;
pub(super) mod script;
mod spine;
pub(super) mod telling;

use std::collections::BTreeSet;

use gpui::{Context, IntoElement, ScrollHandle, div, prelude::*, rems};
use swatchbook::{Reference, State};

use super::modes::Mode;
use super::{Scope, Story};
use crate::features::theme::Theme;
use telling::{Scene, Telling};

#[derive(Default)]
pub(super) struct Reading {
    pub(super) telling: Telling,
    place: usize,
    flipped: BTreeSet<Reference>,
    scroll: ScrollHandle,
}

impl Reading {
    pub(super) fn take(&mut self, telling: Telling) {
        let before = self.scene().map(|scene| scene.at.clone());
        self.telling = telling;
        let place = before.and_then(|at| self.telling.find(&at));
        self.place = place.unwrap_or(0);
        self.scroll.scroll_to_item(self.row());
    }

    fn row(&self) -> usize {
        let notice = usize::from(!self.telling.told);
        let chapter = self.scene().map_or(0, |scene| scene.chapter);
        let first = self.telling.first(chapter).unwrap_or(0);
        notice + chapter + 1 + self.place.saturating_sub(first)
    }

    pub(super) fn scene(&self) -> Option<&Scene> {
        self.telling.scenes.get(self.place)
    }
}

impl Story {
    pub(super) fn read(&mut self, place: usize, cx: &mut Context<Self>) {
        if place < self.reading.telling.scenes.len() {
            self.reading.place = place;
            self.reading.flipped.clear();
            self.reading.scroll.scroll_to_item(self.reading.row());
            self.mode = Mode::Read;
            cx.notify();
        }
    }

    pub(super) fn read_at(&mut self, at: &Reference, cx: &mut Context<Self>) {
        if let Some(place) = self.reading.telling.find(at) {
            self.read(place, cx);
        }
    }

    pub(super) fn read_key(&mut self, key: &str, cx: &mut Context<Self>) -> bool {
        let place = self.reading.place;
        match key {
            "enter" | "right" | "space" => {
                if let Some(next) = self.reading.telling.next(place) {
                    self.read(next, cx);
                }
            }
            "down" => self.read(place + 1, cx),
            "up" => self.read(place.saturating_sub(1), cx),
            "f" => self.approve_here(cx),
            "c" => {
                if let Some(at) = self.reading.scene().map(|scene| scene.at.clone()) {
                    self.desk.update(cx, |desk, cx| desk.copy(&at, cx));
                }
            }
            _ => return false,
        }
        true
    }

    fn approve_here(&mut self, cx: &mut Context<Self>) {
        let scene = self.reading.scene().filter(|scene| scene.planned());
        if let Some(at) = scene.map(|scene| scene.at.clone()) {
            self.desk.update(cx, |desk, cx| {
                let fine = desk.state(&at) != State::Fine;
                desk.mark_as(&[at], fine, cx);
            });
        }
    }

    fn approve_all(&mut self, chapter: usize, cx: &mut Context<Self>) {
        let ideas = self.reading.telling.ideas(self.desk.read(cx), chapter);
        self.desk
            .update(cx, |desk, cx| desk.mark_as(&ideas, true, cx));
    }

    fn flip(&mut self, choice: &Reference, cx: &mut Context<Self>) {
        if !self.reading.flipped.remove(choice) {
            self.reading.flipped.insert(choice.clone());
        }
        cx.notify();
    }

    fn on_the_map(&mut self, at: &Reference, cx: &mut Context<Self>) {
        self.mode = Mode::Map;
        if matches!(self.maps.scope(), Scope::Inside(_)) {
            self.desk.update(cx, |desk, _| {
                let words = "The walk is inside a talk. Leave it to see the whole map.";
                desk.said = Some(words.to_owned());
            });
            return cx.notify();
        }
        self.look(at, cx);
    }

    pub(super) fn reading_page(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let theme = Theme::of(cx);
        let spine = div()
            .w(rems(25.0))
            .flex_none()
            .h_full()
            .border_r_1()
            .border_color(theme.line);
        div()
            .size_full()
            .flex()
            .child(spine.child(spine::show(self, cx)))
            .child(scene::show(self, cx))
    }
}
