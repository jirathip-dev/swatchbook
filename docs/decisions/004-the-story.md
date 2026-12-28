# 004: The story as a map and a walk

28 December 2026. Accepted.

## What we decided

1. **The map comes from the book, the walk from the game.** The map needs no rules: it joins what a talk gives to what
   another talk needs. The walk needs them, so the game implements `World` and answers for each talk and reply.
2. **`World` speaks in references.** The book asks "is `talk/keeper/hail/light` open?". The game looks up its own
   condition. So no format of conditions exists that could differ from the game's.
3. **A fact is a number with a most.** Real stories count: a choice may be the third of five. A `most` of 1 is a switch.
4. **`Link::needs`.** A new sort of link: this stays shut without the other. A plain link could not say it, since a
   condition may ask that something has *not* happened. It does not count as a way to a thing.
5. **Needs are followed through other entries.** A talk on a reef that only a boat reaches needs the boat.
6. **Two maps with one layout.** One of the whole story, one of the inside of a talk. A stop stands in a column after
   everything that leads to it, apart from circles, and the rows are sorted so that few roads cross.
7. **The survey tries every way.** It uses the game's rules, so it also finds a reply whose condition can never hold.
   The number of states grows fast, so it takes a limit. When it stops early it accuses nobody.
8. **A step back keeps the old world.** A copy for each step costs little and needs no rule for undoing.

## What we measured

A made-up story of 200 talks, with 20 places where the way splits and joins again, gives its map in two or three
milliseconds. One of 400 talks takes five or six.

A game may pick its endings by a rule of its own. Then no road leads to them, and whatever draws the map has to show
them apart. `Groups` splits a long story by chapter or place.

The sample game needs about 75 lines for `World`.
