# 48. Language features: Python, C/C++, Rust, Go, JavaScript and QB64Rust

Written 2026-11-11, at the user's request for a table of the features of leading languages beside QB64Rust's.
Sections 1 to 3 are a reference table. Section 4 weighs adding each missing feature, and
section 5 gives the order decided. The gaps it shows are discussed in `studies\47` section 6.
Language extensions are allowed behind a switch (user, `DECISIONS.md` 2026-11-11).
The parts about what is built (the web target, enums, lists and maps, modules, macOS, string interpolation,
`TRY`/`CATCH`, Unicode strings, the package manager) are in
`archive\48-language-feature-comparison-completed.md`.

**Sources.** The QB64Rust column comes from `STATUS.md`, the spec index in `crates\README.md` ("What the
compiler supports") and `studies\47`. The other columns come from Claude's general knowledge, not from a search
or from reading the languages' documents. Check a cell before relying on it. Section 7, added 2026-11-16,
was checked against the sources it names, and so was the C/C++ cell of the "Metaprogramming" row. The "Several
results" row comes from `studies\64`.

QB64Rust implements the QB64pe 4.7.0 dialect, and adds extensions that a file turns on with `$EXTENSIONS`
or that `edition = "next"` turns on together. Its column names the extension where a feature needs one. Without
them, its column is also QB64pe's for the language table; it differs from QB64pe's in the tooling table.

The first column of both tables marks where `next`, with every extension on, differs from the other five:

- 🟦 **Missing**: at least three of the five have it, and `next` does not.
- 🟨 **Partial**: `next` has a smaller form than at least three of the five.
- 🟪 **Ahead**: `next` has it, and most of the five do not.
- 🟩 **Parity**: `next` has about what most of the five have, or the five differ too much for a gap either way.

## 1. Language

| | Feature | Python | C / C++ | Rust | Go | JavaScript | QB64Rust |
|---|---|---|---|---|---|---|---|
| 🟩 | Typing | Dynamic, optional hints | Static | Static, inferred | Static, inferred | Dynamic | Static; type suffixes (`%`, `&`, `$`); variables implicit unless `OPTION _EXPLICIT`, a module file or `edition = "next"`, where each declaration also names its type |
| 🟩 | Execution | Bytecode interpreter | Compiled to native | Compiled to native | Compiled to native | JIT | Compiled to native, through C++ and libqb |
| 🟩 | Memory | Reference counts and GC | Manual; RAII in C++ | Ownership and borrowing | GC | GC | Runtime-managed strings and arrays; manual `_MEM` blocks; shared records (extension `REFTYPES`) are freed when nothing reaches them, circles too |
| 🟩 | Null / memory safety | Safe; `None` errors at run time | Unsafe | Safe by default, `Option` | Safe; nil panics | Safe; `undefined` errors | A shared record may be `NOTHING` only where declared `OR NOTHING`, and must be tested before use; arrays and `_MEM` blocks are checked at run time ("Memory region out of range") unless `$CHECKING:OFF` |
| 🟩 | Error handling | `try`/`except` | Return codes; exceptions in C++ | `Result`, `?`, panics | Error values, `panic`/`recover` | `try`/`catch` | `TRY … CATCH … FINALLY … END TRY` (extension `TRYCATCH`); `ON ERROR GOTO` and `RESUME`, which `next` leaves out; `ERR`, `ERL` |
| 🟩 | Records | Classes, dataclasses | `struct`; classes in C++ | `struct` | `struct` | Objects, classes | `TYPE`, copied by `=`; `REF TYPE`, shared (extension `REFTYPES`); no methods |
| 🟦 | Methods / OOP | Classes, inheritance | C++ only | Traits and `impl`, no inheritance | Methods, interfaces, embedding | Prototypes, classes | None |
| 🟨 | Enums / sum types | `Enum`; unions by hints | `enum`; `std::variant` | `enum` with data | `iota` constants | None | `ENUM … END ENUM` (extension `ENUM`): a checked type of its own, whose members `PRINT` shows by name and `FOR EACH` walks; no data |
| 🟦 | Generics | Duck typing, generic hints | Templates (C++) | Generics with trait bounds | Generics since 1.18 | Not needed (dynamic) | None; `LIST OF` and `MAP OF` take an element type |
| 🟦 | Functions as values, closures | Yes | Function pointers; lambdas in C++ | Yes | Yes | Yes | No |
| 🟦 | Default / optional parameters | Yes, and keyword arguments | C++ only | No | No | Yes | No. Arguments pass by reference by default; with the extension `PARAMS` each is a copy, and `BYREF` shares one |
| 🟩 | Several results | A tuple: `q, r = f()` | A struct; `auto [q, r] = …` in C++ | A tuple: `let (q, r) = …` | Yes: `q, r := f()` | An array: `const [q, r] = f()` | `RETURNS (q AS LONG, r AS LONG)`, taken by `q, r = f(17, 5)` (extension `RETURNVALUE`) |
| 🟦 | Operator overloading | Yes | C++ only | Through traits | No | No | No |
| 🟩 | Pattern matching | `match` since 3.10 | `switch` | `match`, exhaustive | `switch`, type switch | `switch` | `SELECT CASE` with ranges and `IS` |
| 🟨 | Built-in collections | List, dict, set, tuple | Arrays; STL in C++ | `Vec`, `HashMap` in std | Slices, maps | Array, Map, Set | Arrays: multi-dimensional, any lower bound, `REDIM _PRESERVE`. `LIST OF` and `MAP OF` (extension `COLLECTIONS`): values copied on assignment, maps in insertion order, `FOR EACH` |
| 🟩 | Strings | Unicode | Bytes; `std::string` | UTF-8 | UTF-8 bytes | UTF-16 | Bytes in CP437, or UTF-8 with `$STRINGS:UTF8` or `edition = "next"`; `STRING * n` fixed length |
| 🟩 | String interpolation | f-strings | `std::format` (C++20) | `format!` | `Sprintf` | Template literals | `$"{n} items"` (extension `INTERPOLATION`); `PRINT USING` |
| 🟩 | Modules / namespaces | Modules, packages | Headers; namespaces and modules in C++ | Crates, modules | Packages | ES modules | Module files with `MODULE` and `EXPORT`, brought in by `IMPORT` (extension `MODULES`); otherwise `$INCLUDE` and one global namespace. One compilation unit either way |
| 🟦 | Concurrency | Threads, `asyncio` | Threads; coroutines in C++20 | Threads, `async`, checked by `Send`/`Sync` | Goroutines, channels | Event loop, `async`, workers | None; `ON TIMER` and `ON KEY` events |
| 🟨 | Metaprogramming | Decorators, metaclasses | Preprocessor; templates, `constexpr`; static reflection in the approved C++26 draft, which is not yet a published standard (section 7.4) | Macros, `const fn` | `go generate`, reflection | `Proxy`, `Reflect` | `$IF` / `$LET` precompiler |
| 🟩 | C interop | `ctypes`, C API | Native | `extern "C"` | cgo | Native addons, WebAssembly | `DECLARE LIBRARY` |
| 🟩 | `GOTO` | No | Yes | No | Yes | No | Yes, with `GOSUB` and line numbers; `next` has no `GOSUB`, and no `GOTO` into a block |
| 🟪 | Graphics, sound, input in the language | No (libraries) | No | No | No | Browser APIs | Yes: `SCREEN`, `LINE`, `_LOADIMAGE`, `PLAY`, `_SNDOPEN`, mouse, fonts, OpenGL |

## 2. Tooling

| | Feature | Python | C / C++ | Rust | Go | JavaScript | QB64Rust |
|---|---|---|---|---|---|---|---|
| 🟨 | Package manager | pip | None standard (vcpkg, Conan) | Cargo | Go modules | npm | Built in: `[dependencies]` in `qb64rust.toml`, `qb64rust.lock` and `qb64rust fetch`; no central registry |
| 🟩 | Formatter | Black, Ruff | clang-format | rustfmt | gofmt | Prettier | Built in (`-y`, and in the editor) |
| 🟩 | Language server | Pyright | clangd | rust-analyzer | gopls | tsserver | Built in |
| 🟩 | Debugger | pdb, debugpy | gdb, lldb | gdb, lldb | Delve | Browser and Node tools | By BASIC line, in VS Code |
| 🟩 | Unit tests | `unittest`, pytest | Libraries | Built in | Built in | Libraries; `node:test` | Built in (`qb64rust test`) |
| 🟩 | Coverage | coverage.py | gcov, llvm-cov | llvm-cov | Built in | c8, Istanbul | Built in (`--coverage`) |
| 🟩 | Lints | Ruff, Pylint | clang-tidy | Clippy | `go vet` | ESLint | 17 lints: 13 of our own and QB64pe's 4 warnings |
| 🟨 | Platforms | Nearly all | Nearly all | Many | Many | Browser and server | Windows x64, Linux x64, macOS on Apple silicon |
| 🟩 | Web target | Pyodide | Emscripten | WebAssembly | WebAssembly | Native | WebAssembly, through Emscripten (`--target wasm`) |

## 3. What stands out

- **Biggest language gaps:** closures, methods on types and default parameters. Every one would be an extension.
- **Where QB64Rust is ahead:** graphics, sound and input are part of the language. The formatter, language
  server, debugger, tests, coverage and lints ship with the compiler, as they do with Go and Rust.
- **Tooling gaps:** no ARM Linux or ARM Windows build.

## 4. The missing features, one by one

Written 2026-11-11, in answer to the user. Each missing feature is weighed below: 
  - worth adding in a small form (4.2), 
  - waiting on other work (4.3), 
  - or not worth it (4.4). 

A claim that names a file, a spec or a program was read there. The other design claims were not checked
against the code.

### 4.1 Costs every language feature shares

- **It goes behind an extension.** Each feature is an extension that edition `next` turns on. That a program
  using it no longer builds with QB64pe is not a cost (`DECISIONS.md`, 2026-12-08).
- **A new keyword can break old programs.** A program with a variable named `TRY` or `LIST` stops compiling.
  QB64pe's answer is the underscore prefix (`_TRY`), which is safe but ugly. The built extensions use plain
  words only where the extension is on, and a file that uses one as a name can ask for the underscore spelling
  (`$EXTENSIONS:_TRYCATCH`). `LIST`, `MAP` and `OF` are words only after `AS`, so a file keeps
  an array named `map` (`DECISIONS.md` 2026-12-07).
- **Every tool must learn it.** The parser, checker, emitter, formatter, language server, debugger, lints and
  coverage each need the new form, and that cost stays.

Writing the code is minutes to hours of Claude's time for most of these. The real costs are the three above,
and the user's time to decide and review.

### 4.2 Worth adding, in a small form

| Feature | For | Against | Small form |
|---|---|---|---|
| Default parameters | An argument that is nearly always the same can be left out, as the color in section 6 | With `PARAMS` every argument is a copy, so a default is a value like any other. Without it, an argument may pass by reference (spec `language/procedures`, "Argument passing"), so a rule is needed for what a left-out one refers to | `h AS LONG = 1` in the header, with arguments by name (`SOMEDAY.md`, "Default values of parameters") |
| Methods on types | `player.Move 3` reads better than `MovePlayer player, 3`, and editor completion after the dot becomes useful | Invites requests for inheritance and interfaces, which cost far more. A dotted SUB name such as `player.Move` is legal QB64 today, so a method must be told apart from it. Lists and maps already read a variable's dot first, "as a record variable's member is" (spec `language/collections`, "An operation is named after a dot"), and a method would join that lookup. In the main module, a record `Words` with a field `Tidy` beside `FUNCTION Words.Tidy` still compiles, where QB64pe rejects it (`v83_c1`, a known bug not being fixed). With `PARAMS` a SUB gets a copy of a `TYPE` record, so a method that changes one needs a rule, such as an implied `BYREF`; a `REF TYPE` record is shared already | Sugar for a SUB whose first parameter is the record. No inheritance |
| Procedures as values | Allows callbacks, a sort with a comparison function, and tables of handlers | Full closures capture variables, and a captured local would have to outlive its procedure. A procedure's locals live in an arena that its epilogue rewinds (`crates\codegen-cpp\src\lib.rs`, "Storage classes"). Values on the heap do exist now: a list or map is freed where a string is (`collections_rt.h`), but always with its variable. A shared record (`REF TYPE`) outlives the procedure that made it | References to named SUBs and FUNCTIONs only; no captured variables |
| Defaults on `TYPE` fields | Removes a SUB that sets each field by hand: `tuning_defaults` in Civil War Strategy is about 150 lines (section 7). FreeBASIC allows `field As type = value`, and VB.NET allows it on class fields | VB.NET refuses it on a `Structure` (error BC31049), the nearest thing to a `TYPE`. Rules are needed for `DIM`, `REDIM`, `ERASE`, records read from files, and arrays of records | `name AS type = constant` in a `TYPE` block, set wherever a record of that type is created |
| Fields by name | Lets one loop read a settings file into a record. In Civil War Strategy, `tuning_set` and `tuning_changes$` are about 900 generated lines that this would replace (section 7) | VB.NET reaches it only through .NET reflection, and BlitzMax NG through a reflection module. A misspelled name is found only when the program runs | `_FIELDCOUNT`, `_FIELDNAME$`, and get or set a field by name. The compiler expands each into a `SELECT CASE` over the fields; nothing is looked up by reflection |

### 4.3 Worth it, but gated on other work

- **ARM Linux and ARM Windows targets.**
  - Against: both wait on the runtime redesign row in `SOMEDAY.md`, because the runtime ABI relies on
    x86 memory order. macOS on Apple silicon, also ARM, ran its suites with no failure from that reliance.

### 4.4 Not worth adding

- **Generics.** Only library authors need them, and built-in lists and maps cover the common case. They add
  the most checker complexity of anything here.
- **Operator overloading.** The value for games and tools is small, and it makes code harder to read for the
  beginners this dialect serves.
- **Destructuring pattern matching.** It needs sum types first. `SELECT CASE` with ranges already covers what
  BASIC programs do.
- **Threads or `async`.** libqb is not built for BASIC code that runs on several threads. Data races would be
  a new class of bug that the debugger and tests cannot show well. The evidence: hundreds of globals are
  shared between libqb's files, and its own threads share buffers
  without a lock (`studies\03-runtime-library-qb64rust.md` §9.2, item 2). ThreadSanitizer found 65 distinct data races in libqb on macOS with today's threads
  alone (`DECISIONS.md` 2026-12-05).
- **Macros that the user writes.** They defeat the formatter, the language server and line-level debugging.
  `$IF` and `$LET` are enough. This does not rule out code that the compiler writes for a narrow built-in,
  such as the fields by name of section 4.2 (section 7.3).

### 4.5 Tooling

- **Package manager.** Built in 0.10.0: a `[dependencies]` table in `qb64rust.toml` that pins each library's git
  commit, with a lock file and `qb64rust fetch`. The editor's part is left (`studies\50` §6.4 step 2).

## 5. The order, and the panel's view

Decided (user, 2026-12-27, accepting the panel's order; `DECISIONS.md`). `FINALLY` in the `TRY` block
(`studies\77` §3) and the rulings on `next` that are not built come first, at least evaluation from left to
right (Q6 and Q34 of `studies\67` §7) and a fresh variable at each `DIM` (Q13). They settle the order in which
named arguments run and when a field's default applies. Then, one OpenSpec change each:

| # | Feature | Why here |
|---|---|---|
| 1 | Default parameters, with arguments by name | Small, and nothing blocks it: `PARAMS` copies every argument |
| 2 | References to named SUBs and FUNCTIONs, with no captured variables | A sort by a rule the program gives and C callbacks wait for it |
| 3 | Defaults on `TYPE` fields | About 150 generated lines in Civil War Strategy (section 7). Designed together with 4 |
| 4 | Fields by name | About 900 generated lines there. Needing Python to write BASIC is a gap to close (user, 2026-11-16). Filling a record from JSON needs it too |
| 5 | Sets | Open question: `SET OF`, or a `MAP` used as a set |
| 6 | Methods on types, no inheritance | They change only how a call is written, and need rules for dotted SUB names and for changing a copied record |

The foreign-object type of `studies\53` stage 3 comes last, after these (user, `DECISIONS.md` 2026-12-06). The
editor's part of the dependencies (section 4.5) does not depend on this order.

Not built: what section 4.4 lists, and two more:

- **Enums with data.** They need destructuring to be useful, and `OR NOTHING` covers a missing record.
- **A central package registry.** It is a service to run forever, and pinned git commits work without one.

The panel:

- **Pragmatic engineer:** 1 first, then 2, because 2 unblocks the most.
- **QB64 engineer:** Visual Basic has precedents for 1 (`Optional`) and 2 (`AddressOf`).
- **Compiler engineer:** 6 has the hardest name lookup.
- **Rust engineer:** keep 2 to named procedures. Captured variables would outlive the memory their procedure
  uses.
- **Test engineer:** QB64pe cannot judge any of these, so each needs expected outputs reviewed by hand. The
  game's tuning tests would check 3 and 4.
- **A newcomer from Python**, added because these features are aimed at them: would put 6 earlier, since
  `player.Move(3)` is the first thing they would try.
- **A game author**, added because games are the main use: write part of a new game after 4, and let that show
  whether methods are missed.

## 6. A worked example: one status message

Written 2026-11-14, at the user's request, to show what QB64Rust might add. The example is one line of the
Civil War Strategy port (`..\civil-war-strategy`, `ui\main_menu.bm` line 75). It starts a message on the bottom line of
the screen and says which army the railroad is carrying and where to:

```basic
CALL start_bottom_message
PRINT "Railroad is already carrying "; army_name$(train_army(current_side)); " to "; city_name$(army_order(train_army(current_side)));
```

`start_bottom_message` sets the message color, light cyan in the modern theme, and clears the line. The port
calls it 30 times.

### 6.1 The same message in five popular languages

Each one assumes the usual modern data model: an army is an object that holds its name and a reference to its
destination city, and `status` is a function that clears the line, sets the color and prints. The code comes
from Claude's general knowledge and was not compiled.

| Language | Line | Code |
|---|---|---|
| Python | 1 | `army = side.train_army` |
| Python | 2 | `status(f"Railroad is already carrying {army.name} to {army.destination.name}", CYAN)` |
| JavaScript | 1 | `const army = side.trainArmy;` |
| JavaScript | 2 | ``status(`Railroad is already carrying ${army.name} to ${army.destination.name}`, CYAN);`` |
| Java | 1 | `Army army = side.trainArmy();` |
| Java | 2 | `status("Railroad is already carrying %s to %s".formatted(army.name(), army.destination().name()), CYAN);` |
| C# | 1 | `var army = side.TrainArmy;` |
| C# | 2 | `Status($"Railroad is already carrying {army.Name} to {army.Destination.Name}", Cyan);` |
| C++ 20 | 1 | `auto& army = *side.train_army;` |
| C++ 20 | 2 | `status(std::format("Railroad is already carrying {} to {}", army.name, army.destination->name), CYAN);` |
| QB64 today | 1 | `a = train_army(current_side)` |
| QB64 today | 2 | `show_status "Railroad is already carrying " + army_name$(a) + " to " + city_name$(army_order(a)), COLOR_LIGHT_CYAN` |

The "QB64 today" rows use a local variable and a `show_status` SUB that the port does not have yet. They are
the shortest form the dialect allows now.

### 6.2 What makes the five short, and where QB64Rust stands

| Feature | Which of the five have it | In QB64Rust |
|---|---|---|
| String interpolation or formatting | Built into Python, JavaScript and C#. Java and C++ use a format function | Built: `$"…{expr}…"`, the language extension `INTERPOLATION`. A number prints as `_TOSTR$` gives it, with no blank, where `STR$(5)` gives `" 5"` |
| Records with named fields (`army.name`) | All five | Already there: `TYPE`, with variable-length string members. The port keeps parallel arrays instead |
| References to records (`army.destination` is the city itself) | All five | `REF TYPE`, the extension `REFTYPES`, in the edition `next` (`studies\65`) |
| Methods or properties on types (`side.train_army`) | All five | Missing. Section 4.2 proposes sugar for a SUB or FUNCTION whose first parameter is the record |
| Default parameters (leave the color out) | Python, JavaScript, C# and C++. Java uses overloads | Missing. Section 4.2 lists it |

### 6.3 What the line could become

With interpolation, which is built, and a default color, which is not:

```basic
a = train_army(current_side)
show_status $"Railroad is already carrying {army_name$(a)} to {city_name$(army_order(a))}"
```

Methods on records could shorten the lookups further, to something like `armies(a).DestinationName`. With
`REF TYPE` records the index `a` goes too.

### 6.4 What the example changes

- Interpolation removes most of this line's length, and it is front-end
  work only.
- It shows one feature section 4 did not weigh: references to records. They
  are built for `next` as `REF TYPE` (`studies\65`).
- Whether Civil War Strategy uses an extension is a decision for that port.

## 7. A second worked example: the tuning knobs

Written 2026-11-16, from the user's question about the length of Civil War Strategy's tuning files and what a
modern language would provide. Every claim about another language here was checked against the source
named beside it (`AGENTS.md` working rule 17). Nothing here is decided.

### 7.1 The example

Civil War Strategy has 148 tuning knobs: numbers a playtester can change in `TUNING.DAT` without
building the game again. The list is `tools\tuning\knobs.txt` in the game's repo, one line per knob: name,
default, least, most and a description. That file is as short as any language would make it.

`tools\tuning\make_knobs.py` writes BASIC from it. `io\tuning_knobs.bm` is 1,128 lines (branch
`modules-trial`, commit `569e8a3`), mostly because BASIC cannot do three things:

| Generated part | Lines | What BASIC lacks |
|---|---|---|
| `SUB tuning_defaults`, one assignment per knob | about 150 | A default value in the declaration |
| `SUB tuning_set`, one `CASE` of 5 lines per knob | about 750 | A way from a name in a file to the variable it names |
| `FUNCTION tuning_changes$`, one line per knob | about 150 | A loop over a record's fields |

`tuning_relations$`, the last 67 lines, holds the rules between knobs, which none of the three would replace.

The generator works. Its costs stay: a second toolchain, a step to run after each edit, `tests\test_tuning.py`
to catch generated files that are out of date, and diffs of hundreds of lines when a knob is added.

### 7.2 How other languages do it

| Language | Defaults in the declaration | A field by its name | The loader for these files |
|---|---|---|---|
| QB64 and QB64Rust today | No | No | Generated by a Python script |
| Go | No; fill the struct with defaults, then read the file over it | Yes, at run time, through `reflect` and struct tags | One loop over the fields |
| Rust | Through the `smart-default` crate: `#[default(100)]` | At compile time, through derive macros such as `serde`'s | `#[derive(Deserialize)]` |
| C# and VB.NET | Class fields yes; VB.NET `Structure` fields no | Yes, at run time, through .NET reflection; a compile-time generator exists for C# | The configuration binder |
| Swift | Yes | The compiler writes `Codable` when every property is `Codable` | Synthesized by the compiler |
| Zig | Yes | At compile time: `@typeInfo` and `inline for` over the fields | Ordinary Zig code that runs while compiling |
| FreeBASIC | Yes, on `TYPE` fields | No | Macros, or a generator |
| True BASIC | No records at all | No | By hand, or parallel arrays filled by `DATA` |

Details:

- **Go.** The spec says struct tags "are made visible through a reflection interface … but are otherwise
  ignored". A misspelled tag key is ignored silently. `encoding/json` sets fields through `reflect`, ignores
  unknown keys unless `DisallowUnknownFields` is set, and leaves fields absent from the input as they were.
  That last point is relied on but not written in the package's documents (Go issue 27172). Code generators
  such as easyjson ("without the use of reflection", 4 to 5 times faster by its own measure) and sqlc
  exist beside it.
- **Rust.** Rust has no reflection at run time. A derive macro reads the struct while it compiles and writes
  the code, as `make_knobs.py` does outside the compiler. `#[serde(default)]` fills missing fields from
  `Default`; `#[serde(deny_unknown_fields)]` rejects unknown keys. The `validator` crate checks ranges with
  `#[validate(range(min = 0, max = 19999))]`. Typed fields give a check for free: tried with serde 1 and
  toml 0.8, `cost_recruit = 1.5` and even `cost_recruit = 1.0` are refused for an `i32` field ("invalid type:
  floating point `1.5`, expected i32").
- **C# and VB.NET.** `FieldInfo.SetValue` sets a field found by name; Microsoft's page has a VB example. The
  .NET configuration binder maps keys to properties by name, later sources override earlier ones (as
  `load_tuning` layers its files), and "the default binder is reflection-based". Its compile-time generator
  "uses C# interceptors", added because reflection does not work in ahead-of-time compiled programs.
  Reflection is still the default; the generator is the choice for those programs.
- **Swift.** SE-0166: "If all properties are Codable, protocol implementation is automatically generated by
  the compiler."
- **Zig.** The reference says `@typeInfo` "Provides type reflection", with fields "in the same order as
  appearance in the source file". Zig's own `std.meta.eql` loops `inline for (info.fields)` and reads each
  field with `@field`.
- **FreeBASIC** (its manual, read in `..\FreeBASIC\doc\manual`; nothing copied, rule 3). `TYPE` fields take
  `[= initializer]`. The only type information at run time is `Operator Is`, for types that extend `Object`.
  It has `#define` and `#macro` with the `#` and `##` operators, so a FreeBASIC program would likely use C's
  "X-macro" pattern. Whether its preprocessor allows that pattern was not tried: there is no `fbc` here.
- **True BASIC.** Its list of the statements in all versions has no `TYPE` or record statement; the only
  declarations of type are `DECLARE NUMERIC` and `DECLARE STRING`. It has `MODULE` with `PRIVATE`, `PUBLIC`
  and `SHARE`, which govern who sees a name.

### 7.3 What it suggests for QB64Rust

- Opinion has moved toward doing this work at compile time: Rust's derive, Swift's `Codable`, Zig's
  `@typeInfo`, C#'s generators beside reflection. The cases that moved name speed and ahead-of-time
  compilation as reasons.
- A narrow built-in fits BASIC better than either Go's or Rust's form. The user sees functions, as in Go:
  `_FIELDCOUNT`, `_FIELDNAME$`, a field by name. The compiler knows every `TYPE`'s fields, so it expands each
  call into the `SELECT CASE` that `make_knobs.py` writes today, as Rust's derive would. No macro language is
  added, so the formatter, language server and debugger need nothing new. These are the two rows added to
  section 4.2.
- Defaults on `TYPE` fields have BASIC precedents in FreeBASIC and VB.NET classes. Fields by name have none:
  no BASIC has it built in, and FreeBASIC's answer is macros, which section 4.4 leaves out.
- Both are extensions, so they go behind the switch decided on 2026-11-11 (`DECISIONS.md`).

### 7.4 Sources

Checked 2026-11-16:

- Go: [language spec](https://go.dev/ref/spec) ("Struct types", "Integer overflow");
  [`encoding/json`](https://pkg.go.dev/encoding/json) and its
  [`decode.go`](https://go.dev/src/encoding/json/decode.go); [issue 27172](https://golang.org/issue/27172);
  [easyjson](https://github.com/mailru/easyjson); [sqlc](https://docs.sqlc.dev/en/latest/);
  [generics in Go 1.18](https://go.dev/blog/intro-generics).
- Rust: [serde container attributes](https://serde.rs/container-attrs.html);
  [smart-default](https://github.com/idanarye/rust-smart-default);
  [validator](https://docs.rs/validator/latest/validator/);
  [Cargo profiles](https://doc.rust-lang.org/cargo/reference/profiles.html) (overflow checks on in `dev`, off
  in `release`); [rust-analyzer configuration](https://rust-analyzer.github.io/book/configuration.html) (it
  runs `proc-macro-srv` processes to expand procedural macros); [rustfmt issue
  6047](https://github.com/rust-lang/rustfmt/issues/6047) (rustfmt does not format the inside of macro calls
  written with braces unless `format_brace_macros` is set, and has broken a `macro_rules!` body);
  [serde on crates.io](https://crates.io/api/v1/crates/serde) (1.72 billion downloads).
- .NET: [`FieldInfo.SetValue`](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.fieldinfo.setvalue);
  [configuration](https://learn.microsoft.com/en-us/dotnet/core/extensions/configuration);
  [configuration source generation](https://learn.microsoft.com/en-us/dotnet/core/extensions/configuration-generator);
  [System.Text.Json source generation](https://learn.microsoft.com/en-us/dotnet/standard/serialization/system-text-json/source-generation);
  [BC31049](https://learn.microsoft.com/en-us/previous-versions/visualstudio/visual-studio-2008/dk991yyb(v=vs.90)).
- Swift: [SE-0166](https://github.com/swiftlang/swift-evolution/blob/main/proposals/0166-swift-archival-serialization.md).
- Zig: [language reference](https://ziglang.org/documentation/master/) (`@typeInfo`);
  [`std/meta.zig`](https://github.com/ziglang/zig/blob/master/lib/std/meta.zig).
- C++: [Herb Sutter, June 2025](https://herbsutter.com/2025/06/) (reflection, P2996R13, voted into the C++26
  draft at Sofia); [Herb Sutter, March 2026](https://herbsutter.com/2026/03/) (C++26 approved, 114 to 12);
  [WG21 papers of 2026](https://www.open-std.org/jtc1/sc22/wg21/docs/papers/2026/) (P4238R1 and P4433R0 show
  the dispute over contracts). News sites report that the ISO ballot on the draft failed in October 2026;
  no primary source for that was found.
- True BASIC: [statements and functions](https://www.truebasic.com/s/TB_Commands.pdf).
- FreeBASIC: its manual in `..\FreeBASIC\doc\manual\cache`: `KeyPgType.wakka`, `KeyPgOpIs.wakka`,
  `KeyPgPpmacro.wakka`, `ProPgMacros.wakka`.

Not checked: that the JSON and configuration generators of .NET cannot be used from VB.NET (only a
third-party package says so), how rust-analyzer expands `macro_rules!`, FreeBASIC's X-macro pattern, and
the "Yes" for defaults in the declaration in the Swift and Zig rows.
