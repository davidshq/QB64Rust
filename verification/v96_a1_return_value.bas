$CONSOLE:ONLY
' Verification (2026-12-14): RETURN with a FUNCTION's result and a bare RETURN in a SUB, the language extension
' RETURNVALUE (OpenSpec change return-value). QB64pe rejects the $EXTENSIONS line, so this program is judged by its
' diverged output. Its twin v96_a2_return_value_twin writes each RETURN as an assignment to the FUNCTION's name and
' EXIT FUNCTION, or as EXIT SUB, and QB64pe records it; the two print the same.
$EXTENSIONS:RETURNVALUE
' One result of each type, converted as an assignment converts it.
PRINT B%%(100.5); B%%(300); UB~%%(300); Ig%(2.5); Ig%(3.5); L&(-7.5); Q&&(1E+15); UL~&(-1)
PRINT S!(1 / 3); D#(1 / 3); F##(0.1##); T$("ab"); "|"; Fixed$3("abcdef"); "|"; Fixed$3("a"); "|"
' RETURN in a FOR loop, in a DO loop, in a SELECT CASE and in a single-line IF, before ELSE too.
PRINT FirstOver&(50); FirstOver&(100000); Halve&(100)
PRINT Kind$(-3); " "; Kind$(0); " "; Kind$(8)
PRINT Sign&(-2); Sign&(0); Sign&(5)
' A FUNCTION that calls itself.
PRINT Fact#(10); Fib&(20)
' The FUNCTION's name and EXIT FUNCTION beside RETURN.
PRINT Mixed&(1); Mixed&(2); Mixed&(3)
' A bare RETURN in a SUB, from a loop and from a single-line IF.
CountTo 3
PRINT
CountTo 0
PRINT "end"
SYSTEM

FUNCTION B%% (v AS DOUBLE)
    RETURN v
END FUNCTION

FUNCTION UB~%% (v AS DOUBLE)
    RETURN v
END FUNCTION

FUNCTION Ig% (v AS DOUBLE)
    RETURN v
END FUNCTION

FUNCTION L& (v AS DOUBLE)
    RETURN v
END FUNCTION

FUNCTION Q&& (v AS DOUBLE)
    RETURN v
END FUNCTION

FUNCTION UL~& (v AS DOUBLE)
    RETURN v
END FUNCTION

FUNCTION S! (v AS DOUBLE)
    RETURN v
END FUNCTION

FUNCTION D# (v AS DOUBLE)
    RETURN v
END FUNCTION

FUNCTION F## (v AS _FLOAT)
    RETURN v
END FUNCTION

FUNCTION T$ (txt AS STRING)
    RETURN txt + txt
END FUNCTION

FUNCTION Fixed$3 (txt AS STRING)
    RETURN txt
END FUNCTION

FUNCTION FirstOver& (limit AS LONG)
    DIM i AS LONG
    FOR i = 1 TO 100
        IF i * i > limit THEN RETURN i
    NEXT
    RETURN -1
END FUNCTION

FUNCTION Halve& (n AS LONG)
    DIM steps AS LONG
    DO
        IF n <= 1 THEN RETURN steps
        n = n \ 2
        steps = steps + 1
    LOOP
END FUNCTION

FUNCTION Kind$ (n AS LONG)
    SELECT CASE n
        CASE IS < 0: RETURN "negative"
        CASE 0
            RETURN "zero"
        CASE ELSE
            RETURN "positive"
    END SELECT
END FUNCTION

FUNCTION Sign& (n AS LONG)
    IF n < 0 THEN RETURN -1 ELSE IF n = 0 THEN RETURN 0
    RETURN 1
END FUNCTION

FUNCTION Fact# (n AS LONG)
    IF n <= 1 THEN RETURN 1 ELSE RETURN n * Fact#(n - 1)
END FUNCTION

FUNCTION Fib& (n AS LONG)
    IF n < 2 THEN RETURN n
    RETURN Fib&(n - 1) + Fib&(n - 2)
END FUNCTION

FUNCTION Mixed& (n AS LONG)
    Mixed& = 10
    IF n = 1 THEN EXIT FUNCTION
    IF n = 2 THEN RETURN 20
    Mixed& = 10 + n
END FUNCTION

SUB CountTo (n AS LONG)
    DIM i AS LONG
    IF n = 0 THEN PRINT "none";: RETURN
    DO
        i = i + 1
        IF i > n THEN RETURN
        PRINT i;
    LOOP
END SUB
