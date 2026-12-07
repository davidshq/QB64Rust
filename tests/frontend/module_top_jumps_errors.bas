' TEST: check-fail
' Spec language/modules, "What a module file does not hold yet": at a module's top level, a label, a line number,
' GOTO, GOSUB, RETURN, ON ... GOTO, ON ... GOSUB, END, SYSTEM and STOP. The module is mod/words_jumps.bas.
$EXTENSIONS:MODULES
IMPORT Words FROM "mod/words_jumps.bas"
Words.Hello
