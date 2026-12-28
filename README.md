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

The next ones are in [the first decision](docs/decisions/001-foundation.md). How a game hands over its content is in
[the second](docs/decisions/002-the-format.md).

## Licence

[MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE), as you choose.
