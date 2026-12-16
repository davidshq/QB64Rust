$EXTENSIONS:OPASSIGN, RETURNVALUE
$CONSOLE:ONLY
' Verification (2026-12-16): a compound assignment to a FUNCTION's named results (spec
' language/compound-assignment; review of pull request 44). The first named result shares the FUNCTION's
' result variable, and `first += 1` adds to it as `second += 1` adds to the second, for a number and a string.
' QB64pe rejects every $EXTENSIONS line; this program is judged by its output in tests\verification\diverged\.
a&, b& = Pair()
PRINT a&; b&
w$, n& = Words()
PRINT w$; n&
SYSTEM

FUNCTION Pair () RETURNS (first AS LONG, second AS LONG)
    first = 1
    second = 10
    first += 1
    first *= 5
    first -= 3
    second += 1
END FUNCTION

FUNCTION Words () RETURNS (w AS STRING, n AS LONG)
    w = "a"
    w += "b"
    n = 1
    n += LEN(w)
END FUNCTION
