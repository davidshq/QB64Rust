' TEST: check-fail
$CONSOLE:ONLY
' What COMMON cannot hand to the program CHAIN starts (measured, verification\v106_x01 to x05): a _BIT and a TYPE with a
' STRING member, as a variable, as one declared above, and as an array with bounds. An array never given bounds is
' accepted. A TYPE with a dynamic member array is refused also when it is declared above.
$UNSTABLE:TYPEFIELDS
TYPE t
    n AS STRING
END TYPE
TYPE owner
    v(1) _DYNAMIC AS LONG
END TYPE
COMMON b AS _BIT
COMMON v AS t
DIM w AS t
COMMON w
DIM o AS owner
COMMON o
COMMON ba() AS _BIT, va() AS t, bare() AS _BIT, bare2() AS t
DIM ba(4) AS _BIT, va(4) AS t
