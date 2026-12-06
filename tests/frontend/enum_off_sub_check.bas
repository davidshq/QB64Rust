' TEST: check-ok
' Spec language/enums, "A SUB named ENUM": with no $EXTENSIONS line the statement is a call of that SUB.
enum 3

SUB enum (n)
    PRINT n
END SUB
