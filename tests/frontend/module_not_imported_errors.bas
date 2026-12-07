' TEST: check-fail
' Spec language/modules, "A module's names from another file", "Not imported": `Lists` imports `Words`, and this
' file does not, so `Words.Tidy$` fails here. The modules are mod\lists_uses.bas and mod\words_alias.bas.
$EXTENSIONS:MODULES
IMPORT Lists FROM "mod/lists_uses.bas"
PRINT Lists.Join$("a")
PRINT Words.Tidy$("b")
