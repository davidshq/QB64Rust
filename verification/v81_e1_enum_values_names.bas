$EXTENSIONS:ENUM
$CONSOLE:ONLY
' Verification (2026-11-30): an enum's values and names (spec language/enums: "Member values", "From an enum value
' to a number", "From a number to an enum value", "Whether a number is a member's value", "A member's name as a
' string, and back", "PRINT shows a member's name", "A FUNCTION that returns an enum", "A constant", "A member of a
' TYPE").
ENUM Hue
    Red
    Green
    Blue = 10
    Violet
END ENUM
ENUM Level
    Low
    High = Low + 16
    Higher
    Down = -5
END ENUM
TYPE Pixel
    tint AS Hue
    x AS INTEGER
END TYPE
CONST Default = Hue.Green
CONST Other = Default
DIM c AS Hue, d AS Hue, n AS LONG, big AS _INTEGER64, u AS _UNSIGNED LONG, p AS Pixel
PRINT CLNG(Hue.Red); CLNG(Hue.Green); CLNG(Hue.Blue); CLNG(Hue.Violet)
PRINT CLNG(Level.High); CLNG(Level.Higher); CLNG(Level.Down)
PRINT CLNG(Hue.Blue) + 1
c = Hue.Red
IF c = Hue.Red THEN PRINT "red"
IF c <> Hue.Blue THEN PRINT "ok"
c = Default
PRINT "tint: "; c; "!"
d = Other: PRINT "other: "; d; " "; ENUMNAME$(Other)
c = Hue.Red: d = Hue.Green
PRINT c; d
n = 10: c = Hue(n): PRINT c
u = 11: c = Hue(u): PRINT c
big = -5: PRINT Level(big)
c = Hue("green"): PRINT c
s$ = "VIOLET": c = Hue(s$): PRINT ENUMNAME$(c)
IF ENUMVALID(Hue, 99) THEN PRINT "yes" ELSE PRINT "no"
PRINT ENUMVALID(Hue, 10); ENUMVALID(Hue, n); ENUMVALID(Level, -5); ENUMVALID(Hue, u)
c = Mix(Hue.Red): PRINT c
c = Mix(c): PRINT c
p.tint = Hue.Blue
PRINT LEN(p); p.tint
SWAP c, d
PRINT c; d
SYSTEM

FUNCTION Mix (a AS Hue) RETURNS Hue
    IF a = Hue.Red THEN Mix = Hue.Green ELSE Mix = Hue.Violet
END FUNCTION
