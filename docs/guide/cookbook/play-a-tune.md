# Play a tune

The program plays a short tune written in `PLAY`'s music language, then a falling beep made with `SOUND`.

<!-- begin generated: recipe:play-a-tune -->
```qb64
' Play a short tune, then a falling beep.
DIM f AS INTEGER

PRINT "Playing a tune..."
PLAY "T160 O4 L8 C D E F G4 G4 A A A A G2"

PRINT "And a falling beep..."
FOR f = 880 TO 220 STEP -60
    SOUND f, 0.5 ' 0.5 of a clock tick: about 1/36 of a second
NEXT
PRINT "Done."
SYSTEM
```

Not run: It plays music, which the tests would play aloud on the machine.
<!-- end generated -->

## How it works

[`PLAY`](../../reference/entries/play.md) reads a string of notes and commands. Here:

- `T160` sets the tempo to 160 quarter notes a minute;
- `O4` picks the octave, 4 being the one of middle C;
- `L8` makes the notes that follow eighth notes;
- `C D E F` are notes, and a number after a note, as in `G4` and `G2`, sets that note's own length: a quarter and a
  half note.

[`SOUND`](../../reference/entries/sound.md)` frequency, duration` plays one tone: the frequency in hertz, the
duration in clock ticks, 18.2 of them to a second. The `FOR` loop lowers the frequency step by step for the
falling beep.

`PLAY` holds the program until the tune has played, so the next line prints when the music ends. A `SOUND` holds
the program too, but not one shorter than about a quarter of a second, as these are: they queue up and play one
after another.

## Tips

`PLAY` skips spaces in its string, so spaces can group the notes to make a tune easier to read.
<!-- src: read: libqb\internal\c\parts\audio\audio.cpp:1449 -->
