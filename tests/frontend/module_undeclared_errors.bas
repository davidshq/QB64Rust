' TEST: check-fail
' Spec language/modules, "Variables are declared in a module", "An undeclared variable": the module
' mod\words_undeclared.bas has no `OPTION _EXPLICIT` line, and the program has none either.
$EXTENSIONS:MODULES
IMPORT Words FROM "mod/words_undeclared.bas"
m = 2
Words.Count
