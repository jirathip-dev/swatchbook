# 007: The connection

28 December 2026. Accepted.

## What we decided

1. **The game listens, and leaves a note.** So the app finds every running game by itself, and a game can start before
   or after the app.
2. **A local network socket, not a named one.** `std` has the same one on every computer, and it is quick for large
   pictures. Such a socket can be reached by other people on the same computer. So the note holds a secret, and only the
   person who runs the game can read it.
3. **The version comes before everything else.** The greeting has the same few bytes in every version. So an old game
   and a new app can still tell each other what is wrong.
4. **Threads of its own.** A game asks once a frame whether there is something to do, and hands over its answers. It
   never waits for the app.
5. **The marks are written here.** The file is read again before each change, and replaced in one step. If it can't be
   read, for example after a merge went wrong, nothing is written and the person is told.
6. **A crate of its own.** It is the only one that may touch sockets, files and the clock.

7. **Changed content comes as a whole new edition.** Sending only the difference would need a second format, and a book of
   a thousand entries takes a few milliseconds. `Watch` tells the game when its files have changed and settled. It
   compares times and sizes of files, since `std` has nothing that the system calls when a file changes.
8. **Of several views of one thing, the game draws only the newest.** A game often stands still while the app covers its
   window, and the app goes on asking. When the game goes on, it draws each thing once. Steps in the story all stay, in
   their order. So a picture answers every request before it, and the app counts by its number.

## What we measured

The sample game draws on the processor and sends its pictures through this connection. On a computer with four cores
and no graphics card, that gives about 350 pictures a second at 1280x800, and about 70 at 2560x1600, with two asked for
ahead.
