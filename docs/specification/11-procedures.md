# 11. Procedures

A procedure is a piece of a program with a name, variables of its own and parameters. A `SUB` does something; a
`FUNCTION` gives one or more values.

## 11.1 Definitions

### Syntax

<!-- grammar: Procedure ProcedureHeader Parameter ParameterName ParameterRest ModeAsName parameter_name array_mark Results Result -->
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
```
<!-- end grammar -->

### Examples

```qb64
SUB Greet (who AS STRING)
    PRINT "Hello, "; who
END SUB

FUNCTION DivMod (a AS LONG, b AS LONG) RETURNS (quotient AS LONG, remainder AS LONG)
    RETURN a \ b, a MOD b
END FUNCTION
```

### Semantics

- `proc.def.1` A procedure is defined once, anywhere at the top level of the main module, an included file or a module. It
  may be called above its definition. A procedure inside a procedure is an error.
  <!-- src: language/procedures "Procedure definitions" -->
  <!-- test: tests\frontend\proc_block_errors; verification\v16_m7_sub_in_sub; tests\corpus\slice\s09_functions -->
- `proc.def.2` The statements between and after procedures belong to the main module. They run in the order of the text,
  as if the procedures were not there.
  <!-- src: language/procedures "Procedure definitions" -->
  <!-- test: tests\corpus\slice\s24_proc_names; tests\frontend\proc_lowering -->
- `proc.def.3` No two procedures have one name, whether a SUB, a FUNCTION or a library's procedure.
  <!-- src: language/procedures "Procedure definitions"; compiler/editions "Forms the next edition leaves out" -->
  <!-- test: tests\frontend\proc_errors; crates\driver\tests\it\editions.rs; tests\frontend\next_left_out_errors -->
- `proc.def.4` A FUNCTION's result has the type that the header names after `RETURNS`, or that of the type suffix on its
  name. Both together are an error, and so is neither. `AS` before the result's type is an error in `next`. The type
  may be any that a variable has, and no array.
  <!-- src: language/procedures "A FUNCTION header with RETURNS"; language/collections "A FUNCTION's result written with RETURNS"; compiler/editions "Forms the next edition leaves out" -->
  <!-- test: tests\frontend\coll_returns_as_errors; tests\frontend\returnvalue_header_errors; verification\v96_a1_return_value; crates\driver\tests\it\editions.rs; tests\frontend\next_left_out_errors -->
- `proc.def.5` A FUNCTION with several results names each, with its type, in parentheses after `RETURNS`. The FUNCTION's
  own name then has no suffix.
  <!-- src: language/procedures "A FUNCTION header with RETURNS" -->
  <!-- test: tests\frontend\returnvalue_header_errors; verification\v96_b1_several_results -->
- `proc.def.6` `STATIC` at the end of a header makes the variables of the procedure keep their values between calls
  (`decl.scope.4`). It does not stand after `RETURNS`.
  <!-- src: language/procedures "Procedure scopes"; docs\specification\grammar.md -->
  <!-- test: tests\corpus\slice\s10_scopes; crates\syntax\tests\it\grammar.rs -->
- `proc.def.7` A procedure may call itself. Each call has its own parameters and variables.
  <!-- src: language/procedures "Procedure scopes" -->
  <!-- test: tests\corpus\slice\s09_functions -->
- `proc.def.9` A SUB ends at `END SUB` and a FUNCTION at `END FUNCTION`. The `END` of the other kind is an error.
  <!-- src: compiler/editions "Forms the next edition leaves out" -->
  <!-- test: crates\driver\tests\it\editions.rs -->

### Not fixed

- `proc.def.8` How deep calls may nest is implementation-defined. When the stack is full, the program ends with the
  message "Out of stack space".
  <!-- src: libqb\internal\c\libqb\src\error_handle.cpp -->
  <!-- test: none -->

## 11.2 Parameters

### Semantics

- `proc.param.1` A parameter is a variable of the procedure. Its type comes from `AS` or from its suffix, and one with
  neither is an error. Two parameters of one name and type are an error, and so is a `DIM` of a parameter.
  <!-- src: language/procedures "Procedure definitions" -->
  <!-- test: tests\frontend\proc_errors; tests\frontend\proc_header_errors -->
- `proc.param.2` `name()` is an array parameter. Anything between its parentheses is read over. Its number of dimensions is
  the one that the procedure uses it with, and that of every array passed to it.
  <!-- src: language/procedures "Array parameters" -->
  <!-- test: tests\frontend\array_params_errors; tests\frontend\array_params_parens_errors; tests\corpus\slice\s57_array_params -->
- `proc.param.3` The `TYPE` block of a record that a parameter has may stand anywhere in the file, below the procedure
  too.
  <!-- src: compiler/editions "Forms only the next edition allows" -->
  <!-- test: crates\driver\tests\it\editions.rs -->
- `proc.param.4` A parameter `STRING * n` is a `STRING` parameter. Its value is neither cut nor filled up.
  <!-- src: language/procedures "Procedure definitions" -->
  <!-- test: verification\v21_c_fixed_args; tests\frontend\fixed_param -->
- `proc.param.5` `BYVAL` before a parameter is an error, except in a library's declaration.
  <!-- src: language/procedures "BYREF parameters and arguments" -->
  <!-- test: tests\frontend\params_errors -->

## 11.3 Calls

### Syntax

<!-- grammar: ProcedureStatement CallStatement CallArgument FirstArgument Items -->
```ebnf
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
```
<!-- end grammar -->

### Examples

```qb64
Greet("Ann")        ' a SUB with one argument
Refresh             ' a SUB with none; Refresh() does the same
CALL Greet("Bo")
Greet "Cy"          ' an error: the parentheses are missing
```

### Semantics

- `proc.call.1` A SUB is called by its name and its arguments in parentheses, as a statement. With no arguments, the
  parentheses may be left out. `CALL` before the name changes nothing. Arguments without parentheses are an error.
  <!-- src: language/procedures "A SUB call with parentheses"; language/procedures "A call without parentheses where they are required" -->
  <!-- test: verification\v86_b1_call_forms; tests\frontend\callparens_old_form_errors; crates\driver\tests\it\editions.rs -->
- `proc.call.2` A built-in statement keeps the form of its page in the reference: `COLOR 4`, not `COLOR(4)`.
  <!-- src: language/procedures "Built-in statements keep their forms" -->
  <!-- test: tests\frontend\callparens_forms_check -->
- `proc.call.3` A FUNCTION is called in an expression, by its name and its arguments in parentheses. With no arguments, the
  parentheses may be left out. A FUNCTION as a statement is an error, and so is a SUB in an expression.
  <!-- src: language/procedures "Calls"; language/procedures "A program FUNCTION as a statement" -->
  <!-- test: tests\frontend\proc_errors; verification\v57_f02_plain_paren -->
- `proc.call.4` A call has as many arguments as the procedure has parameters, each of a type that is converted to its
  parameter's (section 6.1).
  <!-- src: language/procedures "Calls" -->
  <!-- test: tests\frontend\proc_args; tests\frontend\proc_errors -->
- `proc.call.5` The arguments are evaluated from left to right, and then the procedure starts. A parameter holds the value its
  argument had when its turn came, so a FUNCTION called in a later argument does not change it. This holds for a number, a
  string, a record, a list, a map and an array. A `BYREF` argument passes the variable, and the procedure sees such a change.
  <!-- src: language/procedures "The copy is made at every call"; crates\driver\tests\it\source_order.rs -->
  <!-- test: crates\driver\tests\it\source_order\values.bas; verification\v97_a1_copies -->

### Exceptions

- `proc.call.6` When the evaluation of an argument raises an error, the procedure is not run.
  <!-- src: language/arrays-and-types "Array elements"; language/procedures "User-type parameters" -->
  <!-- test: verification\v69_d_sub_byref_errors; verification\v97_d1_byref_errors -->

## 11.4 Copies and BYREF

### Examples

```qb64
DIM n AS LONG
Bump(BYREF n)
PRINT n             ' 1

SUB Bump (BYREF x AS LONG)
    x += 1
END SUB
```

### Semantics

- `proc.copy.1` A parameter without `BYREF` gets a copy of its argument, for every type: numbers, strings, records,
  arrays, lists and maps. What the procedure does to it changes nothing of the caller's. Of a shared record the
  parameter gets the reference, so what the procedure does to the record's members is done to the caller's record.
  <!-- src: language/procedures "Arguments are copies where PARAMS is on"; language/shared-records "Passing a shared record" -->
  <!-- test: verification\v97_a1_copies; verification\v97_c1_collections; verification\v97_e1_arrays; verification\v98_a1_share; crates\driver\tests\it\numbers\features.bas -->
- `proc.copy.2` A parameter with `BYREF` is the caller's variable under another name: a store into one shows in the other
  at once. `ERASE` of an array parameter with `BYREF` changes the caller's array. An item of a list or a
  map is the exception (`array.item.5`).
  <!-- src: language/procedures "BYREF parameters and arguments" -->
  <!-- test: verification\v97_b1_byref; verification\v97_e1_arrays; crates\driver\tests\it\numbers\features.bas -->
- `proc.copy.3` The header and the call both say `BYREF`. One without the other is an error.
  <!-- src: language/procedures "The header and the call agree on BYREF" -->
  <!-- test: tests\frontend\params_errors -->
- `proc.copy.4` An argument with `BYREF` is a place: a variable, an array's element, a member, an item of a list or a map,
  or a whole array written `name()`. It has the parameter's type: nothing is converted. A `STRING * n` may stand for a
  `STRING`, and what the procedure stores is then cut or filled up to n bytes.
  <!-- src: language/procedures "What a BYREF argument may be"; language/procedures "A fixed-length string as a BYREF argument"; language/collections "An item as an argument" -->
  <!-- test: verification\v97_b1_byref; verification\v85_e5_item_args; tests\frontend\params_errors -->
- `proc.copy.5` An argument for an array parameter is a whole array, `name()`, whose elements have exactly the parameter's
  type: an `_UNSIGNED LONG` array does not go to a `LONG` parameter.
  <!-- src: language/procedures "Array parameters"; crates\sema\src\check\proc.rs -->
  <!-- test: tests\frontend\next_arrays_errors; tests\frontend\array_params_errors -->
- `proc.copy.7` A parameter written `BYREF REDIM name()` is the caller's array, and the procedure may give it other bounds.
  The argument is a resizable array (chapter 12), a parameter of this kind, or a member array marked `_DYNAMIC`. `REDIM`
  before a parameter that is no array is an error.
  <!-- src: crates\sema\src\check\proc.rs -->
  <!-- test: crates\driver\tests\it\declarations.rs; tests\frontend\next_arrays_errors -->

### Exceptions

- `proc.copy.6` `BYREF` with an element or an item that does not exist raises error 9, and the procedure is not run.
  <!-- src: language/procedures "User-type parameters"; language/collections "An item as an argument" -->
  <!-- test: verification\v97_d1_byref_errors; verification\v85_e5_item_args -->

## 11.5 Results and leaving

### Syntax

<!-- grammar: ReturnStatement -->
```ebnf
ReturnStatement    = "RETURN" [ Expression { "," Expression } ] .
```
<!-- end grammar -->

### Examples

```qb64
FUNCTION Find (text AS STRING, c AS STRING) RETURNS LONG
    FOR i AS LONG = 1 TO LEN(text)
        IF MID$(text, i, 1) = c THEN RETURN i
    NEXT
    RETURN 0
END FUNCTION
```

### Semantics

- `proc.result.1` `RETURN value` in a FUNCTION converts the value to the result's type, makes it the result, and leaves the
  FUNCTION. A `RETURN` without a value is an error there.
  <!-- src: language/procedures "RETURN with a value in a FUNCTION" -->
  <!-- test: verification\v96_a1_return_value; tests\frontend\returnvalue_errors; crates\driver\tests\it\numbers\features.bas -->
- `proc.result.2` An assignment to the FUNCTION's name sets the result and goes on. Elsewhere in an expression the name
  is a call of the FUNCTION.
  <!-- src: language/procedures "Calls" -->
  <!-- test: tests\corpus\slice\s09_functions -->
- `proc.result.3` A FUNCTION with several results has a variable for each, with the name that the header gives. `RETURN`
  with as many values as results evaluates them all, sets the variables and leaves.
  <!-- src: language/procedures "The results of a FUNCTION are its variables"; language/procedures "RETURN with several values" -->
  <!-- test: verification\v96_b1_several_results; tests\frontend\returnvalue_errors -->
- `proc.result.4` A FUNCTION that ends at its `END FUNCTION` or at `EXIT FUNCTION` gives what its results then hold. One
  that nothing has set holds its type's first value.
  <!-- src: language/procedures "Calls"; language/procedures "The results of a FUNCTION are its variables" -->
  <!-- test: verification\v96_b1_several_results; tests\corpus\slice\s09_functions -->
- `proc.result.5` A call of a FUNCTION with several results stands only at the right of an assignment to as many targets
  (section 9.4).
  <!-- src: language/procedures "Where a call with several results may stand" -->
  <!-- test: tests\frontend\returnvalue_errors -->
- `proc.result.6` `RETURN` alone in a SUB leaves the SUB. A value after it is an error.
  <!-- src: language/procedures "RETURN leaves a SUB" -->
  <!-- test: verification\v96_a1_return_value; tests\frontend\returnvalue_errors -->
- `proc.result.7` `EXIT SUB` and `EXIT FUNCTION` leave the procedure they stand in, whichever it is. In the main module they
  are errors, and so is every `RETURN` (`flow.jump.6`).
  <!-- src: language/procedures "Calls"; language/procedures "GOSUB is off where RETURNVALUE is on" -->
  <!-- test: tests\frontend\proc_errors; tests\frontend\returnvalue_gosub_errors -->

## 11.6 Declarations of procedures

### Syntax

<!-- grammar: DeclareStatement option_token DeclareLibrary LibraryProcedure LibraryParameter DefFn fn_name -->
```ebnf
DeclareStatement   = "DECLARE" ( "SUB" | "FUNCTION" ) { option_token } .
option_token     = <any token but a line end, : or ELSE> .
DeclareLibrary     = "DECLARE" [ "CUSTOMTYPE" | "DYNAMIC" | "STATIC" ] "LIBRARY" [ string { "," string } ]
                     BlockSeparator { [ LibraryProcedure ] BlockSeparator } "END" "DECLARE" .
LibraryProcedure   = ( "SUB" | "FUNCTION" ) name [ "ALIAS" ( string | name ) ]
                     [ "(" [ LibraryParameter { "," LibraryParameter } ] ")" ] .
LibraryParameter   = [ "BYVAL" ] ParameterName | "BYREF" ParameterRest | "BYVAL" ModeAsName .
DefFn              = "DEF" fn_name [ "(" [ ParameterName { "," ParameterName } ] ")" ]
                     ( "=" Expression | Separator Body "END" "DEF" ) .
fn_name            = <a name that starts with FN and is longer than FN> .
```
<!-- end grammar -->

### Semantics

- `proc.decl.1` `DECLARE SUB` and `DECLARE FUNCTION` are errors. A procedure is known in the whole program without one.
  <!-- src: compiler/editions "Forms the next edition leaves out" -->
  <!-- test: crates\driver\tests\it\editions.rs -->
- `proc.decl.2` `DEF FN` is an error.
  <!-- src: crates\sema\src\check\walk.rs -->
  <!-- test: tests\frontend\unsupported -->
- `proc.decl.3` A `DECLARE LIBRARY` block names functions of a C library as procedures of the whole program. They are called
  as the program's own are.
  <!-- src: language/external-libraries "Library blocks"; language/procedures "A SUB call with parentheses" -->
  <!-- test: tests\corpus\slice\s121_library_numbers; verification\v86_b7_library_sub -->
- `proc.decl.4` A library's parameter with `BYVAL` takes a copy, converted to its type. One without it takes the address of
  the argument, or of a copy where the argument is no place of its type. `BYREF` is not written in a library's
  declaration or in a call of it.
  <!-- src: language/external-libraries "Arguments of a library call"; crates\sema\src\check\byref.rs -->
  <!-- test: tests\frontend\library_typed; tests\corpus\slice\s121_library_numbers -->

### Not fixed

- `proc.decl.5` What a C function does is undefined here. Where a library's file is looked for is implementation-defined;
  the reference's page [`DECLARE LIBRARY`](../reference/entries/declare-library.md) says where.
  <!-- src: language/external-libraries "Finding a library" -->
  <!-- test: none -->

### Remarks

Against the edition `qb64pe`, `next` copies arguments, where `qb64pe` passes a variable itself. It wants the
parentheses of a call, writes a result's type after `RETURNS`, and has `RETURN` with values and several results.
