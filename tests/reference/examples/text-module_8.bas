$STRINGS:UTF8
$CONSOLE:ONLY
$EXTENSIONS:MODULES, COLLECTIONS
IMPORT Text
DIM points AS LIST OF LONG
points = Text.Codes("日本")
points.Reverse
PRINT Text.FromCodes$(points)
END
