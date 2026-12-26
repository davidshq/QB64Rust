$CONSOLE:ONLY
' Slice (OpenSpec change libqb-without-streams): GET and PUT in turn on one file, without naming a position after
' the first. Each goes on where the last one ended. On the web, 0.10 read and wrote at wrong places.
' Also a PUT past the end of the file, a file changed through a second number, and a RANDOM file's records.
OPEN "s163.tmp" FOR BINARY AS #1
a$ = "0123456789": PUT #1, 1, a$
a$ = "AB": PUT #1, 1, a$
b$ = SPACE$(3): GET #1, , b$
PRINT "[1] "; b$; SEEK(1)
a$ = "xy": PUT #1, , a$
GET #1, , b$
PRINT "[2] "; b$; SEEK(1)
b$ = SPACE$(10): GET #1, 1, b$
PRINT "[3] "; b$; SEEK(1)
a$ = "end": PUT #1, 15, a$
b$ = SPACE$(17): GET #1, 1, b$
FOR i% = 1 TO 17: PRINT ASC(b$, i%);: NEXT
PRINT LOF(1)
OPEN "s163.tmp" FOR BINARY AS #2
b$ = SPACE$(2): GET #1, 1, b$
a$ = "Z": PUT #2, 1, a$
CLOSE #2
GET #1, 1, b$
PRINT "[4] "; b$
CLOSE #1
OPEN "s163.tmp" FOR RANDOM AS #1 LEN = 2
FIELD #1, 2 AS r$
FOR i% = 1 TO 3
    GET #1, i%
    LSET r$ = CHR$(96 + i%) + RIGHT$(r$, 1)
    PUT #1, i%
NEXT
GET #1, 1: PRINT "[5] "; r$;
GET #1: PRINT r$;
GET #1: PRINT r$
CLOSE #1
KILL "s163.tmp"
SYSTEM
