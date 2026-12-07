$EXTENSIONS:MODULES
$CONSOLE:ONLY
' Verification (2026-12-06): a module starts with the defaults (OpenSpec change modules, spec language/modules "A
' module starts with the defaults", "DEFINT in the program"): the program's DEFINT A-Z does not reach the module,
' whose x and Half are SINGLE. The module is v84_mod\words_half.bas. QB64pe rejects the $EXTENSIONS line, so this
' program is judged by tests\verification\diverged.
IMPORT Words FROM "v84_mod/words_half.bas"
DEFINT A-Z
PRINT Words.Half
SYSTEM
