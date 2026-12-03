' Wait for a key, then say which one it was. Esc ends.
DIM k AS STRING

PRINT "Press any key."
DO
    k = INKEY$
    _LIMIT 30
LOOP WHILE k = ""

IF LEN(k) = 1 THEN
    PRINT "You pressed "; k; ", character code"; ASC(k)
ELSE
    PRINT "You pressed a special key, code"; ASC(k, 2)
END IF

PRINT "Press Esc to end."
DO
    _LIMIT 30
LOOP UNTIL INKEY$ = CHR$(27)
SYSTEM
