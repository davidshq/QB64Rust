' TEST: check-fail
' Spec language/unicode-strings, "The $STRINGS line", "In an included file or a module": inc\strings_line.bi
' starts with `$STRINGS:UTF8`; mod\strings_line.bas holds it above its MODULE line.
$EXTENSIONS:MODULES
IMPORT Strings FROM "mod/strings_line.bas"
'$INCLUDE:'inc/strings_line.bi'
PRINT Strings.One
