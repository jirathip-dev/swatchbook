# The Swatchbook app

A book of everything in a running game: its things, what is missing and its story. It finds the game by itself. A game
joins in a few steps: see [the guide](../docs/joining.md).

## Install it on a Mac

You need Rust, and Apple's command line tools (`xcode-select --install`).

```sh
app/install
```

It builds the app and puts `Swatchbook.app` in the `Applications` folder of your home. The first build takes a while. Then
open Swatchbook from Spotlight or Launchpad, like any app. Run `app/install` again to update it. `app/install <folder>` puts
it somewhere else. To remove it, drag it to the bin. Its own files are in `~/.swatchbook`.

It is signed for your Mac only, so a copy that you send to somebody else will not open there.

## Open it at one page

```sh
open -n -a Swatchbook --args item/hand-lamp
cd app && cargo run --release -- item/hand-lamp
```

The first is the installed app, the second runs it from this repo. `gaps` and `story` open those pages. `--light` and `--dark`
set the look, `--size 1280x800` the window, and `--home <folder>` another place for its files than `~/.swatchbook`.

If the Mac has no `metal` tool from Apple, `cargo` needs `--features runtime_shaders`. `app/install` sees to that itself.
On Linux, add `--features linux`; it needs `libxkbcommon-x11-dev`. Linux windows are for people who work on the app, and
are not in a release: they bring in a package with an open advisory.

## With the keyboard

| Key | What |
|---|---|
| Cmd+1, Cmd+2, Cmd+3, or Ctrl+Tab | Another page |
| Up, Down, Page Up, Page Down | Another entry, or another gap |
| `/`, then Enter | Search, and back to the list |
| C | Copy the reference, to paste into a message |
| F | Mark as fine, or take the mark away |
| Backspace | The entry before |
| `[` `]` `+` `-` `0` | Turn and zoom the live picture, and back to the start |

Cmd+H hides the app, Cmd+M minimises it, and Cmd+W or Cmd+Q ends it.

In the story:

| Key | What |
|---|---|
| R, M, P | Read, the map, or what each place has |

While you read:

| Key | What |
|---|---|
| Enter, or Right | The next scene of the main story |
| Up, Down | The scene before or after, side stories too |
| C | Copy the reference of the scene |
| F | Approve a planned scene, or take the approval away |

On the map:

| Key | What |
|---|---|
| Arrows, then Enter | Move on the map, then open a group or step into a talk |
| 1 to 9 | Choose a reply |
| Backspace | A step back |
| O | Back to the glance at a long story |
| `/`, then Enter | Search the map |
| C | Copy the reference of the line, or of the stop |

Click a number among the facts to type another, then Enter, or Esc to leave it. A short range shows its values to pick
from. Under a reply that rolls, pick how it ends, or click the reply to let the game roll.

Count by place shows how many talks, quests, people and so on each place has, the thinnest place first. Click a number for
its list. A game without talks shows this instead of a map.

With the mouse: drag to turn, scroll to zoom, double-click for the start. On the map, drag to move, turn the wheel to
zoom, or move two fingers. Cmd with two fingers zooms.

## How it is built

It is a workspace of its own, so that no game ever builds GPUI. The normal check covers it with `ci/app` and
`ci/app-deny`, in a build folder that all checkouts share.

- `desk` holds what lies open, for every page. It knows no window.
- `joining` finds the game, joins it, and joins it again. `live` asks for pictures and shows them, and
  `live/picture.rs` is the only file that knows how one reaches the screen.
- `story` asks the game for each step of the walk. `story/maps.rs` knows which map is open, without drawing.
- `story/read` tells the story in order. `telling.rs` knows what comes next, and `script.rs` how a scene reads.
- `places` works out what belongs to which place, without drawing.
- `things`, `entry`, `gaps` and `story` are the pages. A page is a folder with a `PAGE` in its `mod.rs`: no list needs an edit.
