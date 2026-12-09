' TEST: check-fail
$STRINGS:UTF8
$STRINGS:CP437
$STRINGS:UTF8
' Spec language/unicode-strings, "The $STRINGS line", "Two lines that disagree", one line lower: line 3 names
' another encoding than line 2; line 4 names the same and is no error.
PRINT 1
