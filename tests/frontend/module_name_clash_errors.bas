' TEST: check-fail
' Spec language/modules, "A module's name clashes with no other name": "A variable named like the module"
' (`DIM Words`), "A dotted procedure name" (`FUNCTION Words.Extra$`), and a `CONST`, a `TYPE` and a label named
' with the alias `W`. The modules are mod\words_alias.bas and mod\lists_uses.bas.
$EXTENSIONS:MODULES
IMPORT Words FROM "mod/words_alias.bas"
IMPORT Lists AS W FROM "mod/lists_uses.bas"
DIM Words AS LONG
CONST W.Max = 3
TYPE W
    n AS LONG
END TYPE
W.here:
PRINT 1
FUNCTION Words.Extra$
END FUNCTION
