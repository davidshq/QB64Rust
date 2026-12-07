$EXTENSIONS:COLLECTIONS
$CONSOLE:ONLY
' Verification (2026-12-07): an item read by a built-in (OpenSpec change lists-and-maps, spec language/collections
' "An item is not every statement's target": "A built-in reads an item"), and an item as the value of a built-in
' statement. QB64pe rejects the $EXTENSIONS line, so this program is judged by tests\verification\diverged.
DIM names AS LIST OF STRING
DIM nums AS LIST OF LONG
DIM back AS LONG
names.Add "Ann"
nums.Add 1234567

' A built-in reads an item.
PRINT LEN(names[0]); UCASE$(names[0])
PRINT LEN(nums[0]); ABS(-nums[0]); STR$(nums[0] + 1)

' An item as the value a statement writes: PUT reads the item, GET reads it back into a variable.
OPEN "v85_e2_item_reads.tmp" FOR BINARY AS #1
PUT #1, 1, nums[0]
GET #1, 1, back
CLOSE #1
KILL "v85_e2_item_reads.tmp"
PRINT back
SYSTEM
