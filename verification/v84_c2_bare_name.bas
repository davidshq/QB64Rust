$EXTENSIONS:MODULES
$CONSOLE:ONLY
' Verification (2026-12-06): a FUNCTION imported bare (OpenSpec change modules, spec language/modules "Names
' imported bare", "A bare FUNCTION"). The module is v84_mod\words_tidy.bas. QB64pe rejects the $EXTENSIONS line,
' so this program is judged by tests\verification\diverged; its twin in plain QB64 is v84_c3. The first IMPORT
' line names the module's file, the second brings Tidy in bare.
IMPORT Words FROM "v84_mod/words_tidy.bas"
IMPORT Tidy FROM Words
PRINT Tidy$("  a  ")
SYSTEM
