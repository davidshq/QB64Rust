$STRINGS:UTF8
$CONSOLE
$SCREENHIDE
' Verification (2026-12-10): a UTF-8 program draws Z with a caron and e with an acute accent by _PRINTSTRING with
' arial.ttf, a font loaded with _LOADFONT, in SCREEN 12 (OpenSpec change utf8-screen, spec
' language/unicode-strings, "_PRINTSTRING"). The text is drawn white on red over a black screen, so the width
' drawn is the last column that is not black, plus 1. It prints that width, _PRINTWIDTH of the two characters,
' and the sum of _PRINTWIDTH of each. Needs Windows' arial.ttf. QB64pe rejects the first line; this program is
' judged by its output in tests\verification\diverged\.
SCREEN 12
g& = _LOADFONT("arial.ttf", 20)
_FONT g&
_PRINTMODE _FILLBACKGROUND
COLOR 15, 4
_PRINTSTRING (0, 0), "Žé"
drawn = 0
FOR y = 0 TO 19
    FOR x = 0 TO 99
        IF POINT(x, y) <> 0 AND x + 1 > drawn THEN drawn = x + 1
    NEXT
NEXT
both = _PRINTWIDTH("Žé")
each = _PRINTWIDTH("Ž") + _PRINTWIDTH("é")
_DEST _CONSOLE
PRINT drawn; both; each
PRINT drawn = both; both = each
SYSTEM
