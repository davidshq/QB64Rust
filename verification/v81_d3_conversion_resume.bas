$EXTENSIONS:ENUM
$CONSOLE:ONLY
' Verification (2026-11-30): v81_b3 with an enum conversion in place of ASC(""), under a handler that fixes the
' cause and ends in RESUME (spec language/enums, "RESUME after the cause is fixed"). Its output is v81_b3's.
ENUM Hue
    Red
    Green
    Letter = 65
END ENUM
DIM c AS Hue, n AS LONG
ON ERROR GOTO handler
n = 99
visits = 0
10 c = Hue(n)
PRINT "a ="; CLNG(c); "handler visits:"; visits
SYSTEM

handler:
visits = visits + 1
PRINT "error"; ERR; "at"; ERL
n = 65
RESUME
