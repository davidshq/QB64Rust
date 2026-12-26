$CONSOLE:ONLY
' NOT after a PRINT item with no separator between them. QuickBASIC prints two items, as if a ; stood before the NOT.
' After QB64pe's test print_not.bas (its commit 036058ee2, after the reference), 2026-12-23.
DIM x AS LONG, a(0 TO 15) AS LONG
x = 15
a(1) = 15
PRINT "original|"; 15 NOT 7; "|"
PRINT "variable|"; x NOT 7; "|"
PRINT "parentheses|"; (15) NOT 7; "|"
PRINT "function|"; ABS(15) NOT 7; "|"
PRINT "array|"; a(1) NOT 7; "|"
PRINT "twice|"; 15 NOT 7 NOT 3; "|"
PRINT "double NOT|"; 15 NOT NOT 7; "|"
IF 1 THEN PRINT "IF|"; 15 NOT 7; "|"
PRINT "string|"; "abc" NOT 7; "|"
PRINT "AND NOT|"; 15 AND NOT 7; "|"
PRINT "in parentheses|"; (15 AND NOT 7) NOT 3; "|"
PRINT "comparison|"; 15 = NOT 7; "|"
PRINT "NOT first|"; NOT 7 NOT 3; "|"
PRINT "negative|"; -15 NOT 7; "|"
? "shorthand|"; 15 NOT 7; "|"
PRINT 15 NOT 7 USING " ##"; 5
SYSTEM
