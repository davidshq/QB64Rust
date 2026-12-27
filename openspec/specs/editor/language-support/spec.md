# editor/language-support Specification

## Purpose
Makes VS Code recognise QB64 source files as one language, highlight them, and open them with the byte encoding
QB64 programs rely on, without any compiler installed.

## Requirements

### Requirement: Language registration
The extension SHALL register the language id `qb64rust` with display name "QB64" for files ending in `.bas`, `.bi`
and `.bm`. It SHALL NOT register the aliases `BASIC` or `QBasic`.

#### Scenario: Opening a .bas file
- **WHEN** the user opens `hello.bas` with no other BASIC extension installed
- **THEN** the editor's language mode is `qb64rust`

#### Scenario: Include file
- **WHEN** the user opens `lib.bi` or `lib.bm`
- **THEN** the editor's language mode is `qb64rust`

### Requirement: Syntax highlighting
The extension SHALL provide a TextMate grammar with scope name `source.qb64rust` that distinguishes comments,
string literals, numeric literals, keywords, metacommands, type suffixes and line labels/numbers.

#### Scenario: Comment forms
- **WHEN** a line contains `' text` or starts with `REM text` (any case)
- **THEN** the text from the comment marker to the end of the line is scoped as a comment

#### Scenario: Metacommand in a comment
- **WHEN** a line is `'$INCLUDE:'lib.bi'` or `$CONSOLE`
- **THEN** the metacommand is scoped differently from an ordinary comment

#### Scenario: Strings are not split by apostrophes
- **WHEN** a line is `PRINT "it's": x = 1`
- **THEN** `"it's"` is scoped as one string and `x = 1` is not scoped as a comment

#### Scenario: Case-insensitive keywords
- **WHEN** a keyword is written as `print`, `Print` or `PRINT`
- **THEN** all three receive the same keyword scope

### Requirement: Language configuration
The extension SHALL configure `'` as the line comment, `()` as brackets, `"` as an auto-closing pair, and folding
for `SUB`…`END SUB`, `FUNCTION`…`END FUNCTION` and `TYPE`…`END TYPE` blocks. These static folding markers SHALL
stay in place when the language server runs (spec `editor/language-server`), which adds the other blocks; the
outline view and go to definition come from the server only.

#### Scenario: Toggle comment
- **WHEN** the user runs Toggle Line Comment on `PRINT 1`
- **THEN** the line becomes `' PRINT 1`, or `'PRINT 1` per the editor's comment style

#### Scenario: Fold a SUB
- **WHEN** a file contains `SUB Foo` … `END SUB`
- **THEN** the editor offers a folding range covering the block, with or without the language server

#### Scenario: Fold a DO loop
- **WHEN** a file contains `DO` … `LOOP` and the language server is running
- **THEN** the editor offers a folding range covering the loop

### Requirement: CP437 default encoding
The extension SHALL set `files.encoding` to `cp437` as the default for the `qb64rust` language. A user or workspace
setting for that language SHALL take precedence.

#### Scenario: Byte round trip
- **WHEN** a `.bas` file containing bytes 128–255 inside a string literal is opened and saved without edits
- **THEN** the file's bytes are unchanged

#### Scenario: User override
- **WHEN** the user sets `"[qb64rust]": { "files.encoding": "utf8" }`
- **THEN** `.bas` files open as UTF-8

### Requirement: Spaces and tabs
The extension SHALL set `editor.insertSpaces` to `true` as the default for the `qb64rust` language, and SHALL not
change a file when it opens. When a QB64 file shown in an editor has a tab outside a string literal, the extension
SHALL say so once per file and session, unless `qb64rust.tabsNotice` is off. The notice SHALL offer to turn the
tabs into spaces, as the command `qb64rust.convertTabs` does: each tab outside a string literal becomes spaces up
to the next column that is a multiple of 4, as the QB64pe IDE turns tabs when it loads a file. A tab inside a
string literal SHALL stay, and so SHALL a tab in a `DATA` statement, from its first word to the end of the line;
the QB64pe IDE turns them too.

#### Scenario: A DATA statement keeps its tabs
- **WHEN** a line is a tab and `DATA a<tab>b`, and the user chooses "Turn Tabs into Spaces"
- **THEN** the line becomes four spaces and `DATA a<tab>b`

#### Scenario: A file with tabs
- **WHEN** a file whose first line is a tab and `PRINT "a<tab>b"` is shown, and the user chooses "Turn Tabs into
  Spaces"
- **THEN** the line becomes four spaces and `PRINT "a<tab>b"`, unsaved

### Requirement: Block snippets
The extension SHALL contribute snippets for `SUB`, `FUNCTION`, `SELECT CASE`, `TYPE`, `FOR`, `DO … LOOP UNTIL`,
`DO WHILE … LOOP`, a block `IF` and a block `IF` with `ELSE`, written with keywords in capitals. They are this
project's own (`AGENTS.md` working rule 3).

#### Scenario: Snippet compiles
- **WHEN** every snippet is inserted with its placeholders as given
- **THEN** the program compiles with `qb64rust` (`crates\driver\tests\it\snippets.rs`)

### Requirement: Highlighting of extension words
The grammar SHALL scope `$EXTENSIONS` as a metacommand, and `ENUM`, `_ENUM`, `END ENUM`, `END _ENUM`,
`MODULE`, `_MODULE`, `EXPORT`, `_EXPORT`, `IMPORT` and `_IMPORT` at the start of a statement as keywords, in
any letter case. `TRY`, `_TRY`, `CATCH`, `_CATCH`, `FINALLY`, `_FINALLY`, `END TRY` and `END _TRY` SHALL be scoped as
keywords where they are a whole statement. In an `IMPORT` line, `AS` and `FROM` SHALL be scoped as keywords. After `AS`, `LIST OF` and
`MAP OF` SHALL be scoped as keywords, and so SHALL each `LIST OF` and `MAP OF` that follows an `OF` or a
`TO` of such a type. An interpolated string `$"…"` SHALL be scoped as a string, with `""`, `{{` and `}}` as
escapes and the code in each pair of braces scoped as code. The grammar SHALL NOT read the extensions switch:
the words SHALL be scoped the same in every file.

#### Scenario: A block
- **WHEN** a file holds `$EXTENSIONS:ENUM`, `Enum Hue`, `Red` and `End Enum`
- **THEN** `$EXTENSIONS:ENUM` is scoped as a metacommand, and `Enum` and `End Enum` as keywords

#### Scenario: A variable named enum
- **WHEN** a line is `x = enum + 1`
- **THEN** `enum` is not scoped as a keyword

#### Scenario: A module's head
- **WHEN** a file holds `Module Words`, `Export Tidy, Pad` and `Import Lists As L`
- **THEN** `Module`, `Export`, `Import` and `As` are scoped as keywords

#### Scenario: A variable named import
- **WHEN** a line is `x = import + 1`
- **THEN** `import` is not scoped as a keyword

#### Scenario: A list and a map type
- **WHEN** a file holds `Dim names As List Of String` and `Dim index As Map Of String To List Of Long`
- **THEN** `List Of`, `Map Of` and the second `List Of` are scoped as keywords

#### Scenario: An array named map
- **WHEN** a line is `map(1, 2) = list + 1`
- **THEN** neither `map` nor `list` is scoped as a keyword

#### Scenario: An interpolated string
- **WHEN** a line is `PRINT $"say ""hi"" {LEN(a$)} {{n}}"`
- **THEN** the text is scoped as a string, `""`, `{{` and `}}` as escapes, and `LEN` as a function, not as a
  string

#### Scenario: A TRY block
- **WHEN** a file holds the lines `Try`, `Catch`, `Finally` and `End Try`
- **THEN** each is scoped as a keyword

#### Scenario: A variable named try
- **WHEN** a line is `try = 1`
- **THEN** `try` is not scoped as a keyword

#### Scenario: A variable named finally
- **WHEN** a line is `finally = 1`
- **THEN** `finally` is not scoped as a keyword

### Requirement: Help on the word at the cursor
The command "QB64: Open the Reference Page of the Word at the Cursor", bound to Shift+F1 in a QB64 editor and
listed in its right-click menu, SHALL ask the language server for the page of the word at the cursor
(`qb64rust/helpPage`) and open it in the browser. It SHALL link to the project's own website, never to the QB64pe
wiki (`DECISIONS.md` 2026-12-01). A word with no page SHALL open nothing and say so in the status bar; without the
language server the command SHALL say that it needs it. F1 SHALL stay VS Code's (the Command Palette), in a QB64
editor too (user, 2026-12-03).

#### Scenario: A built-in
- **WHEN** the cursor is on `LEFT$` and Shift+F1 is pressed
- **THEN** the page `docs/reference/left-str/` of the website opens in the browser

#### Scenario: A variable
- **WHEN** the cursor is on a variable `score` and Shift+F1 is pressed
- **THEN** nothing opens, and the status bar says the word has no page
