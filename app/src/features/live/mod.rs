mod picture;

use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui::{
    Bounds, Context, DispatchPhase, Entity, IntoElement, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, Pixels, Point, Render, ScrollDelta, ScrollEvent, Window, canvas,
    div, prelude::*,
};
use swatchbook::Reference;
use swatchbook_wire::{View, WIDEST};

use super::desk::Desk;
use super::theme::Theme;
use picture::Picture;

pub(crate) use picture::Slot;

const AHEAD: u32 = 2;
const LIVELY: Duration = Duration::from_millis(700);
const CALM: Duration = Duration::from_millis(40);
const AWAY: Duration = Duration::from_millis(500);
const LOST: Duration = Duration::from_secs(2);

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Eye {
    turn: f32,
    tilt: f32,
    zoom: f32,
}

const FIRST: Eye = Eye {
    turn: 0.55,
    tilt: 0.35,
    zoom: 1.0,
};

impl Eye {
    fn dragged(self, x: f32, y: f32) -> Self {
        Self {
            turn: (self.turn + x * 0.01) % std::f32::consts::TAU,
            tilt: (self.tilt + y * 0.01).clamp(-1.5, 1.5),
            ..self
        }
    }

    fn zoomed(self, by: f32) -> Self {
        Self {
            zoom: (self.zoom * by.exp()).clamp(0.3, 8.0),
            ..self
        }
    }
}

pub(crate) struct Live {
    desk: Entity<Desk>,
    slot: Arc<Slot>,
    at: Option<Reference>,
    eye: Eye,
    number: u64,
    open: u32,
    asked: Instant,
    moved: Instant,
    shown: Option<Picture>,
    held: Option<Point<Pixels>>,
    waits: bool,
}

impl Live {
    pub(crate) fn new(desk: Entity<Desk>, slot: Arc<Slot>) -> Self {
        let now = Instant::now();
        Self {
            desk,
            slot,
            at: None,
            eye: FIRST,
            number: 0,
            open: 0,
            asked: now,
            moved: now,
            shown: None,
            held: None,
            waits: false,
        }
    }

    pub(crate) fn key(&mut self, key: &str, cx: &mut Context<Self>) -> bool {
        self.eye = match key {
            "[" => self.eye.dragged(-20.0, 0.0),
            "]" => self.eye.dragged(20.0, 0.0),
            "+" | "=" => self.eye.zoomed(0.15),
            "-" => self.eye.zoomed(-0.15),
            "0" => FIRST,
            _ => return false,
        };
        self.stir(cx);
        true
    }

    fn stir(&mut self, cx: &mut Context<Self>) {
        self.moved = Instant::now();
        cx.notify();
    }

    fn receive(&mut self, window: &mut Window) {
        let (came, picture) = self.slot.take();
        self.open = self.open.saturating_sub(came);
        if self.asked.elapsed() > LOST {
            self.open = 0;
        }
        let picture = picture.filter(|picture| Some(&picture.at) == self.at.as_ref());
        if let Some(picture) = picture
            && self
                .shown
                .as_ref()
                .is_none_or(|shown| shown.number < picture.number)
            && let Some(old) = self.shown.replace(picture)
        {
            old.drop_from(window);
        }
    }

    fn ask(&mut self, bounds: Bounds<Pixels>, window: &Window, cx: &mut Context<Self>) {
        let Some(at) = self.at.clone().filter(|_| self.open < AHEAD) else {
            return;
        };
        let scale = window.scale_factor();
        let size = [bounds.size.width, bounds.size.height];
        let size = size.map(|side| gpui::DevicePixels::from(side.scale(scale)));
        let size = size.map(|side| u32::try_from(i32::from(side)).unwrap_or(0).min(WIDEST));
        if size.contains(&0) {
            return;
        }
        self.number += 1;
        self.open += 1;
        self.asked = Instant::now();
        let view = View {
            at,
            number: self.number,
            size,
            turn: self.eye.turn,
            tilt: self.eye.tilt,
            zoom: self.eye.zoom,
        };
        self.desk.update(cx, |desk, _| desk.tell(&view));
    }

    fn follow(&mut self, window: &Window, cx: &mut Context<Self>) {
        let lively = self.moved.elapsed() < LIVELY || self.shown.is_none();
        if window.is_window_active() && lively {
            let own = cx.entity().downgrade();
            window.on_next_frame(move |_, cx| drop(own.update(cx, |_, cx| cx.notify())));
        } else if !self.waits {
            self.waits = true;
            let pause = if window.is_window_active() {
                CALM
            } else {
                AWAY
            };
            cx.spawn(async move |live, cx| {
                cx.background_executor().timer(pause).await;
                drop(live.update(cx, |live, cx| {
                    live.waits = false;
                    cx.notify();
                }));
            })
            .detach();
        }
    }

    fn paint(&mut self, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut Context<Self>) {
        self.receive(window);
        if let Some(shown) = &self.shown {
            shown.paint(bounds, window);
        }
        if self.desk.read(cx).runs() {
            self.ask(bounds, window, cx);
            self.follow(window, cx);
        }
        listen(&cx.entity(), window);
    }
}

fn listen(live: &Entity<Live>, window: &mut Window) {
    let (moved, up) = (live.clone(), live.clone());
    window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
        if phase == DispatchPhase::Bubble {
            moved.update(cx, |live, cx| {
                let Some(before) = live.held.filter(|_| event.dragging()) else {
                    return;
                };
                let step = event.position - before;
                live.held = Some(event.position);
                live.eye = live.eye.dragged(step.x.into(), step.y.into());
                live.stir(cx);
            });
        }
    });
    window.on_mouse_event(move |_: &MouseUpEvent, _, _, cx| {
        up.update(cx, |live, _| live.held = None);
    });
}

impl Live {
    fn words(&self, runs: bool) -> &'static str {
        let shown = self.shown.as_ref();
        let shown = shown.is_some_and(|shown| Some(&shown.at) == self.at.as_ref());
        match (runs, shown) {
            (false, _) => "The game is not running. Start it to see this live.",
            (_, false) => "The game draws it ...",
            _ => "",
        }
    }

    fn wheel(&mut self, event: &ScrollEvent, _: &mut Window, cx: &mut Context<Self>) {
        let by = match event.delta {
            ScrollDelta::Pixels(by) => f32::from(by.y) / 300.0,
            ScrollDelta::Lines(by) => by.y / 8.0,
        };
        self.eye = self.eye.zoomed(by);
        self.stir(cx);
        cx.stop_propagation();
    }

    fn press(&mut self, event: &MouseDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        self.held = Some(event.position);
        if event.click_count == 2 {
            self.eye = FIRST;
        }
        self.stir(cx);
    }
}

impl Render for Live {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let desk = self.desk.read(cx);
        let (at, runs) = (desk.at.clone(), desk.runs());
        if self.at != at {
            self.at = at;
            self.eye = FIRST;
            self.moved = Instant::now();
        }
        let words = self.words(runs);
        let own = cx.entity();
        let picture = canvas(
            |_, _, _| (),
            move |bounds, (), window, cx| {
                own.update(cx, |live, cx| live.paint(bounds, window, cx));
            },
        );
        div()
            .id("live")
            .size_full()
            .relative()
            .rounded_lg()
            .overflow_hidden()
            .bg(theme.raised)
            .cursor_grab()
            .on_mouse_down(MouseButton::Left, cx.listener(Self::press))
            .on_scroll(cx.listener(Self::wheel))
            .child(picture.absolute().top_0().left_0().size_full())
            .when(!words.is_empty(), |live| {
                let words = div()
                    .px_3()
                    .py_1()
                    .rounded_md()
                    .bg(theme.ground)
                    .child(words);
                let strip = div()
                    .absolute()
                    .bottom_3()
                    .left_0()
                    .right_0()
                    .flex()
                    .justify_center();
                live.child(strip.text_color(theme.faint).child(words))
            })
    }
}

#[cfg(test)]
mod tests;
