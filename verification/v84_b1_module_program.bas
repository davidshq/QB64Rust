$EXTENSIONS:MODULES
$CONSOLE:ONLY
' Verification (2026-12-06): a module and a program (OpenSpec change modules, spec language/modules "The MODULE
' statement", "A module and a program"). The module is v84_mod\words_hello.bas. QB64pe rejects the
' $EXTENSIONS line, so this program is judged by tests\verification\diverged; its twin in plain QB64 is v84_b2.
IMPORT Words FROM "v84_mod/words_hello.bas"
Words.Hello
SYSTEM
