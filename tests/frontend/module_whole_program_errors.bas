' TEST: check-fail
' Spec language/modules, "What a module file does not hold yet", "An error handler": anywhere in a module, ON ERROR,
' RESUME, DATA, READ, RESTORE, COMMON and CHAIN. The module is mod/words_whole.bas.
$EXTENSIONS:MODULES
IMPORT Words FROM "mod/words_whole.bas"
Words.Hello
