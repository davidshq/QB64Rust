$EXTENSIONS:ENUM
$CONSOLE:ONLY
' Verification (2026-11-30): an enum's value in a file is a LONG's bytes, and bytes that are no member are not
' checked (spec language/enums, "The bytes in a file", "PRINT shows a member's name" and "Bytes that are no
' member").
ENUM Hue
    Red
    Green
    Blue = 10
END ENUM
TYPE Rec
    tint AS Hue
END TYPE
DIM c AS Hue, l AS LONG, r AS Rec
f$ = "v81_e5.tmp"
OPEN f$ FOR BINARY AS #1
c = Hue.Blue
PUT #1, 1, c
GET #1, 1, l
PRINT "a LONG read back:"; l
l = 99
PUT #1, 1, l
GET #1, 1, r
PRINT "read with GET: "; r.tint; "!"
PRINT ENUMVALID(Hue, CLNG(r.tint))
SELECT CASE r.tint
    CASE Hue.Red: PRINT "red"
    CASE Hue.Green: PRINT "green"
    CASE Hue.Blue: PRINT "blue"
END SELECT
PRINT "no CASE ran"
l = 1
PUT #1, 1, l
GET #1, 1, c
PRINT "a LONG 1 read as an enum: "; c
CLOSE #1
r.tint = c
OPEN f$ FOR OUTPUT AS #1
l = -3
DIM m AS _MEM: m = _MEM(r): _MEMPUT m, m.OFFSET, l: _MEMFREE m
PRINT #1, r.tint; "!"
CLOSE #1
OPEN f$ FOR INPUT AS #1
LINE INPUT #1, t$
CLOSE #1
KILL f$
PRINT "written by PRINT #: "; t$
ON ERROR GOTO handler
PRINT ENUMNAME$(r.tint)
SYSTEM

handler:
PRINT "error"; ERR
RESUME NEXT
