' TEST: check-fail
' No jump enters a part of a `TRY` block (spec `language/try-blocks`, "Leaving a TRY block"): from above, from the
' other part, by `GOSUB`, `ON … GOTO`, `ON ERROR GOTO` and `RESUME`. A jump out, and one inside a part, are free.
$EXTENSIONS:TRYCATCH
GOTO inside
IF x THEN GOSUB inside
ON x GOTO after, caught
ON ERROR GOTO inside
TRY
    x = 1
inside:
    IF x = 2 THEN GOTO inside
    IF x = 3 THEN GOTO after
    GOTO caught
CATCH
caught:
    IF x = 4 THEN GOTO caught
    GOTO inside
END TRY
after:
END
RESUME inside
