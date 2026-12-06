$EXTENSIONS:ENUM
$CONSOLE:ONLY
' Verification (2026-11-30): v81_b1 with an enum conversion in place of ASC(""), under RESUME NEXT (spec
' language/enums, "A conversion's error behaves as a built-in function's"). Its output is v81_b1's.
ENUM Hue
    Red
    Green
    Blue = 10
END ENUM
DIM a AS Hue, n AS LONG
ON ERROR GOTO handler
n = 99
a = Hue.Blue
10 a = Hue(n): PRINT "rest of line 10"
20 PRINT "line 20, a ="; CLNG(a)
b = 7
30 b = CLNG(Hue(n)) + 1
PRINT "after 30, b ="; b
SYSTEM

handler:
PRINT "error"; ERR; "at"; ERL
RESUME NEXT
