use gpui::{Context, Div, FontWeight, SharedString, Stateful, div, prelude::*, px, rems};
use swatchbook::{Entry, Field, Reference, State, Way};
use swatchbook_story::{CARD, ONLY_IF, SIDE, WANTS};

use super::super::Story;
use super::super::panel::asks;
use super::script::{Piece, changes, script};
use super::spine::state;
use crate::features::bits::{button, reference, small};
use crate::features::theme::Theme;

const DEEPEST: usize = 5;

pub(super) fn show(story: &Story, cx: &mut Context<Story>) -> Div {
    let theme = Theme::of(cx);
    let page = div().flex_1().min_w_0().h_full().flex().flex_col();
    let Some(scene) = story.reading.scene() else {
        let words = "There is nothing to read here yet.";
        return page.p_4().text_color(theme.faint).child(words);
    };
    let at = scene.at.clone();
    let mut body = div()
        .id(SharedString::from(format!("read {at}")))
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .gap_2()
        .p_4()
        .child(head(story, &at, cx))
        .children(aside(story, cx))
        .children(plan(story, cx));
    let book = &story.desk.read(cx).edition.book;
    let text = book.get(&at).map(|entry| entry.text.clone());
    if let Some(text) = text.filter(|text| !text.is_empty()) {
        body = body.child(said(text));
    }
    body = body.children(rows(story, &at, cx));
    for (n, (depth, piece)) in script(book, &at, &story.reading.flipped)
        .into_iter()
        .enumerate()
    {
        let left = f32::from(u16::try_from(depth.min(DEEPEST)).unwrap_or(0)) * 1.6;
        let own = match piece {
            Piece::Line(line) => spoken(story, &line, cx),
            Piece::Again(line) => {
                let words = format!("Back to: {}", story.desk.read(cx).name(&line));
                small(words, &theme).text_size(rems(0.9))
            }
            Piece::Choice(choice, open) => {
                div().child(self::choice(story, &at, n, &choice, open, cx))
            }
        };
        body = body.child(own.flex_none().pl(rems(left)));
    }
    page.child(body).child(foot(story, cx))
}

fn plan(story: &Story, cx: &Context<Story>) -> Option<Div> {
    let (words, colour) = state(story, story.reading.scene()?, cx)?;
    let words = div().text_color(colour).child(format!("Planned: {words}."));
    let more = div().text_color(Theme::of(cx).faint);
    let more = more.child("It is not in the game yet.");
    Some(div().flex_none().flex().gap_2().child(words).child(more))
}

fn rows(story: &Story, at: &Reference, cx: &Context<Story>) -> Vec<Div> {
    let theme = Theme::of(cx);
    let entry = story.desk.read(cx).edition.book.get(at);
    let fields = entry.into_iter().flat_map(|entry| &entry.fields);
    let plain = fields.filter(|field| field.label != WANTS && field.value.links().is_empty());
    let row = |field: &Field| {
        let label = div().w(rems(9.0)).flex_none().text_color(theme.faint);
        let words = div().flex_1().min_w_0().child(field.value.words());
        let row = div().flex_none().flex().gap_2();
        row.child(label.child(field.label.clone())).child(words)
    };
    plain.map(row).collect()
}

fn said(text: String) -> Div {
    let text = div().child(text).text_size(rems(1.12));
    text.line_height(rems(1.6)).flex_none()
}

fn head(story: &Story, at: &Reference, cx: &mut Context<Story>) -> Div {
    let (theme, own) = (Theme::of(cx), story.desk.clone());
    let desk = own.read(cx);
    let entry = desk.edition.book.get(at);
    let mut told = Vec::new();
    for (field, link) in entry.into_iter().flat_map(Entry::links) {
        if matches!(link.way, Way::None | Way::From) && link.note.is_empty() {
            told.push(format!("{}: {}", field.label, desk.name(&link.to)));
        }
    }
    let title = div()
        .text_size(rems(1.55))
        .line_height(rems(1.95))
        .font_weight(FontWeight::MEDIUM)
        .child(desk.name(at));
    let (map, page) = (at.clone(), at.clone());
    let known = map.kind() != CARD;
    let map = button("on the map", "On the map", &theme)
        .on_click(cx.listener(move |story, _, _, cx| story.on_the_map(&map, cx)));
    let page = button("its page", "Show the entry", &theme)
        .on_click(cx.listener(move |story, _, _, cx| story.open(&page, cx)));
    let acts = div().flex().flex_wrap().items_center().gap_2();
    div()
        .flex_none()
        .flex()
        .flex_col()
        .gap_1()
        .pb_2()
        .child(title)
        .when(!told.is_empty(), |head| {
            head.child(div().text_color(theme.faint).child(told.join("    ")))
        })
        .child(
            acts.when(known, |acts| acts.child(map))
                .child(page)
                .child(reference("copy scene", &own, at, &theme)),
        )
}

fn spoken(story: &Story, at: &Reference, cx: &Context<Story>) -> Div {
    let desk = story.desk.read(cx);
    let entry = desk.edition.book.get(at);
    let (title, text) = entry.map_or_default(|entry| (entry.title.clone(), entry.text.clone()));
    let speaker = div().font_weight(FontWeight::MEDIUM).child(title.clone());
    div()
        .pt_1()
        .when(!title.is_empty(), |line| line.child(speaker))
        .child(said(text))
}

fn choice(
    story: &Story,
    scene: &Reference,
    n: usize,
    at: &Reference,
    open: Option<bool>,
    cx: &mut Context<Story>,
) -> Stateful<Div> {
    let theme = Theme::of(cx);
    let desk = story.desk.read(cx);
    let entry = desk.edition.book.get(at);
    let mut notes: Vec<_> = entry
        .into_iter()
        .filter_map(|own| asks(desk, own, true))
        .collect();
    notes.extend(entry.map_or_default(|own| changes(desk, scene, own)));
    let words = div().flex().gap_2();
    let words = words.child(div().flex_1().min_w_0().child(desk.name(at)));
    let sign = open.map(|open| if open { "Close" } else { "Read on" });
    let sign = sign.map(|sign| small(sign, &theme).flex_none().text_color(theme.link));
    let to = at.clone();
    div()
        .id(("choice", n))
        .px_3()
        .py_1()
        .rounded_md()
        .border_1()
        .border_color(theme.line)
        .bg(theme.raised)
        .child(words.children(sign))
        .children(
            notes
                .into_iter()
                .map(|note| small(note, &theme).text_size(rems(0.9))),
        )
        .when(open.is_some(), |own| {
            let own = own.cursor_pointer();
            own.hover(move |own| own.border_color(theme.link))
                .on_click(cx.listener(move |story, _, _, cx| story.flip(&to, cx)))
        })
}

fn foot(story: &Story, cx: &mut Context<Story>) -> Div {
    let theme = Theme::of(cx);
    let telling = &story.reading.telling;
    let place = story.reading.place;
    let name = |place: usize| {
        let scene = telling.scenes.get(place);
        scene.map_or_default(|scene| story.desk.read(cx).name(&scene.at))
    };
    let next = telling
        .next(place)
        .map(|next| (next, format!("Next: {} \u{2192}", name(next))));
    let sides = telling
        .sides(place)
        .into_iter()
        .map(|side| (side, name(side)));
    let sides: Vec<_> = sides.collect();
    let foot = div()
        .flex_none()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_3()
        .p_3()
        .border_t_1()
        .border_color(theme.line)
        .children(approve(story, cx));
    let foot = match next {
        Some((next, words)) => foot.child(onward(next, words, cx)),
        None => foot.child(
            div()
                .text_color(theme.faint)
                .child("Nothing comes after this."),
        ),
    };
    let some = !sides.is_empty();
    let links = sides.into_iter().map(|(side, name)| {
        let scene = telling.scenes.get(side);
        let aside = scene.and_then(|scene| scene.aside.clone());
        let link = div()
            .id(("side", side))
            .text_color(theme.link)
            .cursor_pointer();
        let link = link
            .hover(gpui::Styled::underline)
            .child(name)
            .on_click(cx.listener(move |story, _, _, cx| story.read(side, cx)));
        let pair = div().flex().flex_wrap().items_baseline().gap_x_2();
        pair.child(link)
            .children(aside.map(|aside| small(aside, &theme)))
    });
    let links: Vec<_> = links.collect();
    let also = div().text_color(theme.faint).child("Also here:");
    foot.when(some, |foot| foot.child(also)).children(links)
}

fn aside(story: &Story, cx: &Context<Story>) -> Option<Div> {
    let aside = story.reading.scene()?.aside.clone()?;
    let words = match aside.as_str() {
        SIDE => "A side story.".to_owned(),
        ONLY_IF => "You get this only sometimes.".to_owned(),
        aside => format!("You get this {aside}."),
    };
    let line = div().flex_none().text_color(Theme::of(cx).faint);
    Some(line.child(words))
}

fn approve(story: &Story, cx: &mut Context<Story>) -> Option<Stateful<Div>> {
    let theme = Theme::of(cx);
    let scene = story.reading.scene().filter(|scene| scene.planned())?;
    let words = match story.desk.read(cx).state(&scene.at) {
        State::New => "Approve",
        State::Fine => "Take the approval away",
        State::Changed => "Approve again",
    };
    let act = button("approve", words, &theme).border_color(theme.fine);
    let act = act.px_4().py_2().text_size(rems(1.12));
    Some(act.on_click(cx.listener(|story, _, _, cx| story.approve_here(cx))))
}

fn onward(next: usize, words: String, cx: &mut Context<Story>) -> Stateful<Div> {
    let theme = Theme::of(cx);
    div()
        .id("next")
        .max_w_full()
        .px_4()
        .py_2()
        .rounded(px(9.0))
        .text_size(rems(1.12))
        .bg(theme.link)
        .text_color(theme.ground)
        .cursor_pointer()
        .hover(|own| own.opacity(0.88))
        .child(words)
        .on_click(cx.listener(move |story, _, _, cx| story.read(next, cx)))
}
