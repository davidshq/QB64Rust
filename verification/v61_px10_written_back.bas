$CONSOLE:ONLY
' Verification (D-124): a plain variable passed to a parameter whose address is taken holds what the SUB writes
' through the address: a main-module, shared, implicit, local, STATIC and passed-on one, a local of each level of a
' recursion and one of a FUNCTION; a string and a fixed-length string; and an old mouse routine's form, the
' parameters passed on to CALL ABSOLUTE. The number in each text is the value expected.
DIM SHARED code(6) AS INTEGER
DIM SHARED g AS INTEGER
DIM x AS INTEGER, other AS INTEGER, f AS STRING * 3
x = 5: g = 5: other = 5
setit x: PRINT "main 7:"; x
setit g: PRINT "shared 7:"; g
setit y%: PRINT "implicit 7:"; y%
passon x: PRINT "passed on 8:"; x
inlocal
levels 3
instatic
instatic
PRINT "in a FUNCTION 7:"; infunction%
s$ = "abc"
first s$: PRINT "string Xbc: "; s$
f = "abc"
first f: PRINT "fixed Xbc: "; f
length s$
length f
DEF SEG = VARSEG(code(0))
FOR i = 0 TO 13
    READ b
    POKE VARPTR(code(0)) + i, b
NEXT
DEF SEG
v% = 1
driver v%: PRINT "ABSOLUTE 1234:"; v%
PRINT "untouched 5:"; other
SYSTEM
' push bp; mov bp,sp; mov bx,[bp+6]; mov word [bx],1234; pop bp; retf 2
DATA &H55,&H8B,&HEC,&H8B,&H5E,&H06,&HC7,&H07,&HD2,&H04,&H5D,&HCA,&H02,&H00

SUB setit (p AS INTEGER)
    DEF SEG = VARSEG(p)
    POKE VARPTR(p), 7
    POKE VARPTR(p) + 1, 0
    DEF SEG
END SUB

SUB passon (p AS INTEGER)
    setit p
    p = p + 1
END SUB

SUB inlocal
    DIM q AS INTEGER
    q = 5
    setit q
    PRINT "local 7:"; q
END SUB

SUB levels (n AS INTEGER)
    DIM q AS INTEGER
    q = n
    IF n > 1 THEN levels n - 1
    PRINT "level"; n; "holds"; q;
    setit q
    PRINT "then 7:"; q
END SUB

SUB instatic
    STATIC c AS INTEGER
    PRINT "static 0, then 8:"; c
    setit c
    c = c + 1
END SUB

FUNCTION infunction%
    DIM r AS INTEGER
    setit r
    infunction% = r
END FUNCTION

SUB first (t$)
    DEF SEG = VARSEG(t$)
    POKE SADD(t$), 88
    DEF SEG
END SUB

SUB length (t$)
    DEF SEG = VARSEG(t$)
    PRINT "length 3 in the descriptor:"; PEEK(VARPTR(t$)) + 256 * PEEK(VARPTR(t$) + 1)
    DEF SEG
END SUB

SUB driver (a%)
    DEF SEG = VARSEG(code(0))
    CALL ABSOLUTE(a%, VARPTR(code(0)))
    DEF SEG
END SUB
