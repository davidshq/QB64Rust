$EXTENSIONS:COLLECTIONS
$CONSOLE:ONLY
' Verification (2026-12-07): a list is a value (OpenSpec change lists-and-maps, spec language/collections "A
' list and a map are values": "A copy is its own", "A list assigned to itself"; "A collection as an argument":
' "The SUB changes the caller's list", "In parentheses"; "What a list or a map is refused for": "SWAP"). QB64pe
' rejects the $EXTENSIONS line, so this program is judged by tests\verification\diverged.
DIM a AS LIST OF LONG
DIM b AS LIST OF LONG
DIM nums AS LIST OF LONG
DIM words AS LIST OF STRING
DIM other AS LIST OF STRING

' A copy is its own.
a.Add 1
a.Add 2
b = a
b.Add 3
PRINT a.Count; b.Count
b[0] = 9
PRINT a[0]; b[0]

' A list assigned to itself.
b = b
PRINT b.Count; b[2]

' The SUB changes the caller's list; in parentheses it changes a copy.
Fill nums
PRINT nums.Count
Fill (nums)
PRINT nums.Count
' A procedure's parameter passed on, and a copy made in a procedure, three times.
Twice nums
PRINT nums.Count
Copies nums
Copies nums
Copies nums
PRINT nums.Count

' Strings are copied, not shared.
words.Add "Ann"
other = words
other[0] = "Bob"
PRINT words[0]; " "; other[0]
PRINT Joined$(words); Joined$((other))
PRINT words.Count; other.Count

' SWAP of two lists.
a.Clear
a.Add 1
b.Clear
b.Add 1
b.Add 2
b.Add 3
SWAP a, b
PRINT a.Count; b.Count
' SWAP of a parameter and a local list: the caller's list is the one swapped, and stays alive.
SwapIn a
a.Add 6
PRINT a.Count; a[0]; a[1]
SYSTEM

SUB Fill (l AS LIST OF LONG)
    l.Add 7
END SUB

SUB SwapIn (l AS LIST OF LONG)
    DIM t AS LIST OF LONG
    t.Add 5
    SWAP l, t
    PRINT l.Count; t.Count
END SUB

SUB Twice (l AS LIST OF LONG)
    Fill l
    Fill l
END SUB

SUB Copies (l AS LIST OF LONG)
    Fill (l)
    PRINT l.Count;
END SUB

FUNCTION Joined$ (l AS LIST OF STRING)
    DIM i AS LONG, s AS STRING
    FOR i = 0 TO l.Count - 1
        s = s + l[i]
    NEXT
    l.Add "x"
    Joined$ = s
END FUNCTION
