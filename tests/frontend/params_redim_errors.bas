' TEST: check-fail
' `BYREF REDIM` in a header belongs to the edition `next`; `PARAMS` alone does not have it.
$EXTENSIONS:PARAMS
SUB Grow (BYREF REDIM x() AS LONG)
END SUB
SUB Bad (REDIM x() AS LONG)
END SUB
