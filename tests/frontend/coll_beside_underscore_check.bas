' TEST: check-ok
' Spec compiler/extensions, "Beside a feature with the underscore spelling": ENUM's words spelled with an
' underscore leave `enum` a name, and COLLECTIONS is on beside it.
$EXTENSIONS:_ENUM, COLLECTIONS
enum = 3
DIM names AS LIST OF STRING
