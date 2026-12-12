# _FONT

`_FONT handle` chooses the font text is drawn in: 8, 14 or 16 for a built-in font, or a handle from `_LOADFONT`.
`_FONT` as a function gives the current one.

## Syntax

```text
_FONT handle[, image]
handle = _FONT[(image)]
```

## Behavior

A new image uses font 16. After `_FONT 8`, `_FONT` is 8.
<!-- src: language/fonts "Built-in fonts"; tests\reference\examples\_font_1 -->

Left out, the image is `_DEST` ([Handles](../chapters/images.md#handles)).
<!-- src: verification\v82_n1_image_handles -->

The built-in fonts 8, 14 and 16 need no font file.
<!-- src: language/fonts "Built-in fonts" -->

The built-in fonts 9, 15 and 17 are 8, 14 and 16 at double width. They work on a text screen only: on a
graphics image `_FONT 9` raises error 5. `_FONTWIDTH` and `_FONTHEIGHT` take only 8, 14, 16 and a loaded font:
`_FONTWIDTH(9)` raises error 258.
<!-- src: verification\v82_f1_loadfont_options; read: libqb\internal\c\libqb.cpp:4281-4295; read: libqb\internal\c\libqb-cpp\fonts.cpp:483-496; read: libqb\internal\c\libqb-cpp\fonts.cpp:549-574 -->

A text screen takes a loaded font only if it was loaded with `MONOSPACE`, or with `AUTOMONO` from a font of fixed
width. Another loaded font raises error 5 there.
<!-- src: verification\v82_f1_loadfont_options; read: libqb\internal\c\libqb-cpp\fonts.cpp:498-502 -->

## Errors

- A form QB64pe rejects is a compile error, for example:
  - `_FONT`: "this `_FONT` statement matches none of its forms".
  - `_FONT 1, 2, 3`: "this `_FONT` statement matches none of its forms".
  - `PRINT _FONT(1, 2)`: "`_FONT` takes 0 or 1 arguments".
  <!-- src: language/fonts "Forms of the font built-ins"; verification\v31_x52_font_bare; verification\v31_x53_font_three; verification\v31_x54_font_fn_two -->
- A font number that is neither built in nor loaded, such as 10 to 13, raises error 258.
  <!-- src: verification\v82_f1_loadfont_options -->
- A handle of no image, such as a freed one, raises error 258.
  <!-- src: verification\v82_n1_image_handles -->

## Availability

<!-- begin generated: availability -->
Supported. All 10 programs that use it compile (call-site programs, examples and probes).
<!-- end generated -->

## Example

<!-- begin generated: example:_font_1 -->
```qb64
img& = _NEWIMAGE(100, 40, 32)
_DEST img&
f0 = _FONT
_FONT 8
f8 = _FONT
_DEST _CONSOLE
PRINT "The default font is"; f0; "and after _FONT 8 it is"; f8
END
```

Output:

```text
The default font is 16 and after _FONT 8 it is 8 

Press any key to continue
```
<!-- end generated -->

## See also

[`_LOADFONT`](_loadfont.md), [`_FONTWIDTH`](_fontwidth.md), [`_PRINTSTRING`](_printstring.md).
