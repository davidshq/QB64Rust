$EXTENSIONS:ENUM
$CONSOLE:ONLY
' Verification (2026-11-30): v81_b2 with ENUMNAME$ of a value that is no member in place of CHR$(-1), under
' RESUME NEXT (spec language/enums, "RESUME NEXT after ENUMNAME$"). Its output is v81_b2's.
ENUM Hue
    Red
    Green
END ENUM
TYPE Rec
    tint AS Hue
END TYPE
DIM r AS Rec, m AS _MEM
m = _MEM(r)
_MEMPUT m, m.OFFSET, -1 AS LONG
_MEMFREE m
ON ERROR GOTO handler
s$ = "old"
10 s$ = ENUMNAME$(r.tint): PRINT "rest of line 10"
20 PRINT "line 20, s$ = ["; s$; "]"
t$ = "old"
30 t$ = "<" + ENUMNAME$(r.tint) + ">"
PRINT "after 30, t$ = ["; t$; "]"
SYSTEM

handler:
PRINT "error"; ERR; "at"; ERL
RESUME NEXT
