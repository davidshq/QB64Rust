$EXTENSIONS:ENUM
$CONSOLE:ONLY
' Verification (2026-11-30): v81_b4 with an enum conversion in place of ASC(""): an argument with a side effect,
' and the conversion inside a larger expression (spec language/enums, "An argument with a side effect" and "Inside
' a larger expression"). Its output is v81_b4's.
ENUM Hue
    Red
    Green
END ENUM
DIM SHARED counted AS LONG, checked AS LONG
DIM c AS Hue, n AS LONG
ON ERROR GOTO handler
10 c = Hue(Blank&)
PRINT "Blank$ called"; counted; "time(s)"
n = 99
20 IF Hue(n) = Hue.Red OR Check& THEN PRINT "THEN ran" ELSE PRINT "ELSE ran"
PRINT "Check& called"; checked; "time(s)"
30 IF Check& OR Hue(n) = Hue.Red THEN PRINT "THEN ran" ELSE PRINT "ELSE ran"
PRINT "Check& called"; checked; "time(s)"
SYSTEM

handler:
PRINT "error"; ERR; "at"; ERL
RESUME NEXT

FUNCTION Blank&
    counted = counted + 1
    Blank& = 99
END FUNCTION

FUNCTION Check&
    checked = checked + 1
    Check& = -1
END FUNCTION
