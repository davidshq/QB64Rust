# 53. Libraries of other languages: Python first, and which others

Written 2026-11-17. It answers the user's questions of that day: "what would it take for QB64Rust to be able to
integrate Python libraries? e.g., if someone wanted to use Pandas in BASIC?", and then "look at what it would take
to do other languages as well and which would be most valuable to do".

It is a review. The user answered §8 on 2026-12-06 (`DECISIONS.md`): a Python folder beside a program is
acceptable when its project asks for one, the probe waits, C interop comes first, and a foreign-object type is
the last of the planned extensions. Their rows are in `SOMEDAY.md`, group `foreign-libraries`. No bridge was
built or tested. Every statement about what "would work" is a reading of the
documents named, not a measurement. What QB64Rust has was checked in the repository on 2026-12-27.

The companion note is `..\basic-renaissance\02-basicifying-an-existing-language.md`. It asks the opposite
question: whether to drop BASIC and restrict an existing language. Its answer is to keep BASIC and borrow other
languages' libraries, which is what this study looks at.

**Sources.** The web pages were read on 2026-11-17 through a fetch tool's extract (`AGENTS.md` working rule 17).
§9 lists what was not checked.

- **QB64Rust**: `docs\reference\entries\declare-library.md`, `docs\reference\chapters\external-libraries.md`,
  `docs\reference\chapters\wasm-target.md`, `openspec\specs\language\shared-records\spec.md`,
  `studies\48` §4 and §5, `studies\50`, `studies\51`, `studies\52`.
- **Python**: [Embedding Python in Another Application](https://docs.python.org/3/extending/embedding.html),
  [C API Stability](https://docs.python.org/3/c-api/stable.html),
  [Buffer Protocol](https://docs.python.org/3/c-api/buffer.html),
  [Using Python on Windows](https://docs.python.org/3/using/windows.html) (the embeddable package).
- **How other languages reach Python**: [reticulate](https://rstudio.github.io/reticulate/) (R),
  [PythonCall](https://juliapy.github.io/PythonCall.jl/stable/pythoncall/) (Julia),
  [PythonKit](https://github.com/pvieito/PythonKit) (Swift),
  [libpython-clj](https://github.com/clj-python/libpython-clj) (Clojure).
- **Other languages**: Rust's [linkage](https://doc.rust-lang.org/reference/linkage.html), Go's
  [build modes](https://pkg.go.dev/cmd/go), [Lua](https://www.lua.org/about.html),
  [QuickJS](https://bellard.org/quickjs/), Node.js's [embedder API](https://nodejs.org/api/embedding.html),
  Emscripten's [calls to JavaScript](https://emscripten.org/docs/porting/connecting_cpp_and_javascript/Interacting-with-code.html),
  .NET's [runtime host](https://learn.microsoft.com/en-us/dotnet/core/tutorials/netcore-hosting), Java's
  [Invocation API](https://docs.oracle.com/en/java/javase/21/docs/specs/jni/invocation.html), the
  [WebAssembly Component Model](https://component-model.bytecodealliance.org/).
- **Numbers**: the [Stack Overflow 2025 survey](https://survey.stackoverflow.co/2025/technology),
  [PyPI](https://pypi.org/), [crates.io](https://crates.io/api/v1/summary), npm's
  [registry](https://replicate.npmjs.com/).

## 1. Short answer

- **Pandas in BASIC is possible, in three stages.** Stage 1 is a library over Python's C API and needs no
  language change. Stage 2 fetches and ships Python per project. Stage 3 is language support for foreign objects,
  and is the real cost (§4).
- **Foreign libraries come in three kinds** (§3). A language that compiles to C's calling convention needs no
  bridge. A language with its own runtime needs that runtime embedded. JavaScript on the web target is the host
  itself.
- **Most valuable, in order** (§6): stronger C interop first, because every bridge is built on it. Then Python.
  Then JavaScript, on the web target only. The others are not worth building now.

## 2. What QB64Rust can call today

A `DECLARE LIBRARY` block calls C and C++ functions from a header, a static library or a DLL
(`docs\reference\entries\declare-library.md`). A module may hold the block and export its procedures, and a header
is found beside the module's file (extension `MODULES`). The web target takes a header alone: it refuses a
`DYNAMIC` block and a prebuilt library file (`docs\reference\chapters\wasm-target.md`).

| It can pass | It cannot pass |
|---|---|
| Numbers, by value or by address | An array by its name: an array parameter is a compile error |
| A `STRING`, as a pointer to its bytes | A procedure for C to call back: BASIC has no procedures as values. References to named procedures are second in the order of new features (`studies\48` §5) |
| A `TYPE`, as a pointer to the value | A `TYPE` by value, or as a FUNCTION's result |
| A `char*` result, copied into a new string | A value with a lifetime: nothing runs when a handle goes out of scope |
| | A list, a map or a `REF TYPE` record: each is a compile error |

A numeric array can be passed by its first element: `sum_longs&(a(1), 5)` gives C the element's address, and the
others follow it. A C function read and changed a `LONG` array of 5 elements this way, with `DIM` and with `REDIM`
(tried on Windows, 2026-12-27). The program passes the length itself, and nothing checks it.

## 3. Three kinds of foreign library

### 3.1 Languages that compile to C's calling convention

No runtime is embedded. The library is a `.a`, `.lib`, `.dll` or `.so`, and `DECLARE LIBRARY` already calls it.

| Language | How it offers a C interface | Source |
|---|---|---|
| C, C++ | Directly. C++ names go through `ALIAS`, such as `"hns::twice"` | The reference page |
| Rust | Crate type `staticlib`, "recommended for use in situations such as linking Rust code into an existing non-Rust application", or `cdylib`, "a dynamic library to be loaded from another language" | Rust Reference |
| Go | `-buildmode=c-archive` or `c-shared`. "The only callable symbols will be those functions exported using a cgo //export comment" | `go` command |

**The limit.** Only functions written for C are callable. An ordinary Rust crate or Go package offers generics,
traits, slices and closures, and none of that crosses. So "a Rust library in BASIC" means a C-style wrapper that
someone writes in Rust. QB64Rust needs nothing new for it beyond what §2 lacks.

### 3.2 Languages with a runtime to embed

The program starts the other language's runtime inside itself and calls it through that runtime's C or C++
interface.

| Language | The interface | What the documents say about cost |
|---|---|---|
| Python | The C API: `Py_Initialize()`, `PyImport_Import`, `PyObject_GetAttrString`, `PyObject_CallObject` | Linking flags are "not necessarily trivial", because Python loads C extension modules linked against it |
| Lua | "A simple and well documented API" | The Lua library "takes 484K" on 64-bit Linux |
| JavaScript, QuickJS | "A small and embeddable Javascript engine", MIT, ES2025 | "367 KiB of x86 code for a simple hello world program". Its page says nothing about npm packages |
| JavaScript, Node.js | C++ embedder API, with V8's | Breaking changes "may occur on each semver-major release without prior warning" |
| .NET | `nethost` and `hostfxr` | "Only support framework-dependent deployments", so .NET must be installed. "Only one runtime can be loaded inside a single process" |
| Java | The Invocation API: `JNI_CreateJavaVM()` | "Creation of multiple VMs in a single process is not supported" |

Every one of these needs the same five things from QB64Rust:

1. **The runtime found or shipped** beside the program.
2. **A handle type** for the other language's objects.
3. **Calls by name at run time**: get an attribute, call a method, pass named arguments.
4. **Conversions** of numbers, strings and arrays in both directions.
5. **Errors**: the other language's exception becomes a BASIC error.

### 3.3 The host itself, and one later route

- **JavaScript on the web target.** A program built with `--target wasm` (Emscripten, `studies\51`) runs inside a
  JavaScript engine. C++ calls JavaScript with `EM_JS`, `EM_ASM` or `emscripten_run_script()`. Nothing is
  embedded and nothing is shipped. A `DECLARE LIBRARY` header is compiled with the program there, so a header that
  holds such calls may be all a program needs. That was not tried. The program runs on a thread of its own, so a
  call that touches the page has to go to the main thread, as libqb's own do with `MAIN_THREAD_EM_ASM`
  (`glut-emu.cpp`).
- **WebAssembly components.** The Component Model is "a broad-reaching architecture for building interoperable
  WebAssembly libraries". Its documentation lists C/C++, C#, Go, JavaScript, Python, Rust and MoonBit as able to
  build components. It could become one bridge to many languages. It was not examined further.

## 4. Python in detail

R, Julia, Swift and Clojure all reach Python the same way: they embed CPython and wrap its objects.

| Bridge | How a call looks | How it gets Python |
|---|---|---|
| reticulate (R) | `os <- import("os")`, then `os$listdir(".")`. A data frame converts to a pandas DataFrame | A virtual environment named `r-reticulate`, or one the user names |
| PythonCall (Julia) | `re = pyimport("re")`. "All Python objects are of type `Py`". `PyArray` "directly wraps the underlying data buffer" | CondaPkg creates an environment for the project, from a `CondaPkg.toml` file |
| PythonKit (Swift) | `let sys = Python.import("sys")`, then `sys.version` | It searches the system; `PYTHON_LIBRARY` names one |
| libpython-clj (Clojure) | `(require-python '[numpy :as np])`, then `(np/expand_dims img :axis 0)` | It runs `python3` to ask where the library is |

### Stage 1: a library, with no language change

A C++ header over the C API and a `.bi` file of `DECLARE LIBRARY` lines. Python objects are held as handles in
`_OFFSET` variables. A sketch, not a design:

```qb64
pd = PyImport("pandas")
df = PyCall1(PyGet(pd, "read_csv"), PyStr("sales.csv"))
PRINT PyToString$(PyCallMethod0(df, "describe"))
PyRelease df: PyRelease pd
```

- **Link against `python3.dll`.** Python's stable ABI means an extension built for 3.x "is ABI-compatible with
  Python 3.x and above", and on Windows it links `python3.dll`, not a version-specific DLL.
- **Arrays without copying.** The buffer protocol gives a pointer to an object's memory, "directly and without
  intermediate copying". `PyObject_GetBuffer` is in the stable ABI since 3.11. So a NumPy array's numbers can be
  read into, or shared with, a BASIC array.
- **It can be a module** with its header beside it, which a project names in `[dependencies]` and a program brings
  in with `IMPORT`. If all of its C++ is in the header, it does not need a dependency's C or C++ part, which is not
  built (`studies\50` §6.3).
- **What it proves:** that the llvm-mingw toolchain links against python.org's DLL, that pandas loads inside a
  QB64Rust program, and what the program's folder must hold. All three are unknown today.
- **Errors:** the module can turn a Python exception into `ERROR n, message$`, which the program takes with
  `TRY … CATCH` (extension `TRYCATCH`).
- **What it lacks:** the caller releases every handle by hand. `FINALLY`, being built in the OpenSpec change
  `try-finally`, gives the release a place that also runs after an error.
- **When:** not now. It waits until a project asks for a Python library (user, `DECISIONS.md` 2026-12-06).

### Stage 2: Python per project

- **The runtime.** The Windows embeddable package is "a ZIP file containing a minimal Python environment",
  "intended for acting as part of another application". Pip is not supported in it; packages "should be
  installed by the application installer alongside the embedded distribution".
- **The settings.** A `[python]` table in `qb64rust.toml` names the Python version and the pinned packages. The
  compiler fetches them, as it fetches its C++ toolchain, and copies them beside the built program. It would be
  a second kind of dependency beside the `[dependencies]` table, which brings BASIC libraries and has a lock file
  and `qb64rust fetch` (`studies\50` §6.3).
- **The cost.** A built program is an executable plus a Python folder. It is no longer one file. The folder's
  size with pandas and NumPy was not measured. The user accepts this when the project asks for a Python library:
  the ruling of 2026-11-16, "a BASIC program should not need another language to be written", is about writing
  code, not about using libraries (user, `DECISIONS.md` 2026-12-06).
- **Linux.** The embeddable package is a Windows download. What to ship on Linux was not read.

### Stage 3: language support, behind the extension switch

Pandas is objects, methods, attributes, keyword arguments, `df["column"]` and exceptions. BASIC has near
forms of two: `ages["Ann"]` on a map (`COLLECTIONS`), and errors that `TRY … CATCH` takes (`TRYCATCH`). Each bridge
in the table above leans on its own language's dynamic features. BASIC would need:

- **One foreign-object type.** A variable of this type holds a handle, and the runtime releases it when
  nothing refers to it any more. A `REF TYPE` record already lives this way (extension `REFTYPES`). What is new is a
  call into the other runtime at that moment.
- **Dot calls resolved at run time**, on that type only: `df.describe()`.
- **Named arguments**: `pd.read_csv("sales.csv", sep := ";")` or a form like it. BASIC's own procedures are to
  get arguments by name first (`studies\48` §5, step 1).
- **Conversions** to and from numbers, strings, arrays, lists and maps.
- **Python's exceptions as BASIC errors**, so that `TRY … CATCH` can take one where it happens.

A sketch of the same program, with no syntax decided:

```qb64
IMPORT PYTHON "pandas" AS pd
DIM df AS PYOBJECT
df = pd.read_csv("sales.csv")
PRINT df.describe()
```

Lists, maps and `TRY … CATCH` are built. The foreign-object type is the last of the planned extensions: after the
six features of `studies\48` §5, which end with methods, the C interop of §6 item 1 and the probe (user,
`DECISIONS.md` 2026-12-06 and 2026-12-27). `IMPORT` brings in a BASIC module (`MODULES`). The sketch's form is kept
free: `IMPORT PYTHON "pandas"` is the compile error "importing a library of another language is not supported".

### Costs that stay

- **Nothing is checked at compile time.** A misspelled method name fails when the program runs. This cuts
  against "a wrong program fails to compile" (`..\language-history\chapters\15-languages-and-ai-agents.md`).
- **The language server knows nothing** about a Python object's members unless it asks a Python process.
- **Tests need a pinned Python** in the suites VM, and there is no QB64pe oracle.
- **The web target** would need Python in the browser. [Pyodide](https://pyodide.org/en/stable/) is "a port of
  CPython to WebAssembly", so it may be possible. It was not examined.
- **Errors and documentation are Python's.** The user reads a Python traceback and pandas' manual.

## 5. What each language would bring

Users are from the Stack Overflow 2025 survey: the share of all respondents who used the language that year.

| Language | Users | Public packages | What a BASIC program would gain |
|---|---|---|---|
| JavaScript | 66% | npm: 4,617,697 registry documents | The browser's own interfaces, on the web target |
| Python | 57.9% | PyPI: 944,523 projects | Data tables, numerics, plotting, machine learning, web clients |
| Java | 29.4% | Not found | Business libraries; little that a game or a beginner needs |
| C# (.NET) | 27.8% | Not found | Windows and business libraries; a link to Visual Basic .NET (4.4%) |
| C++ and C | 23.5%, 22% | No single archive | What QB64 libraries already wrap: images, sound, compression, SQLite |
| Go | 16.4% | Not found | Network servers; reachable only through C exports |
| Rust | 14.8% | crates.io: 380,324 crates | Reachable only through C exports |
| Lua | 9.2% | Not found | Little. Lua is usually the embedded side, not the library side |

The npm figure is the registry database's document count, which may count more than packages.

## 6. Which are most valuable

This ranking is Claude's judgment from §3 to §5. Effort is counted in Claude's time (`AGENTS.md` working rule 4),
so what weighs is the cost that stays, the risk, and the user's time.

1. **Stronger C interop.** Every bridge in §3.2 is a C library, and every language in §3.1 is reached through
   C. The gaps of §2 limit all of them: arrays, callbacks and handle lifetimes. A second part is a tool that
   reads a C header and writes the `DECLARE LIBRARY` block, so that nobody copies declarations by hand. Whether
   such a tool exists for QB64 was not checked. The user chose this first: arrays, callbacks and the header
   tool come before any language support for Python objects (`DECISIONS.md` 2026-12-06). Callbacks wait for
   references to named procedures (`studies\48` §5, step 2). None of the three is built.
2. **Python.** It has the largest gain that BASIC cannot get any other way. Nobody will rewrite pandas or NumPy
   in BASIC, and Python holds the classroom
   (`..\language-history\chapters\08-scripting-languages.md`). Four other languages have built this bridge, so
   the design is known. Stage 1 is the cheap probe.
3. **JavaScript, on the web target only.** There it costs almost nothing, since the program already runs inside
   a JavaScript engine. It belongs to `studies\51`. On the desktop it is worth little: QuickJS brings the language
   but not Node's packages, and embedding Node itself is an interface that breaks at each major release.
4. **Rust and Go.** Nothing to build for the desktop: a library with C exports already works. The web target
   refuses a prebuilt library file. A `qb64rust.toml` build step that
   runs `cargo` or `go build` first would be a convenience, with a staying cost of two more toolchains to find.
5. **.NET and Java.** Not now. Each needs a large installed runtime, allows one runtime per process, and brings
   libraries that the audiences of `..\language-history\QUESTIONS.md` rarely need. .NET has one special reason
   to come back later: Visual Basic .NET's users are the largest group of BASIC writers
   (`..\language-history\chapters\13-why-languages-win-or-die.md`).
6. **Lua.** Not as a library source. The reverse use, Lua or BASIC scripts inside a BASIC game for modding, is a
   different question.

**One design to share.** The foreign-object type of stage 3 need not be Python's alone. A handle, calls by name
and conversions are what JavaScript, Lua, .NET and Java objects need too. If stage 3 is ever built, it should be
designed once for all of §3.2 and built for Python first.

## 7. The panel's view

- **Pragmatic engineer:** build stage 1 as a probe before any design. It settles the linking and shipping
  questions, and it is useful by itself for a script that wants one pandas call.
- **QB64 engineer:** stage 1 as a module changes nothing for existing programs. Stage 3 goes behind the
  extension switch (`DECISIONS.md` 2026-11-11).
- **Compiler/languages engineer:** stage 3 puts a dynamically typed island in a statically typed language. Keep
  it to one type, so that the checker's rules for everything else do not change. Build it after named
  arguments and methods.
- **Rust engineer:** stage 1 touches no compiler crate. Stage 2 is settings and fetch code of the kind
  `toolchain install` and `qb64rust fetch` already have. The runtime already frees `REF TYPE` records by itself. The
  handle of stage 3 adds a release that calls foreign code, and that reaches code generation.
- **Test engineer:** expected outputs are written by hand. Python and every package must be pinned, or recorded
  outputs drift when pandas changes its formatting. The suites VM needs Python, as it now has Node.js
  (`DECISIONS.md` 2026-11-17).
- **A data-analysis user**, added because pandas is their tool: the function-call form of stage 1 is tolerable
  in a script, but nobody would choose it over Python. Only stage 3 makes BASIC attractive for this work.
- **A library author**, added because C interop is their daily tool: arrays and callbacks in `DECLARE LIBRARY`
  would help every existing QB64 library, not only the new bridges.

**Recommendation:** the C interop gaps of §2 first, then the probe of stage 1 when a project asks for it, and
stage 3 last. Each has its `SOMEDAY.md` row, group `foreign-libraries`.

## 8. Questions for the user

None is open. The four questions are in `archive\53-libraries-of-other-languages-completed.md`. Their answers
are worked into §4 (stage 1's timing, stage 2's Python folder, stage 3's place) and §6 item 1.

## 9. Not checked

- No bridge was built. Whether a program linked by llvm-mingw loads `python3.dll` and then pandas is the first
  thing stage 1 would show.
- Calling JavaScript from a `DECLARE LIBRARY` header on the web target.
- The size of an embeddable Python with pandas and NumPy.
- What to ship on Linux in place of the Windows embeddable package.
- How a BASIC array's memory is offered to NumPy. The buffer page covers reading an object's memory; the
  function that wraps existing memory (`PyMemoryView_FromMemory`) is on a page that was not read.
- Package counts for NuGet, Maven Central and LuaRocks. Their pages did not show a total.
- Whether QuickJS can load npm packages. Its page does not say.
- COM on Windows, which Visual Basic used to call objects by name. It is general knowledge and was not read.
- Free-threaded Python builds, which use a second stable ABI (`abi3t`, from Python 3.15).
- License terms for shipping Python and packages beside a program.
- The Component Model beyond its introduction page.
