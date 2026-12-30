# 2. Source text, lines, tokens, names

This chapter says how the text of a file becomes tokens: its encoding, its lines, its comments, and the words,
numbers, strings and signs it holds.

## 2.1 Source files

### Semantics

- `source.file.1` A file is read as UTF-8, unless it holds the line `'$ENCODING:CP437` or the project's
  `qb64rust.toml` holds `encoding = "cp437"` under `[project]`. Then it is read as code page 437.
  <!-- src: compiler/source-encoding "A file's encoding" -->
  <!-- test: crates\driver\tests\it\encoding.rs -->
- `source.file.2` A UTF-8 file whose bytes are not valid UTF-8 is an error at the first byte that is not.
  <!-- src: compiler/source-encoding "A UTF-8 file must be valid" -->
  <!-- test: crates\driver\tests\it\encoding.rs -->
- `source.file.3` A UTF-8 file may start with the byte order mark, the bytes 0xEF 0xBB 0xBF. It is skipped.
  <!-- src: compiler/source-encoding "A byte order mark" -->
  <!-- test: crates\driver\tests\it\encoding.rs -->
- `source.file.4` Outside its strings, comments, `DATA` items and metacommand lines, a file holds only the
  characters of ASCII. Any other character there is an error: `café = 1` is one.
  <!-- src: crates\syntax\src\lexer.rs -->
  <!-- test: crates\syntax\tests\it\lexer.rs -->

### Remarks

How the characters of a string are stored is a matter of the program's strings, which in `next` hold UTF-8
(chapter 4). The metacommand lines, `$ENCODING` among them, are in chapter 3.

## 2.2 Lines

### Syntax

<!-- grammar: SourceFile FileStatement Separator LinePrefix Body newline -->
```ebnf
SourceFile    = LinePrefix [ FileStatement ] { Separator [ FileStatement ] } .
FileStatement = Statement | Procedure .
Separator     = ":" | newline LinePrefix .
LinePrefix    = [ number ] [ label ":" ] .
Body          = { [ Statement ] Separator } .
newline       = <a line end: CR LF, LF or CR> .
```
<!-- end grammar -->

### Semantics

- `source.line.1` A line ends at a carriage return and a line feed together, at a line feed alone, or at a carriage
  return alone.
  <!-- src: crates\syntax\src\lexer.rs -->
  <!-- test: crates\syntax\tests\it\lexer.rs -->
- `source.line.2` A `_` that is the last character of a line but blanks, outside a string and a comment, continues
  the line: the next line is read as part of this one, and the `_` and the line end count as a blank. A `_` that
  ends a word does so too, and is then not part of the word: `x = a OR_` on one line and `b` on the next is
  `x = a OR b`.
  <!-- src: crates\syntax\src\lexer.rs -->
  <!-- test: crates\syntax\tests\it\lexer.rs; verification\v70_b1_or_glued.bas -->

### Remarks

A line number and a label before a line's statements are named in chapter 10, which says where a jump may go.

## 2.3 Comments

### Semantics

- `source.comment.1` A comment starts at a `'` outside a string and outside the items of a `DATA`, or at the word
  `REM`, and runs to the end of the line. `REM` starts one wherever it stands as a word of its own, also after a
  statement: `PRINT 1 REM done` prints 1. `REMARK` is a name, and so is `rem` after a dot.
  <!-- src: crates\syntax\src\lexer.rs -->
  <!-- test: crates\syntax\tests\it\lexer.rs -->
- `source.comment.2` A comment may hold any character, and nothing of it reaches the program.
  <!-- src: compiler/source-encoding "Comments of a UTF-8 file" -->
  <!-- test: crates\driver\tests\it\encoding.rs -->

### Remarks

A comment whose text starts with `$`, such as `'$INCLUDE`, is a metacommand (chapter 3). A comment that starts with
`REM` right after `THEN` makes its `IF` a single-line `IF` (chapter 10).

## 2.4 Tokens

### Syntax

<!-- grammar: word word_start word_char letter digit type_suffix number digits float_suffix exponent hex_digit octal_digit binary_digit string interp_start interp_text interp_char interp_end -->
```ebnf
word        = word_start { word_char } { "." word_char { word_char } } [ type_suffix ] .
word_start  = letter | "_" .
word_char   = letter | digit | "_" .
letter      = "A" … "Z" .
digit       = "0" … "9" .
type_suffix = "~%%" | "~&&" | "~%&" | "~`" { digit } | "%%" | "%&" | "~%" | "~&" | "&&" | "##"
            | "%" | "&" | "!" | "#" | "$" { digit } | "`" { digit } .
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
string       = `"` { <any character but a line end or "> } [ `"` ] .
interp_start = "$" `"` .
interp_text  = interp_char { interp_char } .
interp_char  = <any character but a line end, ", { or }> | "{{" | "}}" | `""` .
interp_end   = `"` .
```
<!-- end grammar -->

### Semantics

- `source.token.1` Letters in a word may be written in either case, and two words that differ only in the case of
  their letters are the same word. `Total` and `TOTAL` name one variable, and `print` is `PRINT`.
  <!-- src: crates\syntax\src\lexer.rs; crates\sema\src\check\mod.rs -->
  <!-- test: crates\syntax\tests\it\lexer.rs -->
- `source.token.2` `< =`, `> =` and `< >`, with blanks between the two signs, are the operators `<=`, `>=` and
  `<>`. So are `=<`, `=>` and `><`.
  <!-- src: crates\syntax\src\lexer.rs -->
  <!-- test: verification\v70_d1_lt_space_eq.bas; verification\v70_d4_eq_lt.bas -->
- `source.token.3` A string holds the characters between its quotes. It cannot hold a `"`; `CHR$(34)` gives one.
  A string that the line ends before its closing quote ends there.
  <!-- src: crates\syntax\src\lexer.rs -->
  <!-- test: crates\syntax\tests\it\lexer.rs -->
- `source.token.4` In an interpolated string, `""` stands for one `"`, and `{{` and `}}` for `{` and `}`. A single
  `{` starts an expression, which the next `}` outside its own strings ends. The line end ends every interpolated
  string open on the line.
  <!-- src: language/string-interpolation "Braces and quotes in an interpolated string" -->
  <!-- test: crates\syntax\tests\it\lexer.rs -->

### Remarks

The type and the value of a number are in chapter 4, and what an interpolated string gives in chapter 6. In a `DATA`
statement the items have rules of their own (chapter 9).

## 2.5 Names

### Syntax

<!-- grammar: name value_name enum_function target_name indexed_name sub_name label plain_name DeclaredName -->
```ebnf
name       = <a word with none of ENUM, ENUMNAME, ENUMVALID, MODULE, EXPORT, IMPORT, REF, NEW, NOTHING, TRY, CATCH and FINALLY as a part between dots> .
value_name = <a name other than AND, ELSE, EQV, IMP, MOD, NOT, OR, THEN, TO, XOR, _ANDALSO, _NEGATE and _ORELSE> .
enum_function = <ENUMNAME or ENUMVALID, with any type suffix> .
target_name  = <a name, but not a statement word without a type suffix> .
indexed_name = <a target_name, but not another statement word without a type suffix other than OPTION, DEFINE and _DEFINE> .
sub_name     = <a target_name, but not a reserved word or another statement word without a type suffix> .
label        = <a name with no type suffix that is no reserved word, END or SYSTEM> .
plain_name   = <a name with no dot and no type suffix> .
DeclaredName = name { "." name } .
```
<!-- end grammar -->

### Semantics

- `source.name.1` A word of more than 40 characters is an error wherever it stands in the code. The type suffix and a
  `_` that continues the line are not counted, and each part of a dotted name counts on its own. A dotted name of a
  variable, a constant or a procedure that has more than 40 characters with its dots is an error too.
  <!-- src: compiler/pipeline "The 40-character limit on names" -->
  <!-- test: verification\v66_e01_name41_variable.bas -->
- `source.name.2` A name that ends in a type suffix has the type that the suffix names, as the reference's table
  [Types](../reference/appendix-types.md) lists: `%` is `INTEGER`, `&` `LONG`, `&&` `_INTEGER64`, `%%` `_BYTE`,
  `%&` `_OFFSET`, `` ` `` `_BIT`, `!` `SINGLE`, `#` `DOUBLE`, `##` `_FLOAT` and `$` `STRING`. A `~` before an integer
  suffix makes the type unsigned. Digits after `$` give a string of that many bytes, and digits after `` ` `` a
  `_BIT` of that many bits.
  <!-- src: crates\syntax\src\lexer.rs; docs\reference\appendix-types.md -->
  <!-- test: verification\v82_o1_types.bas -->
- `source.name.3` A reserved word, without a type suffix, names nothing: no variable, constant, procedure, label,
  type or member. The reserved words are those of the reference's appendix
  [Reserved words](../reference/appendix-reserved.md), but `LIST`, and in `next` also `ENUM`, `ENUMNAME`,
  `ENUMVALID`, `MODULE`, `EXPORT`, `IMPORT`, `REF`, `NEW`, `NOTHING`, `TRY`, `CATCH` and `FINALLY`. These twelve may not be a part of a
  dotted name either. With a type suffix a reserved word is a name: `print$` is a variable.
  <!-- src: crates\syntax\src\parser\keywords.rs; language/enums "The words of the feature are reserved where it is on"; language/collections "LIST, MAP and OF are not reserved"; tests\frontend\reftypes_new_errors.bas -->
  <!-- test: crates\syntax\tests\it\grammar.rs; tests\frontend\enum_names_taken_errors.bas; tests\frontend\next_reserved_errors -->

### Remarks

Which words start a statement, and so cannot start an assignment, is said in the grammar's section "Words a name
may not be". Where a dot in a name is part of the name and where it reaches a member is in chapter 12.

Against the edition `qb64pe`, `next` reads its files as UTF-8, skips a byte order mark, reserves the nine words of
`source.name.3`, frees `LIST`, and adds interpolated strings and the signs `+=`, `-=` and `*=`.
