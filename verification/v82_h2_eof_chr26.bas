$CONSOLE:ONLY
' CHR$(26) in a file read FOR INPUT, FOR BINARY and FOR RANDOM (studies/58, R3): where EOF turns -1 and what
' LINE INPUT, INPUT and INPUT$ read.
DIM SHARED e AS INTEGER
ON ERROR GOTO handler
f$ = "v82_h2.tmp"

PRINT "CHR$(26) in the middle, FOR INPUT, LINE INPUT"
Make f$, "one" + CHR$(13) + CHR$(10) + "tw" + CHR$(26) + "o" + CHR$(13) + CHR$(10) + "three" + CHR$(13) + CHR$(10)
OPEN f$ FOR INPUT AS #1
n = 0
DO UNTIL EOF(1) OR n > 5
    LINE INPUT #1, l$
    n = n + 1
    PRINT "["; l$; "] EOF"; EOF(1)
LOOP
e = 0: LINE INPUT #1, l$: PRINT "one more LINE INPUT: error"; e
CLOSE #1

PRINT "INPUT # of numbers"
Make f$, "1, 2" + CHR$(26) + ", 3"
OPEN f$ FOR INPUT AS #1
n = 0
DO UNTIL EOF(1) OR n > 5
    INPUT #1, v
    n = n + 1
    PRINT v; "EOF"; EOF(1)
LOOP
CLOSE #1

PRINT "INPUT$"
Make f$, "ab" + CHR$(26) + "cd"
OPEN f$ FOR INPUT AS #1
e = 0: x$ = INPUT$(5, #1)
PRINT "INPUT$(5): error"; e; " length"; LEN(x$); " EOF"; EOF(1); " codes";
FOR k = 1 TO LEN(x$): PRINT ASC(x$, k);: NEXT
PRINT
CLOSE #1

PRINT "CHR$(26) first"
Make f$, CHR$(26) + "abc"
OPEN f$ FOR INPUT AS #1
PRINT "EOF at once"; EOF(1); " LOF"; LOF(1)
CLOSE #1

PRINT "FOR BINARY"
Make f$, "ab" + CHR$(26) + "cd"
OPEN f$ FOR BINARY AS #1
r$ = ""
DO
    GET #1, , c~%%
    IF EOF(1) THEN EXIT DO
    r$ = r$ + LTRIM$(STR$(c~%%)) + " "
LOOP
PRINT "bytes "; r$
CLOSE #1
KILL f$
SYSTEM

handler:
e = ERR
RESUME NEXT

SUB Make (n$, t$)
    OPEN n$ FOR OUTPUT AS #9
    PRINT #9, t$;
    CLOSE #9
END SUB
