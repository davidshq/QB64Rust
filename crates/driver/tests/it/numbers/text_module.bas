' The standard module `Text`, whose file is held to the rules of `next`: characters of one to four bytes.
$CONSOLE:ONLY
$STRINGS:UTF8
IMPORT Text
DIM code AS LONG, s AS STRING, i AS LONG
FOR EACH code IN [65, 233, 8364, 128512]
    s = Text.Char$(code)
    PRINT LEN(s);
    FOR i = 1 TO LEN(s): PRINT ASC(s, i);: NEXT
    PRINT
NEXT
SYSTEM
