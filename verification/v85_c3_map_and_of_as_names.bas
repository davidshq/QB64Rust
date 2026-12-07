$CONSOLE:ONLY
' Verification (2026-12-07): MAP and OF are free names in QB64pe: an array named map, a variable named of, and a
' SUB named Add (OpenSpec change lists-and-maps, spec language/collections, "LIST, MAP and OF are not reserved").
DIM map(40, 40) AS INTEGER
of = 1
map(1, 2) = 5 + of
Add map(1, 2)
SYSTEM
SUB Add (n AS LONG)
    PRINT n
END SUB
