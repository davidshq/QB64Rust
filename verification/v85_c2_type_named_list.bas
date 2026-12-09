$CONSOLE:ONLY
' Verification (2026-12-07): whether a TYPE may be named List in QB64pe (OpenSpec change lists-and-maps, spec
' language/collections, "A TYPE named List").
TYPE List
    x AS LONG
END TYPE
DIM a AS List
a.x = 1
PRINT a.x
