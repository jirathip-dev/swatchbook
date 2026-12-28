# 005: The build finds the features

28 December 2026. Accepted.

`features/mod.rs` named every feature of its crate by hand, so each new feature had to edit it. Two people who each
added one met in the same file.

1. **A build script finds the folders** in `src/features`, with one short file, `tools/features.rs`, for all crates.
   It has no dependency.
2. **A feature says itself what it gives out.** What is `pub` in its `mod.rs` is public API. All else is `pub(crate)`.

We added a check and a type of field, one folder each. No existing file needed an edit. Before, each needed one. The
public API stayed the same.

`cargo fmt` does not see files that a build script finds. `ci/format` formats them all, and a gate runs it.
