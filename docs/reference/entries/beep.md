# BEEP

`BEEP` rings the system's bell.

## Syntax

<!-- begin generated: syntax -->
```text
BEEP
```

From the built-in table (`tools\builtins\builtins.json`).
<!-- end generated -->

## Behavior

`BEEP`, `CALL BEEP` and `BEEP:` followed by another statement compile to QB64pe's call. It uses the system's beep, not
the sound stream of `SOUND` and `PLAY`.
<!-- src: language/sound "BEEP"; D-062 -->

No test reaches it on the desktop, since the bell would be heard.
<!-- src: tests\corpus\slice\s74_sound_queue -->

On the wasm target `BEEP` plays a 900 Hz tone for half a second through the page's Web Audio, and the program
waits that half second. Under Node it only waits ([The wasm target](../chapters/wasm-target.md)).
<!-- src: compiler/wasm-target "BEEP on this target"; read: crates\driver\tests\it\cli.rs -->

On the desktop QB64pe's `BEEP` is also a 900 Hz tone for half a second, through `tinyfd_beep`: `Beep(900, 500)` on
Windows, and on Linux the first sound tool it finds, such as `pactl`.
<!-- src: read: libqb\internal\c\parts\gui\tinyfiledialogs.c:712-716; libqb\internal\c\parts\gui\tinyfiledialogs.c:3895-3904 -->

## Errors

- `BEEP 1`, `BEEP()` and `l = BEEP` are compile errors.
  <!-- src: language/sound "BEEP" -->

## Availability

<!-- begin generated: availability -->
Supported. All 6 programs that use it compile (call-site programs, examples and probes).
<!-- end generated -->

<!-- probe: IF 0 THEN BEEP -->

## See also

[`SOUND`](sound.md), [`PLAY`](play.md).
