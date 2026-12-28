use gpui::{Context, Div, div, prelude::*, rems};
use swatchbook_story::Fact;
use swatchbook_wire::Ask;

use super::Story;
use crate::features::bits::button;
use crate::features::search::fits;
use crate::features::theme::Theme;

const MANY: usize = 12;

pub(super) fn show(story: &Story, facts: &[Fact], cx: &mut Context<Story>) -> Div {
    let theme = Theme::of(cx);
    let words = story.facts.read(cx).text();
    let mut all = div().flex_none().flex().flex_col().gap_1().pb_4();
    if facts.len() > MANY {
        all = all.child(story.facts.clone());
    }
    let mut kind = "";
    for (n, fact) in facts.iter().enumerate() {
        let desk = story.desk.read(cx);
        let name = desk.name(&fact.of);
        if !fits(&format!("{} {name}", fact.of).to_lowercase(), &words) {
            continue;
        }
        if fact.of.kind() != kind {
            kind = fact.of.kind();
            let title = desk.edition.book.kinds().find(|own| own.id == kind);
            let title = title.map_or(kind.to_owned(), |own| own.title.clone());
            all = all.child(div().pt_1().text_color(theme.faint).child(title));
        }
        all = all.child(one(n, fact, name, cx));
    }
    all
}

fn one(n: usize, fact: &Fact, name: String, cx: &mut Context<Story>) -> Div {
    let theme = Theme::of(cx);
    let line = div().flex().items_center().gap_2();
    let set = |to: i64| Ask::Set(fact.of.clone(), to);
    if fact.most <= 1 {
        let on = fact.value > 0;
        let ask = set(i64::from(!on));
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
    let step = |id: &'static str, words: &'static str, to: i64| {
        (id, words, to.clamp(0, fact.most), set(to))
    };
    let [less, more] = [
        step("less", "-", fact.value - 1),
        step("more", "+", fact.value + 1),
    ]
    .map(|(id, words, to, ask)| {
        let on = to != fact.value;
        let act = button((id, n), words, &theme)
            .flex_none()
            .opacity(if on { 1.0 } else { 0.45 });
        act.on_click(cx.listener(move |story, _, _, cx| {
            if on {
                story.ask(&ask, cx);
            }
        }))
    });
    let count = div()
        .flex_none()
        .w(rems(3.6))
        .child(format!("{} of {}", fact.value, fact.most));
    line.child(less)
        .child(count)
        .child(more)
        .child(div().min_w_0().child(name))
}
