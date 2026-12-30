' TEST: cpp-next
' Whole numbers of the edition `next` that need no check: the types of the operands say that the result fits. So the
' program does not get the header `num_rt.h`.
$EXTENSIONS:QB64RUST
DIM a(10) AS LONG, i AS LONG, n AS INTEGER, q AS _INTEGER64, u AS _UNSIGNED LONG, b AS _UNSIGNED _BYTE
PRINT a(i + 1); a(2 * i - 3)
PRINT i + 1; i * i; n - u; -i; u \ 256; q MOD 10
q = i * n
i = n
i = 70000
n = b
b = i AND 255
u = _CAST(_UNSIGNED LONG, i)
IF i < u AND n >= b THEN PRINT i = q
SYSTEM
