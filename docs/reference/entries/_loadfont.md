# _LOADFONT

`_LOADFONT(name$, size)` loads a font file and gives a handle for `_FONT`. `_FREEFONT` frees it.

## Syntax

```text
handle = _LOADFONT(name$, size[, options$][, index])
_FREEFONT handle
```

## Behavior

On Windows, a bare name is looked for in the font folders libqb searches, the user's and the system's. The options and
the index are taken as libqb takes them, and text drawn in the font is what QB64pe's program draws.
<!-- src: language/fonts "Fonts loaded from Windows" -->

`_FREEFONT` frees the font.
<!-- src: language/fonts "Fonts loaded from Windows" -->

`_LOADFONT` gives the font's handle, 32 or more, or 0 when the file is not there or is no font.
<!-- src: verification\v82_f1_loadfont_options; verification\v31_d_fonts -->

The options string holds words, in any letter case, anywhere in it:

| Word | What it does |
|---|---|
| `MONOSPACE` | Every character takes the width of `W`, so `_FONTWIDTH` gives it: 19 for Arial at 20 pixels. Without it, `_FONTWIDTH` gives 0, even for Courier New |
| `AUTOMONO` | `MONOSPACE` if the font is one of fixed width: 12 for Courier New at 20 pixels, but 0 for Arial |
| `DONTBLEND` | Draw the text without anti-aliasing: every pixel is the text's color or the background's |
| `UNICODE` | Take the text's codes as Unicode code points, not as code page 437 |
| `MEMORY` | The first argument holds the font file's bytes, not a file name |
<!-- src: verification\v82_f1_loadfont_options; read: libqb\internal\c\libqb-cpp\fonts.cpp:366-396; read: libqb\internal\c\parts\video\font\font.cpp:678-701 -->

Other words, such as `BOLD`, `ITALIC` and `UNDERLINE`, are ignored: the text keeps the same width.
<!-- src: verification\v82_f1_loadfont_options -->

The index picks a font of a collection (`.ttc`): 0 is the first, 1 the second, and an index below 0 is 0. An index
past the last font gives 0. FreeType reads the file, so TrueType, OpenType, collections and Windows' bitmap
fonts (`.fon`) all load.
<!-- src: verification\v82_f1_loadfont_options; read: libqb\internal\c\parts\video\font\font.cpp:651-660 -->

`_FREEFONT` of a built-in font raises error 258, and of a font an image uses error 5.
<!-- src: verification\v82_f1_loadfont_options; read: libqb\internal\c\libqb-cpp\fonts.cpp:627-652 -->

## Errors

- A form QB64pe rejects is a compile error, for example:
  - `_FREEFONT`: "this `_FREEFONT` statement matches none of its forms".
  - `_FREEFONT 1, 2`: "this `_FREEFONT` statement matches none of its forms".
  - `l = _LOADFONT("cour.ttf")`: "`_LOADFONT` takes 2 to 4 arguments".
  <!-- src: language/fonts "Forms of the font built-ins"; verification\v31_x55_freefont_bare; verification\v31_x56_freefont_two; verification\v31_x68_loadfont_one -->
- A size below 1 raises error 5, and `_LOADFONT` gives 0.
  <!-- src: verification\v82_f1_loadfont_options -->

## Availability

<!-- begin generated: availability -->
Supported. All 12 programs that use it compile (call-site programs, examples and probes).
<!-- end generated -->

<!-- probe: f& = _LOADFONT("arial.ttf", 20) : IF f& > 0 THEN _FREEFONT f& -->

## See also

[`_FONT`](_font.md), [`_UPRINTSTRING`](_uprintstring.md).
