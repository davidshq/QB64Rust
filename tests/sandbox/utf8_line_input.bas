$STRINGS:UTF8
' LINE INPUT and INPUT in a UTF-8 program take typed characters, echo them as PRINT draws them, and backspace
' removes a whole character; INPUT$(n) from the keyboard counts keys (OpenSpec change utf8-input; spec
' language/unicode-strings, "INPUT and LINE INPUT take typed characters" and "INPUT$ from the keyboard counts
' keys"). The keys are typed before each statement reads them. QB64pe rejects $STRINGS (D-094): the recording is
' a reviewed output.
_DELAY 1
OPEN "out.txt" FOR OUTPUT AS #1
_SCREENCLICK _SCREENX + 100, _SCREENY + 100
_DELAY 0.3
DO WHILE _MOUSEINPUT: LOOP

' Josè, a backspace over è, then é: José, 5 bytes; the echo's fourth cell holds code page 437's é, 130.
_SCREENPRINT "Josè" + CHR$(8) + "é" + CHR$(13)
LINE INPUT n$
PRINT #1, "name:"; LEN(n$); n$ = "José"; SCREEN(1, 4); SCREEN(1, 5)

' A backspace over é: ab.
_SCREENPRINT "aé" + CHR$(8) + "b" + CHR$(13)
LINE INPUT n$
PRINT #1, "ab:"; LEN(n$); n$ = "ab"

' é is no digit, so INPUT removes it: 12.
_SCREENPRINT "1é2" + CHR$(13)
INPUT x
PRINT #1, "number:"; x

' Two keys: é and a, 3 bytes.
_SCREENPRINT "éa"
k$ = INPUT$(2)
PRINT #1, "keys:"; LEN(k$);
FOR i = 1 TO LEN(k$)
    PRINT #1, ASC(k$, i);
NEXT
PRINT #1, ""
CLOSE #1
SYSTEM
