# 003: The sample game

28 December 2026. Accepted.

1. **A game in this repo, with its own content.** It shows the book, and its tests prove that the book fits.
2. **It is played as text, and has no window.** The game only links the small crates. How the book is shown is a
   separate decision, still open. The models of its things are already here, as plain numbers, for a game to draw.
3. **Gaps on purpose.** A sample without gaps would show empty lists. A test names each one.
4. **A changed model changes the print.** The sample gives the numbers of each model to `Entry::made_of`, so a mark
   drops when somebody redraws the thing.
