' SYNTAX TEST "source.qb64rust" "TRY blocks"
$EXTENSIONS:TRYCATCH
' <------------------- keyword.control.directive.metacommand.qb64rust
Try
' <--- keyword.control.qb64rust
_CATCH
' <------ keyword.control.qb64rust
Finally
' <------- keyword.control.qb64rust
_FINALLY ' last
' <-------- keyword.control.qb64rust
End Try
' <--- keyword.control.qb64rust
'   ^^^^ keyword.control.qb64rust
END _TRY
' <--- keyword.control.qb64rust
'   ^^^^ keyword.control.qb64rust
PRINT 1: TRY: ERROR 100: CATCH ' nothing
'        ^^^ keyword.control.qb64rust
'                        ^^^^^ keyword.control.qb64rust
try = catch + 1
' <--- - keyword.control.qb64rust
'     ^^^^^ - keyword.control.qb64rust
finally = 1
' <------- - keyword.control.qb64rust
