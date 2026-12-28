use gpui::{App, Div, ElementId, Entity, SharedString, Stateful, div, prelude::*, rems};
use swatchbook::Reference;

use super::desk::Desk;
use super::theme::Theme;

pub(crate) fn chip(
    id: impl Into<ElementId>,
    words: impl Into<SharedString>,
    on: bool,
    theme: &Theme,
) -> Stateful<Div> {
    let theme = *theme;
    div()
        .id(id)
        .max_w_full()
        .truncate()
        .px(rems(0.6))
        .py(rems(0.22))
        .rounded_md()
        .border_1()
        .border_color(theme.line)
        .bg(if on { theme.chosen } else { theme.raised })
        .text_color(if on { theme.ink } else { theme.faint })
        .cursor_pointer()
        .hover(move |chip| chip.border_color(theme.faint).text_color(theme.ink))
        .child(words.into())
}

pub(crate) fn button(
    id: impl Into<ElementId>,
    words: impl Into<SharedString>,
    theme: &Theme,
) -> Stateful<Div> {
    chip(id, words, false, theme).text_color(theme.ink)
}

pub(crate) fn small(words: impl Into<SharedString>, theme: &Theme) -> Div {
    div()
        .text_size(rems(0.8))
        .text_color(theme.faint)
        .child(words.into())
}

pub(crate) fn name(
    id: impl Into<ElementId>,
    desk: &Entity<Desk>,
    at: &Reference,
    page: &'static str,
    cx: &App,
) -> Stateful<Div> {
    let theme = Theme::of(cx);
    let own = desk.read(cx);
    if own.edition.book.get(at).is_none() {
        let words = format!("{at} is not there");
        return div().id(id).text_color(theme.gap).child(words);
    }
    let (desk, to) = (desk.clone(), at.clone());
    div()
        .id(id)
        .max_w_full()
        .text_color(theme.link)
        .cursor_pointer()
        .hover(gpui::Styled::underline)
        .child(own.name(at))
        .on_click(move |_, _, cx| desk.update(cx, |desk, cx| desk.open(&to, page, cx)))
}

pub(crate) fn reference(
    id: impl Into<ElementId>,
    desk: &Entity<Desk>,
    at: &Reference,
    theme: &Theme,
) -> Stateful<Div> {
    let (desk, to, theme) = (desk.clone(), at.clone(), *theme);
    div()
        .id(id)
        .flex()
        .max_w_full()
        .gap_1()
        .text_size(rems(0.8))
        .text_color(theme.faint)
        .cursor_pointer()
        .hover(move |words| words.text_color(theme.link))
        .child(at.to_string())
        .child("(copy)")
        .on_click(move |_, _, cx| desk.update(cx, |desk, cx| desk.copy(&to, cx)))
}
