# _UPRINTSTRING

`_UPRINTSTRING (x, y), text$` draws Unicode text at a pixel position. `_UPRINTWIDTH` gives the width it takes.

## Syntax

```text
_UPRINTSTRING (x, y), text$[, maxwidth][, utfencoding][, font][, image]
width = _UPRINTWIDTH(text$[, utfencoding][, font])
```

## Behavior

It draws and measures text as libqb does: `"Hi"` in the default font is 16 pixels wide.
<!-- src: language/fonts "Unicode text and the print mode"; tests\reference\examples\_uprintstring_1 -->

The optional arguments:
- `maxwidth`: only the characters that fit whole within this many pixels from `x` are drawn. Left out, all are
  drawn; 0 or below draws nothing.
  <!-- src: verification\v82_k1_uprint_arguments; read: libqb\internal\c\parts\video\font\font.cpp:1045-1052; read: libqb\internal\c\parts\video\font\font.cpp:1186 -->
- `utfencoding`: how `text$` is read. 0, the default, is code page 437, one byte a character. 8 is UTF-8, 16 is
  UTF-16 and 32 is UTF-32; the last two are little-endian. A UTF-16 text that starts with the bytes `FF FE` or `FE FF` is read
  in that byte order, and those two bytes are not drawn. Any other number raises error 5.
  <!-- src: verification\v82_k1_uprint_arguments; read: libqb\internal\c\parts\video\font\font.cpp:1054-1062; read: libqb\internal\c\libqb\include\unicode.h:55-78 -->
- `font`: a font handle, as `_LOADFONT` gives, or a built-in font 8, 9, 14, 15, 16 or 17. Left out, it is the
  image's font. A handle of no font raises error 258.
  <!-- src: verification\v82_k1_uprint_arguments; read: libqb\internal\c\parts\video\font\font.cpp:1081-1091 -->
- `image`: the image drawn on. Left out, it is `_DEST` ([Handles](../chapters/images.md#handles)).
  <!-- src: verification\v82_k1_uprint_arguments; read: libqb\internal\c\parts\video\font\font.cpp:1064-1069 -->

A text that is not valid in its encoding, as UTF-8 that stops inside a character or UTF-16 of an odd number of
bytes, draws nothing and has a width of 0. UTF-32 reads whole groups of 4 bytes, so 3 bytes are no character.
With a built-in font, `_UPRINTWIDTH` is the font's width times the number of characters: 24 for `"abc"` in font
8 or 14, and 48 in font 9, which is double width.
<!-- src: verification\v82_k1_uprint_arguments; read: libqb\internal\c\parts\video\font\font.cpp:929-991 -->

## Errors

- A form QB64pe rejects is a compile error, for example:
  - `_UPRINTSTRING (1, 2)`: "this `_UPRINTSTRING` statement matches none of its forms".
  - `_UPRINTSTRING STEP(1, 2), "a"`: "this `_UPRINTSTRING` statement matches none of its forms".
  - `_UPRINTSTRING (1, 2), "a", 1, 2, 3, 4, 5`: "this `_UPRINTSTRING` statement matches none of its forms".
  <!-- src: language/fonts "Forms of the font built-ins"; verification\v31_x63_uprintstring_no_text; verification\v31_x64_uprintstring_step; verification\v31_x65_uprintstring_eight -->
- `_UPRINTSTRING` on a text image raises error 5.
  <!-- src: verification\v82_k1_uprint_arguments -->
- When `_UPRINTSTRING` with an image argument raises an error, as for a text image or a handle of no font,
  `_DEST` is left on that image. A `PRINT` in the error handler then draws on the image. libqb puts `_DEST` back
  with `_DEST` itself, which does nothing while an error is pending.
  <!-- src: verification\v82_k1_uprint_arguments; read: libqb\internal\c\parts\video\font\font.cpp:1064-1088; read: libqb\internal\c\libqb.cpp:17734-17736 -->

## Availability

<!-- begin generated: availability -->
Supported. All 15 programs that use it compile (call-site programs, examples and probes).
<!-- end generated -->

## Example

<!-- begin generated: example:_uprintstring_1 -->
```qb64
img& = _NEWIMAGE(80, 30, 32)
_DEST img&
_UPRINTSTRING (2, 2), "Hi"
w = _UPRINTWIDTH("Hi")
_DEST _CONSOLE
PRINT "The text is"; w; "pixels wide and draws"; Lit&(img&); "white pixels."
END

FUNCTION Lit& (img&)
    _SOURCE img&
    n& = 0
    FOR y = 0 TO _HEIGHT(img&) - 1
        FOR x = 0 TO _WIDTH(img&) - 1
            IF POINT(x, y) = _RGB32(255, 255, 255) THEN n& = n& + 1
        NEXT x
    NEXT y
    Lit& = n&
END FUNCTION
```

Output:

```text
The text is 16 pixels wide and draws 64 white pixels.

Press any key to continue
```
<!-- end generated -->

## See also

[`_PRINTSTRING`](_printstring.md), [`_UFONTHEIGHT`](_ufontheight.md), [`_UCHARPOS`](_ucharpos.md).
