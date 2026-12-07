' TEST: check-fail
' Spec language/modules, "An export's types are exported too", for a C function (design D14): module Calc exports
' sum_point&, whose parameter has the type Point, which it does not export. The module is mod/calc_types.bas.
$EXTENSIONS:MODULES
IMPORT Calc FROM "mod/calc_types.bas"
PRINT 1
