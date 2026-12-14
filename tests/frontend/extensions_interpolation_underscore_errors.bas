' TEST: check-fail
' Spec compiler/extensions, "A feature that reserves no word has one spelling": `INTERPOLATION` adds no word,
' so its name with an underscore is an unknown name.
$EXTENSIONS:_INTERPOLATION
PRINT 1
