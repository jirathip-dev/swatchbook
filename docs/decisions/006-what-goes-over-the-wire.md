# 006: What goes over the wire

28 December 2026. Accepted.

The window becomes an app of its own, and the running game connects to it. This page is about the bytes between them.
The socket is in [the next one](007-the-connection.md).

## What we decided

1. **A crate of its own, `swatchbook-wire`, with std only.** A game links it, so it may not bring packages along. The
   format is small enough to write by hand: numbers, texts and lists, each list with its length first.
2. **The book arrives as a book.** Kinds, entries, parts, links and gaps are sent, and the app builds a `Book` from them.
   So the app needs no second way to search, to find who names a thing, or to compare marks. A test holds the prints of
   both sides against each other.
3. **Functions stay at home.** A check is a function, and so are the story's rules. The game runs them and sends what
   comes out.
4. **One message for all of it, also as the file.** The app writes down what the game sent. The next time, it can show
   the lists and the map without a game.
5. **Every message says its name.** Something that an app doesn't know can be passed over, so a new sort of message is a
   new folder and edits no list.
6. **A picture is asked for, one by one.** Each `View` says all that the game needs to draw: the entry, the size and the
   angles. So nothing piles up when one side is slow, and the game keeps nothing in mind.
7. **No care for old versions yet.** A file from another version is torn, and the next game that runs writes a new one.

## What we measured

The sample game's edition is about 17 KB. A made-up book of 1,000 entries with ten fields each takes 700 KB. Writing it,
with all checks run, takes two or three milliseconds, and reading it about five.
