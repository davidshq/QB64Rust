' TEST: check-fail
' Spec language/modules, "MODULE, EXPORT and IMPORT where they are no words", "IMPORT with the feature off":
' no $EXTENSIONS line, so each word is no statement.
IMPORT Words
MODULE Words
EXPORT Tidy, Pad
_IMPORT Words
