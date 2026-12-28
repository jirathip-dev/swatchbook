use std::collections::BTreeMap;

use gpui::{
    AnyElement, App, Context, Entity, FocusHandle, IntoElement, KeyDownEvent, Render,
    ScrollStrategy, UniformListScrollHandle, Window, div, prelude::*, rems, uniform_list,
};
use swatchbook::{Reference, State};

use super::bits::chip;
use super::desk::{Desk, Sheet};
use super::theme::Theme;
use super::things;

pub(crate) const PAGE: Sheet = Sheet {
    place: 1,
    title: "Gaps",
    make: |desk, _, cx| {
        let desk = desk.clone();
        let missing = cx.new(|cx| Missing::new(desk, cx));
        let focus = missing.read(cx).focus.clone();
        (missing.into(), focus)
    },
    count: |desk| {
        rows(desk, false)
            .iter()
            .filter(|(_, own)| own.is_some())
            .count()
    },
    keys: "Up, Down: move    Enter: open    C: copy",
};

type Row = (String, Option<(Reference, String)>);

pub(crate) struct Missing {
    desk: Entity<Desk>,
    title: Option<String>,
    all: bool,
    at: usize,
    rows: Vec<Row>,
    focus: FocusHandle,
    scroll: UniformListScrollHandle,
}

pub(crate) fn rows(desk: &Desk, all: bool) -> Vec<Row> {
    let mut found: BTreeMap<&str, Vec<(Reference, String)>> = BTreeMap::new();
    for (at, gap) in desk.gaps.iter() {
        let home = desk.edition.book.home(at);
        let fine = home.is_some_and(|home| desk.state(&home) == State::Fine);
        if all || !fine {
            let own = found.entry(&gap.title).or_default();
            own.push((at.clone(), gap.detail.clone()));
        }
    }
    let mut rows = Vec::new();
    for (title, own) in found {
        rows.push((format!("{title}  {}", own.len()), None));
        rows.extend(own.into_iter().map(|one| (title.to_owned(), Some(one))));
    }
    rows
}

impl Missing {
    fn new(desk: Entity<Desk>, cx: &mut Context<Self>) -> Self {
        cx.observe(&desk, |_, _, cx| cx.notify()).detach();
        Self {
            desk,
            title: None,
            all: false,
            at: 1,
            rows: Vec::new(),
            focus: cx.focus_handle(),
            scroll: UniformListScrollHandle::new(),
        }
    }

    fn step(&mut self, by: isize, cx: &mut Context<Self>) {
        let mut to = self.at;
        while let Some(next) = to.checked_add_signed(by) {
            to = next;
            match self.rows.get(to) {
                Some((_, Some(_))) => {
                    self.at = to;
                    self.scroll.scroll_to_item(to, ScrollStrategy::Center);
                    return cx.notify();
                }
                Some(_) => {}
                None => return,
            }
        }
    }

    fn key(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let key = &event.keystroke;
        if key.modifiers.platform || key.modifiers.control || key.modifiers.alt {
            return;
        }
        let at = self.rows.get(self.at).and_then(|(_, own)| own.clone());
        match (key.key.as_str(), at) {
            ("down", _) => self.step(1, cx),
            ("up", _) => self.step(-1, cx),
            ("enter", Some((at, _))) => {
                self.desk
                    .update(cx, |desk, cx| desk.open(&at, things::TITLE, cx));
            }
            ("c", Some((at, _))) => self.desk.update(cx, |desk, cx| desk.copy(&at, cx)),
            _ => return,
        }
        cx.stop_propagation();
    }

    fn filters(&self, theme: &Theme, cx: &Context<Self>) -> impl IntoElement + use<> {
        let titles = rows(self.desk.read(cx), self.all).into_iter();
        let titles = titles
            .filter(|(_, own)| own.is_none())
            .map(|(title, _)| title);
        let mut line = div().flex().flex_wrap().gap_1().p_2().text_size(rems(0.9));
        let all = chip("all", "All", self.title.is_none(), theme);
        line = line.child(all.on_click(cx.listener(|missing, _, _, cx| {
            missing.title = None;
            cx.notify();
        })));
        for (n, words) in titles.enumerate() {
            let title = words
                .rsplit_once("  ")
                .map_or(words.as_str(), |(title, _)| title)
                .to_owned();
            let on = self.title.as_ref() == Some(&title);
            line = line.child(chip(("title", n), words, on, theme).on_click(cx.listener(
                move |missing, _, _, cx| {
                    missing.title = (!on).then(|| title.clone());
                    missing.at = 1;
                    cx.notify();
                },
            )));
        }
        let fine = chip("fine", "Also those marked as fine", self.all, theme);
        line.child(fine.on_click(cx.listener(|missing, _, _, cx| {
            missing.all = !missing.all;
            cx.notify();
        })))
    }

    fn line(&self, n: usize, cx: &Context<Self>) -> AnyElement {
        let theme = Theme::of(cx);
        let line = div()
            .h(rems(2.1))
            .w_full()
            .px_3()
            .flex()
            .items_center()
            .gap_3();
        let Some((title, own)) = self.rows.get(n) else {
            return line.into_any_element();
        };
        let Some((at, detail)) = own.clone() else {
            return line
                .items_end()
                .pb_1()
                .text_color(theme.gap)
                .child(title.clone())
                .into_any_element();
        };
        let chosen = self.at == n;
        let faint = |words: String| div().truncate().text_color(theme.faint).child(words);
        line.id(("gap", n))
            .rounded_md()
            .cursor_pointer()
            .bg(if chosen { theme.chosen } else { theme.ground })
            .hover(move |line| line.bg(if chosen { theme.chosen } else { theme.raised }))
            .child(
                div()
                    .w(rems(16.0))
                    .flex_none()
                    .truncate()
                    .child(name(&self.desk, &at, cx)),
            )
            .child(
                faint(at.to_string())
                    .w(rems(17.0))
                    .flex_none()
                    .text_size(rems(0.85)),
            )
            .child(faint(detail).flex_1().min_w_0())
            .on_click(cx.listener(move |missing, _, _, cx| {
                missing.at = n;
                missing
                    .desk
                    .update(cx, |desk, cx| desk.open(&at, things::TITLE, cx));
            }))
            .into_any_element()
    }
}

fn name(desk: &Entity<Desk>, at: &Reference, cx: &App) -> String {
    let desk = desk.read(cx);
    let home = desk.edition.book.home(at).unwrap_or_else(|| at.clone());
    desk.name(&home)
}

impl Render for Missing {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        self.rows = rows(self.desk.read(cx), self.all);
        if let Some(only) = &self.title {
            self.rows.retain(|(title, own)| match own {
                Some(_) => title == only,
                None => title
                    .rsplit_once("  ")
                    .is_some_and(|(title, _)| title == only),
            });
        }
        let lines = cx.processor(|missing: &mut Self, range: std::ops::Range<usize>, _, cx| {
            range.map(|n| missing.line(n, cx)).collect::<Vec<_>>()
        });
        let list = uniform_list("gaps", self.rows.len(), lines);
        let empty = self.rows.is_empty();
        div()
            .size_full()
            .flex()
            .flex_col()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key))
            .child(self.filters(&theme, cx))
            .when(empty, |page| {
                page.child(
                    div()
                        .p_3()
                        .text_color(theme.faint)
                        .child("Nothing is missing."),
                )
            })
            .when(!empty, |page| {
                page.child(list.track_scroll(&self.scroll).flex_1().min_h_0().px_2())
            })
    }
}
