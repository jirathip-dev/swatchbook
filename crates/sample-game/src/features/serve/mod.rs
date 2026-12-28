#![cfg(feature = "dev")]

use std::io::{self, Write as _};
use std::time::Duration;

use swatchbook::Reference;
use swatchbook_link::{Asked, Host};
use swatchbook_story::Walk;

use super::content::{ITEMS, PEOPLE, PLACES};
use super::draw::{Eye, draw};
use super::handover::{NAME, edition};
use super::look::Part;
use super::world::World;

const MARKS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/book.marks");

fn look(at: &Reference) -> &'static [Part] {
    let items = ITEMS.iter().map(|item| ("item", item.id, item.look));
    let people = PEOPLE.iter().map(|one| ("person", one.id, one.look));
    let places = PLACES.iter().map(|place| ("place", place.id, place.look));
    let mut all = items.chain(people).chain(places);
    let own = all.find(|(kind, name, _)| (*kind, *name) == (at.kind(), at.name()));
    own.map_or(&[], |(.., look)| look)
}

pub(crate) fn serve() -> io::Result<()> {
    let host = Host::open(NAME)?.marks(MARKS);
    let mut edition = edition();
    host.show(&mut edition);
    let mut walk = Walk::new(World::new(), ["talk"]);
    writeln!(
        io::stdout(),
        "{NAME}: open the Swatchbook app to look at it. Ctrl+C ends the game."
    )?;
    loop {
        match host.wait(Duration::from_secs(1)) {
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
