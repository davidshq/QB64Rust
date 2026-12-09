$CONSOLE:ONLY
' Verification (2026-12-07): the array twin of v85_d5's Add, Count and Sort (OpenSpec change lists-and-maps, spec
' language/collections "Adding and removing a list's items", "Asking a list", "Sorting a list"). Add is REDIM
' _PRESERVE and a store, Count is UBOUND + 1, and Sort is an insertion sort by `<`, which keeps equal elements in
' their order: what `<` says of "pear", "Apple" and "fig", and of numbers.
REDIM s(-1 TO -1) AS STRING
AddStr s(), "pear"
AddStr s(), "Apple"
AddStr s(), "fig"
PRINT UBOUND(s) + 1
FOR i = 1 TO UBOUND(s)
    v$ = s(i): j = i - 1
    DO WHILE j >= 0
        IF NOT v$ < s(j) THEN EXIT DO
        s(j + 1) = s(j): j = j - 1
    LOOP
    s(j + 1) = v$
NEXT
PRINT s(0); " "; s(1); " "; s(2)
DIM d(3) AS DOUBLE
d(0) = 2.5: d(1) = -1: d(2) = 2.5: d(3) = 0
FOR i = 1 TO 3
    v# = d(i): j = i - 1
    DO WHILE j >= 0
        IF NOT v# < d(j) THEN EXIT DO
        d(j + 1) = d(j): j = j - 1
    LOOP
    d(j + 1) = v#
NEXT
PRINT d(0); d(1); d(2); d(3)
SYSTEM

SUB AddStr (a() AS STRING, v AS STRING)
    IF UBOUND(a) < 0 THEN
        REDIM a(0) AS STRING
    ELSE
        REDIM _PRESERVE a(UBOUND(a) + 1) AS STRING
    END IF
    a(UBOUND(a)) = v
END SUB
