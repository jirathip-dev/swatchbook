# How a game joins Swatchbook

The app shows the book of a running game. The game says what it holds, and answers when the app asks for a picture or a
step in the story. Its own files stay the source, and its players never get any of this.

## 1. See it first

In one terminal, start the sample game:

```sh
cargo run --release -p sample-game -- --serve
```

[Install the app](../app/README.md#install-it-on-a-mac) with `app/install`, and open Swatchbook. It finds the game by
itself and says "Running: A ship in the fog".

## 2. Add the crates, for developers only

Put them behind a feature that is off in a release. Pin one commit, the same for all four.

```toml
[dependencies]
swatchbook = { git = "https://github.com/jirathip-dev/swatchbook", rev = "…", optional = true }
swatchbook-link = { git = "https://github.com/jirathip-dev/swatchbook", rev = "…", optional = true }
swatchbook-story = { git = "https://github.com/jirathip-dev/swatchbook", rev = "…", optional = true }
swatchbook-wire = { git = "https://github.com/jirathip-dev/swatchbook", rev = "…", optional = true }

[features]
dev = ["dep:swatchbook", "dep:swatchbook-link", "dep:swatchbook-story", "dep:swatchbook-wire"]
```

They bring in no other package.

## 3. Begin with one kind

This is a whole game side. It shows two things, and draws each as a plain square.

```rust,no_run
use std::time::Duration;
use swatchbook::{Book, Entry, Kind, Link, PICTURE, TEXT};
use swatchbook_link::{Asked, Host};
use swatchbook_wire::Edition;

const MARKS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/book.marks");

fn edition() -> Edition {
    let lamp = Entry::new("oil-lamp")
        .title("Oil lamp")
        .text("It smells of the sea.")
        .file("content/items/oil_lamp.txt")
        .drawn(true)
        .field("Burns", Link::to("item", "lamp-oil"));
    let oil = Entry::new("lamp-oil").title("A jar of lamp oil").drawn(true);
    let mut book = Book::default();
    book.add(Kind::new("item", "Items").expects([TEXT, PICTURE]), [lamp, oil]);
    Edition { book, ..Edition::default() }
}

fn main() -> std::io::Result<()> {
    let host = Host::open("A quiet night")?.marks(MARKS);
    host.show(&mut edition());
    loop {
        if let Some(Asked::View(view)) = host.wait(Duration::from_millis(200)) {
            let [wide, high] = view.size;
            let points = (0..wide * high).flat_map(|_| [217, 154, 61, 255]);
            host.picture(&view, points.collect());
        }
    }
}
```

Run it, and the app shows both things, the link between them, and one gap: the jar of oil has no words yet.

In a real game there are two places for this loop:

- **A thread of its own.** This is the simpler one, and the game never waits. The thread owns the `Host`, the content, the
  walk of step 6, and what it draws with: a second device that draws to a texture, with no window.
- **The frame loop.** Ask `host.asked()` until it gives nothing, once a frame. Choose this if the pictures need what the
  game has already loaded. The game then draws them between its own frames, and none while it stands still.

```rust,no_run
use std::{io, thread, time::Duration};
use swatchbook_link::{Asked, Host};
use swatchbook_wire::Edition;

fn open_book() -> io::Result<()> {
    let host = Host::open("A quiet night")?;
    thread::spawn(move || {
        // Make the device that draws, and read the content, here.
        host.show(&mut Edition::default());
        loop {
            if let Some(Asked::View(view)) = host.wait(Duration::from_millis(200)) {
                println!("Draw {} here, and answer with `host.picture`", view.at);
            }
        }
    });
    Ok(())
}
```

The thread ends with the game. The app then sees that the game is gone, and tidies up after it.

## 4. Add the rest of the content

One kind at a time, from the types that the game already loads. The sample game does it in
[one file](../crates/sample-game/src/features/handover/mod.rs).

- **Names.** Use the name that the content already has. `item/oil-lamp` is what people paste into a message.
- **Links.** Give each link as a field: what a person sells, where a road goes. The app shows them from both sides, and
  finds those that lead nowhere.
- **Ways.** Use `Link::way_to` when the player comes to a thing through it, and let the kind expect `WAY`. The app then
  lists what no player can ever reach.
- **Where ways begin.** At every entry with `start(true)`, and at **every entry of a kind that does not expect `WAY`**. So
  if people don't expect it, all people count as reached, and so does what they sell. If a list of lost things looks too
  short, let more kinds expect `WAY`, and mark the real start.
- **Places.** Say with `Entry::group` which place or chapter a thing belongs to, or give it a field with a plain link to
  the place, such as "Found in". The app then counts what each place has, the thinnest first. This works without talks too. A
  thing with no picture of its own also shows the picture of its place, if it belongs to just one.
- **What a kind expects.** Say only what every entry of the kind should have. If nearly all of them show a gap, the kind
  expects too much. Leave `PICTURE` out until the game draws that kind (step 5).
- **Files.** `file` says where the entry is written, so that whoever gets the reference knows where to look.

`Host::marks` names the file for what a person has marked as fine. Keep it in the game's repo. Give a full path, as in step
3: another one depends on the folder that the game was started from. Put this line in `.gitattributes`:

```text
book.marks merge=union
```

## 5. Draw the pictures

A `View` says which entry, how large, and from where: its turn, tilt and zoom. Draw that one thing with the game's own
renderer into a texture, read it back, and give the pixels to `Host::picture`, row by row, four bytes a point: red,
green, blue, alpha.

**What turns is the thing, not the camera.** With `turn` and `tilt` at 0, the camera looks at its front, level with its
middle. The thing first turns about its own height, then it tips. Angles are in radians.

| When this grows | You see |
|---|---|
| `turn` | Its front goes to the right |
| `tilt` | Its front goes down, and more of its top shows. From -1.5 to 1.5 |
| `zoom` | It gets larger. At 1 all of it fits, from every side |

If moving the camera is easier, put it here, looking at the middle of the thing. This is for `y` up, the front facing `+z`,
and `x` to the right as you look at the front:

```rust
fn camera(turn: f32, tilt: f32, distance: f32) -> [f32; 3] {
    [-turn.sin() * tilt.cos(), tilt.sin(), turn.cos() * tilt.cos()].map(|part| part * distance)
}

assert_eq!(camera(0.0, 0.0, 3.0), [0.0, 0.0, 3.0]);
```

Let the light stay with the camera, so that every side can be seen.

- Say `drawn(true)` only for what the game can really draw. The app lists the rest as gaps.
- Give the model's bytes to `made_of`, so that a changed model takes the "fine" mark away.
- A picture may be late. The app goes on without it, and has at most two under way.
- To show an animation, draw it as it is at that moment. The app keeps asking.

## 6. Let the story be walked

The game answers for its own rules, so that the app never guesses. Implement
[`World`](../crates/swatchbook-story/README.md) with four answers: is this talk or reply open, what follows when it is
chosen, what are the facts, and set this fact. The sample game does it in
[a file next to its content](../crates/sample-game/src/features/handover/story.rs).

Then keep a `Walk`, and answer with it. This is all, as in
[the sample game](../crates/sample-game/src/features/serve/mod.rs):

```rust,ignore
Some(Asked::Walk(ask)) => host.walked(&ask.answer(&mut walk, &edition.book)),
```

- Name the kinds that a person can step into in `Edition::talks`, and those that also belong on the map in
  `Edition::more`.
- Fill `Edition::walked` before the first `show`, with `Ask::Tell`. Then the app knows where the story begins.
- Say with `Fact::most` how high a number can go. A person can only set it up to there.
- `Fact::of` can name any entry or a part of one: a fact, an item that is carried, or `person/keeper/trust`. If the book
  has it, the app shows its title. If not, it shows the last word after the name of the whole, such as "Maud: trust". It
  puts the numbers of one kind together.
- For a long story, give each talk its chapter or place with `Entry::group`. The app then begins with a glance at all.

### Put the story in order, for a person to read

The app opens the story as a text: chapters in order, the main story as one line, and side stories beside it. A game says
that order with `add_chapters`, in [the story crate](../crates/swatchbook-story/README.md#chapters-for-a-person-to-read).
This works without a `World`, and with no game running.

- **A sentence for each chapter.** Together they should tell the whole story on one page.
- **What the player wants** in each chapter, in a few words after "You want:". Give a scene its own if it differs.
- **Main or side.** Main is what a player can't miss, or what the story is about. The app never guesses it.
- **Only sometimes.** A talk that a player gets only when they come too early is neither. Use `only_if`, and say when. It
  stands beside the scene before it, and "Next" goes past it.
- **A draft is enough to begin.** Stops in no chapter stand in a list of their own. Without any chapter, the app goes
  through the groups in the game's order, and says that the main story is not marked.

The sample game does it in [one file](../crates/sample-game/src/features/content/chapters.rs).

### Plan scenes before they are built

A `Card` is a scene that is not in the game yet: what happens, who wants what, the choices, and what they change.
`add_cards` puts the cards in the book. A chapter names one like any other scene, so it is read between the built ones.

```rust
use swatchbook::Book;
use swatchbook_story::{Card, Chapter, add_cards, add_chapters};

let mut book = Book::default();
let goat = Card::new("goat")
    .title("Who takes the goat?")
    .text("The goat will not go back on the ship.")
    .place("The harbour")
    .wants("somewhere quiet to keep a goat")
    .who("Maud", "quiet, and says so twice")
    .choice("Maud takes it", "The lighthouse has a goat.");
add_cards(&mut book, [goat]);
add_chapters(&mut book, [Chapter::new("ship-comes-in").scene("card", "goat")]);
```

| State | How it comes about |
|---|---|
| Idea | The card is there |
| Approved | A person has marked the card as fine, in the file that `Host::marks` names |
| Changed since approved | Something on the card is not as it was. Its place and its file don't count |
| Built | `.built("talk", "goat")` names a scene that is there. The story then shows that scene in its place |

- Keep each card in a small text file, and watch the files. The sample game reads its own from
  [words/card](../crates/sample-game/words/card/goat.txt), in
  [a few lines](../crates/sample-game/src/features/handover/cards.rs).
- Say what a choice changes in plain words. A link to something that is not in the game yet would show as a gap.
- Whoever builds a scene can look in the file of marks: `card/goat` with a number stands there once it was approved. The file
  alone does not say whether the card has changed since. `Marks::state` does, with the card's print from `Book::print`.

### If most talks look shut

The app offers every talk of the story, and asks `open` for each. A game often opens a talk only where the party stands.
Then most look shut, though a player could walk there. So let `open` ask whether the party **can come** to the place, and
let `choose` **take it there** first. The sample game does both, with `reaches` in `open`.

### If the game holds its own open talk

Many games know which talk is open, and shut all others until it ends. The walk must stay in step with that:

| What happens | What the walk calls | What the game does |
|---|---|---|
| A person leaves a talk half way | `leave` | Closes its talk. Otherwise every later talk stays shut |
| A person changes a number inside a talk | `set`, then `resume` with the line | Is at that line again, so that its replies can be chosen |

`leave` and `resume` do nothing by themselves, which is right for a game that keeps no talk of its own.

`resume` matters if `set` has to begin the story anew, because the game's rules let nobody change a number. Put the game
back at the line without doing again what led there. If it can't jump to a line, keep the talk out of the game's state:
`open` and `choose` get the whole reference, such as `talk/keeper/hail/light`, and it says which talk, line and reply is
meant.

### Fights and other steps that are no talk

A person can step into any kind whose parts are the choices. If a fight gives a key that a talk asks for, and the fight is
not on the map, the map has a hole there.

```rust
use swatchbook::{Book, Entry, Kind, Link, Reference};
use swatchbook_story::{Fact, Walk, World};

#[derive(Clone, Default)]
struct Reef {
    won: bool,
}

impl World for Reef {
    fn open(&self, at: &Reference) -> bool {
        at.name() != "eels" || !self.won
    }
    fn choose(&mut self, at: &Reference) -> Option<Reference> {
        self.won |= at.name() == "eels/win";
        // Stepping in stays at the fight itself, whose parts are the choices. Each of them ends it.
        (at.name() == "eels").then(|| at.clone())
    }
    fn facts(&self) -> Vec<Fact> {
        Vec::new()
    }
    fn set(&mut self, _: &Reference, _: i64) {}
}

let win = Entry::new("win").text("You win").field("Gives", Link::way_to("item", "reef-key"));
let lose = Entry::new("lose").text("The eels win");
let eels = Entry::new("eels").title("The eels").text("They are not singing now.").parts([win, lose]);
let mut book = Book::default();
book.add(Kind::new("fight", "Fights"), [eels]);

// The same kinds go in `Edition::talks`.
let mut walk = Walk::new(Reef::default(), ["talk", "fight"]);
assert!(walk.choose(&Reference::near("fight", "eels")));
assert_eq!(walk.choices(&book).len(), 2);
assert!(walk.choose(&Reference::near("fight", "eels/win")));
assert!(!walk.choose(&Reference::near("fight", "eels")));
```

### Numbers below 0, and replies that roll

Leave these out if the story has neither. `World` then does the right thing by itself.

```rust
use swatchbook::Reference;
use swatchbook_story::{Fact, Outcome, World};

#[derive(Clone)]
struct Tale {
    trust: i64,
}

impl World for Tale {
    fn open(&self, _: &Reference) -> bool {
        true
    }
    fn choose(&mut self, at: &Reference) -> Option<Reference> {
        let outcome = "win"; // The game rolls its own dice here.
        self.choose_as(at, outcome)
    }
    fn facts(&self) -> Vec<Fact> {
        vec![Fact { of: Reference::near("fact", "trust"), value: self.trust, most: 50 }]
    }
    fn set(&mut self, _: &Reference, value: i64) {
        self.trust = value;
    }

    // The least value of a fact. Without this, it is 0.
    fn least(&self, _: &Reference) -> i64 {
        -50
    }
    // The ways in which a reply can end. Without this, no reply rolls.
    fn outcomes(&self, at: &Reference) -> Vec<Outcome> {
        if at.name() != "keeper/hail/dice" {
            return Vec::new();
        }
        let outcome = |id: &str, words: &str| Outcome { id: id.to_owned(), words: words.to_owned() };
        vec![outcome("win", "You win"), outcome("lose", "The keeper wins")]
    }
    // Like `choose`, but it ends as the person picked. A game with `outcomes` needs this too.
    fn choose_as(&mut self, _: &Reference, outcome: &str) -> Option<Reference> {
        self.trust += if outcome == "win" { -5 } else { 5 };
        None
    }
}
```

- The app shows a number to click. A person types a value, or picks one if there are at most eleven, and the game gets
  one `set` with that value.
- A click on the reply lets the game roll. If the game copies its dice with the rest, a step back and the same reply roll
  the same again. Give it fresh dice if it should differ.
- The survey tries every outcome.

**If nobody can set the game's dice,** let `choose_as` look ahead: throw the game's own dice on a copy, until the roll ends
as the person picked.

```rust
use swatchbook::Reference;

#[derive(Clone)]
struct Tale {
    dice: u64,
    ended: &'static str,
}

impl Tale {
    fn throw(&mut self) -> u64 {
        self.dice = self.dice.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (self.dice >> 33) % 20
    }
    fn choose(&mut self, _: &Reference) -> Option<Reference> {
        self.ended = if self.throw() == 19 { "win" } else { "lose" };
        None
    }
    fn choose_as(&mut self, at: &Reference, outcome: &str) -> Option<Reference> {
        let mut ahead = self.clone();
        for _ in 0..500 {
            let mut tried = ahead.clone();
            let to = tried.choose(at);
            if tried.ended == outcome {
                *self = tried;
                return to;
            }
            ahead.throw();
        }
        self.choose(at)
    }
}

let mut tale = Tale { dice: 1, ended: "" };
for outcome in ["win", "lose", "win"] {
    tale.choose_as(&Reference::near("talk", "keeper/hail/dice"), outcome);
    assert_eq!(tale.ended, outcome);
}
```

The limit keeps the game from looking for ever for an end that can't come. After it, the game rolls as always, and may
end otherwise than the person picked. So choose it high enough: with one chance in twenty, 500 throws almost never miss.
Name only outcomes that can happen now.

## 7. Show a changed file at once

Watch the content with `Watch`, read it again when it has changed, and call `show` with the new edition. If it can't be
read, say why and keep the old one. [The link crate](../crates/swatchbook-link/README.md) shows how.

## 8. Look whether the players get it

Look for the crates twice, first with the feature and then as for a release:

```sh
cargo tree -p your-game --features dev | grep swatchbook
cargo tree -p your-game | grep swatchbook
```

The first should list all four, and the second nothing. Without the first, an empty answer proves nothing: the name of the
game or of the feature may be wrong. If a release turns other features on, add them to the second.

## When Swatchbook changes

The app and the game have to speak the same version. If they don't, the app says which side to update. For the game, move
all four crates to the new commit. For the app, run `app/install` again. What the app kept from the last run of an older
version is not shown, until the game has run once more.

| Version | What a game has to change |
|---|---|
| 2 | Nothing in its code. If it wants them: numbers below 0, replies that roll, `leave` and `resume` |

## If something is wrong

| What you see | What to do |
|---|---|
| The app finds no game | The game has to run with the feature `dev`, as the same person on the same computer |
| It says that one side is older | Update that side. The game's pinned commit and the app have to speak the same version |
| It says that another app is joined | Close the other window. One app at a time |
| An entry has no picture | Its entry needs `drawn(true)`, and the game has to answer `Asked::View` |
| The picture stays empty | The number of bytes has to be width × height × 4, for the size in the view |
| Every entry of a kind shows "Nothing to show" | The kind expects `PICTURE`, but the game does not draw it yet |
| A person approved a card, and it is an idea again after a restart | `Host::marks` is missing, or its path is not a full one |
| Most talks look shut | `open` asks where the party stands now, not where it can go. See step 6 |
| After one talk was left, all others are shut | The game still holds that talk. See `leave` in step 6 |
| After a number was changed, no reply can be chosen | The game has lost its line. See `resume` in step 6 |
| The marks are gone, or lie in another folder | `Host::marks` got a path that is not a full one |
| The story can't be walked | `Edition::walked` was empty, or nothing answers `Asked::Walk` |
