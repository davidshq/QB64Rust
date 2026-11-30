' SYNTAX TEST "source.qb64rust" "extension words"
$EXTENSIONS:ENUM
' <---------------- keyword.control.directive.metacommand.qb64rust
Enum Hue
' <---- keyword.control.qb64rust
Red
' <--- - keyword.control.qb64rust
End Enum
' <--- keyword.control.qb64rust
'   ^^^^^ keyword.control.qb64rust
_ENUM Fruit
' <----- keyword.control.qb64rust
END _ENUM
' <--- keyword.control.qb64rust
'   ^^^^^^ keyword.control.qb64rust
x = enum + 1
'   ^^^^ - keyword.control.qb64rust
PRINT 1: ENUM Light
'        ^^^^ keyword.control.qb64rust
