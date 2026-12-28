use gpui::{Context, Focusable, KeyDownEvent, Window};
use swatchbook::Reference;
use swatchbook_wire::Ask;

use super::Story;
use super::maps::Scope;
use super::modes::Mode;

impl Story {
    pub(super) fn key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let key = &event.keystroke;
        if key.modifiers.platform || key.modifiers.control || key.modifiers.alt {
            return;
        }
        if self.number.focus_handle(cx).is_focused(window) {
            if key.key == "enter" {
                self.enter_number(window, cx);
            }
            return;
        }
        let typing = [&self.typing, &self.facts];
        if typing
            .iter()
            .any(|typing| typing.focus_handle(cx).is_focused(window))
        {
            if key.key == "enter" {
                self.focus.focus(window, cx);
            }
            return;
        }
        let mode = match key.key.as_str() {
            "r" => Some(Mode::Read),
            "m" => Some(Mode::Map),
            "p" => Some(Mode::Count),
            _ => None,
        };
        if let Some(mode) = mode {
            self.turn_to(mode, cx);
            return cx.stop_propagation();
        }
        match self.mode(cx) {
            Mode::Map => {}
            Mode::Count => return,
            Mode::Read => {
                if self.read_key(&key.key, cx) {
                    cx.stop_propagation();
                }
                return;
            }
        }
        self.map_key(&key.key, window, cx);
    }

    fn map_key(&mut self, key: &str, window: &mut Window, cx: &mut Context<Self>) {
        let glance = self.maps.scope() == Scope::Glance;
        let way = match key {
            "right" => Some([1.0, 0.0]),
            "left" => Some([-1.0, 0.0]),
            "down" => Some([0.0, 1.0]),
            "up" => Some([0.0, -1.0]),
            _ => None,
        };
        if let Some(way) = way {
            self.arrow(way, glance, cx);
        } else if !self.letter(key, glance, window, cx) {
            return;
        }
        cx.stop_propagation();
    }

    fn letter(
        &mut self,
        key: &str,
        glance: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        match key {
            "enter" if glance => {
                let marked = self.maps.marked.clone();
                self.go(marked.as_ref(), cx);
            }
            "enter" => {
                if let Some(at) = self.looked.clone() {
                    self.look_or_step(&at, cx);
                }
            }
            "/" => self.typing.focus_handle(cx).focus(window, cx),
            "backspace" => self.ask(&Ask::Back, cx),
            "o" => self.go(None, cx),
            "c" => {
                if let Some(at) = self.here(cx) {
                    self.desk.update(cx, |desk, cx| desk.copy(&at, cx));
                }
            }
            other => {
                let number = other.parse::<usize>().ok().and_then(|n| n.checked_sub(1));
                let Some(to) = number.and_then(|n| self.reply(n, cx)) else {
                    return false;
                };
                self.ask(&Ask::Choose(to), cx);
            }
        }
        true
    }

    fn look_or_step(&mut self, at: &Reference, cx: &mut Context<Self>) {
        match self.maps.beside(at) {
            Some(group) => self.go(Some(&group), cx),
            None => self.step_in(at, cx),
        }
    }

    fn arrow(&mut self, way: [f32; 2], glance: bool, cx: &mut Context<Self>) {
        if glance {
            self.maps
                .step(if way.iter().sum::<f32>() > 0.0 { 1 } else { -1 });
            return cx.notify();
        }
        let Some(drawn) = self.maps.drawn() else {
            return;
        };
        let from = self
            .looked
            .clone()
            .filter(|at| drawn.chart.stops.contains_key(at));
        if let Some(to) = drawn
            .chart
            .beside(from.or(self.here(cx)).as_ref(), way)
            .cloned()
        {
            self.view.uncover(self.maps.drawn(), &to);
            self.looked = Some(to);
            cx.notify();
        }
    }

    fn reply(&self, number: usize, cx: &gpui::App) -> Option<Reference> {
        let walked = self.desk.read(cx).edition.walked.as_ref()?;
        walked.at.as_ref()?;
        walked.choices.get(number).map(|choice| choice.to.clone())
    }
}
