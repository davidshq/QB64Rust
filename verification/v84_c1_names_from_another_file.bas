$EXTENSIONS:MODULES, ENUM
$CONSOLE:ONLY
' Verification (2026-12-06): a module's names from another file (OpenSpec change modules, spec language/modules
' "A module's names from another file": "A constant, a type and an enum", "A field of an exported record
' variable"). The module is v84_mod\shapes.bas. QB64pe rejects the $EXTENSIONS line, so this program is judged by
' tests\verification\diverged; it has no twin, since plain QB64 has no ENUM.
IMPORT Shapes FROM "v84_mod/shapes.bas"
DIM p AS Shapes.Pt
p.x = Shapes.Sides
DIM c AS Shapes.Hue: c = Shapes.Hue.Red
PRINT p.x; ENUMNAME$(c)
Shapes.size.w = 80
PRINT Shapes.size.w
SYSTEM
