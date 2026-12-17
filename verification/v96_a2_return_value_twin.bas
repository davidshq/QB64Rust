$CONSOLE:ONLY
' Verification (2026-12-14): the twin of v96_a1_return_value in plain QB64 (OpenSpec change return-value): each
' RETURN value written as an assignment to the FUNCTION's name and EXIT FUNCTION, and each bare RETURN in a SUB as
' EXIT SUB. QB64pe records it; v96_a1 must print the same.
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
    B%% = v: EXIT FUNCTION
END FUNCTION

FUNCTION UB~%% (v AS DOUBLE)
    UB~%% = v: EXIT FUNCTION
END FUNCTION

FUNCTION Ig% (v AS DOUBLE)
    Ig% = v: EXIT FUNCTION
END FUNCTION

FUNCTION L& (v AS DOUBLE)
    L& = v: EXIT FUNCTION
END FUNCTION

FUNCTION Q&& (v AS DOUBLE)
    Q&& = v: EXIT FUNCTION
END FUNCTION

FUNCTION UL~& (v AS DOUBLE)
    UL~& = v: EXIT FUNCTION
END FUNCTION

FUNCTION S! (v AS DOUBLE)
    S! = v: EXIT FUNCTION
END FUNCTION

FUNCTION D# (v AS DOUBLE)
    D# = v: EXIT FUNCTION
END FUNCTION

FUNCTION F## (v AS _FLOAT)
    F## = v: EXIT FUNCTION
END FUNCTION

FUNCTION T$ (txt AS STRING)
    T$ = txt + txt: EXIT FUNCTION
END FUNCTION

FUNCTION Fixed$3 (txt AS STRING)
    Fixed$3 = txt: EXIT FUNCTION
END FUNCTION

FUNCTION FirstOver& (limit AS LONG)
    DIM i AS LONG
    FOR i = 1 TO 100
        IF i * i > limit THEN FirstOver& = i: EXIT FUNCTION
    NEXT
    FirstOver& = -1: EXIT FUNCTION
END FUNCTION

FUNCTION Halve& (n AS LONG)
    DIM steps AS LONG
    DO
        IF n <= 1 THEN Halve& = steps: EXIT FUNCTION
        n = n \ 2
        steps = steps + 1
    LOOP
END FUNCTION

FUNCTION Kind$ (n AS LONG)
    SELECT CASE n
        CASE IS < 0: Kind$ = "negative": EXIT FUNCTION
        CASE 0
            Kind$ = "zero": EXIT FUNCTION
        CASE ELSE
            Kind$ = "positive": EXIT FUNCTION
    END SELECT
END FUNCTION

FUNCTION Sign& (n AS LONG)
    IF n < 0 THEN Sign& = -1: EXIT FUNCTION ELSE IF n = 0 THEN Sign& = 0: EXIT FUNCTION
    Sign& = 1: EXIT FUNCTION
END FUNCTION

FUNCTION Fact# (n AS LONG)
    IF n <= 1 THEN Fact# = 1: EXIT FUNCTION ELSE Fact# = n * Fact#(n - 1): EXIT FUNCTION
END FUNCTION

FUNCTION Fib& (n AS LONG)
    IF n < 2 THEN Fib& = n: EXIT FUNCTION
    Fib& = Fib&(n - 1) + Fib&(n - 2): EXIT FUNCTION
END FUNCTION

FUNCTION Mixed& (n AS LONG)
    Mixed& = 10
    IF n = 1 THEN EXIT FUNCTION
    IF n = 2 THEN Mixed& = 20: EXIT FUNCTION
    Mixed& = 10 + n
END FUNCTION

SUB CountTo (n AS LONG)
    DIM i AS LONG
    IF n = 0 THEN PRINT "none";: EXIT SUB
    DO
        i = i + 1
        IF i > n THEN EXIT SUB
        PRINT i;
    LOOP
END SUB
