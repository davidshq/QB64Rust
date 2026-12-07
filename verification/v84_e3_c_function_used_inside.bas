$EXTENSIONS:MODULES
$CONSOLE:ONLY
' Verification (2026-12-06): a C function used inside its module (OpenSpec change modules, spec language/modules "A
' C library in a module", "Used inside its module"): module Calc of v84_mod\calc_hidden.bas declares add& without
' exporting it, and its exported Twice& calls it. QB64pe rejects the $EXTENSIONS line, so this program is judged by
' tests\verification\diverged (no twin: v84_e2 shows the C call, and v84_b3 a hidden name used inside its module).
IMPORT Calc FROM "v84_mod/calc_hidden.bas"
PRINT Calc.Twice&(4)
SYSTEM
