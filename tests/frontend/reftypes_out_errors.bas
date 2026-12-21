' TEST: check-fail
' A reference, and what holds one, has no meaning outside the running program (spec `language/shared-records`, "What a
' reference is refused for").
$CONSOLE:ONLY
$EXTENSIONS:QB64RUST
$UNSTABLE:TYPEFIELDS
DECLARE LIBRARY
    SUB outside (BYVAL c AS City OR NOTHING)
    SUB outsideo (o AS Order)
    FUNCTION found (BYVAL n AS LONG) RETURNS City OR NOTHING
END DECLARE
REF TYPE City
    cname AS STRING
    men AS LONG
END TYPE
TYPE Order
    n AS LONG
    dest AS City OR NOTHING
END TYPE
TYPE Plan
    o AS Order
END TYPE
COMMON w AS City OR NOTHING
COMMON SHARED o2 AS Order
DIM c AS City = NEW City, o AS Order, p AS Plan, l AS LIST OF City, m AS MAP OF LONG TO City
DIM a(5) AS City OR NOTHING, ao(5) AS Order, mb AS _MEM, n AS LONG, s AS STRING
PRINT c
PRINT c; n
PRINT "x"; l
PRINT #1, c
PRINT USING "##"; c
LPRINT c
WRITE c
WRITE #1, c
INPUT c
INPUT #1, c
LINE INPUT c
READ c
GET #1, , c
GET #1, , o
GET #1, , a()
PUT #1, , c
PUT #1, , o
PUT #1, , p
PUT #1, , ao()
PUT #1, , l
GET (0, 0)-(9, 9), a(0)
PUT (0, 0), a(0)
n = LEN(c)
n = LEN(o)
n = LEN(a())
n = LEN(a(1))
n = LEN(l)
mb = _MEM(c)
mb = _MEM(o)
mb = _MEM(a())
mb = _MEMELEMENT(a(0))
_MEMPUT mb, mb.OFFSET, c
_MEMPUT mb, mb.OFFSET, o
_MEMGET mb, mb.OFFSET, c
_MEMFILL mb, mb.OFFSET, 8, c
c = _MEMGET(mb, mb.OFFSET, City)
n = VARPTR(c)
n = VARPTR(a(0))
n = VARSEG(c)
n = VARPTR(o)
s = VARPTR$(c)
n = SADD(c)
n = _OFFSET(c)
n = _OFFSET(o)
OPEN "x" FOR RANDOM AS #1
FIELD #1, 8 AS c
s = STR$(c)
s = _TOSTR$(c)
n = ABS(c)
n = INT(c)
s = LEFT$(c, 1)
LSET c = "x"
MID$(c, 1) = "x"
l.Sort
_ARRAYCOPY a() TO a()
IF c.men THEN n = 1
n = l(0)
BEEP c
FOR c = 1 TO 2: NEXT
FOR n = c TO 5: NEXT
ERASE c
REDIM c(5) AS City OR NOTHING
CALL ABSOLUTE(c, n)
ON c GOTO 10
10 END c
