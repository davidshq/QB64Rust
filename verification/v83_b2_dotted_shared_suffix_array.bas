$CONSOLE:ONLY
' Verification (modules, design B, measurement 2): dotted DIM SHARED names with a suffix, and a dotted array.
DIM SHARED Words.label$
DIM SHARED Words.items(3) AS INTEGER
Words.label$ = "x"
Words.items(1) = 7
Show
SYSTEM

SUB Show
    PRINT Words.label$; Words.items(1); UBOUND(Words.items)
END SUB
