$EXTENSIONS:MODULES
$CONSOLE:ONLY
' Verification (2026-12-06): the order the top levels run in (OpenSpec change modules, spec language/modules "A
' module's statements run before the main program", "Two modules and a program"): module B imports A, and this
' program imports B, then A. The modules are v84_mod\order_a.bas and v84_mod\order_b.bas. QB64pe rejects the
' $EXTENSIONS line, so this program is judged by tests\verification\diverged; its twin in plain QB64 is v84_d2.
IMPORT B FROM "v84_mod/order_b.bas"
IMPORT A FROM "v84_mod/order_a.bas"
PRINT "main"
SYSTEM
