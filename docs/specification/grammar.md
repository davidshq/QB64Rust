# The grammar

The syntax of the core language of the edition `next`, in the notation of chapter 1. The productions are grouped by
the chapters of the specification. A chapter shows the productions of its sections,
copied from here by `tools\specification\specification.py render`.

`crates\syntax\tests\it\grammar.rs` reads this file and holds it to the compiler's parser: on the repository's
programs, and on copies of them with one token changed, the two must accept and reject the same programs. The
differences that are meant are listed in `tests\specification\grammar-differences.list`, each with the rule that
states what the grammar cannot.

A name in lower case is a token. Between two tokens there may be blanks, a line continuation, and at the end of a
line a comment (chapter 2); the productions over tokens leave them out.

## 2. Source text, lines, tokens, names

### Words and names

A word is the text of a name, of a reserved word or of a library statement's name.

```ebnf
word        = word_start { word_char } { "." word_char { word_char } } [ type_suffix ] .
word_start  = letter | "_" .
word_char   = letter | digit | "_" .
letter      = "A" … "Z" .
digit       = "0" … "9" .
type_suffix = "~%%" | "~&&" | "~%&" | "~`" { digit } | "%%" | "%&" | "~%" | "~&" | "&&" | "##"
            | "%" | "&" | "!" | "#" | "$" { digit } | "`" { digit } .
```

A name is a word that the extensions of `next` do not reserve. `value_name` is a name that can stand as a value.

```ebnf
name       = <a word with none of ENUM, ENUMNAME, ENUMVALID, MODULE, EXPORT, IMPORT, REF, NEW, NOTHING, TRY, CATCH and FINALLY as a part between dots> .
value_name = <a name other than AND, ELSE, EQV, IMP, MOD, NOT, OR, THEN, TO, XOR, _ANDALSO, _NEGATE and _ORELSE> .
```

Two words that a name may not hold are the names of functions of enums, and stand before their arguments.

```ebnf
enum_function = <ENUMNAME or ENUMVALID, with any type suffix> .
```

### Numbers

```ebnf
number         = digits [ type_suffix ]
               | ( digits "." { digit } | "." digits ) [ float_suffix ]
               | ( digits [ "." { digit } ] | "." digits ) exponent
               | "&H" { hex_digit } [ type_suffix ]
               | "&O" { octal_digit } [ type_suffix ]
               | "&B" { binary_digit } [ type_suffix ] .
digits         = digit { digit } .
float_suffix   = "!" | "#" | "##" .
exponent       = ( "E" | "D" | "F" ) [ "+" | "-" ] { digit } .
hex_digit      = digit | "A" … "F" .
octal_digit    = "0" … "7" .
binary_digit   = "0" | "1" .
```

### Strings

A string that the line ends before its closing quote ends there.

```ebnf
string       = `"` { <any character but a line end or "> } [ `"` ] .
interp_start = "$" `"` .
interp_text  = interp_char { interp_char } .
interp_char  = <any character but a line end, ", { or }> | "{{" | "}}" | `""` .
interp_end   = `"` .
```

### Signs

`+=`, `-=` and `*=` are one token each when nothing stands between the sign and the `=`. Written apart, they are
two tokens.

### Comments

A comment, from `'` or the word `REM` to the end of the line, is left out between tokens. One is read: a comment
that starts with `REM` right after `THEN` is the word `REM`, and makes its `IF` a single-line `IF` (chapter 10).

### Lines and statements

A file is lines, and a line is statements separated by `:`. A line may begin with a line number and a label.
Metacommand lines and the lines a `$IF` leaves out are not part of the file here (chapter 3).

```ebnf
SourceFile    = LinePrefix [ FileStatement ] { Separator [ FileStatement ] } .
FileStatement = Statement | Procedure .
Separator     = ":" | newline LinePrefix .
LinePrefix    = [ number ] [ label ":" ] .
Body          = { [ Statement ] Separator } .
newline       = <a line end: CR LF, LF or CR> .
```

`Body` is the statements inside a block, each followed by its separator; the word that closes the block follows the
last separator.

```ebnf
Statement = AssignmentStatement | Declaration | FlowStatement | ProcedureStatement | ArrayStatement
          | ModuleStatement | ErrorStatement | LibraryStatement .
```

### Words a name may not be

The reserved words are listed in the reference's appendix. These statement words start a statement of their own, so
a statement that begins with one is never an assignment: `PRINT`, `LPRINT`, `WRITE`, `INPUT`, `FIELD`, `DIM`,
`REDIM`, `COMMON`, `DEFINT`, `DEFLNG`, `DEFSNG`, `DEFDBL`, `DEFSTR`, `CONST`, `SHARED`, `STATIC`, `LET`, `END`,
`SYSTEM`, `STOP`, `RUN`, `CALL`, `EXIT`, `ON`, `RESUME`, `ERROR`, `GOTO`, `GOSUB`, `RETURN`, `DATA`, `READ`,
`RESTORE`, `IF`, `FOR`, `DO`, `WHILE`, `SELECT`, `TYPE`, `DEF`, `DECLARE`, `SUB`, `FUNCTION`, and the words that
close blocks: `ELSE`, `ELSEIF`, `ENDIF`, `NEXT`, `LOOP`, `WEND` and `CASE`. The other statement words, `CLOSE`,
`ERASE`, `OPTION`, `SWAP`, `LSET`, `RSET`, `LINE`, `DEFINE`, `_DEFINE`, `_CONTINUE`, `_MEMPUT`, `_MEMFILL` and
`_ARRAYCOPY`, and the reserved words cannot name the SUB a statement calls. The other statement words but `OPTION`,
`DEFINE` and `_DEFINE` are assigned to only when `=` follows them directly. A type suffix makes any of them a name
again.

```ebnf
target_name  = <a name, but not a statement word without a type suffix> .
indexed_name = <a target_name, but not another statement word without a type suffix other than OPTION, DEFINE and _DEFINE> .
sub_name     = <a target_name, but not a reserved word or another statement word without a type suffix> .
label        = <a name with no type suffix that is no reserved word, END or SYSTEM> .
plain_name   = <a name with no dot and no type suffix> .
```

Where a declaration names a variable or a procedure, blanks may stand around the dots of its name.

```ebnf
DeclaredName = name { "." name } .
```

## 4. Types

The words of a type are taken up to the end of the clause; chapter 4 says which words make a type. Where `LIST`
or `MAP` is followed by `OF`, the type is a list or a map. Before a declaration's names, `_UNSIGNED` followed by a
word is part of the type. `NOTHING` stands only after `OR`, as in `City OR NOTHING`.

```ebnf
Type           = CollectionType | WordType .
WordType       = ( ( type_word | OrNothing ) { TypePart } | ( "LIST" | "MAP" ) [ ( not_of | OrNothing ) { TypePart } ] )
                 [ "*" ( number | name ) ] .
TypePart       = type_part | OrNothing .
OrNothing      = "OR" [ "NOTHING" ] .
LeadingType    = [ "_UNSIGNED" | "UNSIGNED" ] lead_word [ "*" ( number | name ) ] .
CollectionType = "LIST" "OF" ElementType | "MAP" "OF" ElementType "TO" ElementType .
ElementType    = CollectionType | WordType .
type_word      = <a name other than LIST, MAP and OR> .
type_part      = <a name other than OR> .
not_of         = <a name other than OF and OR> .
lead_word      = <a name other than _UNSIGNED and UNSIGNED> .
```

## 5. Declarations

```ebnf
Declaration      = DimStatement | RedimStatement | CommonStatement | SharedStatement | StaticStatement
                 | DefTypeStatement | ConstStatement | OptionStatement | TypeBlock | EnumBlock .
DimStatement     = "DIM" [ "SHARED" ] DimList .
RedimStatement   = "REDIM" ( [ RedimWord ] ( "AS" LeadingType name | item_name )
                           | RedimWord RedimWord ( "AS" LeadingType name | third_name ) )
                   RedimRest { "," name RedimRest } .
third_name       = <a name other than AS> .
RedimWord        = "_PRESERVE" | "_RETAIN" | "SHARED" .
CommonStatement  = "COMMON" [ "SHARED" ] [ "/" [ name ] "/" ] DimList .
SharedStatement  = "SHARED" DimList .
StaticStatement  = "STATIC" DimList .
DimList          = ( "AS" LeadingType name | item_name ) DimRest { "," name DimRest } .
DimRest          = { "." name } [ Bounds ] [ "AS" Type ] [ "=" Expression ] .
RedimRest        = [ Bounds ] { "." name [ Bounds ] } [ "AS" Type ] [ "=" Expression ] .
item_name        = <a name other than AS, SHARED, _PRESERVE and _RETAIN> .
Bounds           = "(" [ Bound { "," Bound } ] ")" .
Bound            = Expression [ "TO" Expression ] .
DefTypeStatement = ( "DEFINT" | "DEFLNG" | "DEFSNG" | "DEFDBL" | "DEFSTR" ) LetterRange { "," LetterRange }
                 | ( "_DEFINE" | "DEFINE" ) LetterRange { "," LetterRange } "AS" Type .
LetterRange      = letter_word [ "-" letter_word ] .
letter_word      = <a word that is one letter or _> .
ConstStatement   = "CONST" ConstItem { "," ConstItem } .
ConstItem        = name [ "AS" Type ] "=" ConstExpression .
OptionStatement  = "OPTION" ( "BASE" number { option_token } | "_EXPLICIT" | "_EXPLICITARRAY"
                 | "EXPLICIT" | "EXPLICITARRAY" ) .
option_token     = <any token but a line end, : or ELSE> .
```

Records and enums are blocks of their own lines.

```ebnf
TypeBlock  = [ "REF" ] "TYPE" name BlockSeparator { [ Field ] BlockSeparator } "END" "TYPE" .
Field      = [ Marker ] "AS" LeadingType FieldName { "," FieldName }
           | Marker field_name FieldTail FieldEnd
           | unmarked_name FieldTail FieldEnd
           | Marker Bounds { Marker } FieldEnd .
FieldEnd   = "AS" FieldType { Marker } .
FieldName  = { Marker } listed_name FieldTail .
FieldTail  = { Marker } [ Bounds { Marker } ] .
FieldType  = CollectionType
           | ( ( field_type_word | OrNothing ) { TypePart } | ( "LIST" | "MAP" ) [ ( not_of | OrNothing ) { TypePart } ] )
             [ "*" ( number | name ) ] .
field_name = <a name other than AS> .
unmarked_name   = <a name other than AS, _DYNAMIC and _STATIC> .
listed_name     = <a name other than _DYNAMIC and _STATIC> .
field_type_word = <a name other than LIST, MAP, OR, _DYNAMIC and _STATIC> .
Marker     = "_DYNAMIC" | "_STATIC" .
EnumBlock  = "ENUM" name BlockSeparator { [ name [ "=" Expression ] ] BlockSeparator } "END" "ENUM" .
BlockSeparator = ":" | newline .
```

## 7. Expressions

### Form

```ebnf
Expression     = Operand Tail .
Tail           = { Operation } .
Operation      = BinaryOperator Operand | "^" PowerOperand .
Operand        = { PrefixOperator } Primary .
PowerOperand   = [ ( "-" { "+" } | "NOT" ) { PrefixOperator } ] Primary .
PrefixOperator = "-" { "+" } | "NOT" | "_NEGATE" .
BinaryOperator = "=" | OtherOperator .
OtherOperator  = ( "+" | "-" ) { "+" } | "*" | "/" | "\" | "MOD" | "<>" | "<" | ">" | "<=" | ">="
               | "AND" | "OR" | "XOR" | "EQV" | "IMP" | "_ANDALSO" | "_ORELSE" .
```

### Operands

```ebnf
Primary            = ( string | ValueStart | value_name [ Arguments ] ) Postfix .
ValueStart         = ListLiteral | "(" Expression ")" | OtherStart .
OtherStart         = number | InterpolatedString | "INPUT$" FileArguments | enum_function Arguments
                   | NewRecord | "NOTHING" .
NewRecord          = "NEW" name [ "(" [ NewField { "," NewField } [ "," ] ] ")" ] .
NewField           = name "=" Expression .
Postfix            = { Selector } .
Selector           = "." name [ Arguments ] | "[" Expression "]" .
Arguments          = "(" [ Argument ] { "," [ Argument ] } ")" .
FileArguments      = "(" [ Argument ] "," "#" Argument { "," [ Argument ] } ")" .
Argument           = [ "BYREF" ] Expression | TypeArgument .
TypeArgument       = [ "_UNSIGNED" ] ( TypeWord | ( "STRING" | "_BIT" ) "*" number ) .
TypeWord           = "_BIT" | "_BYTE" | "INTEGER" | "LONG" | "_INTEGER64" | "_OFFSET"
                   | "SINGLE" | "DOUBLE" | "_FLOAT" | "STRING" | "_MEM" .
ListLiteral        = "[" [ Expression { "," Expression } ] "]" .
InterpolatedString = interp_start { interp_text | "{" Expression "}" } interp_end .
```

An expression with no comparison and no logical operator outside parentheses:

```ebnf
Sum = Operand { ( ( "+" | "-" ) { "+" } | "*" | "/" | "\" | "MOD" ) Operand | "^" PowerOperand } .
```

In some statements a word at the start of an expression has another meaning: `USING` in a `PRINT`; `ERROR`,
`LOCAL` and the events' words after `ON`; and after `END`, the words that make `END` close a block. There the
expression begins otherwise.

```ebnf
PrintExpression = ( PrefixOperator Operand | ( string | ValueStart | print_name [ Arguments ] ) Postfix ) Tail .
OnExpression    = ( PrefixOperator Operand | ( string | ValueStart | on_name [ Arguments ] | "KEY" ) Postfix ) Tail .
EndExpression   = ( PrefixOperator Operand | ( string | ValueStart | end_name [ Arguments ] ) Postfix ) Tail .
print_name      = <a value_name other than USING> .
on_name         = <a value_name other than ERROR, LOCAL, TIMER, KEY, STRIG, PEN, COM and UEVENT> .
end_name        = <a value_name other than IF, SELECT, SUB, FUNCTION, DEF, TYPE and DECLARE> .
```

## 8. Constant expressions

A constant's expression may have a `+` before an operand, and the operator `ROOT`.

```ebnf
ConstExpression = ConstOperand { ( BinaryOperator | "^" | "ROOT" ) ConstOperand } .
ConstOperand    = { "+" | "-" | "NOT" | "_NEGATE" } ( Primary | "(" ConstExpression ")" Postfix ) .
```

## 9. Assignment

```ebnf
AssignmentStatement = Assignment | MultipleAssignment | DataStatement | ReadStatement | RestoreStatement .
Assignment          = [ "LET" ] Target ( "=" | "+=" | "-=" | "*=" ) Expression .
MultipleAssignment  = Target "," Target { "," Target } "=" Expression .
Target              = target_name | indexed_name ( Arguments | TargetPart ) { TargetPart } .
TargetPart          = "." name [ Arguments ] | "[" Expression "]" .
DataStatement       = "DATA" [ data_text ] .
ReadStatement       = "READ" Expression { "," Expression } .
RestoreStatement    = "RESTORE" [ JumpTarget ] .
data_text           = <the items of a DATA statement: the rest of its line, up to a : outside quotes> .
```

## 10. Control flow

```ebnf
FlowStatement = IfBlock | LineIf | ForBlock | DoBlock | WhileBlock | SelectBlock
              | ( "GOTO" | "GOSUB" ) JumpTarget | OnJump | ExitStatement | "_CONTINUE"
              | "END" [ EndExpression ] | ( "SYSTEM" | "STOP" | "RUN" ) [ Expression ] .
JumpTarget    = name | number .
OnJump        = "ON" OnExpression ( "GOTO" | "GOSUB" ) [ JumpTarget ] { "," [ JumpTarget ] } .
ExitStatement = "EXIT" ( "SUB" | "FUNCTION" | "FOR" | "DO" | "WHILE" | "SELECT" | "CASE" | "DEF" ) .
```

An `IF` whose `THEN` ends the line is a block. Any other `IF` is a single-line `IF`, whose statements end with the
line or at its `ELSE`.

```ebnf
IfBlock        = "IF" Expression "THEN" newline LinePrefix Body
                 { "ELSEIF" Expression "THEN" Body } [ "ELSE" Body ] ( "END" "IF" | "ENDIF" ) .
LineIf         = "IF" Expression ( "THEN" ( LineStatements [ "ELSE" [ LineStatements ] ] | "ELSE" [ LineStatements ]
                                          | "REM" )
                                 | "GOTO" JumpTarget { ":" [ Statement ] } [ "ELSE" [ LineStatements ] ] ) .
LineStatements = ( number | Statement | ":" [ Statement ] ) { ":" [ Statement ] } .
```

A `NEXT` with several names closes as many `FOR` blocks, the innermost first.

```ebnf
ForBlock  = ForHeader Separator Body "NEXT" [ name ]
          | ForHeader Separator Body ForChain "," name .
ForChain  = ForHeader Separator Body "NEXT" name
          | ForHeader Separator Body ForChain "," name .
ForHeader = "FOR" name [ Arguments ] [ "AS" Type ] "=" Expression "TO" Expression [ "STEP" Expression ]
          | "FOR" "EACH" name [ "AS" Type ] "IN" Expression .
DoBlock   = "DO" LoopTest Separator Body "LOOP"
          | "DO" Separator Body "LOOP" [ LoopTest ] .
LoopTest  = ( "WHILE" | "UNTIL" ) Expression .
WhileBlock = "WHILE" Expression Separator Body "WEND" .
SelectBlock = "SELECT" ( "CASE" | "EVERYCASE" ) Expression Separator { Separator }
              { "CASE" ( "ELSE" | CaseTest { "," CaseTest } ) Separator Body } "END" "SELECT" .
CaseTest  = "IS" ( "=" | "<>" | "<" | ">" | "<=" | ">=" ) Expression | CaseExpression [ "TO" Expression ] .
CaseExpression = ( PrefixOperator Operand | ( string | ValueStart | case_name [ Arguments ] ) Postfix ) Tail .
case_name = <a value_name other than IS> .
```

## 11. Procedures

```ebnf
Procedure          = ( "SUB" | "FUNCTION" ) ProcedureHeader Separator Body "END" ( "SUB" | "FUNCTION" ) .
ProcedureHeader    = DeclaredName [ "(" [ Parameter { "," Parameter } ] ")" ] [ "STATIC" | Results ] .
Parameter          = [ "BYREF" [ "REDIM" ] ] ParameterName | "BYVAL" ParameterRest | "BYREF" ModeAsName .
ParameterName      = parameter_name ParameterRest .
ParameterRest      = [ "(" { array_mark } ")" ] [ "AS" Type ] .
ModeAsName         = [ "(" { array_mark } ")" [ "AS" Type ] ] .
parameter_name     = <a name other than BYVAL and BYREF> .
array_mark         = <any token but (, ), AS, a line end, : or ELSE> .
Results            = ( "AS" | "RETURNS" ) Type | "RETURNS" "(" Result "," Result { "," Result } ")" .
Result             = name "AS" Type .
ProcedureStatement = CallStatement | ReturnStatement | DeclareStatement | DeclareLibrary | DefFn .
CallStatement      = sub_name [ FirstArgument { "," CallArgument } ]
                   | sub_name ListLiteral Items "=" Operand Tail "," CallArgument { "," CallArgument }
                   | sub_name "." name { "." name } [ CallArgument { "," CallArgument } ] | sub_name Arguments
                   | "CALL" DeclaredName [ Arguments ] .
CallArgument       = [ "BYREF" ] Expression .
FirstArgument      = "BYREF" Expression
                   | ListLiteral Items [ ( OtherOperator Operand | "^" PowerOperand ) Tail ]
                   | "(" Expression ")" Items Tail
                   | ( PrefixOperator Operand | ( string | OtherStart | value_name [ Arguments ] ) Postfix ) Tail .
Items              = { "[" Expression "]" } .
ReturnStatement    = "RETURN" [ Expression { "," Expression } ] .
DeclareStatement   = "DECLARE" ( "SUB" | "FUNCTION" ) { option_token } .
DeclareLibrary     = "DECLARE" [ "CUSTOMTYPE" | "DYNAMIC" | "STATIC" ] "LIBRARY" [ string { "," string } ]
                     BlockSeparator { [ LibraryProcedure ] BlockSeparator } "END" "DECLARE" .
LibraryProcedure   = ( "SUB" | "FUNCTION" ) name [ "ALIAS" ( string | name ) ]
                     [ "(" [ LibraryParameter { "," LibraryParameter } ] ")" ] .
LibraryParameter   = [ "BYVAL" ] ParameterName | "BYREF" ParameterRest | "BYVAL" ModeAsName .
DefFn              = "DEF" fn_name [ "(" [ ParameterName { "," ParameterName } ] ")" ]
                     ( "=" Expression | Separator Body "END" "DEF" ) .
fn_name            = <a name that starts with FN and is longer than FN> .
```

A passing word before a parameter (`BYREF` in a SUB or FUNCTION, `BYVAL` in a library) is
its mode when a word follows it, and otherwise the parameter's name: `SUB s (BYVAL AS LONG)` has a parameter
`BYVAL`.

`END SUB` may close a FUNCTION and `END FUNCTION` a SUB, and a `DECLARE SUB` or `DECLARE FUNCTION` outside a
library is not read past its keyword, as by QB64pe (`verification\v100`). The edition `next` refuses the first
(chapter 11 of the specification), and every such `DECLARE`.

A statement that is a name, `(` or `[`, and goes on to `.` and a name with no `=` after it is an
`OperationStatement` (chapter 12), and one that is a name, `[`, … `]` and `=`, with no comma outside brackets, is an
assignment. So a call's first argument right after the name never begins with parentheses or a list literal and a
`.` selector, and begins with a list literal and `=` only when another argument follows: `h [].Count` is an
operation with an empty index, and `h [] = 3` an assignment to one, both wrong.

## 12. Arrays, records, lists and maps

```ebnf
ArrayStatement     = EraseStatement | ArrayCopyStatement | OperationStatement .
EraseStatement     = "ERASE" name [ Arguments ] Postfix { "," name [ Arguments ] Postfix } .
ArrayCopyStatement = "_ARRAYCOPY" ArrayPart "TO" ArrayPart .
ArrayPart          = name [ Bounds ] { "." name [ Bounds ] } [ "AS" Type ] .
OperationStatement = indexed_name ( Arguments | "[" Expression "]" ) { Arguments | "[" Expression "]" | "." name }
                     "." name [ CallArgument { "," CallArgument } | Arguments ] .
```

## 13. Modules

```ebnf
ModuleStatement = "MODULE" plain_name
                | "EXPORT" plain_name { "," plain_name }
                | "IMPORT" plain_name [ "AS" plain_name ] [ "FROM" string ]
                | "IMPORT" plain_name { "," plain_name } "FROM" plain_name .
```

## 14. Run-time errors

```ebnf
ErrorStatement = TryBlock
               | "ON" "ERROR" "GOTO" [ "_NEWHANDLER" | "_LASTHANDLER" ] JumpTarget
               | "ON" EventWord [ Arguments ] EventAction
               | "ON" "KEY" Arguments EventAction
               | "RESUME" [ JumpTarget ]
               | "ERROR" Expression [ "," Expression ] .
TryBlock       = "TRY" Separator Body TryParts "END" "TRY" .
TryParts       = "CATCH" Separator Body [ "FINALLY" Separator Body ]
               | "FINALLY" Separator Body .
EventWord      = "TIMER" | "STRIG" | "PEN" | "COM" | "UEVENT" .
EventAction    = "GOSUB" JumpTarget | ( event_name | number ) [ Expression ] .
event_name     = <a name other than GOSUB> .
```

## Library statements

Most statements of the library are one token here, `library_statement`: the grammar takes the parser's word for
where such a statement ends. The statements below have a form of their own, which the parser reads by hand.

```ebnf
LibraryStatement = library_statement | PrintStatement | WriteStatement | InputStatement | CloseStatement
                 | FieldStatement | ( "LSET" | "RSET" ) Sum "=" Expression | "SWAP" Sum "," Sum
                 | ( "_MEMPUT" | "_MEMFILL" ) Expression { "," Expression } [ "AS" Type ] .
library_statement = <a library statement, one token here: its form is on the reference's page of its word> .
PrintStatement   = ( "PRINT" | "?" ) [ "#" Expression "," ] PrintList | "LPRINT" PrintList .
PrintList        = { [ PrintValues ] ( ";" | "," | "USING" Expression ( ";" | "," ) ) } [ PrintValues ] .
WriteStatement   = "WRITE" [ "#" Expression "," ] [ Expression { "," Expression } [ "," ] ] .
InputStatement   = [ "LINE" ] "INPUT" ( "#" Expression "," Expression { "," Expression }
                                      | [ ";" ] ( string | ( string ( ";" | "," ) Expression | InputTarget )
                                                           { "," Expression } [ "," ] ) ) .
CloseStatement   = "CLOSE" [ [ "#" ] Expression { "," [ "#" ] Expression } [ "," ] ] .
FieldStatement   = "FIELD" [ "#" ] Expression "," Expression "AS" Expression { "," Expression "AS" Expression } .
```

Two values of a `PRINT` need no `;` or `,` between them where a string stands at the join: the first ends with a
string, or the second begins with one.

```ebnf
PrintValues      = PrintExpression | EndsInString | EndsInString PrintExpression | PrintValues BeginsWithString .
EndsInString     = [ PrintValues ( BinaryOperator | "^" ) | EndsInString ] { PrefixOperator } string
                 | PrintValues string .
BeginsWithString = string Postfix Tail .
```

A string followed by `;` or `,` at the start of an `INPUT` is its prompt, so the first target is no string alone.

```ebnf
InputTarget      = ( PrefixOperator Operand | ( ValueStart | value_name [ Arguments ] ) Postfix
                   | string ( Selector Postfix | Operation ) ) Tail .
```
