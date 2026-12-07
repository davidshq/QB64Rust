' TEST: check-fail
' Spec language/modules, "What a module hides": "A hidden FUNCTION" (`Words.Strip$`) and "A hidden variable"
' (`Words.spaces`), in a statement, an `IF` header and a SUB; "An export's types are exported too", "A hidden
' type in an exported SUB" (`Rec` in `Show`'s header). The module is mod\words_hidden.bas.
$EXTENSIONS:MODULES
IMPORT Words FROM "mod/words_hidden.bas"
PRINT Words.Strip$("a")
Words.spaces = ""
IF Words.spaces = "" THEN PRINT 1
PRINT Words.Gone
Use
SUB Use
    PRINT Words.Strip$("b")
END SUB
