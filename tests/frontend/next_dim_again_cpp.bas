' TEST: cpp-next
' In the edition `next` a `DIM` that can run again sets its variables: in a loop, or below a label. One that runs once adds
' nothing. An element of a fixed array is passed `BYREF`, so nothing of `lent_rt.h` is here either.
$EXTENSIONS:QB64RUST
DIM once AS LONG, text AS STRING, table(3) AS LONG
FOR i AS LONG = 1 TO 2
    DIM n AS LONG, s AS STRING, a(3) AS LONG, r() AS LONG
    REDIM r(i)
    Change(BYREF a(1))
NEXT
GOTO below
below:
DIM j AS LONG
SYSTEM
SUB Change (BYREF x AS LONG)
    x = 1
END SUB
