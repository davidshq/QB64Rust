$CONSOLE:ONLY
' Verification (2026-11-30): an enum declared in an included file with the extension on, used from a file with no
' $EXTENSIONS line (spec language/enums, "Used from a file with the feature off"; spec compiler/extensions, "An
' enum from an included file").
'$INCLUDE:'v81_inc/colors.bi'
DIM c AS Hue
c = Hue(1): PRINT c
c = Hue.Red: PRINT c
enum = 3: PRINT enum
SYSTEM
