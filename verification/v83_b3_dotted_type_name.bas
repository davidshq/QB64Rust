$CONSOLE:ONLY
' Verification (modules, design B, measurement 2): a dotted TYPE name.
TYPE Words.Rec
    n AS LONG
END TYPE
DIM r AS Words.Rec
r.n = 4
PRINT r.n
SYSTEM
