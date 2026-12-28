# swatchbook-wire

How a running game tells the book to an app, and how the app keeps it for when no game runs. Only bytes: no socket, no
file and no window in here. It uses only std and the two small crates.

```rust
use swatchbook::{Book, Entry, Kind};
use swatchbook_wire::{Edition, hear, tell};

let mut book = Book::default();
book.add(Kind::new("item", "Items"), [Entry::new("oil-lamp").title("Oil lamp")]);
let game = Edition { book, ..Edition::default() };

let mut line = Vec::new();
tell(&mut line, &game)?;

let heard = hear(&mut line.as_slice())?;
if let Some(Ok(app)) = heard.read::<Edition>() {
    assert_eq!(app.book.kinds().count(), 1);
    let saved = app.file();
    assert!(Edition::read(&saved).is_ok());
}
# Ok::<(), std::io::Error>(())
```

## What goes over

| Message | From | What |
|---|---|---|
| `Edition` | The game | The whole book, which kinds make up the story, and where the walk is |
| `Ask` | The app | Choose, set a fact, leave, a step back, start over, or just tell |
| `Walked` | The game | Where the walk is now: the line, its choices, the facts and the path |
| `View` | The app | One picture of an entry, this big and seen from here |
| `Frame` | The game | That picture, as red, green, blue and alpha for each point |
| `Mark` | The app | An entry is fine as it is now, or no longer |
| `Marks` | The game | All marks, as they are in its file |
| `Said` | The game | A few words for the person at the app |

- **An `Edition` is also the saved file.** `file` and `read` add a first line with the version.
- **The app gets a real `Book`.** Links, users, prints and marks work there as in the game. Its gaps are those that the
  game found: checks don't travel.
- **A field arrives as its words and its links.** A colour stays a colour.
- **The map is not sent.** The app works it out from the same links.
- **The walk stays in the game.** `Ask::answer` does what is asked, by the game's rules.
- **Bytes from outside can't do harm.** Whatever comes in gives a value or `Torn`: no panic, no endless parts. A
  message has a limit of 300 MB, a picture of 8,192 points each way.
