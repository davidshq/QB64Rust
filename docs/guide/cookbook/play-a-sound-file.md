# Play a sound file

The program loads a sound from a file once, and plays it each time Space is pressed.

<!-- begin generated: recipe:play-a-sound-file -->
```qb64
' Load a sound once, then play it each time Space is pressed. Esc ends.
DIM jump AS LONG, k AS STRING

jump = _SNDOPEN("jump.wav")
IF jump = 0 THEN
    PRINT "jump.wav could not be loaded."
    SYSTEM
END IF

PRINT "Press Space to play the sound, Esc to end."
DO
    k = INKEY$
    IF k = " " THEN _SNDPLAY jump
    _LIMIT 30
LOOP UNTIL k = CHR$(27)
_SNDCLOSE jump
SYSTEM
```

Not run: It plays a sound file, which the tests would play aloud on the machine, and the file is not included.
<!-- end generated -->

To try it, put a sound file named `jump.wav` beside the program.

## How it works

[`_SNDOPEN`](../../reference/entries/_sndopen.md)`("jump.wav")` loads the sound and gives its handle, a number
above 0 that names it. It gives 0 when the file cannot be loaded, so the program checks that first. It reads WAV,
OGG, MP3, FLAC and other formats.

[`_SNDPLAY`](../../reference/entries/_sndplay.md) starts the sound and returns at once, so the program goes on
while it plays. [`_SNDCLOSE`](../../reference/entries/_sndclose.md) frees the sound at the end.

## Tips

`_SNDPLAY` of a sound that is still playing starts it again from the beginning. To let the same sound overlap
itself, as for shots fired quickly, use [`_SNDPLAYCOPY`](../../reference/entries/_sndplaycopy.md), which plays a
copy.
<!-- src: language/sound "Copies of a sound"; read: libqb\internal\c\parts\audio\audio.cpp:3036-3056 -->
