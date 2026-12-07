' TEST: check-fail
' Spec language/modules, "The IMPORT statement", "The module's name beside an alias": after `IMPORT Words AS W`,
' `W.Tidy$` builds and `Words.Tidy$` fails. The module is mod\words_alias.bas.
$EXTENSIONS:MODULES
IMPORT Words AS W FROM "mod/words_alias.bas"
PRINT W.Tidy$("a")
PRINT Words.Tidy$("b")
