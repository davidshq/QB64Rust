$EXTENSIONS:ENUM
$CONSOLE:ONLY
' Verification (2026-11-30): conversions that fail raise error 5 (spec language/enums, "From a number to an enum
' value": a value out of a LONG's range equals no member; "A member's name as a string, and back": the name is
' compared exactly, letter case ignored).
ENUM Hue
    Red
    Green
    Blue = 10
END ENUM
DIM c AS Hue, n AS LONG, big AS _INTEGER64, u AS _UNSIGNED _INTEGER64
ON ERROR GOTO handler
n = 99: c = Hue(n): PRINT "99:"; c
big = 4294967306: c = Hue(big): PRINT "4294967306:"; c
u = 18446744073709551615: c = Hue(u): PRINT "2^64-1:"; c
PRINT ENUMVALID(Hue, big); ENUMVALID(Hue, u)
s$ = "Pink": c = Hue(s$): PRINT "Pink:"; c
s$ = " Green": c = Hue(s$): PRINT "blank Green:"; c
s$ = "Hue.Green": c = Hue(s$): PRINT "Hue.Green:"; c
s$ = "gReEn": c = Hue(s$): PRINT "gReEn:"; c
SYSTEM

handler:
PRINT "error"; ERR;
RESUME NEXT
