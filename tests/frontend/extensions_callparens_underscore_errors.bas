' TEST: check-fail
' Spec compiler/extensions, "A feature that reserves no word has one spelling": `CALLPARENS` adds no word, so
' its name with an underscore is an unknown name.
$EXTENSIONS:_CALLPARENS
PRINT 1
