' TEST: check-fail
$EXTENSIONS:ENUM
' Spec language/enums, "Member values" and "Every value once, and a member for zero".
ENUM NoNumber
    Zero
    Red = "r"
END ENUM
ENUM Fraction
    Zero
    Half = 7 / 2
    Third = 1 / 3 * 3
END ENUM
ENUM TooBig
    None
    Big = 2147483647
    Bigger
END ENUM
ENUM Twice
    Idle = 0
    Halted = 0
END ENUM
ENUM NoZero
    Month = 1
    Capital = 2
END ENUM
ENUM Empty
END ENUM
ENUM NamesConst
    Zero
    Other = k
END ENUM
CONST k = 1
ENUM WhyNot
    Zero
    ByZero = 1 / 0
    Huge = 1E20
END ENUM
