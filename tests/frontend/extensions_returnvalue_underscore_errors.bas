' TEST: check-fail
' Spec compiler/extensions, "A feature that reserves no word has one spelling": `RETURNVALUE` adds no word,
' so its name with an underscore is an unknown name.
$EXTENSIONS:_RETURNVALUE
PRINT 1
