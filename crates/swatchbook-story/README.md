# swatchbook-story

The story of a game as a map, and a walk through it. No window, no files, only values.

The map comes from the links in the book. The walk comes from the game: it implements `World`, and the walk asks it
about each talk and reply by reference. Conditions never leave the game, so the walk can't disagree with it.

```rust
use swatchbook::{Book, Entry, Kind, Link, Reference};
use swatchbook_story::{Fact, Map, Walk, World};

#[derive(Clone)]
struct Night {
    lit: bool,
}

impl World for Night {
    fn open(&self, at: &Reference) -> bool {
        at.name() != "captain" || self.lit
    }
    fn choose(&mut self, at: &Reference) -> Option<Reference> {
        self.lit |= at.name() == "keeper/hail/light";
        (at.name() == "keeper").then(|| Reference::near("talk", "keeper/hail"))
    }
    fn facts(&self) -> Vec<Fact> {
        vec![Fact { of: Reference::near("fact", "lamp-lit"), value: self.lit.into(), most: 1 }]
    }
    fn set(&mut self, _: &Reference, value: i64) {
        self.lit = value > 0;
    }
}

let mut book = Book::default();
let light = Entry::new("light").field("Then", Link::way_to("fact", "lamp-lit"));
let keeper = Entry::new("keeper").parts([Entry::new("hail").parts([light])]);
let captain = Entry::new("captain").field("When", Link::needs("fact", "lamp-lit"));
book.add(Kind::new("talk", "Talks"), [keeper, captain]);

let map = Map::story(&book, ["talk"]);
assert_eq!(map.roads.len(), 1);

let mut walk = Walk::new(Night { lit: false }, ["talk"]);
let captain: Reference = "talk/captain".parse()?;
assert!(!walk.choose(&captain));
walk.set(&"fact/lamp-lit".parse()?, 1);
assert!(walk.choose(&captain));
# Ok::<(), swatchbook::BadReference>(())
```

## A long story

A map with hundreds of stops can't be read at once. `Groups` sorts them by the chapter or place that `Entry::group`
names, and counts the roads between groups. `Groups::part` is the map of one group, in which every other group is a
single stop.

## A chart, in plain numbers

`Chart` gives every stop of a map a place, and `boxes` and `tiles` lay out a glance at all groups. They only give
numbers, so any window can draw them. `Chart::beside` finds the next stop for an arrow key.

## What a game says

- **In the book.** `Link::way_to` on what a reply gives, and `Link::needs` on what a talk or reply waits for. The map
  joins the two. A condition that asks for the opposite is a plain link.
- **As rules.** `open`, `choose`, `facts` and `set`. `choose` gives the line or the ending that comes next.
- **If it holds its own talk.** `leave` when a person walks out of one, and `resume` when a number has changed inside one.
- **If it needs them.** `least` for numbers below 0, and `outcomes` with `choose_as` for replies that roll.
- **As parts.** A talk's lines are its parts, and a line's replies are the line's parts.

## Survey

`survey` tries every choice, and every outcome of a roll, by the game's own rules and reports what never happens. It stops at a limit. If it stopped
early, it reports nothing, since it can't know. A small story takes a moment. A large one may have too many states:
then start it from a world where most of the story has already happened.
