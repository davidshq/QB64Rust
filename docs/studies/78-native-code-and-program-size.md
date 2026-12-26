# 78. Native code generation and program size, on the desktop, the web and phones

**Status:** open until the user answers §9. Written by Claude on 2026-12-26. Steps 1 and 2 of §8 are built
(OpenSpec change `libqb-without-streams`). "Today" in this study means before them.

**Question:** should QB64Rust generate machine code itself instead of C++? Would its programs then be tens of
kilobytes instead of megabytes? What would it mean for the web target and for phones later? (user, 2026-12-26)

## 1. Summary

- **Size comes from the libraries we link, not from generating C++.** In our 819 KB console "hello", the C++ standard
  library is the largest part, 355 KB of the 654 KB the link map counts. libqb is 203 KB, the C library 78 KB, and
  the program's own code 13 KB. A back end of our own, linked to the same libqb, could change only that last part.
- **Two pieces of the C++ library are most of a small program's extra weight:** its locale code, which streams pull
  in, and its name demangler. In a trial without them, the console "hello" went from 819 KB to 369 KB, and its web
  build from 711 KB to 546 KB.
- **On the web, `-Oz` is the other big gain.** With both changes, a console program's files go from 208 KB to 86 KB
  compressed, and a window program's from 331 KB to 221 KB. A build takes longer, so it suits only a release build.
- **A large game gains less.** Civil War Strategy is 5.48 MB. Without streams it is 5.30 MB, and with `-Os` too
  it is 4.32 MB. Sound, images and fonts are most of it, and its own code is a quarter.
- **Tens of kilobytes needs a small new runtime.** No choice of back end gets there with libqb.
- **For the web and phones, a native back end does not help.** Cranelift lists no WebAssembly output. The chosen way
  to phones is the web build. A native phone app would need Android's or Apple's C++ tools for libqb in any case.
- **Recommendation:** add a small release build for the web, and do not build a native back end now. §8 says what
  would change that. The streams and the demangler are out.

## 2. What was measured

On 2026-12-26, on the user's Windows machine, with the release build of `qb64rust` at `e5c44213` plus the working
tree, llvm-mingw 20260922 and Emscripten 7.0.0. The scratch files are in `target\scratch\2026-12-26-size\` and are
not kept.

- `con` is `$CONSOLE:ONLY`, `PRINT "hello"`, `SYSTEM`. `win` is `PRINT "hello"` in a window.
- **"No streams"** is a scratch copy of libqb. Its core files (`libqb.cpp`, `gfs.cpp`, `graphics.cpp`,
  `text-output.cpp`, `logging.cpp`) use a 100-line shim over the C library's files in place of C++ streams. A stub
  replaces the demangler.
- **`-Os` and `-Oz`** replace every `-O` level in libqb's makefiles. They also apply to the program's code, and for
  the web to the link.

**What was checked:** `con` prints `hello` in every variant.
A program that writes, appends, reads and patches a file gives the same output with "no streams" as today,
on Windows and under Node. Only the run under Node tested the shim for files: on Windows, `gfs.cpp` reads and
writes through Windows' own functions and uses no streams.

**What was not:** no window program was run, on the desktop or in a browser. No test suite was run on any variant.
How `-Os` and `-Oz` change a program's speed was not measured.

### 2.1 Windows

| Build | `con` | `win` | Civil War Strategy |
|---|---|---|---|
| Today | 819 KB | 1,526 KB | 5,476 KB |
| `-Os` | 751 KB | 1,417 KB | not built |
| No streams | 369 KB | 1,076 KB | 5,299 KB |
| Both | 324 KB | 989 KB | 4,320 KB |
| Today with `-f:OptimizeCppProgram=true` (`-O2`) | not built | not built | 5,289 KB |

For scale: C's `puts("hello")` is 11 KB with the same clang, and C++'s `std::cout << "hello"` is 788 KB.

### 2.2 The web

The `.wasm` and the `.js` file together, and in brackets the same compressed with gzip, which is what a visitor
downloads from a host that compresses.

| Build | `con` | `win` |
|---|---|---|
| Today | 711 KB (208 KB) | 1,369 KB (331 KB) |
| No streams | 546 KB (159 KB) | 1,223 KB (290 KB) |
| `-Oz` | 369 KB (132 KB) | 872 KB (260 KB) |
| Both | 248 KB (86 KB) | 766 KB (221 KB) |

Today's wasm build passes no `-O` level when it links. Emscripten's documentation says that linking with `-Os` or
`-Oz` makes it work more on size ([Optimizing Code](https://emscripten.org/docs/optimizing/Optimizing-Code.html)).
The `.js` file alone went from 239 KB to 94 KB for `con`. Emscripten's `--closure 1`, which shrinks the
JavaScript further, was not tried.

The cost is build time. `con` went from about 4.1 s to 6.3 to 7.1 s. `win` went from about 5 s to between 10 and
22 s, and those three runs varied too much to trust.

### 2.3 What fills an executable

From the linker's maps of today's Windows builds:

| Part | `con` | `win` | Civil War Strategy |
|---|---|---|---|
| The program's own code | 13 KB | 13 KB | 1,346 KB |
| libqb's core (`libqb\src`, `libqb.cpp`) | 196 KB | 295 KB | 404 KB |
| The C++ library's locale code | 181 KB | 181 KB | 184 KB |
| The C++ library's demangler | 128 KB | 128 KB | 128 KB |
| The C library | 78 KB | 78 KB | 83 KB |
| glad, which loads OpenGL (`gl.o`) | – | 194 KB | 194 KB |
| GLFW's input, most of it a table of game controllers (`input.o`) | – | 116 KB | 116 KB |
| miniaudio (`miniaudio.o`) | – | – | 477 KB |
| hqx, which scales images (`hqx.o`) | – | – | 196 KB |

What this shows:

- **In Civil War Strategy the locale code stays without our streams.** Other parts still use it.
  `unicode.h`, which the font code includes, uses `std::wstring_convert`. The sound code's `primesynth.cpp` and
  `VSTiPlayer.h` include streams.
- **The game controller table is linked into every window program**, also one that reads no controller.
- **miniaudio is the largest single library.** Which of its parts a program can leave out was not looked at.

### 2.4 Where a build's time goes

A build of `con` takes about 0.88 s. Each figure is the best of three runs:

| Stage | Time |
|---|---|
| Our front end, to the IR | about 0.06 s |
| The C++ compile of `qbx.cpp` | 0.19 s |
| The link | 0.15 s |
| Two `objcopy` steps | 0.09 s |
| The rest: `make`, reading the header lists, our own checks and copies | about 0.4 s |

A native back end would save at most the 0.19 s here. The largest part is our own overhead, which can be cut
without one. For Civil War Strategy, a whole build takes 5.1 s, and its compile was not timed on its own.

## 3. The ways to generate native code

| Way | Desktop | Web | Phones | Cost that stays |
|---|---|---|---|---|
| **A. C++, as now** | Works | Works, by Emscripten | The same C++ can go through Android's and Apple's compilers | A C++ toolchain on the user's machine |
| **B. Cranelift from the IR** | x86-64 and ARM64 | No: a separate back end | ARM64 code, but libqb still needs the phone's own tools | A second back end kept equal to the first |
| **C. LLVM from the IR** | Yes | Yes, LLVM has a WebAssembly target | As B | As B, and LLVM built into our compiler: `libLLVM-23.dll` alone is 78 MB |
| **D. Our own machine code** | One processor at a time | No | As B | As B, for each processor |
| **E. An interpreter of the IR** (`studies\61`, option A) | Runs with no toolchain, but ships no small native program | Runs in the page | As the web | As B, and slower programs |

- **Cranelift's processors** are x86-64, ARM64, s390x and riscv64
  ([its README](https://github.com/bytecodealliance/wasmtime/blob/main/cranelift/README.md)). WebAssembly is not in
  that list.
- **Cranelift's code** ran about 14% slower than LLVM's in the README's own figures, which are for WebAssembly
  programs. It compiled about ten times faster.
- **QBNex has gone this way.** It runs its IR on a virtual machine with a Cranelift JIT, and its "hello" is about
  4.8 MB (`studies\75` §2.2).
- **That LLVM has a WebAssembly target** is from general knowledge: Emscripten is built on it.

**Generating C in place of C++** (the user's question, 2026-12-26) is a variant of A, and is not recommended:

- It would not make programs smaller. The same clang compiles both, and the C++ library comes in through libqb.
- The generated code is already close to C. Civil War Strategy's 118,487 lines hold 2 templates, 35 uses of `std::`
  and no `try`. The C++ is in the headers around it: `TRY` uses a destructor, and lists and maps use `std::vector`.
- libqb's 59 headers are C++, and none declares its functions `extern "C"`. C code would need a C interface to it.
  Cranelift and the interpreter need that same interface.
  - The headers do not have to be C++. Given to clang as C, 5 pass. 31 stop first at one thing in `qbs.h`, a missing
    `struct` before a type's name, and about 18 at a C++ include such as `<cstdint>`.
  - What is really C++ is less: about 20 function names with several parameter lists (`qbs_str`, `func_environ`),
    templates in 8 headers, and default arguments in 6.
  - One separate C header, written mostly from the table of built-ins, is less work than converting them. It also
    leaves the files close to QB64pe's, whose fixes we take.
- `DECLARE LIBRARY` with a C++ header would still need C++.
- C would open the way to a very small compiler for quick runs. TinyCC says it is about 100 KB for x86, with its
  linker, and several times faster than gcc ([its page](https://bellard.org/tcc/)). It could not build libqb, and
  whether it can link to one built by clang on Windows was not checked.

**What B, C and D have in common:**

- `codegen-cpp` is about 14,400 lines. The new back end repeats its work, and each language change is then made in
  both. The verification programs, 4,719 at the last full run, run through both at a merge.
- The runtime headers in `crates\codegen-cpp\src\*_rt.h`, 1,675 lines of C++ for collections, text and `TRY`, would
  need a form that is compiled ahead of time.
- The debugger reads the debug information that clang writes. The new back end would have to write its own.
- `DECLARE LIBRARY` with a C or C++ header still needs a C++ compiler. So the C++ back end stays.
- A linker and a prebuilt libqb still have to be shipped.

**What a native back end could do for size:** it only touches the program's own code. For Civil War Strategy, `-O2`
cut that code from 1,346 to 1,160 KB, and the trial with `-Os` cut it to 994 KB. So C++ can already give much of
what better code would.

## 4. A smaller toolchain

This is the cheaper way to most of what a native back end promises: a small install. The installed toolchain is
505 MB here, from a 190 MB download. What a build needs, by file:

| Part | Unpacked | gzip, file by file |
|---|---|---|
| Compiler, linker, `objcopy`, `windres`, `make` | 136 MB | 54 MB |
| Headers | 125 MB | 15 MB |
| Libraries for x86-64 | 65 MB | 11 MB |
| For the debugger: `lldb` and its Python | 70 MB | 26 MB |

That is about 80 MB to download without the debugger, and 106 MB with it. It is an estimate: the list of files was
made by hand, and no program was built with only those files.

The cost is that the toolchain would no longer be llvm-mingw's own release, byte for byte (`DECISIONS.md`
2026-10-26). We would publish a package of our own, with its licenses and checksum, at each update.

## 5. The web

- **Size matters most here**, because a visitor waits for the download. A small console program can go from 208 to
  86 KB compressed.
- **The stream change carries over.** It is in libqb, which both targets share.
- **`-Oz` fits a build for publishing, not each run**, because of the build time in §2.2.
- **Speed must be measured first.** `-Oz` favors size over speed, and it would also apply to libqb's drawing and
  sound code, which is built with `-O3` today. A mix is possible: `-O3` for those files, `-Oz` for the rest and the
  link.
- **A playground is another question.** `studies\61` compares its options. Of the ways in §3, only an interpreter or
  a WebAssembly back end would serve it. Cranelift would not, so building it for the desktop would lead to a third
  back end.

## 6. Phones

`studies\51` §7 lists three ways to a phone, and the browser comes first (user, `DECISIONS.md` 2026-11-20).

| Way | What size and native code mean for it |
|---|---|
| **P1. The web build in the phone's browser** | Everything in §5 applies, and more so on a mobile connection |
| **P2. The web build in a store wrapper** | On Android, a Trusted Web Activity opens the game's site, so the download is the web build's again. A Capacitor app would hold the files inside it |
| **P3. A native app** | libqb is C++, so it needs Android's NDK, or Xcode on a Mac. Once those tools are there, they compile our generated C++ too. A native back end saves nothing |

- **Store limits are no concern.** Google Play allows 200 MB compressed for an app's base module
  ([Play Console Help](https://support.google.com/googleplay/android-developer/answer/9859372)), and Apple 4 GB
  uncompressed ([App Store Connect Help](https://developer.apple.com/help/app-store-connect/reference/app-uploads/maximum-build-file-sizes/)).
  Civil War Strategy's executable is 5.5 MB.
- **An app that compiles programs on the phone is different.** Apple's guideline 2.5.2 lets an app download and run
  code only in narrow cases, such as teaching, and then the user must be able to see and edit the source
  ([App Review Guidelines](https://developer.apple.com/app-store/review/guidelines/)). Secondary sources say iOS
  apps may not make machine code at run time; that was not confirmed in Apple's own text. Under such a rule, an
  interpreter fits and a JIT does not.
- **Taking streams out helps P3 a little**: less of the C++ library to carry. Nothing was built for a phone, so
  there is no figure.

## 7. Other languages

| Language | How it makes programs | A small program |
|---|---|---|
| Go | A compiler and linker of its own | "A couple of megabytes" with `fmt.Printf`, because of its runtime, type information and debug information ([FAQ](https://go.dev/doc/faq)) |
| Python | An interpreter. Its optional JIT needs LLVM only when Python itself is built ([PEP 744](https://peps.python.org/pep-0744/)) | No executable of its own |
| FreeBASIC | Assembly by default for 32-bit x86, C through gcc for 64-bit ([`-gen`](https://documentation.help/FreeBASIC/CompilerOptgen.html)) | Tens of kilobytes (`studies\47` §4, from general knowledge) |
| BlitzMax NG | Writes C, which a C compiler builds ([bcc](https://blitzmax.org/docs/en/tools/bcc)) | Not found |
| Rust | LLVM | About 270 KB stripped, by users' reports ([forum](https://users.rust-lang.org/t/size-of-the-executable-binary-file-of-an-application/62160)) |
| Nim | Writes C, which gcc or clang builds ([guide](https://nim-lang.org/docs/nimc.html)) | Not found. `--opt:size` and stripping are its advice ([FAQ](https://nim-lang.org/faq.html)) |
| Zig | Its own x86-64 back end for debug builds, about five times faster to compile; on Windows still LLVM ([0.15.1](https://ziglang.org/download/0.15.1/release-notes.html)) | Not looked up |
| C# with Native AOT | Compiles ahead of time and leaves out unused code | 2.16 MB, or 1.53 MB with culture data and messages off ([runtime issue 80165](https://github.com/dotnet/runtime/issues/80165), an older figure) |
| JavaScript with Deno | Puts the whole runtime in the file | About 70 MB ([deno compile](https://docs.deno.com/runtime/reference/cli/compile/)) |
| Elixir | A release holds the Erlang runtime ([mix release](https://hexdocs.pm/mix/Mix.Tasks.Release.html)) | A folder, not one program |
| Clojure | Java bytecode, or GraalVM's native image | About 13 to 17 MB, one user's report of 2022 ([log](https://clojurians-log.clojureverse.org/graalvm/2022-11-25)) |
| TinyGo | LLVM, with a small runtime | Made because Go's own "hello" is about 1 MB, which its FAQ puts down to the runtime ([FAQ](https://tinygo.org/docs/concepts/faq/why-a-new-compiler/)) |
| C with our clang | LLVM | 11 KB (§2.1) |

These sizes come from different years, systems and settings, so they show the scale and not a ranking. No source was
found for F#, Visual Basic .NET, Xojo or True BASIC.

**On the web**, Go's smallest file is about 2 MB, or 500 KB with gzip. Its wiki sends those who need less to
TinyGo, where 10 KB is not unusual, but which takes only part of Go
([Go wiki](https://go.dev/wiki/WebAssembly)). FreeBASIC links its graphics library only into programs that use it
([pull request 132](https://github.com/freebasic/fbc/pull/132)), as we do with libqb's parts.

Go has a native back end and larger programs than ours. Its FAQ gives 750 KB for a static C "hello" on Linux. In
each case the runtime sets the size.

## 8. Recommendation and the panel

**Do, in this order:**

1. **Take C++ streams and the demangler out of libqb's core files.** Built (OpenSpec change
   `libqb-without-streams`). A console program is 368 KB on Windows, and 470 KB for the web.
2. **Then take the locale code and streams out of the font and sound code.** Built in the same change. Civil War
   Strategy is 5,021 KB.
3. **A small web build for publishing**, with `-Oz`, once its speed is measured on a game.
4. **Look at the game controller table, glad and miniaudio.** Together 787 KB in Civil War Strategy. How much of
   that can go is not known.

**Not now:** a native back end. **What would change that:** running with no C++ toolchain becomes a goal in itself,
and the smaller toolchain of §4 is not small enough. Then compare Cranelift with the interpreter of `studies\61`,
since only the interpreter also gives a playground.

**The panel.** The usual five, with a **web platform engineer** and a **mobile engineer**, because the question
covers both targets.

- **Pragmatic engineer:** step 1. The trial shows the gain, and it needs no new mechanism. A second back end for
  13 KB of code is the wrong trade.
- **QB64 engineer:** keep libqb and its behavior. Watch `OPEN`'s modes and error numbers in step 1, since old
  programs depend on them.
- **Compiler engineer:** a native back end is a good project for speed of compiling or for independence, not for
  size. If it comes, choose it together with the playground, or we end up with three back ends.
- **Rust engineer:** Cranelift is the natural fit in Rust. But the work is libqb's interface and the debug
  information, not the machine code.
- **Test engineer:** step 1 changes libqb's objects, so every program's pass key changes and the next merge runs
  every program. Do steps 1 and 2 in one change, so that this happens once.
- **Web platform engineer:** step 3 matters more than step 1 for a window page. Measure frame rate before making
  `-Oz` the default for publishing.
- **Mobile engineer:** nothing here changes the plan. The web build comes first, and touch and keys are its real work.

## 9. Questions for the user

1. **A small web build for publishing (step 3)?** Claude recommends yes, after a speed measurement. It would be an
   option, not the default for each run.
2. **Is working with no C++ toolchain a goal in itself?** `studies\61` §7 asks the same. If yes, the next step is to
   try the smaller toolchain of §4. If no, a native back end stays in
   `docs\todo\someday\runtime-and-platforms.md`.
3. **Are tens of kilobytes a goal in itself?** That means a new small runtime for console programs, beside libqb.
   Claude recommends no: about 300 KB is within reach without one.
