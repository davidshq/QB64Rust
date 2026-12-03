$CONSOLE:ONLY
DIM parts(1 TO 20) AS STRING, count AS INTEGER, i AS INTEGER

count = Split("Ada,Grace,Alan,,Edsger", ",", parts())
PRINT count; "parts:"
FOR i = 1 TO count
    PRINT i; "["; parts(i); "]"
NEXT
SYSTEM

' Cuts text at each separator, puts the pieces in parts() from 1 on, and gives how many there are.
FUNCTION Split% (text AS STRING, separator AS STRING, parts() AS STRING)
    DIM start AS LONG, found AS LONG, n AS INTEGER
    start = 1
    DO
        found = INSTR(start, text, separator)
        n = n + 1
        IF found = 0 THEN
            parts(n) = MID$(text, start)
            EXIT DO
        END IF
        parts(n) = MID$(text, start, found - start)
        start = found + LEN(separator)
    LOOP
    Split% = n
END FUNCTION
