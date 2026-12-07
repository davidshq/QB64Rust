' TEST: check-fail
' Spec language/modules, "The EXPORT list": a name the module imports bare is not one it defines, so `Shapes`
' cannot export `Tidy` of `Words`. The modules are mod\shapes_reexport.bas and mod\words_alias.bas.
$EXTENSIONS:MODULES
IMPORT Words FROM "mod/words_alias.bas"
IMPORT Shapes FROM "mod/shapes_reexport.bas"
PRINT Words.Tidy$("a")
