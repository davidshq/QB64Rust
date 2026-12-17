$EXTENSIONS:MODULES, RETURNVALUE
MODULE Shapes
EXPORT Show, Make, ShowBare, MakeBare
IMPORT Geom FROM "geom_types.bas"
IMPORT Pt FROM Geom

SUB Show (p AS Geom.Pt)
    PRINT p.x
END SUB

FUNCTION Make (x AS LONG) RETURNS Geom.Pt
    DIM p AS Geom.Pt
    p.x = x
    RETURN p
END FUNCTION

SUB ShowBare (p AS Pt)
    PRINT p.x
END SUB

FUNCTION MakeBare (x AS LONG) RETURNS Pt
    DIM p AS Pt
    p.x = x
    RETURN p
END FUNCTION
