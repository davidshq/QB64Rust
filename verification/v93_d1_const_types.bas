$EXTENSIONS:DIMINIT
$CONSOLE:ONLY
' Verification (2026-12-21): CONST with a type after its name (Q20 of the language specification; spec
' language/constants, "A CONST with a type"). The type is read as a suffix is, and the name has none. QB64pe
' rejects it ("Expected ="); this program is judged by its output in tests\verification\diverged\. Its twin
' v93_d2_const_types_twin writes each type as a suffix, and QB64pe records it: the output must be the same.
CONST Total AS LONG = 3, Small AS INTEGER = 2.5, Wide AS _INTEGER64 = 2 ^ 40
CONST Ratio AS DOUBLE = 1 / 3, Part AS SINGLE = 1 / 3, Title AS STRING = "Q" + CHR$(50)
CONST Big AS _UNSIGNED LONG = 4000000000, Tiny AS _BYTE = -128
PRINT Total; Small; Wide; Ratio; Part; Title; Big; Tiny
' In expressions, beside a variable, and in a procedure.
DIM n AS LONG
n = Total * 2 + Small
PRINT n; Total / 2; Part * 3; LEN(Title); Big + 1; Tiny - 1
Show
SYSTEM

SUB Show
    CONST Local AS DOUBLE = Ratio * 3
    PRINT Local; Title + "!"
END SUB
