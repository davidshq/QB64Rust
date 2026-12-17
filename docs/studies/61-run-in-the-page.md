# 61 — A playground: running programs in a web page

**Status:** a proposal for the user to decide on (2026-12-04). Nothing is built, and the questions of §7 are
open.

**Question:** how would QB64Rust run a program inside a web page, with no server and no C++ compiler? The user
asked for a proposal for the second route of `..\basic-renaissance\01-basic-revival.md` §4.2 item 1: "The
compiler itself is built to WebAssembly, with a back end that needs no C++ compiler: an interpreter of the IR, or
direct WebAssembly output. The runtime's screen, sound and input are written for the browser." The user also
asked that QBJS be weighed, as the same section says: "its approach is worth studying before either route is
chosen" (user, 2026-12-04).

The study first weighed only the routes with no server. The user then asked for every option to be in it, and
will choose among them later (user, 2026-12-04: "make sure we have all these options in the doc, I'm not as
concerned about the order of them, I'll select that later"). So §4 lists six options and one addition, in no
order of preference. Where a view is given, it is Claude's or the panel's.

**What it builds on.** The `SOMEDAY.md` row "Run a program without a C++ compiler on the user's machine" (user,
2026-11-29: "add this to someday"). Its text and its two designs are Claude's. Its first step is "a study with a
spike", and this is that study. `..\basic-renaissance\08-interpreter-and-fast-runs.md` (Claude, 2026-11-11)
recommended leaving the interpreter until something needed it. It was written before the wasm target existed.

**What is built.** The wasm target (milestone M9). libqb compiles with Emscripten, and its screen, sound, keys
and files work in a browser page (`studies\51`). So the third sentence of the route ("the runtime's screen, sound
and input are written for the browser") is done. What is left is the first two: a compiler in the page, and a
back end that needs no C++ compiler.

## 1. Summary

The options, each in its own part of §4. They are not exclusive: E and F go together, and the addition goes
with any of them.

| Option | What the visitor gets | Server | Second back end | Main cost |
|---|---|---|---|---|
| A. An interpreter of the IR (§4.1) | Edit and run, starting at once | No | Yes | Two back ends kept equal for good |
| B. WebAssembly emitted from the IR (§4.2) | Edit and run, at compiled speed | No | Yes | The same, and Emscripten's dynamic linking with threads |
| C. QBJS's way: JavaScript and a JavaScript runtime (§4.3) | Edit and run | No | Yes, and a second runtime | libqb is given up, and QB64pe fidelity with it |
| D. The C++ compiler in the page (§4.4) | Edit and run, after a large download | No | No | A download of up to 291 MB; a compile slower than the desktop's |
| E. Examples built ahead of time (§4.5) | Run the site's examples, not edit them | No | No | 0.8 to 1.4 MB a program on the site |
| F. Compile on a server (§4.6) | Edit and run, about 4 s a run | Yes | No | A server to pay for and look after |
| Addition: the front end in the page (§4.7) | Errors while typing | No | No | Small; needed by A, B and D anyway |

- **Option A in short:** an interpreter of the IR, written in Rust, built once with libqb into one WebAssembly
  module. The page runs the front end and the interpreter. libqb, as the wasm target already builds it, does
  the screen, sound, input and files. Only A also gives runs on the desktop with no C++ toolchain.
- **Option B in short:** it runs at compiled speed. It needs Emscripten's dynamic
  linking with threads, which its own documentation says needs care. It gives nothing on the desktop.
- **Option C in short:** it gives up libqb, and with it
  the QB64pe fidelity that old programs keep here (`studies\51` §4.2, options F and G, now in
  `archive\51-web-and-mobile-targets-completed.md`). Its page is the model for
  ours: edit, run, and share by a link that holds the program.
- **Options E and F use only what is built.** A wasm build takes about 3.5 s for a console program and 4.1 to
  4.4 s for a window program (§3). With F the server only compiles; the program runs in the visitor's browser.
- **The front end already suits the page.** `syntax`, `sema` and `ir` read files only in their tests. The parser
  gets included files through a `Loader`.
- **The generated C++ calls libqb mostly through ordinary functions.** In five programs: 93 functions defined
  in libqb's `.cpp` files, 10 in headers, 2 of libqb's own macros, and about 80 global variables (§3).
  An interpreter can reach all of them through a C++ shim built once. The built-in table already lists the
  389 runtime entries with their argument slots, so most of the shim can be generated.
- **One build cost, measured:** libqb's wasm build uses threads, and Rust's ready-made standard library for
  the Emscripten target does not link into a threaded module. It links when the standard library is rebuilt
  with the unstable flag `-Zbuild-std`, which the pinned compiler takes (§4.1). The other choice is the
  interpreter's loop written in C++.
- **The cost that stays with A and B:** a second back end that must behave like `codegen-cpp`. Every later
  language change is made in both. The verification family runs through both, with a known list for each. The
  documentation's programs are written for the `next` edition (`DECISIONS.md` 2026-12-08), so the second back
  end must also run modules, and lists and maps, whose run-time part is C++ beside libqb. Options D, E and F
  build through `codegen-cpp` and get them with no work.
- **First steps of option A, each a stop point:** (1) the front end built for the page; (2) a spike that runs
  the 22 programs of the wasm slice through a small interpreter under Node. Only then an OpenSpec change.

## 2. What the page would do, with option A

A visitor opens a page. They type a program, or open an example from the reference or the guide. They press
Run. The program starts in a canvas beside the editor, in well under a second, with no network request. A Share
button makes a link that holds the program.

Inside the page:

1. **The front end** (`syntax`, `sema`, `ir`) parses and checks the program and lowers it to the IR. Its
   errors and warnings show in the editor, as the language server shows them in VS Code.
2. **The interpreter** runs the IR on libqb's program thread (`QBMAIN`), as the generated code does today.
3. **libqb** runs the window, sound, keys and files exactly as in a wasm build. The page's threads, its two HTTP
   headers and its service worker for hosts without them are already built (OpenSpec changes `wasm-window` and
   `wasm-publish`).

What it cannot run, at least at first:

- The words the wasm target already rejects, such as the network words.
- `DECLARE LIBRARY` with a C header or a C++ file. That needs a C++ compiler, which the page does not have.
- Whatever the spike finds. The list is part of its result.

## 3. What was measured for this study

All on 2026-12-04, on the user's Windows machine. The scratch files are in `target\scratch\2026-12-04\` and are
not kept.

**The libqb that generated code uses.** `qb64rust --dump cpp` on Civil War Strategy (69,362 lines of C++) and
four programs of the wasm slice (`v20_h_select`, `v20_c_string_edges`, `v22_b_open`,
`v63_e1_error_11_handler`). A script listed the names in the C++ and looked each up in the copy of libqb in
`libqb\internal\c`:

| How libqb defines the name | Count | Examples |
|---|---|---|
| A function with its body in a `.cpp` or `.c` file | 93 | `qbs_add`, `qbs_set`, `func_mid`, `sub_file_print`, `qbg_sub_locate`, `error`, `evnt` |
| A function with its body in a header | 10 | `qbs_str`, `func_abs`, `func_sqr`, `is_error_pending`, `qbs_cleanup` |
| A macro | 6 | `ISSTRING`, `ptrsz`. The other 4 are C library names: `libqb.cpp` defines `malloc` and `calloc` as macros in some builds; `free` and `getenv` matched only macros inside curl and stb_vorbis |
| A global variable (with some C library names mixed in) | 82 | `new_error`, `error_goto_line`, `qbevent`, `cmem_sp`, `return_points`, `console` |

The script is rough. It matches by name with regular expressions, and it does not separate the program's own
labels and variables (about 1,900 names it did not find in libqb). The full list of what an interpreter calls is
`codegen-cpp`'s own table of built-ins, not five programs. Still, the result answers the question the
`SOMEDAY.md` row left open ("how much of libqb the generated C++ uses through inline functions and macros"): not
much. A second engine can call the 93 functions through `extern "C"` wrappers. The 10 header functions and 2
macros are rewritten in the shim or in Rust.

**The whole list of runtime entries.** The built-in table (`qb64rust_builtins`, generated from QB64pe's
registrations) names 389 different runtime entries: 219 `func_…`, 130 `sub_…`, 15 `std::…`, 13 `qbs_…`,
7 `qbg_…` and 5 others. Each row has the argument slots, the optional mask and the return type. So the wrappers
for these can be generated from the table, not written by hand. What the table does not cover is what
`codegen-cpp` writes itself, for strings, arrays, files and memory (`qbs_set`, `array_check`, `sub_get2`,
`mem_static_malloc`). Its source names 128 `func_…`, `sub_…`, `qbs_…` and `qbg_…` entries; how many of them are
also in the table was not counted.

**Global settings made at compile time.** The generated C++ sets some of libqb's globals as constants, such as
`int32 console=1;` and `int32 screen_hide_startup=0;` (from `$CONSOLE` and `$SCREENHIDE`). libqb reads them when
it starts. In a module built once they must be set from the program before libqb starts. This is the first thing
the spike has to solve.

**The front end.** The only uses of `std::fs` and `std::env` in `base`, `syntax`, `sema`, `ir` and `builtins` are
in tests (`syntax\src\program.rs`, `sema\src\certify.rs`, `sema\src\check\ops.rs`, `sema\src\opengl.rs`).
Their dependencies outside this repo are `astro-float-num` (in `sema`). Whether everything builds for a wasm
target was **not measured**: the Rust wasm targets are not installed on this machine.

**Sizes.**

- The front end and the IR: `syntax` 11,401 lines, `sema` 31,890, `ir` 5,838.
- The C++ back end that an interpreter would repeat: `codegen-cpp`, 11,524 lines.
- A program built for the wasm target today, libqb included, before compression. A console program
  (`verification\v20_h_select`): `.wasm` 549 KB and `.js` 239 KB, 0.8 MB together. A window program
  (`tests\corpus\screen\c01_text_cells`): `.wasm` 794 KB, `.js` 616 KB and `.html` 6 KB, 1.4 MB together. The
  size of the front end built for wasm was not measured.

**How long a wasm build takes.** `qb64rust -x <program> --target wasm`, release build of the compiler, on the
user's machine. The console program: 3.5 s. The window program: 4.4 s and 4.1 s. The first build in a new
folder took 25 s; why was not looked at. Two programs, one or two runs each, so these are rough.
- QBJS for comparison, from the fork at `266df99`: its compiler `qb2js.js` is 333 KB and its runtime `qb.js`
  206 KB, both JavaScript, before compression.

## 4. The options

### 4.1 Option A: an interpreter of the IR

A new crate reads the IR and runs it. It is written in Rust and built with the front end for
`wasm32-unknown-emscripten`. That target exists for "C/C++ interop or web APIs" and needs Emscripten's `emcc` to
link ([rustc book: wasm32-unknown-emscripten](https://doc.rust-lang.org/rustc/platform-support/wasm32-unknown-emscripten.html)).
It is Tier 2: Rust's CI checks that it builds, not that its tests pass
([rustc book: platform support](https://doc.rust-lang.org/stable/rustc/platform-support.html)).

It is linked once with libqb's wasm build into one module, which the website serves. In that module, the program
that libqb's `main` starts is a fixed one: it calls the interpreter with the IR the page produced. So libqb keeps
its `main`, its threads and its error flow as they are. Study 49 named that ownership as "the largest design
risk"; this layout avoids it, if the spike confirms it.

Pyodide works this way: CPython, an interpreter, compiled to WebAssembly with Emscripten, with C libraries
linked in ([pyodide.org](https://pyodide.org/)).

**Why the IR suits it.** The IR "names no libqb or `qbx.cpp` symbol" and its bodies are flat: statements,
labels and jumps (`crates\ir\src\lib.rs`). The rules about pending errors, evaluation order and stores are
written in the IR's own documentation, measured against QB64pe. An interpreter follows the same text as
`codegen-cpp`.

**It works in libqb's memory, not in Rust values.** libqb's functions take pointers to its own structures: a
string is a `qbs`, an array is libqb's descriptor block, a `TYPE` variable is a block of bytes, and `PEEK` and
`DEF SEG` read the emulated conventional memory. So the interpreter lays out every variable as the generated
C++ does. That layout is what `arrays.rs`, `cmem.rs`, `mem.rs` and `place.rs` of `codegen-cpp` encode, and the
interpreter repeats it, not only the order of evaluation.

**Each run needs a fresh copy of the module.** libqb keeps its state in globals and has no way to start again.
The page throws the module's instance away at the end of a run, and at Stop, and makes a new one for the next
Run. The browser keeps the compiled module, so this should be quick; the spike times it.

**The build risk: Rust in a threaded Emscripten module.** libqb's wasm build runs on threads, so the module has
shared memory. The linker then refuses any object not built with the `atomics` and `bulk-memory` features, and
Rust's ready-made standard library for this target is not built with them. The reported way through is to
rebuild the standard library with `-Zbuild-std` and `target-feature=+atomics,+bulk-memory`
([godot-rust book: Export to Web](https://godot-rust.github.io/book/toolchain/export-web.html);
in 2026, the pull requests that add this target to
[nix](https://github.com/nix-rust/nix/pull/2805) and [mio](https://github.com/tokio-rs/mio/pull/1969) build
their tests the same way).

Measured on 2026-12-04, with this repo's pinned Rust 1.99.1 and Emscripten 7.0.0 from `..\emsdk`. A Rust
library that uses `Vec`, `String` and `HashMap` was linked into a C++ program built with `-pthread`, which
calls it from two threads and from `main`:

| Build of the Rust library | Result |
|---|---|
| As it comes | Refused: `--shared-memory is disallowed by threadlink….o because it was not compiled with 'atomics' or 'bulk-memory' features` |
| Our crate with `-C target-feature=+atomics,+bulk-memory` | Refused, now for the standard library's own object: `… disallowed by panic_unwind….o …` |
| The same, and `-Zbuild-std=std,panic_abort` with `RUSTC_BOOTSTRAP=1` | Links, and runs under Node: `threads: 500500 500500, main: 500500`. The standard library took 66 s to build |

So the risk is real, and there is a way through with the pinned compiler. No second compiler is needed, only
its `rust-src` component. But `-Zbuild-std` is an unstable flag, and `RUSTC_BOOTSTRAP=1` is the switch that
lets a stable compiler take one; Rust does not support that use. The test was one small library, not the
front end. There are two ways:

- **The unstable flag for this one build.** The crates stay the same. The page's module is built with
  `-Zbuild-std`, by the pinned compiler or by a nightly pinned by date. An update of Rust can break it, so
  the build of the module is a step of `check`.
- **The interpreter's loop in C++, inside libqb's module.** The front end is a module of its own, built with
  stable Rust for `wasm32-unknown-unknown` with no threads. It hands the program over as a compact encoding of
  the IR. The C++ loop includes libqb's headers, so the header functions, the macros and the structures come as
  they are, with no shim. The price: an encoding of the IR to keep in step (the IR has none today), and a part
  of the compiler that is not in Rust.

The spike's first task is to link the real front end into libqb's threaded module this way. Its result, and
the user's answer to question 4, decide which of the two is spiked.

**What it gives beyond the page:**

- **Instant runs on the desktop**: the same interpreter linked natively with a prebuilt libqb. No C++ compiler
  is needed to run, only to ship an executable (`01-basic-revival.md` §4.2 items 2 and 5). libqb's objects
  depend on the program's `DEPENDENCY_*` flags today, so a prebuilt one would have all of them on.
- **An Immediate window** and BASIC expressions in the debugger.
- **A cross-check of the IR.** Two back ends that disagree point at a bug in one of them.

**What it costs:**

- A crate of about the size of `codegen-cpp`, and a C++ shim of `extern "C"` wrappers over libqb.
- Slower programs. A program that computes heavily runs slower interpreted than compiled. How much slower is
  not measured; the spike times one tight loop both ways.
- Two back ends to keep equal, for good. Each language change is made twice. Each has a known list.

### 4.2 Option B: WebAssembly emitted from the IR

A new back end writes WebAssembly from the IR, in the page. The page loads it as a side module into a main
module that holds libqb. Emscripten supports this: one main module with the JavaScript runtime and the system
libraries, and side modules of plain WebAssembly, loaded with `dlopen`
([Emscripten: Dynamic Linking](https://emscripten.org/docs/compiling/Dynamic-Linking.html)).

Its advantage is speed: the program runs as compiled code. Against it:

- **Threads.** The same page says that `dlopen` with pthreads needs care, because the table of function pointers
  must be kept in step across threads. libqb runs the program on its own thread.
- **Size.** Chromium does not compile a module over 8 MB synchronously on the main thread; Emscripten offers
  `emscripten_dlopen` for that (same page). A program's side module is small, so this likely matters little.
- **The same shim.** The emitted code calls the same libqb functions, so it needs the same wrappers as option A.
- **A code generator of its own** (types, locals, control flow), harder to debug than an interpreter.
- **Nothing for the desktop.** It still needs a linker there.

### 4.3 Option C: QBJS's way

QBJS compiles BASIC to JavaScript in the page and runs it on a runtime written in JavaScript. `studies\51` §4.2
(options F and G, in its archived part) weighed this for the web target and turned it down: QB64pe fidelity would depend on rewriting
libqb in JavaScript. `..\basic-renaissance\19-qbjs-fork-review.md` §7.1 shows what that costs QBJS. Several of
its bugs come from a compiler without a parse tree, and its runtime keeps per-image state in one variable.

Using QBJS itself as the playground is the same option with no work: it exists today. The visitor would be
writing QBJS's dialect, not QB64pe's.

qbjc (`jichu4n/qbjc`, TypeScript, Apache-2.0) is a second working example, for QBasic and QuickBASIC rather
than QB64. Its playground at qbjc.dev has a Monaco editor, compiles in the page, and runs the program in
xterm.js, a terminal emulator. It has no graphics, sound, file I/O or `ON ERROR`; its README says it runs just
enough for `NIBBLES.BAS`. Its Monaco highlighter is a package of its own, `monaco-qb`, on npm. Read on
2026-12-16 from its README and file list.

What QBJS shows that any of the options should take:

- **People want it.** QBJS is the QB64 community's playground, and QB64pe's IDE has a "QBJS Web Build" dialog
  (`studies\51` §2, in its archived part).
- **The share link.** QBJS puts the whole program in the link: `#code=` followed by the source compressed with
  LZUTF8 and encoded as Base64 (`_shareProgram` in `qbjs-ide.js`). There is no server to keep programs. A
  `mode=` part chooses how the link opens: the IDE, Play or Auto. An Export makes a folder to host.
- **The compiler runs in the page,** in a few hundred KB. The size of our front end built for the page is
  something step 1 measures.

### 4.4 Option D: the C++ compiler in the page

The route the user quoted asks for "a back end that needs no C++ compiler". The other way to have no server is
to bring the C++ compiler into the page. Emception is a project that runs Emscripten's tools in the browser:
clang, the linker and the other LLVM tools packed into one WebAssembly file
([forkbook/emception](https://github.com/forkbook/emception), a fork of `jprendes/emception`). The page would
run our front end and `codegen-cpp`, compile `qbx.cpp` with it, and link against libqb's objects, which the page
also downloads.

- **For it:** one back end. Every program that builds for the wasm target today would run, with the same
  behavior, and nothing new to keep equal.
- **Against it:** the download. The npm package is 291 MB unpacked
  ([npm: emception](https://www.npmjs.com/package/emception)); how much of that a page must fetch was not
  found. A native compile of `qbx.cpp` takes 1.5 to 2.3 s (`08-interpreter-and-fast-runs.md` §4), and clang
  running as WebAssembly is slower; by how much was not measured. The project calls itself a work in progress,
  and its Emscripten version would have to match the one libqb's objects are built with.

Claude's view: a playground that starts with such a download is not instant, and it gives nothing on the
desktop. But it is the only option that lets a visitor edit and run with no server and no second back end. If
a spike of option A shows the two back ends are hard to keep equal, this is the one to measure next.

### 4.5 Option E: examples built ahead of time

The website's build compiles programs with the wasm target that exists, and each gets a Run button on its
page. The candidates are the reference's examples (333 at the last full run, `STATUS.md`) and the guide's
programs. A visitor runs them and cannot change them.

- **For it:** nothing new in the compiler. The web folder of a build, its two headers and its service worker
  are built (OpenSpec change `wasm-publish`). Each program behaves as on the desktop.
- **Against it:** it is not a playground: no editing. Each program carries its own copy of libqb, 0.8 to 1.4 MB
  before compression (§3). For 333 programs that is about 260 to 470 MB on the site, and about 20 minutes of
  building at 4 s each, one at a time. How well the files compress was not measured. One libqb shared by all
  the programs would need the dynamic linking of option B.
- **Not measured:** how many of the examples build for the wasm target. Those that use a word the target
  rejects would get no button.
- A page with a Run button needs the two headers or the service worker (§5, the last paragraph).

### 4.6 Option F: compile on a server

The first route of `01-basic-revival.md` §4.2. The page sends the program to a server. The server runs
`qb64rust --target wasm` and sends back the `.js` and `.wasm`, which run in the visitor's browser.

- **For it:** nothing new in the compiler, and one back end. Every program the wasm target builds runs, with
  the same behavior. It is how the playgrounds of several compiled languages work; that claim is from Claude's
  memory and was not checked.
- **The server compiles and never runs the program.** The program runs in the visitor's browser. So the server
  does not need a sandbox for running strangers' code, which is the hard part of most playgrounds. What it must
  still do: refuse `DECLARE LIBRARY` with a header and any `$INCLUDE` or `$EMBED` outside the files it offers,
  so that no stranger's C++ is compiled and none of its own files are read; limit the time and memory of a
  build; and limit requests per visitor.
- **The wait:** about 3.5 to 4.4 s a build on the user's machine (§3), plus the network. A cache keyed by the
  program's text makes a shared link, or an unchanged example, start at once.
- **Against it:** a server to pay for and look after. It needs the compiler, libqb's objects and the
  Emscripten SDK (815 MB, `SOMEDAY.md`). GitHub Pages cannot do this; it takes a host that runs a container.
  What that costs, and how fast a small one builds, were not measured or looked up. The playground stops
  working when the server does.
- **With option E:** the examples start at once from the site, and only an edited program goes to the server.

### 4.7 The addition: the front end in the page

`syntax`, `sema` and `ir` built to WebAssembly and loaded by the page, so that the editor shows errors and
warnings while the visitor types, with no request to a server. It runs nothing. It goes with every option:
A, B and D need the front end in the page anyway, and with E and F it makes the page answer before a build
does. It is step 1 of §5, where what it takes is written.

## 5. Steps, if option A is chosen

Each step ends with a result the user sees, and each is a point to stop. Step 1 is the addition of §4.7 and
stands without the rest.

1. **The front end in the page.** A direct change: build `base`, `builtins`, `syntax`, `sema` and `ir` for
   `wasm32-unknown-unknown`, with stable Rust and no Emscripten. Add a small page that checks a program and
   shows its diagnostics. Record the size of the module and how long a check of Civil War Strategy takes. This
   is needed by options A, B and D. Such a module uses no threads, so its page needs neither of the two
   headers, and on its own it gives the reference's examples a "check" button.
2. **The spike.** First, the build of §4.1 with the real front end and libqb's threaded module. Then a small
   interpreter, only what the 22 programs of `tests\wasm\slice.list`
   need, in Rust or with its loop in C++ as that result says. It is linked
   with libqb's wasm build and runs under Node, through `run_legacy_tests.py --platform wasm`, against the same
   recordings. Record what blocks: the shim, the settings fixed at compile time (§3), libqb's start and end,
   a second run in a fresh instance, `ON ERROR`, `ON TIMER`. Time one tight loop interpreted and compiled. The
   spike's code is not kept. Its
   result is a section added to this study, with what it shows about options A and B.
3. **The interpreter.** An OpenSpec change, if the spike holds. It runs the verification family's console
   programs, and then its window programs in `tools\wasm\browser.mjs`, with a known list of its own.
   `tests\differential` gains a check that the two back ends give the same output.
4. **The playground.** A page on the website (`..\qb64rust-website`): an editor, Run, Share as QBJS does,
   examples from the guide and the reference. The page is static, so GitHub Pages can host it with the service
   worker already built for hosts without the two headers.
5. **Instant runs on the desktop.** Optional, after step 3: `qb64rust` runs a program through the interpreter
   when asked, with the C++ build kept for shipping.

The machine time that stays: the verification family through a second back end at each merge. Study 49 §7
estimated that this doubles the family's run. That is likely too high: an interpreted run has no C++ build, and
the build is most of a program's time today (2.3 s for a three-line program, study 49 §4). It was not measured;
the spike's 22 programs give the first figure.

A page that runs programs needs the two headers, and so does every page that frames it: a frame gets threads
only when its whole chain of parent pages is cross-origin isolated
([web.dev: A guide to enable cross-origin isolation](https://web.dev/articles/cross-origin-isolation-guide)).
So a runnable example inside a reference page puts the headers, or the service worker, on the reference's
pages too. A link that opens the playground in its own tab avoids that.

## 6. The panel

The usual five roles, and two more: a **web platform engineer**, because the product is a page; and a
**teacher**, because the playground is for people who cannot or will not install anything (`01-basic-revival.md`
§4.2 names schools).

- **On the whole list** (added when options E and F joined it): the pragmatic and test engineers would take E,
  then F, with the addition, and leave the interpreter in `SOMEDAY.md`. Their reason is that a server is a
  smaller and more ordinary cost than a second back end held to 4,393 verification programs. The compiler
  engineer would still run the spike of option A, because it is cheap and shows what A would really cost. The
  QB64 engineer accepts any option but C, since the others keep libqb. The teacher wants editing, so E alone
  is not enough for a class. All agree that A is worth its cost only if running with no C++ toolchain is a
  goal in itself. The views below were written for option A.
- **Pragmatic engineer:** steps 1 and 2 are cheap and settle the question. Do not promise a playground before
  the spike. The second back end is the lasting cost; step 3 is where to decide for real.
- **QB64 engineer:** keep libqb. That is the reason to do this instead of contributing to QBJS. Programs that
  use `DECLARE LIBRARY` will not run in the page; say so on the page, not in an error.
- **Compiler/languages engineer:** option A. The IR was made ABI-neutral for this, and its rules are written down.
  The risk is the rules that live only in `codegen-cpp`'s code. The differential check of step 3 finds them.
  Option B is a second code generator for a speed the playground's programs do not need. A loop in C++ would
  have libqb's structures for free, which is most of the layout work, so it is not only a fallback.
- **Rust engineer:** the front end is ready, and the parser does no I/O. The work is the boundary with libqb:
  `extern "C"` wrappers, `qbs` strings owned by libqb, and globals written from Rust. Keep all `unsafe` in one
  module of the interpreter crate. Pin the Emscripten version with the one the wasm target already uses.
  On the build: an unstable flag for one module is a smaller cost than an interpreter in C++ and an encoding
  of the IR. But it can break at any Rust update, so a `check` step must build the module.
- **Test engineer:** the recordings already exist, and so does the runner for the wasm platform. The spike's
  measure is simple: how many of the 22 pass. In step 3, run the family through both back ends in the VM, and
  size runs to the change (working rule 4).
- **Web platform engineer:** check that the front end's module loads fast on a phone, and cache it with the
  service worker. Open the playground in its own tab from the reference's examples; do not frame it. Put the program in the link's fragment, as QBJS does, so that it is never sent to a server.
- **Teacher:** Share matters more than speed. A class works from a link the teacher gives. Errors in plain words
  matter more in the page than in VS Code (`01-basic-revival.md` §4.2 item 4).

## 7. Questions for the user

Questions 3 to 5 matter only if option A is among those chosen.

1. **Which options?** Any of A to F of §4, alone or together. The question under it: is running with no C++
   toolchain a goal in itself (a beginner's install, instant runs on the desktop, an Immediate window), or is
   the goal a playground?
   *Panel:* for a playground alone, E, then F. For the wider goal, A, and then F is not needed. See §6, "On the
   whole list".
2. **The addition now?** Build the front end for the page (§4.7) as a direct change, whatever else is chosen?
   *Panel:* yes. It goes with every option, and it measures the module's size.
3. **Spike B too?** If A is chosen, spike option B as well, to compare?
   *Panel:* A only. B's one advantage is speed, and the spike measures how much A gives up.
4. **An unstable Rust flag.** An interpreter in Rust links into libqb's threaded module only with
   `-Zbuild-std` (§4.1, measured). Is that acceptable for this one build, with a `check` step that builds the
   module? Or is the loop written in C++?
   *Panel:* split. The Rust engineer takes the flag, with the pinned compiler. The compiler engineer would
   spike the C++ loop too, because libqb's structures come free there. The pragmatic engineer takes the flag
   for the spike and decides for good at step 3.
5. **The desktop.** If A is chosen, are instant runs on the desktop (step 5) built too?
   *Panel:* yes, after the page. It comes almost free once step 3 is done.
6. **QBJS.** Unless option C is chosen, is QBJS only how Civil War Strategy reaches the web until our playground exists?
   This is also question 5 of `..\basic-renaissance\19-qbjs-fork-review.md` §8.
   *Panel:* yes. Keep fixing bugs in the fork and offering them to upstream QBJS, but do no deep work on its
   compiler.

## 8. Sources

- Emscripten, Dynamic Linking: <https://emscripten.org/docs/compiling/Dynamic-Linking.html> (read through a
  search result's summary, 2026-12-04).
- The rustc book, `wasm32-unknown-emscripten`:
  <https://doc.rust-lang.org/rustc/platform-support/wasm32-unknown-emscripten.html>, and platform support:
  <https://doc.rust-lang.org/stable/rustc/platform-support.html> (read through a search result's summary).
- Pyodide: <https://pyodide.org/> ("a port of CPython to WebAssembly/Emscripten", read through a search result's
  summary).
- Rust in a threaded Emscripten module: the godot-rust book, Export to Web:
  <https://godot-rust.github.io/book/toolchain/export-web.html>, and the pull requests
  <https://github.com/nix-rust/nix/pull/2805> and <https://github.com/tokio-rs/mio/pull/1969> (all read
  through a search result's summary; no page of Rust's own documentation was found for it). The measurement
  of §4.1 is this study's own.
- Emception: <https://github.com/forkbook/emception> and <https://www.npmjs.com/package/emception> (read
  through a search result's summary).
- Cross-origin isolation of framed pages: <https://web.dev/articles/cross-origin-isolation-guide> (read through
  a search result's summary).
- QBJS: the fork `..\qbjs` at `266df99`, read 2026-12-04: `index.html` (the share dialog), `qbjs-ide.js`
  (`_shareProgram`).
- qbjc: <https://github.com/jichu4n/qbjc>, its `README.md` and `monaco-qb\README.md`, read through `gh api`
  on 2026-12-16. The playground itself was not opened.
- This repo: `crates\ir\src\lib.rs`, `tests\wasm\README.md`, `tools\wasm\README.md`, `studies\51`, `SOMEDAY.md`.
