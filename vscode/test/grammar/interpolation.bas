' SYNTAX TEST "source.qb64rust" "interpolated strings"
$EXTENSIONS:INTERPOLATION
PRINT $"{n} items, {LEN(a$)}"
'     ^^ string.quoted.double.interpolated.qb64rust punctuation.definition.string.begin.qb64rust
'       ^ punctuation.section.embedded.begin.qb64rust
'        ^ meta.embedded.expression.qb64rust - string.quoted.double.qb64rust
'         ^ punctuation.section.embedded.end.qb64rust
'          ^^^^^^^^ string.quoted.double.interpolated.qb64rust
'          ^^^^^^^^ - meta.embedded
'                   ^^^ support.function.qb64rust
'                           ^ punctuation.definition.string.end.qb64rust
'                            ^ - string
PRINT $"say ""hi"" {{n}}": x = 1
'           ^^ constant.character.escape.qb64rust
'                  ^^ constant.character.escape.qb64rust
'                    ^ - meta.embedded
'                     ^^ constant.character.escape.qb64rust
'                         ^^^^^^ - string
PRINT $"{"x" + y$} 'not a comment"
'        ^^^ string.quoted.double.qb64rust
'                  ^^^^^^^^^^^^^^ string.quoted.double.interpolated.qb64rust
'                  ^^^^^^^^^^^^^^ - comment
PRINT a$"x"
'      ^ storage.type.suffix.qb64rust
'       ^^^ - string.quoted.double.interpolated
x = $"cut at the line end
'   ^^^^^^^^^^^^^^^^^^^^^ string.quoted.double.interpolated.qb64rust
PRINT 1
' <----- support.function.qb64rust
