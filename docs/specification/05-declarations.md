# 5. Declarations and scope

A declaration gives a name a meaning: a variable, an array, a constant, a type. In `next` every variable is declared
before it is used.

In this chapter a *body* is the main module, one procedure, or the statements of a module file outside its
procedures.

## 5.1 Variables

### Syntax

<!-- grammar: Declaration DimStatement DimList DimRest item_name Bounds Bound -->
```ebnf
Declaration      = DimStatement | RedimStatement | CommonStatement | SharedStatement | StaticStatement
                 | DefTypeStatement | ConstStatement | OptionStatement | TypeBlock | EnumBlock .
DimStatement     = "DIM" [ "SHARED" ] DimList .
DimList          = ( "AS" LeadingType name | item_name ) DimRest { "," name DimRest } .
DimRest          = { "." name } [ Bounds ] [ "AS" Type ] [ "=" Expression ] .
item_name        = <a name other than AS, SHARED, _PRESERVE and _RETAIN> .
Bounds           = "(" [ Bound { "," Bound } ] ")" .
Bound            = Expression [ "TO" Expression ] .
```
<!-- end grammar -->

### Examples

```qb64
DIM count AS LONG, title AS STRING
DIM AS DOUBLE x, y
DIM total AS LONG = 10, twice AS LONG = total * 2
DIM a%, b AS LONG
```

### Semantics

- `decl.var.1` A variable, an array and the counter of a `FOR` loop are declared above their first use in the body. A
  use of a name that is not declared is an error. So is a declaration below the use.
  <!-- src: language/constants "OPTION _EXPLICIT"; compiler/editions "What the next edition turns on" -->
  <!-- test: tests\frontend\explicit_undeclared; tests\frontend\explicit_for; crates\driver\tests\it\editions.rs -->
- `decl.var.2` `DIM name AS type` declares a variable of the type. `DIM AS type name, name, …` gives each name of its
  list the type. In `DIM name, name AS type`, the type holds for the last name only.
  <!-- src: language/arrays-and-types "DIM AS type lists" -->
  <!-- test: tests\frontend\dim_as_list_typed; tests\corpus\slice\s51_dim_as_list -->
- `decl.var.3` A name with a type suffix declares a variable of the suffix's type, and takes no `AS`. A name in a list
  after `DIM AS type` takes no suffix.
  <!-- src: language/arrays-and-types "DIM AS type lists"; crates\sema\src\check\mod.rs -->
  <!-- test: tests\frontend\dim_suffix; tests\frontend\dim_as_list_errors -->
- `decl.var.4` A declared name has a type, from `AS` or from its suffix. A name with neither is an error: in
  `DIM a, b AS LONG` the name `a` is. This holds for `DIM`, `REDIM`, `STATIC`, `SHARED`, `COMMON` and a parameter.
  Exception: `REDIM` and `COMMON` of a name that a declaration above gave a type with `AS` need none.
  <!-- src: compiler/editions "Forms the next edition leaves out" -->
  <!-- test: crates\driver\tests\it\editions.rs; tests\frontend\next_left_out_errors -->
- `decl.var.5` A variable with a value, `DIM name AS type = value`, is declared and then assigned the value, as chapter 9
  assigns it. The items of one `DIM` are declared and assigned from left to right, so a value may use the items
  before it.
  <!-- src: language/arrays-and-types "A DIM item with a value"; language/arrays-and-types "When and in which order DIM values are assigned" -->
  <!-- test: verification\v93_a1_dim_values; tests\frontend\diminit_values_check; crates\driver\tests\it\numbers\features.bas -->
- `decl.var.6` An array takes no value in its `DIM` or `STATIC`, and neither does an item of `REDIM`, `SHARED` or
  `COMMON`. A `STATIC` value is in 5.3.
  <!-- src: language/arrays-and-types "Where a DIM value is refused" -->
  <!-- test: tests\frontend\diminit_value_errors -->
- `decl.var.7` Each time a `DIM` runs, it gives each variable without a value its type's first value, and each array new
  elements. So in a loop every pass starts with them. A value is assigned each time the `DIM` runs. In a procedure whose
  header ends in `STATIC`, a `DIM` without a value does nothing when it runs. There a `DIM` of an array with a bound
  that is neither a number nor a constant's name makes the array once, and raises error 10 when it runs again.
  <!-- src: crates\sema\src\check\scopes.rs; crates\sema\src\check\places.rs -->
  <!-- test: crates\driver\tests\it\declarations.rs; verification\v93_a1_dim_values -->
- `decl.var.8` A second declaration of a variable in one body is an error, with the same type too.
  <!-- src: crates\sema\src\check\mod.rs -->
  <!-- test: tests\frontend\dim_plain_again; tests\frontend\dim_in_use -->
- `decl.var.9` A second declaration of an array in one body or block is an error. `DIM name()` declares an array
  (chapter 12), and no variable of the name.
  <!-- src: crates\sema\src\check\places.rs -->
  <!-- test: tests\frontend\next_arrays_errors -->

### Remarks

When an array's elements are made is in chapter 12.

## 5.2 Names that do not clash

### Semantics

- `decl.name.1` Names with different type suffixes are different variables: `x$`, `x%` and `x&` are three. A name
  without a suffix is the variable declared with `AS`, or else the `SINGLE` one, `x!`. After `DIM x AS LONG`, `x` and
  `x&` are one variable. After `DIM x%` alone, `x` is not declared.
  <!-- src: language/default-types "Default types apply from the statement on"; crates\sema\src\check\mod.rs -->
  <!-- test: verification\v17_f_explicit_suffix; tests\frontend\names_arrays_typed -->
- `decl.name.2` A variable and an array may have one name. `a` is then the variable, and `a(1)` an element.
  <!-- src: language/arrays-and-types "A scalar and an array of one name" -->
  <!-- test: tests\frontend\names_arrays_typed -->
- `decl.name.3` A label may have the name of a variable or a constant, and a type that of a variable.
  <!-- src: crates\sema\src\check\mod.rs -->
  <!-- test: tests\frontend\label_const -->
- `decl.name.4` A variable of the main module, a constant and a procedure may not share a name.
  <!-- src: language/procedures "Reserved names"; language/constants "CONST visibility" -->
  <!-- test: tests\frontend\const_names_errors; tests\frontend\proc_errors; verification\v17_e_err_const_var -->
- `decl.name.5` A variable, a constant and a procedure may not have the name of a built-in statement or function. A
  built-in function whose name ends in `$` leaves the name without the `$` free: `left` is a name, and `left$` is
  not.
  <!-- src: language/procedures "Reserved names" -->
  <!-- test: tests\frontend\reserved_names; tests\frontend\reserved_names_free; tests\frontend\builtin_proc_names_errors -->

## 5.3 Scope

### Syntax

<!-- grammar: SharedStatement StaticStatement CommonStatement -->
```ebnf
SharedStatement  = "SHARED" DimList .
StaticStatement  = "STATIC" DimList .
CommonStatement  = "COMMON" [ "SHARED" ] [ "/" [ name ] "/" ] DimList .
```
<!-- end grammar -->

### Examples

```qb64
DIM SHARED score AS LONG
DIM level AS LONG
Win
PRINT score; level  ' 10  2

SUB Win
    SHARED level AS LONG
    STATIC wins AS LONG
    score = score + 10
    level = 2
    wins = wins + 1
END SUB
```

### Semantics

- `decl.scope.1` A variable or an array belongs to the block that holds its declaration, or else to the body. It is known
  from its declaration to the end of that block, and in the blocks inside it. A use below the block is an error, and so is
  a declaration of the name there in a block around it. Two blocks of which neither holds the other may declare one name.
  <!-- src: crates\sema\src\check\scopes.rs -->
  <!-- test: tests\frontend\next_blocks_ok; tests\frontend\next_blocks_errors; crates\driver\tests\it\declarations.rs -->
- `decl.scope.2` A variable declared in a `FOR` line is known only in its loop (chapter 10).
  <!-- src: language/control-flow "The scope of a declared FOR counter" -->
  <!-- test: verification\v93_b1_for_counters -->
- `decl.scope.3` A variable that a procedure declares with `DIM` is new at each call, with its type's first value.
  <!-- src: language/procedures "Procedure scopes" -->
  <!-- test: tests\corpus\slice\s10_scopes -->
- `decl.scope.4` A variable that a procedure declares with `STATIC` is made once, when the program starts, and keeps its
  value between calls. In a procedure whose header ends in `STATIC`, every variable does. `STATIC` is an error
  outside a procedure.
  <!-- src: language/procedures "Procedure scopes"; language/arrays-and-types "Arrays in procedures" -->
  <!-- test: tests\corpus\slice\s10_scopes; verification\v57_m01_static_bare -->
- `decl.scope.5` A procedure sees no variable of the main module, unless it is shared. `DIM SHARED` shares a variable with
  every procedure that stands below the `DIM` in the file, and `COMMON SHARED` does the same. Both stand in the main
  module only.
  <!-- src: language/procedures "Procedure scopes"; language/arrays-and-types "COMMON" -->
  <!-- test: tests\corpus\slice\s58_common; tests\frontend\common_errors; tests\frontend\proc_scopes -->
- `decl.scope.6` `SHARED name AS type` in a procedure shares that variable of the main module with this procedure alone.
  The main module declares it above the procedure, with the same type.
  <!-- src: language/procedures "Procedure scopes" -->
  <!-- test: tests\frontend\explicit_declared; verification\v17_f_explicit_shared_other_type -->
- `decl.scope.7` A procedure may declare a variable with the name of a shared one. The name is then its own variable.
  <!-- src: language/procedures "Procedure scopes" -->
  <!-- test: tests\frontend\proc_dim_shadow -->
- `decl.scope.9` Each of these is a block: each part of an `IF`, also of a single-line `IF`; the body of a `FOR`, a
  `FOR EACH`, a `DO` and a `WHILE`; each `CASE`; and the `TRY`, `CATCH` and `FINALLY` part. The line that starts a block
  stands outside it, and so does the condition after `LOOP`. The branches of a `$IF` are no blocks.
  <!-- src: crates\sema\src\check\blocks.rs -->
  <!-- test: tests\frontend\next_blocks_ok; tests\frontend\next_blocks_errors -->
- `decl.scope.10` `DIM SHARED` and `COMMON` in a block are errors.
  <!-- src: crates\sema\src\check\decl.rs -->
  <!-- test: tests\frontend\next_blocks_errors -->
- `decl.scope.8` `STATIC name AS type = value` gives the variable a first value in place of its type's. The value is a
  constant expression (chapter 8), stored once when the program starts, and again by `CLEAR`; running the `STATIC`
  line stores nothing. The variable is a number, a string or an enum; an enum takes one of its members. A whole
  number that does not fit the type is an error.
  <!-- src: language/arrays-and-types "A STATIC item with a value" -->
  <!-- test: verification\v93_c1_static_values; verification\v95_d1_interp_enum; crates\driver\tests\it\editions.rs; crates\driver\tests\it\numbers\features.bas -->

### Remarks

`COMMON` without `SHARED` declares as `DIM` does. The statement that it is for, `CHAIN`, is not supported. A module
shares a variable with `EXPORT` instead (chapter 13).

## 5.4 Default types and options

### Syntax

<!-- grammar: DefTypeStatement LetterRange letter_word OptionStatement option_token -->
```ebnf
DefTypeStatement = ( "DEFINT" | "DEFLNG" | "DEFSNG" | "DEFDBL" | "DEFSTR" ) LetterRange { "," LetterRange }
                 | ( "_DEFINE" | "DEFINE" ) LetterRange { "," LetterRange } "AS" Type .
LetterRange      = letter_word [ "-" letter_word ] .
letter_word      = <a word that is one letter or _> .
OptionStatement  = "OPTION" ( "BASE" number { option_token } | "_EXPLICIT" | "_EXPLICITARRAY"
                 | "EXPLICIT" | "EXPLICITARRAY" ) .
option_token     = <any token but a line end, : or ELSE> .
```
<!-- end grammar -->

### Semantics

- `decl.def.1` `DEFINT`, `DEFLNG`, `DEFSNG`, `DEFDBL`, `DEFSTR` and `_DEFINE` are errors: a declaration names its type
  (`decl.var.4`).
  <!-- src: compiler/editions "Forms the next edition leaves out" -->
  <!-- test: crates\driver\tests\it\editions.rs -->
- `decl.def.4` `OPTION BASE 1` makes 1 the lower bound of the arrays declared below it whose bounds name none, and
  `OPTION BASE 0` makes it 0 again (chapter 12).
  <!-- src: language/arrays-and-types "OPTION BASE" -->
  <!-- test: tests\corpus\slice\s51_option_base; tests\frontend\option_base_errors -->
- `decl.def.5` `OPTION _EXPLICIT` and `OPTION _EXPLICITARRAY` change nothing in `next`, where every variable and array
  is declared.
  <!-- src: language/constants "OPTION _EXPLICIT"; compiler/editions "What the next edition turns on" -->
  <!-- test: crates\driver\tests\it\editions.rs -->

## 5.5 Constants

### Syntax

<!-- grammar: ConstStatement ConstItem -->
```ebnf
ConstStatement   = "CONST" ConstItem { "," ConstItem } .
ConstItem        = name [ "AS" Type ] "=" ConstExpression .
```
<!-- end grammar -->

### Semantics

- `decl.const.1` `CONST name = value` names a value that is computed when compiling (chapter 8). A name in the list may be
  used in the items after it. Nothing is assigned to a constant.
  <!-- src: language/constants "CONST visibility"; language/constants "CONST values" -->
  <!-- test: tests\frontend\const_uses; verification\v17_e_err_const_assign -->
- `decl.const.2` A constant is known from its line to the end of its body, whatever block the line stands in and whether or
  not it would run. A constant of the main module is known in the procedures below it too.
  <!-- src: language/constants "CONST visibility" -->
  <!-- test: tests\corpus\slice\s18_const; verification\v17_e_const_before_line; verification\v17_e_const_early_sub -->
- `decl.const.3` A procedure may define a constant with the name of one of the main module. Its own then holds in it.
  <!-- src: language/constants "CONST visibility" -->
  <!-- test: verification\v17_e_const_same_main_sub -->
- `decl.const.4` A second `CONST` of a name in one body is an error, unless it gives the same value.
  <!-- src: language/constants "CONST visibility" -->
  <!-- test: verification\v17_e_const_redefine; verification\v17_e_const_redefine_same -->
- `decl.const.5` `CONST name AS type = value` gives the constant the type, as a suffix on its name would. The type is a
  number type or `STRING`, and the name then has no suffix. A whole number that does not fit the type is an error. A
  constant of an enum takes its type from the member, and no `AS`.
  <!-- src: language/constants "A CONST with a type" -->
  <!-- test: verification\v93_d1_const_types; crates\driver\tests\it\editions.rs -->

### Remarks

Some constants are there without a `CONST`, such as `_TRUE`, `_FALSE` and the limits of the types. The reference's
appendix [Constants](../reference/appendix-constants.md) lists them.

## 5.6 Records and enums

### Syntax

<!-- grammar: TypeBlock Field FieldEnd FieldName FieldTail FieldType field_name unmarked_name listed_name field_type_word Marker EnumBlock BlockSeparator -->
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
<!-- end grammar -->

### Examples

```qb64
TYPE Ship
    title AS STRING
    AS DOUBLE x, y
    cargo(1 TO 4) AS LONG
END TYPE

ENUM Hue
    Red
    Green = 5
    Blue            ' 6
END ENUM

DIM s AS Ship, h AS Hue
s.title = "Argo": h = Hue.Blue
```

### Semantics

- `decl.type.1` A `TYPE` block defines a record type of the whole program, wherever it stands: in the main module, in a
  block or in a procedure. Two blocks with one name are an error.
  <!-- src: language/arrays-and-types "User types" -->
  <!-- test: tests\frontend\types_errors; verification\v48_x05_type_twice_in_subs -->
- `decl.type.2` A block has at least one member. Each member has a type, written with `AS`: a suffix on its name is an
  error, and so are a default value, a second member of the same name, and the types `_BIT` and `_BIT * n`.
  <!-- src: language/arrays-and-types "User types" -->
  <!-- test: tests\frontend\types_errors -->
- `decl.type.3` A member may be of any other type: a record, an enum, a list and a map too. A record does not contain
  itself, directly or through another record.
  <!-- src: language/arrays-and-types "User types"; language/collections "A collection in a TYPE" -->
  <!-- test: tests\corpus\slice\s21_types; tests\frontend\coll_type_member_errors; tests\frontend\types_errors -->
- `decl.type.4` A member with bounds after its name is an array (chapter 12).
  <!-- src: language/arrays-and-types "Member arrays" -->
  <!-- test: tests\corpus\slice\s61_member_arrays -->
- `decl.type.5` An `ENUM` block defines an enum type of the whole program. Each member stands for a whole number in the
  range of a `LONG`: the one after its `=`, or else one more than the member before it, or 0 for the first.
  <!-- src: language/enums "The ENUM block"; language/enums "Member values" -->
  <!-- test: tests\frontend\enum_values_typed; verification\v81_e1_enum_values_names -->
- `decl.type.6` A member's value is written with numbers, operators and the names of earlier members of its block. A
  fraction is an error, and is not rounded.
  <!-- src: language/enums "Member values" -->
  <!-- test: tests\frontend\enum_values_errors -->
- `decl.type.7` One member of an enum has the value 0, and no two members have the same value.
  <!-- src: language/enums "Every value once, and a member for zero" -->
  <!-- test: tests\frontend\enum_values_errors -->
- `decl.type.8` A member is named with the enum's name, a dot and its own name: `Hue.Blue`. Two enums may have members of
  one name.
  <!-- src: language/enums "Members are named with the enum's name" -->
  <!-- test: tests\frontend\enum_names_errors; verification\v81_e1_enum_values_names -->
- `decl.type.9` The name of an enum and of its members has no dot and no suffix. An enum may not have the name of a
  reserved word, a built-in, or another type. A member may.
  <!-- src: language/enums "The form of the names"; language/enums "An enum is not named like a reserved word or a built-in" -->
  <!-- test: tests\frontend\enum_names_errors; tests\frontend\enum_name_taken_errors -->
- `decl.type.10` A `REF TYPE` block defines a shared record type of the whole program. Its members are written as those
  of a `TYPE`, and none is an array. Two such types may name each other, in either order. A `REF TYPE` and a `TYPE`
  do not have the same name.
  <!-- src: language/shared-records "The REF TYPE block" -->
  <!-- test: tests\frontend\reftypes_types_check; tests\frontend\reftypes_types_errors -->
- `decl.type.11` Shared record types whose members must refer to one another in a circle are an error, since none of the
  records could be made first. `OR NOTHING` on one of those members breaks the circle.
  <!-- src: language/shared-records "A field that must refer to a record" -->
  <!-- test: tests\frontend\reftypes_types_errors -->

### Remarks

Against the edition `qb64pe`, where a variable needs no declaration, `next` has `ENUM`, `REF TYPE`, a value in a
`DIM`, and lists and maps as members.
