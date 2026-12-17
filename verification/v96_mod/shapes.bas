$EXTENSIONS:MODULES, RETURNVALUE
' The module of v96_e1_imported_types: its exported procedures take and give Geom's type Pt, named after the
' module (Geom.Pt) and through a bare import (Pt). It does not export Pt itself.
MODULE Shapes
EXPORT Show, Make, ShowBare, MakeBare
IMPORT Geom FROM "geom.bas"
IMPORT Pt FROM Geom

SUB Show (p AS Geom.Pt)
    PRINT p.x; p.y
END SUB

FUNCTION Make (x AS LONG, y AS LONG) RETURNS Geom.Pt
    DIM p AS Geom.Pt
    p.x = x
    p.y = y
    RETURN p
END FUNCTION

SUB ShowBare (p AS Pt)
    PRINT "bare"; p.x; p.y
END SUB

FUNCTION MakeBare (x AS LONG) RETURNS Pt
    DIM p AS Pt
    p.x = x
    p.y = -x
    RETURN p
END FUNCTION
