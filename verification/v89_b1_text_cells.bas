$STRINGS:UTF8
$CONSOLE
$SCREENHIDE
' Verification (2026-12-09): what a UTF-8 program's PRINT does on the text screen (OpenSpec change utf8-screen,
' spec language/unicode-strings, the scenarios of "Text on a screen is read as characters" and "The text screen
' stores code page 437 bytes"). Each line names the scenario and gives the numbers read back with POS, CSRLIN and
' SCREEN(row, column). QB64pe rejects the first line; this program is judged by its output in
' tests\verification\diverged\.
DIM r(1 TO 6) AS STRING
SCREEN 0

' The cursor moves one position a character.
CLS: PRINT "é─";
r(1) = "cursor:" + STR$(POS(0))

' Control characters still act: the carriage return starts row 2.
CLS: PRINT "é" + CHR$(13) + "b";
r(2) = "control:" + STR$(CSRLIN) + STR$(POS(0))

' An accent and a box line are stored as their code page 437 bytes.
CLS: PRINT "é─"
r(3) = "accent, box line:" + STR$(SCREEN(1, 1)) + STR$(SCREEN(1, 2)) + STR$(SCREEN(1, 3))

' A character outside code page 437 is stored as 63, one cell each.
CLS: PRINT "日本"
r(4) = "outside:" + STR$(SCREEN(1, 1)) + STR$(SCREEN(1, 2)) + STR$(SCREEN(1, 3))

' Half a character: the byte 195 alone is one character, stored as 63.
CLS: PRINT "a" + CHR$(195) + "b"
r(5) = "half:" + STR$(SCREEN(1, 2)) + STR$(SCREEN(1, 3))

' The smiling face, a symbol of code page 437, is stored as the byte 1 and does not act.
CLS: PRINT "☺x";
r(6) = "symbol:" + STR$(SCREEN(1, 1)) + STR$(SCREEN(1, 2)) + STR$(POS(0))

_DEST _CONSOLE
FOR i = 1 TO 6: PRINT r(i): NEXT
SYSTEM
