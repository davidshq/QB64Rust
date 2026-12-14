$EXTENSIONS:DIMINIT, ENUM, COLLECTIONS
$CONSOLE:ONLY
' Verification (2026-12-13): DIM with the value of an enum and of a list (OpenSpec change declare-with-value;
' spec language/arrays-and-types, "A DIM item with a value"). QB64pe rejects every $EXTENSIONS line; this
' program is judged by its output in tests\verification\diverged\. Its twin v93_a4_dim_enum_list_twin uses a
' constant and an array, and QB64pe records it: the output must be the same.
ENUM Side
    North
    South
    East
END ENUM
DIM s AS Side = Side.East
DIM names AS LIST OF STRING = ["Ann", "Bob", "Cy"]
DIM last AS STRING = names[names.Count - 1]
' PRINT of an enum variable prints its member's name: the twin's constant has none, so compare instead.
PRINT s = Side.East; s = Side.South; names.Count; names[0]; " "; last
SYSTEM
