' TEST: check-ok
' Spec language/modules, "A parameter or result of an imported module's type": mod/shapes_imported_types.bas
' exports procedures whose parameter or result has the type Pt of the module it imports, mod/geom_types.bas,
' named Geom.Pt and through a bare import, without exporting Pt. Its output is v96_e1_imported_types's.
$EXTENSIONS:MODULES
IMPORT Geom FROM "mod/geom_types.bas"
IMPORT Shapes FROM "mod/shapes_imported_types.bas"
DIM p AS Geom.Pt
p = Shapes.Make(5)
Shapes.Show p
p = Shapes.MakeBare(6)
Shapes.ShowBare p
