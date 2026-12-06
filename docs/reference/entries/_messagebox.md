# _MESSAGEBOX

`_MESSAGEBOX title$, message$, icon$` shows a message in a dialog. The function also takes the buttons and gives the
one pressed.

## Syntax

<!-- begin generated: syntax -->
```text
_MESSAGEBOX [title$][, message$][, iconType$]
_MESSAGEBOX&([title$][, message$][, dialogType$][, iconType$][, defaultButton&])
```

From the built-in table (`tools\builtins\builtins.json`).
<!-- end generated -->

## Behavior

The box waits until a button is pressed; the program goes on after it. The function gives 1 for OK or Yes, 0 for
Cancel or No, and 2 for No in a `"yesnocancel"` box. The statement has only an OK button.
<!-- src: language/console-and-window "Dialogs and the window's place are compiled"; tests\sandbox\messagebox_answers -->

The sandbox family runs it in a test VM, where a script presses the buttons, and compares each value with
QB64pe's (`tests\sandbox\messagebox_answers`). It compiles to QB64pe's call.
<!-- src: language/console-and-window "Dialogs and the window's place are compiled"; tests\sandbox\messagebox_answers; tests\corpus\slice\s155_console_on_off -->

## Errors

- A form QB64pe rejects is a compile error: six arguments, or a number for a text. For example:
  - `r& = _MESSAGEBOX("a", "b", "ok", "info", 1, 2)`: "`_MESSAGEBOX` takes 0 to 5 arguments".
  - `_MESSAGEBOX "a", "b", "ok", "info"`: "this `_MESSAGEBOX` statement matches none of its forms".
  - `_MESSAGEBOX "a", "b", 1`: "argument 3 of `_MESSAGEBOX` needs a string".
  <!-- src: language/console-and-window "Dialogs and the window's place are compiled"; verification\v53_x26_messagebox_fn_six; verification\v53_x28_messagebox_number; verification\v53_x27_messagebox_stmt_four -->

## Availability

<!-- begin generated: availability -->
Supported. All 12 programs that use it compile (call-site programs, examples and probes).
<!-- end generated -->

<!-- probe: IF 0 THEN _MESSAGEBOX "t", "m", "info" -->

## See also

[`_INPUTBOX$`](_inputbox-str.md), [`_NOTIFYPOPUP`](_notifypopup.md).
