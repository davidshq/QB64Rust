' Shows what INKEY$, _KEYHIT and _KEYDOWN each give for the same keys: a letter, an arrow key, and an arrow key
' held down. Each has a column of its own, in the order it gave them.
CONST RIGHT_ARROW = 19712
DIM k AS STRING
DIM hit AS LONG
DIM held AS LONG
DIM wasHeld AS LONG
DIM rowInkey AS LONG
DIM rowHit AS LONG
DIM rowDown AS LONG
DIM seenHeld AS LONG

PRINT "Press a, then the up arrow key, then hold the right arrow key and let it go."
LOCATE 3, 1: PRINT "INKEY$ gave"
LOCATE 3, 28: PRINT "_KEYHIT gave"
LOCATE 3, 55: PRINT "_KEYDOWN(19712) became"
rowInkey = 5
rowHit = 5
rowDown = 5
DO
    _LIMIT 30
    k = INKEY$
    IF k <> "" THEN
        LOCATE rowInkey, 1: PRINT Describe$(k)
        rowInkey = rowInkey + 1
    END IF
    DO
        hit = _KEYHIT
        IF hit <> 0 THEN
            LOCATE rowHit, 28: PRINT hit
            rowHit = rowHit + 1
        END IF
    LOOP UNTIL hit = 0
    held = _KEYDOWN(RIGHT_ARROW)
    IF held <> wasHeld THEN
        LOCATE rowDown, 55: PRINT held
        rowDown = rowDown + 1
        wasHeld = held
        IF held THEN seenHeld = -1
    END IF
LOOP UNTIL seenHeld AND held = 0
' The key's last code may come a moment after _KEYDOWN sees it lifted.
_DELAY 0.2
DO
    hit = _KEYHIT
    IF hit <> 0 THEN
        LOCATE rowHit, 28: PRINT hit
        rowHit = rowHit + 1
    END IF
LOOP UNTIL hit = 0
SYSTEM

' Writes what INKEY$ gave so it can be read: a character in quotes, or CHR$(0) and the second character for a key
' that has no character of its own, such as an arrow key.
FUNCTION Describe$ (k AS STRING)
    IF ASC(k) = 0 THEN
        Describe$ = "CHR$(0) + " + CHR$(34) + MID$(k, 2) + CHR$(34)
    ELSE
        Describe$ = CHR$(34) + k + CHR$(34)
    END IF
END FUNCTION
