use std::ops::Range;

use gpui::{
    Bounds, ClipboardItem, Context, ElementInputHandler, EntityInputHandler, FocusHandle,
    Focusable, IntoElement, KeyDownEvent, Pixels, Point, Render, UTF16Selection, Window, canvas,
    div, prelude::*, px, rems,
};

use super::theme::Theme;

pub(crate) struct Typing {
    text: String,
    marked: String,
    hint: &'static str,
    focus: FocusHandle,
}

impl Typing {
    pub(crate) fn new(hint: &'static str, cx: &mut Context<Self>) -> Self {
        Self {
            text: String::new(),
            marked: String::new(),
            hint,
            focus: cx.focus_handle(),
        }
    }

    pub(crate) fn text(&self) -> String {
        format!("{}{}", self.text, self.marked)
    }

    pub(crate) fn clear(&mut self, cx: &mut Context<Self>) {
        self.text.clear();
        self.marked.clear();
        cx.notify();
    }

    fn put(&mut self, text: &str, cx: &mut Context<Self>) {
        self.marked.clear();
        let plain = text.chars().filter(|letter| !letter.is_control());
        self.text.extend(plain);
        cx.notify();
    }

    fn key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let key = &event.keystroke;
        let command = key.modifiers.platform || key.modifiers.control;
        match key.key.as_str() {
            "backspace" if command => self.text.clear(),
            "backspace" if key.modifiers.alt => {
                let words = self.text.trim_end();
                let last = words.rfind(' ').map_or(0, |space| space + 1);
                self.text.truncate(last);
            }
            "backspace" => drop(self.text.pop()),
            "v" if command => {
                let text = cx
                    .read_from_clipboard()
                    .and_then(|item: ClipboardItem| item.text());
                self.put(&text.unwrap_or_default(), cx);
            }
            "escape" if !self.text.is_empty() => self.text.clear(),
            "escape" => window.blur(cx),
            _ => return,
        }
        cx.stop_propagation();
        cx.notify();
    }
}

impl Focusable for Typing {
    fn focus_handle(&self, _: &gpui::App) -> FocusHandle {
        self.focus.clone()
    }
}

impl EntityInputHandler for Typing {
    fn text_for_range(
        &mut self,
        range: Range<usize>,
        _: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<String> {
        let units: Vec<_> = self.text().encode_utf16().collect();
        String::from_utf16(units.get(range)?).ok()
    }

    fn selected_text_range(
        &mut self,
        _: bool,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        let end = self.text().encode_utf16().count();
        Some(UTF16Selection {
            range: end..end,
            reversed: false,
        })
    }

    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        let start = self.text.encode_utf16().count();
        let long = self.marked.encode_utf16().count();
        (long > 0).then_some(start..start + long)
    }

    fn unmark_text(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        let marked = std::mem::take(&mut self.marked);
        self.put(&marked, cx);
    }

    fn replace_text_in_range(
        &mut self,
        _: Option<Range<usize>>,
        text: &str,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.put(text, cx);
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        _: Option<Range<usize>>,
        text: &str,
        _: Option<Range<usize>>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        text.clone_into(&mut self.marked);
        cx.notify();
    }

    fn bounds_for_range(
        &mut self,
        _: Range<usize>,
        bounds: Bounds<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        Some(bounds)
    }

    fn character_index_for_point(
        &mut self,
        _: Point<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<usize> {
        None
    }
}

impl Render for Typing {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let focused = self.focus.is_focused(window);
        let (own, focus) = (cx.entity(), self.focus.clone());
        let input = canvas(
            |_, _, _| (),
            move |bounds, (), window, cx| {
                window.handle_input(&focus, ElementInputHandler::new(bounds, own), cx);
            },
        );
        let empty = self.text.is_empty() && self.marked.is_empty();
        let caret = div().w(px(2.0)).h(rems(1.1)).flex_none().bg(theme.ink);
        div()
            .id("typing")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key))
            .on_click(cx.listener(|typing, _, window, cx| typing.focus.focus(window, cx)))
            .relative()
            .flex()
            .items_center()
            .overflow_hidden()
            .px_2()
            .h(rems(2.0))
            .rounded_md()
            .border_1()
            .border_color(if focused { theme.link } else { theme.line })
            .cursor_text()
            .child(input.absolute().size_full().top_0().left_0())
            .child(self.text.clone())
            .child(div().underline().child(self.marked.clone()))
            .when(focused, |field| field.child(caret))
            .when(empty, |field| {
                field.child(div().text_color(theme.faint).child(self.hint))
            })
    }
}
