' TEST: check-ok
' Spec language/modules, "A module's names from another file": an exported `CONST` gives a member's `STRING * n`,
' named with the module's name or imported bare. The module is mod\words_const.bas.
$EXTENSIONS:MODULES
IMPORT Words FROM "mod/words_const.bas"
IMPORT Size FROM Words
TYPE Rec
    s AS STRING * Words.N
    t AS STRING * Size
END TYPE
DIM r AS Rec
PRINT LEN(r.s); LEN(r.t)
