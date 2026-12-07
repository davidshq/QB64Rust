' TEST: check-fail
' Spec language/modules, "MODULE, EXPORT and IMPORT where they are no words": with the underscore spelling, the
' plain words are names, and `IMPORT Words` calls a SUB that does not exist.
$EXTENSIONS:_MODULES
IMPORT Words
