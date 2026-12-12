# WIDTH

`WIDTH` sets the number of text columns and rows of the screen, as `WIDTH 40` or `WIDTH 80, 25`. With a file number,
`WIDTH #n, columns`, it raises error 5, as in QB64pe.

## Syntax

<!-- begin generated: syntax -->
```text
WIDTH [columns%][, rows%]
WIDTH {file_number|device}, columnwidth%
```

From the built-in table (`tools\builtins\builtins.json`).
<!-- end generated -->

## Behavior

`WIDTH` is compiled in every form QB64pe accepts, with its arguments, and changes the screen as its program does.
<!-- src: language/screen-output "Text-screen statements"; tests\reference\examples\width_1 -->

`WIDTH(n) = v` stores into an array named `WIDTH`, as QB64pe does.
<!-- src: language/arrays-and-types "Implicit arrays" -->

What `WIDTH columns, rows` changes depends on the screen:

- In `SCREEN 0` the screen takes that many columns and rows, and the font follows the rows: 8 by 16 pixels up to 42
  rows, 8 by 14 for 43 to 49, and 8 by 8 from 50. Up to 40 columns the font is twice as wide.
  <!-- src: verification\v82_s8_width_modes; verification\v82_q2_locate_modes; read: libqb\internal\c\libqb-cpp\screen.cpp:1096-1130 -->
- In modes 1 to 13 the size in pixels stays, and the font changes to one that gives those columns and rows:
  `WIDTH 80, 60` in `SCREEN 12` takes the 8 by 8 font. When no font fits, `WIDTH 40, 30` in `SCREEN 12` raises error
  5, and some others go back to `SCREEN 0` with that many columns and rows: `WIDTH 80, 43` or
  `WIDTH 80, 25` in `SCREEN 12`, `WIDTH 80, 25` in `SCREEN 1` and `SCREEN 13`, `WIDTH 40, 25` in `SCREEN 2`.
  <!-- src: verification\v82_s8_width_modes; verification\v82_q2_locate_modes -->
- On a 256-color or 32-bit screen the font stays, and the size in pixels changes to fit: `WIDTH 20, 10` with the 8
  by 16 font makes a 32-bit screen 160 by 160 pixels.
  <!-- src: verification\v82_s8_width_modes -->

An argument left out keeps the screen's columns or rows: `WIDTH , 50` keeps the columns. `WIDTH` on a console, the
destination `_CONSOLE` on Windows, resizes its window, and its third and fourth arguments set the size of its buffer.
<!-- src: verification\v82_s8_width_modes; read: libqb\internal\c\libqb-cpp\screen.cpp:1096-1160 -->

## Errors

- A column or row count of 0 raises error 5, "Illegal function call", as does a size no font of the mode fits
  (above).
  <!-- src: verification\v82_s8_width_modes -->
- `WIDTH #n, columns` raises error 5 for every file number and width, also for a file number that is not open.
  The file's lines are not wrapped. QB64pe's `qbsub_width` has no code for this form.
  <!-- src: verification\v91_a1_width_file; read: libqb\internal\c\libqb-cpp\screen.cpp:1826-1840 -->
- A form QB64pe rejects is a compile error, for example:
  - `WIDTH 80, 50, 1, 2, 3`: "this `WIDTH` statement matches none of its forms".
  - `WIDTH t`: "argument 1 of `WIDTH` needs a number".
  <!-- src: language/screen-output "Text-screen statements"; verification\v27_x25_width_five; verification\v27_x38_width_string -->

## Differences

From QuickBASIC 4.5: whether `WIDTH , 60` in `SCREEN 12` keeps a color set by `PALETTE` differs (`DIVERGENCES-QB45.md`
Q-035).
<!-- src: Q-035 -->

From QuickBASIC 4.5: in `SCREEN 0`, columns other than 40 or 80 raise error 5 there. QB64Rust gives the screen that
many columns, as QB64pe (`DIVERGENCES-QB45.md` Q-066).
<!-- src: Q-066; verification\qb45\q45_screen_color_width -->

From QuickBASIC 4.5: `WIDTH #n, columns` sets the file's line width there, and `PRINT #` starts a new line before
an item that would pass it. QB64Rust raises error 5, as QB64pe (`DIVERGENCES-QB45.md` Q-067).
<!-- src: Q-067; verification\qb45\q45_width_file -->

On Linux, `WIDTH` does not resize the terminal. In a `$CONSOLE:ONLY` program, `WIDTH 100, 40` makes a new text
screen of 100 by 40 the destination instead, and that screen is never shown. So what the program prints next is
not seen until `_DEST _CONSOLE`. On Windows it resizes the console window. QB64pe's Linux build does the same.
<!-- src: verification\v82_a1_windows_words_console; read: libqb\internal\c\libqb-cpp\screen.cpp:1133-1163 -->

## Availability

<!-- begin generated: availability -->
Supported. All 20 programs that use it compile (call-site programs, examples and probes).
<!-- end generated -->

## Example

<!-- begin generated: example:width_1 -->
```qb64
WIDTH 40
PRINT "WIDTH 40 sets 40 columns."
END
```

Output:

```text
WIDTH 40 sets 40 columns.

Press any key to continue
```
<!-- end generated -->

## See also

[`SCREEN`](screen.md), [`LOCATE`](locate.md).
