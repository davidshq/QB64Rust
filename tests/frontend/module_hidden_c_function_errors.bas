' TEST: check-fail
' Spec language/modules, "A C library in a module", "A hidden C function": module Calc declares add& in a
' DECLARE LIBRARY block and does not export it. The module is mod/calc_hidden.bas, its header mod/calc.h.
$EXTENSIONS:MODULES
IMPORT Calc FROM "mod/calc_hidden.bas"
PRINT Calc.add&(2, 3)
