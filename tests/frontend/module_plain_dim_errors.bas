' TEST: check-fail
' Spec language/modules, "A module's own variables", "A plain DIM in a procedure": the module's top level declares
' `count` without `SHARED`, and its `SUB Bump` uses it. The module is mod\words_plain.bas.
$EXTENSIONS:MODULES
IMPORT Words FROM "mod/words_plain.bas"
Words.Bump
