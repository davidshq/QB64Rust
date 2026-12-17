$CONSOLE:ONLY
' Verification (2026-12-15): whole arrays are copies, the language extension PARAMS (OpenSpec change
' parameter-passing). QB64pe rejects the $EXTENSIONS line, so this program is judged by its diverged output. Its
' twin v97_e2_arrays_twin copies each array by hand into a local array, and QB64pe records it; the two print
' the same.
$EXTENSIONS:PARAMS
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
' BYREF shares the caller's array.
Share BYREF fixed(): PRINT fixed(1)
SYSTEM

SUB Change (a() AS LONG)
    a(2) = 99
    PRINT a(2); LBOUND(a); UBOUND(a)
END SUB

SUB Cells (s() AS STRING)
    s(1, 2) = "changed"
    PRINT s(1, 2); UBOUND(s, 1); UBOUND(s, 2)
END SUB

SUB Recs (r() AS Rec)
    r(1).n = 0: r(1).s = "zero"
    PRINT r(1).n; r(1).s
END SUB

SUB Padded (s() AS STRING * 3)
    s(1) = "xyz"
    PRINT s(1)
END SUB

SUB Grow (a() AS LONG)
    REDIM _PRESERVE a(1 TO 10) AS LONG
    PRINT UBOUND(a); a(2)
END SUB

SUB Empty (a() AS LONG)
    PRINT LEN(a());
    REDIM a(5) AS LONG
    PRINT UBOUND(a)
END SUB

SUB SeeShared (a() AS LONG)
    g(1) = 50
    PRINT a(1);
    a(1) = 7
    PRINT g(1)
END SUB

FUNCTION Total& (a() AS LONG)
    a(3) = 100
    Total = a(2) + a(3)
END FUNCTION

SUB Deep (a() AS LONG, n AS LONG)
    IF n = 0 THEN EXIT SUB
    a(3) = a(3) + 1
    Deep a(), n - 1
    PRINT a(3);
END SUB

SUB Share (BYREF a() AS LONG)
    a(1) = -1
END SUB

SUB Member (a() AS INTEGER)
    a(2) = 99
    PRINT a(2); LBOUND(a); UBOUND(a)
END SUB
