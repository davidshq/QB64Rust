$EXTENSIONS:MODULES
$CONSOLE:ONLY
' Verification (2026-12-06): one C function declared by two modules (OpenSpec change modules, design D14): modules
' Calc (v84_mod\calc.bas) and Sums (v84_mod\sums.bas) each declare add& from v84_mod\calc.h, so the program's C++
' includes the guarded header twice and calls add for both. QB64pe rejects the $EXTENSIONS line, so this program
' is judged by tests\verification\diverged.
IMPORT Calc FROM "v84_mod/calc.bas"
IMPORT Sums FROM "v84_mod/sums.bas"
PRINT Calc.add&(2, 3); Sums.add&(1, 1)
SYSTEM
