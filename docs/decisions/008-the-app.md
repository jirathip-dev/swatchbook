# 008: The app

28 December 2026. Accepted.

The owner decided that the window is a desktop app of its own, in GPUI, as in the owner's other apps.

## What we decided

1. **A workspace of its own, in `app/`.** It has its own lock file and licence list. A game links the small crates and
   never sees GPUI.
2. **The normal check covers it.** Two gates run only when the app, or a crate that it uses, has changed. They share one
   build folder for each computer, so GPUI is compiled once and not in every checkout.
3. **It holds a real `Book`.** The app shows what the game sent, with the same code for links, gaps and marks. It works
   the same with a book from the last run.
4. **It looks for games all the time.** Every 0.7 seconds it reads the notes, joins the game it knew, or else the first.
   When a game goes, everything stays on the screen.
5. **The app knows the angle, the game only draws.** Each picture is asked for with its size, turn, tilt and zoom. While
   somebody turns it, two pictures are under way at a time. Otherwise it asks for about 25 a second, so that a game can
   show movement, and for two a second when another window is in front.
6. **One file knows how a picture reaches the screen.** Today it copies plain points into a GPUI image. If a Mac needs
   the quicker way, a shared surface, only that file changes. A rule holds it there.
7. **Light and dark.** It follows the system, or stays as set. A test holds every colour of a word against its ground, at
   the contrast that the web guidelines ask for.
8. **Linux windows are not in a release.** They bring `zbus` 5.19.1, which has an open advisory. Without them the check
   finds none.
9. **Two versions of one package are allowed here,** unlike in the small crates. GPUI brings about twenty such pairs,
   and nobody but the app builds them.
10. **Whoever wants it builds it.** `app/install` makes a Mac app from this repo and puts it in the person's own
    `Applications` folder. It is signed for that computer alone. A download for everybody needs a paid Apple account, and
    comes when somebody asks for it.
