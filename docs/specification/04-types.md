# 4. Types and values

Every variable, constant and expression has a type, known when compiling. The type says which values it may have and
how they are stored.

## 4.1 Naming a type

### Syntax

<!-- grammar: Type WordType TypePart OrNothing LeadingType CollectionType ElementType type_word type_part not_of lead_word -->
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
<!-- end grammar -->

### Semantics

- `type.name.1` The words of a type are one of these. Any other words are an error, also where the grammar accepts them.
  <!-- src: language/numeric-semantics "Numeric types"; language/arrays-and-types "Unknown type names" -->
  <!-- test: tests\frontend\type_names_errors; tests\frontend\numeric_decl_errors; tests\frontend\numeric_decls -->

  | Type | Words |
  |---|---|
  | A signed integer | `_BYTE`, `INTEGER`, `LONG`, `_INTEGER64`, `_OFFSET`, `_BIT`, `_BIT * n` |
  | An unsigned integer | `_UNSIGNED` before one of those |
  | Floating-point | `SINGLE`, `DOUBLE`, `_FLOAT` |
  | A string | `STRING`, `STRING * n` |
  | A memory block | `_MEM` |
  | A list, a map | `LIST OF type`, `MAP OF type TO type` |
  | A record | The name of a `TYPE` block |
  | A shared record | The name of a `REF TYPE` block, alone or with `OR NOTHING` after it |
  | An enum | The name of an `ENUM` block |

- `type.name.2` The words that start with `_` keep it: `BYTE` and `UNSIGNED LONG` name no type.
  <!-- src: language/arrays-and-types "Unknown type names" -->
  <!-- test: tests\frontend\type_names_errors -->
- `type.name.3` In `_BIT * n`, n is a whole number from 1 to 64. `_BIT` alone is `_BIT * 1`.
  <!-- src: language/numeric-semantics "Numeric types" -->
  <!-- test: tests\frontend\numeric_decl_errors; tests\corpus\slice\s32_bit -->
- `type.name.4` In `STRING * n`, n is a whole number of at least 1, or the name of a constant that holds one.
  <!-- src: language/fixed-length-strings "Fixed-length string declarations"; language/fixed-length-strings "A constant as the length of a member" -->
  <!-- test: tests\frontend\fixed_strings_errors; tests\corpus\slice\s33_fixed_strings -->
- `type.name.5` The name of a record or an enum may be used above the block that defines it, and in every procedure and
  included file of the program. Exception: the `TYPE` block of a parameter's type stands above the procedure
  (`proc.param.3`).
  <!-- src: language/arrays-and-types "User types"; language/enums "An enum belongs to the whole program" -->
  <!-- test: tests\frontend\enum_whole_program_typed; tests\corpus\slice\s21_types -->

### Remarks

`_UNSIGNED` before a type that has no unsigned form is an error for `SINGLE`, and has no effect before `STRING`.

## 4.2 Numbers

### Semantics

- `type.num.1` The integer types hold every whole number of their range, in two's complement.
  <!-- src: language/numeric-semantics "Numeric types" -->
  <!-- test: verification\v82_o1_types; tests\corpus\slice\s30_new_types -->

  | Type | Bytes | Smallest | Largest |
  |---|---|---|---|
  | `_BYTE` | 1 | -128 | 127 |
  | `INTEGER` | 2 | -32768 | 32767 |
  | `LONG` | 4 | -2147483648 | 2147483647 |
  | `_INTEGER64` | 8 | -9223372036854775808 | 9223372036854775807 |
  | `_UNSIGNED _BYTE` | 1 | 0 | 255 |
  | `_UNSIGNED INTEGER` | 2 | 0 | 65535 |
  | `_UNSIGNED LONG` | 4 | 0 | 4294967295 |
  | `_UNSIGNED _INTEGER64` | 8 | 0 | 18446744073709551615 |

- `type.num.2` A `_BIT * n` holds n bits: from -2^(n-1) to 2^(n-1) - 1, or from 0 to 2^n - 1 with `_UNSIGNED`. So a
  `_BIT` holds 0 or -1.
  <!-- src: language/numeric-semantics "_BIT stores" -->
  <!-- test: tests\corpus\slice\s32_bit; tests\differential\store\bit.bas -->
- `type.num.3` A `SINGLE` is a binary floating-point number of 32 bits, with about 7 digits, and a `DOUBLE` one of 64
  bits, with about 15. Both are those of IEEE 754, infinity and NaN included.
  <!-- src: language/numeric-semantics "Numeric types" -->
  <!-- test: verification\v82_o1_types; tests\differential\store\double.bas -->
- `type.num.4` There is no type for true and false. A comparison gives -1 or 0 (chapter 7), and where a condition is
  wanted, a number is one (chapter 6).
  <!-- src: language/numeric-semantics "Comparisons" -->
  <!-- test: tests\corpus\slice\s17_operators -->

### Not fixed

- `type.num.5` An `_OFFSET` holds a memory address. Its size is implementation-defined: 8 bytes on Windows, Linux and
  macOS, and 4 on the wasm target.
  <!-- src: compiler/wasm-target "The target's name in a program"; docs\reference\appendix-types.md -->
  <!-- test: verification\v82_o1_types -->
- `type.num.6` The precision of a `_FLOAT` is implementation-defined. It has at least the precision of a `DOUBLE`. On
  x86-64 Windows and Linux it is the 80-bit format of the x87, stored in 32 bytes.
  <!-- src: language/numeric-semantics "Numeric types" -->
  <!-- test: tests\differential\store\float.bas -->

## 4.3 Written numbers

### Examples

```qb64
DIM d AS DOUBLE
d = 0.1             ' the DOUBLE nearest to .1
PRINT 32767 + 1     ' 32768
PRINT &HFFFF        ' 65535
s = 2.1             ' s AS SINGLE
PRINT s = 2.1       ' -1
```

### Semantics

- `type.lit.1` A number of digits alone is an `_INTEGER64`, and beyond that type's range an `_UNSIGNED _INTEGER64`. With a
  type suffix it has the suffix's type.
  <!-- src: crates\sema\src\check\numbers.rs -->
  <!-- test: crates\driver\tests\it\numbers\written.bas -->
- `type.lit.2` A number with a `.` or an exponent is floating-point. The exponent's letter `D` makes it a `DOUBLE` and `F` a
  `_FLOAT`, as the suffixes `#` and `##` do. A number without a type of its own, a whole one too, is a `SINGLE` as an operand
  beside a `SINGLE` or where it is stored in one, and a `_FLOAT` in the same places of a `_FLOAT`. A whole number that a
  `SINGLE` does not hold exactly, and a number beyond its range, is a `DOUBLE` there. Anywhere else a number with a `.` or an
  exponent is a `DOUBLE`. A `-` before the number, parentheses around it and the name of a constant without a type count as
  the number.
  <!-- src: crates\sema\src\check\numbers.rs -->
  <!-- test: crates\driver\tests\it\numbers\written.bas -->
- `type.lit.3` A number written with `&H`, `&O` or `&B` is the whole number its digits say, never a negative one: `&HFFFF` is
  65535.
  <!-- src: crates\sema\src\check\numbers.rs -->
  <!-- test: crates\driver\tests\it\numbers\written.bas -->
- `type.lit.4` A number too large for its type, or for every type, is an error: `300~%%`, `&HFF%%`.
  <!-- src: language/numeric-semantics "Integer literal typing" -->
  <!-- test: tests\frontend\literal_overflow; tests\frontend\next_numbers_errors -->

## 4.4 Strings

### Semantics

- `type.str.1` A `STRING` holds any number of bytes, each from 0 to 255. Its length is part of its value.
  <!-- src: language/unicode-strings "What keeps counting bytes" -->
  <!-- test: tests\corpus\slice\s25_string_builtins -->
- `type.str.2` In `next` a string's bytes are text in UTF-8. A string written in the source holds the UTF-8 of its
  characters.
  <!-- src: language/unicode-strings "A program's strings hold one encoding"; language/unicode-strings "Text of a UTF-8 file in a UTF-8 program" -->
  <!-- test: verification\v88_b1_utf8_literals; crates\driver\tests\it\strings.rs -->
- `type.str.3` The built-in functions of strings, and the comparisons, work on bytes: `LEN("é")` is 2. The functions of
  the module `Text` (chapter 13) and `FOR EACH` over a string (chapter 10) work on characters.
  <!-- src: language/unicode-strings "What keeps counting bytes"; language/unicode-strings "FOR EACH over a string's characters" -->
  <!-- test: verification\v88_c2_same_text; verification\v88_c1_for_each_chars; verification\v88_d1_text_utf8 -->
- `type.str.4` A string may hold bytes that are no UTF-8. No error is raised. Where characters are counted, each byte
  that is part of no character counts as one.
  <!-- src: language/unicode-strings "Bytes that are no character" -->
  <!-- test: verification\v88_c4_invalid_bytes -->
- `type.str.5` A `STRING * n` always holds n bytes. It is read as a `STRING` of that length.
  <!-- src: language/fixed-length-strings "Fixed-length string declarations" -->
  <!-- test: tests\corpus\slice\s33_fixed_strings -->

### Not fixed

- `type.str.6` The longest string is implementation-defined. QB64Rust's limit is 2147483647 bytes. A longer one raises
  error 5.
  <!-- src: D-067 -->
  <!-- test: none -->

## 4.5 Records, enums, lists and maps

### Semantics

- `type.comp.1` A record has the members that its `TYPE` block names, each with a type of its own. Two record types are
  the same only when they have the same name, whatever their members.
  <!-- src: language/arrays-and-types "User types"; language/arrays-and-types "Whole user-type values" -->
  <!-- test: tests\frontend\type_whole_errors; tests\corpus\slice\s60_type_whole -->
- `type.comp.2` An enum has the values that its `ENUM` block names. It is a type apart from the numbers: a number is not
  an enum value, nor the reverse (chapter 6).
  <!-- src: language/enums "The enum is a type"; language/enums "A value of another type is refused" -->
  <!-- test: tests\frontend\enum_refuse_number_errors; verification\v81_e1_enum_values_names -->
- `type.comp.3` A list holds any number of items of one type, in an order. A map holds values of one type, each under a
  key of another. An item of a list and a value of a map may be of any type but `_BIT`, `_BIT * n` and `STRING * n`.
  <!-- src: language/collections "The LIST and MAP types"; language/collections "What may be an item" -->
  <!-- test: tests\frontend\coll_type_errors; tests\frontend\coll_types_check; crates\driver\tests\it\numbers\features.bas -->
- `type.comp.4` A key of a map has the type `STRING`, an enum, or an integer type but `_BIT` and `_BIT * n`. Two strings
  are one key when their bytes are equal.
  <!-- src: language/collections "What may be a key" -->
  <!-- test: tests\frontend\coll_type_errors; verification\v85_e4_maps -->
- `type.comp.5` Records, lists and maps are values: an assignment copies one whole, and a change to the copy does not
  change the original. An array is no value of its own type (chapter 12).
  <!-- src: language/collections "A list and a map are values"; language/arrays-and-types "Whole user-type values" -->
  <!-- test: verification\v85_d8_list_values; tests\corpus\slice\s60_type_whole -->
- `type.comp.7` A value of a shared record type `T` refers to a record of that type, and an assignment copies the
  reference, not the record. A value of the type `T OR NOTHING` refers to one or is `NOTHING`, which refers to none
  (section 12.7). `OR NOTHING` after any other type is an error.
  <!-- src: language/shared-records "Assignment shares the record"; language/shared-records "A reference that may be NOTHING" -->
  <!-- test: verification\v98_a1_share; tests\frontend\reftypes_types_errors; crates\driver\tests\it\numbers\features.bas -->

### Not fixed

- `type.comp.6` A record is stored without gaps between its members, in their order. How a member `STRING`, list, map or
  `_DYNAMIC` array is stored in it is implementation-defined.
  <!-- src: language/arrays-and-types "User types" -->
  <!-- test: verification\v56_a7_member_offsets; verification\v56_a5_type_string_member -->

## 4.6 First values

### Semantics

- `type.init.1` A variable that has not been given a value holds its type's first value.
  <!-- src: language/arrays-and-types "Static arrays"; language/arrays-and-types "User types"; language/enums "Every value once, and a member for zero" -->
  <!-- test: tests\corpus\slice\s21_types; tests\corpus\slice\s33_fixed_strings; verification\v85_d7_list_life -->

  | Type | First value |
  |---|---|
  | A number | 0 |
  | `STRING` | The empty string |
  | `STRING * n` | n bytes 0 |
  | An enum | The member whose value is 0 |
  | A list, a map | Empty |
  | A record | Each member at its own first value |
  | `T OR NOTHING`, with `T` a shared record type | `NOTHING` |
  | A shared record type alone | None: it is given its value where it is declared (`array.ref.4`) |
  | An array | Each element at its own first value |

### Remarks

The bytes of a new `STRING * n` are 0, while a shorter string stored in one is filled up with blanks (chapter 9). So
a new one is not equal to one that was set to `""`.

Against the edition `qb64pe`, `next` has enums, lists, maps and shared records, and its strings hold UTF-8.
