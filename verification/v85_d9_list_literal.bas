$EXTENSIONS:COLLECTIONS
$CONSOLE:ONLY
' Verification (2026-12-07): the list literal (OpenSpec change lists-and-maps, spec language/collections "A list
' literal": "A list of strings", "An argument", "Values are converted", "Empty"; "A nested literal" is task
' 4.1's). QB64pe rejects the brackets, so this program is judged by tests\verification\diverged.
DIM names AS LIST OF STRING
DIM nums AS LIST OF LONG
DIM i AS LONG

' A list of strings.
names = ["Ann", "Bob"]
PRINT names.Count; names[1]

' An argument.
Show [4, 5, 6]

' Values are converted as a store into a LONG converts them.
nums = [1.6, 2, 2.5]
PRINT nums[0]; nums[1]; nums[2]

' Empty.
names = []
PRINT names.Count

' Each run of the statement makes the list anew, with values found in order.
FOR i = 1 TO 3
    nums = [i, i * 10]
    PRINT nums.Count; nums[1];
NEXT
PRINT
Again
Again
PRINT Joined$(["a", "b" + "c", MID$("xyz", 2, 1)])
SYSTEM

SUB Show (l AS LIST OF LONG)
    PRINT l.Count
END SUB

SUB Again
    DIM l AS LIST OF STRING
    l = ["x", "y"]
    l.Add "z"
    PRINT l.Count; l[2]
END SUB

FUNCTION Joined$ (l AS LIST OF STRING)
    DIM i AS LONG, s AS STRING
    FOR i = 0 TO l.Count - 1
        s = s + l[i]
    NEXT
    Joined$ = s
END FUNCTION
