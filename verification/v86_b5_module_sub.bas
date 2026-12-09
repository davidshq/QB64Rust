$EXTENSIONS:MODULES, CALLPARENS
$CONSOLE:ONLY
' Verification (2026-12-08): a module's SUB called with parentheses where CALLPARENS is on (OpenSpec change
' call-parens, spec language/procedures "A SUB call with parentheses", scenario "A module's SUB"). The module
' v86_mod\words.bas has the extension off. QB64pe rejects the $EXTENSIONS line, so this program is judged by
' tests\verification\diverged, the output of its twin v86_b6.
IMPORT Words FROM "v86_mod/words.bas"
Words.Show(3, 4)
CALL Words.Show(1, 2)
SYSTEM
