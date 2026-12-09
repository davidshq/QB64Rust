' TEST: check-fail
' Spec language/modules, "A module sees only its own names": "The program's constant" and "The program's SUB".
' The module is mod\words_own.bas.
$EXTENSIONS:MODULES
IMPORT Words FROM "mod/words_own.bas"
CONST Limit = 10
PRINT Words.Tidy$("abc")
SUB Note
END SUB
