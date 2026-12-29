' TEST: check-fail-next
' A value that may be a fraction where a whole number is needed, in the edition `next` (design D5 of `next-numbers`).
$EXTENSIONS:QB64RUST
$CONSOLE:ONLY
TYPE Small
    n AS LONG
END TYPE
DIM avg AS LONG, sum AS LONG, n AS LONG, k AS LONG, d AS DOUBLE, s AS SINGLE, f AS _FLOAT, t AS STRING, i AS INTEGER
DIM a(10) AS LONG, r AS Small, l AS LIST OF LONG, m AS MAP OF STRING TO LONG, u AS _UNSIGNED _BYTE
' Each row of the design's table, into a variable.
avg = sum / n
n = VAL(t)
n = 2 ^ 10
n = d
n = d * 2 + 1
n = 2.5
k *= 1.5
' Every other store.
i = s
u = f
r.n = d
a(1) = sum / n
l = [1, d]
m["a"] = d / 2
ASC(t, 1) = d
' An argument and a FUNCTION's result.
Take(sum / n)
Take(VAL(t))
PRINT Half(3)
' An index and a bound.
PRINT a(n / 2)
a(d) = 1
PRINT l[n / 2]
DIM b() AS LONG
REDIM b(n / 2)
REDIM b(1 TO d)
DIM c(n / 2) AS LONG
' The operands of `\` and `MOD`.
PRINT d \ 2
PRINT 7 \ d
PRINT d MOD 2
PRINT 7 MOD (n / 2)
' `ON ... GOTO`.
ON d GOTO here
ON n / 2 GOTO here
here:
' The slots of the built-ins.
LOCATE 5, (80 - LEN(t)) / 2
PRINT LEFT$(t, LEN(t) / 2)
PRINT LEFT$(t, 3000000000)
PRINT HEX$(d)
PRINT SPACE$(d)
PRINT CHR$(n / 2)
COLOR d
END d
' `FOR`.
FOR n = 1 TO 10 STEP .5: NEXT
FOR n = 1 TO 10 STEP k / 2: NEXT
FOR n = d TO 10: NEXT
FOR n = k / 2 TO 10: NEXT
' A fraction that no type holds.
s = 1D+300
' These are fine: a written whole number, a conversion, a position on the screen and a FOR's limit.
n = 1E3: n = 4#: n = CLNG(d): n = INT(d): n = FIX(d): n = sum \ k: n = VAL(t, LONG): n = _SHL(1, 10)
n = INT(RND * 6) + 1: PRINT a(2.0): n = _MOUSEX: n = _CEIL(d): d = n / 2
_PRINTSTRING ((640 - n) / 2, 10), t
FOR n = 1 TO k / 2: NEXT
SUB Take (n AS LONG)
END SUB
FUNCTION Half& (n AS LONG)
    Half = n / 2
END FUNCTION
