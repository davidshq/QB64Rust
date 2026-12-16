' SYNTAX TEST "source.qb64rust" "lists and maps"
$EXTENSIONS:COLLECTIONS
' <----------------------- keyword.control.directive.metacommand.qb64rust
Dim names As List Of String
'         ^^ storage.modifier.qb64rust
'            ^^^^^^^ keyword.control.qb64rust
'                    ^^^^^^ storage.type.qb64rust
Dim index As Map Of String To List Of Long
'            ^^^^^^ keyword.control.qb64rust
'                   ^^^^^^ storage.type.qb64rust
'                          ^^ keyword.control.qb64rust
'                             ^^^^^^^ keyword.control.qb64rust
'                                     ^^^^ storage.type.qb64rust
Dim a As List Of Long, b As Map Of Long To Rec
'        ^^^^^^^ keyword.control.qb64rust
'                           ^^^^^^ keyword.control.qb64rust
'                                          ^^^ - keyword.control.qb64rust
Function Pair (a As String) Returns List Of String
'                           ^^^^^^^ storage.modifier.qb64rust
'                                   ^^^^^^^ keyword.control.qb64rust
'                                           ^^^^^^ storage.type.qb64rust
map(1, 2) = list + 1
' <--- - keyword.control.qb64rust
'           ^^^^ - keyword.control.qb64rust
Dim Map(5) As Integer
'   ^^^ - keyword.control.qb64rust
x = of + 1
'   ^^ - keyword.control.qb64rust
