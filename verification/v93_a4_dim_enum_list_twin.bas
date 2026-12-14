$CONSOLE:ONLY
' Verification (2026-12-13): the twin of v93_a3_dim_enum_list in plain QB64 (OpenSpec change
' declare-with-value): a constant for the enum's member and an array for the list. QB64pe records it; v93_a3
' must print the same.
CONST South = 1, East = 2
DIM s AS LONG: s = East
DIM names(2) AS STRING: names(0) = "Ann": names(1) = "Bob": names(2) = "Cy"
DIM last AS STRING: last = names(UBOUND(names))
PRINT s = East; s = South; UBOUND(names) + 1; names(0); " "; last
SYSTEM
