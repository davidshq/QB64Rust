' TEST: check-ok
' Spec language/shared-records, "Shared records with the feature off", scenario "A variable named nothing":
' with no $EXTENSIONS line, REF, NEW and NOTHING are ordinary names. What it prints is tested by a
' verification program.
nothing = 3: PRINT nothing
new = nothing + 1
ref = new * 2
PRINT new, ref
