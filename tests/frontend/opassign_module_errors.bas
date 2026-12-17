' TEST: check-fail
' Spec language/compound-assignment, "Where a compound assignment is refused": in a module, a FUNCTION's own name
' is refused as the target as in a program (the module stores the FUNCTION as Count.TOTAL), and its first named
' result is not. The module is mod/count_opassign.bas.
$EXTENSIONS:MODULES
IMPORT Count FROM "mod/count_opassign.bas"
PRINT Count.Total&
