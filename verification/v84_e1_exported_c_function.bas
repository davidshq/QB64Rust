$EXTENSIONS:MODULES
$CONSOLE:ONLY
' Verification (2026-12-06): an exported C function (OpenSpec change modules, spec language/modules "A C library in
' a module", "An exported C function"): module Calc of v84_mod\calc.bas declares add& in a DECLARE LIBRARY "calc"
' block, whose header v84_mod\calc.h stands beside the module, and exports it. QB64pe rejects the $EXTENSIONS line,
' so this program is judged by tests\verification\diverged; v84_e2 is its twin.
IMPORT Calc FROM "v84_mod/calc.bas"
PRINT Calc.add&(2, 3)
SYSTEM
