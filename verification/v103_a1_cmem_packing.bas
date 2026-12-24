$CONSOLE:ONLY
' Verification (D-125): strings freed in conventional memory give their bytes back when a number, a value passed to
' a parameter whose address is taken, a fixed-length string or a string's descriptor needs them.
' Each loop frees more than 64 KB of strings, with one string of the main module kept there throughout.
DIM SHARED keep AS STRING
DIM SHARED fixed AS STRING * 9
keep = "kept"
x& = SADD(keep)
fixed = "fixed"
x& = VARPTR(fixed)
FOR size% = 1 TO 41 STEP 4
    FOR n% = 1 TO 20000
        strings size%
        numbers
    NEXT
NEXT
PRINT "numbers after strings: "; keep
FOR n% = 1 TO 20000
    strings 5
    values
NEXT
PRINT "values passed after strings: "; keep
FOR n% = 1 TO 20000
    strings 5
    fixeds
NEXT
PRINT "fixed-length strings after strings: "; keep
FOR n% = 1 TO 20000
    copied fixed
NEXT
PRINT "copies of a fixed-length string: "; keep; " "; fixed
DEF SEG = VARSEG(keep)
PRINT "the kept string's address: ";
FOR i% = 0 TO 3
    PRINT CHR$(PEEK(SADD(keep) + i%));
NEXT
PRINT
SYSTEM

SUB strings (size%)
    s$ = STRING$(size%, "a")
    x& = SADD(s$)
END SUB

SUB numbers
    DIM a AS DOUBLE, b AS DOUBLE, c AS DOUBLE
    x& = VARPTR(a) + VARPTR(b) + VARPTR(c)
    IF a + b + c <> 0 THEN PRINT "not zero"
    a = 1: b = 2: c = 3
END SUB

SUB values
    addresses 1, 2, 3
END SUB

SUB addresses (a AS DOUBLE, b AS DOUBLE, c AS DOUBLE)
    x& = VARPTR(a) + VARPTR(b) + VARPTR(c)
    IF a + b * 10 + c * 100 <> 321 THEN PRINT "wrong value"
END SUB

SUB fixeds
    DIM f AS STRING * 30
    f = "abc"
    x& = VARPTR(f)
END SUB

SUB copied (t$)
    IF RTRIM$(t$) <> "fixed" THEN PRINT "wrong copy"
END SUB
