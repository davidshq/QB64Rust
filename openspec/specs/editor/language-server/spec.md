# editor/language-server Specification

## Purpose
A thin language server, part of the `qb64rust` binary, that gives the editor syntax errors as the user types,
the document outline, folding ranges and go to definition for procedures and labels, from the new compiler's
parser alone; and, on the client's request, a check of a program by the compiler's whole front end, which the
driver gives the server (change `extension-diagnostics`).

## Requirements

### Requirement: Server start
`qb64rust lsp` SHALL run a Language Server Protocol server over stdin and stdout until `shutdown` and `exit`, and
SHALL advertise exactly these capabilities: full text synchronisation, document symbols, folding ranges, go to
definition, document formatting, range formatting and formatting on Enter, hover, references, rename with prepare, completion, code
actions of kind `refactor.rewrite` with resolve, and `workspace/willRenameFiles` for every file and folder.

#### Scenario: Initialize and exit
- **WHEN** a client sends `initialize`, `initialized`, `shutdown` and `exit`
- **THEN** the server answers the two requests and the process ends with exit code 0

### Requirement: Syntax diagnostics
For every open document the server SHALL publish the parser's diagnostics of the program the document is, after
every change, under the uri of the file each diagnostic is in, with severity error and source `qb64rust`. It SHALL
NOT publish anything from the later stages (no "not supported yet" of `sema`, no type errors) after a change; the
later stages run only for a check (requirement "Check request"). A diagnostic the
parser itself marks "not supported yet" (a syntax error at a BASIC word, an expression nested too deep) is
published with the marker in its message. An error with the old compiler's wording (requirement "Diagnostics
output" of `compiler/cli`) SHALL have it as a second line of its message, `QB64pe: <wording>`.

#### Scenario: Error appears and goes
- **WHEN** the user types `x = 1 +` on a line and then completes it to `x = 1 + 2`
- **THEN** a diagnostic appears on that line after the first edit and is gone after the second, without a save

#### Scenario: Unsupported statement is no diagnostic
- **WHEN** an open document contains a statement `sema` rejects and the parser accepts, and no check has run
- **THEN** the server publishes no diagnostic for that line

#### Scenario: Error in an included file
- **WHEN** the open main file includes `lib.bi` and `lib.bi` has a syntax error on line 3
- **THEN** the diagnostic is published under `lib.bi`'s uri at line 3, and none under the main file for it

#### Scenario: The old compiler's wording
- **WHEN** a parser error the table holds is published
- **THEN** its message is the error's, a line end, and `QB64pe: ` with the old compiler's wording

### Requirement: Document text in its encoding
The server SHALL parse the bytes of the document's text in the document's encoding, told by the client (a default
in the initialization options and a `qb64rust/documentEncoding` notification per document), CP437 when nothing is
told. A character the encoding cannot represent SHALL be parsed as one byte `?` per UTF-16 unit, the bytes VS Code
writes for it on save (a character outside the Basic Multilingual Plane gives `??`).

#### Scenario: CP437 string literal
- **WHEN** a CP437 document contains `PRINT "║═╗"` (three bytes above 127 in the file)
- **THEN** the parse sees a three-byte string literal and reports no diagnostic

### Requirement: Positions
Diagnostic ranges and symbol ranges SHALL be reported in UTF-16 code units, the only position encoding VS Code's
language client accepts (`vscode-languageclient` 10.1.2 offers `utf-16` alone), mapped from the parser's byte
offsets; positions the client sends SHALL be read the same way. For a single-byte encoding one byte is one
column.

#### Scenario: Column after a multi-byte character
- **WHEN** a UTF-8 document's line is `PRINT "é" +` with the error after `+`
- **THEN** the diagnostic's column is the character column of the editor, not the byte column

### Requirement: Included files
When the parser meets `$INCLUDE`, the server SHALL look the file up as the compiler does (the including file's
folder, then the project's dependency the name starts with, then the include root from the initialization
options, never the workspace folder) and SHALL use the open
document's current text when the file is open in the editor, the file on disk otherwise. The client SHALL give as
the include root `qb64rust.includeRoot` when it is set, else the folder of QB64pe when it is found, else the
folder of the `qb64rust` binary, the same root a build with `qb64rust` is given. `$USELIBRARY` and `IMPORT` SHALL
look in the project's dependencies as the compiler does (spec `compiler/dependencies`), and the server SHALL NOT
fetch a dependency.

#### Scenario: Unsaved include
- **WHEN** `lib.bi` is open with an unsaved syntax error and the main file that includes it is edited
- **THEN** the main program's parse reports the error under `lib.bi`'s uri

#### Scenario: Include edited reparses the includer
- **WHEN** `lib.bi` is edited while `main.bas`, which includes it, is also open
- **THEN** `main.bas`'s program is parsed again and its diagnostics updated

#### Scenario: Include from QB64pe's folder
- **WHEN** `qb64rust.includeRoot` is empty, QB64pe is found in folder `Q`, and a program includes a file that
  is not next to it but exists under `Q`
- **THEN** the server reads the file under `Q`, as a build with `qb64rust` would

#### Scenario: Include from a dependency
- **WHEN** the project's dependency `toolbox64` is fetched, and `main.bas` includes
  `'$INCLUDE:'toolbox64/DS/HashTable.bi'`
- **THEN** the server parses the dependency's file and reports no error at the include

#### Scenario: A dependency not fetched
- **WHEN** the project's git dependency `toolbox64` is not fetched, and `main.bas` includes
  `'$INCLUDE:'toolbox64/DS/HashTable.bi'`
- **THEN** the server reports the compiler's error at the include, which says to run `qb64rust fetch`

### Requirement: Document symbols
The server SHALL answer `textDocument/documentSymbol` with every `SUB` and `FUNCTION` (name, the whole block as
range, the name as selection range), every `TYPE` with its members as children, and every label, nested in the
procedure it stands in.

#### Scenario: Outline of a program
- **WHEN** a document has `SUB a`, a label `top:` in the main module and a label `again:` inside `a`
- **THEN** the symbols are `a` (with child `again`) and `top`

### Requirement: Workspace symbols
The server SHALL answer `workspace/symbol` with the `SUB`s, `FUNCTION`s, `TYPE`s and enums of the last parse of
every program it holds, from each file that is an open document or lies in a workspace folder; QB64pe's own files
under the include root SHALL be left out, and so SHALL labels. A name SHALL match when the query's characters
stand in it in order, in any letter case; an empty query SHALL match every name. A symbol's location SHALL be its
name.

#### Scenario: A procedure of an included file
- **WHEN** `game.bas` is open and includes `lib.bm` of the same folder, which has `FUNCTION twice`
- **THEN** the query `twi` gives `twice` in `lib.bm`

#### Scenario: Characters in order
- **WHEN** the program has `SUB bump` and the query is `BMP`
- **THEN** `bump` is given

### Requirement: Folding ranges
The server SHALL answer `textDocument/foldingRange` with a range for every multi-line block (`SUB`, `FUNCTION`,
`TYPE`, multi-line `IF`, `FOR`, `DO`, `WHILE`, `SELECT` and each `CASE`), for every `$IF` region, and for every
run of three or more comment lines. The ranges SHALL be of the newest text.

#### Scenario: DO loop folds
- **WHEN** a document has `DO` on line 2 and `LOOP` on line 5
- **THEN** a folding range from line 2 to line 4 is offered

#### Scenario: Folding right after an edit
- **WHEN** a line is added above that `DO`, and the client asks for the folding ranges at once
- **THEN** a folding range from line 3 to line 5 is offered

### Requirement: Selection ranges
The server SHALL answer `textDocument/selectionRange` with one list of ranges for each position, each range inside the
next: the word, the expressions around it, the statement, the statements inside the block around it, the whole block with
its first and last line, and so on to the whole file. The ranges SHALL be of the newest text. No range SHALL come twice.

#### Scenario: Selection grows from a word to the file
- **WHEN** the position is on `n` in `PRINT LEFT$(s$, n + 1); i`, the last statement of a `FOR` block
- **THEN** the ranges are `n`, `n + 1`, `(s$, n + 1)`, `LEFT$(s$, n + 1)`, the statement, the statements between `FOR`
  and `NEXT`, the block with both lines, and the file

#### Scenario: Selection from an empty line
- **WHEN** the position is on an empty line between two statements of a `DO` block
- **THEN** the ranges hold the statements of the block, then the block, then the file

### Requirement: Colors of a program
The server SHALL answer `textDocument/semanticTokens/full` with a token for each word that has a color: a word of the
language (`keyword`), a function of the language and a SUB or FUNCTION of the program (`function`), the name of a `TYPE`
or an enum (`type`), a string and the text of `DATA` (`string`), a number (`number`), a comment (`comment`) and a
metacommand (`macro`). A variable, a constant, a label and a member SHALL get none. A FUNCTION imported from a
module has no color yet. The answer SHALL come from the parse
alone, so a program with errors has colors. Asked after an edit, it SHALL be of the text after the edit. Lines of an `$IF` branch that is not compiled SHALL get none.

#### Scenario: Colors of a program
- **WHEN** a program has `IF LEN(a) > 0 THEN Show 2`, and `Show` is a SUB of it
- **THEN** `IF` and `THEN` are keywords, `LEN` and `Show` functions, `0` and `2` numbers, and `a` has no token

#### Scenario: Colors right after an edit
- **WHEN** a program is changed and its colors are asked for before the parse that follows the edit
- **THEN** the tokens are those of the changed text

#### Scenario: Colors of a branch that is not compiled
- **WHEN** a program has `$IF 1 = 2 THEN`, `PRINT 1`, `$ELSE`, `PRINT 2` and `$END IF` on lines of their own
- **THEN** `PRINT 2` has tokens and `PRINT 1` has none

### Requirement: Go to definition
The server SHALL answer `textDocument/definition` for a procedure name (in a call with or without `CALL`, in an
expression, in a `DECLARE`) with the location of the first `SUB`/`FUNCTION` header of that name in file order,
and for a label name in a jump (`GOTO`, `GOSUB`, `ON … GOTO/GOSUB`, `ON ERROR GOTO`, `RESUME`, `RETURN`) with the
label's definition in the same body. For a variable, a constant, a user type or a member it SHALL answer with the
definition the front end records: the name in its `DIM`, `CONST`, parameter list or `TYPE` block, or the first use
of a variable that is not declared. A name with no definition SHALL give an empty result.

#### Scenario: Call before the definition
- **WHEN** line 1 is `bump 3` and `SUB bump (n)` is on line 10
- **THEN** definition at `bump` on line 1 is line 10

#### Scenario: Label in the right body
- **WHEN** the main module and `SUB a` both have a label `again:` and the cursor is on `GOTO again` inside `a`
- **THEN** the result is the label inside `a`

#### Scenario: Variable declared in an include
- **WHEN** `lib.bi` has `DIM SHARED total AS LONG` on line 2 and the cursor is on `total` in the main file
- **THEN** the result is line 2 of `lib.bi`

#### Scenario: Local variable
- **WHEN** both the main module and `SUB a` use `n`, and the cursor is on `n` inside `a`
- **THEN** the result is the first use of `n` inside `a`

### Requirement: Include links
The server SHALL answer `textDocument/documentLink` with a link for each `$INCLUDE` of the document that the last
parse loaded a file for. The link SHALL cover the file name between the quotes and SHALL target the file loaded.
An `$INCLUDE` whose file was not found, or that stands in a `$IF` branch that is off, SHALL have no link.

#### Scenario: Link to an included file
- **WHEN** line 1 is `'$INCLUDE: 'lib.bm'` and `lib.bm` is beside the document
- **THEN** columns 12 to 18 of line 1 link to `lib.bm`

#### Scenario: Missing file
- **WHEN** a document includes `missing.bi` and no such file exists
- **THEN** that line has no link

### Requirement: Signature help
The server SHALL answer `textDocument/signatureHelp` at once, from the document's text before the cursor on its
line and the user procedures of the program's last parse. It SHALL find the innermost name followed by an open `(`
that names a built-in function or a user `SUB` or `FUNCTION`; failing that, a statement's first word (after `CALL`
when written) followed by a blank, naming a built-in or user `SUB`. A name with a dot whose first part is an
imported module or its alias, such as `Words.Tidy$` or `Text.Left$`, SHALL name that module's procedure, when no
procedure has the whole name. A user procedure's signature SHALL be its
header's text, each parameter marked; a built-in's SHALL be its hover form, each argument marked when its form is
a plain list. The active parameter SHALL be the count of commas at the call's own level. A statement SHALL start
after a `:` and after the word `THEN` or `ELSE` outside a string. In a string, in a comment, after `REM` and in a
`DATA` statement there SHALL be no signature help. The trigger characters are `(`, `,` and a blank.

#### Scenario: Built-in function
- **WHEN** the text before the cursor is `x$ = LEFT$(a$, `
- **THEN** the signature is `Left$(STRING, LONG) AS STRING` with the second parameter active

#### Scenario: User SUB as a statement
- **WHEN** the program has `SUB greet (who$, times AS INTEGER)` and the text before the cursor is `greet "Ann", `
- **THEN** the signature is the header's text with `times AS INTEGER` active

#### Scenario: After THEN
- **WHEN** the text before the cursor is `IF a THEN CLS 1, `
- **THEN** the signature is the form of `CLS` with the second parameter active

#### Scenario: A module's function
- **WHEN** the program has `IMPORT Text` and the text before the cursor is `PRINT Text.Left$("ab", `
- **THEN** the signature is `FUNCTION Left$ (s AS STRING, n AS LONG)` of the standard module `Text`, with `n AS
  LONG` active

### Requirement: Reparse and cancellation
The server SHALL parse a program again after each change, dropping a pending parse when a newer change arrives,
and SHALL answer a cancelled request with the `RequestCancelled` error.

#### Scenario: Burst of edits
- **WHEN** three changes arrive within the debounce interval
- **THEN** one parse runs and its diagnostics are published

### Requirement: Check request
The server SHALL answer the request `qb64rust/check`, whose parameter names a document by `uri`, by running the
compiler's whole front end over that document's program and publishing what it finds. The program is read as
the live parse reads it (open documents first, then the disk, in their encodings). The answer SHALL be the
numbers of errors and warnings found, `{ "errors": n, "warnings": n }`.

#### Scenario: Type error on check
- **WHEN** an open document's line 2 is `x$ = 1` and the client sends `qb64rust/check` for it
- **THEN** the answer is `{ "errors": 1, "warnings": 0 }` and an error on line 2 is published, which the live
  parse alone does not report

#### Scenario: Not an open document
- **WHEN** `qb64rust/check` names a uri that is not open
- **THEN** the server answers with the `InvalidParams` error and publishes nothing

### Requirement: Check diagnostics
A check SHALL publish, under the uri of the file each is in, every error and warning the CLI reports for the same
files with `-w`: the parser's, `sema`'s (with "not supported yet" in the message where the CLI marks it) and the
missing files of `$EXEICON` and `$EMBED`. Each SHALL have the CLI's message, line and column, the old compiler's
wording as the second line where the CLI gives it a note, source `qb64rust`, and severity error or warning. A lint
warning SHALL also have its code (spec `compiler/lints`, "Codes"). In place of the CLI's warning at `$DEBUG`, a check
SHALL publish a hint of severity information, which says that the editor's debugger needs no `$DEBUG`, and SHALL not
count it as a warning.

#### Scenario: Several errors in one run
- **WHEN** a program has an undefined `GOTO` label on line 3 and `x$ = 1` on line 7 and is checked
- **THEN** both errors are published, each at the column of the CLI's report

#### Scenario: Same as the CLI
- **WHEN** a program that the CLI rejects is checked
- **THEN** the published diagnostics are those `qb64rust -w` prints for it, file, line, column and message alike

#### Scenario: Warning
- **WHEN** a checked program gives the constant `a` the same value on lines 1 and 2
- **THEN** a diagnostic with severity warning is published on line 2

#### Scenario: The hint at $DEBUG
- **WHEN** a checked program has `$DEBUG` on line 1
- **THEN** a diagnostic with severity information that names F5 is published on line 1, and the answer is
  `{ "errors": 0, "warnings": 0 }`

#### Scenario: Lint code
- **WHEN** a checked program has a label on line 4 that nothing names
- **THEN** a warning with code `unused-label` is published on line 4

#### Scenario: Missing icon
- **WHEN** a checked program has `$EXEICON:'./game.ico'` and no `game.ico` lies beside it
- **THEN** an error on the metacommand's line names `./game.ico`

#### Scenario: Error in an included file
- **WHEN** `main.bas` includes `lib.bi`, line 4 of `lib.bi` is `y$ = 2`, and `main.bas` is checked
- **THEN** the error is published under `lib.bi`'s uri at line 4

### Requirement: Check result until the next parse
The diagnostics of a check SHALL stand until the next parse of the same program after a change, which SHALL
publish the parser's diagnostics alone again for the files it covers. A newer check of the same program SHALL
replace an older one; an older check that ends later SHALL publish nothing and SHALL be answered with the
`ContentModified` error.

#### Scenario: Edit after a check
- **WHEN** a check has published a type error and the user then types in the document
- **THEN** after the parse that follows, only the parser's diagnostics are published for it

#### Scenario: Two checks in a row
- **WHEN** two `qb64rust/check` requests for one program arrive before the first has ended
- **THEN** only the second one's diagnostics are published

### Requirement: Formatting
The server SHALL answer `textDocument/formatting` for an open document by formatting its program as `qb64rust -y`
does (spec `compiler/format`). The program SHALL be read as a check reads it: open documents first, then the disk.
The answer SHALL be one edit that replaces the whole document, or no edit when nothing changes. No file SHALL be
written.

#### Scenario: Unsaved text
- **WHEN** an open document holds the unsaved line `for i=1 to 3:next` and the client asks to format it
- **THEN** the answer replaces it with `For i = 1 To 3: Next`, and nothing is written to disk

#### Scenario: Unsaved include
- **WHEN** an open, unsaved `inc.bi` declares `DIM SHARED total AS LONG` and the including document writes `TOTAL = 1`
- **THEN** the formatted document reads `total = 1`

#### Scenario: Already formatted
- **WHEN** the document is already formatted
- **THEN** the answer is an empty list of edits

### Requirement: Format settings from the client
The layout settings SHALL be taken from the client's `initializationOptions` under `format` (`autoIndent`,
`indentSize`, `indentSubs`, `autoLayout`, `keywordCase` of `camel`, `upper` or `lower`, `oneStatementPerLine`,
`blockIf`), and from `workspace/didChangeConfiguration` under the same name. A setting not given SHALL take the
default of spec `compiler/format`. The request's own `FormattingOptions` (tab size, spaces) SHALL be ignored,
since the old compiler's layout has its own indent size. The `[format]` table of the `qb64rust.toml` found from
the main file of the document's program SHALL override the client's settings, key by key (spec
`compiler/format`, "Format table of the settings file").

#### Scenario: Upper case keywords
- **WHEN** the client started the server with `format.keywordCase` `upper` and asks to format `print 1`
- **THEN** the answer reads `PRINT 1`

#### Scenario: Setting changed
- **WHEN** the client sends `workspace/didChangeConfiguration` with `format.indentSize` 2 and then asks to format
- **THEN** the formatted text is indented two spaces a level

#### Scenario: The project's file over the client
- **WHEN** the client's `format.keywordCase` is `camel` and `format.indentSize` is 2, `qb64rust.toml` beside the
  open `p.bas` holds `[format]` and `keyword-case = "upper"`, and the client asks to format `p.bas`
- **THEN** keywords are written in capitals and blocks are indented two spaces a level

#### Scenario: An include file takes its program's file
- **WHEN** `proj\qb64rust.toml` holds `keyword-case = "upper"`, `proj\game.bas` includes `proj\lib\turn.bm`, and
  the client asks to format `turn.bm`
- **THEN** its keywords are written in capitals

#### Scenario: One statement per line from the client
- **WHEN** the client started the server with `format.oneStatementPerLine` true and asks to format
  `x = 0: y = 0`
- **THEN** the answer reads `x = 0` and `y = 0`

#### Scenario: The project's file turns a rewrite off
- **WHEN** the client's `format.blockIf` is true, `qb64rust.toml` holds `[format]` and `block-if = false`, and
  the client asks to format `IF a THEN x = 1`
- **THEN** the answer reads `If a Then x = 1`

### Requirement: Format failure
When the parser reports an error in the program, the server SHALL answer the formatting request with no edits,
SHALL publish the diagnostics as a check publishes them, and SHALL send a `window/showMessage` error that names
the first error's file and line. An error of a later stage SHALL NOT stop formatting (spec `compiler/format`,
"Program with an error"): the server SHALL answer with the edits, publish nothing and send no message. A
`qb64rust.toml` that cannot be used SHALL stop formatting: the server SHALL answer with no edits and send a
`window/showMessage` error that names `qb64rust.toml` and its line.

#### Scenario: Syntax error
- **WHEN** the document's line 2 is `x = 1 +` and the client asks to format it
- **THEN** the answer is an empty list of edits, an error on line 2 is published, and a message names line 2

#### Scenario: A SUB that is not defined
- **WHEN** the document's only line is `call   missing` and the client asks to format it
- **THEN** the answer replaces the line with `Call missing`, and no message is sent

#### Scenario: A bad settings file
- **WHEN** `qb64rust.toml` beside `p.bas` holds `[format]` and `keyword-case = "uper"`, and the client asks to
  format `p.bas`
- **THEN** the answer is an empty list of edits, and a message names `qb64rust.toml` and its line 2

### Requirement: Range formatting
The server SHALL answer `textDocument/rangeFormatting` by formatting the whole program and returning edits only
for the lines that the range touches, so that indentation and the spelling of names are those of the whole
program. Lines outside the range SHALL NOT change. A line that a rewrite setting (spec `compiler/format`,
"Rewrite settings") turns into several lines SHALL be replaced by all of them.

#### Scenario: One line of a block
- **WHEN** the range covers only the line `print   i` inside a `FOR` loop
- **THEN** the answer replaces that line with `    Print i`, and the `FOR` and `NEXT` lines are unchanged

#### Scenario: One packed line of several
- **WHEN** `format.oneStatementPerLine` is true, lines 2 and 5 are both `x = 0: y = 0`, and the range covers
  only line 2
- **THEN** the answer replaces line 2 with `x = 0` and `y = 0`, and line 5 is unchanged

### Requirement: The closing line of a block
The server SHALL answer `textDocument/onTypeFormatting` for the character `\n`. When the line above the position is
the first line of a block (`FOR`, `DO`, `WHILE`, a block `IF`, `SELECT CASE`, `SUB`, `FUNCTION`, `TYPE`, `ENUM`,
`DECLARE LIBRARY`, `DEF FN`, `TRY` or `$IF`), the position's line is blank, and the parser reports fewer errors with the
closing line than without, the answer SHALL add the closing line below the position's line, with the indent and the
letter case of the block's first line, and SHALL indent the position's line one level deeper. For `TRY` it SHALL add two
lines, `CATCH` and `END TRY`, in the spelling of the block's first line. Otherwise the answer
SHALL be empty. The document is parsed by itself, without its include files. Other requests SHALL be answered while the
closing line is worked out. When several are asked for meanwhile, all but the newest MAY get an empty answer.

#### Scenario: A loop
- **WHEN** the text is `for i = 1 to 3` and a blank line, and the position is in the blank line
- **THEN** the answer indents that line and adds `next` below it

#### Scenario: A closed block
- **WHEN** the same loop has its `NEXT`
- **THEN** the answer is empty

#### Scenario: A TRY block
- **WHEN** the text is `$EXTENSIONS:TRYCATCH`, `Try` and a blank line, and the position is in the blank line
- **THEN** the answer indents that line and adds `Catch` and `End Try` below it

### Requirement: Snippets
The server SHALL answer the request `qb64rust/snippets`, which has no parameters, with the snippets of the VS Code
extension (spec `editor/language-support`, "Block snippets"): `[{ name, prefix, description, body }]` in the order of
their prefixes, the body as one text in the protocol's snippet syntax.

#### Scenario: The SUB snippet
- **WHEN** an editor asks for the snippets
- **THEN** the one with the prefix `sub` has a body that ends with `END SUB`

### Requirement: Semantic index until the next change
Hover, the reference page of a word, references, rename, completion and definition beyond procedures and labels
SHALL be answered from the
program's whole front end, read as a check reads it (open documents first, then the disk). The server SHALL run the
front end at most once per text of the program, at the first such request after a change, and SHALL answer a
request for a text that changed before its answer with the `ContentModified` error.

#### Scenario: Two hovers, one run
- **WHEN** the client asks for a hover twice with no edit between
- **THEN** the front end runs once

#### Scenario: Edit while waiting
- **WHEN** the document changes while a references request waits for the front end
- **THEN** the request is answered with `ContentModified`

### Requirement: Hover
The server SHALL answer `textDocument/hover` on a name with what the front end knows about it, as Markdown: a
variable's type, shape and storage; a constant's type and value; a procedure's header; a user type's members; a
member's type; a label's body. After a procedure's header it SHALL give the comment lines just above the header's
line: the run of lines that are only a comment (`'` or `REM`), up to a blank line, a line of code or a metacommand,
each line's text with Markdown's characters escaped, leaving out a line with no letter or digit. On a built-in it
SHALL give the built-in table's arguments and result, then the first sentence of the word's page of the language
reference (`docs\reference\entries`), when it has one, and a link to that page on the project's website. On a
keyword or a metacommand (`$CONSOLE`, also `'$INCLUDE` in a comment) with a page it SHALL give that sentence and
the link. A sentence SHALL be given only when it is about the
word: the page is the word's own, or a code span of the sentence starts with the word (`_MAX` on the page of
`_MIN`, but not `TO` on the page of `FOR`). Beside the link it SHALL say where the word comes from: `QuickBASIC 4.5`,
`QB64pe` (which stands for QB64 too) or `QB64Rust`. On anything else it SHALL give no hover.

#### Scenario: Variable
- **WHEN** `SUB a` has `DIM n AS _UNSIGNED LONG` and the cursor is on a later `n` inside `a`
- **THEN** the hover reads that `n` is an `_UNSIGNED LONG`, local to `SUB a`

#### Scenario: Constant
- **WHEN** the program has `CONST LIMIT = 10` and the cursor is on `LIMIT`
- **THEN** the hover gives its type and the value 10

#### Scenario: Built-in
- **WHEN** the cursor is on `LEFT$` in `x$ = LEFT$(a$, 2)`
- **THEN** the hover gives `LEFT$`'s arguments and its result type `STRING` from the built-in table, then the first
  sentence of the page of `LEFT$` and a link to `docs/reference/left-str/` on the website

#### Scenario: A procedure's comments
- **WHEN** the lines above `SUB a` are `' Counts *up*.`, `'------` and `REM to three`, and the cursor is on a call of `a`
- **THEN** the hover gives the header, then `Counts \*up\*\.` and `to three` on two lines

#### Scenario: A keyword
- **WHEN** the cursor is on `FOR`
- **THEN** the hover gives the first sentence of the page of `FOR`, and `From QuickBASIC 4.5.` with the link

#### Scenario: A word covered beside another
- **WHEN** the cursor is on `TO` in `FOR i = 1 TO 10`
- **THEN** there is no hover, since the sentence of the page of `FOR` is not about `TO`

#### Scenario: A keyword without a page
- **WHEN** the cursor is on `OFF` in `KEY OFF`
- **THEN** there is no hover

### Requirement: Declared encoding of a file
The server SHALL answer `qb64rust/declaredEncoding`, whose params are `{ "uri" }`, with `{ "encoding", "by",
"strings" }` for a file, open or not. `strings` SHALL be `utf8` or `cp437`: what the strings of the file's program hold,
and so what it writes to its console. `encoding` SHALL be `utf8` or `cp437`, as the file's program reads the file (spec
`compiler/source-encoding`, "A file's encoding"). `by` SHALL be `line` for the file's own `'$ENCODING` line,
`settings` for the settings file or the program's UTF-8 strings, and null when nothing declares it. A file that
is not there yet SHALL be answered as an empty file at its place, and an address that names no file with null.

#### Scenario: A file of a UTF-8 project
- **WHEN** `qb64rust.toml` holds `encoding = "utf-8"` under `[project]` and `main.bas` beside it is not open
- **THEN** the answer for `main.bas` is `utf8` and `settings`

#### Scenario: An include file of a program with UTF-8 strings
- **WHEN** `main.bas` starts with `$STRINGS:UTF8` and includes `greet.bm`, with no settings file
- **THEN** the answer for `greet.bm` is `utf8` and `settings`, and its `strings` are `utf8`

#### Scenario: A file not saved yet
- **WHEN** a folder's `qb64rust.toml` holds `encoding = "utf-8"` and `new.bas` is not in it yet
- **THEN** the answer for `new.bas` is `utf8` and `settings`

#### Scenario: Nothing declared
- **WHEN** `plain.bas` has no `'$ENCODING` line and no settings file
- **THEN** the answer is `cp437` and null

### Requirement: Reference page of a word
The server SHALL answer `qb64rust/helpPage`, whose params are a `TextDocumentPositionParams`, from the program's
index of its current text, as a hover is: `{ url }` with the address on the project's website of the language reference's page
of the word at the position (or just before it), whether the page is the word's own or one that covers it beside
another (`TO` on the page of `FOR`); null for a word with no page, and for a position in a string or
in a comment that is no metacommand.

#### Scenario: A built-in
- **WHEN** the position is on `LEFT$`
- **THEN** the answer is `{ url }` with the address ending in `docs/reference/left-str/`

#### Scenario: A metacommand
- **WHEN** the position is on `CONSOLE` or on `ONLY` in `$CONSOLE:ONLY`
- **THEN** the answer is the page of `$CONSOLE`

#### Scenario: A word in a comment
- **WHEN** the position is on `CLS` in the line `' CLS`
- **THEN** the answer is null

#### Scenario: Right after an edit
- **WHEN** a line is changed to `CLS` and the request comes before the parse that follows the edit
- **THEN** the answer is the page of `CLS`, not of the word there before

### Requirement: Diagnostics while typing
The initialization option `checkWhileTyping` SHALL be true when it is missing. When it is false, a parse after a
change SHALL publish no diagnostics; a check and a failed format SHALL publish theirs, which SHALL stay until the
next check.

#### Scenario: Off
- **WHEN** `checkWhileTyping` is false, a document with an error is opened, checked, then edited
- **THEN** nothing is published when it opens, the check's diagnostics are published, and nothing after the edit

### Requirement: Quick fix for a language extension
The server SHALL answer `textDocument/codeAction` with a `quickfix` action for each diagnostic of the request's
context whose message says that a word is a language extension the file does not turn on and names the line to
add (``add the line `$EXTENSIONS:ENUM` ``). Its edit SHALL insert that line at the top of the document, with the
document's line end. Two diagnostics that name the same line SHALL get one action. No action SHALL be offered when
a `$EXTENSIONS` line of the document turns the feature off again, since the line inserted above it would change
nothing.

#### Scenario: ENUM in a file without the line
- **WHEN** the context holds the error for `ENUM` that names `$EXTENSIONS:ENUM`, in a document with CR LF line ends
- **THEN** the action "Add the line `$EXTENSIONS:ENUM`" inserts `$EXTENSIONS:ENUM` and CR LF at line 0, column 0

#### Scenario: A file that turns the extension off
- **WHEN** the context holds the same error, in a document with the line `$EXTENSIONS:!ENUM`
- **THEN** no `quickfix` action is offered

### Requirement: Find references
The server SHALL answer `textDocument/references` on a name with every use of its symbol in the program, in every
file of it, and with the definition as well when the client's `includeDeclaration` is true. Two symbols with the same
name in different bodies, or with different suffixes, SHALL be kept apart, as the front end keeps them. A FUNCTION
and its result variable SHALL be one name here, as for a rename.

#### Scenario: Across an include
- **WHEN** `total` is declared in `lib.bi` and used twice in the main file
- **THEN** the references with the declaration are the three uses, under their two uris

#### Scenario: Two variables that differ by suffix
- **WHEN** a program uses both `a$` and `a%`, and the cursor is on `a$`
- **THEN** no use of `a%` is among the references

#### Scenario: A FUNCTION and its result
- **WHEN** the cursor is on a call of FUNCTION `twice`, whose body assigns `twice = n * 2`
- **THEN** the references are the header, the assignment and the call

### Requirement: Rename
The server SHALL answer `textDocument/prepareRename` with the range of the name without its suffix, and
`textDocument/rename` with a workspace edit that writes the new name at every use, the definition included, in every
file of the program. Each use SHALL keep the suffix written there, and the new name SHALL be given without one.

#### Scenario: Rename a variable
- **WHEN** `count%` is used in four places, one of them written `COUNT%`, and is renamed to `total`
- **THEN** all four read `total%`, and no other text changes

#### Scenario: Rename a procedure across files
- **WHEN** `SUB bump` is defined in `lib.bm` and called in the main file, and is renamed to `step_up`
- **THEN** the edit changes the header in `lib.bm` and each call in the main file

### Requirement: Rename refused
The server SHALL refuse a rename with an error and a message that says why, and SHALL change nothing, in these cases:
the program has an error; the new name is not a name, has a suffix, is a reserved word or names a built-in; the new
name is already a name that one of the uses can see; a use lies in a file under the compiler root; or the cursor is
on a line number or on no symbol.

#### Scenario: Program with an error
- **WHEN** the program has `x$ = 1` on line 3 and a rename is asked on another name
- **THEN** the server answers with an error that names line 3, and no edit is made

#### Scenario: Clash
- **WHEN** `SUB a` has locals `i` and `j`, and `i` is renamed to `j`
- **THEN** the rename is refused, and the message names `j`

#### Scenario: Reserved word
- **WHEN** a variable is renamed to `print`
- **THEN** the rename is refused

### Requirement: Include lines of a renamed file
The server SHALL answer `workspace/willRenameFiles` with a workspace edit that gives each `$INCLUDE` line that names a
renamed or moved file its new name, or null when there is none. A file in a renamed or moved folder SHALL count as
moved, and a moved file's own `$INCLUDE` lines SHALL count too. Each file's edits SHALL be under its old place. The
server SHALL read each BASIC file (`.bas`, `.bi`, `.bm`) by itself: a program need not be open, and a line in a `$IF`
branch that is off counts. An open document SHALL count with its text.

It SHALL look in the folder that the request's member `searchIn` names by its uri, else in the workspace folder that
holds the file, else in the file's own folder, with the folders below it, but not in names that start with a dot. It
SHALL read 2,000 BASIC files at most, and SHALL say in a `window/showMessage` when there are more.

The new name SHALL be a path from the including file's folder, with the slashes and the leading `./` or slash of the
old one. An absolute name SHALL stay absolute. A line that still finds its file SHALL not be changed, nor one whose
file is found in the compiler's folder or in a dependency, nor one in an excluded file.

#### Scenario: Two programs that are not open
- **WHEN** `cws.bas` includes `rules/army.bm`, `tests\rules_test.bas` includes `../rules/army.bm`, neither is open, and
  the client asks about renaming that file to `army_rules.bm`
- **THEN** the edit writes `rules/army_rules.bm` in the one and `../rules/army_rules.bm` in the other

#### Scenario: Unsaved text
- **WHEN** an open document has the `$INCLUDE` line on line 3 of its text and on line 1 on disk
- **THEN** the edit is on line 3

#### Scenario: A moved file's own lines
- **WHEN** `rules\army.bm` includes `leaders.bm` and is moved to the folder above
- **THEN** its line becomes `rules/leaders.bm`

#### Scenario: A folder
- **WHEN** `rules` is renamed to `law`, and `rules\army.bm` includes `leaders.bm` beside it
- **THEN** the lines outside the folder that name its files are changed, and the line in `army.bm` is not

#### Scenario: A module
- **WHEN** the renamed file is `words.bas`, whose first statement is `MODULE Words`
- **THEN** no `IMPORT` line is changed, and a `window/showMessage` says that `IMPORT` finds a module by the name of its
  file

#### Scenario: The main file
- **WHEN** `qb64rust.toml` names the renamed file as `main`
- **THEN** a `window/showMessage` says that it still names the old place

### Requirement: Completion
The server SHALL answer `textDocument/completion` with the names visible at the cursor: the variables of the
procedure there, or of the main module, together with the shared ones; the procedures, constants, user types and
labels; the built-ins, with the old table's spelling; and the keywords. Each item SHALL say its kind. A built-in and a
keyword with a page of the language reference SHALL carry the text of its hover, which says where the word comes from.
When no index is ready, the last index of the program SHALL be used.

#### Scenario: Local names in a SUB
- **WHEN** the cursor is inside `SUB a`, which has a local `inner`, and the main module has a non-shared `outer`
- **THEN** `inner` is offered and `outer` is not

#### Scenario: Built-in spelling
- **WHEN** the user has typed `_rg`
- **THEN** `_RGB32` is among the items, spelled as the built-in table spells it

### Requirement: Fixes in a check
A check, the semantic index and formatting SHALL use the fix set the compiler would build the program with (the
`qb64rust.toml` found from the main file on disk, spec `compiler/fixes`); a document that is not a file SHALL be
checked with every fix off. An error in `qb64rust.toml` SHALL be published on the main file's first line.

#### Scenario: A fix's compile error shows
- **WHEN** `qb64rust.toml` beside `p.bas` holds `[fixes]`, `all = true`, and the open `p.bas` has `PRINT a()`
- **THEN** a check publishes the compile error of `whole-array-value` at `a()`

#### Scenario: A bad settings file
- **WHEN** `qb64rust.toml` beside `p.bas` holds `[fixes]` and `nonsense = true`
- **THEN** a check publishes an error on line 1 of `p.bas` naming `qb64rust.toml`

### Requirement: Settings file changed
When a `qb64rust.toml` or a `qb64rust.lock` is created, changed or deleted on disk, the server SHALL drop its check
results and semantic index for the open documents and check them again as after an edit. The client SHALL report the
changes of the files with these names in the workspace's folders only: a change to one above them, which the
compiler also finds, is seen at the next edit of the program or when it is opened again.

#### Scenario: Dependencies fetched
- **WHEN** a check shows that a dependency is not fetched, and `qb64rust fetch` then runs in a terminal
- **THEN** the error is no longer published, with no edit of the program

#### Scenario: The fixes turned off
- **WHEN** the check above shows the error of `whole-array-value`, and `all = true` becomes `all = false` on disk
- **THEN** the error is no longer published, with no edit of `p.bas`

### Requirement: Program of an included file
The lookup SHALL be the same for every open file, whatever its extension. An open document that is not a file
SHALL be its own program. For any other the server SHALL take as its program the first of these whose program
includes it, directly or through other files: the `main` entry of the settings file; the open `.bas` document
that is its own program, the one opened first; a `.bas` file found on disk. A document with none SHALL be its
own program.

#### Scenario: An open includer
- **WHEN** `main.bas`, which includes `lib.bm`, and `lib.bm` are both open
- **THEN** the program of `lib.bm` is `main.bas`

#### Scenario: Through another include
- **WHEN** open `main.bas` includes `all.bi`, which includes `lib.bm`, and `lib.bm` is open
- **THEN** the program of `lib.bm` is `main.bas`

#### Scenario: A .bas file that another program includes
- **WHEN** `other.bas` is open and open `main.bas` includes it
- **THEN** the program of `other.bas` is `main.bas`

#### Scenario: A chain of .bas files
- **WHEN** open `main.bas` includes open `mid.bas`, which includes open `lib.bm`
- **THEN** the program of `mid.bas` and of `lib.bm` is `main.bas`

#### Scenario: A .bas file that nothing includes
- **WHEN** `main.bas` is open and no file open or on disk includes it
- **THEN** `main.bas` is its own program, and its check reports the errors of every stage as today

#### Scenario: The includer no longer includes it
- **WHEN** the `$INCLUDE` line for `lib.bm` is removed from open `main.bas`, and no other program includes it
- **THEN** after the next parse `lib.bm` is its own program

### Requirement: Main program in the settings file
The nearest `qb64rust.toml` in the document's folder or a folder above it MAY hold a `[project]` table with
`main = "<path>"`, a `.bas` file relative to the settings file's folder. When that file exists and its program
includes the document, it SHALL be the document's program, before any other. A `main` that is missing, is not a
string, or names a program that does not include the document SHALL be passed over, and the lookup SHALL go on.

#### Scenario: Two programs include the file
- **WHEN** `game.bas` and `tests\rules_test.bas` both include `lib.bm`, both are open, `rules_test.bas` was
  opened first, and `qb64rust.toml` holds `[project]` and `main = "game.bas"`
- **THEN** the program of `lib.bm` is `game.bas`

#### Scenario: Main does not include the document
- **WHEN** `main = "game.bas"` is set, `game.bas` does not include `tools.bm`, and open `tool.bas` does
- **THEN** the program of `tools.bm` is `tool.bas`

#### Scenario: The settings file changes
- **WHEN** `main` is changed on disk from `game.bas` to `editor.bas`, which also includes open `lib.bm`
- **THEN** the program of `lib.bm` becomes `editor.bas`, with no edit of `lib.bm`

### Requirement: The named main file is its own program
The file that the `main` entry names SHALL be its own program, even when another program includes it.

#### Scenario: Main is included by another program
- **WHEN** `main = "game.bas"` is set, `game_test.bas` includes `game.bas`, and both are open
- **THEN** `game.bas` is its own program

### Requirement: Excluded files
The `[project]` table MAY hold `exclude`, a list of patterns, for files in another dialect, such as QBJS. A pattern
is matched against a document's path from the folder of its nearest `qb64rust.toml`, with `/` between folders on
every system. It matches the file or a folder that holds it. `*` SHALL match any characters within one name, `?`
one character, and `**` any number of folders, none included. On Windows letter case SHALL be ignored. A document
on disk that a pattern matches SHALL get no diagnostics, no formatting edits and no code actions, and
`qb64rust/check` SHALL count none of its diagnostics, also when it is an included file of a program that is
checked. A formatting failure's message SHALL NOT name an excluded file's error; when only excluded files have
errors, it SHALL say "an excluded file has an error". A rename that would change an excluded file SHALL be refused
whole, with a message naming the file. Hover, completion, definitions and references SHALL work as in other files.
A value that is not a list of strings, or a pattern with `\`, SHALL be an error of the settings file, on the command
line too. Otherwise the compiler's command line SHALL NOT use `exclude`: a program named on the command line is
built and laid out as before.

#### Scenario: A QBJS program
- **WHEN** `qb64rust.toml` holds `[project]` and `exclude = ["web"]`, and open `web\p.bas` holds
  `if a AndAlso b then`
- **THEN** no diagnostic is published for `web\p.bas`, `qb64rust/check` answers 0 errors and 0 warnings, and
  formatting makes no edit and shows no message

#### Scenario: An excluded include file
- **WHEN** open `main.bas` beside `qb64rust.toml` includes `web\lib.bm`, which holds the same line
- **THEN** `qb64rust/check` of `main.bas` answers 0 errors, and no diagnostic is published for `web\lib.bm`

#### Scenario: A rename that reaches an excluded file
- **WHEN** `main.bas` includes `web\lib.bi`, which declares `total`, and `total` is renamed in `main.bas`
- **THEN** the rename is refused: "`lib.bi` is excluded by `qb64rust.toml`, and the rename would change it"

#### Scenario: An excluded main file stops formatting
- **WHEN** `exclude = ["game.bas"]` is set, `game.bas` has a syntax error and includes `turn.bm`, and `turn.bm` is
  formatted
- **THEN** there is no edit, and the message is "The program was not formatted: an excluded file has an error"

#### Scenario: A file no pattern matches
- **WHEN** open `q.bas` beside `qb64rust.toml` holds the same line
- **THEN** `q.bas` is checked: its syntax error is published

#### Scenario: The whole folder
- **WHEN** `qb64rust.toml` holds `exclude = ["**"]`
- **THEN** every document in its folder and the folders below it is excluded, unless a nearer `qb64rust.toml`
  without that pattern is found first

### Requirement: Order of programs found in one folder
Among several `.bas` files in one folder whose programs include the document, a file that none of the others
includes SHALL come first, then a name that does not end in `_test.bas` before one that does, and then the first
by name without regard to letter case.

#### Scenario: A test file beside the program
- **WHEN** `game.bas` and `game_test.bas` in one folder both include open `lib.bm`, and neither is open
- **THEN** the program of `lib.bm` is `game.bas`

#### Scenario: The top of a chain on disk
- **WHEN** `main.bas` includes `mid.bas`, which includes open `lib.bm`, and neither `.bas` file is open
- **THEN** the program of `lib.bm` is `main.bas`

### Requirement: Program found on disk
When neither the settings file nor an open document gives a program, the server SHALL look at the `.bas` files in
the document's folder, then in each folder above it, up to the folder of the nearest `qb64rust.toml` or the
workspace folder that holds the document. It SHALL stop at the first folder with a program that includes the
document.

#### Scenario: The program is not open
- **WHEN** `turn.bm` is open, and `CWSTRAT.BAS` beside it includes it and is not open
- **THEN** the program of `turn.bm` is `CWSTRAT.BAS`, read from disk

#### Scenario: The program is one folder up
- **WHEN** `src\lib\draw.bm` is open and `src\game.bas` includes `lib\draw.bm`
- **THEN** the program of `draw.bm` is `src\game.bas`

#### Scenario: A .bas file whose includer is not open
- **WHEN** `other.bas` is open, and `main.bas` beside it includes it and is not open
- **THEN** the program of `other.bas` is `main.bas`, read from disk

#### Scenario: No program
- **WHEN** no `.bas` file in the folders searched includes open `lib.bm`
- **THEN** `lib.bm` is its own program

### Requirement: Answers from the document's program
For a document whose program is another file, the server SHALL answer from that program, read as a check reads
it (open documents first, then the disk): the parser's diagnostics after a change, `qb64rust/check`, hover,
definition, references, rename, completion, document symbols and folding ranges. Diagnostics SHALL be published
for the program's open documents only when its main file is not open. An edit of the document SHALL parse its
program again.

#### Scenario: Check of an include file
- **WHEN** `lib.bm` calls `draw`, which `main.bas` defines, and `qb64rust/check` names `lib.bm`
- **THEN** no error is published for the call, and the answer counts the errors of `main.bas`'s program

#### Scenario: Definition in the main file
- **WHEN** the cursor is on `draw` in `lib.bm`, and `SUB draw` is on line 40 of `main.bas`, which is not open
- **THEN** the definition is line 40 of `main.bas`

#### Scenario: Shared variable
- **WHEN** `main.bas` has `DIM SHARED total AS LONG` and the cursor is on `total` in a SUB of `lib.bm`
- **THEN** the hover says `total` is a shared `LONG`

#### Scenario: Error elsewhere in a program that is not open
- **WHEN** `lib.bm`'s program `main.bas` is not open and has a syntax error on its line 3
- **THEN** no diagnostic is published under `main.bas`'s uri

### Requirement: Formatting an included file
For a document whose program is another file, `textDocument/formatting` and `textDocument/rangeFormatting` SHALL
lay out the document's own text, with the names spelled as that program declares them. The program's main file
SHALL NOT be edited.

#### Scenario: Case from the program
- **WHEN** `main.bas` has `DIM SHARED Total AS LONG`, includes `lib.bm`, and `lib.bm` holds `total=1`
- **THEN** formatting `lib.bm` gives `Total = 1`, and the answer holds no edit of `main.bas`

### Requirement: Included file without a program
For a document that is its own program and whose name does not end in `.bas`, `qb64rust/check` SHALL publish and
count the parser's diagnostics only. Formatting SHALL follow spec `compiler/format`, "Names in an incomplete
program". The other requests SHALL be answered from the file alone.

#### Scenario: Check of a lone include file
- **WHEN** `lib.bm` calls a SUB that no file defines, no program includes it, and `qb64rust/check` names it
- **THEN** the answer is `{ "errors": 0, "warnings": 0 }` and no diagnostic is published

#### Scenario: Syntax error in a lone include file
- **WHEN** line 2 of that `lib.bm` is `x = 1 +` and it is checked
- **THEN** the answer counts one error, published on line 2

### Requirement: Program notification
The server SHALL send the notification `qb64rust/program` with `{ "uri", "program", "source" }` when a document
is opened, and again each time its program changes. `program` SHALL be the uri of the
program's main file, or null when the document is its own program. `source` SHALL be `settings`, `open`, `disk`
or `none`.

#### Scenario: Found on disk
- **WHEN** `turn.bm` is opened and its program is `CWSTRAT.BAS`, found on disk
- **THEN** the notification carries `CWSTRAT.BAS`'s uri and `disk`

### Requirement: Program status item
The client SHALL show the program's file name for the active editor in a language status item. For `none` it
SHALL show "no program found", except for a `.bas` document, where it SHALL hide the item.

#### Scenario: Program shown
- **WHEN** `turn.bm` is the active editor and its program is `CWSTRAT.BAS`
- **THEN** the status item reads `CWSTRAT.BAS`

#### Scenario: No program
- **WHEN** `lib.bm` is opened and no program includes it
- **THEN** the notification carries a null program and `none`, and the status item reads "no program found"

#### Scenario: A .bas file inside another program
- **WHEN** `other.bas` is opened and its program is open `main.bas`
- **THEN** the notification carries `main.bas`'s uri and `open`, and the status item reads `main.bas`

#### Scenario: A .bas file that is its own program
- **WHEN** `main.bas` is opened and nothing includes it
- **THEN** the notification carries a null program and `none`, and no status item is shown

### Requirement: Lints in a check
A check SHALL publish the warnings of the lints that are on for the program, as the `[lints]` table of its
`qb64rust.toml` says (spec `compiler/lints`). A document that is not a file SHALL be checked with every lint on.

#### Scenario: A lint turned off
- **WHEN** `qb64rust.toml` beside the open `p.bas` holds `[lints]` and `unused-label = false`, and `p.bas` has an
  unused label
- **THEN** a check publishes no `unused-label` warning

#### Scenario: The table changes on disk
- **WHEN** a check shows an `unused-label` warning, and `unused-label = false` is added to `[lints]` on disk
- **THEN** the warning is no longer published, with no edit of `p.bas`

### Requirement: Code actions for statement lines
The server SHALL answer `textDocument/codeAction` with up to two actions of kind `refactor.rewrite`: "Put each
statement on its own line" and "Convert to block IF". Each SHALL carry the edits that formatting gives for the
lines the request's range touches with that one rewrite on (spec `compiler/format`), whatever the settings
say. An action SHALL be offered only when its rewrite changes one of those lines. Lines outside the range
SHALL NOT change.

#### Scenario: A packed line
- **WHEN** the cursor is on `x = 0: y = 0` and the client asks for code actions
- **THEN** "Put each statement on its own line" is offered, its edit replaces the line with `x = 0` and
  `y = 0`, and "Convert to block IF" is not offered

#### Scenario: A single-line IF with two statements
- **WHEN** the cursor is on `IF a THEN b = 1: x = 2`
- **THEN** "Convert to block IF" is offered, with the edit `If a Then`, `    b = 1: x = 2` and `End If`, and
  "Put each statement on its own line" is not offered

#### Scenario: Nothing to rewrite
- **WHEN** the cursor is on `x = 0`
- **THEN** the answer holds neither action

#### Scenario: A syntax error
- **WHEN** the document has a syntax error
- **THEN** the answer holds neither action, and no message is sent

#### Scenario: An error of a later stage
- **WHEN** the document holds `call missing: x = 1`, no SUB `missing` is defined, and the user picks "Put each
  statement on its own line"
- **THEN** the document does not change, and a `window/showMessage` error names the first error's file and
  line

#### Scenario: Layout turned off for the project
- **WHEN** `qb64rust.toml` holds `[format]` and `auto-layout = false`, and the user picks "Convert to block IF"
  on `IF a THEN x = 1`
- **THEN** the document does not change, and a `window/showMessage` says that the rewrite needs `AutoIndent`
  and `AutoLayout`

#### Scenario: A selection of several lines
- **WHEN** the range covers three lines, of which two are packed
- **THEN** the edit of "Put each statement on its own line" rewrites those two, and the lines outside the
  range are unchanged

### Requirement: Warning for a rewrite setting without effect
When a formatting request finds a rewrite setting on and `AutoIndent` or `AutoLayout` off for the document's
program (spec `compiler/format`, "A rewrite setting without effect"), the server SHALL answer with the edits
and SHALL send a `window/showMessage` warning with that text. It SHALL send it once, and again only after the
client's format settings or the settings file change.

#### Scenario: Format on save
- **WHEN** the client's `format.blockIf` is true and `format.autoLayout` is false, and the document is formatted
  three times
- **THEN** the first answer comes with a warning that `BlockIf` has no effect while `AutoLayout` is off, and
  the next two with none

#### Scenario: After a settings change
- **WHEN** the client then sends `workspace/didChangeConfiguration` with `format.autoIndent` false and asks to
  format
- **THEN** the warning is sent again

### Requirement: A UTF-8 file open in another encoding
When a document's file is UTF-8 (spec `compiler/source-encoding`, "A file's encoding") and the client names
another encoding for the document, the server SHALL publish one warning at the document's first line. The
warning SHALL say how the file was declared, name the encoding the document is open in, and say to reopen it as
UTF-8. The warning SHALL carry no code. The server SHALL still parse the document's bytes as the client's
encoding gives them. The warning SHALL go when the client names UTF-8 for the document.

#### Scenario: A project's file open as code page 437
- **WHEN** `qb64rust.toml` holds `encoding = "utf-8"` under `[project]`, and `main.bas` is open with the
  client's encoding `cp437`
- **THEN** the document has a warning at line 1 that names `qb64rust.toml` and `cp437`

#### Scenario: Reopened as UTF-8
- **WHEN** the user reopens that document with the encoding UTF-8
- **THEN** the warning is gone

#### Scenario: A file that declares nothing
- **WHEN** a document with no `'$ENCODING` line and no settings file is open as `cp437`
- **THEN** no such warning is published

### Requirement: A document's extensions
The server SHALL read each document with the extensions its program's build would read it with (spec
`compiler/extensions`): the document's own `$EXTENSIONS` lines over the `[extensions]` table of the settings
file that covers it. A change of that table SHALL be taken up as a change of the settings file is (the
requirement "Settings file changed").

#### Scenario: A project default
- **WHEN** `qb64rust.toml` holds `[extensions]` and `enum = true`, and a document in its folder holds an
  `ENUM` block and no `$EXTENSIONS` line
- **THEN** the document gets no diagnostic for the block

### Requirement: Enums in the outline and in folding
The server SHALL answer `textDocument/documentSymbol` with every enum, its members as children, and
`textDocument/foldingRange` with a range for every multi-line `ENUM` block and `FOR EACH` loop.

#### Scenario: Outline of an enum
- **WHEN** a document has `ENUM Hue` with the members `Red` and `Green`
- **THEN** the symbols hold `Hue` with the children `Red` and `Green`

### Requirement: Enums in hover, definition and references
Hover on a member SHALL show its qualified name and its value. Hover on an enum's name SHALL show its
members with their values. Hover on a variable of an enum SHALL name the enum as its type. Go to definition
and find references SHALL work for a member from the part after the dot of a qualified name and from its
bare name in a later member's value in its block, and for an enum from every place its name is written.

#### Scenario: A member named in another member's value
- **WHEN** `ENUM Level` holds `Low`, `High = Low + 16` and `Top = High * 2`, and a line is `x = Level.Low`
- **THEN** find references on `Low` gives its line in the block, `Low` in `High = Low + 16`, and
  `Level.Low`; go to definition from `Low` in `High = Low + 16` gives the line of `Low`

#### Scenario: Every place an enum's name is written
- **WHEN** a program holds `DIM s AS Side`, `DIM cash(Side) AS LONG`, `SUB Total (a(Side) AS LONG)`,
  `FUNCTION Other (x AS Side) RETURNS Side`, `s = Side.Union`, `s = Side(n)`, `ENUMVALID(Side, n)` and
  `FOR EACH s IN Side`
- **THEN** find references on `Side` gives its block and each of these places, counting both in the
  `FUNCTION` line, and go to definition from any of them gives the block

#### Scenario: Hover on a member
- **WHEN** `ENUM Hue` has `Red`, `Green` and `Blue = 10`, and the cursor is on `Blue` in `c = Hue.Blue`
- **THEN** the hover shows `Hue.Blue = 10`

#### Scenario: References of an enum
- **WHEN** a program holds `DIM c AS Hue`, `c = Hue.Red` and `c = Hue(n)`
- **THEN** find references on `Hue` gives its block and the three uses

### Requirement: Renaming an enum or a member
Rename of a member SHALL change its line in the block, each bare use of it in a later member's value, and
the part after the dot of each use. Rename of an
enum SHALL change its block's header and every place its name is written: after `AS`, as a dimension of an
array or of an array parameter, as a `FUNCTION`'s result, in a conversion, in `ENUMVALID`, in `FOR EACH`,
and before the dot of each member.

#### Scenario: A member
- **WHEN** the member `Red` of `ENUM Hue` is renamed to `Crimson`, and the program holds `c = Hue.Red`
- **THEN** the line becomes `c = Hue.Crimson`

#### Scenario: An enum
- **WHEN** `Hue` is renamed to `Tint`, and the program holds `DIM c AS Hue` and `c = Hue.Red`
- **THEN** the lines become `DIM c AS Tint` and `c = Tint.Red`

#### Scenario: A member named in another member's value
- **WHEN** the member `Low` of `ENUM Level` is renamed to `Base`, and the block holds `High = Low + 16`
- **THEN** that line becomes `High = Base + 16`

#### Scenario: An enum that declares arrays
- **WHEN** `Side` is renamed to `Army`, and the program holds `DIM cash(Side) AS LONG` and
  `SUB Total (a(Side) AS LONG)`
- **THEN** the lines become `DIM cash(Army) AS LONG` and `SUB Total (a(Army) AS LONG)`

### Requirement: Enums in completion
Completion SHALL offer each enum's name, and after an enum's name and a dot its members, each with its
value. Where a value of one enum is expected (after `=` of a variable of that enum, in a `CASE` of a
`SELECT CASE` over it, as an index of an array declared by it), that enum's members SHALL come first. The
feature's words SHALL be offered only in a document that has the feature on, and in that document's
spelling: `ENUM`, `ENUMNAME$` and `ENUMVALID`, or the three with an underscore.

#### Scenario: After the enum's name and a dot
- **WHEN** `ENUM Hue` has `Red` and `Green`, and the user has typed `c = Hue.`
- **THEN** `Red` and `Green` are the items

#### Scenario: In a CASE
- **WHEN** `c` is declared `AS Hue` and the user has typed `CASE ` inside `SELECT CASE c`
- **THEN** `Hue.Red` and `Hue.Green` are the first items

#### Scenario: The words in the underscore spelling
- **WHEN** a document holds `$EXTENSIONS:_ENUM`
- **THEN** `_ENUM`, `_ENUMNAME$` and `_ENUMVALID` are among the items, and `ENUM` is not a keyword item

#### Scenario: The keyword with the feature off
- **WHEN** a document has no `$EXTENSIONS` line and no `[extensions]` table covers it
- **THEN** `ENUM` is not among the keyword items

### Requirement: The program of a module file
A module file SHALL be checked on its own: the server SHALL read it as a program would import it, with its
own imports, and SHALL report no error for having no main program. A module file SHALL NOT be taken as an
included file of a program that imports it.

#### Scenario: A module opened alone
- **WHEN** `words.bas`, a module with no errors, is the only open document
- **THEN** the document gets no diagnostic

#### Scenario: An error in a module
- **WHEN** `words.bas` is open and its `FUNCTION Tidy$` calls the program's `SUB Note`, which the module
  cannot see
- **THEN** the document gets the error at that call, whether or not a program that imports it is open

### Requirement: Modules in completion
After an imported module's name or alias and a dot, completion SHALL offer the module's exported names
only. In an `EXPORT` line it SHALL offer the module's own names. After `IMPORT` and after `FROM` it SHALL
offer the modules found where the import would look. The feature's words SHALL be offered only in a
document that has the feature on, in its spelling.

#### Scenario: After the module's name
- **WHEN** module `Words` exports `Tidy` and `Pad` and hides `Strip`, and the user has typed `Words.` in a
  program that imports it
- **THEN** `Tidy` and `Pad` are the items, and `Strip` is not

#### Scenario: After IMPORT
- **WHEN** `words.bas` and `lists.bas` are modules beside the document, and the user has typed `IMPORT `
- **THEN** `Words` and `Lists` are among the items

### Requirement: Modules in hover, definition and references
Hover on a module's name SHALL show its file and its exports. Hover on an exported name SHALL show its
declaration and its module. Go to definition SHALL go from an exported name, qualified or bare, to its
declaration in the module's file, and from a module's name to its `MODULE` line. Find references on an
exported name SHALL give its uses in every file of the program.

#### Scenario: Definition across files
- **WHEN** a program holds `PRINT Words.Tidy$(a$)`, and go to definition is asked on `Tidy$`
- **THEN** the answer is the `FUNCTION Tidy$` line in `words.bas`

#### Scenario: References from the module
- **WHEN** `words.bas` is open, `main.bas` imports it and calls `Words.Tidy$` twice, and find references is
  asked on `Tidy$` in `words.bas`
- **THEN** the answer holds the declaration and the two calls in `main.bas`

### Requirement: Renaming across modules
Rename of an exported name SHALL change its declaration, its `EXPORT` entry, its uses in the module, and in
every file of the program the part after the dot of each qualified use, each bare import of it and each bare
use. Rename of a module's name SHALL be refused, since it is also the name of its file.

#### Scenario: An exported FUNCTION
- **WHEN** `Tidy$` of module `Words` is renamed to `Clean$`, and a program holds `IMPORT Tidy FROM Words`,
  `PRINT Tidy$(a$)` and `PRINT Words.Tidy$(b$)`
- **THEN** the program's lines become `IMPORT Clean FROM Words`, `PRINT Clean$(a$)` and
  `PRINT Words.Clean$(b$)`, and the module's `EXPORT` line names `Clean`

#### Scenario: A module's name
- **WHEN** rename is asked on `Words` in `IMPORT Words`
- **THEN** the server refuses with a message that says the module's name is its file's name

### Requirement: Collections in completion
After a list or map place and a dot, completion SHALL offer the operations of its type and nothing else,
each with its form. After `AS` in a document that has `COLLECTIONS` on, `LIST OF` and `MAP OF` SHALL be
among the items; in a document that has it off they SHALL NOT be.

#### Scenario: After a list variable and a dot
- **WHEN** `names` is declared `AS LIST OF STRING` and the user has typed `names.`
- **THEN** the items are `Add`, `Insert`, `Remove`, `Clear`, `Count`, `Find`, `Has`, `Sort`, `Reverse`,
  `ToArray` and `FromArray`, and the item `Insert` shows `Insert index, value`

#### Scenario: After a map variable and a dot
- **WHEN** `ages` is declared `AS MAP OF STRING TO LONG` and the user has typed `ages.`
- **THEN** the items are `Has`, `Remove`, `Clear`, `Count`, `Keys` and `Values`

#### Scenario: After a member that is a list
- **WHEN** `TYPE Team` has `members AS LIST OF STRING`, `t` is a `Team`, and the user has typed `t.members.`
- **THEN** the items are a list's operations

#### Scenario: The type words with the feature off
- **WHEN** a document has no `$EXTENSIONS` line, no `[extensions]` table covers it, and the user has typed
  `DIM a AS `
- **THEN** `LIST OF` is not among the items

### Requirement: Collections in hover
Hover on a list or map variable SHALL show its type as the program may write it. Hover on an operation
SHALL show its form, with the item's type in place of `value`, and one line on what it does.

#### Scenario: A variable
- **WHEN** `ages` is declared `AS MAP OF STRING TO LONG` and the pointer is on a use of `ages`
- **THEN** the hover shows `ages AS MAP OF STRING TO LONG`

#### Scenario: An operation
- **WHEN** `names` is a `LIST OF STRING` and the pointer is on `Insert` in `names.Insert 0, "a"`
- **THEN** the hover shows `Insert index, value AS STRING` and says that the value is put before the item
  at `index`

### Requirement: Collection variables in definition, references and rename
Go to definition, find references and rename SHALL treat the part before the dot of `names.Add` as a use
of the variable `names`. An operation SHALL have no definition, and a rename at an operation SHALL be
refused.

#### Scenario: Rename of a list variable
- **WHEN** `names` is a list used as `names.Add "x"` and `names[0]`, and the user renames it to `people`
- **THEN** the lines become `people.Add "x"` and `people[0]`

#### Scenario: Rename at an operation
- **WHEN** the user asks to rename `Add` in `names.Add "x"`
- **THEN** the rename is refused with a message that says `Add` is an operation of the language

### Requirement: A standard module in the editor
Completion, hover and signature help SHALL treat a standard module as any imported module. Since no file on disk
holds a standard module, go to definition on one of its names SHALL answer nothing, references SHALL leave out
its places, and a rename of one of its names SHALL be refused, with a message that names the module.

#### Scenario: Completion after the module's name
- **WHEN** the program has `IMPORT Text` and completion is asked after `Text.`
- **THEN** the items are the eleven functions `Text` exports, and not its helper `Bytes$`

#### Scenario: Go to definition
- **WHEN** go to definition is asked on `Count` of `Text.Count`
- **THEN** the answer is empty

#### Scenario: A rename
- **WHEN** a rename of `Count` of `Text.Count` is asked
- **THEN** it is refused: "`Count` is a name of the standard module `Text`, which is part of the compiler"

### Requirement: TRY blocks in the editor
In a file with `TRYCATCH` or `_TRYCATCH` on, each part of a `TRY` block SHALL be a folding range, a hover on `TRY`,
`CATCH` or `FINALLY` SHALL show the word's reference text, and completion SHALL offer the block's words in the file's spelling. With the
extension off, completion SHALL NOT offer them.

#### Scenario: Folding
- **WHEN** a file with `$EXTENSIONS:TRYCATCH` holds a `TRY` block with two statements in each part
- **THEN** each part can be folded

#### Scenario: A hover
- **WHEN** the pointer is on the `CATCH` of that block
- **THEN** the hover shows the reference's text on `CATCH`

#### Scenario: A FINALLY part
- **WHEN** the block has a `FINALLY` part of two statements, and the pointer is on `FINALLY`
- **THEN** the part can be folded, and the hover shows the reference's text on `FINALLY`

### Requirement: A block's variables in completion
In a program of the edition `next`, `textDocument/completion` SHALL offer a variable that a block declares only while the
cursor is in that block. The variable that a `FOR` or `FOR EACH` line declares SHALL be offered only in its loop, in either
edition.

#### Scenario: Two blocks
- **WHEN** one loop declares `DIM first AS LONG`, a second loop `DIM second AS LONG`, and the cursor is in the second
- **THEN** `second` is offered and `first` is not

#### Scenario: A declared counter
- **WHEN** the cursor is below a loop `FOR i AS LONG = 1 TO 3 … NEXT`
- **THEN** `i` is not offered
