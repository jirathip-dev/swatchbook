# Swatchbook

A public, engine-neutral book of everything in a game. Read [the README](README.md), then
[the first decision](docs/decisions/001-foundation.md) and [the rules](.drover/rules.md).

- Integrate on `staging`. Never push to `staging` or `main` directly.
- Run `./.gatekeeper/run check` before you call something done. It is the same locally and in CI.
- Each feature has its own folder under a crate's `src/features/`, with its logic and tests. The build
  finds the folder: no list needs an edit. What is `pub` in its `mod.rs` is public API.
- Dependency versions are written once, in the workspace's `Cargo.toml`, each with its reason in
  `.gatekeeper/deps.toml`.
- A decision that shapes the public API or adds a crate gets its own file in `docs/decisions/`.
- This repo is public. Never write the name, story, content or numbers of a private game here, nor in a commit
  message, a branch name or a pull request. Use the sample game.
- Commits are written as `part: what it does`, with no co-author lines.
