mod chart;
mod counts;
mod dial;
mod facts;
mod glance;
mod keys;
mod maps;
mod modes;
mod moving;
mod outcomes;
mod panel;
mod place;
mod read;
mod roads;

use std::collections::BTreeSet;

use gpui::{
    AnyElement, Context, Entity, FocusHandle, IntoElement, Render, Window, div, prelude::*, rems,
};
use swatchbook::Reference;
use swatchbook_wire::Ask;

use super::bits::chip;
use super::desk::{Desk, Sheet};
use super::search::fits;
use super::theme::Theme;
use super::things;
use super::typing::Typing;
use maps::{Maps, Scope};
use modes::Mode;
use place::View;
use read::Reading;
use read::telling::Telling;

pub(crate) const PAGE: Sheet = Sheet {
    place: 2,
    title: "Story",
    make: |desk, _, cx| {
        let desk = desk.clone();
        let story = cx.new(|cx| Story::new(desk, cx));
        let focus = story.read(cx).focus.clone();
        (story.into(), focus)
    },
    count: |desk| desk.edition.map().stops.len(),
    keys: "R: read    M: map    P: count by place    Arrows: move    Enter: next, or step in    1 to 9: answer    Backspace: a step back    /: search    C: copy    F: approve a plan",
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Look {
    open: bool,
    been: bool,
    here: bool,
    found: Option<bool>,
}

struct Story {
    desk: Entity<Desk>,
    typing: Entity<Typing>,
    facts: Entity<Typing>,
    number: Entity<Typing>,
    turned: Option<Reference>,
    maps: Maps,
    view: View,
    looked: Option<Reference>,
    hovered: Option<Reference>,
    mode: Mode,
    reading: Reading,
    edition: u64,
    focus: FocusHandle,
}

impl Story {
    fn new(desk: Entity<Desk>, cx: &mut Context<Self>) -> Self {
        let typing = cx.new(|cx| Typing::new("Search the map", cx));
        let facts = cx.new(|cx| Typing::new("Search facts", cx));
        let number = cx.new(|cx| Typing::new("A number", cx));
        cx.observe(&desk, |story, _, cx| story.follow(cx)).detach();
        cx.observe(&typing, |_, _, cx| cx.notify()).detach();
        cx.observe(&facts, |_, _, cx| cx.notify()).detach();
        cx.observe(&number, |_, _, cx| cx.notify()).detach();
        Self {
            desk,
            typing,
            facts,
            number,
            turned: None,
            maps: Maps::default(),
            view: View::default(),
            looked: None,
            hovered: None,
            mode: Mode::default(),
            reading: Reading::default(),
            edition: 0,
            focus: cx.focus_handle(),
        }
    }

    fn follow(&mut self, cx: &mut Context<Self>) {
        let desk = self.desk.read(cx);
        let scope = self.maps.scope();
        if self.edition != desk.count_of_editions {
            self.edition = desk.count_of_editions;
            self.maps.take(desk);
            let telling = Telling::new(&desk.edition, &self.maps.groups);
            self.reading.take(telling);
            let book = &desk.edition.book;
            self.looked = self.looked.take().filter(|at| book.get(at).is_some());
        }
        let here = desk
            .edition
            .walked
            .as_ref()
            .and_then(|walked| walked.at.clone());
        let talk = here.as_ref().and_then(|at| desk.edition.book.home(at));
        let talk = talk.filter(|talk| desk.edition.talks.iter().any(|kind| kind == talk.kind()));
        self.maps.enter(desk, talk);
        self.changed(&scope);
        if let Some(here) = here {
            self.view.uncover(self.maps.drawn(), &here);
        }
        cx.notify();
    }

    fn changed(&mut self, before: &Scope) {
        if self.maps.scope() != *before {
            self.view.place = None;
        }
    }

    fn ask(&self, ask: &Ask, cx: &mut Context<Self>) {
        self.desk.update(cx, |desk, cx| {
            if !desk.runs() {
                desk.said = Some("Start the game to walk through its story.".to_owned());
                cx.notify();
            }
            desk.tell(ask);
        });
    }

    fn go(&mut self, to: Option<&Reference>, cx: &mut Context<Self>) {
        let scope = self.maps.scope();
        self.maps.go(self.desk.read(cx), to);
        self.looked = None;
        self.mode = Mode::Map;
        self.changed(&scope);
        cx.notify();
    }

    fn look(&mut self, at: &Reference, cx: &mut Context<Self>) {
        if let Some(group) = self.maps.beside(at) {
            return self.go(Some(&group), cx);
        }
        let inside = matches!(self.maps.scope(), Scope::Inside(_));
        if inside {
            return self.ask(&Ask::Choose(at.clone()), cx);
        }
        self.mode = Mode::Map;
        let scope = self.maps.scope();
        self.maps.reveal(self.desk.read(cx), at);
        self.changed(&scope);
        self.looked = Some(at.clone());
        self.view.uncover(self.maps.drawn(), at);
        cx.notify();
    }

    fn step_in(&mut self, at: &Reference, cx: &mut Context<Self>) {
        self.looked = Some(at.clone());
        self.ask(&Ask::Choose(at.clone()), cx);
    }

    fn open(&self, at: &Reference, cx: &mut Context<Self>) {
        self.desk
            .update(cx, |desk, cx| desk.open(at, things::TITLE, cx));
    }

    fn here(&self, cx: &gpui::App) -> Option<Reference> {
        let walked = self.desk.read(cx).edition.walked.as_ref();
        walked
            .and_then(|walked| walked.at.clone())
            .or(self.looked.clone())
    }

    fn looks(&self, cx: &gpui::App) -> impl Fn(&Reference) -> Look + use<> {
        let desk = self.desk.read(cx);
        let walked = desk.edition.walked.clone().unwrap_or_default();
        let open = walked.choices.iter().filter(|choice| choice.open);
        let open: BTreeSet<_> = open.map(|choice| choice.to.clone()).collect();
        let been: BTreeSet<_> = walked.path.into_iter().collect();
        let words = self.typing.read(cx).text();
        let stops = self.maps.map.stops.iter().map(|stop| &stop.at);
        let told = stops.filter(|at| fits(desk.told(at), &words));
        let found: BTreeSet<_> = told.cloned().collect();
        let searching = !words.trim().is_empty();
        move |at| Look {
            open: open.contains(at),
            been: been.contains(at),
            here: walked.at.as_ref() == Some(at),
            found: searching.then(|| found.contains(at)),
        }
    }

    fn map(&self, cx: &mut Context<Self>) -> AnyElement {
        let look = self.looks(cx);
        match (self.mode(cx), self.maps.drawn()) {
            (Mode::Read, _) => self.reading_page(cx).into_any_element(),
            (Mode::Count, _) => counts::show(self, cx),
            (_, Some(drawn)) => chart::show(self, drawn, &look, cx),
            (_, None) => glance::show(self, &look, cx),
        }
    }
}

impl Render for Story {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.view.unit = f32::from(window.rem_size()) / 16.0;
        let theme = Theme::of(cx);
        let known = !self.maps.map.stops.is_empty() || self.desk.read(cx).edition.walked.is_some();
        let walks = known && self.mode(cx) != Mode::Read;
        let side = div()
            .w(rems(22.0))
            .flex_none()
            .h_full()
            .border_l_1()
            .border_color(theme.line)
            .child(panel::show(self, cx));
        let page = div().flex_1().min_w_0().h_full();
        let page = page.when(walks, gpui::Styled::p_2);
        let body = div().flex_1().min_h_0().mt_2().flex();
        let body = body.border_t_1().border_color(theme.line);
        div()
            .size_full()
            .flex()
            .flex_col()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key))
            .child(self.top(cx))
            .children(self.whereabouts(cx))
            .child(
                body.child(page.child(self.map(cx)))
                    .when(walks, |body| body.child(side)),
            )
    }
}
