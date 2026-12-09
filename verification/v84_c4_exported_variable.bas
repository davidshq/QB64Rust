$EXTENSIONS:MODULES
$CONSOLE:ONLY
' Verification (2026-12-06): an exported variable set from the program and passed to a SUB (OpenSpec change
' modules, spec language/modules "An exported variable": "Set from the program", "Passed to a SUB"). The module
' is v84_mod\game.bas. QB64pe rejects the $EXTENSIONS line, so this program is judged by
' tests\verification\diverged; its twin in plain QB64 is v84_c5.
IMPORT Game FROM "v84_mod/game.bas"
Game.score = 5
Game.Show
Bump Game.score
PRINT Game.score
SYSTEM
SUB Bump (n AS LONG): n = n + 1: END SUB
