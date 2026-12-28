use gpui::{Context, Div, div, prelude::*, rems};

use super::maps::Scope;
use super::{Story, chip};
use crate::features::theme::Theme;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Mode {
    #[default]
    Read,
    Map,
    Count,
}

impl Story {
    pub(super) fn mode(&self, cx: &gpui::App) -> Mode {
        let read = !self.reading.telling.chapters.is_empty();
        let count = !self.desk.read(cx).places.all.is_empty();
        let map = !self.maps.map.stops.is_empty();
        match self.mode {
            Mode::Read if read => Mode::Read,
            Mode::Count if count => Mode::Count,
            _ if map || !count => Mode::Map,
            _ => Mode::Count,
        }
    }

    pub(super) fn turn_to(&mut self, mode: Mode, cx: &mut Context<Self>) {
        self.mode = mode;
        cx.notify();
    }

    pub(super) fn top(&self, cx: &Context<Self>) -> Div {
        let (theme, scope, mode) = (Theme::of(cx), self.maps.scope(), self.mode(cx));
        let row = div().flex_none().h(rems(2.1)).flex().items_center().gap_2();
        let mut top = row.mx_2().mt_2();
        for (own, id, title, on) in [
            (
                Mode::Read,
                "read",
                "Read",
                !self.reading.telling.chapters.is_empty(),
            ),
            (Mode::Map, "map", "Map", !self.maps.map.stops.is_empty()),
            (
                Mode::Count,
                "count",
                "Count by place",
                !self.desk.read(cx).places.all.is_empty(),
            ),
        ] {
            if on {
                let one = chip(id, title, mode == own, &theme).flex_none();
                top = top.child(one.on_click(cx.listener(move |story, _, _, cx| {
                    story.turn_to(own, cx);
                })));
            }
        }
        if mode == Mode::Count {
            return top.child("The thinnest place first. Click a number for its list.");
        }
        if mode == Mode::Read {
            return top;
        }
        let inside = matches!(scope, Scope::Inside(_));
        if self.maps.long() && !inside {
            let glance = chip("glance", "At a glance", scope == Scope::Glance, &theme).flex_none();
            top = top.child(glance.on_click(cx.listener(|story, _, _, cx| story.go(None, cx))));
        }
        let words = match &scope {
            Scope::Glance => String::new(),
            Scope::Group(name) => name.clone(),
            Scope::Whole => "The whole story".to_owned(),
            Scope::Inside(talk) => format!("Inside: {}", self.desk.read(cx).name(talk)),
        };
        top = top
            .child(div().min_w_0().truncate().child(words))
            .child(div().flex_1());
        let search = div().w(rems(15.0)).flex_none().child(self.typing.clone());
        top.when(!inside, |top| top.child(search))
    }

    pub(super) fn whereabouts(&self, cx: &Context<Self>) -> Option<Div> {
        let (theme, desk, mode) = (Theme::of(cx), self.desk.read(cx), self.mode(cx));
        let reading = self.reading.scene().map(|scene| scene.at.clone());
        let at = match mode {
            Mode::Read => reading,
            Mode::Map => {
                let here = self.here(cx);
                let home = here.and_then(|at| desk.edition.book.home(&at));
                home.or(reading)
            }
            Mode::Count => None,
        };
        let words = self.reading.telling.whereabouts(desk, &at?);
        if words.is_empty() {
            return None;
        }
        let line = div()
            .flex_none()
            .flex()
            .flex_wrap()
            .gap_x_2()
            .mx_2()
            .mt_2()
            .px_3()
            .py(rems(0.4))
            .rounded_md()
            .bg(theme.chosen);
        let words = words.into_iter().enumerate().map(|(n, words)| {
            let dot = div().text_color(theme.faint).child("\u{b7}");
            div()
                .flex()
                .gap_2()
                .when(n > 0, |own| own.child(dot))
                .child(words)
        });
        Some(line.children(words.collect::<Vec<_>>()))
    }
}
