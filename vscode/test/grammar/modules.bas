' SYNTAX TEST "source.qb64rust" "module words"
$EXTENSIONS:MODULES
' <------------------- keyword.control.directive.metacommand.qb64rust
Module Words
' <------ keyword.control.qb64rust
'      ^^^^^ - keyword.control.qb64rust
Export Tidy, Pad
' <------ keyword.control.qb64rust
'      ^^^^ - keyword.control.qb64rust
Import Lists As L
' <------ keyword.control.qb64rust
'            ^^ keyword.control.qb64rust
'      ^^^^^ - keyword.control.qb64rust
IMPORT Tidy FROM Words
' <------ keyword.control.qb64rust
'           ^^^^ keyword.control.qb64rust
_IMPORT Sums _FROM "lib/sums.bas"
' <------- keyword.control.qb64rust
'            ^^^^^ keyword.control.qb64rust
'                  ^^^^^^^^^^^^^^ string.quoted.double.qb64rust
_MODULE Lists
' <------- keyword.control.qb64rust
x = import + 1
'   ^^^^^^ - keyword.control.qb64rust
y = from + module
'   ^^^^ - keyword.control.qb64rust
'          ^^^^^^ - keyword.control.qb64rust
PRINT 1: IMPORT Words
'        ^^^^^^ keyword.control.qb64rust
