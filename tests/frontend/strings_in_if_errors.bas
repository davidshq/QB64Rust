' TEST: check-fail
' Design D2 of utf8-strings: a `$STRINGS` line between `$IF` and `$END IF` is refused, since the program's strings
' are chosen before the precompiler runs.
$IF WIN THEN
$STRINGS:UTF8
$END IF
PRINT 1
