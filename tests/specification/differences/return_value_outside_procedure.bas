' The grammar accepts RETURN with a value anywhere; the parser takes one only
' inside a SUB or FUNCTION, and outside wants a label (grammar-differences.list).
PRINT "before"
RETURN "S1"
