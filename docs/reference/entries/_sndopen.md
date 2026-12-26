# _SNDOPEN

`_SNDOPEN(file$)` opens a sound file and gives its handle, for `_SNDPLAY` and the other sound statements.
`_SNDOPEN(data$, "memory")` decodes the string itself.

## Syntax

<!-- begin generated: syntax -->
```text
_SNDOPEN(fileName$[, capabilities$])
```

From the built-in table (`tools\builtins\builtins.json`).
<!-- end generated -->

## Result

A LONG handle above 0, or 0 when the sound cannot be opened.

## Behavior

A file libqb cannot decode gives 0, the empty name included.
<!-- src: language/sound "Opening a sound"; tests\corpus\slice\s127_sound_handles; tests\reference\examples\_sndopen_1 -->

A WAV of half a second built in a string and opened with `"memory"` gives handle 1 and a `_SNDLEN` of .5.
<!-- src: language/sound "Opening a sound"; tests\corpus\slice\s128_sound_new_memory; tests\reference\examples\_sndopen_1 -->

The second string holds capability words, in any letter case, anywhere in it: `"STREAM, NOASYNC"` names two.
Other text in it is ignored.
<!-- src: verification\v82_e1_sndopen_words; read: libqb\internal\c\parts\audio\audio.cpp:2990-3018 -->

| Word | What it does |
|---|---|
| `memory` | The first argument holds the sound file's bytes, not a file name |
| `stream` | Decode the sound while it plays, not all at once when it opens |
| `nodecode` | Do not decode the whole sound when it opens |
| `noasync` | Decode the sound before `_SNDOPEN` returns, not in the background |
<!-- src: verification\v82_e1_sndopen_words; read: libqb\internal\c\parts\audio\audio.cpp:2990-3018 -->

With each word the WAV opens, with a handle above 0 and the same `_SNDLEN`, .5 for a WAV of half a second. The bytes of a WAV given
without `memory` are taken as a file name, and give 0.
<!-- src: verification\v82_e1_sndopen_words -->

A file of 2 GB or more opens; use `stream` for one, so that it is not all decoded into memory. MIDI, tracker and RAD
files must be smaller. QB64pe 4.7.0 gives 0 for such a file on Windows.
<!-- src: language/sound "Opening a sound"; D-127 -->

A WAV is found from the file's contents: a WAV named `.dat` opens, with `stream` too. A file that is no sound,
such as a text file, gives 0. The decoders of the tracker formats, MIDI, QOA and RAD check the file's
extension when they read a file by its name, as `stream` does. The formats libqb decodes are WAV, FLAC, MP3, Ogg Vorbis and QOA; MIDI and
its relatives (`.mid`, `.rmi`, `.kar`, `.mus`, `.xmi`, `.hmi` and others), played with the sound bank
`_MIDISOUNDBANK` sets; the tracker formats MOD, S3M, XM and IT; HivelyTracker's AHX and HVL; and Reality AdLib
Tracker's RAD. Only WAV is measured here.
<!-- src: verification\v82_e1_sndopen_words; read: libqb\internal\c\parts\audio\audio.cpp:3961-3969; read: libqb\internal\c\parts\audio\miniaudio\miniaudio.c:1-15; read: libqb\internal\c\parts\audio\extras\midi_ma_vtable.cpp:507-513; read: libqb\internal\c\parts\audio\extras\mod_ma_vtable.cpp:428-432; read: libqb\internal\c\parts\audio\extras\qoa_ma_vtable.cpp:374; read: libqb\internal\c\parts\audio\extras\radv2_ma_vtable.cpp:408 -->

A file being played stays open until libqb's sound loop frees it.
<!-- src: tests\corpus\slice\s129_sound_files_raw_midi -->

## Errors

- `_SNDOPEN()`, `_SNDOPEN(1)` and `_SNDOPEN(f$, "", 1)` are compile errors.
  <!-- src: language/sound "Forms of the sound handle functions" -->

## Availability

<!-- begin generated: availability -->
Supported. All 6 programs that use it compile (call-site programs, examples and probes).
<!-- end generated -->

## Example

<!-- begin generated: example:_sndopen_1 -->
```qb64
PRINT "No such file:"; _SNDOPEN("no such file.wav")
h = _SNDOPEN(Wav$(4000, 8000), "memory")
PRINT "From memory:"; h; _SNDLEN(h)
END

' A WAV of silence: mono, 16 bits.
FUNCTION Wav$ (frames AS LONG, rate AS LONG)
    DIM d AS LONG
    d = frames * 2
    Wav$ = "RIFF" + MKL$(36 + d) + "WAVE" + "fmt " + MKL$(16) + MKI$(1) + MKI$(1) + MKL$(rate) + MKL$(rate * 2) + MKI$(2) + MKI$(16) + "data" + MKL$(d) + STRING$(d, 0)
END FUNCTION
```

Output:

```text
No such file: 0 
From memory: 1  .5 

Press any key to continue
```
<!-- end generated -->

## See also

[`_SNDCLOSE`](_sndclose.md), [`_SNDPLAY`](_sndplay.md), [`_SNDLEN`](_sndlen.md), [`_SNDCOPY`](_sndcopy.md).
