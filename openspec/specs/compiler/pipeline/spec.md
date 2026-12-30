# compiler/pipeline Specification

## Purpose
How the new compiler turns a BASIC source file into an executable: the stages, what each one guarantees, and how
the result is built against the QB64pe runtime (libqb). Language coverage grows change by change; the guarantees
here hold for whatever subset is supported.

## Requirements

### Requirement: Source is bytes
The compiler SHALL read source files as bytes and SHALL NOT require them to be valid UTF-8, except a file whose
encoding is UTF-8 (spec `compiler/source-encoding`). Every position it reports or stores SHALL be a file and a
byte offset; columns in diagnostics SHALL be 1-based byte columns.

#### Scenario: CP437 bytes in a string literal
- **WHEN** a program contains `PRINT "` followed by the bytes 0xC9 0xCD 0xBB and `"`
- **THEN** it compiles, and the executable writes exactly those three bytes followed by the line end

#### Scenario: UTF-8 bytes in a file that declares nothing
- **WHEN** a program with no `'$ENCODING` line and no settings file contains `PRINT "` followed by the bytes
  0xE2 0x94 0x80 and `"`
- **THEN** it compiles, and the executable writes exactly those three bytes followed by the line end

### Requirement: A file saved in a binary form
A source file that starts with the byte 0xFC and holds a zero byte SHALL be taken as a file an old BASIC editor
saved in its binary form, not as text. The compiler SHALL report it with one error at the file's first byte and
SHALL report no other error from the file's bytes. The error SHALL name the form by the file's second byte and say
how to save the file as text: 0x00 is QuickBASIC 4.5's, 0x02 is that of BASIC PDS 7.1's QBX, 0x08 is Visual Basic
for DOS's, and any other byte is "an old BASIC editor's binary format". This holds for the main file and for an
included file, in the compiler and the formatter, and in the language server for a document the editor opens as
`cp437` (an editor that opens it as UTF-8 has already replaced the byte 0xFC). The file's tree SHALL hold the whole file
as one token.

The three numbers are those QB64pe's IDE tells the forms by (`BinaryFormatCheck`, `source\ide\ide_converters.bas`).

#### Scenario: A QuickBASIC 4.5 binary file
- **WHEN** a file whose first bytes are 0xFC 0x00 0x01 0x00 is compiled
- **THEN** the only error is at line 1, column 1: "this file is in QuickBASIC 4.5's binary format, not text: open it
  in QuickBASIC 4.5 and save it with File, Save As, "Text - Readable by Other Programs", or convert it with QB64pe's
  `QB45BIN`", and no executable is produced

#### Scenario: An included binary file
- **WHEN** a program includes such a file with `'$INCLUDE`
- **THEN** the one error names the included file, and the including file's own lines get no error

#### Scenario: Text that starts with 0xFC
- **WHEN** a file starts with 0xFC and holds no zero byte
- **THEN** it is read as text

### Requirement: Lossless syntax tree
The parser SHALL produce one tree per file of a program (the main file and each inclusion of a file), and the
tokens of each tree, printed in order, SHALL reproduce that file byte for byte, including whitespace, comments,
line ends, inactive `$IF` branches and any text it could not parse.

#### Scenario: Round trip of the corpus
- **WHEN** every `.bas` file under `tests/corpus` is parsed
- **THEN** printing each tree gives the file's exact bytes, and no parse panics

#### Scenario: Round trip of an included file
- **WHEN** a program includes `lib.bi` with `'$INCLUDE:'lib.bi'`
- **THEN** printing the main tree gives the main file's bytes, and printing the included tree gives `lib.bi`'s
  bytes

### Requirement: Error recovery
The front end SHALL report at most one error per statement, SHALL continue with the next statement after an
error, and SHALL stop reporting after 100 errors with a final "too many errors" message.

#### Scenario: Two bad statements
- **WHEN** a program has an error in its line 2 and another in its line 5
- **THEN** both are reported, each with its line and column, and nothing else is reported for those lines

#### Scenario: Unsupported construct
- **WHEN** a program uses a statement the compiler does not support yet (for example `FOR`)
- **THEN** it reports "`FOR` is not supported yet" at that statement and produces no executable

### Requirement: Typed tree with explicit conversions
After resolution and type checking, every expression SHALL have a type, every implicit numeric conversion SHALL
be an explicit conversion node, and every operator node SHALL carry the type it is computed in.

#### Scenario: INTEGER plus literal
- **WHEN** the typed tree of `i% + 1` is dumped
- **THEN** the addition is shown computed in 32 bits with both operands converted from INTEGER

### Requirement: ABI-neutral IR
The IR SHALL NOT refer to libqb or `qbx.cpp` symbols, C types, `passed` masks, by-value temporaries, storage
allocation, array descriptors, byte offsets or the event loop. Optional arguments SHALL be represented as present
or absent; procedure arguments as a reference to a place or a by-value copy of a value; variables SHALL carry a
storage class (main module, procedure-static, per-call local, parameter, function result, hidden temporary of a
body); operations that may raise a runtime error SHALL be marked. A place SHALL be a variable, an element of an
array (one index per dimension, already converted to a 64-bit integer; the array a variable or a member array of
a place of a user type), or a member of a place of a user type;
values SHALL be read from places and stored into places. Types SHALL include user types, named by an id of the
program's list of user types. A body SHALL be a flat list of statements; labels SHALL be positions in a body, the
program's own and those the lowering adds, and control SHALL move between them only by jump, conditional jump,
`GOSUB` and `RETURN` operations of that body. The IR SHALL state that errors are pending and handled per
statement: a raising operation records a pending error and yields a placeholder value, the statement goes on (a
store made with that value still happens, by the rule of its place below), only the points the IR names check for
a pending error (each `PRINT` item: a raising item skips the rest of its statement; a procedure's entry: a
procedure entered while an error is pending returns at once; a jump or conditional jump is not taken while an
error is pending, unless the conditional jump is marked as using the placeholder value; a store into an element
of an array variable: its indexes are evaluated first, and while an error is pending after them the value is not
evaluated and the store is skipped), errors are serviced at the boundary of the statement where they were raised, or, when
a conditional jump using the placeholder value leaves that statement, at the boundary of the next statement that
runs; a retry re-runs the statement where the error is serviced, and resuming next continues after it, in the
procedure where it raised. The first error raised in a statement SHALL be the one serviced. A store into a variable
or into a member of a variable SHALL NOT check for a pending error, but in a file where the extension `TRYCATCH` is
on no store of an assignment SHALL be made while an error is pending (spec `language/try-blocks`, "A failing
statement stores nothing"). A statement SHALL name the `CATCH` part that takes its errors, when it stands in a `TRY`
part. A store into a place reached through a member
with an index on the way (a member of an array element, an element of a member array) SHALL evaluate a numeric
value before the indexes and a string value after them (measured, `verification\v24_x313`, `x316`: the old
compiler's string store evaluates its place first), and SHALL be skipped when an index is out of range or when
the indexes raised an error while none was pending before them (`DIVERGENCES-QB64PE.md` D-004). An index out of range
SHALL raise error 9, and a read with it SHALL give the value at position 0 of that dimension.

#### Scenario: Optional argument absent
- **WHEN** `INSTR("hello", "ll")` is lowered
- **THEN** the IR call has three argument slots, the first absent, and the C++ passes a placeholder with a
  `passed` mask of 0

#### Scenario: By-reference and by-value arguments
- **WHEN** `CALL bump(n)` and `bump (n)` are lowered for `SUB bump (x AS LONG)` and a LONG `n`
- **THEN** the first IR call passes a reference to `n` and the second a copy of its value, and only the C++
  output names the temporary that holds the copy

#### Scenario: Error inside a PRINT
- **WHEN** an item of a `PRINT` statement raises a runtime error that is not trapped (end to end: `s12_error_in_print`
  in `tests/corpus/slice`, run with `QB64PE_NOPROMPT=continue` from its `.noprompt` file, so the program goes on)
- **THEN** the remaining items of that statement, and its line end, are not printed, and the next statement's
  output follows on the same line, as with the old compiler

#### Scenario: FOR loop lowered
- **WHEN** `FOR i% = 1 TO n: PRINT i%: NEXT` is lowered
- **THEN** the IR holds the limit and the step in hidden temporaries wider than `i%`, and the loop is statements
  with labels and jumps; no C type, `fornext_` name or `goto` text appears before the C++ output

#### Scenario: Header error follows from the pending-error rule
- **WHEN** the condition of a `WHILE` raises an error and the program resumes next
- **THEN** the conditional jump that leaves the loop is not taken, because an error is pending, so the body runs,
  as with the old compiler

#### Scenario: A store made with a placeholder value
- **WHEN** `x = 5: x = ASC("")` runs and the handler executes `RESUME NEXT`
- **THEN** `x` holds 0, the placeholder value, as with the old compiler (`verification/v17_a_pending`)

#### Scenario: A SUB called with a raising argument
- **WHEN** `show ASC("")` calls `SUB show (v AS SINGLE)` that prints a line, and the handler executes `RESUME NEXT`
- **THEN** the handler runs and the SUB prints nothing, as with the old compiler

#### Scenario: ELSEIF condition raises
- **WHEN** a block `IF` whose `IF` condition is false reaches `ELSEIF CHR$(k) = "a" THEN` with `k = -1`, its `ELSE`
  branch prints `else`, and the handler executes `RESUME NEXT`
- **THEN** the condition is tested with the placeholder value `""` (false), the error is serviced at the `ELSE`
  branch's `PRINT`, which prints nothing, and execution continues after it; with `RESUME` instead (and `k` set to
  65 by the handler), the `PRINT` is re-run and prints `else`

#### Scenario: FOR limits computed with a placeholder value
- **WHEN** `FOR i = 1 TO LEN(CHR$(-1)) + 2` raises an error in its limit and the program resumes next
- **THEN** all three hidden temporaries are stored (the limit from the placeholder value), the jump to the loop
  entry is not taken, and the body runs with `i` unassigned, as with the old compiler

#### Scenario: Places lowered
- **WHEN** `x(i) = 1: p.m = 2: a(i).m = 3: y = x(i) + p.m` is lowered for an array `x`, a user-type variable `p`
  and an array `a` of that type
- **THEN** the IR names an element place, a member place and a member of an element place, each index converted to
  a 64-bit integer, and no descriptor slot, `array_check` or byte offset appears before the C++ output

#### Scenario: Element store with a raising index
- **WHEN** `x(99) = 5` runs for `DIM x(10)` and the handler executes `RESUME NEXT`
- **THEN** error 9 is serviced and no element of `x` changes, as with the old compiler

#### Scenario: Element store with a raising value
- **WHEN** `x(9) = ASC("")` runs with `x(9)` holding 5 and the handler executes `RESUME NEXT`
- **THEN** `x(9)` holds 0, the placeholder value, as with the old compiler

#### Scenario: Member store with a raising value
- **WHEN** `p.m = ASC("")` runs with `p.m` holding 5 and the handler executes `RESUME NEXT`
- **THEN** `p.m` holds 0, the placeholder value, as with the old compiler

#### Scenario: Member of an element with a bad index
- **WHEN** `a(9).m = 5` runs for `DIM a(3) AS t` with `a(0).m` holding 70 and the handler executes `RESUME NEXT`
- **THEN** error 9 is serviced and `a(0).m` still holds 70 (the old compiler writes 5 there: `DIVERGENCES-QB64PE.md` D-004)

#### Scenario: Value before index in a member-of-element store
- **WHEN** `a(9).m = ASC("")` runs for the same array under a handler that prints `ERR`
- **THEN** the handler prints 5 once, the value's error, as with the old compiler, and no element changes

#### Scenario: String value after the indexes
- **WHEN** `z$ = "before": a(setz(1)).s = z$` runs for a `STRING` member `s`, where FUNCTION `setz` stores
  `"after"` into the shared `z$` and returns its argument
- **THEN** `a(1).s` holds `after`, as with the old compiler; the same for `z$ + "!"` (`after!`), for a
  `STRING * n` member and for an element of a member array (`verification\v24_x316`)

#### Scenario: Element of a member array with a bad index
- **WHEN** `t.v(9) = 5` runs for a member `v(0 TO 3) AS LONG` with `t.v(0)` holding 100, and `a(1).v(9) = 6` for
  an array `a` of the type, and the handler executes `RESUME NEXT`
- **THEN** error 9 is serviced each time and no element changes (the old compiler writes `t.v(0)` and
  `a(1).v(0)`: `DIVERGENCES-QB64PE.md` D-004)

### Requirement: C++ output and build
The C++ emitter SHALL write every fragment that `qbx.cpp` includes into a build folder of the program's own: beside
the executable, or in the git-ignored `build` folder of this repo's copy of libqb (requirement "Where the
build folder is"), and never in the QB64pe reference clone. The driver SHALL build the executable with the copy's
`Makefile`, `qbx.cpp` and libqb sources and the clone's toolchain, compiling generated code with `-fwrapv`. The
driver's flags (`-fwrapv`, `-O2` for `OptimizeCppProgram`, `-g` for a debug build, and with it
`-fno-global-isel` on macOS, so that each instruction has its line) SHALL reach the program's own
objects only; libqb's objects SHALL be built with none of them, whatever build makes them. The executable SHALL be
stripped of its symbols unless the build is a debug build or `StripDebugSymbols=false` was given, as `qb64pe`
strips. The libqb objects and archives a build needs SHALL be written into a folder of the copy's git-ignored
`build` folder, one folder for each way of building them: the target platform, the driver's flags for libqb's
objects, and the toolchain. A build SHALL write nothing under the copy's `internal` folder, and nothing into the
clone. Objects built by another toolchain or with other flags of the driver SHALL be in another folder, and SHALL
stay there for a build that uses that toolchain and those flags again. A build SHALL NOT change any tracked file
of the reference clone or of the copy.

#### Scenario: Reference clone unchanged
- **WHEN** a slice program is built
- **THEN** `git status --porcelain` in the reference clone prints the same as before the build

#### Scenario: The copy unchanged
- **WHEN** a slice program is built for the first time after the copy is checked out, so that libqb's objects
  are built
- **THEN** `git status --porcelain libqb` in this repo prints nothing

#### Scenario: Nothing written among the sources
- **WHEN** a copy with no objects builds a console program and a window program
- **THEN** every file the builds wrote in the copy is under its `build` folder, and its `internal` folder holds the
  same files as before

#### Scenario: Same output as the old compiler
- **WHEN** a program in `tests/corpus/slice.list` is compiled by `qb64rust` and run by the corpus runner
- **THEN** its output equals the `.output` recorded from `qb64pe.exe`

#### Scenario: An optimised build first
- **WHEN** the copy has no libqb objects and a program with `OptimizeCppProgram` is built first
- **THEN** `qbx.cpp` is compiled with `-O2 -fwrapv` and libqb's sources without either

#### Scenario: A debug build first
- **WHEN** the copy has no libqb objects and a program is built with `--debug` first
- **THEN** `qbx.cpp` is compiled with `-g -fwrapv` (on macOS `-g -fno-global-isel -fwrapv`) and libqb's sources
  with none of these flags, and a later plain build
  reuses those objects

#### Scenario: Other flags and back
- **WHEN** a program is built, then built with `--libqb-coverage`, then built again as the first time
- **THEN** the second build builds libqb's objects in a folder of their own, and the third build compiles none of
  libqb's sources

#### Scenario: A changed header of libqb
- **WHEN** a header of the copy changes after its objects were built, and a program is built
- **THEN** each object the program links that reads the header, directly or through another file, is built again,
  and no other object is

#### Scenario: Objects of an earlier build
- **WHEN** the copy holds libqb objects built by another toolchain, and a program is built
- **THEN** libqb's objects are built in another folder, and the other toolchain's folder is left as it was

#### Scenario: Objects left among the sources by an earlier version
- **WHEN** the copy's `internal/c` holds `.o`, `.a` or `.tmp` files that an earlier version of the compiler built
  there, and a program is built
- **THEN** those files are removed, the copy's sources stay, and the program's objects are in the `build` folder

#### Scenario: A folder not used for a long time
- **WHEN** a build makes a new folder of objects, and another folder was last used by a build more than 30 days
  before and no build is using it
- **THEN** the other folder is removed

### Requirement: A program in any folder
A program SHALL build whatever characters the path of its folder or of its output folder holds. The finished files
SHALL be the same and in the same place whatever those characters are, also when libqb's copy is on another drive.
This holds while the paths of libqb's copy, of the C++ toolchain and of the library files of `DECLARE LIBRARY` hold
no `$`, no `&` and no letter outside the Windows code page. On Windows a finished file SHALL have the permissions a
new file in its folder has.

#### Scenario: A space in the folder
- **WHEN** `qb64rust -x p.bas` runs on a console program in a folder named `my game`
- **THEN** `my game` holds `p.exe`, which prints the program's output, and no build folder is left

#### Scenario: Characters make and the shell read
- **WHEN** a program is built in a folder whose name holds `$`, `'`, `&`, `;`, `%` or a letter outside the Windows
  code page
- **THEN** the program builds and runs

#### Scenario: Another drive
- **WHEN** a program in a folder named `my game` is on another drive than libqb's copy
- **THEN** the finished executable is in `my game`, and no build folder is left

#### Scenario: The permissions of the folder
- **WHEN** a program is built on Windows in a folder named `my game` whose permissions differ from those of libqb's
  copy
- **THEN** `p.exe` has the permissions of a new file in `my game`

### Requirement: Where the build folder is
The build folder SHALL be beside the executable when its path there holds only ASCII letters and digits, `.`, `_`,
`-`, `~`, `+`, `@`, path separators and, on Windows, `:`, and otherwise inside the `build` folder of libqb's copy.
`-z` SHALL write its files beside the executable in every case.

#### Scenario: An ordinary folder
- **WHEN** a program in a folder of letters and digits is built with `--keep-build`
- **THEN** its build folder is beside the executable, as before

#### Scenario: -z in a folder with a space
- **WHEN** `qb64rust -z p.bas` runs in a folder named `my game`
- **THEN** the C++ files are in a build folder in `my game`, and its path is printed

#### Scenario: A libqb that cannot be written to
- **WHEN** libqb's copy cannot be written to and a program in a folder named `my game` is built
- **THEN** the build fails with a message that names the folder it could not write and says why it needs it

### Requirement: A build folder that is kept
A build folder inside libqb's copy SHALL be removed after a build that worked, unless `--keep-build` was given. When
it is kept, for that option or because the C++ build failed, the driver SHALL print its path (for the option, not
with `-q`). A kept one SHALL be removed once no build has used it for more than 30 days, and by `-p`.

#### Scenario: A failed C++ build
- **WHEN** a program in a folder named `my game` includes a header with a C++ error
- **THEN** the message names the build folder that was kept, that folder exists, and no executable is left

#### Scenario: An old one
- **WHEN** a build folder inside libqb's copy was last used 31 days ago, and another program in a folder named
  `my game` is built
- **THEN** the old folder is removed

### Requirement: libqb is this project's code, derived from QB64pe
This repo SHALL hold the runtime libqb under `libqb\`: a `Makefile`, `internal\c` (without the toolchain),
`licenses` and `COPYING.txt`, derived from QB64pe at commit `16f629784e`. Its files SHALL be edited in
place. `libqb\SOURCE.md` SHALL name that commit and QB64pe's MIT license. The functions and data that the
generated C++ and `qbx.cpp` use SHALL keep their names and signatures unless the compiler changes with them.

#### Scenario: A change to libqb
- **WHEN** a file under `libqb\` is edited and the build and suites pass
- **THEN** no tool reports the file as differing from QB64pe

#### Scenario: Where libqb came from
- **WHEN** `libqb\SOURCE.md` is read
- **THEN** it names QB64pe's commit `16f629784e` and QB64pe's MIT license (`COPYING.txt`)

### Requirement: Symbol table
`sema` SHALL record every variable (including parameters and function results), procedure and label as a symbol
with its kind, its type where it has one, the span of its definition and the spans of all its references, and
SHALL answer which symbol, if any, a byte position in a file refers to. The definition of an implicit variable is
its first use. A statement that has an error MAY contribute no symbols.

#### Scenario: Definition and references of a variable
- **WHEN** a program has `DIM n AS LONG`, then `n = 1` and `PRINT n&`
- **THEN** one symbol `n` of type LONG has the name in the `DIM` as its definition and the two later names as
  references, and a position inside any of the three names gives that symbol

#### Scenario: Same name, different symbols
- **WHEN** the main module uses `x` and a SUB uses its own implicit `x`
- **THEN** the two are different symbols, and a position in the SUB's `x` gives the SUB's symbol

#### Scenario: Call before definition
- **WHEN** `PRINT twice&(n)` comes before `FUNCTION twice& (a AS LONG)`
- **THEN** the name in the call is a reference of the procedure symbol whose definition is the name in the header

### Requirement: Unsupported constructs are marked
Every diagnostic SHALL say whether it reports an error in the program or a construct the compiler does not handle
yet. A diagnostic about a construct not handled yet SHALL be marked "not supported yet"; it SHALL NOT be used for
an error the old compiler also reports.

#### Scenario: Statement not handled yet
- **WHEN** a program uses `FOR`
- **THEN** the diagnostic at `FOR` is marked "not supported yet"

#### Scenario: Real error
- **WHEN** a program calls a SUB with the wrong number of arguments
- **THEN** the diagnostic is not marked

#### Scenario: Syntax the parser does not know
- **WHEN** the parser cannot read a statement because it uses syntax not handled yet (an operator such as `MOD`
  inside an otherwise supported statement)
- **THEN** the diagnostic is marked "not supported yet", not reported as a syntax error

### Requirement: The whole language parses
Every statement and expression form the old compiler accepts SHALL parse into a node of its own kind, without a
parser diagnostic. A construct that the later stages do not compile yet SHALL be reported "not supported yet" by
`sema` at that node, not by the parser.

A `_` at the end of a line SHALL be a line continuation also when it touches the word before it, as the old
compiler removes one `_` from the end of the laid-out line (`qb64pe.bas` 25505–25514): `or_` is `OR` and a
continuation, `a_b_` the name `a_b` and a continuation (measured, `verification\v70_b1`–`b4`). `< =`, `> =` and
`< >` with spaces or tabs between the two characters SHALL each be one operator, `<=`, `>=` and `<>` (measured,
`v70_d1`–`d3`; DRAW's `GUI\LAYERS.BM`).

#### Scenario: A continuation against a keyword
- **WHEN** a program has `x = 0 or_` on one line and `1` on the next, then `PRINT x`
- **THEN** it prints ` 1`, as the old compiler's program does (`verification\v70_b1`)

#### Scenario: Statement not compiled yet
- **WHEN** a program contains `DO: PRINT VARSEG(bb(1)): LOOP UNTIL a > 0`, with `bb` an array of `_BIT` (`VARSEG`
  of an element of a `_BIT` array, not measured; the example was `FOR` over an element of a member array until
  `m4-left-marked` built it)
- **THEN** the tree has a `DoBlock` holding the `PRINT` statement, and the only diagnostic is one "not supported
  yet" error at the `VARSEG`

#### Scenario: Built-in statement read by its template
- **WHEN** a program contains `LINE (0, 0)-(9, 9), , BF`
- **THEN** it parses into one `BuiltinStmt` with `BF` as a word, not as a variable

#### Scenario: Member access after an index
- **WHEN** a program contains `PRINT a(1).b`
- **THEN** it parses without a diagnostic, and the item is a member access on `a(1)`

### Requirement: Block structure
Block statements (`IF`, `FOR`, `DO`, `WHILE`, `SELECT CASE`, `TYPE`, `DECLARE LIBRARY`, `DEF FN`, `SUB`,
`FUNCTION`) SHALL be nodes holding their body. A missing closer SHALL be one error at the block's header; a closer
without its block SHALL be one error at the closer; parsing SHALL continue after either.

#### Scenario: Missing END IF
- **WHEN** a program opens `IF a THEN` on line 2 and never closes it
- **THEN** one error is reported at line 2, and statements after it are still parsed

#### Scenario: One NEXT closes two loops
- **WHEN** a program has `FOR i = 1 TO 2`, then `FOR j = 1 TO 2`, then `NEXT j, i`
- **THEN** both loops are closed and no error is reported

### Requirement: Comment metacommands are never ignored
A comment whose first non-blank character after `'` or `REM` is `$` SHALL be examined for `$INCLUDE`, `$STATIC`
and `$DYNAMIC` by the old compiler's rule. Each one found SHALL either take effect or be reported "not supported
yet"; it SHALL NOT be treated as a plain comment.

#### Scenario: Comment include
- **WHEN** a program contains `'$INCLUDE: 'lib.bm'`
- **THEN** `lib.bm` is included after that line

#### Scenario: Not a metacommand
- **WHEN** a program contains `'$Format:Off`
- **THEN** it is an ordinary comment

### Requirement: Preprocessor
`$IF`, `$ELSEIF`, `$ELSE`, `$END IF` and `$LET` SHALL be evaluated in file order across included files, for the
64-bit platform the program is compiled on: `WIN` and `WINDOWS` SHALL be -1 on Windows and 0 on Linux, and `LINUX`
SHALL be -1 on Linux and 0 on Windows, as the old compiler sets them from its own platform. Code in an inactive
branch SHALL be kept in the tree but not parsed or checked; an active `$ERROR` SHALL be an error.

#### Scenario: Inactive branch
- **WHEN** a program contains `$IF LINUX THEN`, a line that is not valid BASIC, and `$END IF`, and is compiled on
  Windows
- **THEN** no error is reported for that line

#### Scenario: The platform's branch
- **WHEN** a program compiled on Linux contains `$IF WIN THEN`, a `DECLARE LIBRARY` of a header that is there,
  `$ELSE`, a `DECLARE LIBRARY "nowhere"`, and `$END IF`
- **THEN** the compile fails with "LIBRARY not found" at the `$ELSE` branch's block, as with the old compiler on
  Linux (`verification\v37_i_places`)

#### Scenario: Block header in a $IF branch, closer outside
- **WHEN** a program contains `$IF WIN THEN`, `IF x THEN`, `$END IF`, a statement and `END IF`
- **THEN** the compile fails with an error at the `$END IF` (the old compiler rejects it too, reporting the
  `END IF`)

#### Scenario: SUB inside a $IF branch
- **WHEN** a program contains `$IF WIN THEN`, a whole `SUB` … `END SUB`, and `$END IF`
- **THEN** no error is reported for the nesting

#### Scenario: Guarded self-include
- **WHEN** `a.bi` contains `$IF DONE = UNDEFINED THEN`, `$LET DONE = 1`, `'$INCLUDE:'a.bi'` and `$END IF`, and the
  main file includes `a.bi`
- **THEN** no error is reported, and `a.bi` is parsed twice, the second time with the branch inactive

#### Scenario: $LET in an included file
- **WHEN** `lib.bi` contains `$LET FAST = 1` and the main file, after including it, contains `$IF FAST = 1 THEN`
- **THEN** the branch is active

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

### Requirement: No follow-on errors after an unsupported declaration
After the first declaration reported "not supported yet", in file order, only "not supported yet" errors SHALL be
reported by the check of the rest of the program; syntax errors SHALL still be reported. Names the old compiler
knows but the new one does not yet (such as the constants of the auto-included files) SHALL be reported "not
supported yet", not as reserved names.

#### Scenario: Unsupported declaration
- **WHEN** a program has the block `TYPE cos … END TYPE` (a `TYPE` named like a built-in function), and after it
  `PRINT 1`
- **THEN** the only error is the "not supported yet" error at the `TYPE` block

#### Scenario: Real error after an unsupported declaration
- **WHEN** a program has the block `TYPE cos … END TYPE` and, later, a statement that stores a string in a number
  variable
- **THEN** the only error is the "not supported yet" error at the `TYPE` block, and the compile fails

#### Scenario: Real error before an unsupported declaration
- **WHEN** a program has a statement that stores a string in a number variable and, later, the block `TYPE cos …
  END TYPE`
- **THEN** both errors are reported

#### Scenario: Auto-included constant
- **WHEN** a program contains `PRINT _TRUE`
- **THEN** the error at `_TRUE` is marked "not supported yet"

### Requirement: Built-in statements in the IR
The IR SHALL represent a built-in statement by the built-in's identity, never by a libqb name: one slot per
argument in table order, each a value, a place or absent, and the words chosen where the statement's form offers a
choice. File output and input, `READ` and console input SHALL be operations of their own that list their items or
targets in order. Each SHALL be marked as possibly raising, and the IR SHALL state where each checks for a pending
error (file output and input before each item or target, `READ` nowhere, as measured) so that the emitter decides
none of it.

#### Scenario: A statement call lowered
- **WHEN** `OPEN f$ FOR OUTPUT AS #1` is lowered
- **THEN** the IR names the built-in `OPEN` with the name value, the chosen mode word, the file number value and
  the absent slots, and no `sub_open`, mode number or `passed` mask appears before the C++ output

#### Scenario: A place argument
- **WHEN** `SWAP x(i), y` is lowered
- **THEN** the IR names two places, and no temporary or address-of appears before the C++ output

#### Scenario: Items checked one by one
- **WHEN** `PRINT #1, "a"; CHR$(-1); "b"` is lowered
- **THEN** the IR lists three items for file 1 under the rule that a raising item skips the rest of the statement,
  as for `PRINT`

### Requirement: Program data in the IR
The IR SHALL hold the program's `DATA` items as one ordered list of byte strings, each marked quoted or not, with
the position in that list of each label that a `RESTORE` names. `READ` SHALL name its target places and `RESTORE`
a position, with the label that gave it; the encoding of the list in the executable SHALL be the emitter's.

#### Scenario: Data lowered
- **WHEN** a program with `DATA 1,"two"` and, after the label `lab:`, `DATA 3` and `RESTORE lab` is lowered
- **THEN** the IR's data list has three items, the second quoted, the restore names position 2 and the label
  `LAB`, and no `data_offset` name or separator byte appears before the C++ output

### Requirement: Array storage in the IR
An array of the IR SHALL be static (its bounds are constants, it exists for the whole program) or dynamic (it has
a number of dimensions and no bounds). A dynamic array that lives for the program MAY carry constant bounds it is
allocated with when the program starts (`STATIC a(3)` in a procedure); no operation allocates it then, and the IR
SHALL NOT say where that allocation stands in the output. The IR SHALL have operations that allocate a dynamic
array with bounds given as values (stating whether an allocated array is an error, is replaced, is replaced
keeping its elements by flat position, or is replaced keeping its elements by their indexes), that clear a static
array, that release a dynamic one, that erase an
array parameter, which is either kind when the program runs, and that copy the elements of one array into
another of the same element type and number of dimensions (each an array variable or a member array; the
checks of bounds and the copy by kind follow from the types and SHALL NOT appear as other operations). The allocation SHALL be allowed to name a static array or a
parameter (it then raises an error when it runs). An array SHALL carry a storage class
as a scalar does, and an array parameter SHALL be a reference to the caller's array. The IR SHALL NOT state when a
per-call array is released, nor name a descriptor, an allocation function or a size in bytes.

#### Scenario: DIM with a variable bound
- **WHEN** `n = 4: DIM d(n) AS LONG` is lowered
- **THEN** the IR holds a dynamic array `d` of one dimension and an allocation with the bounds 0 and `n` converted
  to a 64-bit integer, marked as raising, and no descriptor slot or `calloc` appears before the C++ output

#### Scenario: REDIM _PRESERVE
- **WHEN** `REDIM _PRESERVE d(9) AS LONG` is lowered
- **THEN** the IR holds the same operation marked as keeping the elements

#### Scenario: REDIM _RETAIN
- **WHEN** `REDIM _RETAIN d(2 TO 9) AS LONG` is lowered
- **THEN** the IR holds the same operation marked as keeping the elements by their indexes, and no loop over the
  dimensions or old descriptor appears before the C++ output

#### Scenario: Static array
- **WHEN** `DIM s(5) AS LONG` is lowered in the main module without `$DYNAMIC`
- **THEN** the IR holds a static array with the bounds 0 and 5 and no operation at the `DIM` line

#### Scenario: STATIC array of a procedure
- **WHEN** a SUB with `STATIC c(3) AS LONG` is lowered
- **THEN** the IR holds a dynamic array `c` of one dimension with static storage, allocated at the start with the
  bounds 0 and 3, and no operation at the `STATIC` line

#### Scenario: Local array
- **WHEN** a SUB with `DIM t(5) AS LONG` is lowered
- **THEN** the IR holds a local dynamic array `t` and an allocation at the `DIM` line, and nothing that releases it

#### Scenario: Array argument
- **WHEN** `fill x()` is lowered for `SUB fill (a() AS LONG)`
- **THEN** the argument is a reference to the array `x`, and inside the SUB `a(1)` is an element of the parameter

#### Scenario: Whole-array assignment
- **WHEN** `d() = s()` and `t.v() = a()` are lowered
- **THEN** the IR holds one copy from `s` to `d`, marked as raising, and one from `a` to member `v` of `t`, and no
  loop over the elements, descriptor or bounds check appears before the C++ output

### Requirement: Member arrays in the IR
An element place SHALL name its array as an array variable or as an array member of a place of a user type, so
that `x(0).n(1).q(2)` is one place built from elements and members. The bounds of a member array SHALL be part of
the user type in the program's list of types, with whether it is a dynamic member array. A whole user-type store
SHALL be one operation from a place to a place of the same type. The operation that clears an array SHALL be
allowed to name a member array, and then finds the place it is part of once and is not guarded (an index outside
its bounds on the way raises error 9 and the member array of the element at position 0 is cleared, as in the old
compiler); no operation SHALL allocate or release a member array that is not dynamic. A dynamic member array
SHALL be allocated and released by the operations that allocate and release a dynamic array, naming it as a
member array, with the same modes and the same order of evaluation and errors. A bound of a member array and a
whole member array as an array argument SHALL name it the same way; the bound SHALL NOT evaluate the indexes on
the way to a member array that is not dynamic. Byte offsets, the layout of a member array, how a `STRING` member
or a dynamic member array is held, and the setting up, release and copy of the dynamic member arrays an owner
value holds SHALL NOT appear in the IR: they follow from the type.

#### Scenario: Chain of members and elements
- **WHEN** `x(0).n(1).q(2) = 77` is lowered
- **THEN** the IR shows one store whose place is element 2 of member `q` of element 1 of member `n` of element 0
  of `x`, each index converted to a 64-bit integer, and no offset arithmetic

#### Scenario: Whole value
- **WHEN** `q = p` is lowered for two variables of one user type
- **THEN** the IR holds one whole-value store from `p` to `q`

#### Scenario: REDIM and ERASE of a member array
- **WHEN** `REDIM a(i).v(0 TO 3)` and `ERASE t.v` are lowered for a member `v(0 TO 3) AS LONG`
- **THEN** the IR holds a clear of member `v` of element `i` of `a`, marked as raising, and a clear of member `v`
  of `t`, not marked; `REDIM _PRESERVE a(i).v(0 TO 3)` gives no operation

#### Scenario: REDIM and ERASE of a dynamic member array
- **WHEN** `REDIM _RETAIN a(i).v(2 TO 5) AS LONG` and `ERASE t.v` are lowered for a member `v(1) _DYNAMIC AS LONG`
- **THEN** the IR holds an allocation of member `v` of element `i` of `a` with bounds 2 and 5 and the mode
  `Retain`, and a release of member `v` of `t`

#### Scenario: Copy of an owner value
- **WHEN** `q = p` is lowered for two variables of a type with a dynamic member array
- **THEN** the IR holds one whole-value store from `p` to `q`, as for any user type

### Requirement: $STATIC and $DYNAMIC take effect
`$DYNAMIC` and `$STATIC` in a metacommand comment SHALL decide, for the declarations that follow by the old
compiler's rule for where the metacommand starts to apply, whether a `DIM` with constant bounds makes a static or
a dynamic array. They SHALL NOT be reported "not supported yet".

#### Scenario: Dynamic, then static again
- **WHEN** `'$DYNAMIC`, `DIM a(5)`, `'$STATIC`, `DIM b(5)` stand on four lines of the main module
- **THEN** `a` is a dynamic array and `b` a static one

#### Scenario: Not a metacommand
- **WHEN** `' note $DYNAMIC` stands above `DIM a(5)`
- **THEN** `a` is a static array

### Requirement: Precompiler flags
A `$IF` or `$ELSEIF` condition that names `_CONSOLE_`, `_EXPLICIT_`, `_EXPLICITARRAY_`, `_ASSERTS_`, `_DEBUG_` or
`_SOCKETS_` SHALL be evaluated with the value the old compiler gives the flag from the whole program, the same on
every line of the code that is compiled. The values SHALL be settled as the old compiler settles them, by
compiling again until they no longer change. Where the old compiler's own passes disagree about the flag's value
on that line, the `$IF` SHALL be compiled as the old compiler's recorded programs show: none of its branches is
compiled, and a `CONST` in the branch the flag's value on that line chooses makes its name "Name already in use" at
the first use below; a `CONST` in another branch, and any other statement, has no effect (measured,
`verification\v26_x27`, `x34`, `v57_g01`–`g11`). `$ASSERTS` and `$ASSERTS:CONSOLE` both give `_ASSERTS_` 1, so
a `$IF` between them is no such line (`v57_g08`).

#### Scenario: Above the line that sets it
- **WHEN** a program tests `$IF _CONSOLE_ = 1 THEN` on a line above its `$CONSOLE`
- **THEN** the branch is taken

#### Scenario: $CONSOLE:ONLY alone
- **WHEN** a program with `$CONSOLE:ONLY` and no `$CONSOLE` tests `_CONSOLE_`
- **THEN** its value is 2

#### Scenario: $CONSOLE:ONLY, then $CONSOLE
- **WHEN** a program has `$CONSOLE:ONLY` and below it `$CONSOLE`
- **THEN** `_CONSOLE_` is 1

#### Scenario: OPTION _EXPLICIT
- **WHEN** a program has `OPTION _EXPLICIT` on its last line and `$IF _EXPLICIT_ THEN` and `$IF _EXPLICITARRAY_
  THEN` above it
- **THEN** both branches are taken

#### Scenario: OPTION _EXPLICITARRAY
- **WHEN** a program has `OPTION _EXPLICITARRAY` on its last line and tests both flags above it
- **THEN** the `_EXPLICITARRAY_` branch is taken and the `_EXPLICIT_` branch is not

#### Scenario: Between two lines that set the flag differently
- **WHEN** a program has `$CONSOLE:ONLY`, then `$IF _CONSOLE_ = 2 THEN` with a `PRINT` in each of its three
  branches, then `$CONSOLE`
- **THEN** the program compiles and prints nothing from the branches, as the old compiler's
  (`verification\v26_x27`)

#### Scenario: A CONST between two lines that set the flag differently
- **WHEN** the branches of that `$IF` each define `CONST k`, and a line below prints `k`
- **THEN** the compile fails with an error at the use of `k`, with the old compiler's "Name already in use" as
  its note (`verification\v26_x34`)

#### Scenario: A CONST only in a branch the flag does not choose there
- **WHEN** only the `$ELSEIF _CONSOLE_ = 1` branch of that `$IF` defines `CONST k = 1`, and a line below prints `k`
- **THEN** the program compiles and prints `k = 0`: `k` is a variable (`verification\v57_g05`)

#### Scenario: A DIM in each branch
- **WHEN** the branches of that `$IF` each declare `v` with `DIM` as another type, and a line below sets `v = 5` and
  prints it
- **THEN** the program compiles and prints ` 5 ` (`verification\v57_g01`)

#### Scenario: A jump to a label between two lines that set the flag differently
- **WHEN** the branches of that `$IF` each hold the label `here:` or the line number `10`, and a `GOTO here`,
  `GOTO 10` or, in a SUB, `GOSUB here` names it
- **THEN** the compile fails with an error at the jump, with "Label 'here' not defined" as its note; with no jump
  the program compiles (`verification\v57_j01`–`j04`)

#### Scenario: A block that crosses the $END IF
- **WHEN** a `DO` is opened in a `$IF`'s branches and closed by a `LOOP` after its `$END IF`, whether or not the
  old compiler's passes disagree there
- **THEN** the compile fails, as the old compiler's "PROGRAM FLOW ERROR!", and an error in a later line is still
  reported (`verification\v57_j05`, `j06`)

#### Scenario: Nothing sets a flag
- **WHEN** a program with none of these features tests `$IF _CONSOLE_ THEN`, `$IF _ASSERTS_ THEN`, `$IF _DEBUG_
  THEN` and `$IF _SOCKETS_ THEN`
- **THEN** none of the branches is taken

#### Scenario: A metacommand inside the branch it changes
- **WHEN** a program's only `$CONSOLE` stands inside `$IF _CONSOLE_ = 0 THEN` … `$END IF`
- **THEN** the program has a console and `_CONSOLE_` is 1 everywhere else in it, as with the old compiler

#### Scenario: $CONSOLE:ONLY inside the branch it changes
- **WHEN** a program's only `$CONSOLE:ONLY` stands inside `$IF _CONSOLE_ = 0 THEN` … `$END IF`
- **THEN** `_CONSOLE_` is 2, and the program has a console and a window (the line that would make it one without
  a window is not compiled), as with the old compiler

#### Scenario: OPTION _EXPLICIT inside the branch it changes
- **WHEN** a program's only `OPTION _EXPLICIT` stands inside `$IF _EXPLICIT_ = 0 THEN` … `$END IF`, and a line
  below uses a variable that is not declared
- **THEN** `_EXPLICIT_` is 1 and that use is the error of a variable that is not declared, as with the old
  compiler (the option is in force by its flag, though its line is not compiled in the last round)

#### Scenario: Three rounds
- **WHEN** a program's only `$CONSOLE` stands inside `$IF _EXPLICIT_ THEN` … `$END IF` and its only `OPTION
  _EXPLICIT` on the last line
- **THEN** the program has a console, and `_CONSOLE_` and `_EXPLICIT_` are 1 on every line

#### Scenario: A setting inside a branch a line above has switched off
- **WHEN** a program has `$CONSOLE` on its first line and below it `OPTION _EXPLICIT` inside `$IF _CONSOLE_ = 0
  THEN` … `$END IF`
- **THEN** `_EXPLICIT_` is 0: the branch is not taken in any round, as with the old compiler

### Requirement: Program settings in the IR
The IR SHALL say of a program, in terms that name no libqb symbol and no make flag: whether it has a console,
whether it has a window, whether the window is hidden at the start, which optional parts of the runtime its
built-ins need, and whether its executable carries an icon. The IR dump SHALL show them, and SHALL NOT show
the folder the icon's file is in.

#### Scenario: Console and hidden window
- **WHEN** a program with `$CONSOLE` and `$SCREENHIDE` is lowered
- **THEN** the IR says it has a console and a window that starts hidden

#### Scenario: Console only
- **WHEN** a program with `$CONSOLE:ONLY` is lowered
- **THEN** the IR says it has a console and no window

#### Scenario: Sound
- **WHEN** a program with `SOUND 440, 1` is lowered
- **THEN** the IR says it needs the audio part of the runtime, and a program with only `BEEP` does not

#### Scenario: An icon
- **WHEN** a program with `$EXEICON:'./game.ico'` is lowered
- **THEN** the IR says its executable carries an icon and that it needs the icon part of the runtime

### Requirement: The build follows the program
The emitter and the driver SHALL give a program the start-up settings and the make flags the old compiler gives
it: a console, a console without a window, a window hidden at the start, each optional part of the runtime
one of its built-ins needs, the icon `$EXEICON` names as a resource of the executable, and the library files its
`DECLARE LIBRARY` blocks name on the link command. Two builds that differ in any of them, or in the bytes of the
icon, of a library file or of a header a block names, SHALL NOT share a cached executable.

#### Scenario: A program with a console and a window
- **WHEN** a program with `$CONSOLE`, `$SCREENHIDE` and `_DEST _CONSOLE` is built and run
- **THEN** it links against the runtime with the window, shows no window, and its output equals the old
  compiler's

#### Scenario: A built-in that needs a part of the runtime
- **WHEN** a program names `_ICON`
- **THEN** it is built with the make flag the old compiler passes for the icon dependency

#### Scenario: Reference clone unchanged
- **WHEN** a program with `$CONSOLE` is built for the first time
- **THEN** `git status --porcelain` in the reference clone prints the same as before the build

#### Scenario: A program with sound
- **WHEN** a program names `SOUND`, `PLAY` or another built-in of the audio part (`_SNDOPEN`, `_SNDRAW`, `_MIDISOUNDBANK`, `_WAVE`, `_MEMSOUND`, …)
- **THEN** it is built with the make flag the old compiler passes for the audio dependency, and a program
  without them is built without it

#### Scenario: Parts the old compiler links into every program
- **WHEN** a program has a `PRINT USING` (or `PRINT #` or `LPRINT` with `USING`), a `CALL ABSOLUTE`, a `DRAW`,
  a graphics `GET` or `PUT`, a `_PUTIMAGE`, or one of `_RGB`, `_RGBA`, `_ALPHA`, `_RED`, `_GREEN` and `_BLUE`
- **THEN** it is built with `DEP_PRINT_USING=y`, `DEP_CALL_ABSOLUTE=y`, `DEP_DRAW=y`, `DEP_GRAPHICS_GET_PUT=y`,
  `DEP_PUTIMAGE=y` or `DEP_COLORS=y`, after the old compiler's flags, and links `print-using.o`, the x86
  emulator's `x86-emulator.o`, `draw.o`, `graphics-get-put.o`, `putimage.o` or `colors.o`; a program without
  them links none of them,
  so a change to one of these objects leaves its pass key as it was. File `GET` and `PUT` (`GET #`, `PUT #`)
  need none of them. A program that uses the printer links `putimage.o` too, since `_PRINTIMAGE` calls it

#### Scenario: More parts the old compiler links into every program
- **WHEN** a program has a `_MAPTRIANGLE`, a `_DEPTHBUFFER` or an HSB color function (`_HSB32`, `_HSBA32`,
  `_HUE32`, `_SATURATION32`, `_BRIGHTNESS32`); an `_ARRAYCOPY`; a conversion between a number and its bytes
  (`MKI$`, `MKL$`, `MKS$`, `MKD$`, `_MK$`, `CVI`, `CVL`, `CVS`, `CVD`, `_CV`, `MKSMBF$`, `MKDMBF$`, `CVSMBF`,
  `CVDMBF`); a `HEX$`, `OCT$` or `_BIN$`; a `_TOSTR$`; or an `ENVIRON`, `ENVIRON$` or `_ENVIRONCOUNT`
- **THEN** it is built with `DEP_GRAPHICS=y`, `DEP_ARRAY_COPY=y`, `DEP_MK_CV=y`, `DEP_HEX_OCT_BIN=y`,
  `DEP_TOSTR=y` or `DEP_ENVIRON=y`, after the flags of the scenario above, and links `graphics.o`,
  `array-copy.o`, `qbs_mk_cv.o`, `hexoctbin.o`, `qbs__tostr.o` or `environ.o`; a program without them links none
  of them. `buffer.o` is linked only with `DEP_HTTP=y`, since only `qb_http.o` uses it

#### Scenario: SHELL and console INPUT
- **WHEN** a program has a `SHELL`, a `_SHELLHIDE` or a `CHAIN`; or a console `INPUT`, a console `LINE INPUT` or
  a `RANDOMIZE` without a seed
- **THEN** it is built with `DEP_SHELL=y` or `DEP_INPUT=y`, after the flags of the scenarios above, and links
  `shell.o` or `input.o`; a program without them links neither. `CHAIN` starts the chained program with `SHELL`
  on Windows, so `qbx.cpp` compiles that code only with `DEP_SHELL=y`. A `RANDOMIZE` without a seed calls
  `sub_randomize_prompt` in `input.o`, which asks for the seed as `sub_randomize` did; `INPUT #` from a file
  needs neither

#### Scenario: An icon in the executable
- **WHEN** a program with `$EXEICON:'./game.ico'` is built
- **THEN** the executable holds the images of `game.ico` as its icon resource, as the old compiler's does

#### Scenario: A changed icon
- **WHEN** the icon file's bytes change and the program is built again with the build cache
- **THEN** the executable is built again, not copied from the cache

#### Scenario: A file that is not an icon
- **WHEN** `$EXEICON` names a text file
- **THEN** the build fails, as the old compiler's does

#### Scenario: A library on the link command
- **WHEN** a program's block names `"./v37c"` and `v37c.a` lies beside it
- **THEN** the executable is linked with that file, as the old compiler's is

#### Scenario: A changed header
- **WHEN** the bytes of a header a block names change and the program is built again with the build cache
- **THEN** the executable is built again, not copied from the cache

### Requirement: The version resource in the build
A program with `$VERSIONINFO` SHALL be built with the version resource and the manifest the old compiler writes
for it, the same bytes, after the icon of `$EXEICON` when it has one, and with the make flag the old compiler
passes for them. Two builds whose version resources differ SHALL NOT share a cached executable.

#### Scenario: The files of every measured program
- **WHEN** the front end and the driver write the resource files of each accepted `verification\v40_*` program
- **THEN** the resource file, its header and the manifest equal those `qb64pe.exe` wrote for it, apart from the
  manifest's file name, which follows the executable's

#### Scenario: Read back from the executable
- **WHEN** a slice program with `$VERSIONINFO` lines is built and prints its own version resource
- **THEN** its output equals the old compiler's program's

#### Scenario: With an icon
- **WHEN** a program has `$EXEICON:'./icon.ico'` and `$VERSIONINFO:ProductName='p'`
- **THEN** the executable carries both, and its resource file has the icon line first, as the old compiler's

#### Scenario: A changed value
- **WHEN** a `$VERSIONINFO` value changes and the program is built again with the build cache
- **THEN** the executable is built again, not copied from the cache

### Requirement: Partial array copies in the IR
The IR SHALL have one operation for `_ARRAYCOPY`: a source and a destination, each an array variable or a member
array, with the source's ranges (none for the whole array) and the destination's starts (none for the whole
array) as 64-bit integer values, evaluated in the statement's order. Bounds checks, the copy by kind and the
choice of runtime entry point SHALL follow from the operands and SHALL NOT appear as other operations.

#### Scenario: A range to a start
- **WHEN** `_ARRAYCOPY s(2 TO 4) TO d(f(1))` is lowered
- **THEN** the IR holds one copy from `s` with the range 2 to 4 to `d` at the value of `f(1)`, each converted to a
  64-bit integer, marked as raising, and no loop, descriptor or bounds check appears before the C++ output

#### Scenario: Member arrays
- **WHEN** `_ARRAYCOPY t(1).v() TO a(1, 1)` is lowered for a member array `v` of two dimensions
- **THEN** the IR holds one copy from member `v` of `t(1)` as a whole to `a` at the two starts

### Requirement: Event handlers in the IR
The IR SHALL have one operation that sets up an event handler: the event (timer or key), its operands as values of
the types the old compiler converts them to, and the handler, either a label of the main module or a procedure with
its argument as a 64-bit integer value. The label MAY belong to the main module while the operation stands in a
procedure; no other jump SHALL leave its body.

#### Scenario: A timer handler set up in a procedure
- **WHEN** `ON TIMER(t, 1.5) GOSUB h` inside a SUB is lowered, `h` a label of the main module
- **THEN** the IR holds one handler setup for timer `t` (a 32-bit integer) every 1.5 seconds (a double) with the
  main module's label `h`, it passes the IR's validation, and the main module keeps `h` as a place that can be
  entered

#### Scenario: A key handler with a SUB
- **WHEN** `ON KEY(3) s x%` is lowered for `SUB s (n AS INTEGER)`
- **THEN** the IR holds one handler setup for key 3 with procedure `s` and the value of `x%` converted to a 64-bit
  integer

### Requirement: Metacommands the old compiler does not know
A `$` line outside a comment that is no metacommand of the old compiler SHALL be a compile error at that line,
with the old compiler's "Syntax error" as its note, in the main file and in an included one (measured,
`verification\v57_m01`–`m08`). `$NOPREFIX` SHALL be a compile error with the old compiler's own message as its
note. Every metacommand the old compiler knows SHALL be built, `$ERRORLOCATION` (`language/error-handling`) and
`$USELIBRARY` (`language/external-libraries`) among them; none is "not supported yet".

#### Scenario: Other lines that are no metacommand
- **WHEN** a line is `$STATIC`, `$nosuch`, `$FOO:BAR`, `$CONSOLE:OFF`, a `$` alone, or `$INCLUDE: 'x.bi'`
- **THEN** the compile fails with an error at that line, with "Syntax error" as its note (`verification\v57_m01`–
  `m05`, `m08`)

#### Scenario: Unknown name
- **WHEN** an active line of a program is `$NOSUCHTHING`
- **THEN** the compile fails with an error at that line, not marked "not supported yet" (`verification\v16_m6`)

#### Scenario: Unknown name in an inactive branch
- **WHEN** `$NOSUCHTHING` stands inside `$IF 0 THEN` … `$END IF`
- **THEN** no diagnostic is given for it

#### Scenario: $DYNAMIC without a comment
- **WHEN** a program's line is `$DYNAMIC`
- **THEN** the compile fails with an error at that line (`verification\v24_x38`)

#### Scenario: A name close to $MIDISOUNDFONT
- **WHEN** a line is `$MIDISOUNDFONT`, `$MIDISOUNDFONT :DEFAULT`, `$MIDISOUNDFONTS:DEFAULT` or `$MIDISOUND:DEFAULT`
- **THEN** the compile fails with an error at that line (`verification\v39_x74`, `x79`–`x81`)

#### Scenario: $NOPREFIX
- **WHEN** a program has `$NOPREFIX`
- **THEN** the compile fails with an error whose note is the old compiler's message that `$NOPREFIX` is deprecated
  (`verification\v43_x32`)

#### Scenario: A metacommand not built yet
- **WHEN** a program has `$ERRORLOCATION:ON`, or `$USELIBRARY:'test/a'` with that library under the compiler root
- **THEN** it compiles, with no "not supported yet": no metacommand of the old compiler is left unbuilt

#### Scenario: A form of $ERRORLOCATION it does not know
- **WHEN** a line is `$ERRORLOCATION`, `$ERRORLOCATION:MAYBE`, `$ERRORLOCATION ON`, `$ERRORLOCATION: ON` or
  `$ERRORLOCATION:ON ' a comment` (the old compiler compares the whole line)
- **THEN** the compile fails with an error at that line, with "Syntax error" as its note
  (`verification\v58_e14`–`e18`); `$errorlocation:on` in lower case compiles

### Requirement: Syntax errors the old compiler reports
Where the parser meets an operator or a keyword it does not expect, and a recording shows that the old compiler
rejects that form, the diagnostic SHALL be an error, not marked "not supported yet", with the old compiler's
message as its note. The same form in a place no recording covers SHALL stay marked.

#### Scenario: An operator with no operand before it
- **WHEN** a program has `x = OR`
- **THEN** the compile fails with an error at `OR`, with "Expected variable/value before 'OR'" as its note
  (`verification\v51_x50`)

#### Scenario: A word after `^`
- **WHEN** a program prints `2 ^ _NEGATE x + 3`
- **THEN** the compile fails with an error at `_NEGATE` (`verification\v24_x238`)

#### Scenario: `IF` without a condition
- **WHEN** a program has `IF THEN PRINT`, or a block `IF THEN`, or `ELSEIF THEN`
- **THEN** the compile fails with an error at `THEN`, with "Syntax error" or, for `ELSEIF`, "Expected ... THEN" as its
  note (`tests\snippets\qb64fresh\error_detection__invalid_syntax`, `verification\v57_e10`, `e11`)

#### Scenario: Other operators with no operand before them
- **WHEN** a program has `x = AND 1`
- **THEN** the compile fails with an error at `AND`, with "Expected variable/value before 'AND'" as its note
  (`verification\v57_e08`)

#### Scenario: NOT after `^`
- **WHEN** a program prints `2 ^ NOT x` with `x = 1`
- **THEN** it compiles and prints ` .25 `, as the old compiler's program (`verification\v57_e09`)

### Requirement: The 40-character limit on names
A word of code of more than 40 characters SHALL be a compile error at each place it stands, whatever it names
(variable, array, `CONST`, `TYPE`, member, SUB, FUNCTION, parameter, label, `DECLARE LIBRARY` name), as the old
compiler's line formatter refuses it ("Identifier longer than 40 character limit"). A word is a run of letters,
digits and `_`, counted without its type suffix and its trailing `_`; each part of a dotted name is one word.
Comments, strings, `DATA`, metacommand lines and a `$IF` branch not taken SHALL not be checked. A dotted variable,
`CONST` or procedure name whose parts fit but which has more than 40 characters with its dots SHALL be an error too
("Invalid variable name", "Invalid name"). There is no switch to allow longer names (`DECISIONS.md` 2026-11-02).

#### Scenario: A name of 41 characters
- **WHEN** a program declares or uses a variable, array, `CONST`, `TYPE`, member, SUB, FUNCTION, parameter, label
  or `DECLARE LIBRARY` function of 41 characters
- **THEN** the compile fails with an error at the name (`verification\v66_e01`–`e07`, `e10`, `e11`, `e15`, `e16`)

#### Scenario: 40 characters and a suffix
- **WHEN** a program uses a name of 40 letters with a `$` suffix, or names of 40 characters of every kind
- **THEN** it compiles and runs as the old compiler's program (`verification\v66_e08`, `e09`)

#### Scenario: A long word that is not code
- **WHEN** a word of 41 characters stands in a comment, a string, `DATA` or a `$IF` branch not taken
- **THEN** it compiles (`verification\v66_e12`, `e14`)

#### Scenario: A dotted name of 61 characters
- **WHEN** a program assigns `a.b`, declares a `CONST a.b` or a `SUB a.b`, where `a` and `b` have 30 characters
  each
- **THEN** the compile fails with an error at the name (`verification\v66_e13`, `e17`, `e18`)

### Requirement: A program without a window links no window code
A program without a window (`$CONSOLE:ONLY`) SHALL link neither libqb's window emulation nor GLFW and GLAD. In
their place it SHALL link this project's console stand-ins for the window functions the rest of libqb names. A
change to the window emulation or to GLFW SHALL leave the pass key of every program without a window as it was.
Every object of libqb that both kinds of program link SHALL be one object, built the same way for both.

#### Scenario: A console program's link
- **WHEN** a program with `$CONSOLE:ONLY` and `PRINT "hi"` is built
- **THEN** its link takes no `glut-emu.o` and no `core.a`, and the executable holds no GLFW function

#### Scenario: A window program's link
- **WHEN** a program with no console metacommand and `PRINT "hi"` is built
- **THEN** its link takes `glut-emu.o` and `core.a`, as before

#### Scenario: A console program built first
- **WHEN** `mouse.cpp` has changed, a program with `$CONSOLE:ONLY` is built, and then a window program with
  `_MOUSEHIDE` and `PRINT _MOUSEHIDDEN` is built and run
- **THEN** the window program prints what it prints when it is built first, and what `qb64pe.exe`'s build of it
  prints

### Requirement: libqb.cpp is one object for every program
`libqb.cpp`, with the files it includes, SHALL be compiled into one object that every program links. None of
its code SHALL depend on a program's flags: such code SHALL be an object linked by its flag, one of a pair the
flag chooses, or code compiled for each program. A program SHALL behave as it did when `libqb.cpp` was compiled
for its flags.

#### Scenario: Two programs with different features
- **WHEN** a program with `$CONSOLE:ONLY` and `PRINT "hi"` is built, and then a window program with `SUB _GL`,
  `LPRINT`, `_ICON`, `_SCREENIMAGE` and `_DEVICES` is built
- **THEN** both links take the same object of `libqb.cpp`, and it is compiled only once

#### Scenario: A flag tested again
- **WHEN** a line testing a `DEPENDENCY_` macro is added to `libqb.cpp`
- **THEN** a check of the build reports it, naming the file and line

#### Scenario: SUB _GL still runs
- **WHEN** a window program with a `SUB _GL` that counts its calls runs for a second, and a window program
  without one runs beside it
- **THEN** the first program's `SUB _GL` is called, and the second program renders its screen as before

#### Scenario: LPRINT without a printer part
- **WHEN** a program without `LPRINT` or `_PRINTIMAGE` is built
- **THEN** it links the printer's stub and not the printer code, and it builds and runs as before

#### Scenario: Parts reached only from a program's own words
- **WHEN** a program without `_SCREENIMAGE` and without `_ICON` is built
- **THEN** its link takes neither the screen image object nor the icon object

### Requirement: A precompiled header of qbx.cpp's headers
A build for Windows, Linux or macOS SHALL compile `qbx.cpp` with a precompiled header of `qb64rust-qbx.h`, made
once per folder of libqb objects, program flags and set of macro-adding make flags, and reused by every build with
the same ones. The program's object SHALL be the same with it as without it. A wasm build SHALL use none.

#### Scenario: Made once, then reused
- **WHEN** a window program is built twice
- **THEN** the first build makes the precompiled header, and the second compiles `qbx.cpp` with it and makes none

#### Scenario: Other macros, another header
- **WHEN** a window program and a `$CONSOLE:ONLY` program are built
- **THEN** each build uses a precompiled header of its own

#### Scenario: A changed header
- **WHEN** a header the precompiled header was made from is changed, and a program is built
- **THEN** the precompiled header is made again

#### Scenario: Same object
- **WHEN** `qbx.cpp` is compiled with make's own command, once with the precompiled header and once without
- **THEN** the two objects are the same bytes

#### Scenario: A new macro flag
- **WHEN** the `Makefile` or a `build.mk` adds compiler flags under a `DEP_*` flag that is not in the key's list
- **THEN** `cargo test -p qb64rust-driver` fails, naming the flag

### Requirement: libqb reads no local variable before setting it
Each of libqb's own sources (`libqb\internal\c\libqb\src\` and `libqb.cpp`) SHALL compile with clang's
`-Wuninitialized`, `-Wsometimes-uninitialized` and `-Wconditional-uninitialized` and give none of those
warnings. A check of the repository SHALL compile them so, with the flags each has in a build, and report each
warning with its file and line.

#### Scenario: A local read before it is set
- **WHEN** a libqb function declares `int32 n;` and returns `n + 1` without setting it
- **THEN** the check fails, naming the file and the line of the read

#### Scenario: libqb as it is
- **WHEN** the check runs on the repository's libqb
- **THEN** it passes, and the build of every program uses the same compile flags as without it

### Requirement: A program links no C++ stream or locale code
A program built for Windows or the web SHALL hold none of the C++ standard library's stream code, locale code or
name demangler, unless C++ code of the program's own `DECLARE LIBRARY` uses them. Its output, sounds and text SHALL be
the same as with them. Its files SHALL be the same on every system.

#### Scenario: A console program
- **WHEN** a `$CONSOLE:ONLY` program with one `PRINT` is built for Windows
- **THEN** the linker's map names no part of the C++ library's streams, locales or demangler

#### Scenario: A game with sound and fonts
- **WHEN** a window program that plays a MIDI file and draws with `_UPRINTSTRING` is built for Windows
- **THEN** the linker's map names no part of the C++ library's streams, locales or demangler

#### Scenario: Files on the web and on Linux
- **WHEN** a program writes, appends to, reads, patches in the middle and reads again a file, on Linux and on the web
- **THEN** its output and the file's bytes are the same as on Windows

#### Scenario: GET and PUT in turn
- **WHEN** a program writes `0123456789` to a `BINARY` file, runs `PUT #1, 1, a$` with `AB`, reads three bytes with
  `GET #1, , b$`, and runs `PUT #1, , c$` with `xy`
- **THEN** `b$` is `234` and the file holds `AB234xy789`, on every system

#### Scenario: Text cut off inside a character
- **WHEN** `_UPRINTWIDTH` is given UTF-8 or UTF-16 text that ends inside a character
- **THEN** it gives 0 on every system, as before the change

#### Scenario: A stream used again
- **WHEN** a file of libqb other than `qb64rust-qbx.h` and `qb64rust-file.h` includes `<iostream>`, `<fstream>`,
  `<sstream>`, `<iomanip>`, `<istream>`, `<ostream>`, `<ios>`, `<locale>` or `<codecvt>`
- **THEN** `cargo test -p qb64rust-driver` fails, naming the file and the line

#### Scenario: Stream code linked by another way
- **WHEN** a change to libqb makes a console program link the C++ library's streams, locales or demangler, without one
  of those headers
- **THEN** the CLI test of the linker's map fails on Windows, naming the part of the C++ library

#### Scenario: A library of the program's own
- **WHEN** a program's `DECLARE LIBRARY` names a C++ header that writes with `std::cout` and includes no header for it
- **THEN** the program builds and runs, and the header's text is written
