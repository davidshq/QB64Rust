# 3. Metacommands and conditional compilation

A metacommand is an instruction to the compiler. It chooses which lines are compiled, reads another file in, or sets
something for a file or the whole program. It is no statement: nothing of it runs.

## 3.1 The form of a metacommand

### Examples

```qb64
$LET LEVEL = 2
'$INCLUDE: 'shapes.bi'
$CHECKING:OFF
```

### Semantics

- `meta.form.1` A metacommand is a line that starts with `$` and a word. Only blanks may stand before the `$`: a tab
  there is an error, and so is a metacommand after a statement and a `:`.
  <!-- src: crates\syntax\src\pp.rs -->
  <!-- test: verification\v16_m6_after_colon; tests\frontend\metacommands_errors -->
- `meta.form.2` Four metacommands stand in a comment instead, whose text starts with the `$`: `$INCLUDE`, `$DYNAMIC`,
  `$STATIC` and `$ENCODING`. Outside a comment they are errors.
  <!-- src: compiler/pipeline "Comment metacommands are never ignored"; compiler/source-encoding "The $ENCODING line" -->
  <!-- test: tests\frontend\comment_metacommands; verification\v16_m7_bare; crates\driver\tests\it\encoding.rs -->
- `meta.form.3` The word may be written in any case of letters.
  <!-- src: crates\syntax\src\pp.rs -->
  <!-- test: verification\v50_x20_checking_lower -->
- `meta.form.4` A `$` line outside a comment whose word is no metacommand is an error. The metacommands are those of
  the reference's appendix [Metacommands](../reference/appendix-metacommands.md).
  <!-- src: compiler/pipeline "Metacommands the old compiler does not know" -->
  <!-- test: verification\v57_m03_lower_nosuch; verification\v57_m05_dollar_alone -->

## 3.2 Conditional compilation

A `$IF` chooses which lines are part of the program:

```text
$IF condition THEN
    lines
$ELSEIF condition THEN
    lines
$ELSE
    lines
$END IF
```

`$ELSEIF` may be written `$ELSE IF`, and `$END IF` may be written `$ENDIF`.

### Examples

```qb64
$LET TRACE = 1
$IF TRACE = 1 AND WIN THEN
    PRINT "tracing on Windows"
$ELSE
    PRINT "not tracing, or not on Windows"
$END IF
```

### Semantics

- `meta.cond.1` Only the lines of the first branch whose condition is true are compiled. With no such branch, those of
  the `$ELSE` branch are, if there is one. There may be any number of `$ELSEIF` branches, and at most one `$ELSE`,
  which is the last.
  <!-- src: compiler/pipeline "Preprocessor" -->
  <!-- test: tests\corpus\slice\s23_preprocessor; verification\v16_m6_two_else -->
- `meta.cond.2` The lines of a branch that is not compiled may hold any text. Only a `$IF` and the lines that belong
  to it are looked for, so that the branch ends at its own `$ELSEIF`, `$ELSE` or `$END IF`.
  <!-- src: compiler/pipeline "Preprocessor" -->
  <!-- test: verification\v16_m6_unknown_meta; verification\v16_m6_error_inactive; verification\v16_m6_inactive_header -->
- `meta.cond.3` A `$IF` with no `THEN` is an error, and so are a `$IF` with no `$END IF` and an `$ELSEIF`, `$ELSE` or
  `$END IF` with no `$IF`.
  <!-- src: crates\syntax\src\pp.rs -->
  <!-- test: verification\v16_m6_no_then; verification\v16_m6_missing_end; tests\frontend\pp_if_errors -->
- `meta.cond.4` A `$IF` may stand inside a block, and a branch may hold whole blocks and whole procedures. A block or a
  procedure that starts in a branch ends in it.
  <!-- src: compiler/pipeline "Block structure"; crates\syntax\src\parser\mod.rs -->
  <!-- test: verification\v16_m6_block_inside; verification\v16_m6_sub_in_meta; tests\frontend\cross_next_in_pp_if_errors -->
- `meta.cond.5` A condition is one or more operands joined by `AND`, `OR` and `XOR`. An operand is a name, a number, or
  two words with a comparison between them: `=`, `<>`, `<`, `>`, `<=` or `>=`. The comparisons are worked out first,
  then `AND`, `OR` and `XOR` from left to right, with no order among the three. There is no `NOT`.
  <!-- src: crates\syntax\src\pp.rs -->
  <!-- test: verification\v16_m6_conditions; verification\v16_m6_not -->
- `meta.cond.6` A condition has no parentheses and no calls: `(A = 1)` and `DEFINED(A)` are errors.
  <!-- src: compiler/editions "Forms the next edition leaves out" -->
  <!-- test: crates\driver\tests\it\editions.rs -->
- `meta.cond.7` `$LET name = value` gives a name its value from that line on, in the order of the lines, across included
  files. The value is one number or one word. A later `$LET` of the name replaces it. Names and values are compared
  without regard to the case of letters.
  <!-- src: compiler/pipeline "Preprocessor"; crates\syntax\src\pp.rs -->
  <!-- test: verification\v16_m6_let_forms; verification\v16_m6_let_two_words; verification\v16_m7_let_reaches_main -->
- `meta.cond.8` A name that stands alone is true when its value is not 0. A name that has no value is an error, alone and
  on the left of a comparison. A condition that is not evaluated gives no such error: one in a branch that is
  skipped, or of an `$ELSEIF` after the branch that is taken. `WASM` is no error, and is false, where it has no
  value.
  <!-- src: compiler/editions "Forms the next edition leaves out" -->
  <!-- test: verification\v16_m6_conditions; crates\driver\tests\it\editions.rs -->
- `meta.cond.9` `name = DEFINED` is true when a `$LET` gave the name a value, and `name = UNDEFINED` when none did.
  `name <> UNDEFINED` is the same as `name = DEFINED`.
  <!-- src: crates\syntax\src\pp.rs -->
  <!-- test: verification\v16_m6_conditions -->
- `meta.cond.10` These names have a value from the start, -1 where the table says so and otherwise 0. A `$LET` does not
  change them.
  <!-- src: compiler/pipeline "Preprocessor"; compiler/wasm-target "The target's name in a program"; crates\syntax\src\pp.rs -->
  <!-- test: verification\v16_m6_conditions; crates\driver\tests\it\wasm_target.rs -->

  | Name | -1 on |
  |---|---|
  | `WIN`, `WINDOWS` | Windows |
  | `LINUX` | Linux and macOS |
  | `MAC`, `MACOSX`, `_ARM_` | macOS |
  | `WASM` | the wasm target |
  | `32BIT` | the wasm target |
  | `64BIT` | Windows, Linux and macOS |
  | `_QB64PE_` | every platform |

- `meta.cond.11` `VERSION` is `4.7.0`, the version of QB64pe whose library the program has. It compares as a version, one
  number between dots at a time: `VERSION >= 4.10.0` is false.
  <!-- src: crates\syntax\src\pp.rs -->
  <!-- test: tests\corpus\slice\s23_preprocessor -->
- `meta.cond.12` Six names tell what the program has set: `_EXPLICIT_`, `_EXPLICITARRAY_`, `_ASSERTS_`, `_DEBUG_`,
  `_SOCKETS_` and `_CONSOLE_`. Each is 0 when the program has not set it, and has one value on every line of the
  program, also above the line that sets it. `_EXPLICIT_` is true in `next`. `_CONSOLE_` is 1 with `$CONSOLE`, and 2
  with `$CONSOLE:ONLY`.
  <!-- src: compiler/pipeline "Precompiler flags" -->
  <!-- test: tests\corpus\slice\s68_precompiler_flags; verification\v26_h_flag_console -->
- `meta.cond.13` `$ERROR text` in lines that are compiled is an error with that text. In a branch that is not compiled it
  does nothing.
  <!-- src: compiler/pipeline "Preprocessor" -->
  <!-- test: verification\v16_m6_error_active; verification\v16_m6_error_inactive -->

### Remarks

A program that tests a name it may have misspelled compares it with `DEFINED`: `$IF TRACE = DEFINED THEN`.

## 3.3 Included files

### Examples

```qb64
'$INCLUDE: 'shapes.bi'
REM $INCLUDE: 'shapes.bi'
```

### Semantics

- `meta.incl.1` `$INCLUDE`, a colon and a file's name between two `'` stand in a comment. The lines of that file are read
  after the line that holds the comment, and are part of the program as if they stood there.
  <!-- src: compiler/pipeline "Included files" -->
  <!-- test: tests\frontend\include_ok; verification\v16_m7_order -->
- `meta.incl.2` A name is first looked for in the folder of the file that holds the `$INCLUDE`, then in the compiler's
  root folder. It is not looked for in the folder the compiler runs in. A name with a drive is used as written.
  <!-- src: compiler/pipeline "Included files" -->
  <!-- test: verification\v16_m7_main_folder; crates\driver\tests\it\cli.rs -->
- `meta.incl.3` A file that is not found, an empty name, and files included more than 100 deep are errors.
  <!-- src: compiler/pipeline "Included files" -->
  <!-- test: verification\v16_m7_missing; verification\v16_m7_self; tests\frontend\include_errors -->
- `meta.incl.4` A file may be included any number of times, and is compiled each time. A file that holds the line
  `$INCLUDEONCE` is read only at its first `$INCLUDE`. Two names that reach one file on the disk name one file.
  <!-- src: compiler/pipeline "Included files" -->
  <!-- test: verification\v16_m7_twice; tests\frontend\include_ok -->
- `meta.incl.5` A block or a procedure may start in one file and end in another.
  <!-- src: compiler/pipeline "Included files" -->
  <!-- test: verification\v57_b01_for_main_next_inc; verification\v57_b12_two_levels; tests\frontend\include_cross_ok -->
- `meta.incl.6` A file of the edition `next` that is included has the same extensions as the file that includes it, because
  the edition turns them on for every file of the project's folder.
  <!-- src: compiler/extensions "Extensions table of the settings file"; compiler/extensions "The setting is per file" -->
  <!-- test: crates\driver\tests\it\editions.rs -->

### Remarks

A module (chapter 13) is the other way to use a second file. It has names of its own, where an included file shares
all names with the program. A module file may not hold an `$INCLUDE`.

## 3.4 Settings of a file and of the program

### Semantics

- `meta.set.1` `'$DYNAMIC` makes the arrays that a `DIM` with constant bounds declares below it dynamic. `'$STATIC`
  makes those below it static again, as they are at the start (chapter 12).
  <!-- src: compiler/pipeline "$STATIC and $DYNAMIC take effect" -->
  <!-- test: tests\corpus\slice\s52_dynamic -->
- `meta.set.2` `$CHECKING:OFF` takes the checks at run time from the lines below it, up to the next `$CHECKING:ON`, in the
  order of the source text. An index is then not checked, and an error or an event waits until a line with checks
  runs.
  <!-- src: language/run-time-checks "The CHECKING metacommand"; language/run-time-checks "Statements without checks" -->
  <!-- test: verification\v50_c_checking; tests\frontend\checking_typed -->
- `meta.set.3` `$STRINGS:CP437` makes the strings of the whole program hold code page 437, and `$STRINGS:UTF8` makes them
  hold UTF-8, which is what `next` starts with. The line stands in the main file, above its first statement and
  outside any `$IF`.
  <!-- src: language/unicode-strings "The $STRINGS line" -->
  <!-- test: crates\driver\tests\it\strings.rs; tests\frontend\strings_below_statement_errors; tests\frontend\strings_in_if_errors -->
- `meta.set.4` `$EXTENSIONS:` and a list of names turn features of the language on, or off with a `!` before the name,
  for the file that holds the line. The line stands above the file's first statement.
  <!-- src: compiler/extensions "The $EXTENSIONS line"; compiler/extensions "Where the line stands" -->
  <!-- test: crates\driver\tests\it\extensions.rs; tests\frontend\extensions_below_statement_errors -->
- `meta.set.5` `$UNSTABLE:TYPEFIELDS` allows the markers `_DYNAMIC` and `_STATIC` on the member arrays of the `TYPE` blocks
  below it (chapter 12).
  <!-- src: language/unstable-features "$UNSTABLE flags" -->
  <!-- test: tests\frontend\typefields_markers; tests\frontend\unstable_forms -->
- `meta.set.6` `$ASSERTS` makes the program check its `_ASSERT` statements. Without it, they do nothing. It holds for the
  whole program, wherever the line stands.
  <!-- src: crates\sema\src\check\mod.rs; tests\frontend\asserts_forms.bas -->
  <!-- test: tests\corpus\slice\s106_asserts -->

### Not fixed

- `meta.set.7` What a statement below `$CHECKING:OFF` does with an index outside its array's bounds, or with a memory block
  that does not hold the place it names, is undefined.
  <!-- src: language/run-time-checks "Indexes without checks"; language/run-time-checks "Memory statements without checks" -->
  <!-- test: none -->

### Remarks

The other metacommands set things of the library or of the built program, such as `$CONSOLE`, `$RESIZE`, `$EXEICON`
and `$VERSIONINFO`. Their pages in the language reference describe them.

Against the edition `qb64pe`, `next` has `$EXTENSIONS` and `$STRINGS`, and reads `'$ENCODING`, which is a plain
comment there.
