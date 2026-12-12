# Sound and music

This guide adds sound to a game: a short sound for an event, music that loops under it, and a tune with `PLAY` that
goes on while the game runs. You should know the game loop of [chapter 6 of the tutorial](../tutorial/06-keys.md).
The recipe [Play a sound file](../cookbook/play-a-sound-file.md) plays one sound on a key; this guide starts from
there.

**The tests do not run the programs of this guide.** They would play sound aloud on the machine that runs them,
and a test cannot hear whether the sound was right. The tests build each program, so each stays a program the
compiler takes, and each was run once by hand in a test machine and ended without an error.

The programs are written for the edition `next`, as a new project is: each variable is declared
([Editions](../../reference/chapters/editions.md)). The two sound files they open, `blip.wav` and `tune.wav`, are
in the repository's `tests\guide\topics\sounds\` folder. Copy them beside a program before you run it.

## A sound for an event

A game plays the same few sounds many times: a step, a pickup, a door. Open each sound once, at the start, and keep
its handle. `_SNDOPEN` gives a handle above 0, or 0 when it cannot open the file, so check it as you check a
picture's handle ([`_SNDOPEN`](../../reference/entries/_sndopen.md)).

<!-- begin generated: topic:sound-effects -->
```qb64
' Plays a short sound each time Space is pressed. _SNDPLAYCOPY plays a copy, so presses close together overlap
' instead of starting the sound again. + and - change the volume; Esc ends.
DIM blip AS LONG
DIM volume AS SINGLE
DIM k AS STRING
' Open the sound once, at the start, not at each press.
blip = _SNDOPEN("blip.wav")
IF blip = 0 THEN
    PRINT "Cannot open blip.wav"
    END
END IF
volume = 0.5
PRINT "Space plays the sound. + and - change the volume. Esc ends."
DO
    _LIMIT 30
    k = INKEY$
    SELECT CASE k
        CASE " "
            _SNDPLAYCOPY blip, volume
        CASE "+"
            volume = _CLAMP(volume + 0.1, 0, 1)
        CASE "-"
            volume = _CLAMP(volume - 0.1, 0, 1)
    END SELECT
    LOCATE 3, 1
    PRINT USING "Volume: #.#"; volume
LOOP UNTIL k = CHR$(27)
_SNDCLOSE blip
SYSTEM
```

Not run: It plays sound aloud, which a test cannot hear or compare.
<!-- end generated -->

Each Space plays the sound with `_SNDPLAYCOPY`, which plays a copy of it at the volume given. Press Space quickly
several times and the copies overlap, each to its end ([`_SNDPLAYCOPY`](../../reference/entries/_sndplaycopy.md)).
The volume goes from 0, silent, to 1 ([`_SNDVOL`](../../reference/entries/_sndvol.md)). At the end, `_SNDCLOSE`
frees the sound ([`_SNDCLOSE`](../../reference/entries/_sndclose.md)).

**Tip.** Play a sound that can come again before it ends with `_SNDPLAYCOPY`, not `_SNDPLAY`. `_SNDPLAY` of a sound
that is still playing starts it again from its beginning, so quick pickups cut each other off.
<!-- src: read: libqb\internal\c\parts\audio\audio.cpp:3036-3056; docs\reference\entries\_sndplay.md -->

## Music under the game

Music is one long sound that plays again from its beginning when it ends: `_SNDLOOP` plays it that way
([`_SNDLOOP`](../../reference/entries/_sndloop.md)). Set its volume lower than the sounds' with `_SNDVOL`, so that
they stand out over it.

<!-- begin generated: topic:sound-music -->
```qb64
' Loops a tune under the game's sounds. P pauses the music and goes on, S stops it, L starts it again from its
' beginning, Space plays a sound over it, Esc ends.
DIM tune AS LONG
DIM blip AS LONG
DIM k AS STRING
tune = _SNDOPEN("tune.wav")
blip = _SNDOPEN("blip.wav")
IF tune = 0 OR blip = 0 THEN
    PRINT "Cannot open tune.wav or blip.wav"
    END
END IF
' The music plays quieter than the sounds, so that they stand out.
_SNDVOL tune, 0.4
_SNDLOOP tune
PRINT "P pauses or goes on, S stops, L loops again, Space plays a sound. Esc ends."
DO
    _LIMIT 30
    k = UCASE$(INKEY$)
    SELECT CASE k
        CASE "P"
            ' _SNDLOOP goes on from where the pause left the music. _SNDPLAY would too, but it stops the looping.
            IF _SNDPLAYING(tune) THEN _SNDPAUSE tune ELSE _SNDLOOP tune
        CASE "S"
            _SNDSTOP tune
        CASE "L"
            _SNDSTOP tune
            _SNDLOOP tune
        CASE " "
            _SNDPLAYCOPY blip, 0.8
    END SELECT
    LOCATE 3, 1
    IF _SNDPLAYING(tune) THEN
        PRINT "The music is playing.    "
    ELSE
        PRINT "The music is not playing."
    END IF
LOOP UNTIL k = CHR$(27)
_SNDCLOSE tune
_SNDCLOSE blip
SYSTEM
```

Not run: It plays sound aloud, which a test cannot hear or compare.
<!-- end generated -->

`_SNDPAUSE` holds the music where it is, and `_SNDSTOP` stops it and puts it back at its beginning.
`_SNDPLAYING` says whether it plays ([`_SNDPAUSE`](../../reference/entries/_sndpause.md),
[`_SNDSTOP`](../../reference/entries/_sndstop.md), [`_SNDPLAYING`](../../reference/entries/_sndplaying.md)).

**Tip.** To go on with paused music, call `_SNDLOOP` again, not `_SNDPLAY`. Both go on from where the music was,
but `_SNDPLAY` turns the looping off, so the music stops at its end.
<!-- src: docs\reference\entries\_sndloop.md; read: libqb\internal\c\parts\audio\audio.cpp:3165-3183 -->

## A tune with PLAY

`PLAY` plays notes written as letters, with no sound file ([Play a tune](../cookbook/play-a-tune.md)). By itself it
holds the program until the last note has played, which stops a game. `MB` at the start of the string plays the
tune in the background instead: `PLAY` returns at once, and the notes play while the loop goes on
([`PLAY`](../../reference/entries/play.md)).

<!-- begin generated: topic:sound-play-background -->
```qb64
' Plays a tune with PLAY in the background, with MB, while the loop goes on: a dot moves across the screen as the
' music plays. PLAY(0) gives the seconds of music still to play.
DIM x AS LONG
SCREEN _NEWIMAGE(320, 120, 32)
' Without MB, PLAY would hold the program until the last note.
PLAY "MB T150 O3 L8 C E G E F A G4 E C D4 C2"
DO
    _LIMIT 30
    x = (x + 4) MOD 320
    CLS
    _PRINTSTRING (8, 8), "The loop goes on while the tune plays."
    _PRINTSTRING (8, 28), "Seconds of music left:" + STR$(INT(PLAY(0) * 10) / 10)
    CIRCLE (x, 80), 8, _RGB32(255, 210, 0)
    _DISPLAY
LOOP UNTIL PLAY(0) = 0
CLS
_PRINTSTRING (8, 8), "The tune has ended. Press a key."
_DISPLAY
DO: _LIMIT 30: LOOP WHILE INKEY$ = ""
SYSTEM
```

Not run: It plays sound aloud, which a test cannot hear or compare.
<!-- end generated -->

`PLAY(0)` gives the seconds of music still to play, so the loop ends when it reaches 0. A dot moves across the
window all the while, which it could not do while `PLAY` held the program.

## Try it in Gem Hunt

In the [Gem Hunt of the pictures guide](pictures-and-sprites.md#in-gem-hunt), or the tutorial's
[finished game](../tutorial/10-levels-and-a-best-score.md):

1. Copy `blip.wav` beside the program. Add `DIM SHARED pickup AS LONG`, and
   open it after the window: `pickup = _SNDOPEN("blip.wav")`.
2. In `MovePlayer`, where a gem is picked up and `gemsLeft` goes down, add `_SNDPLAYCOPY pickup, 0.6`.
3. For music, open `tune.wav` the same way, start it with `_SNDLOOP` before the mazes, and `_SNDSTOP` it before the
   end of the game's screen.

## In the reference

- [Sound](../../reference/chapters/sound.md): sound handles, and `PLAY` in the foreground and the background.
- The words: [`_SNDOPEN`](../../reference/entries/_sndopen.md), [`_SNDPLAYCOPY`](../../reference/entries/_sndplaycopy.md),
  [`_SNDPLAY`](../../reference/entries/_sndplay.md), [`_SNDLOOP`](../../reference/entries/_sndloop.md),
  [`_SNDPAUSE`](../../reference/entries/_sndpause.md), [`_SNDSTOP`](../../reference/entries/_sndstop.md),
  [`_SNDVOL`](../../reference/entries/_sndvol.md), [`_SNDCLOSE`](../../reference/entries/_sndclose.md),
  [`PLAY`](../../reference/entries/play.md).
