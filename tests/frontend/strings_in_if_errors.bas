' TEST: check-fail
' Design D2 of utf8-strings: a `$STRINGS` line between `$IF` and `$END IF` is refused, since the program's strings
' are chosen before the precompiler runs; in the branch taken and in the one not taken, so that the errors are the
' same on every platform.
$IF WIN THEN
$STRINGS:UTF8
$ELSE
$STRINGS:UTF8
$END IF
PRINT 1
