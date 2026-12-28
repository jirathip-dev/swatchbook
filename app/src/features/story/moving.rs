use gpui::{
    Bounds, Context, Div, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels,
    ScrollDelta, ScrollEvent, Stateful, Window, div, prelude::*,
};

use super::Story;
use super::place::Place;
use crate::features::theme::Theme;

impl Story {
    pub(super) fn measure(
        &mut self,
        room: Bounds<Pixels>,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        if self.view.room == room {
            return;
        }
        let first = !self.view.measured();
        self.view.room = room;
        if let Some(here) = self.here(cx).filter(|_| first) {
            self.view.uncover(self.maps.drawn(), &here);
        }
        let own = cx.entity().downgrade();
        window.on_next_frame(move |_, cx| drop(own.update(cx, |_, cx| cx.notify())));
    }

    fn place(&self) -> Option<Place> {
        let drawn = self.maps.drawn()?;
        Some(self.view.at(&drawn.chart))
    }

    fn hold(&mut self, event: &MouseDownEvent, _: &mut Window, _: &mut Context<Self>) {
        self.view.held = Some(event.position);
    }

    fn drop_it(&mut self, _: &MouseUpEvent, _: &mut Window, _: &mut Context<Self>) {
        self.view.held = None;
    }

    fn pull(&mut self, event: &MouseMoveEvent, _: &mut Window, cx: &mut Context<Self>) {
        let held = self.view.held.filter(|_| event.dragging());
        let (Some(before), Some(place)) = (held, self.place()) else {
            return;
        };
        let step = event.position - before;
        self.view.held = Some(event.position);
        self.view.place = Some(Place {
            left: place.left + f32::from(step.x),
            top: place.top + f32::from(step.y),
            ..place
        });
        cx.notify();
    }

    fn wheel(&mut self, event: &ScrollEvent, _: &mut Window, cx: &mut Context<Self>) {
        let Some(place) = self.place() else {
            return;
        };
        let at = event.position - self.view.room.origin;
        let at = [f32::from(at.x), f32::from(at.y)];
        let (x, y, lines) = match event.delta {
            ScrollDelta::Pixels(by) => (f32::from(by.x), f32::from(by.y), false),
            ScrollDelta::Lines(by) => (by.x * 40.0, by.y * 40.0, true),
        };
        let zooms = lines || event.modifiers.platform || event.modifiers.control;
        self.view.place = Some(if zooms {
            place.zoomed(y / 320.0, at, self.view.unit)
        } else {
            Place {
                left: place.left + x,
                top: place.top + y,
                ..place
            }
        });
        cx.notify();
    }
}

pub(super) fn board(theme: &Theme, cx: &mut Context<Story>) -> Stateful<Div> {
    div()
        .id("map")
        .size_full()
        .relative()
        .overflow_hidden()
        .rounded_lg()
        .bg(theme.raised.opacity(0.45))
        .on_mouse_down(MouseButton::Left, cx.listener(Story::hold))
        .on_mouse_up(MouseButton::Left, cx.listener(Story::drop_it))
        .on_mouse_move(cx.listener(Story::pull))
        .on_scroll(cx.listener(Story::wheel))
}
