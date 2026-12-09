$EXTENSIONS:MODULES
$CONSOLE:ONLY
' Verification (2026-12-06): a label in a module's procedure (OpenSpec change modules, spec language/modules "What a
' module file does not hold yet", "A label in a procedure"): the SUB of v84_mod\words_count.bas jumps with GOTO and
' GOSUB to its own labels, and the module compiles. QB64pe rejects the $EXTENSIONS line, so this program is judged by
' tests\verification\diverged; v84_d6 is its twin.
IMPORT Words FROM "v84_mod/words_count.bas"
Words.Count 3
SYSTEM
