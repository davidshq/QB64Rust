# Design

## Context

Motivation: `proposal.md`, "Why". The user's rulings that bound the design:

- A language extension goes behind the switch, per file, one name per feature, with groups
  (`DECISIONS.md` 2026-11-11 and 2026-11-18; spec `compiler/extensions`).
- Modules are real syntax behind the switch, and a module file always requires its variables to be declared
  (2026-12-04).
- The answers to `studies\62` §10 (2026-12-06): a module is a whole file with no block form (6); an `EXPORT`
  list, with wrapping an old library decided after a prototype (7); names written `Words.Tidy`, or bare when
  the import line names them, with no wildcard; exported variables; top-level statements that run once
  before the main program, imported modules first; import cycles a compile error (8); new functions go into
  modules (9); modules first, with the bug `v83_c4` fixed before them (10).
- From `studies\62` §5.4, accepted on 2026-12-06 with the rest of the study's design: the file search of
  point 6 (beside the importing file, then the project's folder), `IMPORT Words FROM "path"`, `IMPORT Words
  AS W` (point 7), a module that sees only its own names (8), 40 characters per part of a name (11), the
  feature's name and words (13), the clash of a module's name with a variable's (14), and a whole-program
  compile (15).

**Seven points the rulings above left open, answered by the user on 2026-12-06** (`DECISIONS.md`). Each was
put with other languages' rules, Kemeny and Kurtz's eight rules and the panel's view:

1. `IMPORT` stands at the head of the main file or a module file, never in an included file (D2).
2. After `IMPORT Words AS W`, only `W.` names the module (D4).
3. A line has at most one `FROM`: `FROM "path"` names a file and `FROM Words` brings in names (D2).
4. A module file does not hold yet (D9): `$INCLUDE`, top-level labels and jumps, error handlers, `DATA` and
   program-wide metacommands. It may hold `DECLARE LIBRARY` (D14).
5. An exported procedure, variable or `TYPE` may not use a type the module hides (D6).
6. A module starts with the default types and `OPTION BASE 0`, whatever its importer holds (D5).
7. QuickBASIC's rule for a module's variables: only a `DIM SHARED` variable of the top level, or one a
   procedure names in its own `SHARED` statement, is seen by the module's procedures (D5).

**Claude's choices, not the user's,** that follow from point 7 and point 4:

- An exported variable must be declared `DIM SHARED` (D6). A plain `DIM` variable would otherwise be seen by
  other files' procedures but not by its own module's.
- A `DECLARE LIBRARY` path in a module is read from the module's file, not the main file (D14).

What the code does today, read for this design on 2026-12-06 (`studies\62` §9 had not read `sema`):

- **A dotted name is one token.** The lexer joins `Words.Tidy` into one `Ident` (`crates\syntax\src\lexer.rs`,
  "Dots join name parts"). A procedure may already have a dotted name: `FUNCTION Words.Tidy$` is legal QB64.
- **`sema`'s names are flat tables keyed by the name in capitals.** In `Checker`
  (`crates\sema\src\check\mod.rs`): `procs_by_name`, `types_by_name`, `consts_main` and `consts_local`,
  `enums_by_name`, `labels_by_name` (by body and name), and the `Scope` of the main module and of the
  procedure being checked (`vars`, `arrays`, `plain`, `array_plain`, keyed by name and type). Counted on
  2026-12-06: `procs_by_name` is named at 38 places, `types_by_name` at 7, `consts_main` at 8,
  `enums_by_name` at 5, `labels_by_name` at 7.
- **A dotted name is resolved in three places.** `Checker::dotted_any` (`check\places.rs`) reads a member
  access when the part before the first dot is a visible record variable. `Checker::call` (`check\expr.rs`)
  tries `proc_in_expr` before `dotted_call`, which is the cause of `v83_c4`: a FUNCTION `Words.Tidy` wins
  over the field `Tidy` of a local record `Words`. Enum members are resolved before variables (design D7 of
  `extensions-switch-enum`).
- **The code generator names everything by its BASIC name.** `proc_name` and `var_name` in
  `crates\codegen-cpp\src\names.rs` build C++ names from the name, and `c_ident` turns `.` into `__046__`. So
  a name `WORDS.TIDY` is already a valid C++ name, `FUNC_WORDS__046__TIDY`.
- **The main module's statements are `Program::stmts`** (`crates\sema\src\lib.rs`). The IR and the code
  generator run them as the program's start.
- **Files reach the parser through `Loader`** (`crates\syntax\src\program.rs`). Each file is a `Tree` of its
  own with its own extensions (`Tree::extensions`). `$USELIBRARY` already adds trees that are not includes,
  in an order the program keeps (`library_top`, `library_after_main`, `library_bottom`), which is the model
  for module trees. `FileLoader` in `crates\driver\src\lib.rs` implements `Loader`, and knows each file's
  project folder through `with_project`.
- **`OPTION _EXPLICIT` is one flag for the program,** `settings.explicit`, read in `check\decl.rs` (line 639).
- **Error handlers are labels of the main module**, named from any SUB (spec `language/error-handling`).
- **The build cache's key hashes the generated C++** (`program_inputs` in `crates\driver\src\build.rs`), so a
  module's text reaches it through the C++ with no change.
- **The suites build every program with `--no-settings`**, so a verification program cannot use the project
  folder's search. Programs with files beside them use a folder named after their family, as `v81_inc\` has.

## Goals / Non-Goals

**Goals:**

- A file with `MODULES` off compiles to the same C++ as before, byte for byte. No existing snapshot changes.
- The IR and the code generator need nothing new: a module's procedures, types and variables reach them as
  dotted names.
- A module can be read, checked and completed alone, since it sees no name of the program.
- Every refusal of the spec has a program, and each accepted form has a twin that fails with the switch off.

**Non-Goals:**

- Separate compilation, or a module interface file.
- Any change to `$INCLUDE` or `$USELIBRARY`.
- The project's dependencies as a place to search.

## Decisions

### D1. The feature: `crates\base\src\extensions.rs`

A row `Feature::Modules`, named `MODULES`, that adds words, in `FEATURES`, and in the group `QB64RUST`
beside `Feature::Enum`. The two-bit state of D1 of `extensions-switch-enum` gives the underscore spelling
with no new code. A new project has the group on, so it gets modules too (`crates\driver\src\init.rs` and
`vscode\src\newProject.ts` already write the group).

### D2. The three statements in the parser

- `crates\syntax\src\kind.rs`: `ModuleStmt`, `ExportStmt`, `ImportStmt`, `ImportItem`.
- `parser\mod.rs`, `word_statement`: at `MODULE`, `EXPORT` or `IMPORT` in the file's spelling, with the
  feature on, a new `parser\module.rs` parses the statement.
- **The forms of `IMPORT`.** `IMPORT name [AS alias] [FROM "path"]` imports a module. `IMPORT a, b FROM name`
  brings names in bare. After `FROM`, a string is a file and a name is a module, so the two uses of `FROM`
  that the earlier session raised are told apart by the next token. A second `FROM` is an error. A name
  followed by a string (`IMPORT PYTHON "pandas"`) is the error of "An import of another kind is refused",
  so that form stays free for `studies\53`.
- **The head of a file.** The parser already keeps a flag per file for whether it has taken a statement, for
  `$EXTENSIONS` (D3 of `extensions-switch-enum`). A second flag, "past the head", is set by the first
  statement that is not `MODULE`, `EXPORT` or `IMPORT`. `MODULE` after any statement, and `EXPORT` or
  `IMPORT` past the head, are the errors of the spec. `EXPORT` in a file with no `MODULE` is an error.
- **`IMPORT` in an included file.** The parser knows when it parses an included file (`Parser::include` in
  `parser\meta.rs`), so the error is given there. *Why:* a reader of the main file sees every import of the
  program at its top. *Alternative:* imports in an included file count for the program; a reader then has
  to open each include to know the names.
- **Reserved words.** As D4 of `extensions-switch-enum`: in a file with the feature on, an `Ident` whose name
  part is `MODULE`, `EXPORT` or `IMPORT` in the file's spelling is an error except where it is the form
  itself. `AS` is reserved already; `FROM` is not reserved, and is a word only in an `IMPORT` line.
- **With the feature off**, `IMPORT Words` parses as a call of a SUB `IMPORT`. In the place where `sema`
  reports a call of an undefined SUB (`check\proc.rs`, the function D6 of `extensions-switch-enum` named),
  the names `MODULE`, `EXPORT` and `IMPORT` and their underscore forms get the message that names
  `$EXTENSIONS:MODULES`, as `ENUM` does.
- `ast.rs`: `ModuleStmt`, `ExportStmt`, `ImportStmt` with accessors for the names, the alias, the path and
  the items.
- **What QB64pe does with each form**, recorded 2026-12-06 (`verification\v84_a1`–`a4`): each is "Syntax
  error" at its own line. `$EXTENSIONS:MODULES` on line 1 is rejected at line 1, as `$EXTENSIONS:ENUM` is
  (`v81_a1`). `MODULE Words`, `EXPORT Tidy, Pad` and `IMPORT Words`, each alone with no switch line, are
  rejected at their line, not read as calls of a SUB. So with the feature off, QB64Rust's error at the same
  line agrees with QB64pe, and `a1` becomes a program judged by a reviewed output once the feature exists
  (task 2.1).

### D3. Module trees: loading, the import graph and its order

- **A new `Loader` method,** `load_module(map, from, name, path) -> Result<FileId, ModuleLoadError>`. With a
  path, it reads it from `from`'s folder. With none, it lists `from`'s folder, then the project folder of
  `from` (known from `with_project`), and takes the file whose name, letter case ignored, is `<name>.bas`.
  Two matches in one folder are an error that names both. The error for none names each folder searched. A
  loader with no disk, such as a test's, finds none by default.
- **In `crates\syntax\src\program.rs`**, after the main file and its includes are parsed, each `ImportStmt`
  of a tree that may import (the main file's, and each module tree's) is resolved. A module file is parsed
  once, with its own `Parser` and its project's default extensions, as a file is. Its first statement must
  be `MODULE` with the imported name, or the error of "Finding the module's file" stands at the `IMPORT`.
- `ParsedProgram` gets `modules: Vec<ModuleTree>`, each with its name, its tree, its alias and bare imports
  as written, and the modules it imports; and `module_order: Vec<usize>`. The order is the depth-first
  post-order of "A module's statements run before the main program": for each `IMPORT` line in order, the
  imported module's own imports first, then the module, each once. `is_auto_tree` stays false for a module
  tree, since it is the user's file.
- **Cycles** are found in the same walk, by a stack of the modules being visited. The error stands at the
  `IMPORT` line that closes the cycle and names the stack from the module it reaches again.
- **The precompiler.** A module tree is parsed with the predefined flags only (`WIN`, `LINUX`, `32BIT`,
  …): a `$LET` of the program does not reach it, and one of the module covers the module. *Why:* a module
  that changes with the program's flags cannot be read alone. As built: `parse_round` (`program.rs`) calls
  `load_modules` (`crates\syntax\src\modules.rs`) after the main file and its includes, and each module file
  starts from `PpState::with_flags` of the round's flags, the state a round's first line has.
- **A module file as the main file.** When tree 0 starts with `MODULE`, the build stops with the error of "A
  module file is not a program" (`crates\driver`, where the check's result is turned into a build). The
  language server reads such a file as a module (D10).

### D4. A module's names in `sema`: qualified names behind one lookup layer

Each name a module declares is entered in the existing tables under its qualified name in capitals:
`FUNCTION Tidy$` of `Words` is `WORDS.TIDY` in `procs_by_name`, `TYPE Rec` is `WORDS.REC` in
`types_by_name`, a top-level `DIM calls AS LONG` is the variable `WORDS.CALLS` of the main scope. A local of a
module's procedure keeps its plain name, since its C++ name already holds the procedure's.

A new `crates\sema\src\check\modules.rs` holds the module context of the file being checked:

- `cur_module: Option<ModuleId>`, set while a module's tree is checked;
- per namespace (the program, or each module): the aliases it imports (`WORDS` or `W` -> module), and its
  bare imports (`TIDY` -> module and name);
- per module: its exports, a set of names in capitals with their kinds.

Every lookup of a procedure, a type, a constant, an enum or a variable goes through one function of
`modules.rs`, `qualify`, which turns the name as written into the key of the tables:

- in a module, a plain name `Tidy` is `WORDS.TIDY`; in a procedure, a variable is looked up as the main
  module's variables are today, with `WORDS.TIDY` in place of `TIDY`: the procedure sees it only when it is
  `DIM SHARED` or named in the procedure's `SHARED` statement (D5);
- in any namespace, `W.rest` where `W` is an imported alias is the module's `rest`, after the export check;
  the part of `rest` after its first dot goes on to the member or field rule;
- in the main program, a bare import's name is its module's qualified name;
- any other name is looked up as today. In a module nothing falls back to the program's names, so the
  program's names are never seen there.

The places that read the tables today call `qualify` first. The task routes them through a few helpers in
`modules.rs` rather than editing each call site, and names every site it changes.

*Why qualified names:* the code generator, the IR, the debugger, the traces and coverage already handle
dotted names, and need nothing new. The clash rule (D7) makes the qualified key unique: no name of the
program may start with an imported module's name and a dot.

*Alternative:* a table per module in `sema`, with a `ModuleId` in every key. Each of the tables above would
change type, and the code generator would need a module's prefix in every C++ name.

**As built (task 3.1, Claude's choice, 2026-12-06).** No lookup goes through `qualify`; no call site changed.
Each namespace, the program or one module, has its own set of the name tables (`Names` in
`crates\sema\src\check\modules.rs`: the procedures, types, enums, constants, the main scope's variables and
arrays, the shared plain names, and the explicit flags). The checker holds the set of the namespace it checks,
and `enter_namespace` swaps it for another's. So a module's tables hold its names plainly (`TIDY`), and a module
sees nothing of the program's. `enter_imported` copies each name of an imported module into the importer's
tables under `WORDS.` and the name, with the same procedure, variable, type or constant behind it. The copy is
made again before the importer's pass 2, since a module's top-level `DIM` and `CONST` are entered in its pass 2.
`qualify_made` puts `WORDS.` before the name of each procedure and main-scope variable made while the module
was checked, so the C++ names of two modules' `Tidy` differ. The type of `_MEM` is carried from one set to the
next, one for the whole program. *Why:* the result is the same as the qualified keys above, while the more than
90 places that read the tables stay as they are. Task 3.2 copies only the exported names; task 3.3 adds the
alias and the bare names to the same copy.

**After `IMPORT Words AS W`,** only `W` is an alias of the module: `Words.` is the error "not imported". This
is Python's `import x as y` (Python's tutorial, "6. Modules", read as a search extract on 2026-12-04, [P3] of
`studies\62`).

**How a name is shown.** A procedure's `Proc::name` holds its name as declared. The task makes the debugger,
the call trace and runtime messages show `Words.Tidy` in the module's spelling, and checks each with the
programs of D12.

*As built (task 3.8):* `qualify_made` writes a procedure's prefix as the `MODULE` line spells it
(`Words.TIDY`), and `qb64rust_base::declared_procedure_name`, which the call trace and the debug adapter's
stack both use, puts that prefix before the name the header declares: `FUNCTION Words.Tidy$`. The C++ name
follows (`FUNC_Words__046__TIDY`), and the value trace names the procedure `Words.TIDY`. A variable's prefix
stays in capitals, since the debug adapter compares variable names in capitals. Without the call trace, a
runtime error in a module names the module's file (`Line: 7 (in words.bas)`), as one in an included file
does; the call stack names the procedure. The CLI tests are `module_program_other_builds` (coverage, both
traces, the error's stack and `lldb`) and `module_program_on_the_wasm_target` in `crates\driver\tests\it\cli.rs`.
The same program, as a window program, printed `[a] 42` in one run of `tools\wasm\browser.mjs`.

### D5. A module's top level

- **Pass 1** (`declare_types`, `declare_enums`, the procedure declarations) runs over each module tree as
  well as over the program's trees, with `cur_module` set, so every module's names are known before any
  body is checked.
- **Pass 2** checks each module's tree in `module_order`, then the program's trees. The statements of a
  module's top level are appended to `Program::stmts` in that order, before the main program's. So they run
  once, first, and the IR and code generator see one main body as today. As built: they stand after the main
  file's leading `$CONSOLE:ONLY` statements, since each of those selects the console where it stands; without
  that, a module's `PRINT` went to the window of a console-only program.
- **The defaults** are saved and set at the start of each module's walk and restored after it: the default
  type table of the `DEFINT` family, `OPTION BASE`, and the explicit flag, which is always on in a module
  (2026-12-04). `settings.explicit` becomes a field of the walk's state per file kind; the task names it.
- **A module's variables follow the main module's rule** (user, 2026-12-06, point 7). A `DIM SHARED`
  variable of the module's top level is seen by every procedure of the module. A plain `DIM` variable
  belongs to the top level only, unless a procedure names it in its own `SHARED` statement. The checker's
  existing shared flag of the main `Scope` does this with no new code; only the key is qualified (D4). *Why:*
  one rule for the main module and a module; an old library's `DIM SHARED` lines keep their meaning; and
  since a module requires declarations, a moved SUB that uses an undeclared name the top level also
  declares gets an error, not the top level's variable. As built (task 3.5): that error names the top-level
  `DIM` line (`module_top_variable`). As in the main module, `SHARED count` without `AS` names a `SINGLE`
  (measured, `v14_shared_plain_typed`), so a module writes `SHARED count AS LONG` for a `LONG`; the error
  for the line without `AS` says so (`module_shared_type`).

### D6. The `EXPORT` list

`check\modules.rs`, after pass 1: each name of each `EXPORT` line is looked up among the module's own
names: its procedures, constants, types, enums and top-level variables. An unknown name, a second export of
a name, a procedure's local, and a top-level variable declared without `SHARED` are the errors of "The
EXPORT list". The exports of a module are known before any file that imports it is checked.

The export of a type is checked in the same place: for each exported procedure, its parameters' and
result's types; for each exported variable, its type; for each exported `TYPE`, its members' types. A type
of the module that is not exported is the error of "An export's types are exported too". *Why:* otherwise
the importer could hold a value whose type it cannot name.

As built (task 3.2): the names of the list are read before pass 1 (`collect_exports`), and only they are copied
into an importer's tables. A module's top-level `DIM` and `CONST` are entered in its pass 2, so the list is
checked after the module's pass 2 (`check_exports`). The types of exported procedures and `TYPE` blocks are
checked after its pass 1 (`check_export_types`). A use of a hidden name is found where each statement, block
header and procedure header is checked: a word `Words.x` whose `Words` stands for an imported module and whose
`x` the module does not export (`hidden_names`). A name the module does not have at all gets "the module `Words`
has no `x`".

### D7. A module's name against the other names

Where the checker makes a variable, an array, a constant, a procedure, a type, an enum or a label, it already
looks the name up in `enums_by_name`, whole and up to its first dot (D7 of `extensions-switch-enum`). The same
place looks the name up among the aliases of the namespace, and in a module, the module's own name. A match
is the error of "A module's name clashes with no other name", which names the `IMPORT` line.

So the dot never has to choose. Before a dot stands a visible variable, an enum or a module, and at most one
of them can have that name. In a file with `MODULES` off, the dot keeps QB64pe's rules as measured.

As built (task 3.4): `module_name_taken` runs where `enum_name_taken` runs (variables, constants, procedures,
labels) and where a `TYPE` and an `ENUM` are declared. The check of hidden names leaves out the name a
statement declares, so a declaration gets this error, which names the `IMPORT` line. "A file without the
feature" is shown by the twins `v84_b2`, `b4`, `c3`, `c5` and `c7`: dotted SUB, FUNCTION and variable names in
plain QB64, each passing against QB64pe's recording.

### D8. Names imported bare

An `IMPORT a, b FROM Words` line enters each name in the namespace's bare imports, after the export check.
The program's own definition of the same name, found in pass 1, and a second import of it, are the errors of
"Names imported bare". The line also imports the module, so `Words.` names it in that file. A bare name is a
reference to the module's declaration for the editor (D10).

As built (task 3.3, Claude's choices): `enter_imports` reads a file's `IMPORT` lines before its pass 1. The
file's own definitions are found from its statements (SUBs, FUNCTIONs, `TYPE`s, `ENUM`s, `CONST`s), so the
error of "The program's own name" stands at the `IMPORT` line before the program's own declaration is entered.
A bare line names no file, so when a whole line of the same file imports the module from a named file, the
bare line takes that file (`IMPORT Words FROM "lib/words.bas"`, then `IMPORT Tidy FROM Words`). `Words.` for a
module of the program that the file does not import is "`Words` is not imported in this file"; after `IMPORT
Words AS W` it is "this file imports `Words` as `W`". A module no file of the program imports is unknown, so
its name before a dot is read as QB64pe reads a dotted name.

### D9. What a module file does not hold yet

Each is an error with one message form, "modules do not support … yet", given where the checker meets the
statement while `cur_module` is set, or in the parser where the parser knows (the `$INCLUDE` line). Each has
a reason:

- **`$INCLUDE`:** whether an included library's names become the module's hidden names is decided after a
  prototype (question 7). Refusing it now leaves both answers open.
- **A label, a line number, `GOTO`, `GOSUB`, `RETURN`, `ON … GOTO`, `ON … GOSUB`, `END`, `SYSTEM` or `STOP`
  at the top level:** a module's top level becomes the start of the program's main body (D5). `END` there
  would end the program before the main program runs, and a label there could be reached by falling into it.
  Inside a module's procedures, labels and jumps work as today.
- **`ON ERROR` and `RESUME`:** a handler is a label of the main module (spec `language/error-handling`), and a
  module may not have one at its top level, nor see the program's. Error handling in a module waits for
  `TRY`/`CATCH`, which `studies\62` §7 names as a later extension.
- **`DATA`, `READ` and `RESTORE`:** the program has one data pointer over every `DATA` item in file order
  (`Program::data`). A module's items would join that order and its `READ`s would read the program's.
- **`COMMON` and `CHAIN`:** they are about the whole program.
- **A metacommand that sets something for the whole program:** `$CONSOLE`, `$SCREENHIDE`, `$SCREENSHOW`,
  `$RESIZE`, `$EXEICON`, `$VERSIONINFO`, `$COLOR`, `$USELIBRARY`, `$CHECKING` and the like. The task builds
  the full list from the branches of `Checker::meta` and gives each one a program. Metacommands that cover
  the file, such as `$EXTENSIONS` and `'$ENCODING`, stay allowed.

  *As built (task 3.6):* the list, from the branches of `Checker::meta`, is `$CONSOLE` (with `:ONLY`),
  `$SCREENHIDE`, `$SCREENSHOW`, `$RESIZE`, `$EXEICON`, `$VERSIONINFO`, `$COLOR`, `$CHECKING`, `$EMBED`,
  `$ASSERTS` (with `:CONSOLE`), `$DEBUG`, `$UNSTABLE` and `$ERRORLOCATION` (`program_wide_meta` in
  `modules.rs`). `$USELIBRARY` and `$INCLUDE` are refused by the parser, which then does not read their files
  (`parser\meta.rs`). Still allowed: the preprocessor's lines (`$IF`, `$LET`, `$ERROR`), `$INCLUDEONCE`,
  `$EXTENSIONS`, and the comment metacommands `'$DYNAMIC` and `'$STATIC`, which act on the lines after them.
  `$MIDISOUNDFONT:` and `$NOPREFIX` keep the errors they have everywhere. `CHAIN` is a call in the syntax
  tree, so the check reads the statement's first word. The frontend snapshots are `module_top_jumps_errors`,
  `module_whole_program_errors`, `module_meta_errors` and `module_include_errors`; `verification\v84_d5`
  shows labels, `GOTO` and `GOSUB` in a module's SUB.

Each is a `SOMEDAY.md` row, to be loosened when someone needs it. `DECLARE LIBRARY` was on this list in the
first version; the user allowed it (D14).

### D14. `DECLARE LIBRARY` in a module

The user allowed it on 2026-12-06 (point 4), so that a module can wrap a C library.

- **Names.** `Checker::declare_external` (`crates\sema\src\check\library.rs`) enters the procedure in
  `procs_by_name` under its name. In a module that key goes through `qualify`, so `FUNCTION add&` of a block
  in module `Calc` is `CALC.ADD`. Its `External::c_name` is still read from the name's token or its `ALIAS`
  (`c_name`, same file), so the C call is unchanged: `add`, not `CALC.ADD`.
- **Hiding.** A declared procedure is one of the module's names, so D6 and "What a module hides" cover it:
  hidden unless the `EXPORT` list names it, and its parameters' types checked as any export's.
- **The library's path.** A path in `DECLARE LIBRARY "lib/calc"` is read from the module's file's folder
  (Claude's choice). *Why:* a module can be read and moved with the files beside it. The task reads where
  `library.rs` and `crates\driver` resolve a path today and names the place it changes.
- **One C function in two modules.** Two modules may declare the same C name under their own BASIC names.
  The task checks that the generated C++ is valid then (one prototype, or two that agree), with one program.
- **What stays refused:** `$USELIBRARY`, a program-wide metacommand (D9).

*As built (task 3.7):* no change to `declare_external` or the driver was needed. A module's tables are its
own (D4, as built), so the procedure is entered as `ADD` in module `Calc`'s table, and `qualify_made` renames
it `CALC.ADD` with the module's other procedures; `External::c_name` stays `add`. The driver already reads a
block's path from the folder of the file the block stands in (`fe.folders` of the block's span, in
`crates\driver\src\library.rs`, `resolve`), and a module file is one the loader read. The export check of
D6 now reads a library block's procedures too (`check_export_types`). `verification\v84_e1`–`e4` and the
frontend snapshots `module_hidden_c_function_errors` and `module_c_function_types_errors` show it; in `e4`
two modules declare `add&` from one guarded header, and the C++ compiles.

*Alternative:* keep it refused until its own change. The panel recommended allowing it 5 to 1: wrapping a C
library is how much of the QB64 community's library code is written, and the design is small.

### D10. Symbols and the editor

- `crates\sema\src\symbols.rs`: `SymbolKind::Module(ModuleId)`. A use `Words.Tidy$` is one token and gives
  two references, the part before the dot for the module and the part after it for the export, as
  `Hue.Red` does. A bare import's name gives a reference for the export. Every arm of a `match` over
  `SymbolKind` gets the new kind: `crates\driver\src\hover.rs`, `cpp_errors.rs`, `library.rs` and
  `crates\format\src\fmt.rs`, as D9 of `extensions-switch-enum` listed.
- **A module opened alone.** The language server's program of a document (`crates\lsp\src\owner.rs`) takes
  a document that starts with `MODULE` as its own program. It is checked with tree 0 as the module, and
  `sema` is told not to give the error of "A module file is not a program". A module file is never the
  included file of a program, since no program includes it.
- **Completion** (`crates\lsp\src\completion.rs`): after an alias and a dot, the module's exports, read from
  the module tree's `EXPORT` lines through the index (`index.rs`), which reads the parser's trees. After
  `IMPORT` and `FROM`, the modules the loader's search would find. The words come from `Tree::extensions`.
- **Hover, definition, references and rename** use the symbols across files, as they do for an included
  file. Rename of an export edits its `EXPORT` entry and each bare `IMPORT` item as references. Rename of a
  module's name is refused (`rename.rs`), since it is also the file's name.
- `crates\dap`: nothing new is expected; a module's variable shows under its qualified name. The task checks
  it with one program.
- `vscode\syntaxes\qb64rust.tmLanguage.json`: the patterns of spec `editor/language-support`.

*As built (task 4.2):*
- **A module opened alone** needed no change in `owner.rs` or `sema`. The error "is a module, not a
  program" is given by the driver's build only (`crates\driver\src\lib.rs`), never by the server's check.
- **References.** `Checker::flush_names` trims a qualified use's reference to the part after the dot
  (`after_module_prefix` in `modules.rs`), so a rename edits `Tidy$` in `Words.Tidy$`.
- **The index** has `SymbolIndex::modules`: each module's name and alias, with its file and the entries of
  its exports.
- **Completion.** A name declared in another module's file is offered only where a use of it stands not after
  a dot, which is a bare import. After `IMPORT` and `FROM`, the `.bas` files of the document's folder and of the
  settings file's folder are read, and those whose first statement is a `MODULE` line are offered by that
  line's name.
- **Hover** of a module's name declared in a module's file says "In module `Words`." where the main
  module's name says "In the main module."
- **Rename.** An alias may be renamed, since it is no file's name. Only a module's own name is refused.
- **Tests:** `module_*` in `crates\driver\tests\it\language_features.rs`, and
  `a_module_from_an_open_document` in `crates\lsp\tests\it\features.rs`. The debug adapter was not checked
  with a module program here; task 3.8 stepped one in lldb.

### D11. The formatter

As D10 of `extensions-switch-enum`: the words of the statements are in the extension's table in
`crates\format\src\lay.rs`, written as keywords only for tokens of a `ModuleStmt`, `ExportStmt` or
`ImportStmt`. `crates\format\src\stmt\decl.rs` writes the three statements. The spelling of a module's name
and of an export comes from the symbols, as the spelling of an enum's members does. Format corpus files with
modules have no oracle, as enum files have none.

*As built (task 4.1):* the symbol `SymbolKind::Module` of D10 was added here, since the formatter spells a
name part by its symbol (`Fmt::name`). A module's name is defined by its `MODULE` line, an alias by its
`IMPORT … AS` line, and each is a symbol of its own (`Program::module_names`), so `L.Last$` takes the alias's
spelling and not the module's. References: the module's name in an `IMPORT` line, and the part before the dot
of each qualified use whose export exists (`hidden_names`, recorded once, though pass 1 and pass 2 both read
a procedure header). An `EXPORT` entry and a bare `IMPORT` item refer to the name they export. The layout is
`Fmt::module_line` in `stmt\decl.rs`. The test is `format_module_lines` in `crates\driver\tests\it\cli.rs`.
A module file formatted alone is checked as a program, so its `EXPORT` names keep their spelling as written;
task 4.2 makes a module file its own program.

### D12. Tests without a QB64pe recording

- **The family `v84`.** `qb64pe.exe` records each program once, as rejected. Our reviewed outputs go to
  `tests\verification\diverged\`, each against the spec scenario it shows, with its `divergences\` file and
  its line on `pass.list`. Each program has its own `$EXTENSIONS` line, since the suites build with
  `--no-settings`. Module files stand in `verification\v84_mod\`, and programs name them with `FROM
  "v84_mod/…"`, since the project folder is not searched without settings.
- **Twins in plain QB64** (`studies\62` §6). A module with no hidden state has a twin that writes each
  export as a dotted name in one file: `FUNCTION Words.Tidy$`, `CONST Words.Sides`. QB64pe records the twin,
  and the module program must print the same. The order of top-level statements has a twin whose
  statements stand in the expected order.
- **Every refusal has a program**, written from the spec's list, not from the code: each scenario of "What
  a module hides", "What a module file does not hold yet", "No import cycle", "A module sees only its own
  names" and the clash rule, as frontend snapshots (`tests\frontend\module_*.bas`). A frontend test that
  needs a module file uses a folder beside it; the task reads how `tests\frontend` runs a program with an
  include and follows it.
- **Off is shown too.** Each accepted form has a frontend program without its `$EXTENSIONS` line, whose
  snapshot holds the error.
- **The file search** is shown by CLI tests in `crates\driver\tests\it` with temporary folders: beside the
  file, the project's folder, a named file, not found, two files that match on Linux (a test that runs on
  Linux only), another module's name and a file that is no module.
- **The tools.** One module program built with `--coverage`, with the value trace, with the call trace,
  stepped in a debugger test, and built for wasm.
- **The existing snapshots are the regression test** of the first goal: none may change.

### D13. The bug `v83_c4` first

In `Checker::call` (`check\expr.rs`), a call node whose name's part before the first dot is a record
variable visible in the procedure's own scope is read as a member access before a procedure of that dotted
name is looked up. The same order goes into the place where a `NameRef` is resolved. The rule is held to
`verification\v83_c4`, which QB64pe recorded. `v83_c1` and `v83_c2`, where QB64pe rejects and QB64Rust
compiles, are not touched by this fix and stay in `STATUS.md`.

This task stands first so that the dotted-name code is right before D4 changes it. It is a fix of QB64pe's
behavior and could also be committed alone.

## Risks / Trade-offs

- [The lookup layer misses a place that reads a table] → A module name would then resolve to a program
  name, or fail. The tests of "A module sees only its own names" cover each kind of name, and each kind is
  used from inside a module and from outside it in the `v84` programs.
- [A program's name may already start with a module's name and a dot] → The clash rule refuses it only in
  a file that imports the module, so no existing program changes. The error names the import.
- [Top-level statements run code the `IMPORT` line does not show] → `..\language-history\LESSONS.md` warns
  about hidden behavior, and the panel split 5 to 4 on it. It is the user's ruling; the reference chapter
  says plainly what runs and when.
- [The first version refuses much in a module: includes, handlers, `DATA`] → Each refusal
  gives a clear message and is a `SOMEDAY.md` row. Each can be allowed later without breaking a program.
- [A library author cannot handle errors inside a module] → Named in the reference chapter. `TRY`/`CATCH` is
  the planned answer. An author can still check values before an error would happen.
- [The language server must load module files the editor has not opened] → It already loads included files
  from disk; the module loader is the same `FileLoader`.
- [A module file of an old program happens to start with a `MODULE` SUB call] → With the feature off, it is a
  SUB call as today. Only a file with `MODULES` on is a module.

## Migration Plan

Nothing to migrate: every program without `MODULES` compiles as before. A library that wants to become a
module drops its name prefixes, adds `MODULE` and `EXPORT`, declares its variables (its `DIM SHARED` lines
stay as they are), moves its setup code to
its top level, and takes out what D9 refuses. Its users replace `$INCLUDE` with `IMPORT` and write
`Words.Tidy$` where they wrote `WORDS_Tidy$`.
