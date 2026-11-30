' TEST: check-ok
$EXTENSIONS:ENUM
' Spec compiler/extensions, "An included file with the feature off": the included file does not get this file's
' extensions.
'$INCLUDE:'inc/enum_old.bi'
ENUM Hue
    Red
END ENUM
