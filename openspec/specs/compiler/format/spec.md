# compiler/format Specification

## Purpose
The `-y` mode of `qb64rust`: lays out a QB64 source file as `qb64pe -y` lays it out (indentation, spacing, keyword
case, the spelling of names), with the same layout settings, without changing the program.

## Requirements

### Requirement: Format command
`qb64rust -y [-q] [-m] [-f:<layout setting>=<value>]... <file.bas> -o <out>` SHALL write the formatted text of
the file to `<out>` and exit with status 0. Without `-o`, it SHALL exit with status 1, print that formatting
requires an output file, and write nothing. Formatting SHALL NOT build, run or write C++. It SHALL NOT change the
input file.

#### Scenario: Runner's format line
- **WHEN** `qb64rust -y -m -f:autoindent=1 -f:autoindentsize=4 -f:indentsubs=1 -f:autolayout=1
  -f:keywordcapitals=0 -f:keywordlowercase=0 general.bas -o out` runs in QB64pe's `format_tests\general`
- **THEN** the exit status is 0 and `out` equals `full-cc.out`

#### Scenario: No output file
- **WHEN** `qb64rust -y prog.bas` is run without `-o`
- **THEN** the exit status is 1, a message says that formatting requires an output file, and no file is written

### Requirement: Layout settings
The settings `AutoIndent`, `IndentSubs`, `AutoLayout`, `KeywordCapitals` and `KeywordLowercase` (each `true`,
`on`, `yes`, `1` or `-1` for true, `false`, `off`, `no` or `0` for false, in any case) and `AutoIndentSize` (1 to
64, read as `VAL` reads it) SHALL be read as `qb64pe` reads them. Names are not case
sensitive. Keywords SHALL be in capitals when only `KeywordCapitals` is true, in lower case when only
`KeywordLowercase` is true, and in CamelCase otherwise. A value out of range or not boolean SHALL be an error
(exit 1).

#### Scenario: Both keyword settings
- **WHEN** `-f:KeywordCapitals=true -f:KeywordLowercase=true` is given
- **THEN** keywords are written in CamelCase, as `qb64pe` writes them

#### Scenario: Indent size out of range
- **WHEN** `-f:AutoIndentSize=65` is given
- **THEN** the exit status is 1 with a message that the size must be in the range 1 to 64

### Requirement: Default settings
A layout setting that is not given SHALL take QB64pe's built-in default: `AutoIndent` true, `AutoIndentSize` 4,
`IndentSubs` true, `AutoLayout` true, keywords in CamelCase. A setting is given by `--format-default`, by the
`[format]` table of the program's `qb64rust.toml`, or by `-f:`. QB64pe's `config.ini` SHALL NOT be read.

#### Scenario: No settings
- **WHEN** a program with no `qb64rust.toml` in its folder or above is formatted with no `-f:` setting
- **THEN** the output equals `qb64pe -y` with the five defaults given explicitly

### Requirement: Output equal to the old compiler's
For a program the old compiler formats, the output SHALL equal `qb64pe -y`'s output with the same settings, byte for
byte after line endings are taken as LF, unless a row of `DIVERGENCES-QB64PE.md` says otherwise. This SHALL hold for
spacing, keyword case, indentation, metacommands, comments, labels and line numbers. It SHALL hold with
`OneStatementPerLine` and `BlockIf` both false; `qb64pe -y` has no such settings.

#### Scenario: Spacing and keyword case
- **WHEN** the line `if x   =   1 then` is formatted with the defaults
- **THEN** it becomes `If x = 1 Then`

#### Scenario: Indentation by control depth
- **WHEN** a `SELECT CASE` with a `CASE 1` and one statement is formatted inside a `SUB` with the defaults
- **THEN** `Select Case x` is indented one level, `Case 1` two levels, and the statement three, as in QB64pe's
  `format_tests\general\full-cc.out`

#### Scenario: Metacommand in a comment
- **WHEN** the line `        '$include:'inc.bi'` inside an `IF` block is formatted with the defaults
- **THEN** it becomes `    '$Include:'inc.bi'`

### Requirement: Names spelled as declared
Each variable, array, constant, procedure and label SHALL be written everywhere with the spelling of its
definition, as the old compiler writes it. A call before the definition SHALL be written the same. A built-in
SHALL be written with the old compiler's spelling for the keyword style.

#### Scenario: Variable and procedure spelling
- **WHEN** `DIM myVar AS LONG`, `MYVAR = 1`, `x = myfunc(2)` and later `FUNCTION myFunc (n)` are formatted with the
  defaults
- **THEN** the lines read `Dim myVar As Long`, `myVar = 1`, `x = myFunc(2)` and `Function myFunc (n)`

#### Scenario: Built-in spelling
- **WHEN** `x = len("a") + _rgb32(1, 2, 3)` is formatted with the defaults
- **THEN** it becomes `x = Len("a") + _RGB32(1, 2, 3)`

### Requirement: The old IDE's corrections
`?` used as `PRINT` SHALL be written as the `PRINT` keyword in the keyword style, and a string that has no
closing quote at the end of the line SHALL get one, as `qb64pe -y` does.

#### Scenario: Question mark
- **WHEN** `PRINT x;:?MYVAR` is formatted with the defaults, `myVar` declared so
- **THEN** it becomes `Print x;: Print myVar`

### Requirement: Lines left as written
A line joined to the next by `_`, together with the lines it joins, SHALL be written as read. The lines from
`'$FORMAT:OFF` to `'$FORMAT:ON` SHALL keep their own indentation and spacing; only the letter case of keywords and
names SHALL be applied to them, as `qb64pe -y` applies it with `AutoIndent` and `AutoLayout` off. The text of a
comment, of a string literal and of a `DATA` item SHALL never change.

#### Scenario: Continued line
- **WHEN** `print   1; _` / `2` is formatted
- **THEN** both lines are written unchanged

#### Scenario: Format off
- **WHEN** the lines between `'$FORMAT:OFF` and `'$FORMAT:ON` hold `  for i=1 to 2:next`
- **THEN** that line is written `  For i=1 To 2:Next`, its indent and spacing as read

### Requirement: Layout off
With `AutoLayout` false, each line SHALL keep its own spacing. Only the keyword case, the spelling of names and,
when `AutoIndent` is true, the indentation SHALL be applied, as `qb64pe -y` applies them.

#### Scenario: Spacing kept
- **WHEN** `if x   =   1 then` is formatted with `-f:AutoLayout=false`
- **THEN** it becomes `If x   =   1 Then`

### Requirement: Formatting keeps the program
The formatted text SHALL be the same program: compiled, it SHALL give the same typed tree as the input.
Formatting the output again with the same settings SHALL give the same text.

#### Scenario: Same typed tree
- **WHEN** a corpus program and its formatted text are each dumped with `--dump typed`
- **THEN** the two dumps are equal apart from source positions and the letter case of names

#### Scenario: Idempotent
- **WHEN** a formatted program is formatted again with the same settings
- **THEN** the text does not change

### Requirement: Program with an error
When the parser reports an error (a syntax error, or an included file that is not found), `-y` SHALL print the
diagnostics as a compile prints them, exit with status 1, and write no output file. An error of a later stage (a
SUB that is not defined, a type error) SHALL NOT stop formatting: `-y` SHALL print the
diagnostics, write the output file and exit with status 0. A warning SHALL NOT stop formatting. A
`qb64rust.toml` that cannot be used SHALL stop formatting: `-y` SHALL print the error with the file's name and
line, exit with status 1, and write no output file.

#### Scenario: Syntax error
- **WHEN** a program whose second line is `x = 1 +` is formatted
- **THEN** the exit status is 1, the error names line 2, and no output file exists

#### Scenario: A SUB that is not defined
- **WHEN** a file whose only line is `call   missing` is formatted
- **THEN** the error `CALL missing`: no SUB of this name is printed, the exit status is 0, and the output file
  reads `Call missing`

#### Scenario: A bad settings file
- **WHEN** `qb64rust.toml` beside `p.bas` holds `[format]` and `keyword-case = "uper"`, and `qb64rust -y p.bas -o
  out.bas` is run
- **THEN** the error names `qb64rust.toml` and its line 2, the exit status is 1, and `out.bas` does not exist

### Requirement: Included files
An included file SHALL be read to resolve names and SHALL NOT be formatted or written. The `$INCLUDE` line itself
SHALL be formatted. Included files SHALL be looked up as a compile looks them up (the including file's folder,
then the compiler root).

#### Scenario: Name from an include
- **WHEN** `main.bas` includes `inc.bi`, which declares `DIM SHARED total AS LONG`, and `main.bas` writes `TOTAL = 1`
- **THEN** the formatted `main.bas` reads `total = 1`, and `inc.bi` is unchanged

### Requirement: Names in an incomplete program
A program is incomplete when a later stage reports an error, or when its main file's name does not end in
`.bas`. In an incomplete program a name SHALL take the spelling of its definition only when a statement declares
it: a `SUB`, `FUNCTION` or `DECLARE` line, `DIM`, `REDIM`, `COMMON`, `SHARED`, `STATIC`, `CONST`, a parameter, a
`TYPE` block, or a label. A variable that no statement declares SHALL be written as read at each use. Built-ins
and keywords SHALL be written as in a complete program.

#### Scenario: A variable declared elsewhere
- **WHEN** `lib.bm` holds `SUB a`, `atkfac = 1`, `ATKFAC = 2`, `END SUB` and is formatted alone
- **THEN** the two lines read `atkfac = 1` and `ATKFAC = 2`

#### Scenario: A name the file declares
- **WHEN** `lib.bm` holds `SUB Bump`, `DIM Total AS LONG`, `TOTAL = 1`, `END SUB`, `SUB b`, `BUMP`, `CALL other`,
  `END SUB` and is formatted alone
- **THEN** the lines read `total` as `Total` and `BUMP` as `Bump`, and `Call other` keeps `other` as read

#### Scenario: Alone and inside its program
- **WHEN** an include file is formatted alone, and then as a file of the program that includes it
- **THEN** the two results are equal but for the letter case of names, and every name whose case the first
  changed has the same case in the second

#### Scenario: A complete program is not affected
- **WHEN** `prog.bas` without errors holds `total = 1` and then `TOTAL = 2`, with no declaration of `total`
- **THEN** both lines read `total`, as `qb64pe -y` writes them

### Requirement: An include file inside its program
`-y` SHALL take `--program <file>`. The program SHALL then be that file: it is read, parsed and checked with its
included files, and its settings file is the one found from it. The input file SHALL be laid out as a file of
that program, with the same result as the editor gives it there, and only the input file SHALL be written. When
the program does not include the input file, `-y` SHALL print an error naming both files, write nothing and exit
with status 1. Named as its own program, the main file SHALL be laid out as without `--program`.

#### Scenario: A name the program declares
- **WHEN** `main.bas` holds `DIM SHARED Total AS LONG` and includes `lib/bump.bm`, which writes `TOTAL = 1`, and
  `qb64rust -y lib/bump.bm --program main.bas -o out.bm` is run
- **THEN** the line reads `Total = 1`, and `main.bas` is unchanged

#### Scenario: A file the program does not include
- **WHEN** `qb64rust -y other.bm --program main.bas -o out.bm` is run and `main.bas` does not include `other.bm`
- **THEN** the error reads `other.bm is not a file of the program main.bas`, `out.bm` is not written, and the
  exit status is 1

### Requirement: Lines of an incomplete program keep their tokens
In an incomplete program, a line whose layout would read as other tokens than the line, letter case and blanks
aside, SHALL be indented and otherwise kept as typed but for letter case. When that also reads as other tokens,
the line SHALL be written as read.

#### Scenario: A statement the check rejects is not changed
- **WHEN** `prog.bas` holds `kill ("a", "b")`, which the check rejects
- **THEN** the line reads `Kill ("a", "b")`, not `Kill ("a"), "b"`

### Requirement: Format table of the settings file
`-y` SHALL read the `[format]` table of the first `qb64rust.toml` found in the folder of the file it formats or a
folder above it. The table SHALL hold `auto-indent`, `indent-subs`, `auto-layout`, `one-statement-per-line`,
`block-if`, `call-parens` and `call-keyword` (each `true` or `false`), `indent-size` (an integer from 1 to 64) and
`keyword-case` (`"camel"`, `"upper"` or `"lower"`). A key that is absent SHALL leave its setting as it was given
otherwise.

#### Scenario: Capitals for the project
- **WHEN** `qb64rust.toml` beside `p.bas` holds `[format]` and `keyword-case = "upper"`, and `p.bas` is `print 1`
- **THEN** `qb64rust -y p.bas -o out.bas` writes `PRINT 1`

#### Scenario: Only one key
- **WHEN** the table holds only `indent-size = 2`
- **THEN** blocks are indented two spaces a level and keywords are in CamelCase

#### Scenario: No table
- **WHEN** `qb64rust.toml` holds only a `[fixes]` table
- **THEN** the output is the same as with no `qb64rust.toml`

#### Scenario: Rewrites for the project
- **WHEN** the table holds `one-statement-per-line = true` and `block-if = true`, and `p.bas` is
  `IF a THEN x = 1: y = 2`
- **THEN** `qb64rust -y p.bas -o out.bas` writes `If a Then`, `    x = 1`, `    y = 2` and `End If`

#### Scenario: The command line turns a rewrite off
- **WHEN** the table holds `one-statement-per-line = true` and `-f:OneStatementPerLine=false` is given
- **THEN** `x = 0: y = 0` stays one line

#### Scenario: Calls rewritten for the project
- **WHEN** the table holds `call-parens = true` and `p.bas` holds `Show 3, 4`
- **THEN** `qb64rust -y p.bas -o out.bas` writes `Show(3, 4)`

### Requirement: Order of layout settings
A layout setting SHALL take its value from the highest of these that gives it: a `-f:` setting, then the
`[format]` table, then a `--format-default` option, then QB64pe's default. When `-f:KeywordCapitals` or
`-f:KeywordLowercase` is given, the keyword case SHALL come from those two alone, and the table's
`keyword-case` SHALL play no part.

#### Scenario: The command line over the file
- **WHEN** the table holds `indent-size = 2` and `-f:AutoIndentSize=8` is given
- **THEN** blocks are indented eight spaces a level

#### Scenario: CamelCase asked for on the command line
- **WHEN** the table holds `keyword-case = "upper"`, and `-f:KeywordCapitals=0 -f:KeywordLowercase=0` is given
- **THEN** keywords are written in CamelCase

#### Scenario: The file over a format default
- **WHEN** the table holds `keyword-case = "upper"` and `--format-default KeywordLowercase=true` is given
- **THEN** keywords are written in capitals

### Requirement: Format default option
`-y` SHALL take `--format-default <setting>=<value>` any number of times. The setting names and values SHALL be
those of the `-f:` layout settings, with the same errors. A name that is not a layout setting SHALL be an error
with exit status 1.

#### Scenario: No settings file
- **WHEN** `p.bas` has no `qb64rust.toml` above it and `--format-default KeywordCapitals=true` is given
- **THEN** keywords are written in capitals

#### Scenario: Not a layout setting
- **WHEN** `--format-default OptimizeCppProgram=true` is given
- **THEN** the exit status is 1 with a message that names the setting

### Requirement: A bad format table
An unknown key in `[format]`, a value of the wrong type, an `indent-size` outside 1 to 64 or a `keyword-case`
that is not one of the three words SHALL be an error that names the file, the line and, for a key, the known
keys.

#### Scenario: A misspelled key
- **WHEN** `qb64rust.toml` holds `[format]` and `indent = 2`
- **THEN** the error names `qb64rust.toml`, its line 2 and the seven keys

#### Scenario: Indent size out of range
- **WHEN** the table holds `indent-size = 65`
- **THEN** the error says that the size must be in the range 1 to 64

#### Scenario: A rewrite key that is not a boolean
- **WHEN** the table holds `block-if = "yes"`
- **THEN** the error says that the value of `block-if` must be true or false

### Requirement: Rewrite settings
`-y` SHALL take two settings beyond QB64pe's: `OneStatementPerLine` and `BlockIf`, each a boolean read as the
other boolean layout settings, both false by default. They SHALL be given by `-f:`, by `--format-default` and
by the `[format]` table, in the order of "Order of layout settings". With both false, no line SHALL differ from
the layout without them.

#### Scenario: Off by default
- **WHEN** `x = 0: y = 0` is formatted with no setting
- **THEN** it becomes `x = 0: y = 0`

#### Scenario: On the command line
- **WHEN** `x = 0: y = 0` is formatted with `-f:OneStatementPerLine=true`
- **THEN** the output is the two lines `x = 0` and `y = 0`

#### Scenario: A bad value
- **WHEN** `-f:BlockIf=maybe` is given
- **THEN** the exit status is 1 with a message that the setting needs `true` or `false`

### Requirement: One statement per line
With `OneStatementPerLine` true, a line that holds two or more statements SHALL be written as one line for each
statement, in order, without the colons between them, each indented by its block depth. A statement after
`CASE …`, after a block's `ELSE` or after `ELSEIF … THEN` on the same line SHALL go to its own line. A line
with one statement SHALL be written as without the setting.

#### Scenario: Two assignments
- **WHEN** `x = 0: y = 0` is formatted with the setting
- **THEN** the output is `x = 0` and `y = 0`

#### Scenario: A loop on one line
- **WHEN** `for i = 1 to 3: print i: next` is formatted with the setting
- **THEN** the output is `For i = 1 To 3`, `    Print i` and `Next`

#### Scenario: SELECT CASE on one line
- **WHEN** `SELECT CASE x: CASE 1: b = 5: CASE ELSE: b = 6: END SELECT` is formatted with the setting
- **THEN** the output is `Select Case x`, `    Case 1`, `        b = 5`, `    Case Else`, `        b = 6` and
  `End Select`

#### Scenario: A statement after ELSEIF and after ELSE
- **WHEN** a block `IF` has the lines `ELSEIF b THEN x = 2: b = 3` and `ELSE x = 3` and is formatted with the
  setting
- **THEN** those lines become `ElseIf b Then`, `    x = 2`, `    b = 3`, `Else` and `    x = 3`

#### Scenario: One statement and a colon
- **WHEN** `x = 1:` is formatted with the setting
- **THEN** the line is written as without the setting

### Requirement: A single-line IF is one statement
With `OneStatementPerLine` true and `BlockIf` false, a single-line `IF` with both of its branches SHALL count as
one statement. It SHALL be written on one line, and the colons inside its branches SHALL stay.

#### Scenario: Colons inside the IF stay
- **WHEN** `IF a THEN b = 1: x = 2` is formatted with `OneStatementPerLine` alone
- **THEN** it becomes `If a Then b = 1: x = 2`

#### Scenario: A statement before the IF
- **WHEN** `x = 1: IF a THEN b = 1: x = 2` is formatted with `OneStatementPerLine` alone
- **THEN** the output is `x = 1` and `If a Then b = 1: x = 2`

### Requirement: Single-line IF to a block
With `BlockIf` true, a single-line `IF` SHALL be written as a block: the `IF … THEN` line, the statements of
the first branch one level in, then `ELSE` and the statements of the second branch if the `IF` has an `ELSE`,
then `END IF`. With `OneStatementPerLine` false, the statements of a branch SHALL stay together on one line
with their colons. A single-line `IF` inside a branch SHALL become a block inside that block.

#### Scenario: Both branches
- **WHEN** `IF a THEN x = 1 ELSE x = 2` is formatted with `BlockIf`
- **THEN** the output is `If a Then`, `    x = 1`, `Else`, `    x = 2` and `End If`

#### Scenario: Several statements in a branch, both settings
- **WHEN** `IF hp <= 0 THEN PRINT "Dead": lives = lives - 1` is formatted with both settings
- **THEN** the output is `If hp <= 0 Then`, `    Print "Dead"`, `    lives = lives - 1` and `End If`

#### Scenario: Several statements in a branch, BlockIf alone
- **WHEN** the same line is formatted with `BlockIf` alone
- **THEN** the output is `If hp <= 0 Then`, `    Print "Dead": lives = lives - 1` and `End If`

#### Scenario: An IF inside a branch
- **WHEN** `IF a THEN IF b THEN x = 1 ELSE x = 2` is formatted with `BlockIf`
- **THEN** the output is `If a Then`, `    If b Then`, `        x = 1`, `    Else`, `        x = 2`,
  `    End If` and `End If`

#### Scenario: An empty first branch
- **WHEN** `IF a THEN ELSE x = 4` is formatted with `BlockIf`
- **THEN** the output is `If a Then`, `Else`, `    x = 4` and `End If`

#### Scenario: A colon right after THEN or ELSE
- **WHEN** `IF x THEN: x = 4` and `IF x THEN ELSE: x = 3` are formatted with `BlockIf`
- **THEN** the output is `If x Then`, `    x = 4`, `End If`, and `If x Then`, `Else`, `    x = 3`, `End If`,
  with no colon

#### Scenario: A statement before the IF, BlockIf alone
- **WHEN** `x = 1: IF a THEN b = 1` is formatted with `BlockIf` alone
- **THEN** the output is `x = 1: If a Then`, `    b = 1` and `End If`

### Requirement: A jump written as a line number
With `BlockIf` true, a line number that stands alone after `THEN` or `ELSE` SHALL be written as `GOTO` and the
number, on its own line in the block. `IF cond GOTO target` SHALL be written as `IF cond THEN`, `GOTO target`
and `END IF`.

#### Scenario: THEN and a line number
- **WHEN** `IF x THEN 100 ELSE 200` is formatted with `BlockIf`
- **THEN** the output is `If x Then`, `    GoTo 100`, `Else`, `    GoTo 200` and `End If`

#### Scenario: IF and GOTO without THEN
- **WHEN** `IF y GOTO 100` is formatted with `BlockIf`
- **THEN** the output is `If y Then`, `    GoTo 100` and `End If`

### Requirement: The start of a rewritten line
A line number, a label, or a SUB's name and a colon at the start of a line SHALL stay on the first output line,
with the first statement after it, written as without the settings. A built-in statement's name and a colon
(`CLS:`) is a statement: it SHALL get its own line, without the colon. So SHALL a SUB's name and a colon that
`CallParens` writes as a call.

#### Scenario: A label before two statements
- **WHEN** `top: x = 9: b = 9` is formatted with `OneStatementPerLine`
- **THEN** the output is `top: x = 9` and `b = 9`

#### Scenario: A line number before a single-line IF
- **WHEN** `10 IF x THEN 20` is formatted with `BlockIf`
- **THEN** the output is `10 If x Then`, `    GoTo 20` and `End If`

#### Scenario: A SUB's name and a colon
- **WHEN** `DrawBoard: PRINT "Ready": x = 1` is formatted with `OneStatementPerLine`, `DrawBoard` a SUB that no
  jump names
- **THEN** the output is `DrawBoard: Print "Ready"` and `x = 1`

#### Scenario: A built-in statement's name and a colon
- **WHEN** `CLS: LOCATE 1, 1: PRINT "Ready"` is formatted with `OneStatementPerLine`
- **THEN** the output is `Cls`, `Locate 1, 1` and `Print "Ready"`

#### Scenario: A SUB's name and a colon with CallParens
- **WHEN** `Refresh: n = 1` is formatted with `OneStatementPerLine` and `CallParens`, `Refresh` a SUB that no jump
  names
- **THEN** the output is `Refresh()` and `n = 1`, and formatting it again changes nothing

### Requirement: The comment of a rewritten line
When a line that ends in a comment is written as two or more lines, the comment SHALL be written first, on a
line of its own, at the indent of the first output line. Its text SHALL NOT change. A line that the settings
do not change SHALL keep its comment at its end.

#### Scenario: A comment after two statements
- **WHEN** `x = 0: y = 0 ' reset the cursor` is formatted with `OneStatementPerLine`
- **THEN** the output is `' reset the cursor`, `x = 0` and `y = 0`

#### Scenario: A REM comment after a single-line IF
- **WHEN** `IF a THEN x = 1: REM first turn` is formatted with `BlockIf`
- **THEN** the output is `Rem first turn`, `If a Then`, `    x = 1` and `End If`

#### Scenario: One statement keeps its comment
- **WHEN** `x = 0 ' reset` is formatted with both settings
- **THEN** it becomes `x = 0 ' reset`

### Requirement: Lines the rewrites leave alone
The two settings SHALL NOT change a line joined to the next by `_` or a line it joins, a line between
`'$FORMAT:OFF` and `'$FORMAT:ON`, a line of a `$IF` branch that is not taken, a line that holds a metacommand
as a statement or in its comment, or a line where `AutoIndent` or `AutoLayout` is false. Such a line SHALL be
written as without the settings.

#### Scenario: A continued line
- **WHEN** `x = 0: y = _` and `1` are formatted with both settings
- **THEN** both lines are written as read

#### Scenario: Format off
- **WHEN** `x = 0: y = 0` stands between `'$FORMAT:OFF` and `'$FORMAT:ON` and is formatted with both settings
- **THEN** it stays one line

#### Scenario: A metacommand in the comment
- **WHEN** `DIM a(5): x = 1 '$DYNAMIC` is formatted with `OneStatementPerLine`
- **THEN** it stays one line, `Dim a(5): x = 1 '$Dynamic`

#### Scenario: AutoLayout off
- **WHEN** `x = 0:  y = 0` is formatted with `-f:AutoLayout=false -f:OneStatementPerLine=true`
- **THEN** it stays one line with its own spacing

### Requirement: A rewrite setting without effect
When `OneStatementPerLine` or `BlockIf` is true and `AutoIndent` or `AutoLayout` is false, taken after every
source of the settings, `-y` SHALL print one warning that names the rewrite setting and the setting that is
off. It SHALL still write the output file and exit with status 0. `'$FORMAT:OFF` in the file SHALL NOT give a
warning.

#### Scenario: Layout off in the settings file
- **WHEN** `qb64rust.toml` holds `[format]`, `one-statement-per-line = true` and `auto-layout = false`, and
  `p.bas` is formatted
- **THEN** a warning says that `OneStatementPerLine` has no effect while `AutoLayout` is off, the output file
  is written, and the exit status is 0

#### Scenario: Both rewrites, one warning
- **WHEN** `-f:OneStatementPerLine=true -f:BlockIf=true -f:AutoIndent=false` is given
- **THEN** one warning names both rewrite settings and `AutoIndent`

#### Scenario: Format off in the file
- **WHEN** the settings are on and the file holds `'$FORMAT:OFF`
- **THEN** no warning is printed

### Requirement: Rewrites need a program without errors
The two settings SHALL take effect only in a program that is not incomplete ("Names in an incomplete
program"). In an incomplete program every line SHALL be written as without the settings. An include file
formatted as a file of its program, the program without errors, SHALL be rewritten.

#### Scenario: A SUB that is not defined
- **WHEN** a file holds `call missing: x = 1` and is formatted with `OneStatementPerLine`
- **THEN** the output file reads `Call missing: x = 1`

#### Scenario: An include file alone
- **WHEN** `lib.bm` holds `SUB a`, `x = 0: y = 0`, `END SUB` and `qb64rust -y lib.bm -o out.bm` is run with
  `OneStatementPerLine`
- **THEN** the second line is written `x = 0: y = 0`

#### Scenario: An include file inside its program
- **WHEN** `lib/bump.bm` holds `IF TOTAL < 9 THEN TOTAL = TOTAL + 1: PRINT TOTAL` inside a SUB, its program
  `main.bas` has no error, the program's settings file sets `block-if = true`, and
  `qb64rust -y lib/bump.bm --program main.bas -o out.bm` is run
- **THEN** the line becomes a block `IF` with `End If`

### Requirement: A rewritten program is the same program
A program formatted with either setting or both SHALL compile to the same typed tree and the same C++ as the
input, apart from source line numbers and the letter case of names. It SHALL hold the same comments, in the
same order. Formatting the output again with the same settings SHALL give the same text. The number of the line a statement is on changes: `_ERRORLINE` and an error
message that names a line give the new number.

#### Scenario: Same C++
- **WHEN** a corpus program and its text formatted with both settings are each dumped with `--dump cpp`
- **THEN** the two dumps are equal once the line numbers in `#line` and in the event checks are left out

#### Scenario: No comment lost
- **WHEN** a corpus program is formatted with both settings
- **THEN** the texts of its comments, in order, are those of the input

#### Scenario: Idempotent
- **WHEN** a program formatted with both settings is formatted again with both settings
- **THEN** the text does not change

#### Scenario: Nothing left to rewrite
- **WHEN** a program formatted with both settings is read
- **THEN** it has no single-line `IF` and no line with two statements, other than on the lines of "Lines the
  rewrites leave alone" and after a line's label or line number

### Requirement: Layout of an ENUM block
In a file with `ENUM` or `_ENUM` on (spec `compiler/extensions`), the formatter SHALL lay an `ENUM` block out
as it lays out a `TYPE` block: the members indented one level under the `ENUM` line, and `END ENUM` at the
`ENUM` line's level. The words `ENUM`, `END ENUM`, `EACH` and `IN` SHALL follow the keyword settings,
written `Enum`, `End Enum`, `Each` and `In` in CamelCase. A member's `=` SHALL have one blank on each side.

#### Scenario: A block with the defaults
- **WHEN** a file with `$EXTENSIONS:ENUM` holds `enum hue`, `red`, `blue=10`, `end enum` with no
  indentation, and is formatted with no setting
- **THEN** the lines are `Enum hue`, `    red`, `    blue = 10` and `End Enum`

#### Scenario: A loop over the members
- **WHEN** the same file holds `for each c in hue`, `print enumname$(c)` and `next`
- **THEN** the lines are `For Each c In hue`, `    Print EnumName$(c)` and `Next`

#### Scenario: The feature is off
- **WHEN** a file with no `$EXTENSIONS` line holds `enum = 3`
- **THEN** `enum` is written as the variable's name, not as a keyword

### Requirement: Enum names spelled as declared
Each use of an enum's name and of a member SHALL be spelled as its block spells it, in both parts of a
qualified name.

#### Scenario: A use spelled as declared
- **WHEN** the block declares `ENUM Hue` with the member `Red`, and a later line is `c = hue.RED`
- **THEN** the line is written `c = Hue.Red`

### Requirement: Layout of MODULE, EXPORT and IMPORT lines
In a file with `MODULES` or `_MODULES` on (spec `compiler/extensions`), the words `MODULE`, `EXPORT`,
`IMPORT`, `AS` and `FROM` of these statements SHALL follow the keyword settings, written `Module`, `Export`,
`Import`, `As` and `From` in CamelCase. A comma in a list SHALL be followed by one blank. The lines SHALL
stand at the left margin.

#### Scenario: A module's head with the defaults
- **WHEN** a module file holds `module words`, `export tidy,pad` and `import lists as l` with leading blanks,
  and is formatted with no setting
- **THEN** the lines are `Module words`, `Export tidy, pad` and `Import lists As l`, each at the left margin

#### Scenario: Bare names and a file
- **WHEN** a program holds `import tidy , pad from words` and `import words from "lib/words.bas"`
- **THEN** the lines are `Import tidy, pad From words` and `Import words From "lib/words.bas"`

#### Scenario: The feature is off
- **WHEN** a file with no `$EXTENSIONS` line holds `import = 3`
- **THEN** `import` is written as the variable's name, not as a keyword

### Requirement: Module names spelled as declared
A module's name SHALL be spelled as its `MODULE` line spells it, in every `IMPORT` line and before the dot
of every qualified name. An exported name SHALL be spelled as its module declares it, after the dot and in a
bare import. An alias SHALL be spelled as its `IMPORT` line spells it.

#### Scenario: A qualified call
- **WHEN** `words.bas` holds `MODULE Words` and `FUNCTION Tidy$`, and a program holds `import words` and
  `print WORDS.tidy$(a$)`
- **THEN** the program's lines are written `Import Words` and `Print Words.Tidy$(a$)`

### Requirement: Layout of a list or map type
In a file with `COLLECTIONS` on (spec `compiler/extensions`), the words `LIST`, `MAP`, `OF` and `TO` of a
type after `AS` SHALL follow the keyword settings, written `List`, `Map`, `Of` and `To` in CamelCase, with
one blank between the words. Where the words are names, they SHALL be written as names.

#### Scenario: A declaration with the defaults
- **WHEN** a file holds `dim ages as map  of string to long` and is formatted with no setting
- **THEN** the line is `Dim ages As Map Of String To Long`

#### Scenario: A FUNCTION's result
- **WHEN** a file holds `function pair (a as string) returns list of string`
- **THEN** the line is `Function pair (a As String) Returns List Of String`

#### Scenario: A variable named map
- **WHEN** the file also holds `of = 3` and `Dim Map(5) As Integer`
- **THEN** `of` and `Map` are written as the names' declarations spell them, not as keywords

### Requirement: Layout of items and list literals
An item's square brackets SHALL stand with no blank before `[`, after `[` or before `]`. In a list
literal, a comma SHALL be followed by one blank, and no blank SHALL stand after `[` or before `]`.

#### Scenario: An item and a literal
- **WHEN** a file with `COLLECTIONS` on holds `x = grid [ 0 ] [i+1]` and `names = [ "a" ,"b" ]`
- **THEN** the lines are `x = grid[0][i + 1]` and `names = ["a", "b"]`

### Requirement: Operations spelled as the language names them
An operation after a list or map place SHALL be written in the spelling the language reference gives it:
`Add`, `Insert`, `Remove`, `Clear`, `Count`, `Find`, `Has`, `Sort`, `Reverse`, `ToArray`, `FromArray`, `Keys`
and `Values`. The place before the dot SHALL be spelled as its declaration spells it.

#### Scenario: An operation in another case
- **WHEN** `Names` is declared a list, and a file holds `names.ADD "x"` and `n = NAMES.count`
- **THEN** the lines are `Names.Add "x"` and `n = Names.Count`

#### Scenario: A record's member of the same name
- **WHEN** `TYPE Box` has a member `count`, `b` is a `Box`, and a file holds `b.COUNT = 1`
- **THEN** the line is `b.count = 1`: the member's spelling, not the operation's

### Requirement: A call's layout where CALLPARENS is on
In a file where the language extension `CALLPARENS` is on, `-y` SHALL write a SUB call, and an operation of a
list or a map written as a statement, with no blank between the name and the opening parenthesis, and SHALL
keep the parentheses. In a file where it is off, a call SHALL be laid out as before.

#### Scenario: A blank is removed
- **WHEN** a file with `CALLPARENS` on holds `show (3,4)` and `SUB Show` is declared with that spelling
- **THEN** `-y` writes `Show(3, 4)`

#### Scenario: The extension off
- **WHEN** a file with `CALLPARENS` off holds `bump(n)`
- **THEN** `-y` writes `Bump (n)`, as `qb64pe -y` does

### Requirement: Calls rewritten with parentheses
`-y` SHALL take the setting `CallParens`, a boolean read as the other settings are, false by default. With it
true, `-y` SHALL write each SUB call, and each operation statement of a list or a map, in the form `CALLPARENS`
asks for, so that the output, compiled with `CALLPARENS` on, does what the input does. A call with no argument
SHALL get empty parentheses, also where a colon follows it and it reads as a label. An argument that was a copy
because it stood in parentheses SHALL get a second pair, and `-y` SHALL print one line for each such call,
with its file and line.

#### Scenario: A file of old calls
- **WHEN** `p.bas` holds `Show 3, 4`, `Bump n` and `CALL Show(1, 2)`, and is formatted with `-f:CallParens=true`
- **THEN** the output holds `Show(3, 4)`, `Bump(n)` and `Show(1, 2)`

#### Scenario: A copy stays a copy
- **WHEN** `p.bas` holds `Bump (n)` and is formatted with `-f:CallParens=true`
- **THEN** the output holds `Bump((n))`, and `-y` prints a line that names `p.bas` and the call's line

#### Scenario: The output does what the input does
- **WHEN** a program with no `$EXTENSIONS` line is formatted with `-f:CallParens=true`
- **THEN** the C++ of the output, compiled with `CALLPARENS` on, equals the C++ of the input

#### Scenario: A call with no argument
- **WHEN** `p.bas` has `SUB Refresh`, holds `CALL Refresh`, `Refresh` and `Refresh: n = 1`, and is formatted with
  `-f:CallParens=true`
- **THEN** the output holds `Refresh()` twice and `Refresh(): n = 1`

### Requirement: Calls rewritten with CALL
`-y` SHALL take the setting `CallKeyword`, a boolean, false by default. With it and `CallParens` true, each SUB call
SHALL be written with `CALL` and its arguments in parentheses, whichever form it had. An operation of a list or a map
SHALL be written without `CALL`, which it does not take.

#### Scenario: Every call with CALL
- **WHEN** `p.bas` holds `Show 3, 4`, `Refresh` and `names.Add "Ann"`, and is formatted with `-f:CallParens=true
  -f:CallKeyword=true`
- **THEN** the output holds `Call Show(3, 4)`, `Call Refresh()` and `names.Add("Ann")`

#### Scenario: CallKeyword alone
- **WHEN** `p.bas` is formatted with `-f:CallKeyword=true` and `CallParens` is off
- **THEN** the output is as without the setting, and one warning says that `CallKeyword` has no effect while
  `CallParens` is off, with the other rewrite settings that have no effect, if any, after it

### Requirement: What the CallParens rewrite leaves as it is
The rewrite SHALL NOT change a built-in statement, a call on lines joined with `_`, nor any call of a program that
has an error. It SHALL read each call as the file's own setting reads it: in a file where `CALLPARENS` is on, a call
that already has its arguments in one pair of parentheses is in the new form and SHALL be left as it is.

#### Scenario: A project already in the next edition
- **WHEN** a project's edition is `next`, its `p.bas` holds `Show 3, 4`, its `[extensions]` table holds
  `callparens = false` so that the file compiles, and `p.bas` is formatted with `-f:CallParens=true`
- **THEN** the output holds `Show(3, 4)`, and compiles once that key is removed

#### Scenario: A file already rewritten
- **WHEN** a file with `CALLPARENS` on holds `Bump(n)` and `Bump (n)`, and is formatted with
  `-f:CallParens=true`
- **THEN** the output holds `Bump(n)` twice

#### Scenario: A call on two lines
- **WHEN** `p.bas` holds `Show 3, _` and `4`, and is formatted with `-f:CallParens=true`
- **THEN** both lines are written as read

#### Scenario: A built-in statement
- **WHEN** `p.bas` holds `LOCATE 1, 2` and `KILL f$` and is formatted with `-f:CallParens=true`
- **THEN** both lines are written as without the setting

### Requirement: Layout of a TRY block
In a file with `TRYCATCH` or `_TRYCATCH` on (spec `compiler/extensions`), the formatter SHALL indent the statements of
each part of a `TRY` block one level under the `TRY` line, and SHALL write `CATCH`, `FINALLY` and `END TRY` at the `TRY` line's
level.
The words `TRY`, `CATCH`, `FINALLY` and `END TRY` SHALL follow the keyword settings, written `Try`, `Catch`, `Finally`
and `End Try` in CamelCase.
Where `format.oneStatementPerLine` is on, a block written on one line SHALL be cut into its lines.

#### Scenario: A block in a SUB
- **WHEN** a SUB with no indentation holds a `TRY` block with another one in its `TRY` part, and is formatted with no setting
- **THEN** each part stands one level under its `Try`, and each `Catch` and `End Try` stands under its `Try`

#### Scenario: The underscore spelling
- **WHEN** a file with `$EXTENSIONS:_TRYCATCH` holds `_try`, `error 100`, `_catch` and `end _try`
- **THEN** the lines are `_Try`, `    Error 100`, `_Catch` and `End _Try`

#### Scenario: A block on one line
- **WHEN** a line is `try: error 100: catch: print err: end try`, and `format.oneStatementPerLine` is on
- **THEN** it becomes `Try`, `    Error 100`, `Catch`, `    Print Err` and `End Try`

#### Scenario: A FINALLY part
- **WHEN** a file with `$EXTENSIONS:TRYCATCH` holds the lines `try`, `x = 1`, `finally`, `close` and `end try`
- **THEN** they become `Try`, `    x = 1`, `Finally`, `    Close` and `End Try`
