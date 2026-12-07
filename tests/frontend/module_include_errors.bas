' TEST: check-fail
' Spec language/modules, "What a module file does not hold yet", "An include": $INCLUDE and $USELIBRARY in a
' module. The module is mod/words_include.bas; neither file it names is read.
$EXTENSIONS:MODULES
IMPORT Words FROM "mod/words_include.bas"
Words.Hello
