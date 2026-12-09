$EXTENSIONS:MODULES
$CONSOLE:ONLY
' Verification (2026-12-06): a module imported under an alias (OpenSpec change modules, spec language/modules
' "The IMPORT statement", "An alias"). The module is v84_mod\words_tidy.bas. QB64pe rejects the $EXTENSIONS line,
' so this program is judged by tests\verification\diverged; its twin in plain QB64 is v84_c7.
IMPORT Words AS W FROM "v84_mod/words_tidy.bas"
PRINT W.Tidy$("  a  ")
SYSTEM
