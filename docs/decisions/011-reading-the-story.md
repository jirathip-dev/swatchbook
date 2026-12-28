# 011: Reading the story

28 December 2026. Accepted.

A person who opened a story of two hundred stops could not tell where they were, what came next, or what it was about. The
map answers other questions. So the owner agreed to a page for reading.

## What we decided

1. **The story opens to read.** Chapters in order, the main story as one line, side stories beside the scene that opens
   them, and "Next". The map and the counts stay beside it.
2. **Reading needs no state.** No facts, no walk, no running game. It shows every choice, and in words what it changes.
3. **The game says the order.** A chapter is an entry of the kind `chapter`, with its scenes as links in order. So today's
   messages carry it, and the version stays 2. `add_chapters` writes the names that the app looks for.
4. **A scene is main, side, or there only sometimes.** The last is for a talk that a player gets when they come too early.
   Its note says when, after the words "only if". Next goes past it, as past a side story.
5. **Main and side are never guessed.** Without chapters, the app goes through the groups in the game's order and says so.
6. **One line says where you are:** chapter, place, and what the player wants. What the player wants at one moment of a
   walk would need a new message. We left it out.
7. **A long talk opens where a person clicks.** Up to four lines, it stands open. A line that was already told is only
   named, so a talk that goes round has an end.
