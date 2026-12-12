$STRINGS:UTF8
' INKEY$ in a UTF-8 program gives a typed character's UTF-8 bytes in one call, whether or not code page 437 has
' it, and _SCREENPRINT types any character (OpenSpec change utf8-input; spec language/unicode-strings, "INKEY$
' gives a typed character's bytes" and "_SCREENPRINT types any character"). The program clicks its own window
' first, as screenprint_inkey does. QB64pe rejects $STRINGS (D-094): the recording is a reviewed output.
SCREEN _NEWIMAGE(320, 200, 32)
_DELAY 1
OPEN "out.txt" FOR OUTPUT AS #1
_SCREENCLICK _SCREENX + 100, _SCREENY + 100
_DELAY 0.3
DO WHILE _MOUSEINPUT: LOOP

_SCREENPRINT "é東€a" + CHR$(0) + CHR$(75) + CHR$(13)
t# = TIMER
DO
    k$ = INKEY$
    IF k$ <> "" THEN
        PRINT #1, "key:"; LEN(k$);
        FOR i = 1 TO LEN(k$)
            PRINT #1, ASC(k$, i);
        NEXT
        PRINT #1, ""
    END IF
    _LIMIT 100
LOOP UNTIL k$ = CHR$(13) OR TIMER - t# > 5
CLOSE #1
SYSTEM
