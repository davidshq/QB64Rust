# _OPENFILEDIALOG$

`_OPENFILEDIALOG$` asks the user for a file to open, `_SAVEFILEDIALOG$` for a file to save, and `_SELECTFOLDERDIALOG$`
for a folder, each in a dialog, and gives the path.

## Syntax

```text
path$ = _OPENFILEDIALOG$([title$][, default$][, patterns$][, description$][, multiple&])
path$ = _SAVEFILEDIALOG$([title$][, default$][, patterns$][, description$])
path$ = _SELECTFOLDERDIALOG$([title$][, default$])
```

## Behavior

Each gives the full path chosen, or an empty string when the dialog is cancelled. With `multiple&` not 0,
`_OPENFILEDIALOG$` may give several files, their full paths joined by `|`. `_SAVEFILEDIALOG$` only names the
file; it does not make it. `_SELECTFOLDERDIALOG$` gives the folder with no `\` at its end. Its dialog is titled
"Browse For Folder" by Windows, and `title$` is shown above the folders.
<!-- src: language/console-and-window "Dialogs and the window's place are compiled"; tests\sandbox\openfiledialog_answers; tests\sandbox\savefiledialog_answers; tests\sandbox\selectfolderdialog_answers -->

The sandbox family runs the three in a test VM, where a script types the names and presses the buttons, and
compares each path with QB64pe's (`tests\sandbox\openfiledialog_answers`, `savefiledialog_answers` and
`selectfolderdialog_answers`). Each compiles to QB64pe's call.
<!-- src: language/console-and-window "Dialogs and the window's place are compiled"; tests\sandbox\openfiledialog_answers; tests\corpus\slice\s155_console_on_off -->

## Errors

- A form QB64pe rejects is a compile error: a number, the name as a statement, or too many arguments. For example:
  - `f$ = _OPENFILEDIALOG$(1)`: "argument 1 of `_OPENFILEDIALOG$` needs a string".
  - `_OPENFILEDIALOG$ "t"`: "`_OPENFILEDIALOG$` is a function, not a statement".
  - `f$ = _OPENFILEDIALOG$("t", "", "*.bas", "BASIC", 0, 1)`: "`_OPENFILEDIALOG$` takes 0 to 5 arguments".
  <!-- src: language/console-and-window "Dialogs and the window's place are compiled"; verification\v53_x33_openfiledialog_number; verification\v53_x34_openfiledialog_stmt; verification\v53_x35_openfiledialog_six -->

## Availability

<!-- begin generated: availability -->
Supported. All 11 programs that use it compile (call-site programs, examples and probes).
<!-- end generated -->

<!-- probe: IF 0 THEN a$ = _OPENFILEDIALOG$("t") + _SAVEFILEDIALOG$("t") + _SELECTFOLDERDIALOG$("t") -->

## See also

[`_FILEEXISTS`](_fileexists.md), [`_INPUTBOX$`](_inputbox-str.md).
