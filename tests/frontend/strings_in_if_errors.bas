' TEST: check-fail
' Design D2 of utf8-strings: a `$STRINGS` line between `$IF` and `$END IF` is refused, since the program's strings
' are chosen before the precompiler runs. The branch is taken on every platform: in a branch not taken the line
' is not refused yet (TODO.md).
$LET ALWAYS = 1
$IF ALWAYS = 1 THEN
$STRINGS:UTF8
$END IF
PRINT 1
