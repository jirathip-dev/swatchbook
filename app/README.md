# The Swatchbook app

A book of everything in a running game: its things, what is missing and, soon, its story. It finds the game by itself.

```sh
cd app
cargo run --release
cargo run --release -- item/oil-lamp
```

The second opens it at one entry. `gaps` opens that page. `--light` and `--dark` set the look, `--size 1280x800` the
window, and `--home <folder>` another place for its files than `~/.swatchbook`.

On a Mac without Apple's `metal` tool, add `--features runtime_shaders`. On Linux, add `--features linux`; it needs
`libxkbcommon-x11-dev`. Linux windows are for people who work on the app, and are not in a release: they bring in a
package with an open advisory.

## With the keyboard

| Key | What |
|---|---|
| Cmd+1, Cmd+2, or Ctrl+Tab | Another page |
| Up, Down, Page Up, Page Down | Another entry, or another gap |
| `/`, then Enter | Search, and back to the list |
| C | Copy the reference, to paste into a message |
| F | Mark as fine, or take the mark away |
| Backspace | The entry before |
| `[` `]` `+` `-` `0` | Turn and zoom the live picture, and back to the start |

With the mouse: drag to turn, scroll to zoom, double-click for the start.

## How it is built

It is a workspace of its own, so that no game ever builds GPUI. The normal check covers it with `ci/app` and
`ci/app-deny`, in a build folder that all checkouts share.

- `desk` holds what lies open, for every page. It knows no window.
- `joining` finds the game, joins it, and joins it again. `live` asks for pictures and shows them, and
  `live/picture.rs` is the only file that knows how one reaches the screen.
- `things`, `entry` and `gaps` are the pages. A page is a folder with a `PAGE` in its `mod.rs`: no list needs an edit.
