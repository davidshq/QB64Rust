$EXTENSIONS:MODULES
$CONSOLE:ONLY
' Verification (2026-12-06): a hidden FUNCTION used inside its module (OpenSpec change modules, spec
' language/modules "What a module hides", "Used inside its module"). The module is v84_mod\words_tidy.bas, whose
' exported Tidy$ calls the hidden Strip$. QB64pe rejects the $EXTENSIONS line, so this program is judged by
' tests\verification\diverged; its twin in plain QB64 is v84_b4.
IMPORT Words FROM "v84_mod/words_tidy.bas"
PRINT Words.Tidy$("  a  ")
SYSTEM
