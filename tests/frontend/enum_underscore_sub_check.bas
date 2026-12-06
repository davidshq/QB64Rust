' TEST: check-ok
$EXTENSIONS:_ENUM
' Spec language/enums, "A SUB named ENUM in a file with the underscore spelling".
_ENUM Hue
    Red
END _ENUM
enum 3

SUB enum (n)
    PRINT n
END SUB
