# _PRINTSTRING

`_PRINTSTRING (x, y), text$` draws text at a pixel position, in the current font. `_PRINTWIDTH` gives the width the
text takes.

## Syntax

```text
_PRINTSTRING [STEP](x, y), text$[, image]
width = _PRINTWIDTH(text$[, image])
```

## Behavior

`_PRINTSTRING (2, 2), "Hi"` draws the two characters with their top left at (2, 2), and `_PRINTWIDTH("Hi")` is 16 in
font 16.
<!-- src: language/fonts "Built-in fonts"; tests\reference\examples\_printstring_1 -->

On a text image, such as `SCREEN 0`, `_PRINTWIDTH` gives the text's length in characters, its `LEN`:
`_PRINTWIDTH("Hello there")` is 11.
<!-- src: verification\v82_r1_mode_effects -->

In a program whose strings are UTF-8 (`$STRINGS:UTF8`), `_PRINTSTRING` and `_PRINTWIDTH` read the string as
characters. A font loaded with `_LOADFONT` draws each character's own glyph, and `_PRINTWIDTH("Žé")` is the sum
of the two glyphs' widths. A built-in font draws a character's code page 437 glyph, and `?` for a character that
code page 437 lacks, such as `日`. `_PRINTWIDTH` counts characters: `_PRINTWIDTH("日本é")` is 3 in `SCREEN 0`,
and `_PRINTWIDTH("éé")` is 16 in `SCREEN 12`.
<!-- src: verification\v89_c4_printstring_width; verification\v89_c2_loaded_font_accent; verification\v89_c5_printstring_builtin; verification\v89_b4_widths -->

With `STEP`, the point counts from the image's last point, as in `PSET STEP`: after `PSET (100, 0)`,
`_PRINTSTRING STEP(4, 4), t$` draws from (104, 4). The last point is set by the drawing statements and by
`_PRINTSTRING` itself. QB64pe draws from (4, 4), the offset itself (`DIVERGENCES-QB64PE.md` D-096).
<!-- src: verification\v90_a1_printstring_step; read: libqb\internal\c\libqb-cpp\fonts.cpp:39-50 -->

Left out, the image is `_DEST` ([Handles](../chapters/images.md#handles)).
<!-- src: verification\v82_n1_image_handles -->

## Errors

- A form QB64pe rejects is a compile error, for example:
  - `_PRINTSTRING "a"`: "this `_PRINTSTRING` statement matches none of its forms".
  - `_PRINTSTRING (1, 2), 5`: "argument 3 of `_PRINTSTRING` needs a string".
  - `_PRINTSTRING (1, 2)`: "this `_PRINTSTRING` statement matches none of its forms".
  <!-- src: language/fonts "Forms of the font built-ins"; verification\v31_x57_printstring_no_coords; verification\v31_x58_printstring_number_text; verification\v31_x59_printstring_no_text -->
- A handle of no image, such as a freed one, raises error 258.
  <!-- src: verification\v82_n1_image_handles -->

## Availability

<!-- begin generated: availability -->
Supported. All 11 programs that use it compile (call-site programs, examples and probes).
<!-- end generated -->

## Example

<!-- begin generated: example:_printstring_1 -->
```qb64
img& = _NEWIMAGE(60, 20, 32)
_DEST img&
_PRINTSTRING (2, 2), "Hi"
w = _PRINTWIDTH("Hi")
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

[`_UPRINTSTRING`](_uprintstring.md), [`_FONT`](_font.md), [`_PRINTMODE`](_printmode.md).
