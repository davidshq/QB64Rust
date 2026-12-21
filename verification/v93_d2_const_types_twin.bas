$CONSOLE:ONLY
' Verification (2026-12-21): the twin of v93_d1_const_types in plain QB64 (Q20 of the language specification):
' each type written as a suffix of the CONST's name, and the name used without it. QB64pe records it; v93_d1
' must print the same.
CONST Total& = 3, Small% = 2.5, Wide&& = 2 ^ 40
CONST Ratio# = 1 / 3, Part! = 1 / 3, Title$ = "Q" + CHR$(50)
CONST Big~& = 4000000000, Tiny%% = -128
PRINT Total; Small; Wide; Ratio; Part; Title; Big; Tiny
' In expressions, beside a variable, and in a procedure.
DIM n AS LONG
n = Total * 2 + Small
PRINT n; Total / 2; Part * 3; LEN(Title); Big + 1; Tiny - 1
Show
SYSTEM

SUB Show
    CONST Local# = Ratio * 3
    PRINT Local; Title + "!"
END SUB
