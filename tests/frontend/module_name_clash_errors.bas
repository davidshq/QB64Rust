' TEST: check-fail
' Spec language/modules, "A module's name clashes only with a name that can stand before a dot": "A record named
' like the module" (`DIM Words AS Rec`), "A dotted procedure name" (`FUNCTION Words.Extra$`), a `CONST` and a label
' that start with the alias `W` and a dot, an `ENUM` and a record parameter named `W`. The modules are
' mod\words_alias.bas and mod\lists_uses.bas.
$EXTENSIONS:MODULES, ENUM
IMPORT Words FROM "mod/words_alias.bas"
IMPORT Lists AS W FROM "mod/lists_uses.bas"
TYPE Rec
    n AS LONG
END TYPE
DIM Words AS Rec
CONST W.Max = 3
ENUM W
    Red
END ENUM
W.here:
PRINT 1
FUNCTION Words.Extra$
END FUNCTION
SUB Show (W AS Rec)
END SUB
