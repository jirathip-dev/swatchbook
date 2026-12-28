# 009: The story in the app

28 December 2026. Accepted.

## What we decided

1. **The game walks, the app asks.** Each reply, fact and step back goes to the game and comes back as the new state. So
   the app never holds a rule. With no game running, it shows where the walk was, and says so.
2. **Places are worked out in `swatchbook-story`,** as plain numbers with tests. The app only draws them.
3. **Three sizes of the same story.** Up to 30 stops show as one map. A longer one starts with a box for each chapter or
   place, and a tile for each stop in it. A box opens its own map, and a talk opens the inside of the talk.
4. **A map never starts too small to read.** It then shows its beginning, and moves with the walk and the arrow keys.
5. **Every line can be copied.** A person points an agent at `talk/keeper/hail/light` with one click.
6. **Starting over is a question of its own.** The walk goes back all its steps, so the game needs no second way to
   begin.
7. **What is thin is counted, not judged.** A check finds what is broken. For what is thin, the app counts the talks, quests,
   people and other things of each place, and puts the thinnest first. It works this out from what games already send: the
   group of an entry, or a link without a note to a place. If at least half of the groups are also entries of one kind,
   that kind is the places, and one with nothing in it is listed too. A kind that belongs to no place gets no column.
