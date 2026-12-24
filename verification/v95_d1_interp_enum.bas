$EXTENSIONS:INTERPOLATION, ENUM, DIMINIT
$CONSOLE:ONLY
' Verification (2026-12-21): an enum's value in an interpolated string is written as PRINT writes it, its
' member's name (Q19 of the language specification; spec language/string-interpolation, "The text of a value in
' an interpolated string"). QB64pe has no enums and rejects the $EXTENSIONS line; this program is judged by its
' output in tests\verification\diverged\. No twin. It also has a STATIC enum variable with a first value (Q16).
ENUM Hue
    Red
    Green = 5
    Blue
END ENUM
DIM h AS Hue = Hue.Blue, c AS Hue
PRINT h; "|"; $"{h}|"
PRINT $"[{Hue.Red}] then {h} and {Hue.Green}"
PRINT $"{h} is {CLNG(h)}, named {ENUMNAME$(h)}"
FOR EACH c IN Hue
    PRINT $"{c}={CLNG(c)}"
NEXT
Remember
Remember
SYSTEM

SUB Remember
    STATIC last AS Hue = Hue.Green
    PRINT $"last {last}"
    last = Hue.Red
END SUB
