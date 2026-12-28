# sample-game

"A ship in the fog": a tiny game with 32 entries: six talks, two quests and two endings. It exists to show Swatchbook
in, so all its content is made up here. It is played as text: type the number of what you want to do.

```sh
cargo run -p sample-game
cargo run -p sample-game -- --gaps
```

The second lists every gap in its content. Some are left on purpose, so that the book has something to find: an eel
nobody can catch, a whistle nobody has drawn, an anchor that Osk sells but that does not exist.

- `content` holds the things, one file a kind. `look` holds what their models are made of.
- `world` holds the rules: what a person knows, carries and can do. `play` is the game as text.
- `handover` gives the content and the story to the book. It is only there with the feature `dev`, which is on in this
  crate. A real game would leave it off for its players: `cargo run -p sample-game --no-default-features`.
