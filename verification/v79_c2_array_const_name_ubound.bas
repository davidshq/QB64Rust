$CONSOLE:ONLY
' Verification (2026-11-29): beside CONST k, UBOUND(k) of the array k is an error, as the name alone is the
' constant (v79_c1). QB64pe: "Syntax error".
CONST k = 2
DIM k(k) AS LONG
PRINT UBOUND(k)
SYSTEM
