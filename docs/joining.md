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
    let host = Host::open("A quiet night")?.marks("book.marks");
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

In a game with a window, don't wait. Ask `host.asked()` in the frame loop until it gives nothing.

## 4. Add the rest of the content

One kind at a time, from the types that the game already loads. The sample game does it in
[one file](../crates/sample-game/src/features/handover/mod.rs).

- **Names.** Use the name that the content already has. `item/oil-lamp` is what people paste into a message.
- **Links.** Give each link as a field: what a person sells, where a road goes. The app shows them from both sides, and
  finds those that lead nowhere.
- **Ways.** Use `Link::way_to` when the player comes to a thing through it, and let the kind expect `WAY`. The app then
  lists what no player can ever reach.
- **What a kind expects.** Say only what every entry of the kind should have. If nearly all of them show a gap, the kind
  expects too much.
- **Files.** `file` says where the entry is written, so that whoever gets the reference knows where to look.

`Host::marks` names the file for what a person has marked as fine. Keep it in the game's repo, with this line in
`.gitattributes`:

```text
book.marks merge=union
```

## 5. Draw the pictures

A `View` says which entry, how large, and from where: its turn, tilt and zoom. Draw that one thing with the game's own
renderer into a texture, read it back, and give the pixels to `Host::picture`, row by row, four bytes a point: red,
green, blue, alpha.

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

- Name the kinds that hold talks in `Edition::talks`, and those that also belong on the map in `Edition::more`.
- Fill `Edition::walked` before the first `show`, with `Ask::Tell`. Then the app knows where the story begins.
- For a long story, give each talk its chapter or place with `Entry::group`. The app then begins with a glance at all.

## 7. Show a changed file at once

Watch the content with `Watch`, read it again when it has changed, and call `show` with the new edition. If it can't be
read, say why and keep the old one. [The link crate](../crates/swatchbook-link/README.md) shows how.

## 8. Look whether the players get it

Build the game as for a release, and look for the crates:

```sh
cargo tree -p your-game | grep swatchbook
```

It should print nothing.

## If something is wrong

| What you see | What to do |
|---|---|
| The app finds no game | The game has to run with the feature `dev`, as the same person on the same computer |
| It says that one side is older | Update that side. The game's pinned commit and the app have to speak the same version |
| It says that another app is joined | Close the other window. One app at a time |
| An entry has no picture | Its entry needs `drawn(true)`, and the game has to answer `Asked::View` |
| The picture stays empty | The number of bytes has to be width × height × 4, for the size in the view |
| The story can't be walked | `Edition::walked` was empty, or nothing answers `Asked::Walk` |
