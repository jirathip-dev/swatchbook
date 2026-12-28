# swatchbook

The book itself: what a game holds, without a window and without a dependency.

A game says what kinds of things it has and hands over its entries, in memory. Its own files stay the source.

```rust
use swatchbook::{Book, Colour, Entry, Kind, Link, Links, PICTURE, Reference, TEXT, WAY};

let mut book = Book::default();
let lamp = Entry::new("oil-lamp")
    .title("Oil lamp")
    .text("It smells of the sea.")
    .file("content/items/oil_lamp.txt")
    .drawn(true)
    .field("Glass", Colour::hex(0x00ff_b040))
    .field("Takes", Links::from_iter([("wick", 1), ("tin", 3)].map(|(id, count)| Link::to("item", id).note(count))));
book.add(Kind::new("item", "Items").expects([TEXT, PICTURE, WAY]), [lamp]);
let hail = Entry::new("hail").text("Take this.").field("Gives", Link::way_to("item", "oil-lamp"));
book.add(Kind::new("talk", "Talks"), [Entry::new("keeper").title("The keeper").parts([hail])]);

let lamp: Reference = "item/oil-lamp".parse()?;
let users: Vec<_> = book.users(&lamp).iter().map(|user| user.by.to_string()).collect();
assert_eq!(users, ["talk/keeper/hail"]);
let gaps = book.gaps();
let lost: Vec<_> = gaps.of(&lamp).iter().map(|gap| gap.detail.as_str()).collect();
assert_eq!(lost, ["Takes: item/wick", "Takes: item/tin"]);
# Ok::<(), swatchbook::BadReference>(())
```

## What to know

- **Reference.** A kind and a name, such as `item/oil-lamp`. A part adds its name: `talk/keeper/hail`. A name with
  other letters gets the nearest reference: `Oil Lamp` becomes `oil-lamp`.
- **Empty is missing.** A field with an empty text, or a link to an empty name, is left out. So a game can hand over
  an optional value as it is.
- **Ways.** `Link::way_to` says that whoever has this comes to the other. `Link::way_from` says it from the other end.
  `WAY` follows them from every entry that has `start`, and from every kind that does not expect a way.
- **Fields.** Anything that can be printed is a value. For more, implement `Value`.
- **Checks.** A game's own `Check` works like the ones here. A gap that the game already knows goes on the entry, with
  `Entry::gap`.
- **Gaps and prints read the whole book.** Work them out when the content changes, not once a frame.

## Marks

`Marks` is a small text file: a line for each entry that a person found fine, with a print of how it was then. The
game reads and writes the file. An entry whose print differs has changed since somebody looked. Give a model's bytes
to `Entry::made_of`, or the book can't notice that the model changed.

Two people often add lines in the same place. Let git keep both, in `.gitattributes`:

```text
book.marks merge=union
```
