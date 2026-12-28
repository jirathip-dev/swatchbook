use gpui::{
    AnyElement, App, Context, Entity, FocusHandle, Focusable, IntoElement, KeyDownEvent, Render,
    ScrollStrategy, UniformListScrollHandle, Window, div, prelude::*, rems, uniform_list,
};
use swatchbook::{Reference, State};

use super::bits::chip;
use super::desk::{Desk, Sheet};
use super::entry;
use super::live::Live;
use super::places::Listed;
use super::search::{Only, Row, Search, step};
use super::theme::Theme;
use super::typing::Typing;

pub(crate) const TITLE: &str = "Things";

pub(crate) const PAGE: Sheet = Sheet {
    place: 0,
    title: TITLE,
    make: |desk, _, cx| {
        let desk = desk.clone();
        let things = cx.new(|cx| Things::new(desk, cx));
        let focus = things.read(cx).focus.clone();
        (things.into(), focus)
    },
    count: Desk::count,
    keys: "Up, Down: move    /: search    C: copy    F: fine    Backspace: back    [ ] + - 0: turn and zoom",
};

pub(crate) struct Things {
    desk: Entity<Desk>,
    live: Entity<Live>,
    typing: Entity<Typing>,
    search: Search,
    focus: FocusHandle,
    scroll: UniformListScrollHandle,
    rows: Vec<Row>,
    shown: Option<Reference>,
    listed: Option<Listed>,
}

impl Things {
    fn new(desk: Entity<Desk>, cx: &mut Context<Self>) -> Self {
        let slot = desk.read(cx).slot.clone();
        let own = desk.clone();
        let live = cx.new(|_| Live::new(own, slot));
        let typing = cx.new(|cx| Typing::new("Search", cx));
        cx.observe(&desk, |things, _, cx| {
            things.live.update(cx, |_, cx| cx.notify());
            things.follow(cx);
            cx.notify();
        })
        .detach();
        cx.observe(&typing, |things, typing, cx| {
            things.search.words = typing.read(cx).text();
            cx.notify();
        })
        .detach();
        Self {
            desk,
            live,
            typing,
            search: Search::default(),
            focus: cx.focus_handle(),
            scroll: UniformListScrollHandle::new(),
            rows: Vec::new(),
            shown: None,
            listed: None,
        }
    }

    fn follow(&mut self, cx: &mut Context<Self>) {
        let listed = self.desk.read(cx).listed.clone();
        if self.listed != listed {
            if listed.is_some() {
                self.search = Search::default();
                self.typing.update(cx, Typing::clear);
            }
            self.listed = listed;
        }
    }

    fn unlist(&self, cx: &mut Context<Self>) {
        self.desk.update(cx, |desk, cx| {
            desk.listed = None;
            cx.notify();
        });
    }

    fn listed(&self, theme: &Theme, cx: &Context<Self>) -> Option<impl IntoElement + use<>> {
        let listed = self.listed.as_ref()?;
        let desk = self.desk.read(cx);
        let place = desk.places.place(&listed.place)?;
        let mut kinds = desk.edition.book.kinds();
        let kind = kinds.find(|kind| kind.id == listed.kind)?;
        let words = format!("{}: {}   \u{d7}", place.name, kind.title);
        let chip = chip("listed", words, true, theme);
        Some(
            div()
                .flex()
                .child(chip.on_click(cx.listener(|things, _, _, cx| things.unlist(cx)))),
        )
    }

    fn key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let key = &event.keystroke;
        if key.modifiers.platform || key.modifiers.control || key.modifiers.alt {
            return;
        }
        let by = match key.key.as_str() {
            "down" => 1,
            "up" => -1,
            "pagedown" => 12,
            "pageup" => -12,
            _ => 0,
        };
        if by != 0 {
            let at = self.desk.read(cx).at.clone();
            if let Some(to) = step(&self.rows, at.as_ref(), by) {
                self.desk.update(cx, |desk, cx| desk.open(&to, TITLE, cx));
            }
            return cx.stop_propagation();
        }
        if self.typing.focus_handle(cx).is_focused(window) {
            if key.key == "enter" {
                self.focus.focus(window, cx);
            }
            return;
        }
        match key.key.as_str() {
            "/" => self.typing.focus_handle(cx).focus(window, cx),
            "backspace" => self.desk.update(cx, Desk::back),
            "f" => self.desk.update(cx, Desk::turn_mark),
            "c" => self.desk.update(cx, |desk, cx| {
                if let Some(at) = desk.at.clone() {
                    desk.copy(&at, cx);
                }
            }),
            other => {
                let word = key.key_char.as_deref().unwrap_or(other);
                if !self.live.update(cx, |live, cx| live.key(word, cx)) {
                    return;
                }
            }
        }
        cx.stop_propagation();
    }

    fn filters(&self, theme: &Theme, cx: &Context<Self>) -> impl IntoElement + use<> {
        let mut kinds = div().flex().flex_wrap().gap_1();
        let all = chip("all", "All", self.search.kind.is_none(), theme);
        kinds = kinds.child(all.on_click(cx.listener(|things, _, _, cx| {
            things.search.kind = None;
            things.unlist(cx);
            cx.notify();
        })));
        for (n, kind) in self.desk.read(cx).edition.book.kinds().enumerate() {
            let on = self.search.kind.as_ref() == Some(&kind.id);
            let id = kind.id.clone();
            let one = chip(("kind", n), kind.title.clone(), on, theme);
            kinds = kinds.child(one.on_click(cx.listener(move |things, _, _, cx| {
                things.search.kind = (!on).then(|| id.clone());
                things.unlist(cx);
                cx.notify();
            })));
        }
        let mut states = div().flex().flex_wrap().gap_1();
        for (n, (only, title)) in [
            (Only::Gaps, "With gaps"),
            (Only::Changed, "Changed"),
            (Only::New, "Not marked"),
        ]
        .into_iter()
        .enumerate()
        {
            let on = self.search.only == only;
            let one = chip(("only", n), title, on, theme);
            states = states.child(one.on_click(cx.listener(move |things, _, _, cx| {
                things.search.only = if on { Only::All } else { only };
                cx.notify();
            })));
        }
        let kinds = div()
            .id("kinds")
            .max_h(rems(9.0))
            .overflow_y_scroll()
            .child(kinds);
        div()
            .flex()
            .flex_col()
            .gap_2()
            .text_size(rems(0.9))
            .children(self.listed(theme, cx))
            .child(kinds)
            .child(states)
    }

    fn list(&self, cx: &Context<Self>) -> AnyElement {
        if self.rows.is_empty() {
            let words = div().flex_1().text_color(Theme::of(cx).faint);
            return words.child("Nothing fits.").into_any_element();
        }
        let rows = cx.processor(|things: &mut Self, range: std::ops::Range<usize>, _, cx| {
            let rows = things.rows.get(range.clone()).unwrap_or_default();
            let rows = range.zip(rows.to_vec());
            rows.map(|(n, row)| line(&things.desk, n, &row, cx))
                .collect::<Vec<_>>()
        });
        uniform_list("things", self.rows.len(), rows)
            .track_scroll(&self.scroll)
            .flex_1()
            .min_h_0()
            .into_any_element()
    }
}

fn line(own: &Entity<Desk>, n: usize, row: &Row, cx: &App) -> AnyElement {
    let theme = Theme::of(cx);
    let line = div()
        .h(rems(1.75))
        .w_full()
        .flex()
        .items_center()
        .gap_2()
        .px_2();
    let at = match row {
        Row::Kind(title, count) => {
            let words = format!("{title}  {count}");
            let line = line.text_size(rems(0.85)).text_color(theme.faint);
            return line.child(div().truncate().child(words)).into_any_element();
        }
        Row::Entry(at) => at.clone(),
    };
    let desk = own.read(cx);
    let chosen = desk.at.as_ref() == Some(&at);
    let gaps = desk.open_gaps(&at);
    let state = match desk.state(&at) {
        State::Changed => Some(("changed", theme.gap)),
        State::Fine => Some(("fine", theme.fine)),
        State::New => None,
    };
    let name = div().flex_1().min_w_0().truncate().child(desk.name(&at));
    let own = own.clone();
    line.id(("thing", n))
        .rounded_md()
        .cursor_pointer()
        .when(chosen, |line| line.bg(theme.chosen))
        .hover(move |line| line.bg(if chosen { theme.chosen } else { theme.raised }))
        .child(name)
        .when(gaps > 0, |line| {
            line.child(div().text_color(theme.gap).child(gaps.to_string()))
        })
        .children(
            state.map(|(words, colour)| div().text_size(rems(0.8)).text_color(colour).child(words)),
        )
        .on_click(move |_, _, cx| own.update(cx, |desk, cx| desk.open(&at, TITLE, cx)))
        .into_any_element()
}

impl Render for Things {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        self.rows = self.search.rows(self.desk.read(cx));
        let at = self.desk.read(cx).at.clone();
        if self.shown != at {
            let place = |row: &Row| matches!(row, Row::Entry(own) if Some(own) == at.as_ref());
            if let Some(place) = self.rows.iter().position(place) {
                self.scroll.scroll_to_item(place, ScrollStrategy::Center);
            }
            self.shown = at;
        }
        let side = div()
            .w(rems(21.0))
            .flex_none()
            .h_full()
            .flex()
            .flex_col()
            .gap_2()
            .p_2()
            .border_r_1()
            .border_color(theme.line)
            .child(self.typing.clone())
            .child(self.filters(&theme, cx))
            .child(self.list(cx));
        div()
            .size_full()
            .flex()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key))
            .child(side)
            .child(entry::pane(&self.desk, &self.live, cx))
    }
}
