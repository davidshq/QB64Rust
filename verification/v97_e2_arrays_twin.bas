$CONSOLE:ONLY
' Verification (2026-12-15): the twin of v97_e1_arrays in plain QB64 (OpenSpec change parameter-passing): each
' procedure copies the array it is passed into a local array by hand and works on that.
' QB64pe records it; v97_e1 must print the same.
TYPE Holder
    v(1 TO 3) AS INTEGER
END TYPE
TYPE Rec
    n AS LONG
    s AS STRING
END TYPE
DIM SHARED g(1 TO 2) AS LONG
DIM fixed(1 TO 3) AS LONG
REDIM grid(0 TO 2, 1 TO 2) AS STRING
DIM rs(2) AS Rec
DIM fs(2) AS STRING * 3
DIM h AS Holder
REDIM gone(0) AS LONG
ERASE gone
fixed(2) = 5: grid(1, 2) = "x": rs(1).n = 7: rs(1).s = "r": fs(1) = "abc": g(1) = 1: h.v(2) = 20
' A change to an element stays in the copy; the copy has the caller's bounds.
Change fixed(): PRINT fixed(2); LBOUND(fixed); UBOUND(fixed)
Cells grid(): PRINT grid(1, 2); UBOUND(grid, 1); UBOUND(grid, 2)
Recs rs(): PRINT rs(1).n; rs(1).s
Padded fs(): PRINT fs(1)
Member h.v(): PRINT h.v(2)
' REDIM of the copy leaves the caller's array as it was.
Grow fixed(): PRINT UBOUND(fixed); fixed(2)
' An array that is not allocated arrives not allocated.
Empty gone(): PRINT LEN(gone())
' A change to the caller's array during the call does not reach the copy.
SeeShared g(): PRINT g(1)
' A FUNCTION copies too.
PRINT Total(fixed()); fixed(3)
' Each level of a recursion has its own copy.
Deep fixed(), 3: PRINT fixed(3)
' Shared on purpose.
Share fixed(): PRINT fixed(1)
SYSTEM

SUB Change (src() AS LONG)
    REDIM a(LBOUND(src) TO UBOUND(src)) AS LONG
    FOR i = LBOUND(src) TO UBOUND(src): a(i) = src(i): NEXT
    a(2) = 99
    PRINT a(2); LBOUND(a); UBOUND(a)
END SUB

SUB Cells (src() AS STRING)
    REDIM s(LBOUND(src, 1) TO UBOUND(src, 1), LBOUND(src, 2) TO UBOUND(src, 2)) AS STRING
    FOR i = LBOUND(src, 1) TO UBOUND(src, 1)
        FOR j = LBOUND(src, 2) TO UBOUND(src, 2): s(i, j) = src(i, j): NEXT
    NEXT
    s(1, 2) = "changed"
    PRINT s(1, 2); UBOUND(s, 1); UBOUND(s, 2)
END SUB

SUB Recs (src() AS Rec)
    REDIM r(LBOUND(src) TO UBOUND(src)) AS Rec
    FOR i = LBOUND(src) TO UBOUND(src): r(i) = src(i): NEXT
    r(1).n = 0: r(1).s = "zero"
    PRINT r(1).n; r(1).s
END SUB

SUB Padded (src() AS STRING * 3)
    REDIM s(LBOUND(src) TO UBOUND(src)) AS STRING * 3
    FOR i = LBOUND(src) TO UBOUND(src): s(i) = src(i): NEXT
    s(1) = "xyz"
    PRINT s(1)
END SUB

SUB Grow (src() AS LONG)
    REDIM a(LBOUND(src) TO UBOUND(src)) AS LONG
    FOR i = LBOUND(src) TO UBOUND(src): a(i) = src(i): NEXT
    REDIM _PRESERVE a(1 TO 10) AS LONG
    PRINT UBOUND(a); a(2)
END SUB

SUB Empty (src() AS LONG)
    PRINT LEN(src());
    REDIM a(5) AS LONG
    PRINT UBOUND(a)
END SUB

SUB SeeShared (src() AS LONG)
    REDIM a(LBOUND(src) TO UBOUND(src)) AS LONG
    FOR i = LBOUND(src) TO UBOUND(src): a(i) = src(i): NEXT
    g(1) = 50
    PRINT a(1);
    a(1) = 7
    PRINT g(1)
END SUB

FUNCTION Total& (src() AS LONG)
    REDIM a(LBOUND(src) TO UBOUND(src)) AS LONG
    FOR i = LBOUND(src) TO UBOUND(src): a(i) = src(i): NEXT
    a(3) = 100
    Total = a(2) + a(3)
END FUNCTION

SUB Deep (src() AS LONG, n AS LONG)
    IF n = 0 THEN EXIT SUB
    REDIM a(LBOUND(src) TO UBOUND(src)) AS LONG
    FOR i = LBOUND(src) TO UBOUND(src): a(i) = src(i): NEXT
    a(3) = a(3) + 1
    Deep a(), n - 1
    PRINT a(3);
END SUB

SUB Share (a() AS LONG)
    a(1) = -1
END SUB

SUB Member (src() AS INTEGER)
    REDIM a(LBOUND(src) TO UBOUND(src)) AS INTEGER
    FOR i = LBOUND(src) TO UBOUND(src): a(i) = src(i): NEXT
    a(2) = 99
    PRINT a(2); LBOUND(a); UBOUND(a)
END SUB
