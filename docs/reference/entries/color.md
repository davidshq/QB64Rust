# COLOR

`COLOR foreground, background` sets the colors of the text and drawing that follow.

## Syntax

```text
COLOR [foreground][, background]
```

## Behavior

After `COLOR 12, 1`, `CLS` fills with color 1 and a `PSET` with no color draws in 12.
<!-- src: language/screen-output "Text-screen statements"; tests\reference\examples\color_1 -->

Either color may be left out. The colors are compiled in every form QB64pe accepts.
<!-- src: language/screen-output "Text-screen statements" -->

The colors each mode takes, and what the background sets:

| Mode | Foreground | Background |
|---|---|---|
| 0 | 0 to 31; 16 to 31 blink | 0 to 15, kept as `background AND 7`: `COLOR , 12` gives 4. After `_BLINK OFF`, 8 to 15 are bright backgrounds |
| 1 | 0 to 15: sets entry 0, the background, to that CGA color | any number: an odd one picks the palette cyan, magenta and white, an even one green, red and brown |
| 2 | 0 and 1 | 0 to 15: sets entry 0 to that CGA color |
| 7 and 8 | 0 to 15 | 0 to 15: sets entry 0 to that CGA color |
| 9 | 0 to 15 | 0 to 63: sets entry 0 to that EGA color |
| 10 | 0 to 3 | 0 to 8: sets entry 4 |
| 11 | 0 and 1 | 0 and 1 |
| 12 | 0 to 15 | 0 to 15 |
| 13 and a 256-color image | 0 to 255 | 0 to 255 |
| a 32-bit image | any color | any color |
<!-- src: verification\v82_q1_color_ranges; read: libqb\internal\c\libqb\src\screen.cpp:183-420 -->

A color outside raises error 5. In modes 1, 2 and 7 to 10, `_BACKGROUNDCOLOR` stays 0, since the background
argument changes a palette entry.
<!-- src: verification\v82_q1_color_ranges; read: libqb\internal\c\libqb\src\screen.cpp:183-420 -->

The 16 default colors, with the names [`$COLOR:0`](meta-color.md) gives them:

| Number | Name | Hex | Number | Name | Hex |
|---|---|---|---|---|---|
| 0 | `Black` | `#000000` | 8 | `Gray` | `#555555` |
| 1 | `Blue` | `#0000AA` | 9 | `LightBlue` | `#5555FF` |
| 2 | `Green` | `#00AA00` | 10 | `LightGreen` | `#55FF55` |
| 3 | `Cyan` | `#00AAAA` | 11 | `LightCyan` | `#55FFFF` |
| 4 | `Red` | `#AA0000` | 12 | `LightRed` | `#FF5555` |
| 5 | `Magenta` | `#AA00AA` | 13 | `LightMagenta` | `#FF55FF` |
| 6 | `Brown` | `#AA5500` | 14 | `Yellow` | `#FFFF55` |
| 7 | `White` | `#AAAAAA` | 15 | `BrightWhite` | `#FFFFFF` |
<!-- src: verification\v99_a1_default_colors_and_circle; verification\v45_b_color0 -->

Modes 0, 7, 8, 9, 12 and 13 and a 256-color image start with these as entries 0 to 15. `SCREEN 1` starts with
black, cyan, magenta and white (`#AAAAAA`) as entries 0 to 3, and modes 2 and 11 with black and `#FFFFFF`.
`PALETTE` and `_PALETTECOLOR` change an entry.
<!-- src: verification\v99_a1_default_colors_and_circle; verification\v82_q1_color_ranges; tests\reference\examples\_palettecolor_1 -->

## Errors

- A form QB64pe rejects is a compile error, for example:
  - `COLOR t`: "argument 1 of `COLOR` needs a number".
  <!-- src: language/screen-output "Text-screen statements"; verification\v27_x10_color_string -->

## Differences

From QuickBASIC 4.5: `COLOR` in `SCREEN 2` and `SCREEN 11`, and a background in `SCREEN 12` and `SCREEN 13`, raise
error 5 there. QB64Rust raises nothing, as QB64pe (`DIVERGENCES-QB45.md` Q-065).
<!-- src: Q-065; verification\qb45\q45_screen_color_width -->

From QB64pe: in `SCREEN 0` with `_BLINK OFF`, `COLOR 7, 12` gives background 4 there, and a bright background
needs a foreground of 16 to 31. QB64Rust takes 8 to 15 as bright backgrounds, as later QB64pe does
(`DIVERGENCES-QB64PE.md` D-093).
<!-- src: D-093; verification\v87_a1_blink_off_bright_background -->

## Availability

<!-- begin generated: availability -->
Supported. All 19 programs that use it compile (call-site programs, examples and probes).
<!-- end generated -->

## Example

<!-- begin generated: example:color_1 -->
```qb64
img& = _NEWIMAGE(40, 30, 256)
_DEST img&: _SOURCE img&
COLOR 12, 1
CLS
PSET (1, 1)
_DEST _CONSOLE
PRINT "After CLS the background is"; POINT(30, 20); "and PSET draws in"; POINT(1, 1)
END
```

Output:

```text
After CLS the background is 1 and PSET draws in 12 

Press any key to continue
```
<!-- end generated -->

## See also

[`PALETTE`](palette.md), [`_DEFAULTCOLOR`](_defaultcolor.md), [`$COLOR`](meta-color.md), [`CLS`](cls.md).
