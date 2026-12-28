#![cfg(feature = "dev")]

use std::fs;
use std::io::{self, Write as _};
use std::time::Duration;

use swatchbook::Reference;
use swatchbook_link::{Asked, Host, Watch};
use swatchbook_story::Walk;
use swatchbook_wire::{Ask, Edition};

use super::content::{ITEMS, Item, PEOPLE, PLACES};
use super::draw::{Eye, draw};
use super::handover::{NAME, built_in, edition};
use super::look::Part;
use super::world::World;

const WORDS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/words");
const MARKS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/book.marks");

fn look(at: &Reference) -> &'static [Part] {
    let items = ITEMS.iter().map(|item| ("item", item.id, item.look));
    let people = PEOPLE.iter().map(|one| ("person", one.id, one.look));
    let places = PLACES.iter().map(|place| ("place", place.id, place.look));
    let mut all = items.chain(people).chain(places);
    let own = all.find(|(kind, name, _)| (*kind, *name) == (at.kind(), at.name()));
    own.map_or(&[], |(.., look)| look)
}

fn words(item: &Item) -> String {
    let file = format!("{WORDS}/item/{}.txt", item.id);
    fs::read_to_string(file).unwrap_or_else(|_| built_in(item))
}

fn again(walk: &mut Walk<World>) -> Edition {
    let mut edition = edition(&words);
    edition.walked = Some(Ask::Tell.answer(walk, &edition.book));
    edition
}

pub(crate) fn serve() -> io::Result<()> {
    let host = Host::open(NAME)?.marks(MARKS);
    let watch = Watch::new([WORDS]);
    let mut edition = edition(&words);
    host.show(&mut edition);
    let mut walk = Walk::new(World::new(), ["talk"]);
    writeln!(
        io::stdout(),
        "{NAME}: open the Swatchbook app to look at it. Ctrl+C ends the game."
    )?;
    loop {
        if watch.changed() {
            edition = again(&mut walk);
            host.show(&mut edition);
        }
        match host.wait(Duration::from_millis(200)) {
            Some(Asked::Walk(ask)) => host.walked(&ask.answer(&mut walk, &edition.book)),
            Some(Asked::View(view)) => {
                let eye = Eye {
                    turn: view.turn,
                    tilt: view.tilt,
                    zoom: view.zoom,
                };
                host.picture(&view, draw(look(&view.at), eye, view.size));
            }
            None => {}
        }
    }
}
