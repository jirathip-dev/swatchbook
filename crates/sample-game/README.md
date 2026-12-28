# sample-game

"A ship in the fog": a tiny game with 40 entries: six talks, two quests and two endings. It exists to show Swatchbook
in, so all its content is made up here. It is played as text: type the number of what you want to do.

```sh
cargo run -p sample-game
cargo run -p sample-game -- --serve
cargo run -p sample-game -- --gaps
cargo run -p sample-game -- --edition > fog.swatchbook
```

The fourth writes all that an app needs to show the game, as a file. `--serve` waits for the Swatchbook app and draws for it, with no window of its own. `--gaps` lists every gap in the
content. Some are left on purpose, so that the book has something to find: an eel
nobody can catch, a whistle nobody has drawn, an anchor that Osk sells but that does not exist.

- `content` holds the things, one file a kind. `look` holds what their models are made of.
- Osk rolls dice for a jar of oil, and remembers it in points from -50 to 50. So the app has a roll and a number to try.
- Three scenes are only planned. They are small text files in `words/card`, and the app shows them between the built ones.
- `world` holds the rules: what a person knows, carries and can do. `play` is the game as text.
- The words about the items are files, in `words/item`. Change one while the game serves the app, and the app shows it.
- `draw` turns a model into a picture, without a window or a graphics card. `serve` answers the app.
- `handover` gives the content and the story to the book. It is only there with the feature `dev`, which is on in this
  crate. A real game would leave it off for its players: `cargo run -p sample-game --no-default-features`.
