use std::fmt;

use swatchbook::{Book, Colour, Entry, Kind, LOST_LINK, Link, Links, Reference, TEXT, WAY};

use crate::{Bytes, Torn, Wire};

#[derive(Debug)]
struct Weight(u32);

impl fmt::Display for Weight {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} g", self.0)
    }
}

fn game() -> Book {
    let mut book = Book::default();
    let parts = ["wick", "tin"].map(|name| Link::to("item", name).note(2));
    let lamp = Entry::new("Oil Lamp")
        .title("Oil lamp")
        .text("It smells of the sea.")
        .file("items/lamp.txt")
        .drawn(true)
        .start(true)
        .made_of(b"a model")
        .field("Weight", Weight(300))
        .field("Glass", Colour::hex(0x00ff_b040))
        .field("Parts", parts.into_iter().collect::<Links>())
        .gap("Too bright", "It outshines the moon");
    let kind = Kind::new("item", "Items").expects([TEXT, WAY]);
    book.add(kind, [lamp, Entry::new("wick"), Entry::new("wick")]);
    let hail = Entry::new("hail")
        .text("Take this.")
        .field("Gives", Link::way_to("item", "wick"));
    let keeper = Entry::new("keeper").group("The harbour").parts([hail]);
    book.add(Kind::new("talk", "Talks"), [keeper]);
    book.report(Reference::near("talk", "keeper/hail"), "Never happens", "");
    book
}

fn sent(book: &Book) -> Result<Book, Torn> {
    let mut bytes = Vec::new();
    book.put(&mut bytes);
    Book::take(&mut Bytes::new(&bytes))
}

fn everything(book: &Book) -> Vec<Reference> {
    let kinds = book.kinds().flat_map(|kind| book.of(&kind.id));
    kinds.map(|(at, _)| at.clone()).collect()
}

#[test]
fn a_book_arrives_with_the_same_entries_gaps_prints_and_users() -> Result<(), Torn> {
    let game = game();
    let app = sent(&game)?;
    let (here, there) = (game.gaps(), app.gaps());
    assert_eq!(there, here);
    assert!(here.iter().any(|(_, gap)| gap.title == LOST_LINK.title));
    assert_eq!(everything(&app), everything(&game));
    for at in everything(&game) {
        assert_eq!(app.print(&at, &there), game.print(&at, &here), "{at}");
        assert_eq!(app.users(&at), game.users(&at), "{at}");
        let [ours, theirs] = [&game, &app].map(|book| {
            let entry = book.get(&at);
            entry.map(|entry| (entry.file.clone(), entry.group.clone(), entry.start))
        });
        assert_eq!(theirs, ours, "{at}");
    }
    Ok(())
}

#[test]
fn a_colour_stays_a_colour_and_a_games_own_type_arrives_as_words() -> Result<(), Torn> {
    let app = sent(&game())?;
    let lamp = app.get(&Reference::near("item", "oil-lamp"));
    let fields = lamp.map_or(&[][..], |lamp| lamp.fields.as_slice());
    let told: Vec<_> = fields.iter().map(|field| field.value.words()).collect();
    assert_eq!(told, ["300 g", "#ffb040", "item/wick 2, item/tin 2"]);
    let colours = fields.iter().filter(|field| {
        let value: &dyn std::any::Any = field.value.as_ref();
        value.is::<Colour>()
    });
    assert_eq!(colours.count(), 1);
    Ok(())
}

#[test]
fn a_book_that_was_sent_can_be_sent_on() -> Result<(), Torn> {
    let [mut first, mut second] = [Vec::new(), Vec::new()];
    let app = sent(&game())?;
    app.put(&mut first);
    sent(&app)?.put(&mut second);
    assert_eq!(first, second);
    Ok(())
}

#[test]
fn parts_inside_parts_without_end_are_torn() {
    let deep = (0..100).fold(Entry::new("end"), |entry, _| {
        Entry::new("part").parts([entry])
    });
    let mut book = Book::default();
    book.add(Kind::new("item", "Items"), [deep]);
    assert_eq!(sent(&book).map(|_| ()), Err(Torn));
}
