$EXTENSIONS:OPASSIGN, COLLECTIONS
$CONSOLE:ONLY
' Verification (2026-12-14): +=, -= and *= on an item of a list and of a map (OpenSpec change compound-assign;
' spec language/compound-assignment, "The targets of a compound assignment"). QB64pe rejects every
' $EXTENSIONS line; this program is judged by its output in tests\verification\diverged\. Its twin
' v94_c2_opassign_items_twin uses arrays, and QB64pe records it: the output must be the same.
TYPE Person
    age AS INTEGER
END TYPE
DIM SHARED calls AS INTEGER
DIM nums AS LIST OF LONG, words AS LIST OF STRING, people AS LIST OF Person, ages AS MAP OF STRING TO LONG
DIM p AS Person
nums.Add 4: nums.Add 10
nums[0] += 1: nums[1] *= 3: PRINT nums[0]; nums[1]
words.Add "ab": words[0] += "cd": PRINT words[0]
p.age = 30: people.Add p
people[0].age -= 5: PRINT people[0].age
ages["Ann"] = 40: ages["Ann"] += 2: PRINT ages["Ann"]
' A FUNCTION in the item's index is called once.
nums[NextIdx%] += 100: PRINT nums[1]; calls
SYSTEM

FUNCTION NextIdx%
    calls = calls + 1
    NextIdx% = 1
END FUNCTION
