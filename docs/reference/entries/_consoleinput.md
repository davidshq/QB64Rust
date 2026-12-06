# _CONSOLEINPUT

`_CONSOLEINPUT` reads the next event of the console's input: a key or a mouse event. `_CINP` then gives the key.

## Syntax

```text
value = _CONSOLEINPUT
code = _CINP[(n)]
```

## Behavior

`_CONSOLEINPUT` and `_CINP` compile to QB64pe's calls and give what its program gives. With no input waiting, as in a
program whose input is no console, both give 0, and so do `_CINP(0)` and `_CINP(1)`.
<!-- src: language/console-and-window "The console's own statements and functions"; verification\v58_f13_console_input -->

## Differences

On Linux `_CONSOLEINPUT` and `_CINP` always give 0: libqb reads the console's key and mouse events only on
Windows. QB64pe's Linux build does the same.
<!-- src: verification\v82_a1_windows_words_console; read: libqb\internal\c\libqb\src\console.cpp:142-226 -->

## Availability

<!-- begin generated: availability -->
Supported. All 5 programs that use it compile (call-site programs, examples and probes).
<!-- end generated -->

<!-- probe: x = _CONSOLEINPUT -->

## See also

`_CINP`, [`INKEY$`](inkey-str.md), [`$CONSOLE`](meta-console.md).
