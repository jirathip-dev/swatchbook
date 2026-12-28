# swatchbook-link

Joins a running game and the Swatchbook app, on one computer. It uses only std and the small crates.

## In a game

```rust,no_run
use swatchbook_link::{Asked, Host};
use swatchbook_wire::Edition;

let host = Host::open("A quiet night")?.marks("book.marks");
let mut edition = Edition::default();
host.show(&mut edition);

// Once a frame:
while let Some(asked) = host.asked() {
    match asked {
        Asked::Walk(ask) => println!("{ask:?}: answer with `ask.answer` and `host.walked`"),
        Asked::View(view) => host.picture(&view, vec![0; 4]),
    }
}
# Ok::<(), std::io::Error>(())
```

- Do this in developer builds only.
- Nothing here makes the game wait: the connection has threads of its own.
- Call `show` again when the content has changed. The app takes over the new edition.
- `picture` takes the pixels of the size that the view asks for. Other sizes are dropped.
- The marks live in the file that `marks` names, in the game's repo. Give git the line `book.marks merge=union`.

The [sample game](../sample-game/src/features/serve/mod.rs) shows a whole one.

## In an app

`Home::user()?.games()` gives the games that run, and `Found::join` joins one. News come on a thread of their own.
`Home::save` and `Home::saved` keep the last edition of each game.

## Who may join

- The game listens on 127.0.0.1, so nobody on another computer can reach it.
- It leaves a note in `.swatchbook/games` in the person's home folder, with its port and 32 random bytes. The folder and
  the note can only be read by that person. Whoever joins has to say those bytes.
- Both sides first say their version. If they differ, the app tells the person which side to update.
- One app at a time. A second one is told so.
- The note goes when the game ends. If the game crashed, the app takes it away.
