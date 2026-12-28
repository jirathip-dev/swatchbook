# 010: Numbers and rolls

28 December 2026. Accepted.

The first game that joined has numbers up to 40, numbers below 0, and replies that roll.

## What we decided

1. **New rules come with an answer of their own.** `World` has more functions, such as `least`, `outcomes` and
   `choose_as`. A game that says nothing gets a least of 0 and no rolls. So no game has to change its code.
2. **`Fact` stays as it is.** A new field would break every game that makes one. What the app gets is a `Dial`: the fact
   with its least and its most.
3. **Only the last value goes to the game.** The app keeps what is typed until Enter. A fact may stand for a choice, and
   the values on the way would be wrong ones. It is one step to go back.
4. **The app refuses, the game decides.** The app sends no value outside the limits. The game still gets the last word in
   `set`.
5. **The game names the outcomes.** A person reads its words, and the game gets its name back. The app knows nothing of
   dice, chances or skills. `choose` still means that the game rolls.
6. **The survey tries every outcome.** Otherwise it would say of a bad roll that it never happens.
7. **The version is 2.** The bytes of a walk have changed. A file from version 1 is not read, as decided in
   [006](006-what-goes-over-the-wire.md).
8. **The walk tells the game where it is.** A game may hold its own open talk. `leave` closes it. `resume` names the line
   that the walk is still on, after a number has changed there. Both can be left out, too.
9. **The app asks where the walk is as soon as it joins.** The edition holds the walk as it was when the game made it.
