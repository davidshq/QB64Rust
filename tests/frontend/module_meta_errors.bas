' TEST: check-fail
' Spec language/modules, "What a module file does not hold yet", "A console metacommand": each metacommand that
' sets something for the whole program. The list follows the branches of Checker::meta (design D9). The module is
' mod/words_meta.bas.
$EXTENSIONS:MODULES
IMPORT Words FROM "mod/words_meta.bas"
Words.Hello
