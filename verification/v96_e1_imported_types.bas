$EXTENSIONS:MODULES
$CONSOLE:ONLY
' Verification (2026-12-16): an exported procedure whose parameter or result has a type of a module it imports
' (spec language/modules, "A parameter or result of an imported module's type"; review of pull request 44).
' The module v96_mod\shapes.bas takes and gives v96_mod\geom.bas's type Pt, named Geom.Pt and through a bare
' import, without exporting it. QB64pe rejects every $EXTENSIONS line; this program is judged by its output in
' tests\verification\diverged\.
IMPORT Geom FROM "v96_mod/geom.bas"
IMPORT Shapes FROM "v96_mod/shapes.bas"
DIM p AS Geom.Pt
p.x = 3
p.y = 4
Shapes.Show p
p = Shapes.Make(5, 6)
Shapes.Show p
Shapes.ShowBare p
p = Shapes.MakeBare(7)
Shapes.Show p
SYSTEM
