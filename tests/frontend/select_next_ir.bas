' TEST: ir-next
' When the edition `next` copies a selector that is a variable: not in the first SELECT, where nothing can change it
' between two tests; in the others a FUNCTION in a CASE can, or the body of a CASE.
$EXTENSIONS:QB64RUST
DIM SHARED t AS STRING
SELECT CASE t
    CASE "a", UCASE$(t): t = "b"
    CASE "b" TO "d": t = "c"
END SELECT
SELECT CASE t
    CASE "a": t = "b"
    CASE "b" TO Last(): t = "c"
END SELECT
SELECT EVERYCASE t
    CASE "a": t = "b"
    CASE "b": t = "c"
END SELECT
FUNCTION Last () RETURNS STRING
    SELECT CASE LEN(t)
        CASE 1.5: RETURN "x"
        CASE ELSE: RETURN "y"
    END SELECT
END FUNCTION
