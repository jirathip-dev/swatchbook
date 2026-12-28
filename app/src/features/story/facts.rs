use gpui::{Context, Div, Focusable, KeyDownEvent, Stateful, Window, div, prelude::*, rems};
use swatchbook::Reference;
use swatchbook_story::Dial;
use swatchbook_wire::Ask;

use super::{Story, dial};
use crate::features::bits::{button, chip, small};
use crate::features::desk::Desk;
use crate::features::search::fits;
use crate::features::theme::Theme;
use crate::features::typing::Typing;

const MANY: usize = 12;

pub(super) fn show(story: &Story, facts: &[Dial], cx: &mut Context<Story>) -> Div {
    let theme = Theme::of(cx);
    let words = story.facts.read(cx).text();
    let mut all = div().flex_none().flex().flex_col().gap_1().pb_4();
    if facts.len() > MANY {
        all = all.child(story.facts.clone());
    }
    let mut kind = "";
    for (n, fact) in facts.iter().enumerate() {
        let desk = story.desk.read(cx);
        let name = called(desk, &fact.of);
        if !fits(&format!("{} {name}", fact.of).to_lowercase(), &words) {
            continue;
        }
        if fact.of.kind() != kind {
            kind = fact.of.kind();
            let title = desk.edition.book.kinds().find(|own| own.id == kind);
            let title = title.map_or(kind.to_owned(), |own| own.title.clone());
            all = all.child(div().pt_1().text_color(theme.faint).child(title));
        }
        all = all.child(one(story, n, fact, name, cx));
    }
    all
}

fn called(desk: &Desk, of: &Reference) -> String {
    let (own, book) = (desk.name(of), &desk.edition.book);
    let titled = book.get(of).is_some_and(|entry| !entry.title.is_empty());
    match of.whole() {
        Some(whole) if !titled => format!("{}: {own}", desk.name(&whole)),
        _ => own,
    }
}

fn one(story: &Story, n: usize, fact: &Dial, name: String, cx: &mut Context<Story>) -> Div {
    let theme = Theme::of(cx);
    let line = div().flex().items_center().gap_2();
    if dial::is_switch(fact) {
        let on = fact.value > 0;
        let ask = Ask::Set(fact.of.clone(), i64::from(!on));
        let mark = div()
            .size(rems(1.05))
            .flex_none()
            .rounded_sm()
            .border_1()
            .border_color(theme.faint);
        let mark = mark.bg(if on { theme.fine } else { theme.raised });
        let whole = div()
            .id(("fact", n))
            .flex()
            .min_w_0()
            .items_center()
            .gap_2()
            .cursor_pointer()
            .hover(move |line| line.text_color(theme.link))
            .child(mark)
            .child(div().min_w_0().child(name));
        return line.child(whole.on_click(cx.listener(move |story, _, _, cx| story.ask(&ask, cx))));
    }
    let count = button(("number", n), dial::told(fact), &theme).flex_none();
    let own = fact.clone();
    let count = count.on_click(cx.listener(move |story, _, window, cx| {
        story.turn(&own, window, cx);
    }));
    let line = line
        .child(step(fact, n, "-", -1, cx))
        .child(count)
        .child(step(fact, n, "+", 1, cx))
        .child(div().min_w_0().child(name));
    let turned = story.turned.as_ref() == Some(&fact.of);
    div()
        .child(line)
        .when(turned, |all| all.child(opened(story, fact, cx)))
}

fn step(
    fact: &Dial,
    n: usize,
    sign: &'static str,
    by: i64,
    cx: &mut Context<Story>,
) -> Stateful<Div> {
    let theme = Theme::of(cx);
    let ask = dial::step(fact, by).map(|to| Ask::Set(fact.of.clone(), to));
    let act = button((sign, n), sign, &theme)
        .flex_none()
        .opacity(if ask.is_some() { 1.0 } else { 0.45 });
    act.on_click(cx.listener(move |story, _, _, cx| {
        if let Some(ask) = &ask {
            story.ask(ask, cx);
        }
    }))
}

fn opened(story: &Story, fact: &Dial, cx: &mut Context<Story>) -> Div {
    let theme = Theme::of(cx);
    let values = dial::values(fact);
    let all = div().flex().flex_wrap().items_center().gap_1().py_1();
    if values.is_empty() {
        let words = match dial::typed(fact, &story.number.read(cx).text()) {
            Ok(value) => format!("Enter sets it to {value}."),
            Err(words) => words,
        };
        let field = div().w(rems(9.0)).flex_none().child(story.number.clone());
        let field = field.capture_key_down(cx.listener(|story, event, window, cx| {
            let event: &KeyDownEvent = event;
            if event.keystroke.key == "escape" {
                cx.stop_propagation();
                story.set(None, window, cx);
            }
        }));
        return all.child(field).child(small(words, &theme));
    }
    let of = &fact.of;
    let pick = |(n, value): (usize, i64)| {
        let ask = (value != fact.value).then(|| Ask::Set(of.clone(), value));
        let pick = chip(("value", n), value.to_string(), ask.is_none(), &theme).flex_none();
        pick.on_click(cx.listener(move |story, _, window, cx| {
            story.set(ask.as_ref(), window, cx);
        }))
    };
    let picks: Vec<_> = values.into_iter().enumerate().map(pick).collect();
    all.children(picks)
}

impl Story {
    fn turn(&mut self, fact: &Dial, window: &mut Window, cx: &mut Context<Self>) {
        let again = self.turned.as_ref() == Some(&fact.of);
        self.set(None, window, cx);
        if !again {
            self.turned = Some(fact.of.clone());
            if dial::values(fact).is_empty() {
                self.number.focus_handle(cx).focus(window, cx);
            }
        }
    }

    pub(super) fn set(&mut self, ask: Option<&Ask>, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(ask) = ask {
            self.ask(ask, cx);
        }
        self.turned = None;
        self.number.update(cx, Typing::clear);
        self.focus.focus(window, cx);
        cx.notify();
    }

    pub(super) fn enter_number(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let walked = self.desk.read(cx).edition.walked.as_ref();
        let mut facts = walked.into_iter().flat_map(|walked| &walked.facts);
        let Some(fact) = facts.find(|fact| Some(&fact.of) == self.turned.as_ref()) else {
            return self.set(None, window, cx);
        };
        if let Ok(value) = dial::typed(fact, &self.number.read(cx).text()) {
            let ask = (value != fact.value).then(|| Ask::Set(fact.of.clone(), value));
            self.set(ask.as_ref(), window, cx);
        }
    }
}

#[cfg(test)]
mod tests;
