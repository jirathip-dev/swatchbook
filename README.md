# Swatchbook

A book of everything in a game, opened from inside the game.

> **Experimental.** This repo has just started. It has no release and no promise of support.

Swatchbook shows what a game holds: its items, characters, places, quests and talks. You can see each thing as the
game draws it, see what uses it, find what is missing, and walk through the story choice by choice. It works
with any engine and any kind of game.

## Goals

- **Little to adopt.** A game says what kinds of things it has. Its own files stay the source.
- **General.** A colony game, a role-playing game and a puzzle game can use the same book.
- **For looking.** People and agents change the game's files with their own tools. The book finds the gaps, and
  gives each entry a short reference, such as `item/oil-lamp`, to paste into a message.
- **For developers.** A game's players never get it, unless the game chooses to ship it.

## Not goals

- No editor, no task board and no comments.
- No engine, and no content of a real game.

## Crates

| Crate | What |
|---|---|
| [`swatchbook`](crates/swatchbook/README.md) | The book: kinds, entries, links, gaps and marks. No dependencies |
| [`swatchbook-story`](crates/swatchbook-story/README.md) | The story as a map, and a walk through it by the game's own rules |
| [`swatchbook-wire`](crates/swatchbook-wire/README.md) | How a running game tells the book to an app, and how the app saves it |
| [`swatchbook-link`](crates/swatchbook-link/README.md) | Joins a running game and the app, on one computer |
| [`sample-game`](crates/sample-game/README.md) | A tiny game with its own content, to show the book in |

[The app](app/README.md) shows the book of a running game in a window of its own. [The guide](docs/joining.md) says how a
game joins. The reasons for what is here are in
[the decisions](docs/decisions/).

## Licence

[MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE), as you choose.
