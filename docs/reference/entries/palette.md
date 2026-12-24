# PALETTE

`PALETTE entry, color` sets one entry of a palette screen's colors. `PALETTE` alone restores the default palette, and
`PALETTE USING` sets many from an array.

## Syntax

```text
PALETTE [entry, color]
PALETTE USING array[(index)]
```

## Behavior

`PALETTE 5, 63` sets entry 5 to the VGA color 63, pure red: `_PALETTECOLOR(5)` is then `&HFFFF0000`.
<!-- src: language/screen-output "Drawing statements"; tests\reference\examples\palette_1 -->

The entries and colors each mode takes:

| Mode | Entries | Color |
|---|---|---|
| 13 and a 256-color image | 0 to 255 | `red + 256 * green + 65536 * blue`, each part 0 to 63 |
| 12 | 0 to 15 | as in mode 13 |
| 11 | 0 and 1 | as in mode 13 |
| 10 | 0 to 3 | 0 to 8 |
| 0 and 9 | 0 to 15 | 0 to 63, the EGA colors |
| 1, 7 and 8 | 0 to 15 | 0 to 15, the CGA colors |
| 2 | 0 and 1 | 0 to 15, the CGA colors |
<!-- src: verification\v82_q1_color_ranges; read: libqb\internal\c\libqb\src\screen.cpp:56-181 -->

An entry or a color outside raises error 5, and so does `PALETTE` on a 32-bit image. Only the low 8 bits of the
entry count, as in QuickBASIC: `PALETTE 256, 1` sets entry 0 and `PALETTE -1, 1` entry 255.
<!-- src: verification\v82_q1_color_ranges; read: libqb\internal\c\libqb\src\screen.cpp:56-181 -->

`PALETTE USING` takes the colors from the elements of an array, from the element named or the first. The array
needs an element for each entry, and in modes 11 to 13 and a 256-color image it must be LONG; otherwise it raises
error 5. An element of -1 leaves its entry as it was. An element below -1 raises error 5, after the entries
before it are set.
<!-- src: language/screen-output "PALETTE USING"; verification\v82_q1_color_ranges; read: libqb\internal\c\libqb.cpp:3589-3630 -->

## Errors

- The forms QB64pe rejects are compile errors; `PALETTE USING` raises its run-time errors. For example:
  - `PALETTE 1`: "this `PALETTE` statement matches none of its forms".
  - `PALETTE 1, 2, 3`: "this `PALETTE` statement matches none of its forms".
  - `PALETTE USING`: "`PALETTE USING` needs an array after `USING`".
  <!-- src: language/screen-output "PALETTE USING"; verification\v27_x06_palette_one; verification\v27_x43_palette_three; verification\v57_u01_palette_using_nothing -->

## Availability

<!-- begin generated: availability -->
Supported. All 12 programs that use it compile (call-site programs, examples and probes).
<!-- end generated -->

## Example

<!-- begin generated: example:palette_1 -->
```qb64
img& = _NEWIMAGE(40, 30, 256)
_DEST img&: _SOURCE img&
PALETTE 5, 63
PSET (1, 1), 5
_DEST _CONSOLE
PRINT HEX$(_PALETTECOLOR(5, img&))
END
```

Output:

```text
FFFF0000

Press any key to continue
```
<!-- end generated -->

## See also

[`_PALETTECOLOR`](_palettecolor.md), [`COLOR`](color.md), [`SCREEN`](screen.md).
