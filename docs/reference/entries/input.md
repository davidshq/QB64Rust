# INPUT

`INPUT` reads values typed at the keyboard, or from a file with `#n`, into variables: `INPUT "How many men"; men&`.

## Syntax

```text
INPUT [;] ["prompt" {;|,}] variable [, variable]...
INPUT #filenumber, variable [, variable]...
```

## Arguments

- `prompt`: a string literal, printed first.
- `variable`: the variables that take the values, of any type.

## Behavior

A prompt followed by `;` is printed with `? ` after it; one followed by `,` is printed as it is: `INPUT "How many
men"; men&` prints `How many men? `.
<!-- src: language/builtin-statements "Console INPUT and LINE INPUT"; tests\reference\examples\input_1 -->

The line read is split at commas, one field for each variable. A field is converted to the variable's type. With fewer
fields than variables, the others are 0 or empty.
<!-- src: language/builtin-statements "Console INPUT and LINE INPUT" -->

A character that does not fit a numeric field is dropped, and the text so far is printed again: `INPUT "byte"; b` for
a `_BYTE` with the line `300` stores 30. The program never asks again.
<!-- src: language/builtin-statements "Console INPUT and LINE INPUT" -->

So a decimal point typed into an integer field is dropped: `2.5` gives 25. A number may be typed with `&H`, as
`&H10` for 16, and with a sign. A SINGLE or DOUBLE field takes an exponent written with `E` or `D`, as `1e3` or
`1d3`.
<!-- src: verification\v22_e_input -->

`&H`, `&O` and `&B` take as many digits as the variable's bits hold, 64 for an `_INTEGER64`, and drop the rest:
`&HFFFFFFFFFFFFFFFF` is -1 in an `_INTEGER64`. QB64pe's limit for 64 bits came from the stack, 44 bits in its
recording (`DIVERGENCES-QB64PE.md` D-100).
<!-- src: verification\v90_a3_input_hex_integer64; read: libqb\internal\c\libqb\src\input.cpp:287-292 -->

A `;` right after `INPUT` keeps the output on the same line after the answer.
<!-- src: language/builtin-statements "Console INPUT and LINE INPUT" -->

When the input has ended, as when it comes from a file or a pipe, `INPUT` raises error 62 and does not wait. Its
variables are then 0 or empty.
<!-- src: language/console-and-window "Console input at the end of the input" -->

In a program with `$CONSOLE` and a window, `INPUT` reads the console's input while the console is the destination,
with the same prompts and echo as under `$CONSOLE:ONLY`. It needs no `_SOURCE _CONSOLE`.
<!-- src: language/console-and-window "Console input in a $CONSOLE program" -->

In a program whose strings are UTF-8 ([`$STRINGS`](meta-strings.md)), `INPUT` in a window takes each typed
character, stores its UTF-8 bytes and echoes it as `PRINT` draws it. Backspace removes the whole last character.
A character that cannot be part of the value, such as `é` typed into a number, is removed as it is typed.
<!-- src: tests\sandbox\utf8_line_input -->

On Windows, `INPUT` in a UTF-8 program reading a console gives the typed text as UTF-8, on every version of
Windows: it reads the console as UTF-16 and converts it.
<!-- src: tests\libqb\utf8.cpp; read: libqb\internal\c\libqb\src\qb64rust-utf8.cpp -->

`INPUT (a)`, with the variable in parentheses, reads into `a`.
<!-- src: language/console-and-window "INPUT into a place in parentheses"; verification\v57_p06_input -->

`INPUT #n` reads the fields from file `n`.
<!-- src: language/file-io "INPUT and LINE INPUT from a file" -->

## Errors

- A prompt that is no string literal, as `INPUT p$; l`, or a target that is no variable, as `INPUT 5`, is a compile
  error.
  <!-- src: language/builtin-statements "Console INPUT and LINE INPUT" -->

## Differences

From QB64pe: `INPUT` at the end of redirected input waits there for ever. QB64Rust raises error 62
(`DIVERGENCES-QB64PE.md` D-048).
<!-- src: D-048 -->

From QB64pe: on Windows its console output into a pipe keeps a text without a line end back, so an editor that shows a
program's output gets the prompt after the answer. QB64Rust writes it out before it waits (`DIVERGENCES-QB64PE.md` D-132).
<!-- src: D-132 -->

From QuickBASIC 4.5: `INPUT #` of the line `"say "hi" now",7` ends the first field at the second quote and skips
to the comma there, so it reads two fields, `say ` and 7. QB64Rust, as QB64pe, starts a new field at once and reads
three: `say `, `hi" now"` and 7 (`DIVERGENCES-QB45.md` Q-027).
<!-- src: Q-027 -->

## Availability

<!-- begin generated: availability -->
Supported. All 29 programs that use it compile (call-site programs, examples and probes).
<!-- end generated -->

## Example

<!-- begin generated: example:input_1 -->
```qb64
INPUT "How many men"; men&
INPUT "Leader", leader$
PRINT
PRINT leader$; " leads"; men&; "men."
SYSTEM
```

Output:

```text
How many men? Leader
Davout leads 26000 men.
```
<!-- end generated -->

## See also

[`LINE INPUT`](line-input.md), [`INKEY$`](inkey-str.md), [`INPUT$`](input-str.md), [`VAL`](val.md).
