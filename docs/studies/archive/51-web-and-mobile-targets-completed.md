# 51 — Web and mobile targets: archived parts

Parts of `studies\51-web-and-mobile-targets.md` moved here unchanged on 2026-11-29, under the same headings.
They describe the web target (W0 to W2), which is built; milestone M9 closed on 2026-11-28 (`DECISIONS.md`).
What was built is in the archived OpenSpec changes `wasm-console`, `wasm-pointer-width`, `wasm-window` and
`wasm-publish`. The SDK measurements of "Still open" were made in `wasm-console` (its design, "Measured"),
except `-sWASM=0` with threads, which no longer matters since that output is not used (§4.3). The phone
steps, the one-thread build and question 5 stay open in the study. Read only when needed (`CLAUDE.md`
working rule 7).

## 2. QBJS, more closely

`boxgaming/qbjs` runs QB64-style BASIC in the browser
([README](https://github.com/boxgaming/qbjs): MIT, about 85 stars, 615 commits, no tagged release). Its
compiler is `tools\qb2js.bas`, a BASIC program that writes JavaScript. It is written in QBJS's own dialect
(`Import`, `As Object`, `AndAlso`), so QBJS compiles it (`node qbc tools/qb2js.bas qb2js.js`) and QB64pe cannot.
`boxgaming/gx` holds a copy that `studies\archive\44` describes as written in QB64.
A JavaScript runtime and the GX game engine come with it. QB64pe's IDE has a "QBJS Web Build" dialog that runs
it (`studies\archive\04` §2.1). Programs can be written and run in its online IDE, but they do not need it. QB64pe's
`internal\support\converter\qbjs-build.bas` compiles ahead of time with Node (`node qbc.js prog.bas
program.js`, its `CompileSource`). It writes a folder of static files, `<source folder>_web`, holding
`index.html`, `program.js`, QBJS's runtime and the program's data files. It can be put on any host and needs no
special headers, because it runs on one thread.

Its page [QBasic Language Support](https://github.com/boxgaming/qbjs/wiki/QBasic-Language-Support) says it
supports "a large subset". It lists these differences:

- no `GOTO` or `GOSUB`; labels only for `DATA`, `READ` and `RESTORE`;
- parameters passed by value, so a SUB that assigns to a numeric or string parameter does not change the
  caller's variable (changes to array elements and `TYPE` members do reach it);
- no `STRING * n`, no `_BIT * n`, no `_MEM`;
- metacommands mostly ignored; it adds `$If Javascript` (inline JavaScript) and `$If WEB`.

Its page [Unsupported Keywords](https://github.com/boxgaming/qbjs/wiki/Unsupported-Keywords) is longer. It lists,
among others: `ON ERROR`, `RESUME`, `ERR`, `ERL`, `DEFINT` and the other `DEF` statements, `FIELD`, `LSET`,
`RSET`, `RANDOM` files, `GET` and `PUT` for graphics, `PALETTE`, `PCOPY`, `VIEW`, `VIEW PRINT`, `WIDTH`, `TAB`,
`SPC`, `PEEK`, `POKE`, `DEF SEG`, `ON TIMER`, `ON KEY`, `CHAIN`, `SHELL`, `DECLARE LIBRARY`, `$CONSOLE`,
`$RESIZE`, `_MAPTRIANGLE`, `_SNDRAW`, `_SNDCOPY`, the whole `_MEM` family, `_OPENHOST` and the other network
words, and several QB64pe words (`$EMBED`, `_ARRAYCOPY`, `_FILES$`, `_CRC32`, `_MD5$`). The page sets some
entries in italics without saying what the italics mean, so a few of these may be partial.

What follows for us:

- QBJS is a way to put suitable programs on the web, not a QB64pe-compatible compiler. The old programs this
  project exists for use `GOSUB`, `ON ERROR`, `DEFINT`, `FIELD`, `STRING * n` and SUBs that change their
  arguments. Such programs would not build under QBJS, or would build and run differently. Passing by value is
  the dangerous case, because nothing reports it.
- Civil War Strategy uses `$RESIZE:STRETCH` (`cws.bas` line 5) and `DEF SEG` with `BLOAD` for its pictures
  (`load_picture`, `draw\pictures.bm`; the game's `TODO.md`). Both are on the unsupported list.
  What QBJS lacks for the game, measured by compiling it on 2026-11-16, and the plan to add it in our fork
  are in the game's repo: `..\civil-war-strategy\docs\qbjs-plan.md`.
- A "QBJS-compatible" lint is possible, taking a few hours of Claude's time. Once we have a web target of our
  own its value is small, and the lists change with QBJS's releases. **Not recommended.**

## 3. What a new target touches today

The pipeline is `syntax` → `sema` → `ir` → `codegen-cpp`, which writes the C++ fragments that libqb's `qbx.cpp`
includes. The driver then builds with the copy of QB64pe's `Makefile` (`libqb\`) and a C++ toolchain
(`crates\README.md`). So a new target is mostly a new C++ toolchain and a libqb that builds for it. What stands
in the way, found by reading the code:

| Item | Where | What it means for the web or a phone |
|---|---|---|
| libqb refuses unknown systems | `libqb-common.h`: `#error "Unknown system; refusing to build"` unless Windows, Apple or `__linux__` | Emscripten defines `__EMSCRIPTEN__`, `__wasm__` and `__wasm32__` ([CPython's Emscripten notes](https://chromium.googlesource.com/external/github.com/python/cpython/+show/1e4ed932109c4f8ee4f43bc3e6fdb7710a3606bd/Platforms/emscripten/README.md)). Whether it also defines `__linux__` is unchecked: no source says either way, and `emcc -dM -E` settles it (CPython's notes give that command). Either way libqb needs a `QB64_EMSCRIPTEN` branch, as a libqb edit, so that it does not take Linux's paths (X11, ALSA) |
| Thread handshakes rely on x86 memory order | `studies\03` §1.5: `lock_display`, `autodisplay`, `display_frame[].state`, `exit_ok`, `qbevent` are plain `int32` polled across threads | ARM phones, and WebAssembly threads, can break them. `SOMEDAY.md`'s row "Redesign the runtime ABI" names this as a reason to bring the redesign back. The narrow fix is to make these flags `std::atomic`, as libqb edits, without the rest of that redesign |
| Fixed-function OpenGL in the presentation path | `libqb.cpp` 24226–25715: `glMatrixMode`, `glEnableClientState`, `glVertexPointer`, `glDrawArrays`, about 34 call sites, and GLU's `gluBuild2DMipmaps` | WebGL 2 and OpenGL ES have no fixed-function pipeline. The path draws textured triangles from client arrays, so it can be rewritten as a small shader path. One rewrite serves the web and phones |
| `SUB _GL` | User code calls OpenGL 1.x directly (`studies\03` §3.7) | Emscripten can emulate some of OpenGL 1.x, but its [OpenGL support page](https://emscripten.org/docs/porting/multimedia_and_graphics/OpenGL-support.html) says that emulation "is by no means complete". So report `SUB _GL` as not available on these targets |
| GLFW | `glut-emu.cpp` wraps GLFW 3.5.1 | Emscripten has a fuller GLFW port than its built-in one, `--use-port=contrib.glfw3` ([Contrib ports](https://emscripten.org/docs/compiling/Contrib-Ports.html)), so the web can keep GLFW. Its [README](https://github.com/pongasoft/emscripten-glfw) (Apache 2.0, release 3.5.1.20261109) says it implements GLFW 3.5.1, the version libqb uses, and lists keyboard, joystick and gamepad, fullscreen and threads. Touch came in 3.4.0.20250209 ("Added support for touch (mobile)"); the README does not say whether a touch becomes a mouse click. GLFW has no Android or iOS port: the [GLFM](https://awesome.ecosyste.ms/projects/github.com%2Fbrackeen%2Fglfm) README says to use GLFW on the desktop and GLFM on phones. A native phone build needs another layer, such as SDL3 ([SDL3 README-emscripten](https://wiki.libsdl.org/SDL3/README-emscripten) shows the same API on the web) or GLFM |
| The main loop blocks | `GLUTEmu::MainLoop`: `while (!glfwWindowShouldClose) glfwPollEvents()` on the first thread | A browser's main thread must return to the browser each frame. On the web this loop becomes `emscripten_set_main_loop`. One function changes |
| Every target is 64-bit | `sema`: `_OFFSET` is `int64` (`crates\sema\src\lib.rs` line 96, "the targets are 64-bit"); `ptrszint` in `codegen-cpp` | `wasm32` has 32-bit pointers. Either use 64-bit WebAssembly memory, or make the pointer width a property of the target in `sema`. See §5.3 |
| `_FLOAT` is x87 80-bit | `rounding.h` uses x87 assembly unless `QB64_NOT_X86`; `long double` is 16 bytes | On `wasm32`, `long double` is IEEE quad precision: 16 bytes, 113 bits of mantissa, and a maintainer says this "can't be changed at this point" ([emscripten-discuss, "The long double"](https://groups.google.com/g/emscripten-discuss/c/GLGQ8AaeLZk/m/W36jCz8gDAAJ)). The same size as x87's 80-bit value stored in 16 bytes, but a different result, done in software. `CLAUDE.md` working rule 8 (user, 2026-10-18) covers this: a well-defined value and a `DIVERGENCES-QB64PE.md` row |
| Number formatting depends on the C library | `qbs_str.cpp` post-processes `sprintf("% .6E")` (`studies\03` §9.1) | Emscripten uses musl's `printf` ([musl list, 2019](https://openwall.com/lists/musl/2019/09/13/6)), changed to print floats at `double` precision only ([musl list, 2024](https://openwall.com/lists/musl/2024/06/13/12)). That does not hurt `STR$` of a `_FLOAT`: libqb already converts it to `double` first (`qbs_str(long double)`, `libqb\src\qbs_str.cpp` lines 252–255, "not fully implemented"). Any difference from MinGW's output shows in the Node runs of §5.6 |
| Errors | No `setjmp` and no C++ exceptions in `qbx.cpp`, `libqb.cpp` or `libqb\src` (one textual match only) | The error model is return-based, so it compiles to WebAssembly unchanged |
| Features with no browser equivalent | `SHELL`, `RUN "file"`, `CHAIN`, TCP (`_OPENHOST`, `_OPENCLIENT`), `COM`, printing, `_SCREENIMAGE`, clipboard images, `DECLARE LIBRARY` of a `.dll` or `.so` | libqb already has stub modules for some (`qb_http-stub.cpp`, `stub_audio.cpp`, `stub_font.cpp`, `window-console.cpp`). See §5.5 |

Upstream QB64pe has no web or Emscripten work of its own. In `..\QB64pe-latest\internal\c` only vendored
libraries mention it. miniaudio has a Web Audio backend (`miniaudio.h`), which matters for §5.4.

## 4. Ways to reach the web, Emscripten and the others

### 4.1 What the browser runs

A browser runs two kinds of code: JavaScript, and WebAssembly. WebAssembly is a compact binary format for
compiled code. Every current browser runs it: Chrome since 57, Firefox 52, Safari and iOS Safari 11, about
97% of users ([caniuse](https://caniuse.com/wasm)). MDN says it "brings near-native performance to the web"
([MDN](https://developer.mozilla.org/en-US/docs/WebAssembly)). A WebAssembly module cannot reach the page by itself: it cannot draw, play sound or read
keys. So every way below has two parts:

1. the program's code, compiled to WebAssembly or JavaScript;
2. **glue**: JavaScript that connects the code to the browser. It creates the canvas, sends OpenGL calls to
   WebGL, passes keys and the mouse in, feeds the audio, and provides files and threads.

The choice is mostly a choice of who writes the glue.

### 4.2 The options

| Option | What it is | Who writes the glue | Fidelity to QB64pe | Verdict |
|---|---|---|---|---|
| **A. Emscripten, to WebAssembly** | `emcc`, a `clang` with a C library and browser glue, compiles the same C++ fragments and libqb | Emscripten. It ports GLFW and OpenGL ES to WebGL, and provides a virtual file system, threads as Web Workers, and a Node mode. miniaudio already knows it | The same runtime code. Differences come from the C library, `_FLOAT` and pointer width, and the Node runs measure them | **Recommended** |
| A2. Emscripten, to JavaScript | The same, with `-sWASM=0` | Emscripten | Same as A | **No**: see §4.3 |
| B. Cheerp | Another `clang`-based C++ compiler for the web, by Leaning Technologies. It writes WebAssembly or JavaScript. Apache 2.0 with LLVM exceptions since 3.0 ([Cheerp 3.0 announcement](https://labs.leaningtech.com/blog/cheerp-3-now-permissively-licensed), [FAQ](https://labs.leaningtech.com/cheerp/faq)) | Mostly us: it has no GLFW port, and miniaudio does not target it (not checked further) | Same as A for the code it compiles | No: A's glue is the reason to pick A |
| C. Plain `clang` or `wasi-sdk` to WebAssembly | The LLVM toolchain alone, targeting `wasm32` | Us, all of it: window, WebGL, audio, input, files, threads | Same as A | No: weeks of glue that Emscripten already has |
| D. Run the native build in an emulator | [CheerpX](https://labs.leaningtech.com/cheerpx) JIT-compiles x86 Linux programs to WebAssembly in the browser; its demo, [WebVM](https://labs.leaningtech.com/blog/webvm-server-less-x86-virtual-machines-in-the-browser), is a whole Linux in a page. [Boxedwine](https://github.com/danoon2/Boxedwine) runs 32-bit Windows programs through Wine, compiled with Emscripten. [js-dos](https://js-dos.com/overview.html) runs DOS programs in DOSBox | The emulator | The real executable, so the best possible, but slow. Its [own TODO](https://github.com/danoon2/Boxedwine) says the web Boxedwine is "still slow"; [XDA](https://www.xda-developers.com/boxedwine-emulate-windows-applications-web-browsers/) measured its desktop build at about 25% of native speed in 2021 | No, as a build target. A whole operating system image is the download. CheerpX is free only for personal and most open-source use, and needs a license otherwise ([CheerpX licensing](https://labs-cheerpx.pages.dev/docs/licensing)). js-dos is GPL-2.0 ([js-dos](https://github.com/js-dos/dosbox)). Note: js-dos could run the original DOS build of Civil War Strategy, but that is the old PDS 7.1 program, not our compiler's |
| E. A runtime in Rust | A second backend and libqb rewritten in Rust, compiled to WebAssembly with Rust's own web tools (`wasm-bindgen`) | Us, in Rust | Only as good as the rewrite. libqb is about 27,000 lines in `libqb.cpp` plus 24,500 in `libqb\src`, without its vendored parts | Not for the web alone. Revisit only if the "Redesign the runtime ABI" row comes back for its own reasons |
| F. Our own JavaScript | `codegen-js` and a JavaScript runtime, as QBJS does | Us | Low, unless the whole runtime is rewritten in JavaScript | No |
| G. Hand off to QBJS | Write QBJS-flavored source and run its compiler | QBJS | QBJS's subset (§2) | No: it changes what programs do without saying so |

Option A keeps the project's main asset. The 4393 verification programs, the corpus and the upstream tests all
judge the same runtime code, so a web build can be held to the same recordings. Any option that replaces libqb
(E, F, G) starts that over.

### 4.3 Can Emscripten write JavaScript instead of WebAssembly?

Yes. `-sWASM=0` writes plain JavaScript and no `.wasm` file
([Building to WebAssembly](https://emscripten.org/docs/compiling/WebAssembly.html)). The choice is made at link
time. It does not change the object files. Emscripten still compiles to WebAssembly first, then converts the
result to JavaScript at the end, with Binaryen's `wasm2js`
([emscripten-discuss](https://mail-archive.com/emscripten-discuss@googlegroups.com/msg09846.html)). A
maintainer describes the output as similar to asm.js, but not the same.

It is not worth having here:

- Every current browser runs WebAssembly (§4.1, [caniuse](https://caniuse.com/wasm)), so the JavaScript
  output reaches no extra players.
- 64-bit integer arithmetic, which BASIC's `_INTEGER64` and libqb use, is split into pairs of 32-bit values
  by Binaryen's `I64ToI32Lowering` pass, which wasm2js runs (`runner.add("i64-to-i32-lowering")` in
  [`src/wasm2js.h`](https://github.com/WebAssembly/binaryen/blob/main/src/wasm2js.h);
  [the pass](https://chromium.googlesource.com/external/github.com/WebAssembly/binaryen/+/HEAD/src/passes/I64ToI32Lowering.cpp)).
  That it makes the output larger and slower is unchecked: no published measurement was found.
- Binaryen's [README](https://github.com/WebAssembly/binaryen) says wasm2js cannot "match WebAssembly
  semantics 100% precisely with fast JavaScript code". It assumes that loads, stores and float-to-integer
  conversions do not trap, and warns of "slight differences in corner cases of conversions". BASIC's numeric
  rules live in exactly those conversions.
- Whether it supports threads, which libqb needs (§5.1), is not documented. Neither Emscripten's
  [threads page](https://emscripten.org/docs/porting/pthreads.html) nor Binaryen's README mentions wasm2js with
  threads, and no search found an answer. One build with the SDK would settle it (§11).

## 5. The web target in detail (option A)

### 5.2 Graphics

Moved 2026-11-29. W1 built the window target (the change `wasm-window`).

- Keep GLFW through Emscripten's `contrib.glfw3` port, so `glut-emu.cpp` keeps its shape. Change its main loop
  (§3).
- Rewrite the presentation path (`libqb.cpp` 24226–25715) to WebGL 2 / OpenGL ES 3 with one textured-triangle
  shader. Put it behind a switch, so the desktop build keeps its fixed-function path until the new one has
  passed the screen tests there too. The software drawing (`LINE`, `CIRCLE`, `PAINT`, `_PUTIMAGE` to software
  images, text) is unchanged, because it draws into memory (`studies\03` §3.3).
- Hardware images (`_LOADIMAGE(…, 33)`, `_PUTIMAGE` to `_DISPLAY` layers) go through the same path, so they
  come with the rewrite.
- `SUB _GL`, `_GLRENDER` and the `_gl*` routines: a compile-time error on the web target ("not available on the
  web target").

### 5.3 Pointer width

Two choices:

1. **`wasm32`, with `_OFFSET` 4 bytes on that target.** `sema` takes the pointer width from the target. The
   width is visible to programs: `LEN` of an `_OFFSET`, the layout of a `TYPE` holding one, and `LEN` of a
   `_MEM`. QB64pe does the same: a 32-bit build sets `OFFSETTYPE` to 32 bits (`..\QB64pe\source\utilities\type.bi`
   line 88), and the setting `-f:TargetBits=32` asks for one (`source\qb64pe.bas` lines 14537–14538), so it has a precedent. It runs in
   every browser, including Safari on iPhones.
2. **64-bit memory (memory64, `-sMEMORY64`).** Nothing in `sema` changes. Chrome and Firefox support it
   ([Chromium intent](https://groups.google.com/a/chromium.org/g/blink-dev/c/5vTbd1dttwc),
   [Mozilla intent](https://groups.google.com/a/mozilla.org/g/dev-platform/c/I-MywEnFxKc)). Safari, including
   iOS, does not, through Safari 26.5 ([caniuse](https://caniuse.com/wf-wasm-memory64)). WebKit has an open
   bug for it ([WebKit bug 300538](https://bugs.webkit.org/show_bug.cgi?id=300538)). That would rule out
   iPhones and iPads (§7).

**Recommendation:** `wasm32`. Start from `sema`'s `_OFFSET` width, the `LEN` rules, `TYPE` layout and the C types
`codegen-cpp` writes. The 32-bit path in libqb (`QB64_32`) exists already. Programs that assume 8 bytes for an
`_OFFSET` in a file record get a recording for this target.

### 5.5 What the web target does not have

A program that uses any of these is rejected at compile time with "not available on the web target". It is
never built with a stub that quietly does nothing. This is the project's rule for unsupported things ("not
supported yet", never wrong code), applied per target:

- `SHELL`, `_SHELLHIDE`, `RUN "file"`, `CHAIN`;
- `_OPENHOST`, `_OPENCLIENT("TCP/IP:…")`, `_OPENCONNECTION`: browsers have no raw sockets. `_OPENCLIENT("HTTP:…")`
  could map to `fetch` later;
- `OPEN "COMn:"`, `LPRINT`, `_PRINTIMAGE`, `_SCREENIMAGE`, `_SCREENCLICK`, `_SCREENPRINT`;
- `SUB _GL` and the `_gl*` routines;
- `DECLARE LIBRARY` of a prebuilt `.dll` or `.so`. A `DECLARE LIBRARY` whose library is a C header or source
  file can be compiled by `emcc` with the program, so it may stay;
- the native dialogs (`_OPENFILEDIALOG$` and the others), which could later map to the browser's file picker.

Mechanism: a per-target column in `tools\builtins\builtins.json`, which `sema` reads like the "not supported
yet" marks, plus a check of `DECLARE LIBRARY` and `SUB _GL`. One table then answers "what does the web target
support" for the compiler, the language reference and the editor.

### 5.6 Testing

- **Console programs under Node.** Emscripten can build a program to run under Node with access to the real
  file system (`NODERAWFS`). It "replaces all normal filesystem access with direct Node.js operations", and the
  starting folder is the process's own ([Emscripten: File System API](https://emscripten.org/docs/api_reference/Filesystem-API.html)). Of `verification\`, 4158 of 4459 programs are `$CONSOLE:ONLY`;
  of `tests\corpus`, 427 of 516. The runner gains `--target wasm`, which builds with `emcc` and runs
  `node prog.js` against the same recordings. A `known.wasm.list` sits beside `known.linux.list`, as `m7-linux`
  set up per platform. Large runs go in the suites VM (`CLAUDE.md` working rule 6).
- **Screen programs in a headless browser.** `tools\screen` reads a program's final screen state. The web
  build can expose the same state to a headless Chromium driven by Playwright, so the `screen/` corpus
  programs are judged the same way.
- **CI:** Node and a headless Chromium both run on GitHub's Linux runners.

## 6. What it takes to put a WebAssembly game on the web

### 6.1 The files

A build for the web is a folder of static files:

| File | What it is |
|---|---|
| `game.html` | The page: a canvas, and a line that loads `game.js` |
| `game.js` | Emscripten's glue (§4.1) |
| `game.wasm` | The compiled program and libqb |
| `game.data` | The packed files: for Civil War Strategy, `graphics\` and `scenarios\` |
| `coi-serviceworker.js` (optional) | Adds the two headers on hosts that cannot send them (§6.3) |

Before Emscripten 3.1.58 (April 2024), a threaded build also wrote a `.worker.js` file. Since then, the
workers start from `game.js` itself
([emscripten-discuss PSA](https://groups.google.com/g/emscripten-discuss/c/rNEdu0qUhH0),
[pull request 21701](https://github.com/emscripten-core/emscripten/pull/21701)).

The player installs nothing. They open a link in a current browser, on a desktop or on a phone.

### 6.2 What the server must do

1. **Serve over HTTP, not from the disk.** Opening `game.html` from a folder (`file://`) does not work. The
   fastest way to load WebAssembly, `WebAssembly.instantiateStreaming`, needs a response whose content type is
   `application/wasm`. A file read from disk has none, and the call then fails
   ([W3C WebAssembly Web API](https://www.w3.org/TR/2024/WD-wasm-web-api-2-20240822/),
   [Deno manual](https://docs.deno.com/runtime/manual/runtime/webassembly/using_streaming_wasm)). Chrome also
   checks it for `file://`
   ([chromium-discuss](https://groups.google.com/a/chromium.org/g/chromium-discuss/c/_tO-GvjjTvY)). So the
   player always reaches the game through a web server. For testing on your own machine, that is a local
   server, which `qb64rust serve` would be (§6.4).
2. **Send `.wasm` as `application/wasm`.** nginx's own `mime.types` maps it (changeset "MIME: added
   application/wasm type", [ticket 1606](https://trac.nginx.org/nginx/ticket/1606)). That the hosts of §6.3
   do is unchecked: their documents do not say. The first upload settles it.
3. **Send the two headers that turn threads on.** Browsers give `SharedArrayBuffer`, which threads need, only
   to a "cross-origin isolated" page. That is a page served with `Cross-Origin-Opener-Policy: same-origin` and
   `Cross-Origin-Embedder-Policy: require-corp` ([web.dev](https://goo.gle/2NATe2S)). Safari has supported
   these headers, and threads, since 15.2 on macOS and iOS
   ([WebKit, Safari 15.2](https://webkit.org/blog/12140/new-webkit-features-in-safari-15-2/)). Use
   `require-corp`, not `credentialless`, for Safari
   ([Shen.ai troubleshooting](https://developer.shen.ai/getting-started/web-troubleshooting)). Once the page is
   isolated, everything it loads from other sites must allow it. A self-contained game folder loads nothing
   from other sites, so this costs it nothing.
4. **HTTPS**, for the service worker of §6.3 and for installing to a phone's home screen (§7). The hosts
   below serve HTTPS: GitHub Pages for `github.io` sites
   ([GitHub Docs](https://docs.github.com/en/pages/getting-started-with-github-pages/securing-your-github-pages-site-with-https)),
   Netlify on "all sites" ([Netlify Docs](https://docs.netlify.com/domains-https/https-ssl/)), and itch.io,
   "an HTTPS website with no exceptions" ([itch.io](https://itch.io/docs/creators/html5)). Cloudflare Pages'
   limits page does not say; that it serves `*.pages.dev` over HTTPS is unchecked.

### 6.4 What QB64Rust would ship

- `qb64rust -x --target web prog.bas` writes the folder of §6.1.
- `qb64rust serve <folder>` serves it on `localhost` with the right headers and the right content types.
- The extension gets "Run in browser".
- The toolchain is the Emscripten SDK, pinned to one version and downloaded by `qb64rust toolchain install
  --target web`, as llvm-mingw is now. `emsdk install` fetches prebuilt tools
  ([Download and install](https://emscripten.org/docs/getting_started/downloads)). No source gives the size
  of an install. The official Docker image, which holds the SDK and a Linux base, is 770 to 810 MB compressed
  ([Docker Hub](https://hub.docker.com/r/emscripten/emsdk/tags)). That is only a rough guide.
- The size of a build and its startup time were not measured. libqb is large, so dropping unused parts by the
  `DEPENDENCY_*` flags (`studies\03` §8.3) matters more here than on the desktop.

## 8. Order of work

Moved 2026-11-29: the rows W0 to W2 and the paragraph after the table. All four steps are built, and M9 closed
on 2026-11-28. The rows P1 to P3 stay in the study.

| Step | What | Ends with | Claude's time, rough |
|---|---|---|---|
| W0 | `QB64_EMSCRIPTEN` branch and stubs as libqb edits; `emcc` as a toolchain in the driver (`--target wasm`); console programs only; the runner's `--target wasm` under Node | The share of the 4158 console verification programs that pass, and a list of where the rest differ | One to two sessions, plus the VM run |
| W0.5 | `sema`'s pointer width per target (§5.3); the thread flags as `std::atomic` (libqb edits, also run on the desktop suites) | W0's lists without the pointer-width failures; the handshakes safe on ARM | One session |
| W1 | Graphics in a browser: GLFW port, `emscripten_set_main_loop`, the WebGL 2 path, Web Audio, the virtual file system and storage, the checks of §5.5 | Civil War Strategy and the `screen/` corpus running in Chromium, judged by the screen state | Several sessions; the WebGL path is the largest part |
| W2 | `-x --target web` output, `qb64rust serve`, the toolchain download, "Run in browser", a reference chapter on the web target | A user can build a game and put it on Netlify, itch.io or GitHub Pages | One to two sessions |

W0 is an OpenSpec change (`CLAUDE.md` working rule 11): it adds a toolchain and a test kind. W1 and P1 would be
changes of their own. Together they would be a new milestone in `ROADMAP.md`. `STATUS.md` says there is no
open milestone now.

## 9. The panel

Moved 2026-12-27: the views of 2026-11-15 on W0 to W2, which are built. The views on phones and hosts stay in the
study.

- **Pragmatic engineer:** W0 first, then look at its numbers. It reuses everything, costs little and tells us
  whether libqb under Emscripten is close.
- **QB64 engineer:** Option A is the only one that keeps old programs honest. QBJS's by-value parameters would
  silently break many SUBs in older games. The per-target rejection list matters: a QB64 user must learn at
  compile time that `SHELL` is gone, not when the game reaches it.
- **Compiler/languages engineer:** The front end needs one real change: pointer width as a target property.
  Carry it as a proper target value from the driver to `sema`, not as a flag, because ARM Linux and macOS will
  want the same value.
- **Rust engineer:** The Rust side is small: a target value, a toolchain module for `emcc`, the runner option,
  `qb64rust serve`. A playground that compiles in the browser is a different project and stays out of scope.
  The build needs `emcc`, which does not run in a browser.
- **Test engineer:** The 4158 console programs under Node are the strongest early signal available, and they
  come almost free. Per-target known lists follow `m7-linux`'s pattern. Screen programs need a browser harness:
  new infrastructure, its own task in W1. Expect `_FLOAT` and number formatting to fill most of the first known
  list.
- **Web platform engineer:** Threads with the two headers are the right call for libqb. Keep `wasm32`, or iPhones
  are lost.

The panel recommends: approve W0 as the next OpenSpec change. If W0's numbers are good, plan W0.5 to W2 as a
web milestone, with P1 after it.

## 10. Questions for the user

Moved 2026-11-29: questions 1 to 4, all answered. Questions 1 to 3 were answered on 2026-11-19 (Emscripten with
the same libqb, start now, a 4-byte `_OFFSET`) and question 4 on 2026-11-20 (phones through the browser first),
each in `DECISIONS.md`. Question 5 stays in the study.

1. **Is a web target by option A (Emscripten, the same libqb) the approach?** The panel recommends it, over
   Cheerp, an emulator, a Rust runtime, our own JavaScript or QBJS (§4).
2. **Start W0 now, or after the open questions of `studies\47` and `studies\50`?** W0 changes nothing that those
   studies decide.
3. **Is it acceptable that `_OFFSET` is 4 bytes on the web target (`wasm32`)?** The alternative, memory64,
   rules out Safari, iPhones and iPads.
4. **Phones: is "works in the phone's browser, installable to the home screen" (P1) the goal for now, with
   store packaging (P2) and native apps (P3) left in `SOMEDAY.md`?** For Civil War Strategy it also means
   tappable menus in the game's own repo (§7.3).

## 11. Sources

### Still open

- **Measured with the SDK, not yet done:**
  - how long `emcc` takes on `libqb.cpp`;
  - the size and startup time of a build;
  - the size of an SDK install;
  - whether `__linux__` is defined (`emcc -dM -E`);
  - whether `-sWASM=0` builds with threads;
  - whether `NODERAWFS` runs the console programs as §5.6 expects.

  An attempt to install the SDK in `target\scratch\` on 2026-11-15 was refused by the session's permission
  check, so these wait on the user's leave to download and run the Emscripten SDK. With it they take one
  session and become the first tasks of W0.
