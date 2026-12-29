# LOCATE

`LOCATE row, column` moves the text cursor, so that the next `PRINT` starts there: `LOCATE 3, 5`.

## Syntax

<!-- begin generated: syntax -->
```text
LOCATE [row%][, column%] [, cursor%][, cursorStart%, cursorStop%]
```

From the built-in table (`tools\builtins\builtins.json`).
<!-- end generated -->

## Behavior

`LOCATE 3, 5: PRINT "Row 3, column 5"` prints from row 3, column 5.
<!-- src: language/screen-output "Text-screen statements"; tests\reference\examples\locate_1 -->

An argument may be left out where QB64pe allows: `LOCATE , 20` changes only the column. After it, `CSRLIN` and
`POS(0)` give the new place.
<!-- src: language/screen-output "Text-screen statements"; language/screen-output "Functions that read the screen and the keyboard"; tests\reference\examples\csrlin_1 -->

The rows and columns start at 1 and end where the screen does: 25 rows in modes 0 to 10 and 13, 30 in modes 11
and 12; 40 columns in modes 1, 7 and 13, 80 in the others. `WIDTH` changes them, and `SCREEN 0` keeps the width
of the mode before it. A row or column outside raises error 5. Under `VIEW PRINT` the rows outside the text area
raise error 5 too, except the screen's last row. On the program's first screen, before any `SCREEN` or `WIDTH`,
a row from 26 to 50 makes the screen 80 by 50 characters.
<!-- src: verification\v82_q2_locate_modes; read: libqb\internal\c\libqb\src\text-output.cpp:1341-1401 -->

The last three arguments set the blinking cursor of a text screen; they move nothing. `cursor` is 1 to show it
and 0 to hide it. It is hidden until a program shows it, and `INPUT` and `LINE INPUT` show it while they wait.
`cursorStart` and `cursorStop` are the first and last scan lines of its shape, 0 to 31, from the top of the
cell; it starts as one line at the bottom. Either may be given alone. The shape follows QuickBASIC's rules: for
example, a start greater than the stop draws from the stop's line to the bottom. In a graphics mode the arguments are
checked and kept, and no cursor is drawn.
<!-- src: verification\v82_j1_screen_pages; read: libqb\internal\c\libqb\src\text-output.cpp:1445-1508; read: libqb\internal\c\libqb\src\display.cpp:402-545 -->

In the edition `next`, a row or a column that may be a fraction is a compile error. A centered text takes `\`:
`LOCATE 5, (80 - LEN(t)) \ 2`.
<!-- src: tests\frontend\next_fractions_errors.bas -->

## Errors

- A form QB64pe rejects is a compile error, for example:
  - `LOCATE 1, 2, 3, 4, 5, 6`: "this `LOCATE` statement matches none of its forms".
  - `LOCATE , , , ,`: "this `LOCATE` statement matches none of its forms".
  <!-- src: language/screen-output "Text-screen statements"; verification\v27_x04_locate_six; verification\v27_x18_locate_four_commas -->

## Availability

<!-- begin generated: availability -->
Supported. All 24 programs that use it compile (call-site programs, examples and probes).
<!-- end generated -->

## Example

<!-- begin generated: example:locate_1 -->
```qb64
img& = _NEWIMAGE(80, 25, 0)
_DEST img&: _SOURCE img&
LOCATE 3, 5
PRINT "Row 3, column 5"
_DEST _CONSOLE
PRINT "["; RowText$(3); "]"
END

FUNCTION RowText$ (r)
    t$ = ""
    FOR c = 1 TO 30
        t$ = t$ + CHR$(SCREEN(r, c))
    NEXT c
    RowText$ = RTRIM$(t$)
END FUNCTION
```

Output:

```text
[    Row 3, column 5]

Press any key to continue
```
<!-- end generated -->

## See also

[`CSRLIN`](csrlin.md), [`POS`](pos.md), [`PRINT`](print.md), [`CLS`](cls.md).
