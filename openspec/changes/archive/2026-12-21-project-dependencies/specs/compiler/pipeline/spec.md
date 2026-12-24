## MODIFIED Requirements

### Requirement: Included files
A comment `'$INCLUDE:'file'` (or `REM $INCLUDE:'file'`) SHALL include the file after the line it is on;
`$INCLUDE:'file'` without a comment SHALL be an error, as in the old compiler. A name SHALL first be looked up in
the including file's folder, added to that folder as text, so that a name that starts with a slash or backslash
stays inside it; a name with a drive SHALL skip this place. Then, for a relative name whose first part (up to the
first `/` or `\`) is the name of one of the project's dependencies, letter case ignored, the rest of the name SHALL
be looked up in that dependency's folder (spec `compiler/dependencies`). Then an absolute path SHALL be used as
written, and a relative one SHALL be looked up relative to the compiler root (see the CLI spec), never relative to
the working directory. `$INCLUDEONCE` in a file SHALL make later inclusions of that file empty. Names that open one file on disk SHALL be
that one file, also on Windows a name that differs only in case (D-065). A missing file, an empty name,
or an inclusion deeper than 100 levels SHALL be an error at the include; a file that includes itself SHALL NOT be
an error by itself. Diagnostics in an included file SHALL name that file and its line and column.
A block or a SUB or FUNCTION opened in one file and closed in a file it includes, or opened in an included file
and closed in the file that includes it, SHALL compile and run as if the included text stood at the include,
as in the old compiler.

#### Scenario: Nested include not looked up in the main file's folder
- **WHEN** the main file includes `sub/a.bi`, `sub/a.bi` includes `b.bi`, and `b.bi` exists only next to the
  main file (and not under the compiler root)
- **THEN** the compile fails with "file not found" at the include in `sub/a.bi`

#### Scenario: A name with a leading slash
- **WHEN** the main file includes `inc/a.bi`, `inc/a.bi` includes `'$INCLUDE:'/sub/b.bi'`, and `b.bi` includes
  `'$INCLUDE:'\..\c.bi'`
- **THEN** `inc/sub/b.bi` and `inc/c.bi` are included, as in the old compiler (`verification\v78_a1`)

#### Scenario: Include relative to the compiler root
- **WHEN** a program includes `'$INCLUDE:'extra/x.bi'`, which exists only under the directory given with
  `--include-root`
- **THEN** that file is included

#### Scenario: Include from a dependency
- **WHEN** the project's `qb64rust.toml` names the dependency `toolbox64`, and a program includes
  `'$INCLUDE:'toolbox64/DS/HashTable.bi'`, and no `toolbox64` folder stands beside the including file
- **THEN** `DS/HashTable.bi` in the dependency's folder is included, and a file it includes by a relative name
  is looked up in its own folder first

#### Scenario: The including file's folder comes first
- **WHEN** the project names the dependency `lib`, and `lib/a.bi` exists both beside the including file and in
  the dependency's folder
- **THEN** the file beside the including file is included

#### Scenario: A dependency's name with a backslash and in other letter case
- **WHEN** the project names the dependency `toolbox64`, and a program includes `'$INCLUDE:'Toolbox64\DS\HashTable.bi'`
- **THEN** `DS/HashTable.bi` in the dependency's folder is included

#### Scenario: Include without a comment
- **WHEN** a program contains `$INCLUDE:'lib.bi'` (no `'` or `REM`)
- **THEN** the compile fails with an error at that line, which is not marked "not supported yet"

#### Scenario: Error in an included file
- **WHEN** `lib.bm` has a syntax error on its line 4 and the main file includes it
- **THEN** the error is reported at `lib.bm` line 4

#### Scenario: Block closed in an included file
- **WHEN** the main file opens `FOR i = 1 TO 2`, the next line includes a file whose lines are a `PRINT` and
  `NEXT`, and the main file then prints `after`
- **THEN** the program compiles, and its output is the included `PRINT` twice, then `after`, as the old
  compiler's (`verification\v16_m7_block_across`)

#### Scenario: SUB closed in an included file
- **WHEN** the main file opens `SUB s`, and the file it includes on the next line holds the SUB's body and
  `END SUB`
- **THEN** the program compiles, and a call of `s` runs that body (`verification\v16_m7_sub_across`)

#### Scenario: Every kind of block, both ways
- **WHEN** a `FOR`, `DO`, `IF`, `SELECT CASE`, `WHILE`, SUB or FUNCTION is opened in one file and closed in the
  other, an `ELSE` stands in the included file, a `NEXT j, i` there closes two loops of the main file, or the
  closer is two levels of include down
- **THEN** each program compiles and prints what the old compiler's prints (`verification\v57_b01`–`b15`, `b17`,
  `b18`, `b20`)

#### Scenario: A block an included file leaves open
- **WHEN** an included file opens `FOR i = 1 TO 2` and nothing closes it
- **THEN** the compile fails with the error of a `FOR` without `NEXT` (`verification\v57_b16`)

#### Scenario: NEXT of another variable across files
- **WHEN** the main file opens `FOR i` and the included file closes it with `NEXT j`
- **THEN** the compile fails with an error at `NEXT j` in the included file (`verification\v57_b19`)

#### Scenario: NEXT inside a $IF of an included file
- **WHEN** the main file opens `FOR i` and the included file closes it with a `NEXT i` inside a `$IF`
- **THEN** the compile fails with one error, at the `NEXT` (the old compiler's "NEXT without FOR",
  `verification\v57_b21`)

#### Scenario: A CONST in a SUB opened by an included file
- **WHEN** an included file opens a SUB, and its part in the main file defines `CONST n = 5`
- **THEN** `n` is the SUB's: a `TYPE` in that part may size a member with it and the main module's `n` is a variable;
  a main-module `CONST n` below is "Name already in use" at the main module's use of `n`, and a main-module `TYPE`
  below that sizes a member with it is "Invalid number/constant after STRING * type" (`verification\v57_b22`–`b25`)

#### Scenario: Included twice
- **WHEN** a file that does not contain `$INCLUDEONCE` is included twice
- **THEN** it is parsed twice, and the names in each inclusion are distinct symbols

#### Scenario: Included once by a name that differs only in case
- **WHEN** on Windows a file that starts with `$INCLUDEONCE` is included as `v70_inc/once_case.bm`, then as
  `v70_inc/ONCE_CASE.BM`
- **THEN** it is included once, where the old compiler includes it twice (D-065,
  `verification\v70_i3_includeonce_name_case`)
