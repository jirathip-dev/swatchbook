#![cfg(feature = "dev")]

mod cards;
mod story;

use std::collections::BTreeSet;
use std::io::{self, Write as _};

use swatchbook::{Book, Entry, Kind, Link, Links, Marks, PICTURE, TEXT, WAY};
use swatchbook_story::{Chapter, WANTS, Walk, add_cards, add_chapters, survey};
use swatchbook_wire::{Ask, Edition};

use super::content::{
    CARDS, CHAPTERS, ENDINGS, FACTS, ITEMS, Line, PEOPLE, PLACES, QUESTS, Reply, TALKS, WANTED,
    told,
};
use super::look::bytes;
use super::world::{Then, When, World, rolls};

fn asks(when: &[When]) -> Vec<Link> {
    let mut links = Vec::new();
    for when in when {
        match when {
            When::Knows(fact) => links.push(Link::needs("fact", fact)),
            When::Has(item) => links.push(Link::needs("item", item)),
            When::Least(fact, least) => {
                links.push(Link::needs("fact", fact).note(format!("at least {least}")));
            }
            When::Any(others) => links.extend(asks(others)),
            When::Not(other) => {
                let other = asks(std::slice::from_ref(other)).into_iter();
                links.extend(other.map(|link| not(&link)));
            }
        }
    }
    links
}

fn not(link: &Link) -> Link {
    let note = format!("not {}", link.note);
    Link::to(link.to.kind(), link.to.name()).note(note.trim())
}

fn needs(when: &[When]) -> Links {
    asks(when).into_iter().collect()
}

fn does(then: &[Then]) -> impl Iterator<Item = Link> {
    let link = |then: &Then| match then {
        Then::Learn(fact) => Link::way_to("fact", fact),
        Then::Set(fact, value) => Link::way_to("fact", fact).note(value),
        Then::Give(item) => Link::way_to("item", item),
        Then::Take(item) => Link::to("item", item).note("taken"),
        Then::End(ending) => Link::way_to("ending", ending),
    };
    then.iter().map(link)
}

fn names(link: fn(&str, &str) -> Link, kind: &str, names: &[&str]) -> Links {
    names.iter().map(|name| link(kind, name)).collect()
}

fn roads_to(place: &str) -> Links {
    let roads = PLACES.iter().flat_map(|from| from.roads);
    let own = roads.filter(|(to, _)| *to == place);
    own.flat_map(|(_, when)| asks(when)).collect()
}

fn reply(talk: &str, line: &str, reply: &Reply) -> Entry {
    let to = |line| match line {
        "" => Link::to("talk", ""),
        line => Link::to("talk", &format!("{talk}/{line}")),
    };
    let ends = rolls([talk, line, reply.id]);
    let entry = ends.fold(Entry::new(reply.id), |entry, roll| {
        let all = does(roll.then).chain([to(roll.to)]);
        entry.field(roll.words, all.collect::<Links>())
    });
    entry
        .text(reply.words)
        .field("When", needs(reply.when))
        .field("Then", does(reply.then).collect::<Links>())
        .field("Leads to", to(reply.to))
}

fn line(talk: &str, line: &Line) -> Entry {
    let replies = line.replies.iter().map(|own| reply(talk, line.id, own));
    Entry::new(line.id).text(line.words).parts(replies)
}

pub(crate) type Words = dyn Fn(&str, &str) -> String;

pub(crate) fn built_in(_: &str, own: &str) -> String {
    own.to_owned()
}

pub(crate) fn book(words: &Words) -> Book {
    let mut book = Book::default();
    things(&mut book, words);
    story(&mut book);
    chapters(&mut book);
    let read = |(name, own): &(&str, &str)| cards::card(name, &words(&format!("card/{name}"), own));
    add_cards(&mut book, CARDS.iter().map(read));
    book
}

fn things(book: &mut Book, words: &Words) {
    let items = ITEMS.iter().map(|item| {
        let words = words(&format!("item/{}", item.id), item.words);
        let (name, about) = told(&words);
        let entry = Entry::new(item.id).title(name).text(about);
        entry
            .drawn(!item.look.is_empty())
            .made_of(&bytes(item.look))
            .file(format!("crates/sample-game/words/item/{}.txt", item.id))
    });
    book.add(
        Kind::new("item", "Items").expects([TEXT, PICTURE, WAY]),
        items,
    );
    let people = PEOPLE.iter().map(|person| {
        let entry = Entry::new(person.id).title(person.name).text(person.about);
        let sells = names(Link::to, "item", person.sells);
        let talks = TALKS.iter().filter(|talk| talk.with == person.id);
        let met: BTreeSet<_> = talks.map(|talk| talk.at).collect();
        entry
            .drawn(!person.look.is_empty())
            .made_of(&bytes(person.look))
            .file(file("people"))
            .field("Sells", sells)
            .field(
                "Met at",
                met.iter()
                    .map(|at| Link::to("place", at))
                    .collect::<Links>(),
            )
    });
    book.add(
        Kind::new("person", "People").expects([TEXT, PICTURE]),
        people,
    );
    let places = PLACES.iter().map(|place| {
        let roads: Vec<_> = place.roads.iter().map(|(to, _)| *to).collect();
        Entry::new(place.id)
            .title(place.name)
            .text(place.about)
            .file(file("places"))
            .drawn(!place.look.is_empty())
            .made_of(&bytes(place.look))
            .start(place.id == World::new().place)
            .field("Lying there", names(Link::way_to, "item", place.lies))
            .field("Roads", names(Link::way_to, "place", &roads))
            .field("Opens with", roads_to(place.id))
    });
    book.add(
        Kind::new("place", "Places").expects([TEXT, PICTURE, WAY]),
        places,
    );
}

fn chapters(book: &mut Book) {
    let chapters = CHAPTERS.iter().map(|own| {
        let chapter = Chapter::new(own.id)
            .title(own.name)
            .text(own.about)
            .wants(own.wants)
            .file(file("chapters"));
        own.scenes
            .iter()
            .fold(chapter, |chapter, scene| match scene.note {
                "" => chapter.scene(scene.kind, scene.name),
                "side" => chapter.side(scene.kind, scene.name),
                then => chapter.only_if(scene.kind, scene.name, then),
            })
    });
    add_chapters(book, chapters);
}

fn story(book: &mut Book) {
    let talks = TALKS.iter().map(|talk| {
        let place = PLACES.iter().find(|place| place.id == talk.at);
        let wants = WANTED.iter().find(|(id, _)| *id == talk.id);
        Entry::new(talk.id)
            .title(talk.name)
            .group(place.map_or("", |place| place.name))
            .file(file("talks"))
            .field(WANTS, wants.map_or("", |(_, wants)| *wants))
            .field("At", Link::way_from("place", talk.at))
            .field("With", Link::to("person", talk.with))
            .field("When", needs(talk.when))
            .parts(talk.lines.iter().map(|own| line(talk.id, own)))
    });
    book.add(Kind::new("talk", "Talks").expects([WAY]), talks);
    let quests = QUESTS.iter().map(|quest| {
        let steps = quest.steps.iter().map(|step| {
            Entry::new(step.id)
                .title(step.name)
                .field("Done when", needs(step.done))
        });
        Entry::new(quest.id)
            .title(quest.name)
            .text(quest.about)
            .file(file("quests"))
            .field("Begins with", Link::way_from("fact", quest.from))
            .parts(steps)
    });
    book.add(Kind::new("quest", "Quests").expects([TEXT, WAY]), quests);
    let facts = FACTS
        .iter()
        .map(|fact| Entry::new(fact.id).title(fact.name).file(file("facts")));
    book.add(Kind::new("fact", "Facts").expects([WAY]), facts);
    let endings = ENDINGS.iter().map(|ending| {
        let entry = Entry::new(ending.id).title(ending.name).text(ending.about);
        entry.file(file("endings"))
    });
    book.add(Kind::new("ending", "Endings").expects([TEXT, WAY]), endings);
}

pub(crate) const NAME: &str = "A ship in the fog";

pub(crate) fn edition(words: &Words) -> Edition {
    let mut book = book(words);
    let (world, talks) = (World::new(), ["talk"]);
    let found = survey(&book, &world, talks, 10_000);
    found.report(&mut book, ["talk", "ending"]);
    let walked = Ask::Tell.answer(&mut Walk::new(world, talks), &book);
    Edition {
        name: NAME.to_owned(),
        marks: Marks::default(),
        book,
        talks: talks.map(str::to_owned).to_vec(),
        more: ["quest", "ending"].map(str::to_owned).to_vec(),
        walked: Some(walked),
    }
}

pub(crate) fn save() -> io::Result<()> {
    io::stdout().lock().write_all(&edition(&built_in).file())
}

pub(crate) fn tell() -> io::Result<()> {
    let mut out = io::stdout().lock();
    for (at, gap) in book(&built_in).gaps().iter() {
        writeln!(out, "{at}: {}: {}", gap.title, gap.detail)?;
    }
    Ok(())
}

fn file(name: &str) -> String {
    format!("crates/sample-game/src/features/content/{name}.rs")
}

#[cfg(test)]
mod tests;
