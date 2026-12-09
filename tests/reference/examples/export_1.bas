$CONSOLE:ONLY
$EXTENSIONS:MODULES
IMPORT Shapes

DIM p AS Shapes.Pt
p.x = Shapes.Sides
Shapes.origin.x = 7
PRINT p.x; Shapes.origin.x
END
