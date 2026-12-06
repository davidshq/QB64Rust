$EXTENSIONS:ENUM
$CONSOLE:ONLY
' Verification (2026-11-30): FOR EACH over an enum's members (spec language/enums, "A loop over all members" and
' "How a FOR EACH loop is closed and left").
ENUM Hue
    Red
    Green
    Blue = 10
END ENUM
DIM c AS Hue
FOR EACH c IN Hue: PRINT ENUMNAME$(c); CLNG(c): NEXT
FOR EACH c IN Hue
    PRINT c;
NEXT c
PRINT
FOR i = 1 TO 2: FOR EACH c IN Hue: PRINT i; c: NEXT c, i
FOR EACH c IN Hue: IF c = Hue.Green THEN _CONTINUE
    PRINT "continue:"; c
NEXT
FOR EACH c IN Hue: NEXT
PRINT "after the last pass: "; c
FOR EACH c IN Hue: IF c = Hue.Green THEN EXIT FOR
NEXT: PRINT "after EXIT FOR: "; c
FOR EACH c IN Hue
    c = Hue.Red
    PRINT "changed;";
NEXT
PRINT
PRINT "after a body that changes it: "; c
Each
SYSTEM

SUB Each
    DIM h AS Hue
    FOR EACH h IN Hue: PRINT h;: NEXT
    PRINT
END SUB
