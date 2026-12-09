$CONSOLE:ONLY
' Verification (2026-12-06): the twin in plain QB64 of v84_c4, an exported variable (OpenSpec change modules, task
' 3.3): the module's variable and SUB written with dotted names. v84_c4 prints what this prints.
DIM SHARED Game.score AS LONG
Game.score = 5
Game.Show
Bump Game.score
PRINT Game.score
SYSTEM
SUB Game.Show
    PRINT Game.score
END SUB
SUB Bump (n AS LONG): n = n + 1: END SUB
