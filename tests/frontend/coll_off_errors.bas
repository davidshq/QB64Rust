' TEST: check-fail
' Spec language/collections, "A declaration with the feature off": with no $EXTENSIONS line, `AS LIST OF` and
' `AS MAP OF` are errors that name `$EXTENSIONS:COLLECTIONS`.
DIM names AS LIST OF STRING
DIM ages AS MAP OF STRING TO LONG
