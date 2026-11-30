# WIDTH

`WIDTH` sets the number of text columns and rows of the screen, as `WIDTH 40` or `WIDTH 80, 25`. With a file number it
sets the line width of a file.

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

## Errors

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
