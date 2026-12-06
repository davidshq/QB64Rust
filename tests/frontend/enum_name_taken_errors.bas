' TEST: check-fail
$EXTENSIONS:ENUM
' Spec language/enums, "A variable of the enum's name in a file with the feature off": the error is in the included
' file and names the line of `ENUM Side`.
ENUM Side
    None
    Union
END ENUM
'$INCLUDE:'inc/enum_side_off.bi'
