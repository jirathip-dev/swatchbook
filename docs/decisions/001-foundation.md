# 001: The foundation

28 December 2026. Accepted. The part about a window in egui no longer holds: the window becomes an app of its own.
That decision follows.

## What we decided

1. **A window inside the game.** The book is a developer's window that a game opens over its own picture. So the
   game itself draws each thing, with its own renderer, moving and lit as it is in play. A separate program would
   have to load every game's assets again.
2. **It reads.** The game's files stay the source. The book never writes content. It writes one small file: the
   things that a person has looked at and found fine. Such a mark drops when the thing changes.
3. **It finds the gaps.** A missing name, picture or text, a link that leads nowhere, a thing nobody can get, a talk
   nobody can reach.
4. **The story is a map you can walk.** Quests, talks, choices and endings are drawn as one chart. You click through
   a talk and switch facts on and off. The game answers each condition with its own rules, so the book cannot
   disagree with the game.
5. **No engine.** The book names no engine and no character format.

## Crates

| Crate | Holds | May use |
|---|---|---|
| `swatchbook` | Kinds, entries, links, gaps, marks | Nothing |
| `swatchbook-story` | The story as a graph, and a walk through it | `swatchbook` |
| `swatchbook-window` | The window, in egui | Both of these |
| A sample game | A tiny game with its own content, without a large engine | All three |

Each crate keeps its features in folders under `src/features/`.

## Why egui

Rust games often have it as their developer overlay. It draws on top of whatever the game draws, and needs no
second window or event loop.
