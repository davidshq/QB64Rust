' Screen program (studies/58, R4): what INKEY$ gives for keys typed with Shift, Ctrl or Alt held, against the
' table docs/reference/appendix-keys.md is written from (libqb's keyboard_scancode_lookup_table). Each code is
' printed as a number, or as 0 and the second byte for two bytes, until 14 have come.
PRINT "INKEY$ with modifiers"
DEF SEG = 0: POKE 1264, (PEEK(1264) + 1) AND 255: DEF SEG
n = 0
DO
    k$ = INKEY$
    IF LEN(k$) = 2 THEN
        PRINT "0,"; ASC(k$, 2); " ";
        n = n + 1
    ELSEIF LEN(k$) = 1 THEN
        PRINT ASC(k$); " ";
        n = n + 1
    END IF
    _LIMIT 500
LOOP UNTIL n = 14
PRINT
PRINT "done"
SYSTEM
