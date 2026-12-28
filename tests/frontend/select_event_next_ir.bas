' TEST: ir-next
' A program that handles an event copies a selector that is a variable: the handler can run between two tests.
$EXTENSIONS:QB64RUST
DIM SHARED t AS STRING
ON TIMER(1) Tick
TIMER ON
SELECT CASE t
    CASE "a": t = "b"
END SELECT
SUB Tick
    t = "c"
END SUB
