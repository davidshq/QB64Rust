# _NEWIMAGE

`_NEWIMAGE(width, height, mode)` makes a new image and gives its handle, for `_DEST`, `SCREEN` and the other image
statements. Mode 32 is 32-bit color, 256 a 256-color palette, 0 text.

## Syntax

<!-- begin generated: syntax -->
```text
_NEWIMAGE(width&, height&, mode)
```

From the built-in table (`tools\builtins\builtins.json`).
<!-- end generated -->

## Arguments

- `width`, `height`: in pixels, or in characters for a text image.
- `mode`: 32, 256, 0, or a legacy screen mode: 1, 2 or 7 to 13. Left out, the mode of `_DEST`.

## Result

A LONG handle, below -1.

## Behavior

`_NEWIMAGE(320, 200, 32)` makes a 32-bit image of 320 by 200 pixels; its handle is negative. `_NEWIMAGE(80, 25, 0)`
makes a text image of 80 by 25 characters.
<!-- src: language/images "Image handles"; tests\reference\examples\_newimage_1 -->

The image starts with every pixel 0. In a 32-bit image that is `&H00000000`, a transparent black.
<!-- src: tests\reference\examples\_printstring_1 -->

So `_ALPHA` of its background is 0 until `CLS`. `CLS` fills the image with the background color, alpha
included, and a new 32-bit image's background color is `&HFF000000`, an opaque black.
<!-- src: verification\v82_r1_mode_effects -->

With the mode left out, the image takes from `_DEST` its mode, its palette, its font, its colors (`COLOR`), its
clear color (`_CLEARCOLOR`), its blend state and its print mode (`_PRINTMODE`). With a mode given, it takes none of
them: a 256-color image made under `SCREEN 13` has the default palette and the 8 by 16 font.
<!-- src: verification\v82_s6_newimage_paint; read: libqb\internal\c\libqb\src\image-api.cpp:43-87 -->

The font of a new image is 8 by 8 pixels in modes 1, 2, 7, 8 and 13, 8 by 14 in modes 9 and 10, and 8 by 16 in
modes 0, 11, 12, 256 and 32. So a graphics image has its height in pixels divided by the font's height in text
rows.
<!-- src: verification\v82_s6_newimage_paint -->

## Errors

- A width or height below 1, or a mode not in the list above, raises error 5, "Illegal function call".
  <!-- src: verification\v82_s6_newimage_paint; read: libqb\internal\c\libqb\src\image-api.cpp:43-67 -->
- A form QB64pe rejects is a compile error, for example:
  - `n = _NEWIMAGE(1)`: "`_NEWIMAGE` takes 2 or 3 arguments".
  - `n = _NEWIMAGE(1, 2, 3, 4)`: "`_NEWIMAGE` takes 2 or 3 arguments".
  - `n = _NEWIMAGE("a", 2)`: "argument 1 of `_NEWIMAGE` needs a number".
  <!-- src: language/images "Forms of the image built-ins"; verification\v26_x104_newimage_one; verification\v26_x105_newimage_four; verification\v26_x106_newimage_string -->

## Availability

<!-- begin generated: availability -->
Supported. All 10 programs that use it compile (call-site programs, examples and probes).
<!-- end generated -->

## Example

<!-- begin generated: example:_newimage_1 -->
```qb64
img& = _NEWIMAGE(320, 200, 32)
PRINT "A handle is negative:"; img& < -1
PRINT _WIDTH(img&); _HEIGHT(img&); _PIXELSIZE(img&)
t& = _NEWIMAGE(80, 25, 0)
PRINT "A text image of"; _WIDTH(t&); "by"; _HEIGHT(t&); "characters"
END
```

Output:

```text
A handle is negative:-1 
 320  200  4 
A text image of 80 by 25 characters

Press any key to continue
```
<!-- end generated -->

## See also

[`_FREEIMAGE`](_freeimage.md), [`_DEST`](_dest.md), [`SCREEN`](screen.md), [`_COPYIMAGE`](_copyimage.md), [`_WIDTH`](_width.md).
