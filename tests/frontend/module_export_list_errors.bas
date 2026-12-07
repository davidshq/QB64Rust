' TEST: check-fail
' Spec language/modules, "The EXPORT list": "A name the module does not define" (`Trim`), "A name exported twice"
' (the second `Tidy`), "A variable that is not shared" (`total`) and "A variable of a procedure" (`count`); and
' "An export's types are exported too" for a variable (`size`, of the hidden type `Pt`). The module is
' mod\words_export.bas.
$EXTENSIONS:MODULES
IMPORT Words FROM "mod/words_export.bas"
PRINT Words.Tidy$("a")
