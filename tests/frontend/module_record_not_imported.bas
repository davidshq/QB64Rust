' TEST: check-ok
' Spec language/modules, "A module's name clashes only with a name that can stand before a dot": the rule holds only in a file that imports
' the module. `Lists` imports `Words`, and this file does not, so a record `words` and a SUB `Words.Hello` are
' its own names. The modules are mod\lists_uses.bas and mod\words_alias.bas.
$EXTENSIONS:MODULES
IMPORT Lists FROM "mod/lists_uses.bas"
TYPE Rec
    x AS LONG
END TYPE
DIM words AS Rec
words.x = 5
PRINT words.x; Lists.Join$("a")
Words.Hello
SUB Words.Hello
    PRINT "hi"
END SUB
