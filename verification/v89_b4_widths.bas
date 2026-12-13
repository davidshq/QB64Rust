$STRINGS:UTF8
$CONSOLE
$SCREENHIDE
' Verification (2026-12-09): widths count characters in a UTF-8 program (OpenSpec change utf8-screen, spec
' language/unicode-strings, "Widths count characters": "A text screen", "A fixed-width font" and "A full row"; and
' "What keeps counting bytes": "Length and width differ").
' _PRINTWIDTH on the text screen and in SCREEN 12, and 79 letters and an accent fill the 80 columns of the text
' screen: the item fits, so the accent is in row 1, column 80. CSRLIN then gives 2, since the cursor is held at the
' right edge, as in the code page 437 program v89_b6_full_row_twin. QB64pe rejects the first line; this program
' is judged by its output in tests\verification\diverged\.
SCREEN 0
w0 = _PRINTWIDTH("é")
w1 = _PRINTWIDTH("日本é")
CLS: LOCATE 1, 1: PRINT STRING$(79, "a"); "é";
row = CSRLIN
s = SCREEN(1, 80): t = SCREEN(2, 1)
SCREEN 12
w2 = _PRINTWIDTH("éé")
_DEST _CONSOLE
PRINT "length and width:"; LEN("é"); w0
PRINT "text screen:"; w1
PRINT "full row:"; row; s; t
PRINT "SCREEN 12:"; w2
SYSTEM
