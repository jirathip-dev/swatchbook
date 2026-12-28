# 002: How a game hands over its content

28 December 2026. Accepted.

We tried the format on two real games of different kinds, about 930 entries, before we settled it.

## What we decided

1. **Values in memory, not files.** Games keep content in Rust, in data files or in both. The book takes entries and
   only notes the path each came from.
2. **Nothing refuses to load.** A book is most useful when the content is broken. So a second entry with the same name
   or a link to nowhere becomes a gap, and an odd name gets the nearest reference. Only text that a person pastes is
   read strictly.
3. **References allow `_` and names in parts.** Games name things that way, and a reference should be easy to search
   for in the game's files.
4. **Entries have parts.** Quests hold steps and talks hold lines. As plain fields they lost which line asks for a
   thing. A part has its own reference, fields and gaps, but does not fill the list of entries.
5. **A field is anything that says itself in words.** `Value` is a trait, not a list of types, so a new sort of field
   is a new folder, or a type in the game. The window can recognise a type it knows and show the words of any other.
6. **A check describes itself, and a kind names the checks it expects.** The book can't know that a rule of play needs
   no picture. One word for each kind says so. Links to nowhere are looked for in every kind.
7. **A link can be a way.** That is enough to find what nobody can get, also when two things only lead to each other.
   It ignores conditions: the walk through the story answers those with the game's own rules.
8. **A mark is a reference and a print.** The print covers what the book shows, the parts and the gaps, so a new gap
   also drops the mark. It is FNV-1a, written here, since Rust's own hasher may change between versions. It guards
   against forgetting, not against an attacker.
9. **Two marks for one entry are allowed.** Git's union merge keeps both lines, and either print counts. Marking the
   entry again leaves one.

## What it costs a game

We formatted the trial code as usual and counted every line on the game's side:

| | Lines |
|---|---|
| 24 kinds with a title, a text, a path and a picture | About 160 |
| The same 24 kinds with nearly every field | About 340 |
| 20 kinds with nearly every field, and quests and talks with their conditions | About 490 |

So about a hundred lines give a game with some fifteen kinds a basic book. Every field more is about one line.

## What we left out

- Conditions keep their links, but not "all of" or "any of". That belongs to the walk through the story.
- Maps drawn as text are not shown. The game draws them.
- A mark for an entry that is gone stays in the file, since the entry may only be missing on this branch.
- `features/mod.rs` names each feature, so every new feature adds a line there. We measure it once the first four
  parts are done.
