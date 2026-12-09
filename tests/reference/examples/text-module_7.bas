$STRINGS:UTF8
$CONSOLE:ONLY
$EXTENSIONS:MODULES, COLLECTIONS
IMPORT Text
DIM points AS LIST OF LONG
points = Text.Codes("aé")
PRINT points.Count; points[0]; points[1]
END
