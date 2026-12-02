# _INPUTBOX$

`_INPUTBOX$(title$, message$, default$)` asks for a line of text in a dialog and gives it.

## Syntax

<!-- begin generated: syntax -->
```text
_INPUTBOX$([title$][, message$][, defaultInput$])
```

From the built-in table (`tools\builtins\builtins.json`).
<!-- end generated -->

## Behavior

The box shows `default$` in its field. OK gives the field's text, the default if it was not changed; Cancel gives
an empty string. With an empty `default$` the field hides what is typed, as a password field does.
<!-- src: language/console-and-window "Dialogs and the window's place are compiled"; tests\sandbox\inputbox_answers; read: libqb\internal\c\parts\gui\gui.cpp:199-201; read: libqb\internal\c\parts\gui\tinyfiledialogs.c:1362 -->

The sandbox family runs it in a test VM, where a script fills the field and presses the buttons, and compares each
value with QB64pe's (`tests\sandbox\inputbox_answers`). It compiles to QB64pe's call.
<!-- src: language/console-and-window "Dialogs and the window's place are compiled"; tests\sandbox\inputbox_answers; tests\corpus\slice\s159_builtins_last -->

## Errors

- A form QB64pe rejects is a compile error: a number, four arguments, or the name as a statement. For example:
  - `x$ = _INPUTBOX$(1)`: "argument 1 of `_INPUTBOX$` needs a string".
  - `x$ = _INPUTBOX$("a", "b", "c", "d")`: "`_INPUTBOX$` takes 0 to 3 arguments".
  - `_INPUTBOX$ "t"`: "`_INPUTBOX$` is a function, not a statement".
  <!-- src: language/console-and-window "Dialogs and the window's place are compiled"; verification\v58_x62_inputbox_number; verification\v58_x83_inputbox_statement; verification\v58_x63_inputbox_four_args -->

## Availability

<!-- begin generated: availability -->
Supported. All 7 programs that use it compile (call-site programs, examples and probes).
<!-- end generated -->

<!-- probe: IF 0 THEN a$ = _INPUTBOX$("t") -->

## See also

[`_MESSAGEBOX`](_messagebox.md), [`INPUT`](input.md).
