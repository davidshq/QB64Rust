' TEST: check-fail
' Spec language/modules, "An export's list or map type": "A list of a hidden type" (`Rec` in `All`'s
' header). Also a map whose value is a list of a hidden type, an exported variable that is a list of lists of
' a hidden type, and a map of a hidden enum. A list of an exported type is no error. The module is
' mod\words_coll_hidden.bas.
$EXTENSIONS:MODULES, COLLECTIONS
IMPORT Words FROM "mod/words_coll_hidden.bas"
PRINT 1
