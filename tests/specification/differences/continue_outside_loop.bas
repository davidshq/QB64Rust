' The grammar accepts _CONTINUE anywhere a statement may stand; the parser
' rejects it outside a DO, FOR or WHILE loop (grammar-differences.list).
PRINT "before"
_CONTINUE
PRINT "after"
