' TEST: warnings
' `sets-clock` (spec `compiler/lints`, "A statement that sets the clock"). Reported: `DATE$ =` on line 9,
' `TIME$ =` on line 10, `time$ =` in lower case on line 11, `TIME$ =` in a single-line IF on line 12, `DATE$ =`
' in `SetDay` on line 18, and `TIME$ =` in `inc/sets_clock.bi` on its line 2. Not reported: reading `DATE$` and
' `TIME$` on lines 13 and 14.
$CONSOLE:ONLY
'$INCLUDE:'inc/sets_clock.bi'
d$ = "01-02-2003"
DATE$ = d$
TIME$ = "12:34:56"
time$ = "00:00"
IF LEN(d$) THEN TIME$ = "00"
PRINT DATE$
PRINT TIME$
SetDay

SUB SetDay
    DATE$ = "01-01-1990"
END SUB
