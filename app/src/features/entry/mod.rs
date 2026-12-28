use std::any::Any;

use gpui::{
    App, Div, Entity, FontWeight, IntoElement, SharedString, div, prelude::*, px, rems, rgb,
};
use swatchbook::{Colour, Entry, Field, Reference, State};

use super::bits::{button, name, reference, small};
use super::desk::Desk;
use super::live::Live;
use super::theme::Theme;
use super::things::TITLE;

pub(crate) fn pane(own: &Entity<Desk>, live: &Entity<Live>, cx: &App) -> Div {
    let (theme, desk) = (Theme::of(cx), own.read(cx));
    let pane = div()
        .flex_1()
        .min_w_0()
        .h_full()
        .flex()
        .flex_col()
        .gap_2()
        .p_3();
    let Some(at) = desk.at.clone() else {
        let words = "Choose something on the left.";
        return pane
            .items_center()
            .justify_center()
            .text_color(theme.faint)
            .child(words);
    };
    let drawn = desk.edition.book.get(&at).is_some_and(|entry| entry.drawn);
    let picture = div().flex_1().min_w_0().h_full().child(live.clone());
    let body = div().flex_1().min_h_0().flex().gap_3();
    pane.child(head(own, &at, cx)).child(
        body.when(drawn, |body| body.child(picture))
            .child(words(own, &at, cx)),
    )
}

fn head(own: &Entity<Desk>, at: &Reference, cx: &App) -> Div {
    let (theme, desk) = (Theme::of(cx), own.read(cx));
    let (said, act, colour) = match desk.state(at) {
        State::New => ("", "Mark as fine", theme.faint),
        State::Fine => ("Marked as fine", "Take the mark away", theme.fine),
        State::Changed => ("Changed since you looked", "Mark as fine again", theme.gap),
    };
    let title = div()
        .text_size(rems(1.55))
        .line_height(rems(1.95))
        .font_weight(FontWeight::MEDIUM)
        .child(desk.name(at));
    let (copy, mark, to) = (own.clone(), own.clone(), at.clone());
    let copy = button("copy", "Copy reference", &theme)
        .on_click(move |_, _, cx| copy.update(cx, |desk, cx| desk.copy(&to, cx)));
    let mark =
        button("mark", act, &theme).on_click(move |_, _, cx| mark.update(cx, Desk::turn_mark));
    let acts = div().flex().flex_wrap().items_center().gap_2();
    let acts = acts
        .child(copy)
        .child(mark)
        .child(div().text_color(colour).child(said));
    let at = small(at.to_string(), &theme);
    div()
        .flex()
        .flex_col()
        .gap_1()
        .child(title)
        .child(at)
        .child(acts)
}

fn words(own: &Entity<Desk>, at: &Reference, cx: &App) -> impl IntoElement {
    let (theme, desk) = (Theme::of(cx), own.read(cx));
    let depth = |part: &Reference| part.name().split('/').count();
    let mut all = div()
        .id(SharedString::from(format!("words {at}")))
        .flex_1()
        .min_w_0()
        .h_full()
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .gap_2()
        .pb_4();
    for (part, entry) in desk.edition.book.parts(at) {
        let inside = u16::try_from(depth(&part) - depth(at)).unwrap_or(0);
        let left = f32::from(inside.saturating_sub(1)) * 1.4;
        all = all.child(div().flex_none().pl(rems(left)).child(body(
            own,
            &part,
            entry,
            inside > 0,
            cx,
        )));
    }
    let file = desk
        .edition
        .book
        .get(at)
        .map_or("", |entry| entry.file.as_str());
    all.children(users(own, at, cx))
        .child(small(file.to_owned(), &theme))
}

fn body(own: &Entity<Desk>, at: &Reference, entry: &Entry, inside: bool, cx: &App) -> Div {
    let (theme, desk) = (Theme::of(cx), own.read(cx));
    let mut body = div().flex().flex_col().gap_1();
    if inside {
        let id = SharedString::from(format!("copy {at}"));
        let line = div().flex().flex_wrap().items_center().gap_2().pt_1();
        let line = line.border_t_1().border_color(theme.line);
        let title = div()
            .max_w_full()
            .font_weight(FontWeight::MEDIUM)
            .child(entry.title.clone());
        body = body.child(line.child(title).child(reference(id, own, at, &theme)));
    }
    if !entry.text.is_empty() {
        body = body.child(entry.text.clone());
    }
    for gap in desk.gaps.of(at) {
        let dot = div().flex_none().size(px(9.0)).rounded_full().bg(theme.gap);
        let line = div().flex().flex_wrap().items_center().gap_2().child(dot);
        let line = line.child(
            div()
                .max_w_full()
                .text_color(theme.gap)
                .child(gap.title.clone()),
        );
        body = body.child(
            line.child(
                div()
                    .max_w_full()
                    .text_color(theme.faint)
                    .child(gap.detail.clone()),
            ),
        );
    }
    for (number, field) in entry.fields.iter().enumerate() {
        body = body.child(row(own, at, number, field, cx));
    }
    body
}

fn row(own: &Entity<Desk>, at: &Reference, number: usize, field: &Field, cx: &App) -> Div {
    let theme = Theme::of(cx);
    let label = div()
        .w(rems(7.0))
        .flex_none()
        .text_color(theme.faint)
        .child(field.label.clone());
    let mut value = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x_3();
    let links = field.value.links();
    for (n, link) in links.iter().enumerate() {
        let id = SharedString::from(format!("{at} {number} {n}"));
        let note = div().text_color(theme.faint).child(link.note.clone());
        let one = div()
            .flex()
            .max_w_full()
            .gap_1()
            .child(name(id, own, &link.to, TITLE, cx));
        value = value.child(one.when(!link.note.is_empty(), |one| one.child(note)));
    }
    if links.is_empty() {
        let any: &dyn Any = field.value.as_ref();
        if let Some(Colour([red, green, blue])) = any.downcast_ref::<Colour>() {
            let colour = rgb(u32::from_be_bytes([0, *red, *green, *blue]));
            value = value.child(div().w(rems(2.2)).h(rems(1.2)).rounded_sm().bg(colour));
        }
        value = value.child(div().max_w_full().child(field.value.words()));
    }
    div().flex().gap_2().child(label).child(value)
}

fn users(own: &Entity<Desk>, at: &Reference, cx: &App) -> Option<Div> {
    let (theme, desk) = (Theme::of(cx), own.read(cx));
    let book = &desk.edition.book;
    let mut others = Vec::new();
    for (part, _) in book.parts(at) {
        for user in book.users(&part) {
            let home = book.home(&user.by).unwrap_or_else(|| user.by.clone());
            let more = [user.field.as_str(), &user.link.note].join(" ");
            let one = (home, more.trim_end().to_owned());
            if one.0 != *at && !others.contains(&one) {
                others.push(one);
            }
        }
    }
    if others.is_empty() {
        return None;
    }
    let mut all = div()
        .flex_none()
        .flex()
        .flex_col()
        .gap_1()
        .p_3()
        .rounded_lg()
        .bg(theme.raised);
    all = all.child(div().text_color(theme.faint).child("Named by"));
    for (n, (home, more)) in others.into_iter().enumerate() {
        let id = SharedString::from(format!("user {n}"));
        let line = div()
            .flex()
            .flex_wrap()
            .gap_x_2()
            .child(name(id, own, &home, TITLE, cx));
        all = all.child(line.child(div().max_w_full().text_color(theme.faint).child(more)));
    }
    Some(all)
}
