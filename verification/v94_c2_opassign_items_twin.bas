$CONSOLE:ONLY
' Verification (2026-12-14): the twin of v94_c1_opassign_items in plain QB64 (OpenSpec change
' compound-assign): arrays for the lists and the map, and each compound assignment in the long form,
' t = t + (v), with an index that is not a constant stored first in a variable. QB64pe records it; v94_c1
' must print the same.
TYPE Person
    age AS INTEGER
END TYPE
DIM SHARED calls AS INTEGER
DIM nums(1) AS LONG, words(0) AS STRING, people(0) AS Person, ages(0) AS LONG
nums(0) = 4: nums(1) = 10
nums(0) = nums(0) + (1): nums(1) = nums(1) * (3): PRINT nums(0); nums(1)
words(0) = "ab": words(0) = words(0) + ("cd"): PRINT words(0)
people(0).age = 30
people(0).age = people(0).age - (5): PRINT people(0).age
ages(0) = 40: ages(0) = ages(0) + (2): PRINT ages(0)
' A FUNCTION in the item's index is called once.
k = NextIdx%: nums(k) = nums(k) + (100): PRINT nums(1); calls
SYSTEM

FUNCTION NextIdx%
    calls = calls + 1
    NextIdx% = 1
END FUNCTION
