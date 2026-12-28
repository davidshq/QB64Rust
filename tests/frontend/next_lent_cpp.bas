' TEST: cpp-next
' An element of a resizable array passed `BYREF`: the call notes the array, and each resize of a resizable one looks first.
$EXTENSIONS:QB64RUST
DIM SHARED a() AS LONG
DIM n AS LONG, fixed(n) AS LONG
REDIM a(3)
Change(BYREF a(1))
n = Changed(BYREF a(n), n)
Change(BYREF fixed(0))
ERASE a, fixed
SYSTEM
SUB Change (BYREF x AS LONG)
    x = 1
END SUB
FUNCTION Changed (BYREF x AS LONG, y AS LONG) RETURNS LONG
    x = y
    RETURN x
END FUNCTION
