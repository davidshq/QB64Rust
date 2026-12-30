//! One test per scenario of the `compiler/cli` spec. Tests that build an executable need the QB64pe reference
//! clone and its toolchain; they are `#[ignore]`d and run by hand: `cargo test -p qb64rust-driver --test it cli::
//! -- --ignored`. Every child process runs through `support`, with a deadline and no dialog to wait on; a test that
//! builds takes the reference clone's lock first.

use crate::support;

use std::ops::Deref;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::Duration;

use support::{COMPILER_LIMIT, PROGRAM_LIMIT, compiler, qb64rust, run, unattended};

const SLICE_PROGRAM: &str = "$CONSOLE:ONLY\nx = 1 / 4\nPRINT \"x=\"; x; INSTR(3, \"hello\", \"l\")\nEND\n";

/// A fresh scratch folder for one test (under the system temp folder, never the repo), deleted when dropped, also
/// when the test fails. Used as a `Path`.
struct Scratch(tempfile::TempDir);

impl Deref for Scratch {
    type Target = Path;
    fn deref(&self) -> &Path {
        self.0.path()
    }
}

impl AsRef<Path> for Scratch {
    fn as_ref(&self) -> &Path {
        self.0.path()
    }
}

fn scratch(name: &str) -> Scratch {
    Scratch(
        tempfile::Builder::new()
            .prefix(&format!("qb64rust-cli-{name}-"))
            .tempdir()
            .unwrap(),
    )
}

/// A run of the compiler that builds: `make` in the copy of libqb with the clone's toolchain. No lock of the clone, which
/// it only reads (design D5 of `libqb-copy`); `compiler` names the objects' lock.
fn qb64rust_build(dir: &Path, args: &[&str]) -> Output {
    qb64rust(dir, args)
}

/// The executable a build writes for the source `<stem>.bas` with no `-o` and no settings file, from the source's
/// folder: `<stem>.exe` on Windows, `<stem>` on Linux, beside the source (spec `compiler/cli`, "The output folder").
fn default_exe(stem: &str) -> String {
    format!("{stem}{}", std::env::consts::EXE_SUFFIX)
}

/// The executable of `<stem>.bas` in the output folder `build`, as a settings file with a `copy` list gives it.
fn build_exe(stem: &str) -> String {
    format!("build/{}", default_exe(stem))
}

/// An earlier build's program at [`default_exe`] in `d`, with its folder.
fn write_stale(d: &Path, stem: &str) -> PathBuf {
    let exe = d.join(default_exe(stem));
    std::fs::create_dir_all(exe.parent().unwrap()).unwrap();
    std::fs::write(&exe, b"stale").unwrap();
    exe
}

#[expect(clippy::disallowed_methods, reason = "the compiler's own messages")]
fn stdout(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).to_string()
}

#[test]
#[ignore = "needs the QB64pe reference clone"]
fn runners_compile_line() {
    let d = scratch("runner");
    std::fs::write(d.join("prog.bas"), SLICE_PROGRAM).unwrap();
    let exe = d.join("prog.exe");
    let o = qb64rust_build(&d, &["-q", "-m", "-x", "prog.bas", "-o", exe.to_str().unwrap()]);
    assert!(o.status.success(), "{}", stdout(&o));
    assert!(exe.is_file());
    assert!(
        !d.join("prog.exe.qb64rust").exists(),
        "build folder deleted after success"
    );
}

/// A build changes no tracked file of the reference clone or of the copy of libqb, and nothing git sees in the copy:
/// the libqb objects it may build there are git-ignored (spec `compiler/pipeline`, scenarios "Reference clone
/// unchanged" and "The copy unchanged"). Built with `make`, not from the build cache.
#[test]
#[ignore = "needs the QB64pe reference clone"]
#[cfg(windows)]
fn a_build_changes_nothing_git_sees() {
    if support::in_suites_vm() {
        // Said, not passed silently: the VM's copies of the tree and the clone are not git checkouts (OpenSpec change
        // vm-suites, task 6.2). The host's runs hold the scenarios.
        eprintln!("skipped in the suites VM: the test needs git checkouts of the tree and the clone");
        return;
    }
    let status = |dir: &Path, path: &str| {
        let o = Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(["status", "--porcelain", "--untracked-files=all", "--", path])
            .output()
            .unwrap();
        assert!(o.status.success());
        o.stdout
    };
    let clone = qb64rust_driver::build::clone_root().expect("the QB64pe reference clone");
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let before = (status(&clone, "."), status(&repo, "libqb"));
    let d = scratch("unchanged");
    std::fs::write(d.join("prog.bas"), SLICE_PROGRAM).unwrap();
    let o = run(
        compiler()
            .current_dir(&d)
            .env_remove("QB64RUST_BUILD_CACHE")
            .args(["-q", "prog.bas", "-o", "prog.exe"]),
        None,
        COMPILER_LIMIT,
        "compiler",
    );
    assert!(o.status.success(), "{}", stdout(&o));
    assert_eq!(before, (status(&clone, "."), status(&repo, "libqb")));
}

/// The symbol file a build of `source` keeps (`prog.exe.qb64rust\temp\program.exe.sym`), built with `make` and
/// `--keep-build`, not from the build cache.
#[cfg(windows)]
fn kept_symbols(name: &str, source: &str) -> Vec<u8> {
    let d = scratch(name);
    std::fs::write(d.join("prog.bas"), source).unwrap();
    let o = run(
        compiler().current_dir(&d).env_remove("QB64RUST_BUILD_CACHE").args([
            "-q",
            "--keep-build",
            "prog.bas",
            "-o",
            "prog.exe",
        ]),
        None,
        COMPILER_LIMIT,
        "compiler",
    );
    assert!(o.status.success(), "{}", stdout(&o));
    std::fs::read(d.join("prog.exe.qb64rust/temp/program.exe.sym")).unwrap()
}

/// Whether the symbol file `sym` names a GLFW function.
#[cfg(windows)]
fn names_glfw(sym: &[u8]) -> bool {
    sym.windows(4).any(|w| w == b"glfw")
}

/// A program without a window links neither `glut-emu.o` nor GLFW (spec `compiler/pipeline`, scenario "A console
/// program's link"; OpenSpec change `console-without-window`, design D6).
#[test]
#[ignore = "needs the QB64pe reference clone"]
#[cfg(windows)]
fn a_console_program_links_no_glfw() {
    let sym = kept_symbols("console-link", "$CONSOLE:ONLY\nPRINT \"hi\"\n");
    assert!(!names_glfw(&sym), "a console program's symbols name GLFW");
}

/// A window program still links `glut-emu.o` and GLFW (spec `compiler/pipeline`, scenario "A window program's
/// link").
#[test]
#[ignore = "needs the QB64pe reference clone"]
#[cfg(windows)]
fn a_window_program_links_glfw() {
    let sym = kept_symbols("window-link", "PRINT \"hi\"\nSYSTEM\n");
    assert!(names_glfw(&sym), "a window program's symbols name no GLFW function");
}

/// Whether the symbol file `sym` holds `name`.
#[cfg(windows)]
fn names(sym: &[u8], name: &str) -> bool {
    sym.windows(name.len()).any(|w| w == name.as_bytes())
}

/// A program without `LPRINT`, `_PRINTIMAGE`, `_SCREENIMAGE` and `_ICON` links the printer's stub
/// (`printimage-stub.o`) and neither the printer code nor the screen image and icon objects (spec
/// `compiler/pipeline`, scenarios "LPRINT without a printer part" and "Parts reached only from a program's own
/// words"; OpenSpec change `libqb-flags-out`, design D4).
#[test]
#[ignore = "needs the QB64pe reference clone"]
#[cfg(windows)]
fn a_program_without_the_words_links_no_printer_screen_image_or_icon() {
    let sym = kept_symbols("no-printer-link", "PRINT \"hi\"\nSYSTEM\n");
    assert!(names(&sym, "sub__printimage"), "the printer's stub is not linked");
    assert!(!names(&sym, "GetDefaultPrinterA"), "the printer code is linked");
    assert!(!names(&sym, "func__screenimage"), "the screen image object is linked");
    assert!(!names(&sym, "sub__icon"), "the icon object is linked");
}

/// A program with `LPRINT`, `_SCREENIMAGE` and `_ICON` links the printer code and the screen image and icon
/// objects: the counterpart of the test above, which shows its symbol names are the right ones.
#[test]
#[ignore = "needs the QB64pe reference clone"]
#[cfg(windows)]
fn a_program_with_the_words_links_the_printer_screen_image_and_icon() {
    let source = "IF 0 THEN LPRINT \"x\"\nIF 0 THEN i& = _SCREENIMAGE\nIF 0 THEN _ICON\nSYSTEM\n";
    let sym = kept_symbols("printer-link", source);
    assert!(names(&sym, "GetDefaultPrinterA"), "the printer code is not linked");
    assert!(
        names(&sym, "func__screenimage"),
        "the screen image object is not linked"
    );
    assert!(names(&sym, "sub__icon"), "the icon object is not linked");
}

/// The `internal/c` of the copy's folder of objects for an ordinary desktop build (OpenSpec change
/// `libqb-build-folder`), as the driver names it for the toolchain it finds. Tests that give `--toolchain-root` build into
/// other folders at the same time, so the newest is not always this one.
fn desktop_objects(libqb: &Path) -> PathBuf {
    use qb64rust_driver::{build, toolchain};
    let roots = build::Roots {
        toolchain: toolchain::find(qb64rust_base::Platform::host(), None, None).expect("a C++ toolchain"),
        qb64pe: None,
        include: libqb.to_path_buf(),
        libqb: libqb.to_path_buf(),
        libqb_coverage: false,
        emsdk: None,
    };
    build::objects_folder(&roots).path.join("internal").join("c")
}

/// A console program and then a window program with every feature that once named a variant of `libqb.cpp`'s object
/// take the same object, `libqb_make.o`, and the second build does not compile it again (spec `compiler/pipeline`,
/// scenario "Two programs with different features"; OpenSpec change `libqb-flags-out`, design D1). The object is in
/// the copy's folder of objects for Windows (`desktop_objects`).
#[test]
#[ignore = "needs the QB64pe reference clone"]
#[cfg(windows)]
fn programs_with_different_features_take_one_libqb_object() {
    let libqb = qb64rust_driver::build::find_libqb(None).expect("the copy of libqb");
    let modified = |p: &std::path::Path| std::fs::metadata(p).and_then(|m| m.modified()).ok();
    kept_symbols("one-object-console", "$CONSOLE:ONLY\nPRINT \"hi\"\n");
    let object = desktop_objects(&libqb).join("libqb_make.o");
    let built = || modified(&object).expect("libqb.cpp's object");
    let first = built();
    let source = "IF 0 THEN LPRINT \"x\"\nIF 0 THEN i& = _SCREENIMAGE\nIF 0 THEN _ICON\nd& = _DEVICES\nSYSTEM\n\
                  SUB _GL\nEND SUB\n";
    let sym = kept_symbols("one-object-window", source);
    assert!(
        names(&sym, "GetDefaultPrinterA"),
        "the window program does not link the printer code"
    );
    assert!(
        names(&sym, "QB64_GAMEPAD_INIT"),
        "the window program does not link the game controller"
    );
    assert_eq!(built(), first, "the second build compiled libqb.cpp again");
}

/// The files under `dir`, relative to it with `/`, sorted.
fn files_under(dir: &Path) -> Vec<String> {
    fn walk(base: &Path, dir: &Path, out: &mut Vec<String>) {
        for e in std::fs::read_dir(dir).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(base, &p, out);
            } else {
                out.push(p.strip_prefix(base).unwrap().to_string_lossy().replace('\\', "/"));
            }
        }
    }
    let mut out = Vec::new();
    walk(dir, dir, &mut out);
    out.sort();
    out
}

/// A copy of libqb with no objects in `dir`: this repo's `libqb` without its `build` folder and without any
/// `.o`, `.a` or `.tmp` file.
fn fresh_libqb_copy(dir: &Path) -> PathBuf {
    /// Copies `from` into `to`, leaving out what builds write: `.o`, `.a` and `.tmp` files.
    fn copy_sources(from: &Path, to: &Path) {
        std::fs::create_dir_all(to).unwrap();
        for e in std::fs::read_dir(from).unwrap() {
            let e = e.unwrap();
            let path = e.path();
            if e.file_type().unwrap().is_dir() {
                copy_sources(&path, &to.join(e.file_name()));
            } else if !matches!(path.extension().and_then(|x| x.to_str()), Some("o" | "a" | "tmp")) {
                std::fs::copy(&path, to.join(e.file_name())).unwrap();
            }
        }
    }
    // Not `git ls-files`: the Linux copy of the tree (tools/linux/sync.sh) has no `.git`.
    let libqb = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../libqb");
    let copy = dir.join("libqb");
    for e in std::fs::read_dir(&libqb).unwrap() {
        let e = e.unwrap();
        let name = e.file_name();
        if name == qb64rust_driver::build::BUILD_FOLDER {
            continue;
        }
        if e.file_type().unwrap().is_dir() {
            copy_sources(&e.path(), &copy.join(&name));
        } else {
            std::fs::create_dir_all(&copy).unwrap();
            std::fs::copy(e.path(), copy.join(&name)).unwrap();
        }
    }
    copy
}

/// A build writes nothing among the sources of the copy of libqb: on a copy with no objects, a `$CONSOLE:ONLY`
/// program and a window program that names the parts only some programs link (HTTP, the audio extras, the image
/// decoders, FreeType, the game controller, the clipboard, zlib) leave the copy's `internal` folder as it was, and
/// their objects are in a folder of the copy's `build` folder (spec `compiler/pipeline`, "Nothing written among the
/// sources"; OpenSpec change `libqb-build-folder`). The programs are built, never run: nothing opens a connection.
/// A changed header, or a changed file `libqb.cpp` includes, then makes again the objects that read it and no
/// others: each object's `.d` file, which the `Makefile` reads, names them.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn a_build_writes_nothing_among_the_sources() {
    let d = scratch("nothing-among-sources");
    let libqb = fresh_libqb_copy(&d);
    let internal = libqb.join("internal");
    let before = files_under(&internal);
    let root = libqb.to_str().unwrap();
    let programs = [
        ("console.bas", "$CONSOLE:ONLY\nPRINT \"hi\"\n"),
        (
            "parts.bas",
            "h& = _OPENCLIENT(\"HTTP:http://no-such-host.invalid/\")\ns& = _SNDOPEN(\"x.mid\")\n\
             i& = _LOADIMAGE(\"x.png\")\nf& = _LOADFONT(\"x.ttf\", 16)\nd& = _DEVICES\nc$ = _CLIPBOARD$\n\
             z$ = _INFLATE$(_DEFLATE$(\"x\"))\n",
        ),
    ];
    for (name, source) in programs {
        std::fs::write(d.join(name), source).unwrap();
        let o = qb64rust_build(&d, &["-q", "--libqb-root", root, "-x", name]);
        assert!(o.status.success(), "{name}: {}", stdout(&o));
    }
    assert_eq!(files_under(&internal), before, "a build wrote among the copy's sources");
    let objects: Vec<String> = files_under(&libqb.join("build"))
        .into_iter()
        .filter(|f| f.ends_with(".o") || f.ends_with(".a"))
        .collect();
    // On Windows libqb builds curl into `libcurl.a`; elsewhere it links the system's curl, and only its own
    // HTTP code is built.
    let http = if cfg!(windows) {
        "/internal/c/parts/network/http/libcurl.a"
    } else {
        "/internal/c/libqb/src/qb_http.o"
    };
    for part in [
        "/internal/c/libqb_make.o",
        http,
        "/internal/c/parts/audio/audio.a",
        "/internal/c/parts/video/font/freetype/freetype.a",
    ] {
        assert!(objects.iter().any(|f| f.ends_with(part)), "no {part} in {objects:?}");
    }

    let folder = libqb.join("build");
    let objects: Vec<&String> = objects.iter().filter(|f| f.ends_with(".o")).collect();
    let times = || -> Vec<std::time::SystemTime> {
        objects
            .iter()
            .map(|f| std::fs::metadata(folder.join(f)).unwrap().modified().unwrap())
            .collect()
    };
    for (changed, object) in [
        ("internal/c/libqb/include/unicode.h", "/parts/video/font/font.o"),
        ("internal/c/libqb/include/mutex.h", "/libqb/src/threading.o"),
        ("internal/c/libqb-cpp/screen-capture.cpp", "/internal/c/libqb_make.o"),
    ] {
        let before = times();
        // mingw32-make compares times in whole seconds.
        std::thread::sleep(std::time::Duration::from_millis(1100));
        let source = libqb.join(changed);
        let mut all = std::fs::read(&source).unwrap();
        all.extend_from_slice(b"\n// a comment\n");
        std::fs::write(&source, all).unwrap();
        for (name, _) in programs {
            let o = qb64rust_build(&d, &["-q", "--libqb-root", root, "-x", name]);
            assert!(o.status.success(), "{name} after {changed}: {}", stdout(&o));
        }
        let after = times();
        let file = changed.rsplit('/').next().unwrap();
        let mut made = 0;
        for (i, name) in objects.iter().enumerate() {
            let list = std::fs::read(folder.join(name).with_extension("d"));
            let list = list.unwrap_or_else(|e| panic!("{name} has no .d file: {e}"));
            let reads = text(&list).contains(&format!("/{file}"));
            assert!(reads || !name.ends_with(object), "{name} does not name {file}");
            assert_eq!(after[i] != before[i], reads, "{name}, after a change of {changed}");
            made += usize::from(reads);
        }
        assert!(
            made < objects.len() / 2,
            "{changed}: {made} of {} made again",
            objects.len()
        );
    }
}

#[test]
#[ignore = "needs the QB64pe reference clone"]
fn compile_suites_settings() {
    let d = scratch("settings");
    std::fs::write(d.join("prog.bas"), SLICE_PROGRAM).unwrap();
    let exe = d.join("prog - output.exe"); // the suite's naming: spaces in the name
    let o = qb64rust_build(
        &d,
        &[
            "-f:OptimizeCppProgram=true",
            "-f:StripDebugSymbols=false",
            "-q",
            "-m",
            "-x",
            "prog.bas",
            "-o",
            exe.to_str().unwrap(),
        ],
    );
    assert!(o.status.success(), "{}", stdout(&o));
    assert!(exe.is_file());
}

/// A slice program built with `--debug` prints the output recorded from `qb64pe.exe` (spec `compiler/cli`, "Debug
/// build", scenario "Same program"): `-g` without `-O2` changes no value it prints.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn debug_build_same_output() {
    let d = scratch("debug-same");
    let corpus = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/corpus/slice");
    // Ends with `SYSTEM`: an `END` would wait for a key.
    std::fs::copy(corpus.join("s09_functions.bas"), d.join("p.bas")).unwrap();
    let exe = d.join("p.exe");
    let o = qb64rust_build(&d, &["--debug", "-q", "-m", "-x", "p.bas", "-o", exe.to_str().unwrap()]);
    assert!(o.status.success(), "{}", stdout(&o));
    let r = run(unattended(&exe).current_dir(&d), None, PROGRAM_LIMIT, "program");
    assert_eq!(r.status.code(), Some(0), "{}", stdout(&r));
    let recorded = text(&std::fs::read(corpus.join("s09_functions.output")).unwrap()).replace("\r\n", "\n");
    assert_eq!(stdout(&r).replace("\r\n", "\n"), recorded);
}

/// `-f:StripDebugSymbols=false` leaves the local symbols in the executable, the default strips them (spec
/// `compiler/cli`, scenario "Unstripped on request"), seen with the toolchain's `nm`. The `Makefile`'s
/// `objcopy --strip-unneeded` keeps the global ones (`QBMAIN` is listed either way), so a local one (type `t`) tells.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn strip_debug_symbols_false_keeps_symbols() {
    let d = scratch("strip");
    std::fs::write(d.join("p.bas"), SLICE_PROGRAM).unwrap();
    let has_local = |settings: &[&str]| {
        let exe = d.join("p.exe");
        let mut args = settings.to_vec();
        args.extend(["-q", "-x", "p.bas", "-o", exe.to_str().unwrap()]);
        let o = qb64rust_build(&d, &args);
        assert!(o.status.success(), "{}", stdout(&o));
        let nm = run(
            Command::new(support::toolchain("nm.exe")).arg(&exe),
            None,
            COMPILER_LIMIT,
            "toolchain",
        );
        let listed = stdout(&nm);
        // On Linux `objcopy --strip-unneeded` leaves an executable no symbols at all, as with QB64pe's Linux build
        // (measured, design "Measured" of `m7-linux`).
        if cfg!(windows) || settings.contains(&"-f:StripDebugSymbols=false") {
            // Mach-O puts one more `_` before every C++ name.
            let qbmain = if cfg!(target_os = "macos") {
                " T __Z6QBMAINPv"
            } else {
                " T _Z6QBMAINPv"
            };
            assert!(listed.contains(qbmain), "the global symbol stays: {listed}");
        }
        listed.lines().any(|l| l.split_whitespace().nth(1) == Some("t"))
    };
    assert!(has_local(&["-f:StripDebugSymbols=false"]));
    assert!(!has_local(&[]));
    assert!(!has_local(&["-f:StripDebugSymbols=true"]));
}

/// With a build cache, a debug build is no hit for a plain one's entry, and a second debug build is a hit (spec
/// `compiler/cli`, "Debug build", scenario "The build cache").
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn debug_build_is_cached_apart() {
    let d = scratch("debug-cache");
    std::fs::write(d.join("p.bas"), SLICE_PROGRAM).unwrap();
    let cache = d.join("cache");
    let build = |debug: bool| {
        let mut cmd = compiler();
        cmd.current_dir(&d)
            .env("QB64RUST_BUILD_CACHE", &cache)
            .args(["-x", "p.bas", "-o", "p.exe"]);
        if debug {
            cmd.arg("--debug");
        }
        let o = run(&mut cmd, None, COMPILER_LIMIT, "compiler");
        assert!(o.status.success(), "{}", stdout(&o));
        stdout(&o).contains("the same build is in")
    };
    assert!(!build(false), "the first plain build");
    assert!(!build(true), "a debug build after a plain one builds");
    // On macOS a debug build is never cached: its `.dSYM` is a folder beside the executable (spec
    // `editor/debug-adapter`, "A debug build can be debugged after its objects are gone").
    assert_eq!(build(true), !cfg!(target_os = "macos"), "a second debug build");
    assert!(build(false), "the plain build's entry is kept");
}

/// With a build cache, a build after `strings = "utf-8"` is added to the settings file is no hit for the first
/// build's entry, though the program's C++ is the same (spec `language/unicode-strings`, "The key changed").
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn the_strings_key_is_in_the_build_cache_key() {
    let d = scratch("strings-cache");
    std::fs::write(d.join("p.bas"), SLICE_PROGRAM).unwrap();
    let cache = d.join("cache");
    let build = || {
        let mut cmd = compiler();
        cmd.current_dir(&d)
            .env("QB64RUST_BUILD_CACHE", &cache)
            .args(["-x", "p.bas", "-o", "p.exe"]);
        let o = run(&mut cmd, None, COMPILER_LIMIT, "compiler");
        assert!(o.status.success(), "{}", stdout(&o));
        stdout(&o).contains("the same build is in")
    };
    assert!(!build(), "the first build");
    assert!(build(), "the same build again");
    std::fs::write(d.join("qb64rust.toml"), "[project]\nstrings = \"utf-8\"\n").unwrap();
    assert!(!build(), "the key changed");
}

/// A build is deterministic (`DECISIONS.md` 2026-10-27): the same program built twice with no cache is the same bytes,
/// so a cache of test passes keyed on the executable holds across a rebuild. A program that calls `_COMPILETIME$` is
/// the exception: it holds the time of its build.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn builds_are_deterministic() {
    let d = scratch("deterministic");
    std::fs::write(d.join("p.bas"), SLICE_PROGRAM).unwrap();
    let build = || {
        let mut cmd = compiler();
        cmd.current_dir(&d)
            .env_remove("QB64RUST_BUILD_CACHE")
            .args(["-q", "-x", "p.bas", "-o", "p.exe"]);
        let o = run(&mut cmd, None, COMPILER_LIMIT, "compiler");
        assert!(o.status.success(), "{}", stdout(&o));
        std::fs::read(d.join("p.exe")).unwrap()
    };
    let first = build();
    assert!(first == build(), "two builds of one program differ");
}

/// A build with the fixes on is not the cached build with them off (spec `compiler/fixes`, "Built again with a fix
/// turned on"), though this program's C++ is the same either way.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn fixes_build_is_cached_apart() {
    let d = scratch("fixes-cache");
    std::fs::write(d.join("p.bas"), SLICE_PROGRAM).unwrap();
    let cache = d.join("cache");
    let build = |fixes: &str| {
        let mut cmd = compiler();
        cmd.current_dir(&d)
            .env("QB64RUST_BUILD_CACHE", &cache)
            .args(["-x", "--fixes", fixes, "p.bas", "-o", "p.exe"]);
        let o = run(&mut cmd, None, COMPILER_LIMIT, "compiler");
        assert!(o.status.success(), "{}", stdout(&o));
        stdout(&o).contains("the same build is in")
    };
    assert!(!build("off"), "the first build");
    assert!(!build("on"), "a build with the fixes on after one with them off builds");
    assert!(build("on"), "a second build with them on is a hit");
    assert!(build("off"), "the first build's entry is kept");
}

/// A build with `enum = true` added to `[extensions]` is not the cached build before it (spec
/// `compiler/extensions`, "Built again with a feature turned on"), though this program's C++ is the same.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn extensions_build_is_cached_apart() {
    let d = scratch("extensions-cache");
    std::fs::write(d.join("p.bas"), SLICE_PROGRAM).unwrap();
    let cache = d.join("cache");
    let build = || {
        let mut cmd = compiler();
        cmd.current_dir(&d)
            .env("QB64RUST_BUILD_CACHE", &cache)
            .args(["-x", "p.bas", "-o", "p.exe"]);
        let o = run(&mut cmd, None, COMPILER_LIMIT, "compiler");
        assert!(o.status.success(), "{}", stdout(&o));
        stdout(&o).contains("the same build is in")
    };
    std::fs::write(d.join("qb64rust.toml"), "[extensions]\nenum = false\n").unwrap();
    assert!(!build(), "the first build");
    std::fs::write(d.join("qb64rust.toml"), "[extensions]\nenum = true\n").unwrap();
    assert!(!build(), "a build with ENUM on after one with it off builds");
    assert!(build(), "a second build with it on is a hit");
}

/// A build after `edition = "next"` is added to the settings file is not the cached build before it (spec
/// `compiler/editions`, "The edition changed"). The program declares its variable, so it builds in both editions.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn edition_build_is_cached_apart() {
    let d = scratch("edition-cache");
    std::fs::write(
        d.join("p.bas"),
        "$CONSOLE:ONLY\nDIM x AS SINGLE\nx = 1 / 4\nPRINT \"x=\"; x\nEND\n",
    )
    .unwrap();
    let cache = d.join("cache");
    let build = || {
        let mut cmd = compiler();
        cmd.current_dir(&d)
            .env("QB64RUST_BUILD_CACHE", &cache)
            .args(["-x", "p.bas", "-o", "p.exe"]);
        let o = run(&mut cmd, None, COMPILER_LIMIT, "compiler");
        assert!(o.status.success(), "{}", stdout(&o));
        stdout(&o).contains("the same build is in")
    };
    std::fs::write(d.join("qb64rust.toml"), "[project]\n").unwrap();
    assert!(!build(), "the first build");
    std::fs::write(d.join("qb64rust.toml"), "[project]\nedition = \"next\"\n").unwrap();
    assert!(!build(), "a build in the next edition after one without it builds");
    assert!(build(), "a second build in the next edition is a hit");
}

/// "A module changed" (spec `compiler/extensions`, "Imported module files in the build cache"): after `words.bas`
/// is edited, the program that imports it is built again, and prints the module's new text.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn module_build_is_cached_apart() {
    let d = scratch("module-cache");
    std::fs::write(
        d.join("p.bas"),
        "$EXTENSIONS:MODULES\n$CONSOLE:ONLY\nIMPORT Words\nWords.Hello\nSYSTEM\n",
    )
    .unwrap();
    let module = |word: &str| {
        format!("$EXTENSIONS:MODULES\nMODULE Words\nEXPORT Hello\nSUB Hello\n    PRINT \"{word}\"\nEND SUB\n")
    };
    let cache = d.join("cache");
    let exe = d.join("p.exe");
    let build = || {
        let mut cmd = compiler();
        cmd.current_dir(&d)
            .env("QB64RUST_BUILD_CACHE", &cache)
            .args(["-x", "p.bas", "-o", "p.exe"]);
        let o = run(&mut cmd, None, COMPILER_LIMIT, "compiler");
        assert!(o.status.success(), "{}", stdout(&o));
        let hit = stdout(&o).contains("the same build is in");
        let r = run(&mut unattended(&exe), None, PROGRAM_LIMIT, "program");
        (hit, stdout(&r).replace("\r\n", "\n"))
    };
    std::fs::write(d.join("words.bas"), module("one")).unwrap();
    assert_eq!(build(), (false, "one\n".to_string()), "the first build");
    std::fs::write(d.join("words.bas"), module("two")).unwrap();
    assert_eq!(
        build(),
        (false, "two\n".to_string()),
        "a build after the module changed"
    );
    assert_eq!(
        build(),
        (true, "two\n".to_string()),
        "a second build of the same text is a hit"
    );
}

/// Spec `compiler/project-init`, "Edition of a new project" and "Extensions of a new project": in an empty folder
/// the file puts the project in the edition `next`, which turns the group on, so an `ENUM` block in `main.bas`
/// compiles with no `$EXTENSIONS` line; a folder with a program gets nothing turned on, and its `enum = 3` still
/// compiles; `--extensions off` sets `qb64rust = false`; a bad value writes nothing; `--plan` names the edition.
#[test]
fn init_extensions() {
    let d = scratch("init-extensions");
    let o = qb64rust(&d, &["init", "fresh", "--yes"]);
    assert!(o.status.success(), "{}", stdout(&o));
    let toml = text(&std::fs::read(d.join("fresh/qb64rust.toml")).unwrap());
    assert!(toml.contains("\n[project]\n"), "{toml}");
    assert!(toml.contains("\nedition = \"next\"  # "), "{toml}");
    assert!(toml.contains("\n# [extensions]\n# qb64rust = true  # "), "{toml}");
    std::fs::write(
        d.join("fresh/main.bas"),
        "ENUM Hue\r\n    Red\r\nEND ENUM\r\nDIM c AS Hue\r\n",
    )
    .unwrap();
    let o = qb64rust(&d.join("fresh"), &["--dump", "ir", "main.bas"]);
    assert!(o.status.success(), "{}", stdout(&o));
    std::fs::create_dir_all(d.join("old")).unwrap();
    std::fs::write(d.join("old/game.bas"), "enum = 3: PRINT enum\r\n").unwrap();
    let o = qb64rust(&d, &["init", "old", "--yes"]);
    assert!(o.status.success(), "{}", stdout(&o));
    let toml = text(&std::fs::read(d.join("old/qb64rust.toml")).unwrap());
    assert!(toml.contains("\n# [extensions]\n# qb64rust = true"), "{toml}");
    let o = qb64rust(&d.join("old"), &["--dump", "ir", "game.bas"]);
    assert!(o.status.success(), "{}", stdout(&o));
    let o = qb64rust(&d, &["init", "plain", "--yes", "--extensions", "off"]);
    assert!(o.status.success(), "{}", stdout(&o));
    let toml = text(&std::fs::read(d.join("plain/qb64rust.toml")).unwrap());
    assert!(toml.contains("\n[extensions]\nqb64rust = false  # "), "{toml}");
    let o = qb64rust(&d, &["init", "bad", "--yes", "--extensions", "yes"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(
        stdout(&o).contains("--extensions is on or off, not `yes`"),
        "{}",
        stdout(&o)
    );
    assert!(!d.join("bad").exists());
    let o = qb64rust(&d, &["init", "bad", "--yes", "--edition", "2027"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(stdout(&o).contains("\"next\" or \"qb64pe\""), "{}", stdout(&o));
    assert!(!d.join("bad").exists());
    std::fs::create_dir_all(d.join("empty")).unwrap();
    let o = qb64rust(&d, &["init", "empty", "--plan"]);
    assert!(stdout(&o).contains("\"edition\":\"next\""), "{}", stdout(&o));
}

/// Builds `program` as `<name>.bas` in `d` with `--debug`, by absolute paths (the `#line` directives then name the
/// file by its full path, as the proxy will launch it); gives the executable.
fn debug_build(d: &Path, name: &str, program: &str) -> PathBuf {
    let bas = d.join(format!("{name}.bas"));
    std::fs::write(&bas, program).unwrap();
    let exe = d.join(format!("{name}.exe"));
    let o = qb64rust_build(
        d,
        &[
            "--debug",
            "-q",
            "-x",
            bas.to_str().unwrap(),
            "-o",
            exe.to_str().unwrap(),
        ],
    );
    assert!(o.status.success(), "{}", stdout(&o));
    exe
}

/// Where `lldb` stopped, in order: frame 0's function and `file:line:column` (`QBMAIN steps.bas:3:1`; a function
/// without line information alone, `error`). Printed to the test's stderr, so that `--nocapture` shows the sequence.
/// A `bt` marks its frame 0 `* frame #0:`, a stop does not. Off Windows the column is given as 1: `g++` writes the
/// column of the C++ statement (`steps.bas:5:16`), which `clang` on Windows does not, and a step goes by line either
/// way (measured, task 4.2 of `m7-linux`; without columns, `-gno-column-info`, `lldb` 18 stepped differently).
fn stops(out: &str) -> Vec<String> {
    let stops: Vec<String> = out
        .lines()
        .filter(|l| l.trim_start().starts_with("frame #0:"))
        .filter_map(|l| {
            let frame = l.split('`').nth(1)?;
            let function = frame.split('(').next()?;
            Some(match frame.rsplit_once(" at ") {
                Some((_, at)) => format!("{function} {}", column_1(at.trim())),
                None => function.to_string(),
            })
        })
        .collect();
    eprintln!("lldb stops: {stops:?}");
    stops
}

/// `file:line:column` with the column 1 off Windows (see [`stops`]); anything else as it is.
fn column_1(at: &str) -> String {
    if cfg!(windows) {
        return at.to_string();
    }
    let number = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    match at.rsplit_once(':') {
        Some((head, column)) if number(column) && head.rsplit_once(':').is_some_and(|(_, line)| number(line)) => {
            format!("{head}:1")
        }
        _ => at.to_string(),
    }
}

/// The values `lldb`'s `p` printed, in order, without their types (`(int32_t) 7` is `7`).
fn values(out: &str) -> Vec<String> {
    out.lines()
        .filter(|l| l.starts_with('(') && !l.starts_with("(lldb)"))
        .filter_map(|l| l.split_once(") ").map(|(_, v)| v.to_string()))
        .collect()
}

/// A breakpoint by `.bas` line resolves in `QBMAIN` and stops there, once per pass of the loop it is in; the main
/// module's variables read through their C names (spec `compiler/cli`, "Debug build", scenario "Line information";
/// the probe of `studies\36` §2).
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn debug_stops_at_a_line() {
    let d = scratch("lldb-line");
    let program = "$CONSOLE:ONLY\n' Line 11 is in a FOR loop.\nDIM SHARED total AS LONG\nTYPE pt\n    x AS INTEGER\n\
                   END TYPE\nDIM p AS pt\np.x = 1\ns$ = \"hi\"\nFOR i = 1 TO 2\n    total = total + i\nNEXT\n\
                   PRINT total; s$; p.x\nSYSTEM\n";
    let exe = debug_build(&d, "dbg", program);
    let out = support::lldb(
        &exe,
        &[
            "breakpoint set -f dbg.bas -l 11",
            "run",
            "p *__LONG_TOTAL",
            "continue",
            "p *__LONG_TOTAL",
        ],
    );
    assert!(out.contains("Breakpoint 1: where = dbg.exe`QBMAIN(void*) + "), "{out}");
    let at = out
        .lines()
        .find_map(|l| {
            l.strip_prefix("Breakpoint 1: where = ")?
                .split_once(" at ")?
                .1
                .split_once(", address = ")
        })
        .map(|(at, _)| column_1(at));
    assert_eq!(at.as_deref(), Some("dbg.bas:11:1"), "{out}");
    assert_eq!(stops(&out), ["QBMAIN dbg.bas:11:1", "QBMAIN dbg.bas:11:1"], "{out}");
    assert_eq!(values(&out), ["0", "1"], "{out}");
}

/// `next` from line 2 stops once on each BASIC line: a line of two statements is one stop, and a one-line `FOR`
/// loop is one stop for all its passes (`lldb` steps until the line changes, and the jump back stays on the line).
/// A breakpoint on that line stops there once, as the loop is entered.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn debug_next_steps_by_line() {
    let d = scratch("lldb-next");
    let program = "$CONSOLE:ONLY\na = 1\nb = 2\nc = 3: d = 4\nFOR i = 1 TO 3: t = t + i: NEXT\ne = 5\n\
                   PRINT a; b; c; d; e; t\nSYSTEM\n";
    let exe = debug_build(&d, "steps", program);
    let mut commands = vec!["breakpoint set -f steps.bas -l 2", "run"];
    commands.extend(["next"; 6]);
    let out = support::lldb(&exe, &commands);
    let lines: Vec<String> = (2..=8).map(|l| format!("QBMAIN steps.bas:{l}:1")).collect();
    assert_eq!(stops(&out), lines, "{out}");
    let out = support::lldb(
        &exe,
        &[
            "breakpoint set -f steps.bas -l 5",
            "run",
            "continue",
            "continue",
            "continue",
        ],
    );
    // Once as the loop is entered, not once per pass: the jump back lands after the breakpoint's address.
    assert_eq!(stops(&out), ["QBMAIN steps.bas:5:1"], "{out}");
}

/// An enum program in the other builds (task 3.7 of `extensions-switch-enum`, design D12): with `--coverage`, with
/// the value trace, with the call trace and in a debug build stepped by `lldb`. A line with a lookup (`Hue(n)`,
/// `PRINT c`, a `FOR EACH`) is one statement and one stop, as a line with a built-in call is, and the variable of
/// an enum is traced as a `LONG`.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn enum_program_other_builds() {
    let d = scratch("enum-builds");
    let program = "$EXTENSIONS:ENUM\n$CONSOLE:ONLY\nENUM Hue\n    Red\n    Green\nEND ENUM\nDIM c AS Hue, n AS LONG\n\
                   n = 1\nc = Hue(n)\nPRINT c\nFOR EACH c IN Hue: PRINT ENUMNAME$(c);: NEXT\nPRINT\nSYSTEM\n";
    std::fs::write(d.join("p.bas"), program).unwrap();
    let exe = d.join("p.exe");
    let want = "Green\nRedGreen\n";
    let counts = d.join("c.txt");
    let build = |args: &[&str]| {
        let mut line = vec!["-q", "-x"];
        line.extend(args);
        line.extend(["p.bas", "-o", exe.to_str().unwrap()]);
        let o = qb64rust_build(&d, &line);
        assert!(o.status.success(), "{args:?}: {}", stdout(&o));
    };
    build(&["--coverage"]);
    let r = run(
        unattended(&exe).current_dir(&d).env("QB64RUST_COVERAGE", &counts),
        None,
        PROGRAM_LIMIT,
        "program",
    );
    assert_eq!(stdout(&r).replace("\r\n", "\n"), want);
    let record = text(&std::fs::read(&counts).unwrap()).replace("\r\n", "\n");
    for line in ["0\t8\t1\t1\t", "0\t9\t1\t1\t", "0\t10\t1\t1\t"] {
        assert!(record.lines().any(|l| l == line), "{line:?} in {record}");
    }
    build(&["--trace-values"]);
    let (out, record) = run_traced(&d, &exe, &[], None, 0);
    assert_eq!(out, want);
    assert!(!trace_entry(&record, "C", "LONG", "-").is_empty(), "{record}");
    build(&["--call-trace"]);
    let r = run(unattended(&exe).current_dir(&d), None, PROGRAM_LIMIT, "program");
    assert_eq!(stdout(&r).replace("\r\n", "\n"), want);
    let exe = debug_build(&d, "enums", program);
    let mut commands = vec!["breakpoint set -f enums.bas -l 8", "run"];
    commands.extend(["next"; 4]);
    let out = support::lldb(&exe, &commands);
    let lines: Vec<String> = (8..=12).map(|l| format!("QBMAIN enums.bas:{l}:1")).collect();
    assert_eq!(stops(&out), lines, "{out}");
}

/// A module program in the other builds (task 3.8 of `modules`, design D12): with `--coverage` the module's lines
/// are counted under its own file; the value trace names the module's procedure `Words.TIDY`; the call trace's
/// stack names it `FUNCTION Words.Tidy$`, as the `MODULE` line and the header spell it; and a debug build steps
/// into it with `lldb`.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn module_program_other_builds() {
    let d = scratch("module-builds");
    let program = "$EXTENSIONS:MODULES\n$CONSOLE:ONLY\nIMPORT Words\nPRINT Words.Tidy$(\"  a \")\nSYSTEM\n";
    let module = "$EXTENSIONS:MODULES\nMODULE Words\nEXPORT Tidy\nFUNCTION Tidy$ (s AS STRING)\n\
                  \x20   DIM t AS STRING\n    t = LTRIM$(RTRIM$(s))\n    IF t = \"\" THEN ERROR 5\n\
                  \x20   Tidy$ = \"[\" + t + \"]\"\nEND FUNCTION\n";
    std::fs::write(d.join("p.bas"), program).unwrap();
    std::fs::write(d.join("words.bas"), module).unwrap();
    let exe = d.join("p.exe");
    let want = "[a]\n";
    let counts = d.join("c.txt");
    let build = |args: &[&str]| {
        let mut line = vec!["-q", "-x"];
        line.extend(args);
        line.extend(["p.bas", "-o", exe.to_str().unwrap()]);
        let o = qb64rust_build(&d, &line);
        assert!(o.status.success(), "{args:?}: {}", stdout(&o));
    };
    build(&["--coverage"]);
    let r = run(
        unattended(&exe).current_dir(&d).env("QB64RUST_COVERAGE", &counts),
        None,
        PROGRAM_LIMIT,
        "program",
    );
    assert_eq!(stdout(&r).replace("\r\n", "\n"), want);
    let record = text(&std::fs::read(&counts).unwrap()).replace("\r\n", "\n");
    assert!(
        record
            .lines()
            .any(|l| l.starts_with("file\t1\t") && l.ends_with("\twords.bas")),
        "{record}"
    );
    for line in ["0\t4\t1\t1\t", "1\t6\t5\t1\tLTRIM$ RTRIM$", "1\t8\t5\t1\t"] {
        assert!(record.lines().any(|l| l == line), "{line:?} in {record}");
    }
    build(&["--trace-values"]);
    let (out, record) = run_traced(&d, &exe, &[], None, 0);
    assert_eq!(out, want);
    assert!(
        !trace_entry(&record, "TIDY", "STRING", "Words.TIDY").is_empty(),
        "{record}"
    );
    // The error of an empty string, with the call stack.
    std::fs::write(d.join("p.bas"), program.replace("  a ", "  ")).unwrap();
    build(&["--call-trace"]);
    let r = run(
        unattended(&exe).current_dir(&d).env("QB64PE_NOPROMPT", "continue"),
        None,
        PROGRAM_LIMIT,
        "program",
    );
    let err = text(&r.stderr).replace("\r\n", "\n");
    assert!(
        err.contains("Call stack:\n  FUNCTION Words.Tidy$ (words.bas:7)\n  Main module (p.bas:4)\n"),
        "{err}"
    );
    let exe = debug_build(&d, "p", program);
    let out = support::lldb(&exe, &["breakpoint set -f p.bas -l 4", "run", "step"]);
    let stops = stops(&out);
    assert_eq!(stops.first().map(String::as_str), Some("QBMAIN p.bas:4:1"), "{out}");
    assert!(
        stops.iter().any(|s| s.starts_with("FUNC_Words__046__TIDY words.bas:")),
        "{out}"
    );
}

/// A program with lists and a map in the other builds (task 6.3 of `lists-and-maps`, design D14). With
/// `--coverage` an operation is one statement. The value trace records an item store under `NAMES[]` and
/// `AGES[]`, the count after each operation under `NAMES.COUNT` and `T.MEMBERS.COUNT`, and each operation as an
/// `untraced` line with its name; the hidden list and counter of a `FOR EACH` have no entry. The call trace's
/// stack names the FUNCTION a missing item stops in. A debug build steps line by line with `lldb`.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn collection_program_other_builds() {
    let d = scratch("collection-builds");
    let program = "$EXTENSIONS:COLLECTIONS\n$CONSOLE:ONLY\nTYPE Team\n    members AS LIST OF STRING\nEND TYPE\n\
                   DIM names AS LIST OF STRING, ages AS MAP OF STRING TO LONG, t AS Team\n\
                   names.Add \"a\"\nnames.Add \"b\"\nnames[1] = \"c\"\nages[\"x\"] = 3\nt.members.Add \"m\"\n\
                   FOR EACH s$ IN names: PRINT s$;: NEXT\nPRINT ages[\"x\"]; t.members.Count; Twice(names)\nSYSTEM\n\
                   FUNCTION Twice (x AS LIST OF STRING)\n    Twice = x.Count * 2\nEND FUNCTION\n";
    std::fs::write(d.join("p.bas"), program).unwrap();
    let exe = d.join("p.exe");
    let want = "ac 3  1  4 \n";
    let counts = d.join("c.txt");
    let build = |args: &[&str]| {
        let mut line = vec!["-q", "-x"];
        line.extend(args);
        line.extend(["p.bas", "-o", exe.to_str().unwrap()]);
        let o = qb64rust_build(&d, &line);
        assert!(o.status.success(), "{args:?}: {}", stdout(&o));
    };
    build(&["--coverage"]);
    let r = run(
        unattended(&exe).current_dir(&d).env("QB64RUST_COVERAGE", &counts),
        None,
        PROGRAM_LIMIT,
        "program",
    );
    assert_eq!(stdout(&r).replace("\r\n", "\n"), want);
    let record = text(&std::fs::read(&counts).unwrap()).replace("\r\n", "\n");
    for line in ["0\t7\t1\t1\t", "0\t9\t1\t1\t", "0\t10\t1\t1\t", "0\t11\t1\t1\t"] {
        assert!(record.lines().any(|l| l == line), "{line:?} in {record}");
    }
    build(&["--trace-values"]);
    let (out, record) = run_traced(&d, &exe, &[], None, 0);
    assert_eq!(out, want);
    assert_eq!(
        trace_entry(&record, "NAMES.COUNT", "LONG", "-"),
        ["2 0 2 0 1 2", "1 0:7 1", "1 0:8 2"]
    );
    assert_eq!(
        trace_entry(&record, "NAMES[]", "STRING", "-"),
        ["1 0 1 0 1 1", "1 0:9 \"c\""]
    );
    assert_eq!(trace_entry(&record, "AGES[]", "LONG", "-"), ["1 0 1 0 3 3", "1 0:10 3"]);
    assert_eq!(
        trace_entry(&record, "T.MEMBERS.COUNT", "LONG", "-"),
        ["1 0 1 0 1 1", "1 0:11 1"]
    );
    assert_eq!(
        trace_lines(&record, "untraced"),
        ["0 7 1 ADD NAMES -", "0 8 1 ADD NAMES -", "0 11 1 ADD T.MEMBERS -"]
    );
    assert!(!record.contains("EACH"), "{record}");
    // A missing item, with the call stack.
    std::fs::write(d.join("p.bas"), program.replace("x.Count * 2", "LEN(x[5])")).unwrap();
    build(&["--call-trace"]);
    let r = run(
        unattended(&exe).current_dir(&d).env("QB64PE_NOPROMPT", "continue"),
        None,
        PROGRAM_LIMIT,
        "program",
    );
    let err = text(&r.stderr).replace("\r\n", "\n");
    assert!(
        err.contains("Call stack:\n  FUNCTION Twice (p.bas:16)\n  Main module (p.bas:13)\n"),
        "{err}"
    );
    let exe = debug_build(&d, "colls", program);
    // The first `next` after the breakpoint stops again on its line, at `colls.bas:7:13`, a row of the line with a
    // column (`SOMEDAY.md`); on Linux and macOS at `7:1`. Each line reached by a step is one stop.
    let again = if cfg!(windows) { 13 } else { 1 };
    let mut commands = vec!["breakpoint set -f colls.bas -l 7", "run"];
    commands.extend(["next"; 7]);
    let out = support::lldb(&exe, &commands);
    let mut lines = vec![
        "QBMAIN colls.bas:7:1".to_string(),
        format!("QBMAIN colls.bas:7:{again}"),
    ];
    lines.extend((8..=13).map(|l| format!("QBMAIN colls.bas:{l}:1")));
    assert_eq!(stops(&out), lines, "{out}");
}

/// The program of a UTF-8 program's `FOR EACH` over a string and of the standard module `Text`.
const UTF8_STRINGS_PROGRAM: &str = "$STRINGS:UTF8\n$EXTENSIONS:COLLECTIONS, MODULES\n$CONSOLE:ONLY\nIMPORT Text\n\
                                    DIM c AS LONG, n AS LONG\ns$ = \"a\u{e9}\"\nFOR EACH c IN s$\n    n = n + c\nNEXT\n\
                                    PRINT n; Text.Count(s$); Text.Code(Text.Right$(s$, 1))\nPRINT Twice(s$)\nSYSTEM\n\
                                    FUNCTION Twice (x AS STRING)\n    Twice = LEN(Text.Left$(x, 1)) * 2\nEND FUNCTION\n";

/// A UTF-8 program with a `FOR EACH` over a string and calls of the standard module `Text` in the other builds
/// (task 5.3 of `utf8-strings`, design D8). The loop is the list loop: statements over hidden variables, which
/// have no trace entry. `Text` is the compiler's, as a built-in is: no coverage count, trace entry or call-trace
/// frame of its own, and no record names its file. An error in it stops at the caller's line. A debug build steps
/// over a `Text` call.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn utf8_strings_program_other_builds() {
    let d = scratch("utf8-strings-builds");
    std::fs::write(d.join("p.bas"), UTF8_STRINGS_PROGRAM).unwrap();
    let exe = d.join("p.exe");
    let want = " 330  2  233 \n 2 \n";
    let counts = d.join("c.txt");
    let build = |args: &[&str]| {
        let mut line = vec!["-q", "-x"];
        line.extend(args);
        line.extend(["p.bas", "-o", exe.to_str().unwrap()]);
        let o = qb64rust_build(&d, &line);
        assert!(o.status.success(), "{args:?}: {}", stdout(&o));
    };
    build(&["--coverage"]);
    let r = run(
        unattended(&exe).current_dir(&d).env("QB64RUST_COVERAGE", &counts),
        None,
        PROGRAM_LIMIT,
        "program",
    );
    assert_eq!(stdout(&r).replace("\r\n", "\n"), want);
    let record = text(&std::fs::read(&counts).unwrap()).replace("\r\n", "\n");
    let files: Vec<&str> = record.lines().filter(|l| l.starts_with("file\t")).collect();
    assert_eq!(files.len(), 1, "{record}");
    assert!(files[0].ends_with("\tp.bas"), "{record}");
    for line in ["0\t8\t5\t2\t", "0\t14\t5\t1\tLEN"] {
        assert!(record.lines().any(|l| l == line), "{line:?} in {record}");
    }
    assert!(!record.lines().any(|l| l.starts_with("1\t")), "{record}");
    build(&["--trace-values"]);
    let (out, record) = run_traced(&d, &exe, &[], None, 0);
    assert_eq!(out, want);
    assert_eq!(
        trace_entry(&record, "C", "LONG", "-"),
        ["2 0 2 0 97 233", "1 0:7 97", "1 0:7 233"]
    );
    assert!(!record.contains("Text.") && !record.contains("text.bas"), "{record}");
    // An error in `Text`, with the call stack.
    std::fs::write(
        d.join("p.bas"),
        UTF8_STRINGS_PROGRAM.replace("Text.Left$(x, 1)", "Text.Left$(x, -1)"),
    )
    .unwrap();
    build(&["--call-trace"]);
    let r = run(
        unattended(&exe).current_dir(&d).env("QB64PE_NOPROMPT", "continue"),
        None,
        PROGRAM_LIMIT,
        "program",
    );
    let err = text(&r.stderr).replace("\r\n", "\n");
    assert!(
        err.contains("Call stack:\n  FUNCTION Twice (p.bas:14)\n  Main module (p.bas:11)\n"),
        "{err}"
    );
    let exe = debug_build(&d, "utf8", UTF8_STRINGS_PROGRAM);
    let mut commands = vec!["breakpoint set -f utf8.bas -l 7", "run"];
    commands.extend(["next"; 8]);
    let out = support::lldb(&exe, &commands);
    // The loop's first `next` goes to the `NEXT` line's test, then each of the two characters stops on lines 7
    // (its code point stored), 8 and 9, and the loop's end on line 7 (its hidden copy released).
    let lines = [7, 9, 7, 8, 9, 7, 8, 9, 7].map(|l| format!("QBMAIN utf8.bas:{l}:1"));
    assert_eq!(stops(&out), lines, "{out}");
}

/// The UTF-8 program with `Text` built for the wasm target and run by Node (task 5.3 of `utf8-strings`, design D8)
/// prints what the desktop build prints. Needs the Emscripten SDK; without it the test says so and passes.
#[test]
#[ignore = "builds with the Emscripten SDK (QB64RUST_EMSDK_ROOT) and the C++ toolchain"]
fn utf8_strings_program_on_the_wasm_target() {
    let sdk = match qb64rust_driver::toolchain::find_emsdk(None) {
        Ok(sdk) => sdk,
        Err(why) => {
            eprintln!("skipped: no Emscripten SDK ({why})");
            return;
        }
    };
    let d = scratch("utf8-strings-wasm");
    std::fs::write(d.join("p.bas"), UTF8_STRINGS_PROGRAM).unwrap();
    let o = qb64rust_build(&d, &["-q", "-x", "--target", "wasm", "p.bas", "-o", "p.js"]);
    assert!(o.status.success(), "{}", stdout(&o));
    let mut node = Command::new(&sdk.node);
    node.current_dir(&d).arg(d.join("p.js"));
    let r = run(&mut node, None, PROGRAM_LIMIT, "node");
    assert_eq!(stdout(&r).replace("\r\n", "\n"), " 330  2  233 \n 2 \n");
    assert_eq!(r.status.code(), Some(0));
}

/// The debug symbol file of a program that imports `Text` lists the program's procedures and not the module's
/// (design D6 of `utf8-strings`): the debug adapter steps out of a function it does not list, as out of libqb, so a
/// step into `Text.Count` goes on to the program's next line. Only the symbol file, so no clone is needed.
#[test]
fn debug_info_leaves_out_a_standard_module() {
    let d = scratch("utf8-debug-info");
    std::fs::write(d.join("p.bas"), UTF8_STRINGS_PROGRAM).unwrap();
    let o = qb64rust(&d, &["--dump", "debug-info", "p.bas"]);
    assert!(o.status.success(), "{}", stdout(&o));
    let json: serde_json::Value = serde_json::from_str(&stdout(&o)).expect("JSON");
    let names: Vec<&str> = json["procedures"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["c_name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["FUNC_TWICE"]);
}

/// A module program built for the wasm target and run by Node (task 3.8 of `modules`, design D12) prints what the
/// desktop build prints. Needs the Emscripten SDK; without it the test says so and passes.
#[test]
#[ignore = "builds with the Emscripten SDK (QB64RUST_EMSDK_ROOT) and the C++ toolchain"]
fn module_program_on_the_wasm_target() {
    let sdk = match qb64rust_driver::toolchain::find_emsdk(None) {
        Ok(sdk) => sdk,
        Err(why) => {
            eprintln!("skipped: no Emscripten SDK ({why})");
            return;
        }
    };
    let d = scratch("module-wasm");
    let program =
        "$EXTENSIONS:MODULES\n$CONSOLE:ONLY\nIMPORT Words\nPRINT Words.Tidy$(\"  a \"); Words.Count\nSYSTEM\n";
    let module = "$EXTENSIONS:MODULES\nMODULE Words\nEXPORT Tidy, Count\nDIM SHARED n AS LONG\nn = 41\n\
                  FUNCTION Tidy$ (s AS STRING)\n    n = n + 1\n    Tidy$ = \"[\" + LTRIM$(RTRIM$(s)) + \"]\"\n\
                  END FUNCTION\nFUNCTION Count&\n    Count& = n\nEND FUNCTION\n";
    std::fs::write(d.join("p.bas"), program).unwrap();
    std::fs::write(d.join("words.bas"), module).unwrap();
    let o = qb64rust_build(&d, &["-q", "-x", "--target", "wasm", "p.bas", "-o", "p.js"]);
    assert!(o.status.success(), "{}", stdout(&o));
    let mut node = Command::new(&sdk.node);
    node.current_dir(&d).arg(d.join("p.js"));
    let r = run(&mut node, None, PROGRAM_LIMIT, "node");
    assert_eq!(stdout(&r).replace("\r\n", "\n"), "[a] 42 \n");
    assert_eq!(r.status.code(), Some(0));
}

/// `next` over a `CALL` goes to the next line; `step` enters the SUB at its header line (the prologue's `#line`) and
/// may pass through inline functions of libqb's headers, which have line information; `finish` returns to the
/// `CALL`'s line; `next` at the end of the SUB stops at `END SUB` and at the caller's line before the next one.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn debug_next_over_call_and_into_sub() {
    let d = scratch("lldb-call");
    let program = "$CONSOLE:ONLY\nx = 1\nCALL show(x)\ny = 2\nPRINT y\nSYSTEM\nSUB show (n)\n    n = n + 1\n\
                   PRINT n\nEND SUB\n";
    let exe = debug_build(&d, "call", program);
    let out = support::lldb(&exe, &["breakpoint set -f call.bas -l 3", "run", "next", "next"]);
    assert_eq!(
        stops(&out),
        ["QBMAIN call.bas:3:1", "QBMAIN call.bas:4:1", "QBMAIN call.bas:5:1"],
        "{out}"
    );
    // With g++ on Linux libqb's inline `is_error_pending` has line information in the program's object, and `step`
    // enters it on the way (two stops in `error_handle.h`; the adapter steps out of it), so two steps more. Apple's
    // clang stops in it once, at the SUB's header, and four steps reach line 8 as on Windows (measured on the
    // `macos-15` runner, 2026-12-04).
    let mut commands = vec!["breakpoint set -f call.bas -l 3", "run"];
    commands.extend(["step"; 4]);
    if cfg!(target_os = "linux") {
        commands.extend(["step"; 2]);
    }
    commands.extend(["finish", "next"]);
    let out = support::lldb(&exe, &commands);
    let s = stops(&out);
    assert!(s[1].starts_with("SUB_SHOW call.bas:7:"), "the header line first: {out}");
    assert!(s.contains(&"SUB_SHOW call.bas:8:1".to_string()), "{out}");
    assert!(s[s.len() - 2].starts_with("QBMAIN call.bas:3:"), "finish: {out}");
    assert_eq!(s[s.len() - 1], "QBMAIN call.bas:4:1", "{out}");
    let out = support::lldb(
        &exe,
        &["breakpoint set -f call.bas -l 9", "run", "next", "next", "next"],
    );
    let s = stops(&out);
    assert_eq!(s[0], "SUB_SHOW call.bas:9:1", "{out}");
    assert!(s[1].starts_with("SUB_SHOW call.bas:10:"), "END SUB: {out}");
    assert!(s[2].starts_with("QBMAIN call.bas:3:"), "back at the CALL: {out}");
    assert_eq!(s[3], "QBMAIN call.bas:4:1", "{out}");
}

/// `step` into a FUNCTION of an included file stops in that file, at its header line first: the header and `END`
/// lines are written under the procedure's own file, as its statements are. The steps between pass through the
/// lines of `data1.txt`, the procedure's data fragment, which has no `#line` of its own; they are printed.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn debug_step_into_an_included_function() {
    let d = scratch("lldb-include");
    std::fs::write(
        d.join("lib.bi"),
        "FUNCTION twice& (k AS LONG)\n    twice& = 2 * k\nEND FUNCTION\n",
    )
    .unwrap();
    let exe = debug_build(
        &d,
        "inc",
        "$CONSOLE:ONLY\nx& = twice&(3)\nPRINT x&\nSYSTEM\n'$INCLUDE:'lib.bi'\n",
    );
    let mut commands = vec!["breakpoint set -f inc.bas -l 2", "run"];
    commands.extend(["step"; 16]);
    let out = support::lldb(&exe, &commands);
    let s = stops(&out);
    assert_eq!(s[0], "QBMAIN inc.bas:2:1", "{out}");
    // On Windows the header is the first stop in the function; with g++ the lines of `data1.txt` come first.
    let first = s.iter().find(|s| s.starts_with("FUNC_TWICE lib.bi:"));
    assert!(
        first.is_some_and(|f| f.starts_with("FUNC_TWICE lib.bi:1:")),
        "the header, in the included file: {out}"
    );
    if cfg!(windows) {
        assert!(s[1].starts_with("FUNC_TWICE lib.bi:1:"), "{out}");
    }
    assert!(s.contains(&"FUNC_TWICE lib.bi:2:1".to_string()), "{out}");
    assert!(s.iter().all(|s| !s.starts_with("FUNC_TWICE inc.bas")), "{out}");
}

/// A `RESUME` retry: `next` over the raising line goes to the next line, the handler and the retry running inside
/// it; a breakpoint in the handler stops in a second `QBMAIN` frame, entered from libqb's `evnt` below the raising
/// line; the stops of `next` from there through the `RESUME` are printed.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn debug_resume_retry() {
    let d = scratch("lldb-retry");
    // Error 5 (`CHR$(-1)`), not 11: a division by zero is critical and reaches no handler.
    let program = "$CONSOLE:ONLY\nON ERROR GOTO h\nn = -1\ns$ = CHR$(n)\nPRINT s$\nSYSTEM\nh:\nn = 65\nRESUME\n";
    let exe = debug_build(&d, "retry", program);
    let out = support::lldb(
        &exe,
        &["breakpoint set -f retry.bas -l 3", "run", "next", "next", "next"],
    );
    let lines: Vec<String> = (3..=6).map(|l| format!("QBMAIN retry.bas:{l}:1")).collect();
    assert_eq!(stops(&out), lines, "{out}");
    let out = support::lldb(
        &exe,
        &[
            "breakpoint set -f retry.bas -l 8",
            "run",
            "bt 4",
            "next",
            "next",
            "next",
        ],
    );
    let s = stops(&out);
    assert_eq!(s[0], "QBMAIN retry.bas:8:1", "{out}");
    assert!(
        out.contains("frame #1: ") && out.contains("`evnt(linenumber=4"),
        "{out}"
    );
    assert!(
        out.contains("frame #2: ") && out.contains("`QBMAIN(unused=") && out.contains(" at retry.bas:4:"),
        "{out}"
    );
    assert!(s.contains(&"QBMAIN retry.bas:9:1".to_string()), "{out}");
}

/// Each storage's value read by the C expression the symbol file's `c_name`, `reach` and layouts give: a main-module
/// variable, a `STATIC`, a local and a parameter of a SUB through their pointers, an element of a static array
/// through its descriptor, a `STRING` through its `qbs`, the members of a user type at their offsets.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn debug_reads_each_storage() {
    let d = scratch("lldb-reads");
    let program = "$CONSOLE:ONLY\nTYPE pt\n    x AS INTEGER\n    nm AS STRING * 4\nEND TYPE\nDIM SHARED total AS LONG\n\
                   DIM a(1 TO 3) AS SINGLE\nDIM s AS STRING\nDIM p AS pt\n\
                   total = 7: a(2) = 1.5: s = \"hi\": p.x = 3: p.nm = \"abcd\"\nCALL show(total)\nSYSTEM\n\
                   SUB show (n AS LONG)\n    STATIC calls AS INTEGER\n    x = n + 1\n    calls = calls + 1\n\
                   PRINT x\nEND SUB\n";
    let exe = debug_build(&d, "reads", program);
    let info: serde_json::Value =
        serde_json::from_str(&text(&std::fs::read(d.join("reads.exe.debug.json")).unwrap())).unwrap();
    let var = |name: &str| {
        let v = info["variables"]
            .as_array()
            .unwrap()
            .iter()
            .find(|v| v["name"] == name)
            .unwrap_or_else(|| panic!("{name} in the symbol file"));
        (
            v["c_name"].as_str().unwrap().to_string(),
            v["reach"].as_str().unwrap().to_string(),
        )
    };
    let pointer = |name: &str, reach: &str| {
        let (c, r) = var(name);
        assert_eq!(r, reach, "{name}");
        format!("p *{c}")
    };
    let (a, reach_a) = var("A");
    assert_eq!(reach_a, "descriptor");
    let layouts = &info["layouts"];
    let data = layouts["array"]["data"].as_u64().unwrap();
    // One dimension (n = 1, k = 0): its lower bound is at the first slot.
    let lower = layouts["array"]["dimensions"]["first_slot"].as_u64().unwrap();
    let (s, reach_s) = var("S");
    assert_eq!(reach_s, "string");
    let (p, reach_p) = var("P");
    assert_eq!(reach_p, "bytes");
    let pt = &info["types"][0]["members"];
    let (x_at, nm_at) = (pt[0]["offset"].as_u64().unwrap(), pt[1]["offset"].as_u64().unwrap());
    let commands = [
        "breakpoint set -f reads.bas -l 17".to_string(),
        "run".to_string(),
        pointer("TOTAL", "pointer"),
        pointer("CALLS", "pointer"),
        pointer("X", "pointer"),
        pointer("N", "param-pointer"),
        format!("p ((float*){a}[{data}])[2 - {a}[{lower}]]"),
        // `lldb` 20 on Linux cannot read a `qbs` from memory (each member "extracting data from value failed", `len`
        // 0; measured, task 4.2 of `m7-linux`), so there `len` is read at its offset of the symbol file, as the
        // adapter reads it.
        if cfg!(windows) {
            format!("p {s}->len")
        } else {
            let len = layouts["qbs"]["len"].as_u64().unwrap();
            format!("p *(int32_t*)((char*){s} + {len})")
        },
        format!("p *(char(*)[2]){s}->chr"),
        format!("p *(short*)((char*){p} + {x_at})"),
        format!("p *(char(*)[4])((char*){p} + {nm_at})"),
    ];
    let commands: Vec<&str> = commands.iter().map(String::as_str).collect();
    let out = support::lldb(&exe, &commands);
    assert_eq!(stops(&out), ["SUB_SHOW reads.bas:17:1"], "{out}");
    assert_eq!(
        values(&out),
        ["7", "1", "8", "7", "1.5", "2", "\"hi\"", "3", "\"abcd\""],
        "{out}"
    );
}

/// A function breakpoint on libqb's `error` with a condition on its code stops at error 5, with the program's line
/// in the frame below it; libqb has no debug information, so the code is read from its register (the first argument:
/// `ecx` on x64 Windows, `edi` on Linux). With a condition on another code the program runs to its end.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn debug_stops_at_error() {
    let d = scratch("lldb-error");
    let exe = debug_build(&d, "err", "$CONSOLE:ONLY\nx = 1\nERROR 5\nPRINT x\nSYSTEM\n");
    let (reg, error) = (qb64rust_dap::FIRST_ARG, qb64rust_dap::ERROR_FUNCTION);
    let out = support::lldb(
        &exe,
        &[
            &format!("breakpoint set -n {error} -c \"(int){reg} == 5\""),
            "run",
            "bt 3",
        ],
    );
    assert!(out.contains("Breakpoint 1: where = err.exe`error(int)"), "{out}");
    assert_eq!(stops(&out), ["error"], "{out}");
    assert!(
        out.lines().any(|l| l.contains("frame #1: ")
            && l.contains("`QBMAIN(unused=")
            && l.rsplit_once(" at ")
                .is_some_and(|(_, at)| column_1(at.trim()) == "err.bas:3:1")),
        "{out}"
    );
    let out = support::lldb(
        &exe,
        &[&format!("breakpoint set -n {error} -c \"(int){reg} == 6\""), "run"],
    );
    assert!(stops(&out).is_empty(), "{out}");
    assert!(out.contains("exited with status = "), "{out}");
}

/// A debug build writes `<exe>.debug.json` beside the executable (spec `compiler/debug-info`, "Written beside the
/// executable"), into another folder than the source's, and the file is what `--dump debug-info` prints but for the
/// main file's path.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn debug_build_writes_symbol_file() {
    let d = scratch("debug-file");
    let program = "$CONSOLE:ONLY\nDIM SHARED total AS LONG\nCALL show(2)\nSYSTEM\nSUB show (n AS LONG)\n\
                   total = total + n\nEND SUB\n";
    std::fs::write(d.join("p.bas"), program).unwrap();
    std::fs::create_dir(d.join("out")).unwrap();
    let o = qb64rust_build(&d, &["--debug", "-q", "-x", "p.bas", "-o", "out/p.exe"]);
    assert!(o.status.success(), "{}", stdout(&o));
    let file = d.join("out/p.exe.debug.json");
    let text = text(&std::fs::read(&file).expect("the symbol file"));
    let json: serde_json::Value = serde_json::from_str(&text).expect("JSON");
    assert_eq!(json["version"], 1);
    assert_eq!(json["procedures"][0]["c_name"], "SUB_SHOW");
    let dump = stdout(&qb64rust(&d, &["--dump", "debug-info", "p.bas"]));
    assert_eq!(text, dump);
}

/// A build without `--debug` writes no symbol file and removes one an earlier build left (spec `compiler/debug-info`,
/// "Not written otherwise").
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn plain_build_removes_symbol_file() {
    let d = scratch("debug-stale");
    std::fs::write(d.join("p.bas"), SLICE_PROGRAM).unwrap();
    let file = d.join("p.exe.debug.json");
    let o = qb64rust_build(&d, &["-q", "-x", "p.bas", "-o", "p.exe"]);
    assert!(o.status.success(), "{}", stdout(&o));
    assert!(!file.exists(), "a plain build writes none");
    std::fs::write(&file, b"stale").unwrap();
    let o = qb64rust_build(&d, &["-q", "-x", "p.bas", "-o", "p.exe"]);
    assert!(o.status.success(), "{}", stdout(&o));
    assert!(!file.exists(), "the earlier build's file is removed");
}

/// A debug build that fails removes the symbol file an earlier build left, with its executable (spec
/// `compiler/debug-info`, "A failed build").
#[test]
fn failed_build_removes_symbol_file() {
    let d = scratch("debug-failed");
    std::fs::write(d.join("p.bas"), "PRINT (\n").unwrap();
    std::fs::write(d.join("p.exe"), b"stale").unwrap();
    let file = d.join("p.exe.debug.json");
    std::fs::write(&file, b"stale").unwrap();
    let o = qb64rust(&d, &["--debug", "-q", "-x", "p.bas", "-o", "p.exe"]);
    assert!(!o.status.success(), "{}", stdout(&o));
    assert!(!d.join("p.exe").exists(), "the executable is removed");
    assert!(!file.exists(), "its symbol file is removed");
}

#[test]
fn unknown_setting() {
    let d = scratch("setting");
    std::fs::write(d.join("prog.bas"), SLICE_PROGRAM).unwrap();
    std::fs::write(d.join("prog.exe"), b"stale").unwrap();
    let o = qb64rust(
        &d,
        &[
            "-f:MaxCompilerProcesses=2",
            "-q",
            "-m",
            "-x",
            "prog.bas",
            "-o",
            "prog.exe",
        ],
    );
    assert_eq!(o.status.code(), Some(1));
    let out = stdout(&o);
    assert!(
        out.contains("setting `MaxCompilerProcesses` is not supported yet"),
        "{out}"
    );
    assert!(!d.join("prog.exe").exists(), "no executable is left at the output path");
    let o = qb64rust(
        &d,
        &["-f:GenerateLicenseFile=maybe", "-q", "-x", "prog.bas", "-o", "prog.exe"],
    );
    assert_eq!(o.status.code(), Some(1));
    assert!(stdout(&o).contains("needs `true` or `false`"), "{}", stdout(&o));
}

/// `-f:GenerateLicenseFile=true` writes `<exe>.license.txt` beside the executable, naming the parts of libqb the
/// program links (spec `compiler/cli`, "The licence file"; design D6 of `m3-asserts-debug-zlib`); without the
/// setting, or with `false`, none is written and one an earlier build left stays, as `qb64pe` does. Through the
/// build cache the file is kept and copied with the executable, and an entry without it is no hit for a build that
/// asks for it.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn license_file() {
    let d = scratch("license");
    std::fs::write(
        d.join("p.bas"),
        "$CONSOLE:ONLY\nPRINT LEN(_INFLATE$(_DEFLATE$(\"abc\")))\nSYSTEM\n",
    )
    .unwrap();
    let cache = d.join("cache");
    let build = |settings: &[&str], cached: bool| {
        let mut args = settings.to_vec();
        args.extend(["-q", "-m", "-x", "p.bas", "-o", "p.exe"]);
        let mut cmd = compiler();
        cmd.current_dir(&d).args(&args);
        if cached {
            cmd.env("QB64RUST_BUILD_CACHE", &cache);
        }
        let o = run(&mut cmd, None, COMPILER_LIMIT, "compiler");
        assert_eq!(o.status.code(), Some(0), "{}", stdout(&o));
        assert!(d.join("p.exe").is_file());
    };
    let license = d.join("p.exe.license.txt");
    build(&["-f:GenerateLicenseFile=true"], false);
    let text = std::fs::read(&license).unwrap();
    let has = |what: &str| text.windows(what.len()).any(|w| w == what.as_bytes());
    // The runtime's own licence, and that of the data-processing part (miniz), which this program links.
    assert!(has("License of QB64-PE runtime"));
    assert!(has("miniz"));
    // A build without the setting leaves the file an earlier build left, as `qb64pe` does.
    build(&[], false);
    assert_eq!(std::fs::read(&license).unwrap(), text);
    build(&["-f:GenerateLicenseFile=false"], false);
    assert_eq!(std::fs::read(&license).unwrap(), text);
    std::fs::remove_file(&license).unwrap();
    build(&[], false);
    assert!(!license.exists());
    // Through the cache: an entry made without the file is no hit for a build with it, and the one made with it
    // brings its file along.
    build(&[], true);
    build(&["-f:GenerateLicenseFile=true"], true);
    assert_eq!(std::fs::read(&license).unwrap(), text);
    std::fs::remove_file(&license).unwrap();
    std::fs::remove_file(d.join("p.exe")).unwrap();
    build(&["-f:GenerateLicenseFile=true"], true);
    assert_eq!(std::fs::read(&license).unwrap(), text);
}

#[test]
fn program_with_an_error() {
    let d = scratch("error");
    std::fs::write(d.join("prog.bas"), "$CONSOLE:ONLY\nPRINT 1 +\n").unwrap();
    std::fs::write(d.join("prog.exe"), b"stale").unwrap();
    let o = qb64rust(&d, &["-q", "-m", "-x", "prog.bas", "-o", "prog.exe"]);
    assert_eq!(o.status.code(), Some(1));
    let out = stdout(&o);
    assert!(out.contains("prog.bas:2:10: error: expected an expression"), "{out}");
    assert!(out.ends_with("1 error\n"), "{out}");
    assert!(!d.join("prog.exe").exists(), "no executable is left at the output path");
}

/// Spec scenarios "Default root" and `--include-root` (design D9): a file found only under the root given is
/// included; without `--include-root` the root is the executable's folder, where it is not, and the include is
/// "not found"; the working directory plays no part (the file is also there, and not taken).
#[test]
fn include_root() {
    let d = scratch("include-root");
    let main = d.join("main");
    let root = d.join("root");
    std::fs::create_dir_all(root.join("extra")).unwrap();
    std::fs::create_dir_all(&main).unwrap();
    std::fs::write(root.join("extra/x.bi"), "x = 1\n").unwrap();
    std::fs::create_dir_all(d.join("extra")).unwrap();
    std::fs::write(d.join("extra/x.bi"), "x = 2\n").unwrap();
    std::fs::write(main.join("p.bas"), "$CONSOLE:ONLY\n'$INCLUDE:'extra/x.bi'\nPRINT x\n").unwrap();
    let p = main.join("p.bas");
    let o = qb64rust(&d, &["--dump", "typed", p.to_str().unwrap(), "--include-root", "root"]);
    assert!(o.status.success(), "{}", stdout(&o));
    assert!(stdout(&o).contains("Int 1"), "{}", stdout(&o));
    let o = qb64rust(&d, &["--dump", "typed", p.to_str().unwrap()]);
    assert_eq!(o.status.code(), Some(1));
    assert!(
        stdout(&o).contains("included file `extra/x.bi` not found"),
        "{}",
        stdout(&o)
    );
}

/// A `DECLARE LIBRARY` name that the QB64pe folder does not hold is looked for from `--include-root` too, as
/// QB64GuiTools' `"QB64GuiTools\dev_framework\GuiAppFrame"` is (`DECISIONS.md` 2026-11-29). The QB64pe folder
/// comes first: with the header in both, the C++ includes the QB64pe folder's.
#[test]
fn library_from_the_include_root_after_the_qb64pe_folder() {
    let d = scratch("library-include-root");
    for dir in ["q/internal/c", "q/both", "r/lib", "r/both", "p"] {
        std::fs::create_dir_all(d.join(dir)).unwrap();
    }
    std::fs::write(d.join("q/internal/c/qbx.cpp"), "").unwrap();
    for h in ["r/lib/x.h", "q/both/y.h", "r/both/y.h"] {
        std::fs::write(d.join(h), "static int x_one(void) { return 1; }\n").unwrap();
    }
    let prog = |file: &str, name: &str| {
        let p = d.join("p").join(file);
        std::fs::write(
            &p,
            format!("DECLARE LIBRARY \"{name}\"\n    FUNCTION x_one& ()\nEND DECLARE\nPRINT x_one\n"),
        )
        .unwrap();
        p.to_str().unwrap().to_string()
    };
    let (lib, both) = (prog("lib.bas", "lib/x"), prog("both.bas", "both/y"));
    let args = |p: &str, root: bool| {
        let mut a = vec!["--dump", "cpp", "--qb64pe-root", "q"];
        if root {
            a.extend(["--include-root", "r"]);
        }
        a.push(p);
        a.into_iter().map(str::to_string).collect::<Vec<_>>()
    };
    let call = |a: Vec<String>| qb64rust(&d, &a.iter().map(String::as_str).collect::<Vec<_>>());
    let o = call(args(&lib, true));
    assert!(o.status.success(), "{}", stdout(&o));
    let o = call(args(&lib, false));
    assert_eq!(o.status.code(), Some(1), "{}", stdout(&o));
    assert!(stdout(&o).contains("LIBRARY not found"), "{}", stdout(&o));
    let o = call(args(&both, true));
    assert!(o.status.success(), "{}", stdout(&o));
    let cpp = stdout(&o).replace('\\', "/");
    assert!(cpp.contains("q/both/y.h") && !cpp.contains("r/both/y.h"), "{cpp}");
}

#[test]
fn unknown_statement() {
    let d = scratch("unknown");
    // `VARSEG` of an element of a `_BIT` array stands for a construct not compiled yet; `FILES` did until
    // `m4-builtins-remaining`, `SUB _GL` until `m4-sub-gl`, `FOR` over an element of a member array until
    // `m4-left-marked`.
    std::fs::write(d.join("p.bas"), format!("{MARKED_PREAMBLE}{MARKED}")).unwrap();
    let o = qb64rust(&d, &["p.bas"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(
        stdout(&o)
            .lines()
            .any(|l| l.starts_with("p.bas:3:14: error: not supported yet:")),
        "{}",
        stdout(&o)
    );
}

/// The `DIM` that makes `PRINT VARSEG(bb(1))` a statement not compiled yet (`VARSEG` of an element of a `_BIT`
/// array; not measured).
const MARKED_PREAMBLE: &str = "$CONSOLE:ONLY\nDIM bb(2) AS _BIT\n";
const MARKED: &str = "PRINT VARSEG(bb(1))\n";

#[test]
fn summary() {
    let d = scratch("summary");
    let text = format!("{MARKED_PREAMBLE}{MARKED}PRINT 1 +\n{MARKED}");
    std::fs::write(d.join("p.bas"), text).unwrap();
    let o = qb64rust(&d, &["p.bas"]);
    assert_eq!(o.status.code(), Some(1));
    let out = stdout(&o);
    assert_eq!(out.lines().last(), Some("3 errors (2 not supported yet)"), "{out}");
}

#[test]
fn generate_cpp_only() {
    let d = scratch("z");
    std::fs::write(d.join("p.bas"), SLICE_PROGRAM).unwrap();
    let o = qb64rust(&d, &["-z", "p.bas"]);
    assert!(o.status.success(), "{}", stdout(&o));
    let temp = PathBuf::from(stdout(&o).trim());
    assert!(temp.join("main0.txt").is_file());
    for f in qb64rust_codegen_cpp::FRAGMENTS {
        assert!(temp.join(f).is_file(), "{f}");
    }
    assert!(!d.join(default_exe("p")).exists());
}

/// `-z` builds no program, so an earlier one stays when the source has an error; a build removes it.
#[test]
fn generate_cpp_only_keeps_an_earlier_program() {
    let d = scratch("z-stale");
    std::fs::write(d.join("p.bas"), "PRINT 1 +\n").unwrap();
    let exe = write_stale(&d, "p");
    for args in [&["-z", "p.bas"][..], &["-z", "-f:NoSuch=1", "p.bas"]] {
        assert_eq!(qb64rust(&d, args).status.code(), Some(1), "{args:?}");
        assert!(exe.is_file(), "{args:?}");
    }
    assert_eq!(qb64rust(&d, &["p.bas"]).status.code(), Some(1));
    assert!(!exe.exists());
}

/// The names in a folder, in order.
fn names_in(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(folder)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

/// `--check` prints what `-z` finds, and writes and removes no file (spec `compiler/cli`, "Check only").
#[test]
fn check_writes_nothing() {
    let d = scratch("check");
    std::fs::write(d.join("p.bas"), SLICE_PROGRAM).unwrap();
    let exe = default_exe("p");
    std::fs::write(d.join(&exe), "an older program").unwrap();
    let before = names_in(&d);
    let o = qb64rust(&d, &["--check", "p.bas"]);
    assert_eq!((o.status.code(), stdout(&o).as_str()), (Some(0), ""));
    assert_eq!(names_in(&d), before);

    std::fs::write(d.join("p.bas"), "x = 1\nPRINT 1 +\n").unwrap();
    let o = qb64rust(&d, &["--check", "p.bas"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(stdout(&o).starts_with("p.bas:2:"), "{}", stdout(&o));
    assert_eq!(names_in(&d), before);

    std::fs::write(d.join("p.bas"), "CONST c = 2 ^ 3 ^ 2\nPRINT c\n").unwrap();
    let o = qb64rust(&d, &["--check", "-w", "p.bas"]);
    assert_eq!(o.status.code(), Some(0));
    assert!(stdout(&o).contains("warning:"), "{}", stdout(&o));

    for other in [&["-z"][..], &["-o", "q.exe"], &["-p"], &["-y"], &["--dump", "ir"]] {
        let args = [&["--check", "p.bas"], other].concat();
        let o = qb64rust(&d, &args);
        assert!(!o.status.success(), "{args:?}");
        assert!(
            stdout(&o).contains("--check writes no file"),
            "{args:?}: {}",
            stdout(&o)
        );
    }
    assert_eq!(names_in(&d), before);
}

/// `--print-build-inputs` (design D1 of `testing-reset`, D6 of `own-libqb`): the program's half of the build's key
/// and then the libqb half as the last two lines, 32 hex digits each; the program's half the same for the same
/// program and another for another; `uncached` alone for a program whose executable holds its build time; never an
/// executable. The test runner's pass cache reads those two lines (`tools/legacy_tests/run_legacy_tests.py`,
/// `build_inputs`): a change of the format turns the cache off unseen.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn print_build_inputs() {
    let d = scratch("inputs");
    let keys = |src: &str| {
        std::fs::write(d.join("p.bas"), src).unwrap();
        let o = qb64rust(&d, &["--print-build-inputs", "p.bas"]);
        assert!(o.status.success(), "{}", stdout(&o));
        assert!(!d.join(default_exe("p")).exists());
        let out = stdout(&o);
        let lines: Vec<&str> = out.lines().collect();
        lines[lines.len().saturating_sub(2)..].join(" ")
    };
    let first = keys(SLICE_PROGRAM);
    for key in first.split(' ') {
        assert_eq!(key.len(), 32, "{first}");
        assert!(key.bytes().all(|b| b.is_ascii_hexdigit()), "{first}");
    }
    assert_eq!(first, keys(SLICE_PROGRAM));
    let other = keys("$CONSOLE:ONLY\nPRINT 2\nEND\n");
    assert_ne!(first.split(' ').next(), other.split(' ').next());
    std::fs::write(d.join("p.bas"), "$CONSOLE:ONLY\nPRINT _COMPILEDATE$\nEND\n").unwrap();
    let o = qb64rust(&d, &["--print-build-inputs", "p.bas"]);
    assert_eq!(stdout(&o).lines().last(), Some("uncached"), "{}", stdout(&o));
}

/// The libqb half of `--print-build-inputs` follows the bytes of the libqb objects a program links, of the headers its
/// `qbx.cpp` includes and of the makefiles, not libqb's sources (design D6 of `own-libqb`). A small libqb of the test's
/// own, with the `Makefile` variables the driver reads, built with the clone's toolchain: a comment in `libqb.cpp`
/// leaves the key; a changed constant there, a comment in a header `qbx.cpp` includes, one in `qbx.cpp` itself and a
/// changed `Makefile` change it; a changed audio source changes the key of a program that plays sound only.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn print_build_inputs_follows_the_compiled_libqb() {
    let d = scratch("libqb-inputs");
    let libqb = d.join("libqb");
    let c = libqb.join("internal").join("c");
    let files = [
        (
            "Makefile",
            "ifeq ($(OS),win)\nSHELL := cmd\nendif\n\
             CXXFLAGS := $(CXXFLAGS_EXTRA)\n\
             QBLIB := internal/c/libqb_make_$(if $(DEP_AUDIO_MINIAUDIO),1,0).o\n\
             EXE_LIBS := internal/c/libqb/src/a.o\n\
             ifeq ($(DEP_AUDIO_MINIAUDIO),y)\nEXE_LIBS += internal/c/parts/audio/audio.a\nendif\n\
             internal/c/libqb_make_%.o: internal/c/libqb.cpp\n\t$(CXX) $(CXXFLAGS) -c $< -o $@\n\
             %.o: %.cpp\n\t$(CXX) $(CXXFLAGS) -c $< -o $@\n\
             internal/c/parts/audio/audio.a: internal/c/parts/audio/audio.o\n\t$(AR) rcs $@ $<\n",
        ),
        (
            "internal/c/qbx.cpp",
            "#include \"common.h\"\nint main() { return f(); }\n",
        ),
        ("internal/c/common.h", "int f();\n"),
        ("internal/c/libqb.cpp", "int f() { return 1; }\n"),
        ("internal/c/libqb/src/a.cpp", "int a() { return 2; }\n"),
        ("internal/c/parts/audio/audio.cpp", "int s() { return 3; }\n"),
    ];
    for (name, text) in files {
        let p = libqb.join(name);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }
    let root = libqb.to_str().unwrap().to_string();
    let key = |name: &str, src: &str| {
        std::fs::write(d.join(name), src).unwrap();
        let o = qb64rust(&d, &["--print-build-inputs", "--libqb-root", &root, name]);
        assert!(o.status.success(), "{}", stdout(&o));
        stdout(&o).lines().last().unwrap_or_default().to_string()
    };
    let keys = || {
        (
            key("plain.bas", "$CONSOLE:ONLY\nPRINT 1\nEND\n"),
            key("sound.bas", "$CONSOLE:ONLY\nSOUND 440, 1\nEND\n"),
        )
    };
    // mingw32-make compares times in whole seconds: a source written in the second its object was built looks older.
    let later = || std::thread::sleep(std::time::Duration::from_millis(1100));
    let write = |name: &str, text: &str| {
        later();
        std::fs::write(libqb.join(name), text).unwrap();
    };
    let append = |name: &str, text: &str| {
        later();
        let p = libqb.join(name);
        let mut all = std::fs::read(&p).unwrap();
        all.extend_from_slice(text.as_bytes());
        std::fs::write(&p, all).unwrap();
    };
    let first = keys();
    assert_eq!(first.0.len(), 32, "{first:?}");
    assert_ne!(first.0, first.1, "the sound program links the audio archive");
    assert!(c.join("parts/audio/audio.a").is_file());
    append("internal/c/libqb.cpp", "// a comment\n");
    assert_eq!(keys(), first, "a comment leaves every object the same");
    write("internal/c/libqb.cpp", "int f() { return 7; }\n// a comment\n");
    let constant = keys();
    assert!(constant.0 != first.0 && constant.1 != first.1, "a changed constant");
    append("internal/c/common.h", "// a comment\n");
    let header = keys();
    assert!(
        header.0 != constant.0 && header.1 != constant.1,
        "a header qbx.cpp includes"
    );
    append("internal/c/qbx.cpp", "// a comment\n");
    let qbx = keys();
    assert!(qbx.0 != header.0 && qbx.1 != header.1, "qbx.cpp itself");
    append("Makefile", "# a comment\n");
    let makefile = keys();
    assert!(makefile.0 != qbx.0 && makefile.1 != qbx.1, "the Makefile");
    write("internal/c/parts/audio/audio.cpp", "int s() { return 4; }\n");
    let audio = keys();
    assert_eq!(audio.0, makefile.0, "the plain program links no audio");
    assert_ne!(audio.1, makefile.1, "the sound program does");
}

#[test]
fn typed_dump() {
    let d = scratch("typed");
    std::fs::write(d.join("p.bas"), "$CONSOLE:ONLY\ni% = 1\nPRINT i% + 1\n").unwrap();
    let o = qb64rust(&d, &["--dump", "typed", "p.bas"]);
    assert_eq!(o.status.code(), Some(0));
    let out = stdout(&o);
    assert!(out.contains("Binary Add : I32 (qb I64)"), "{out}");
    assert!(out.contains("Var I : I16"), "{out}");
    let o = qb64rust(&d, &["--dump", "typed", "missing-and-bad.bas"]);
    assert_eq!(o.status.code(), Some(1));
}

/// `--dump debug-info` prints the debug symbol file without building (spec `compiler/debug-info`, "Dump of a valid
/// program"), with the main file's path as given; a program with an error exits with 1.
#[test]
fn debug_info_dump() {
    let d = scratch("debug-dump");
    std::fs::write(
        d.join("p.bas"),
        "$CONSOLE:ONLY\nDIM SHARED total AS LONG\nPRINT total\n",
    )
    .unwrap();
    let o = qb64rust(&d, &["--dump", "debug-info", "p.bas"]);
    assert_eq!(o.status.code(), Some(0), "{}", stdout(&o));
    let json: serde_json::Value = serde_json::from_str(&stdout(&o)).expect("JSON");
    assert_eq!(json["version"], 1);
    assert_eq!(json["files"][0]["path"], "p.bas");
    assert_eq!(json["variables"][0]["c_name"], "__LONG_TOTAL");
    assert!(!d.join(default_exe("p")).exists(), "nothing is built");
    std::fs::write(d.join("bad.bas"), "PRINT 1 +\n").unwrap();
    let o = qb64rust(&d, &["--dump", "debug-info", "bad.bas"]);
    assert_eq!(o.status.code(), Some(1));
}

/// Every tree is printed, headed by its number and file name (design D9 of `m2-parser-breadth`).
#[test]
fn tree_dump() {
    let d = scratch("tree");
    std::fs::write(d.join("p.bas"), "$CONSOLE:ONLY\nPRINT 1\n").unwrap();
    let o = qb64rust(&d, &["--dump", "tree", "p.bas"]);
    assert_eq!(o.status.code(), Some(0));
    let out = stdout(&o);
    assert!(out.starts_with("tree 0: p.bas\nSourceFile 0..22\n"), "{out}");
}

/// A QB64pe folder named by the variable that is not one fails the build, naming the option and the variable, before
/// the toolchain is looked for (design D5 of `m6-toolchain`); the stale executable is gone.
#[test]
fn a_named_folder_that_is_not_qb64pe() {
    let d = scratch("noclone");
    std::fs::write(d.join("p.bas"), SLICE_PROGRAM).unwrap();
    write_stale(&d, "p");
    let o = run(
        compiler()
            .current_dir(&d)
            .env("QB64RUST_QB64PE_ROOT", d.join("no-such-clone"))
            .args(["-q", "p.bas"]),
        None,
        COMPILER_LIMIT,
        "compiler",
    );
    assert_eq!(o.status.code(), Some(1));
    let out = stdout(&o);
    assert!(
        out.contains("--qb64pe-root") && out.contains("QB64RUST_QB64PE_ROOT"),
        "{out}"
    );
    assert!(!d.join(default_exe("p")).exists());
}

/// A build without the copy of libqb fails naming its option and variable; `-z` needs no copy (spec `compiler/cli`,
/// scenario "No copy of libqb found"). The clone and the toolchain are stand-in folders: this test builds nothing.
#[test]
fn no_libqb_copy_found() {
    let d = scratch("nolibqb");
    std::fs::write(d.join("p.bas"), SLICE_PROGRAM).unwrap();
    std::fs::create_dir_all(d.join("clone/internal/c")).unwrap();
    std::fs::write(d.join("clone/internal/c/qbx.cpp"), "").unwrap();
    fake_toolchain(&d.join("tools"));
    std::fs::create_dir_all(d.join("empty")).unwrap();
    let compile = |extra: &[&str]| {
        let mut cmd = compiler();
        cmd.current_dir(&d)
            .args([
                "-q",
                "--qb64pe-root",
                "clone",
                "--toolchain-root",
                "tools",
                "--libqb-root",
                "empty",
            ])
            .args(extra)
            .arg("p.bas");
        run(&mut cmd, None, COMPILER_LIMIT, "compiler")
    };
    let o = compile(&[]);
    assert_eq!(o.status.code(), Some(1));
    let out = stdout(&o);
    assert!(
        out.contains("--libqb-root") && out.contains("QB64RUST_LIBQB_ROOT"),
        "{out}"
    );
    assert_eq!(compile(&["-z"]).status.code(), Some(0));
}

/// `--version` prints the release's version (spec `compiler/cli`, scenario "Version").
#[test]
fn version() {
    let d = scratch("version");
    let o = qb64rust(&d, &["--version"]);
    assert_eq!(o.status.code(), Some(0));
    assert_eq!(stdout(&o), format!("qb64rust {}\n", env!("CARGO_PKG_VERSION")));
}

/// `--help` and `-h` print the usage, which names `toolchain install` (spec `compiler/cli`, scenario "Help") and
/// the option `--trace-values` ("Value-trace build").
#[test]
fn help() {
    let d = scratch("help");
    for word in ["--help", "-h"] {
        let o = qb64rust(&d, &[word]);
        assert_eq!(o.status.code(), Some(0), "{word}");
        let out = stdout(&o);
        assert!(
            out.starts_with("usage: qb64rust") && out.contains("toolchain install"),
            "{word}: {out}"
        );
        assert!(out.contains("[--trace-values]"), "{word}: {out}");
        assert!(out.contains("[--sanitize address]"), "{word}: {out}");
    }
}

/// `--sanitize` takes `address` alone (spec `compiler/cli`, "Sanitizer build", scenario "Another sanitizer").
#[test]
fn sanitize_takes_address_alone() {
    let d = scratch("sanitize-word");
    std::fs::write(d.join("p.bas"), "PRINT 1\n").unwrap();
    let o = qb64rust(&d, &["-x", "--sanitize", "thread", "p.bas"]);
    assert!(!o.status.success());
    let said = format!("{}{}", stdout(&o), stderr(&o));
    assert!(said.contains("--sanitize takes address, not `thread`"), "{said}");
}

/// A sanitizer build (spec `compiler/cli`, "Sanitizer build"): the program's own C++, here a library header's,
/// reads memory it freed. The build with `--sanitize address` stops there with AddressSanitizer's report, which
/// names the header's line; the build without it runs on. On Windows, where the toolchain brings the sanitizer's
/// runtime, which the program loads from the toolchain's `bin`.
#[test]
#[cfg(windows)]
#[ignore = "needs the QB64pe reference clone"]
fn sanitizer_build_reports_freed_memory() {
    let d = scratch("sanitize");
    std::fs::write(
        d.join("freed.h"),
        "#include <stdlib.h>\nstatic int32 read_freed() {\n    int32 *volatile p = (int32 *)malloc(16);\n    \
         p[1] = 7;\n    free(p);\n    return p[1];\n}\n",
    )
    .unwrap();
    std::fs::write(
        d.join("p.bas"),
        "$CONSOLE:ONLY\nDECLARE LIBRARY \"freed\"\n    FUNCTION read_freed& ()\nEND DECLARE\n\
         PRINT \"before\"\nPRINT read_freed&\nPRINT \"after\"\nSYSTEM\n",
    )
    .unwrap();
    let build = |exe: &Path, extra: &[&str]| {
        let mut line = vec!["-q", "-x"];
        line.extend(extra);
        line.extend(["p.bas", "-o", exe.to_str().unwrap()]);
        let o = qb64rust_build(&d, &line);
        assert!(o.status.success(), "{}", stdout(&o));
    };
    let plain = d.join("plain.exe");
    build(&plain, &[]);
    let r = run(unattended(&plain).current_dir(&d), None, PROGRAM_LIMIT, "program");
    assert_eq!(r.status.code(), Some(0), "{}", stderr(&r));
    assert!(stdout(&r).contains("after"), "{}", stdout(&r));

    let exe = d.join("p.exe");
    build(&exe, &["--sanitize", "address"]);
    let mut path = vec![support::toolchain("")];
    path.extend(std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()));
    let r = run(
        unattended(&exe)
            .current_dir(&d)
            .env("PATH", std::env::join_paths(path).unwrap())
            .env_remove("ASAN_OPTIONS"),
        None,
        PROGRAM_LIMIT,
        "program",
    );
    assert_ne!(r.status.code(), Some(0));
    assert!(
        stdout(&r).contains("before") && !stdout(&r).contains("after"),
        "{}",
        stdout(&r)
    );
    let report = stderr(&r);
    assert!(
        report.contains("AddressSanitizer: heap-use-after-free") && report.contains("freed.h:6"),
        "{report}"
    );
}

/// `--version` with another argument is a usage error (spec `compiler/cli`, scenario "With other arguments").
#[test]
#[expect(clippy::disallowed_methods, reason = "the compiler's own messages")]
fn version_with_other_arguments() {
    let d = scratch("version-args");
    let o = qb64rust(&d, &["--version", "p.bas"]);
    assert_eq!(o.status.code(), Some(1));
    let err = String::from_utf8_lossy(&o.stderr);
    assert!(
        err.contains("`--version` takes no other argument") && err.contains("usage: qb64rust"),
        "{err}"
    );
}

/// qb64pe's `-c` is taken as `-x`; its `-s` is an error that names `-f:` (spec `compiler/cli`, scenario "qb64pe's
/// -c and -s"). `-z` stops after the C++, so no toolchain is needed.
#[test]
fn qb64pe_c_and_s() {
    let d = scratch("c-and-s");
    std::fs::write(d.join("p.bas"), "PRINT 1\n").unwrap();
    let o = qb64rust(&d, &["-c", "-q", "-z", "p.bas"]);
    assert_eq!(o.status.code(), Some(0), "{}", stdout(&o));
    for word in ["-s", "-s:debuginfo=true"] {
        let o = qb64rust(&d, &[word, "p.bas"]);
        assert_eq!(o.status.code(), Some(1), "{word}");
        let out = stdout(&o);
        assert!(
            out.contains(&format!("`{word}` is not supported")) && out.contains("give a setting for this build"),
            "{word}: {out}"
        );
    }
}

/// `-e` forces `OPTION _EXPLICIT`, as `qb64pe -e` does (spec `compiler/cli`, scenario "qb64pe's -e"; measured with
/// `qb64pe.exe -e`, 2026-11-04): a variable not declared is QB64pe's error, in the program and in an included file
/// alike; a program that declares its variables, also with its own `OPTION _EXPLICIT`, compiles; `$IF _EXPLICIT_`
/// is true from the first round; and `-y` holds to it too.
#[test]
fn qb64pe_e() {
    let d = scratch("e");
    std::fs::write(d.join("undeclared.bas"), "x = 1\nPRINT x\n").unwrap();
    std::fs::write(d.join("inc.bi"), "z = 3\n").unwrap();
    std::fs::write(
        d.join("included.bas"),
        "DIM x AS INTEGER\n'$INCLUDE:'inc.bi'\nPRINT x\n",
    )
    .unwrap();
    std::fs::write(d.join("declared.bas"), "DIM x AS INTEGER\nx = 1\nPRINT x\n").unwrap();
    std::fs::write(
        d.join("own.bas"),
        "OPTION _EXPLICIT\nDIM x AS INTEGER\nx = 1\nPRINT x\n",
    )
    .unwrap();
    // The `$ELSE` branch is a syntax error, read only when `_EXPLICIT_` is 0.
    std::fs::write(
        d.join("flag.bas"),
        "$IF _EXPLICIT_ THEN\nPRINT 1\n$ELSE\nPRINT (\n$END IF\n",
    )
    .unwrap();
    for (file, at, var) in [
        ("undeclared.bas", "undeclared.bas:1:1", "x"),
        ("included.bas", "inc.bi:1:1", "z"),
    ] {
        let o = qb64rust(&d, &["-e", "-q", "-z", file]);
        assert_eq!(o.status.code(), Some(1), "{file}");
        let out = stdout(&o);
        assert!(
            out.contains(&format!("{at}: error: variable `{var}` (SINGLE) is not declared")),
            "{file}: {out}"
        );
        assert!(
            out.contains(&format!("QB64pe: Variable '{var}' (SINGLE) not defined")),
            "{file}: {out}"
        );
        // Without `-e` it compiles.
        let o = qb64rust(&d, &["-q", "-z", file]);
        assert_eq!(o.status.code(), Some(0), "{file}: {}", stdout(&o));
    }
    for file in ["declared.bas", "own.bas", "flag.bas"] {
        let o = qb64rust(&d, &["-e", "-q", "-z", file]);
        assert_eq!(o.status.code(), Some(0), "{file}: {}", stdout(&o));
    }
    let o = qb64rust(&d, &["-q", "-z", "flag.bas"]);
    assert_eq!(o.status.code(), Some(1), "flag.bas without -e: {}", stdout(&o));
    // `qb64pe -y -e` writes nothing for it; `-y` here prints the error and writes the file, as for any error of a
    // later stage (D-064, OpenSpec change `include-file-program`).
    let o = qb64rust(&d, &["-y", "-e", "undeclared.bas", "-o", "laid_out.bas"]);
    assert_eq!(o.status.code(), Some(0), "{}", stdout(&o));
    assert!(stdout(&o).contains("is not declared"), "{}", stdout(&o));
    assert!(d.join("laid_out.bas").exists());
}

/// `-p` removes the copy's build folder, with its two folders of objects, and the objects an earlier version wrote
/// under `internal/c`, then goes on with the rest of the command line; alone it does only that (spec `compiler/cli`,
/// scenario "qb64pe's -p"). A scratch copy stands for the copy.
#[test]
fn qb64pe_p() {
    let d = scratch("p");
    let libqb = d.join("libqb");
    let c = libqb.join("internal").join("c");
    std::fs::create_dir_all(&c).unwrap();
    let object = c.join("libqb_make_000.o");
    // `qbx.cpp` is what makes a folder a copy of libqb.
    let source = c.join("qbx.cpp");
    let stamp = libqb.join("objects.stamp");
    let build = libqb.join("build");
    let root = libqb.to_str().unwrap();
    std::fs::write(&object, b"x").unwrap();
    std::fs::write(&source, b"x").unwrap();
    std::fs::write(&stamp, b"x").unwrap();
    for key in ["windows-0123", "wasm-4567"] {
        let src = build.join(key).join("internal").join("c").join("libqb").join("src");
        std::fs::create_dir_all(&src).unwrap();
        std::fs::write(src.join("qbs.o"), b"x").unwrap();
        std::fs::write(build.join(key).join("objects.stamp"), b"x").unwrap();
    }
    let o = qb64rust(&d, &["-p", "--libqb-root", root]);
    assert_eq!(o.status.code(), Some(0), "{}", stdout(&o));
    assert!(stdout(&o).contains("removed the built libqb objects"), "{}", stdout(&o));
    assert!(!object.exists() && !stamp.exists() && !build.exists() && source.exists());
    // With a file: the purge, then the compile; `-q` prints nothing of the purge.
    std::fs::write(&object, b"x").unwrap();
    std::fs::write(d.join("p.bas"), "PRINT 1\n").unwrap();
    let o = qb64rust(&d, &["-p", "-q", "--libqb-root", root, "-z", "p.bas"]);
    assert_eq!(o.status.code(), Some(0), "{}", stdout(&o));
    assert!(!stdout(&o).contains("removed"), "{}", stdout(&o));
    assert!(!object.exists() && source.exists());
    // A QB64pe folder, such as the reference clone, is refused and keeps its objects.
    std::fs::write(&object, b"x").unwrap();
    std::fs::create_dir_all(libqb.join("source")).unwrap();
    std::fs::write(libqb.join("source").join("qb64pe.bas"), b"x").unwrap();
    let o = qb64rust(&d, &["-p", "--libqb-root", root]);
    assert_eq!(o.status.code(), Some(1), "{}", stdout(&o));
    assert!(stdout(&o).contains("is a QB64pe folder"), "{}", stdout(&o));
    assert!(object.exists());
}

/// `--list-fixes` prints one line per fix (spec `compiler/fixes`, "The list"); with another argument it is a usage
/// error (spec `compiler/cli`, "List with another argument").
#[test]
#[expect(clippy::disallowed_methods, reason = "the compiler's own messages")]
fn fixes_list() {
    let d = scratch("fixes-list");
    let o = qb64rust(&d, &["--list-fixes"]);
    assert_eq!(o.status.code(), Some(0));
    let out = stdout(&o);
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.len(), 9, "{out}");
    assert!(lines[0].starts_with("resume-after-block "), "{out}");
    assert!(lines[7].starts_with("bit-number-check "), "{out}");
    assert!(lines[8].starts_with("quickbasic-argument-errors "), "{out}");
    assert!(lines.iter().all(|l| l.split_once("  ").is_some()), "{out}");
    let o = qb64rust(&d, &["--list-fixes", "p.bas"]);
    assert_eq!(o.status.code(), Some(1));
    let err = String::from_utf8_lossy(&o.stderr);
    assert!(err.contains("usage: qb64rust"), "{err}");
}

/// `--list-extensions` prints one line per feature, naming its underscore spelling, then one per group (spec
/// `compiler/extensions`, "The list"); with another argument it is a usage error.
#[test]
#[expect(clippy::disallowed_methods, reason = "the compiler's own messages")]
fn extensions_list() {
    let d = scratch("extensions-list");
    let o = qb64rust(&d, &["--list-extensions"]);
    assert_eq!(o.status.code(), Some(0));
    let out = stdout(&o);
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.len(), 12, "{out}");
    assert!(lines[0].starts_with("ENUM ") && lines[0].contains("_ENUM"), "{out}");
    assert!(
        lines[1].starts_with("MODULES ") && lines[1].contains("_MODULES"),
        "{out}"
    );
    // A feature that reserves no word has no underscore spelling.
    assert!(
        lines[2].starts_with("COLLECTIONS ") && !lines[2].contains("_COLLECTIONS"),
        "{out}"
    );
    assert!(
        lines[3].starts_with("CALLPARENS ") && !lines[3].contains("_CALLPARENS"),
        "{out}"
    );
    assert!(
        lines[4].starts_with("DIMINIT ") && !lines[4].contains("_DIMINIT"),
        "{out}"
    );
    assert!(
        lines[5].starts_with("OPASSIGN ") && !lines[5].contains("_OPASSIGN"),
        "{out}"
    );
    assert!(
        lines[6].starts_with("INTERPOLATION ") && !lines[6].contains("_INTERPOLATION"),
        "{out}"
    );
    assert!(
        lines[7].starts_with("RETURNVALUE ") && !lines[7].contains("_RETURNVALUE"),
        "{out}"
    );
    assert!(
        lines[8].starts_with("PARAMS ") && !lines[8].contains("_PARAMS"),
        "{out}"
    );
    assert!(
        lines[9].starts_with("REFTYPES ") && lines[9].contains("_REFTYPES"),
        "{out}"
    );
    assert!(
        lines[10].starts_with("TRYCATCH ") && lines[10].contains("_TRYCATCH"),
        "{out}"
    );
    assert!(
        lines[11].starts_with("QB64RUST ")
            && lines[11].ends_with(
                "ENUM, MODULES, COLLECTIONS, CALLPARENS, DIMINIT, OPASSIGN, INTERPOLATION, RETURNVALUE, PARAMS, \
                 REFTYPES, TRYCATCH"
            ),
        "{out}"
    );
    let o = qb64rust(&d, &["--list-extensions", "p.bas"]);
    assert_eq!(o.status.code(), Some(1));
    let err = String::from_utf8_lossy(&o.stderr);
    assert!(err.contains("usage: qb64rust"), "{err}");
    let o = qb64rust(&d, &["--help"]);
    assert!(stdout(&o).contains("--list-extensions"));
}

/// `--old-wording-keys` gives the old-wording table's script each message's key and forms, and
/// `--old-wording-words` its word list (spec `compiler/cli`, "Old-wording table tooling").
#[test]
fn old_wording_tooling() {
    let d = scratch("old-wording-tooling");
    let message = b"variable `count` (LONG) is not declared (`OPTION _EXPLICIT`)\n";
    let o = run(
        compiler().current_dir(&d).arg("--old-wording-keys"),
        Some(message),
        COMPILER_LIMIT,
        "compiler",
    );
    assert_eq!(o.status.code(), Some(0));
    let got: serde_json::Value = serde_json::from_str(stdout(&o).trim()).unwrap();
    assert_eq!(got["key"], "variable `{}` (LONG) is not declared (`OPTION _EXPLICIT`)");
    assert_eq!(got["values"][0][0], serde_json::json!(["=", "count"]));
    assert_eq!(got["values"][0][1], serde_json::json!(["U", "COUNT"]));
    // One JSON line per message, in order. A CR before the LF (input piped from PowerShell) is not part of the
    // key: a key ending in CR would match no row of the table. A message with no placeholder has no values.
    let o = run(
        compiler().current_dir(&d).arg("--old-wording-keys"),
        Some(b"`SELECT` needs `x`\r\nno placeholder here\r\n"),
        COMPILER_LIMIT,
        "compiler",
    );
    assert_eq!(o.status.code(), Some(0));
    let lines: Vec<serde_json::Value> = stdout(&o).lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert_eq!(lines[0]["key"], "`SELECT` needs `{}`");
    assert_eq!(lines[0]["values"][0][0], serde_json::json!(["=", "x"]));
    assert_eq!(lines[1]["key"], "no placeholder here");
    assert_eq!(lines[1]["values"], serde_json::json!([]));
    let o = qb64rust(&d, &["--old-wording-words"]);
    assert_eq!(o.status.code(), Some(0));
    let words = stdout(&o);
    let words: Vec<&str> = words.split_whitespace().collect();
    assert!(words.contains(&"LBOUND") && words.contains(&"SELECT"), "{words:?}");
    assert!(words.is_sorted());
    let o = qb64rust(&d, &["--old-wording-keys", "p.bas"]);
    assert_eq!(o.status.code(), Some(1));
}

/// The `Settings:` line of `--dump ir` for `p.bas` in `d` with the arguments `args` before it.
fn dumped_settings(d: &Path, args: &[&str]) -> String {
    let mut all = args.to_vec();
    all.extend(["--dump", "ir", "p.bas"]);
    let o = qb64rust(d, &all);
    let out = stdout(&o);
    assert_eq!(o.status.code(), Some(0), "{out}");
    out.lines().next().unwrap_or("").to_string()
}

/// The fixes set by `qb64rust.toml` and the command line (spec `compiler/fixes`, "Master switch with an override",
/// "Off overrides the file", "One fix on", "No file"), as the IR dump names them; `-w` names the file used.
#[test]
fn fixes_from_the_file_and_the_command_line() {
    let d = scratch("fixes-set");
    std::fs::write(d.join("p.bas"), "$CONSOLE:ONLY\nPRINT 1\n").unwrap();
    assert_eq!(dumped_settings(&d, &[]), "Settings: console, no window", "no file");
    std::fs::write(
        d.join("qb64rust.toml"),
        "[fixes]\nall = true\nresume-after-block = false\n",
    )
    .unwrap();
    let most = dumped_settings(&d, &[]);
    assert!(
        most.contains("fixes dim-empty-error static-local-dynamic") && !most.contains("resume-after-block"),
        "{most}"
    );
    assert_eq!(
        dumped_settings(&d, &["--fixes", "off"]),
        "Settings: console, no window",
        "off overrides the file"
    );
    assert_eq!(
        dumped_settings(&d, &["--fixes", "off", "--fix", "whole-array-value=on"]),
        "Settings: console, no window, fixes whole-array-value",
        "one fix on"
    );
    assert!(
        dumped_settings(&d, &["--fix", "resume-after-block=on"]).contains("fixes resume-after-block dim-empty-error"),
        "--fix over the file"
    );
    let o = qb64rust(&d, &["-w", "--dump", "ir", "p.bas"]);
    let out = stdout(&o);
    assert!(out.contains("settings from ") && out.contains("qb64rust.toml"), "{out}");
}

/// A bad settings file fails the compile with its name, line and the known fixes, and exit status 1 (spec
/// `compiler/fixes`, "A misspelt name"). The file is read with `--fixes` too, and only `--no-settings` leaves it
/// unread ("A bad file with --fixes", "No settings file wanted"; OpenSpec change `project-settings`); a bad option
/// value is an error too.
#[test]
fn fixes_errors() {
    let d = scratch("fixes-bad");
    std::fs::write(d.join("p.bas"), "$CONSOLE:ONLY\nPRINT 1\n").unwrap();
    std::fs::write(d.join("qb64rust.toml"), "[fixes]\nresume-after-blok = true\n").unwrap();
    for args in [
        &["--dump", "ir", "p.bas"][..],
        &["-z", "p.bas"],
        &["p.bas"],
        &["-y", "p.bas", "-o", "out.bas"],
    ] {
        let o = qb64rust(&d, args);
        let out = stdout(&o);
        assert_eq!(o.status.code(), Some(1), "{args:?}: {out}");
        assert!(
            out.contains("qb64rust.toml:2: unknown fix `resume-after-blok`") && out.contains("resume-after-block"),
            "{args:?}: {out}"
        );
    }
    assert!(!d.join(default_exe("p")).exists() && !d.join("out.bas").exists());
    let o = qb64rust(&d, &["--fixes", "off", "--dump", "ir", "p.bas"]);
    let out = stdout(&o);
    assert_eq!(o.status.code(), Some(1), "read with --fixes: {out}");
    assert!(out.contains("qb64rust.toml:2: unknown fix"), "{out}");
    assert_eq!(
        dumped_settings(&d, &["--no-settings"]),
        "Settings: console, no window",
        "not read with --no-settings"
    );
    let all = dumped_settings(&d, &["--no-settings", "--fixes", "on"]);
    assert!(
        all.contains("fixes resume-after-block ")
            && all.ends_with(" checking-on-service bit-number-check quickbasic-argument-errors"),
        "{all}"
    );
    std::fs::write(d.join("qb64rust.toml"), "[fixes\n").unwrap();
    assert_eq!(
        dumped_settings(&d, &["--no-settings"]),
        "Settings: console, no window",
        "not valid TOML, not read"
    );
    for bad in [
        &["--fixes", "maybe"][..],
        &["--fix", "nonsense=on"],
        &["--fix", "dim-empty-error"],
    ] {
        let mut args = bad.to_vec();
        args.push("p.bas");
        let o = qb64rust(&d, &args);
        assert_eq!(o.status.code(), Some(1), "{bad:?}");
        assert!(stdout(&o).contains("usage: qb64rust"), "{bad:?}");
    }
}

/// A program checked with `--dump typed` and the fix `fix` off, then on: off it compiles, on it fails with exit
/// status 1 and one error at `at` (line:column) that holds `words` and is not marked "not supported yet".
fn fix_makes_an_error(name: &str, program: &str, fix: &str, at: &str, words: &str) {
    let d = scratch(name);
    std::fs::write(d.join("p.bas"), program).unwrap();
    let o = qb64rust(&d, &["--fix", &format!("{fix}=off"), "--dump", "typed", "p.bas"]);
    assert_eq!(o.status.code(), Some(0), "{fix} off: {}", stdout(&o));
    let o = qb64rust(&d, &["--fix", &format!("{fix}=on"), "--dump", "typed", "p.bas"]);
    let out = stdout(&o);
    assert_eq!(o.status.code(), Some(1), "{fix} on: {out}");
    assert!(
        out.contains(&format!("p.bas:{at}: error: ")) && out.contains(words),
        "{fix} on: {out}"
    );
    assert!(
        out.contains("\n1 error") && !out.contains("not supported yet"),
        "{fix} on: {out}"
    );
}

/// The fix `whole-array-value` (spec `language/arrays-and-types`, "Fix whole-array-value"; spec `compiler/cli`, "A
/// dump with a fix"): `PRINT a()` and `PRINT a() + 1` are errors at `a()`; `READ a()` and `LEN(a())` compile.
#[test]
fn fix_whole_array_value() {
    let head = "$CONSOLE:ONLY\nDIM a(3) AS LONG\nDATA 5\nREAD a()\nPRINT LEN(a())\n";
    for (i, line) in ["PRINT a()", "PRINT a() + 1"].iter().enumerate() {
        let program = format!("{head}{line}\nSYSTEM\n");
        let name = format!("fix-whole-{i}");
        fix_makes_an_error(
            &name,
            &program,
            "whole-array-value",
            "6:7",
            "a whole array is not a value",
        );
    }
}

/// The fix `resume-in-procedure` (spec `language/error-handling`, "Fix resume-in-procedure"): `RESUME NEXT` in a SUB
/// is an error at it.
#[test]
fn fix_resume_in_procedure() {
    let program =
        "$CONSOLE:ONLY\nON ERROR GOTO h\nERROR 5\nSYSTEM\nh:\ns\nRESUME NEXT\nSUB s\n    RESUME NEXT\nEND SUB\n";
    fix_makes_an_error(
        "fix-resume",
        program,
        "resume-in-procedure",
        "9:5",
        "an error handler of the main module",
    );
}

/// The fix `run-in-procedure` (spec `language/control-flow`, "Fix run-in-procedure"): `RUN` in a SUB is an error at
/// it, with the hint.
#[test]
fn fix_run_in_procedure() {
    let program = "$CONSOLE:ONLY\ns\nSYSTEM\nSUB s\n    RUN\nEND SUB\n";
    fix_makes_an_error("fix-run", program, "run-in-procedure", "5:5", "set a flag there");
}

/// A machine without a QB64pe folder and without an installed toolchain, for `cmd`: `QB64RUST_QB64PE_ROOT` empty
/// (no QB64pe folder, not even the default clone), `QB64RUST_TOOLCHAIN_HOME` the empty folder `home`, no
/// `QB64RUST_TOOLCHAIN_ROOT` (design D5, D7 of `m6-toolchain`).
fn without_qb64pe<'a>(cmd: &'a mut Command, home: &Path) -> &'a mut Command {
    std::fs::create_dir_all(home).unwrap();
    cmd.env("QB64RUST_QB64PE_ROOT", "")
        .env("QB64RUST_TOOLCHAIN_HOME", home)
        .env_remove("QB64RUST_TOOLCHAIN_ROOT")
}

/// Spec `compiler/toolchain`, "No toolchain found": a build on a fresh machine fails with exit status 1 and the
/// message naming `qb64rust toolchain install`, the size and source of the download, `--toolchain-root` and the
/// variable; no network is reached (nothing is downloaded but by `toolchain install`), and the stale executable is
/// gone. Scenario "Checking needs no toolchain": `-z` works there.
#[test]
#[cfg(windows)]
fn no_toolchain_found() {
    let d = scratch("notoolchain");
    std::fs::write(d.join("p.bas"), SLICE_PROGRAM).unwrap();
    write_stale(&d, "p");
    let compile = |extra: &[&str]| {
        let mut cmd = compiler();
        without_qb64pe(&mut cmd, &d.join("home"))
            .current_dir(&d)
            .arg("-q")
            .args(extra)
            .arg("p.bas");
        run(&mut cmd, None, COMPILER_LIMIT, "compiler")
    };
    let o = compile(&[]);
    assert_eq!(o.status.code(), Some(1));
    let out = stdout(&o);
    for word in [
        "qb64rust toolchain install",
        "190 MB",
        "github.com/mstorsjo/llvm-mingw",
        "--toolchain-root",
        "QB64RUST_TOOLCHAIN_ROOT",
    ] {
        assert!(out.contains(word), "{word}: {out}");
    }
    assert!(!d.join(default_exe("p")).exists());
    assert_eq!(
        std::fs::read_dir(d.join("home")).unwrap().count(),
        0,
        "nothing installed"
    );
    assert_eq!(compile(&["-z"]).status.code(), Some(0));
}

/// `qb64rust toolchain path` for each place of spec `compiler/toolchain`, "Toolchain lookup" (the default clone's is
/// the unit test's): the folder, then the source's word; with none, the message of "No toolchain found" and exit
/// status 1. Stand-in folders: nothing is built.
#[test]
#[cfg(windows)]
fn toolchain_path_names_each_source() {
    let d = scratch("toolchain-path");
    let home = d.join("home");
    let path = |extra: &[&str], vars: &[(&str, &Path)]| {
        let mut cmd = compiler();
        without_qb64pe(&mut cmd, &home)
            .current_dir(&d)
            .args(["toolchain", "path"])
            .args(extra);
        for (name, value) in vars {
            cmd.env(name, value);
        }
        run(&mut cmd, None, COMPILER_LIMIT, "compiler")
    };
    let o = path(&[], &[]);
    assert_eq!(o.status.code(), Some(1));
    assert!(stdout(&o).contains("qb64rust toolchain install"), "{}", stdout(&o));

    let installed = home.join(qb64rust_driver::toolchain::RELEASE);
    fake_toolchain(&installed);
    // Not installed until the marker is there.
    assert_eq!(path(&[], &[]).status.code(), Some(1));
    std::fs::write(installed.join(qb64rust_driver::toolchain::MARKER), "").unwrap();
    fake_toolchain(&d.join("opt"));
    fake_toolchain(&d.join("var"));
    std::fs::create_dir_all(d.join("q/internal/c")).unwrap();
    std::fs::write(d.join("q/internal/c/qbx.cpp"), "").unwrap();
    fake_toolchain(&d.join("q/internal/c/c_compiler"));
    let var = d.join("var");
    let q = d.join("q");
    for (extra, vars, folder, word) in [
        (&[][..], &[][..], installed.clone(), "installed:"),
        (
            &["--qb64pe-root", "q"][..],
            &[][..],
            q.join("internal/c/c_compiler"),
            "qb64pe:",
        ),
        (
            &[][..],
            &[("QB64RUST_QB64PE_ROOT", q.as_path())][..],
            q.join("internal/c/c_compiler"),
            "qb64pe:",
        ),
        (
            &["--qb64pe-root", "q"][..],
            &[("QB64RUST_TOOLCHAIN_ROOT", var.as_path())][..],
            var.clone(),
            "variable:",
        ),
        (
            &["--toolchain-root", "opt"][..],
            &[("QB64RUST_TOOLCHAIN_ROOT", var.as_path())][..],
            d.join("opt"),
            "option:",
        ),
    ] {
        let o = path(extra, vars);
        assert_eq!(o.status.code(), Some(0), "{extra:?}: {}", stdout(&o));
        let out = stdout(&o);
        let lines: Vec<&str> = out.lines().collect();
        assert_eq!(lines.len(), 2, "{out}");
        assert_eq!(
            std::fs::canonicalize(lines[0]).unwrap(),
            std::fs::canonicalize(&folder).unwrap(),
            "{extra:?}"
        );
        assert!(lines[1].starts_with(word), "{extra:?}: {out}");
    }
    // A QB64pe folder given that is not one fails as a build fails, even with the toolchain installed.
    let opt = d.join("opt");
    for (extra, vars) in [
        (&["--qb64pe-root", "opt"][..], &[][..]),
        (&[][..], &[("QB64RUST_QB64PE_ROOT", opt.as_path())][..]),
    ] {
        let o = path(extra, vars);
        assert_eq!(o.status.code(), Some(1), "{extra:?}: {}", stdout(&o));
        assert!(stdout(&o).contains("is not a QB64pe folder"), "{}", stdout(&o));
    }
}

/// The text of `/etc/os-release` of this machine names Debian or Ubuntu.
#[cfg(target_os = "linux")]
fn on_debian() -> bool {
    qb64rust_driver::toolchain::install_command(qb64rust_driver::toolchain::os_release().as_deref())
        .is_some_and(|l| l.starts_with("sudo apt-get"))
}

/// Spec `compiler/toolchain`, "No g++ on Ubuntu" and "Install on Linux": with nothing on `PATH`, a build fails with
/// exit status 1 naming `g++` and the install line, and so does `toolchain install`, which downloads nothing; `-z`
/// still works (design D1 of `m7-linux`). Linux only: on macOS the toolchain is `xcrun`'s, whatever `PATH` holds, and
/// a Mac without it cannot be made in a test (its unit tests are `macos_no_toolchain` in `toolchain.rs`).
#[test]
#[cfg(target_os = "linux")]
fn linux_no_toolchain_found() {
    let d = scratch("linux-notoolchain");
    std::fs::write(d.join("p.bas"), SLICE_PROGRAM).unwrap();
    let run_with = |args: &[&str]| {
        let mut cmd = compiler();
        cmd.current_dir(&d)
            .env("PATH", d.join("nothing"))
            .env_remove("QB64RUST_TOOLCHAIN_ROOT")
            .args(args);
        run(&mut cmd, None, COMPILER_LIMIT, "compiler")
    };
    for args in [&["-q", "p.bas"][..], &["toolchain", "install"], &["toolchain", "path"]] {
        let o = run_with(args);
        assert_eq!(o.status.code(), Some(1), "{args:?}");
        let out = stdout(&o);
        assert!(out.contains("g++") && out.contains("not on PATH"), "{args:?}: {out}");
        assert!(!out.contains("llvm-mingw"), "{args:?}: {out}");
        if on_debian() {
            assert!(
                out.contains("`sudo apt-get install build-essential "),
                "{args:?}: {out}"
            );
        }
    }
    assert!(!d.join("build/p").exists());
    assert_eq!(run_with(&["-z", "p.bas"]).status.code(), Some(0));
}

/// Spec `compiler/toolchain`, "System on Linux": `toolchain path` prints the folder of the `g++` on `PATH`, then
/// `system`; `toolchain install` says the system toolchain is used. Needs `g++`, `make` and `objcopy` on `PATH`. On
/// macOS ("The system toolchain on macOS", "Tools present") the folder is that of the `clang++` `xcrun` names.
#[test]
#[cfg(unix)]
fn linux_toolchain_path_is_the_system() {
    let d = scratch("linux-toolchain-path");
    let o = qb64rust(&d, &["toolchain", "path"]);
    assert_eq!(o.status.code(), Some(0), "{}", stdout(&o));
    let out = stdout(&o);
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.len(), 2, "{out}");
    let cxx = if cfg!(target_os = "macos") { "clang++" } else { "g++" };
    assert!(Path::new(lines[0]).join(cxx).is_file(), "{out}");
    assert!(lines[1].starts_with("system:"), "{out}");
    // The headers of the packages are there when a build works, as on the machines that run these tests.
    let o = qb64rust(&d, &["toolchain", "install"]);
    assert_eq!(o.status.code(), Some(0), "{}", stdout(&o));
    assert!(stdout(&o).contains("the system toolchain is used"), "{}", stdout(&o));
}

/// The build folder `-z` writes for the program at `exe`, relative to `d`: `<exe>.qb64rust/temp`. `-z` prints it, so
/// where a build puts the program is seen without a build.
fn temp_of(d: &Path, exe: &str) -> PathBuf {
    d.join(format!("{exe}.qb64rust")).join("temp")
}

/// Spec `compiler/cli`, "The output folder" (design D2 of `build-output-folder`), seen through `-z`, which writes its
/// C++ beside where the program would go: the default, a settings file one folder up, another folder, `output =
/// "."`, `-o` winning, and `--no-settings`.
#[test]
fn the_output_folder() {
    let d = scratch("output-folder");
    let exe = |stem: &str| format!("{stem}{}", std::env::consts::EXE_SUFFIX);
    let z = |args: &[&str]| {
        let o = qb64rust(&d, args);
        assert!(o.status.success(), "{args:?}: {}", stdout(&o));
        PathBuf::from(stdout(&o).trim())
    };
    std::fs::write(d.join("game.bas"), SLICE_PROGRAM).unwrap();
    let temp = z(&["-z", "game.bas"]);
    assert!(
        temp.is_dir() && temp_of(&d, &default_exe("game")).is_dir(),
        "the default: {}",
        temp.display()
    );
    assert!(!d.join("build").exists(), "no build folder");

    std::fs::create_dir_all(d.join("proj/src")).unwrap();
    std::fs::write(d.join("proj/src/game.bas"), SLICE_PROGRAM).unwrap();
    std::fs::write(d.join("proj/qb64rust.toml"), "[lints]\nall = true\n").unwrap();
    z(&["-z", "proj/src/game.bas"]);
    assert!(
        temp_of(&d, &format!("proj/src/{}", exe("game"))).is_dir(),
        "a settings file one folder up, without [build]"
    );
    std::fs::write(d.join("proj/GAME.CFG"), "1\n").unwrap();
    std::fs::write(d.join("proj/qb64rust.toml"), "[build]\ncopy = [\"GAME.CFG\"]\n").unwrap();
    z(&["-z", "proj/src/game.bas"]);
    assert!(
        temp_of(&d, &format!("proj/build/{}", exe("game"))).is_dir(),
        "a copy list one folder up"
    );
    std::fs::write(d.join("proj/qb64rust.toml"), "[build]\noutput = \"out\"\n").unwrap();
    z(&["-z", "proj/src/game.bas"]);
    assert!(
        temp_of(&d, &format!("proj/out/{}", exe("game"))).is_dir(),
        "another folder"
    );
    z(&["-z", "--no-settings", "proj/src/game.bas"]);
    assert!(!d.join("proj/src/build").exists(), "--no-settings");

    std::fs::create_dir_all(d.join("dot")).unwrap();
    std::fs::write(d.join("dot/game.bas"), SLICE_PROGRAM).unwrap();
    std::fs::write(d.join("dot/qb64rust.toml"), "[build]\noutput = \".\"\n").unwrap();
    z(&["-z", "dot/game.bas"]);
    assert!(
        temp_of(&d, &format!("dot/{}", exe("game"))).is_dir(),
        "next to the settings file"
    );
    assert!(!d.join("dot/build").exists());

    std::fs::create_dir_all(d.join("named")).unwrap();
    std::fs::write(d.join("named/game.bas"), SLICE_PROGRAM).unwrap();
    z(&["-z", "named/game.bas", "-o", "named/other/g.exe"]);
    assert!(temp_of(&d, "named/other/g.exe").is_dir(), "-o wins");
    assert!(!d.join("named/build").exists(), "no build folder with -o");
}

/// Spec `compiler/cli`, "The output folder", scenario "A folder of the program's name": on Linux the program of
/// `maps.bas` is `maps`, which may be a data folder. The build stops before the compile with a message that names
/// the folder, and the folder is untouched. On Windows the same holds for a folder named `maps.exe`.
#[test]
fn a_folder_of_the_programs_name() {
    let d = scratch("program-name-folder");
    std::fs::write(d.join("maps.bas"), SLICE_PROGRAM).unwrap();
    let folder = d.join(default_exe("maps"));
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("one.map"), "map\n").unwrap();
    let o = qb64rust(&d, &["-q", "-x", "maps.bas"]);
    assert_eq!(o.status.code(), Some(1), "{}", stdout(&o));
    let want = format!(
        "{} is a folder, so the program cannot be written there",
        folder.display()
    );
    assert!(stdout(&o).contains(&want), "{}", stdout(&o));
    assert!(stdout(&o).contains("`output` in the `[build]` table"), "{}", stdout(&o));
    assert_eq!(std::fs::read(folder.join("one.map")).unwrap(), b"map\n");
}

/// The plain lines of a settings file `init` wrote: its settings without their comments, and the tables they are in.
fn plain_settings(path: &Path) -> Vec<String> {
    text(&std::fs::read(path).unwrap())
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| l.split("  #").next().unwrap().to_string())
        .collect()
}

/// Spec `compiler/project-init`, "Init subcommand" (both scenarios), "Init never overwrites" (both), "Not a
/// terminal", "A build folder with data", "A bad value", and the line of `--plan`.
#[test]
fn init_subcommand() {
    let d = scratch("init");
    let game = d.join("game");
    std::fs::create_dir_all(game.join("maps")).unwrap();
    std::fs::write(game.join("game.bas"), SLICE_PROGRAM).unwrap();
    std::fs::write(game.join("GAME.CFG"), "1\n").unwrap();

    // `--plan` writes nothing.
    let o = qb64rust(&game, &["init", "--plan"]);
    assert!(o.status.success(), "{}", stdout(&o));
    let plan: serde_json::Value = serde_json::from_str(stdout(&o).trim()).expect("JSON");
    assert_eq!(plan["programs"], serde_json::json!(["game.bas"]));
    assert_eq!(plan["data_files"], serde_json::json!(["GAME.CFG", "maps"]));
    assert_eq!(
        (plan["settings"].clone(), plan["new_project"].clone()),
        (serde_json::Value::Null, false.into())
    );
    assert!(!game.join("qb64rust.toml").exists());

    // Not a terminal, without `--yes`: nothing is asked or read, and the defaults are written.
    let o = run(
        compiler().current_dir(&game).args(["init"]),
        Some(b"2\nnone\n"),
        COMPILER_LIMIT,
        "compiler",
    );
    assert!(o.status.success(), "{}", stdout(&o));
    let toml = game.join("qb64rust.toml");
    // The path `init` prints is under the folder it runs in. On macOS the temporary folder is under `/var`, a link
    // to `/private/var`, and the process's current folder is the resolved one.
    let shown = if cfg!(target_os = "macos") {
        std::fs::canonicalize(&game).unwrap().join("qb64rust.toml")
    } else {
        toml.clone()
    };
    assert!(
        stdout(&o).contains(&format!("wrote {}", shown.display())),
        "{}",
        stdout(&o)
    );
    assert!(!stdout(&o).contains('?'), "a question: {}", stdout(&o));
    assert_eq!(plain_settings(&toml), Vec::<String>::new());

    // A settings file is there: status 1, it is named, and it is unchanged.
    let before = std::fs::read(&toml).unwrap();
    let o = qb64rust(&game, &["init", "--yes", "--output", "build"]);
    assert_eq!(o.status.code(), Some(1), "{}", stdout(&o));
    assert!(
        stdout(&o).contains(&format!("{} is there already", shown.display())),
        "{}",
        stdout(&o)
    );
    assert_eq!(std::fs::read(&toml).unwrap(), before);
    assert_eq!(qb64rust(&game, &["init", "--plan"]).status.code(), Some(0));

    // One folder down, a build folder with data: the file above is named as no longer read there.
    let demo = game.join("demo");
    std::fs::create_dir_all(&demo).unwrap();
    std::fs::write(demo.join("demo.bas"), SLICE_PROGRAM).unwrap();
    std::fs::write(demo.join("DEMO.CFG"), "1\n").unwrap();
    let o = qb64rust(
        &game,
        &["init", "demo", "--yes", "--output", "build", "--keyword-case", "upper"],
    );
    assert!(o.status.success(), "{}", stdout(&o));
    assert!(
        stdout(&o).contains("is no longer read for this folder"),
        "{}",
        stdout(&o)
    );
    assert_eq!(
        plain_settings(&demo.join("qb64rust.toml")),
        [
            "[build]",
            "output = \"build\"",
            "copy = [\"DEMO.CFG\"]",
            "[format]",
            "keyword-case = \"upper\""
        ]
    );

    // A folder that is not there is made; an empty one is a new project.
    let o = qb64rust(&d, &["init", "fresh", "--yes"]);
    assert!(o.status.success(), "{}", stdout(&o));
    for file in ["main.bas", ".vscode/settings.json", "qb64rust.toml"] {
        assert!(d.join("fresh").join(file).is_file(), "{file}");
    }
    // `--vscode off`: a new project with no `.vscode` folder.
    let o = qb64rust(&d, &["init", "plain", "--yes", "--vscode", "off"]);
    assert!(o.status.success(), "{}", stdout(&o));
    assert!(d.join("plain/main.bas").is_file() && d.join("plain/qb64rust.toml").is_file());
    assert!(!d.join("plain/.vscode").exists());

    // A bad value writes nothing.
    let o = qb64rust(&d, &["init", "bad", "--yes", "--keyword-case", "title"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(
        stdout(&o).contains("--keyword-case is camel, upper or lower, not `title`"),
        "{}",
        stdout(&o)
    );
    assert!(!d.join("bad").exists());
    let o = qb64rust(&game, &["init", "demo2", "--yes", "--copy", "NONE.CFG"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(stdout(&o).contains("NONE.CFG"), "{}", stdout(&o));
    assert!(!game.join("demo2").exists());

    // Spec "The ignore file": in a work tree the line to add is printed, and `.gitignore` is not written.
    let repo = d.join("repo");
    std::fs::create_dir_all(repo.join(".git")).unwrap();
    std::fs::write(repo.join("game.bas"), SLICE_PROGRAM).unwrap();
    let o = qb64rust(&repo, &["init", "--yes", "--output", "build"]);
    assert!(o.status.success(), "{}", stdout(&o));
    assert!(
        stdout(&o).contains("add this line to .gitignore") && stdout(&o).ends_with(": /build/\n"),
        "{}",
        stdout(&o)
    );
    assert!(!repo.join(".gitignore").exists());
    let in_git = d.ancestors().any(|p| p.join(".git").exists());
    let o = qb64rust(&d, &["init", "plain", "--yes"]);
    assert_eq!(stdout(&o).contains(".gitignore"), in_git, "{}", stdout(&o));

    // `init.bas` is a program, as `lsp.bas` is.
    std::fs::write(d.join("init.bas"), SLICE_PROGRAM).unwrap();
    let o = qb64rust(&d, &["-z", "init.bas"]);
    assert!(o.status.success(), "{}", stdout(&o));
}

/// Spec `compiler/project-init`, "A build folder with data", built: the program of a folder set up with `init
/// --output build` is in `build`, beside the copy of its data file, which it reads however it is started.
#[test]
#[ignore = "builds a program"]
fn init_build_folder_runs_with_its_data() {
    let d = scratch("init-build");
    std::fs::write(
        d.join("game.bas"),
        "$CONSOLE:ONLY\nOPEN \"GAME.CFG\" FOR INPUT AS #1\nLINE INPUT #1, a$\nCLOSE #1\nPRINT a$\nSYSTEM\n",
    )
    .unwrap();
    std::fs::write(d.join("GAME.CFG"), "from the data file\n").unwrap();
    let o = qb64rust(&d, &["init", "--yes", "--output", "build"]);
    assert!(o.status.success(), "{}", stdout(&o));
    let o = qb64rust_build(&d, &["-q", "-x", "game.bas"]);
    assert!(o.status.success(), "{}", stdout(&o));
    let elsewhere = d.join("elsewhere");
    std::fs::create_dir_all(&elsewhere).unwrap();
    let r = run(
        unattended(&d.join(build_exe("game"))).current_dir(&elsewhere),
        None,
        PROGRAM_LIMIT,
        "program",
    );
    assert_eq!(stdout(&r).trim_end(), "from the data file", "{}", text(&r.stderr));
}

/// Spec `compiler/cli`, "Files copied into the output folder", scenario "A missing entry": status 1, the message
/// names the settings file, its line and the entry, an older program at the output path is gone, and nothing is
/// built. A settings file that cannot be used stops the build too, and then removes nothing: without the file the
/// output folder is not known (design D2 of `build-output-folder`).
#[test]
fn a_missing_copy_entry() {
    let d = scratch("copy-missing");
    std::fs::write(d.join("p.bas"), SLICE_PROGRAM).unwrap();
    std::fs::write(d.join("qb64rust.toml"), "[build]\ncopy = [\"maps\",\n  \"GAME.CFG\"]\n").unwrap();
    std::fs::create_dir_all(d.join("maps")).unwrap();
    let stale = d.join(build_exe("p"));
    std::fs::create_dir_all(stale.parent().unwrap()).unwrap();
    std::fs::write(&stale, b"stale").unwrap();
    let o = qb64rust(&d, &["-q", "-x", "p.bas"]);
    assert_eq!(o.status.code(), Some(1), "{}", stdout(&o));
    let out = stdout(&o);
    assert!(
        out.contains("qb64rust.toml:3: `copy` names \"GAME.CFG\", and there is no such file or folder"),
        "{out}"
    );
    assert!(!stale.exists(), "the older program is gone");
    assert!(!d.join("build/maps").exists(), "nothing copied");

    let stale = write_stale(&d, "p");
    std::fs::write(d.join("qb64rust.toml"), "[build]\nout = \"b\"\n").unwrap();
    let o = qb64rust(&d, &["-q", "-x", "p.bas"]);
    assert_eq!(o.status.code(), Some(1), "{}", stdout(&o));
    assert!(
        stdout(&o).contains("qb64rust.toml:2: unknown build setting `out`"),
        "{}",
        stdout(&o)
    );
    assert!(stale.exists(), "a bad settings file removes nothing");
}

/// Spec `compiler/cli`, "The paths of a program" and "The folder a program runs in": one line of JSON, the program
/// beside the source and run there, or in `build` and run there with a `copy` list; `build` for `--target wasm`;
/// `--no-settings` as a build takes it; nothing built or copied; a bad settings file is status 1 with its error
/// alone.
#[test]
fn print_paths() {
    let d = scratch("print-paths");
    std::fs::write(d.join("game.bas"), SLICE_PROGRAM).unwrap();
    std::fs::write(d.join("GAME.CFG"), "1\n").unwrap();
    let paths = |args: &[&str]| {
        let o = qb64rust(&d, args);
        assert!(o.status.success(), "{args:?}: {}", stdout(&o));
        let out = stdout(&o);
        assert_eq!(out.lines().count(), 1, "{out}");
        let json: serde_json::Value = serde_json::from_str(&out).expect("JSON");
        let path = |key: &str| PathBuf::from(json[key].as_str().expect(key));
        (path("exe"), path("run_in"))
    };
    let same = |a: &Path, b: &Path| std::fs::canonicalize(a).unwrap() == std::fs::canonicalize(b).unwrap();
    let (exe, run_in) = paths(&["--print-paths", "game.bas"]);
    assert!(exe.is_absolute() && run_in.is_absolute());
    assert!(same(&run_in, &d), "without a settings file: {}", run_in.display());
    assert_eq!(exe, run_in.join(default_exe("game")));
    let (js, _) = paths(&["--print-paths", "--target", "wasm", "game.bas"]);
    assert_eq!(js, run_in.join("build/game.js"));
    // `page`, the page of a window program, only for the wasm target (OpenSpec change `wasm-publish`).
    let json = |args: &[&str]| serde_json::from_str::<serde_json::Value>(&stdout(&qb64rust(&d, args))).expect("JSON");
    let wasm = json(&["--print-paths", "--target", "wasm", "game.bas"]);
    assert_eq!(
        PathBuf::from(wasm["page"].as_str().expect("page")),
        run_in.join("build/web/index.html")
    );
    assert!(json(&["--print-paths", "game.bas"]).get("page").is_none());

    std::fs::write(d.join("qb64rust.toml"), "[build]\ncopy = [\"GAME.CFG\"]\n").unwrap();
    let (exe2, run_in2) = paths(&["--print-paths", "game.bas"]);
    assert_eq!(exe2, run_in.join(build_exe("game")));
    assert_eq!(run_in2, run_in.join("build"), "with a copy list");
    assert_eq!(paths(&["--print-paths", "--no-settings", "game.bas"]).1, run_in);
    // `-w` names the settings file on a build; here the output stays one line of JSON (`paths` checks it).
    assert_eq!(paths(&["--print-paths", "-w", "game.bas"]), (exe2, run_in2));
    assert!(!d.join("build").exists(), "nothing built or copied");

    std::fs::write(d.join("qb64rust.toml"), "[build]\noutput = \"\"\n").unwrap();
    let o = qb64rust(&d, &["--print-paths", "game.bas"]);
    assert_eq!(o.status.code(), Some(1));
    let out = stdout(&o);
    assert_eq!(out.lines().count(), 1, "{out}");
    assert!(out.contains("qb64rust.toml:2: `output` must not be empty"), "{out}");

    // An option that `--print-paths` would ignore is refused (the review's finding 6).
    for other in [
        &["-o", "g.exe"][..],
        &["-z"],
        &["--dump", "ir"],
        &["--debug"],
        &["--coverage"],
    ] {
        let o = qb64rust(&d, &[&["--print-paths", "game.bas"][..], other].concat());
        assert_eq!(o.status.code(), Some(1), "{other:?}");
        assert!(
            stdout(&o).contains("--print-paths prints the paths of a build without -o"),
            "{other:?}: {}",
            stdout(&o)
        );
    }
}

/// Spec `compiler/cli`, "Files copied into the output folder", scenarios "The first build" and "A file the program
/// rewrote": a build copies the `copy` entries into `build`, beside the program, and a copy that is newer than its
/// source stays at the next build.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn a_build_copies_the_data_files() {
    let d = scratch("copy-build");
    std::fs::write(d.join("game.bas"), SLICE_PROGRAM).unwrap();
    std::fs::write(d.join("GAME.CFG"), "source\n").unwrap();
    std::fs::create_dir_all(d.join("maps/deep")).unwrap();
    std::fs::write(d.join("maps/deep/one.map"), "map\n").unwrap();
    std::fs::write(d.join("qb64rust.toml"), "[build]\ncopy = [\"GAME.CFG\", \"maps\"]\n").unwrap();
    let o = qb64rust_build(&d, &["-q", "-x", "game.bas"]);
    assert!(o.status.success(), "{}", stdout(&o));
    assert!(d.join(build_exe("game")).is_file());
    assert!(!d.join(default_exe("game")).exists());
    assert_eq!(std::fs::read(d.join("build/GAME.CFG")).unwrap(), b"source\n");
    assert_eq!(std::fs::read(d.join("build/maps/deep/one.map")).unwrap(), b"map\n");
    // The program rewrote its file: newer than the source's, so the next build keeps it.
    std::fs::write(d.join("build/GAME.CFG"), "the program's\n").unwrap();
    let later = std::time::SystemTime::now() + Duration::from_secs(60);
    std::fs::File::options()
        .write(true)
        .open(d.join("build/GAME.CFG"))
        .unwrap()
        .set_modified(later)
        .unwrap();
    let o = qb64rust_build(&d, &["-q", "-x", "game.bas"]);
    assert!(o.status.success(), "{}", stdout(&o));
    assert_eq!(std::fs::read(d.join("build/GAME.CFG")).unwrap(), b"the program's\n");
}

/// Spec `compiler/cli`, "The folder a program runs in" (design D2 of `project-init`): a program built without a
/// settings file is beside its source, and started from another folder it writes its file beside its source.
#[test]
#[ignore = "builds a program"]
fn a_program_runs_in_its_own_folder() {
    let d = scratch("runs-in-its-own-folder");
    let src = d.join("game");
    let elsewhere = d.join("elsewhere");
    std::fs::create_dir_all(&src).unwrap();
    std::fs::create_dir_all(&elsewhere).unwrap();
    std::fs::write(
        src.join("game.bas"),
        "$CONSOLE:ONLY\nOPEN \"SCORES.TXT\" FOR OUTPUT AS #1\nPRINT #1, \"ran\"\nCLOSE #1\nSYSTEM\n",
    )
    .unwrap();
    let o = qb64rust_build(&src, &["-q", "-x", "game.bas"]);
    assert!(o.status.success(), "{}", stdout(&o));
    assert!(!src.join("build").exists(), "no build folder");
    let r = run(
        unattended(&src.join(default_exe("game"))).current_dir(&elsewhere),
        None,
        PROGRAM_LIMIT,
        "program",
    );
    assert!(r.status.success(), "{}", text(&r.stderr));
    assert_eq!(text(&std::fs::read(src.join("SCORES.TXT")).unwrap()).trim_end(), "ran");
    assert!(!elsewhere.join("SCORES.TXT").exists());
}

/// Spec `compiler/cli`, "Default name on Linux": `qb64rust -x game.bas` writes `game` beside it, executable.
#[test]
#[cfg(unix)]
#[ignore = "builds a program"]
fn linux_default_name() {
    use std::os::unix::fs::PermissionsExt as _;
    let d = scratch("linux-default-name");
    std::fs::write(d.join("game.bas"), SLICE_PROGRAM).unwrap();
    let o = qb64rust_build(&d, &["-q", "-x", "game.bas"]);
    assert!(o.status.success(), "{}", stdout(&o));
    let exe = d.join("game");
    let mode = std::fs::metadata(&exe).unwrap().permissions().mode();
    assert_eq!(mode & 0o111, 0o111, "{mode:o}");
    assert!(!d.join("game.exe").exists() && !d.join("build").exists());
    let r = run(unattended(&exe).current_dir(&d), None, PROGRAM_LIMIT, "program");
    assert!(stdout(&r).starts_with("x= .25  3 \n"), "{}", stdout(&r));
}

/// The Windows-only metacommands on Linux (task 3.2 of `m7-linux`), as QB64pe's Linux build takes them (measured
/// 2026-10-28): `$EXEICON` and `$VERSIONINFO` put nothing into the executable and give the same diagnostics as on
/// Windows; a missing icon is still an error, but any file builds (no `windres` reads it).
#[test]
#[cfg(unix)]
#[ignore = "builds a program"]
fn linux_windows_only_metacommands() {
    let d = scratch("linux-metacommands");
    let game = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/programs/civil-war-strategy/cws.ico");
    std::fs::copy(game, d.join("cws.ico")).unwrap();
    std::fs::write(d.join("bad.ico"), "not an icon\n").unwrap();
    let program = |head: &str| format!("$CONSOLE:ONLY\n{head}\nPRINT \"ran\"\nSYSTEM\n");
    for (name, head, warning) in [
        ("icon", "$EXEICON:'./cws.ico'", ""),
        ("bad", "$EXEICON:'./bad.ico'", ""),
        (
            "ver",
            "$VERSIONINFO:CompanyName=Acme\n$VERSIONINFO:FILEVERSION#=1,2,3,4",
            "ver.bas:2:1: warning: Missing string bracket delimiters ('')\n    Acme\n",
        ),
    ] {
        std::fs::write(d.join(format!("{name}.bas")), program(head)).unwrap();
        let o = qb64rust_build(&d, &["-w", "-q", "-x", &format!("{name}.bas")]);
        assert!(o.status.success(), "{name}: {}", stdout(&o));
        assert_eq!(stdout(&o), warning, "{name}");
        let r = run(
            unattended(&d.join(name)).current_dir(&d),
            None,
            PROGRAM_LIMIT,
            "program",
        );
        assert_eq!(stdout(&r), "ran\n", "{name}");
    }
    std::fs::write(d.join("none.bas"), program("$EXEICON:'./none.ico'")).unwrap();
    let o = qb64rust(&d, &["-q", "-x", "none.bas"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(
        stdout(&o).contains("the file `./none.ico` of `$EXEICON` is not found"),
        "{}",
        stdout(&o)
    );
}

/// Spec `language/external-libraries`, "A name the DLL does not export" and "A shared object that does not load", on
/// Linux (task 3.5 of `m7-linux`): `./v37dll` is `libv37dll.so` beside the program, loaded with `dlopen` as the
/// program starts; a name it does not export is error 260, and the file deleted after the build is error 259, both
/// before the first `PRINT` and past `ON ERROR`.
#[test]
#[cfg(unix)]
#[ignore = "builds a program"]
fn linux_shared_object_errors_at_the_start() {
    let d = scratch("linux-so-errors");
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../verification/v37_lib/v37dll.c");
    let so = d.join("libv37dll.so");
    let o = run(
        Command::new("gcc")
            .args(["-O2", "-fPIC", "-shared"])
            .arg(&src)
            .arg("-o")
            .arg(&so),
        None,
        COMPILER_LIMIT,
        "gcc",
    );
    assert!(o.status.success(), "{}", text(&o.stderr));
    let program = |extra: &str| {
        format!(
            "$CONSOLE:ONLY\nON ERROR GOTO handler\nDECLARE DYNAMIC LIBRARY \"./v37dll\"\n\
             FUNCTION d_add& (BYVAL a AS LONG, BYVAL b AS LONG)\n{extra}END DECLARE\nPRINT \"start\"; d_add&(1, 2)\n\
             SYSTEM\nhandler:\nPRINT \"handled\"; ERR\nRESUME NEXT\n"
        )
    };
    let cases = [
        (
            "none",
            program("FUNCTION d_none& (BYVAL a AS LONG)\n"),
            "Sub/Function does not exist in dynamic library",
        ),
        ("gone", program(""), "Cannot find dynamic library file"),
    ];
    for (name, source, message) in &cases {
        std::fs::write(d.join(format!("{name}.bas")), source).unwrap();
        let o = qb64rust_build(&d, &["-q", "-x", &format!("{name}.bas")]);
        assert!(o.status.success(), "{name}: {}", stdout(&o));
        if *name == "gone" {
            let r = run(
                unattended(&d.join(name)).current_dir(&d),
                None,
                PROGRAM_LIMIT,
                "program",
            );
            assert_eq!(stdout(&r), "start 3 \n", "with the file there");
            std::fs::remove_file(&so).unwrap();
        }
        let r = run(
            unattended(&d.join(name)).current_dir(&d),
            None,
            PROGRAM_LIMIT,
            "program",
        );
        assert_eq!(stdout(&r), "", "{name}");
        assert!(text(&r.stderr).contains(*message), "{name}: {}", text(&r.stderr));
    }
}

/// Spec `compiler/cli`, "Toolchain subcommand": any other word after `toolchain` prints the two forms and exits with
/// status 1 ("Unknown action"); `toolchain.bas` is a file to compile ("A file named toolchain").
#[test]
fn toolchain_subcommand_words() {
    let d = scratch("toolchain-words");
    for args in [
        &["toolchain", "remove"][..],
        &["toolchain"],
        &["toolchain", "install", "now"],
        &["toolchain", "install", "--from-zip"],
        &["toolchain", "install", "--from", "a.zip"],
        &["toolchain", "path", "-x"],
        &["toolchain", "path", "--toolchain-root"],
    ] {
        let o = qb64rust(&d, args);
        assert_eq!(o.status.code(), Some(1), "{args:?}");
        let out = stdout(&o);
        assert!(
            out.contains("qb64rust toolchain install") && out.contains("qb64rust toolchain path"),
            "{args:?}: {out}"
        );
    }
    std::fs::write(d.join("toolchain.bas"), SLICE_PROGRAM).unwrap();
    let o = qb64rust(&d, &["toolchain.bas", "--dump", "typed"]);
    assert!(o.status.success(), "{}", stdout(&o));
    assert!(stdout(&o).contains("INSTR"), "{}", stdout(&o));
}

/// Spec `compiler/toolchain`, "Toolchain install", scenario "Install from a zip": a zip that is not there is refused
/// with exit status 1, naming the path; on Linux the option is refused as nothing is installed there.
#[test]
fn toolchain_install_from_a_missing_zip() {
    let d = scratch("toolchain-from-zip");
    let o = qb64rust(&d, &["toolchain", "install", "--from-zip", "no-such.zip"]);
    assert_eq!(o.status.code(), Some(1));
    let out = stdout(&o);
    if cfg!(windows) {
        assert!(out.contains("no zip file at") && out.contains("no-such.zip"), "{out}");
    } else {
        assert!(out.contains("--from-zip is for Windows"), "{out}");
    }
}

/// Spec `compiler/cli`, "Locating the reference runtime", scenario "No clone found": with no QB64pe folder anywhere
/// and the toolchain given by `--toolchain-root` (the clone's own, which is the pinned release byte for byte), a
/// program builds and runs.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn build_without_a_qb64pe_folder() {
    let d = scratch("noqb64pe");
    std::fs::write(
        d.join("p.bas"),
        "$CONSOLE:ONLY\nPRINT 1 / 4; INSTR(3, \"hello\", \"l\")\nSYSTEM\n",
    )
    .unwrap();
    let tools = support::toolchain_folder();
    let mut cmd = compiler();
    without_qb64pe(&mut cmd, &d.join("home"))
        .current_dir(&d)
        .env_remove("QB64RUST_BUILD_CACHE")
        .arg("--toolchain-root")
        .arg(&tools)
        .args(["-q", "p.bas"]);
    let o = run(&mut cmd, None, COMPILER_LIMIT, "compiler");
    assert!(o.status.success(), "{}", stdout(&o));
    let r = run(
        unattended(&d.join(default_exe("p"))).current_dir(&d),
        None,
        PROGRAM_LIMIT,
        "program",
    );
    assert_eq!(r.status.code(), Some(0), "{}", stdout(&r));
    assert_eq!(stdout(&r).replace("\r\n", "\n"), " .25  3 \n");
}

/// Spec `compiler/cli`, scenario "A library without a clone": with no QB64pe folder, `DECLARE LIBRARY "lib/x"` of
/// `p\prog.bas` compiled with `--include-root r` finds `r\lib\x.h`, as it would under QB64pe's folder, and the
/// program builds and calls it.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn library_without_a_qb64pe_folder() {
    let d = scratch("noqb64pe-library");
    std::fs::create_dir_all(d.join("p")).unwrap();
    std::fs::create_dir_all(d.join("r/lib")).unwrap();
    std::fs::write(
        d.join("r/lib/x.h"),
        "#include <stdint.h>\nstatic int32_t x_add(int32_t a, int32_t b) { return a + b; }\n",
    )
    .unwrap();
    std::fs::write(
        d.join("p/prog.bas"),
        "$CONSOLE:ONLY\nDECLARE LIBRARY \"lib/x\"\n    FUNCTION x_add& (BYVAL a AS LONG, BYVAL b AS LONG)\n\
         END DECLARE\nPRINT x_add(2, 3)\nSYSTEM\n",
    )
    .unwrap();
    let tools = support::toolchain_folder();
    let mut cmd = compiler();
    without_qb64pe(&mut cmd, &d.join("home"))
        .current_dir(&d)
        .env_remove("QB64RUST_BUILD_CACHE")
        .arg("--toolchain-root")
        .arg(&tools)
        .args(["-q", "--include-root", "r", "p/prog.bas"]);
    let o = run(&mut cmd, None, COMPILER_LIMIT, "compiler");
    assert!(o.status.success(), "{}", stdout(&o));
    let r = run(
        unattended(&d.join("p").join(default_exe("prog"))).current_dir(&d),
        None,
        PROGRAM_LIMIT,
        "program",
    );
    assert_eq!(stdout(&r).replace("\r\n", "\n"), " 5 \n");
}

/// `RETURN label` with no `GOSUB` pending raises error 3 and leaves the `GOSUB` stack intact, so a later `GOSUB`
/// and `RETURN` work (`DIVERGENCES-QB64PE.md` D-003; the old compiler's program crashes at that `GOSUB`, so this cannot be
/// a corpus program recorded with `qb64pe.exe`). The error is serviced at the label `RETURN` jumps to.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn return_label_with_nothing_pending() {
    let d = scratch("return-label");
    let program = "$CONSOLE:ONLY\nON ERROR GOTO handler\nRETURN back\nPRINT \"not printed\"\nback:\n\
                   PRINT \"at back\"\nGOSUB sub1\nPRINT \"after sub1\"\nGOSUB sub1\nPRINT \"after sub1 again\"\nSYSTEM\n\
                   sub1:\nPRINT \"in sub1\"\nRETURN\nhandler:\nPRINT \"error\"; ERR\nRESUME NEXT\n";
    assert_eq!(
        build_and_run_tracing(&d, program, "D-003\n"),
        "error 3 \nat back\nin sub1\nafter sub1\nin sub1\nafter sub1 again\n"
    );
}

/// A store into a member of an element whose index is out of range, or raises with no error pending before it,
/// stores nothing (`DIVERGENCES-QB64PE.md` D-004; the old compiler writes element 0, so this cannot be a corpus program
/// recorded with `qb64pe.exe`). The value is still evaluated first: with both raising, `ERR` is the value's error.
/// A raising value with a good index is stored as its placeholder, as in the old compiler.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn member_store_with_bad_index() {
    let d = scratch("member-bad-index");
    let program = "$CONSOLE:ONLY\nTYPE t\nm AS LONG\nEND TYPE\nDIM a(3) AS t\nDIM k AS LONG\nk = -1\n\
                   ON ERROR GOTO handler\na(0).m = 70\na(9).m = 5\nPRINT \"after a(9):\"; a(0).m\n\
                   a(-1).m = 6\nPRINT \"after a(-1):\"; a(0).m\na(9).m = INSTR(CHR$(k), \"x\")\n\
                   PRINT \"after both:\"; a(0).m\na(INSTR(CHR$(k), \"x\")).m = 7\nPRINT \"after raising index:\"; a(0).m\n\
                   a(2).m = 3: a(2).m = INSTR(CHR$(k), \"x\")\nPRINT \"a(2).m:\"; a(2).m\nSYSTEM\n\
                   handler:\nPRINT \"error\"; ERR\nRESUME NEXT\n";
    assert_eq!(
        build_and_run_tracing(&d, program, "D-004\n"),
        "error 9 \nafter a(9): 70 \nerror 9 \nafter a(-1): 70 \nerror 5 \nafter both: 70 \nerror 5 \n\
         after raising index: 70 \nerror 5 \na(2).m: 0 \n"
    );
}

/// The same for an element of a member array (`DIVERGENCES-QB64PE.md` D-004, design D8 of `m2-defxxx-common-arrays`): a
/// store with an index outside its bounds, of the member array or of an array on the way to it, stores nothing,
/// a number and a string alike; the old compiler writes position 0 of that dimension (measured,
/// `verification\v24_h_member_store`, `v24_x313`). With the value raising too, `ERR` is the value's error; a
/// raising value with a good index is stored as its placeholder.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn member_array_store_with_bad_index() {
    let d = scratch("member-array-bad-index");
    let program = "$CONSOLE:ONLY\nTYPE t\nid AS LONG\nv(0 TO 3) AS LONG\ng(1 TO 2, 0 TO 3) AS INTEGER\n\
                   s(0 TO 1) AS STRING\nEND TYPE\nDIM x AS t, a(2) AS t, k AS LONG\nk = -1\n\
                   ON ERROR GOTO handler\nx.v(0) = 100: a(0).v(0) = 200: a(0).v(1) = 201: a(1).v(0) = 210\n\
                   x.g(2, 0) = 7: x.s(0) = \"old\"\n\
                   x.v(9) = 5\nPRINT \"x.v(9):\"; x.v(0)\na(9).v(1) = 5\nPRINT \"a(9).v(1):\"; a(0).v(1)\n\
                   a(1).v(9) = 6\nPRINT \"a(1).v(9):\"; a(1).v(0)\na(9).v(9) = 7\nPRINT \"a(9).v(9):\"; a(0).v(0)\n\
                   x.g(2, 9) = 8\nPRINT \"x.g(2, 9):\"; x.g(2, 0)\nx.s(9) = \"new\"\nPRINT \"x.s(9): \"; x.s(0)\n\
                   x.v(9) = INSTR(CHR$(k), \"x\")\nPRINT \"both:\"; x.v(0)\n\
                   x.v(1) = 3: x.v(1) = INSTR(CHR$(k), \"x\")\nPRINT \"x.v(1):\"; x.v(1)\nSYSTEM\n\
                   handler:\nPRINT \"error\"; ERR\nRESUME NEXT\n";
    assert_eq!(
        build_and_run_tracing(&d, program, "D-004\n"),
        "error 9 \nx.v(9): 100 \nerror 9 \na(9).v(1): 201 \nerror 9 \na(1).v(9): 210 \nerror 9 \na(9).v(9): 200 \n\
         error 9 \nx.g(2, 9): 7 \nerror 9 \nx.s(9): old\nerror 5 \nboth: 100 \nerror 5 \nx.v(1): 0 \n"
    );
}

/// A `_BIT * n` scalar wider than 32 bits has 8 bytes of its own, so a store into it leaves the `_BIT` scalar
/// declared before it alone (`DIVERGENCES-QB64PE.md` D-009; the old compiler reserves 4 bytes and overwrites that
/// neighbour, printing ` 4294967295 ` and ` 0 ` here, so this cannot be a corpus program recorded with `qb64pe.exe`).
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn wide_bit_scalars_do_not_overlap() {
    let d = scratch("wide-bit");
    let program = "$CONSOLE:ONLY\nDIM a AS _BIT * 33, b AS _BIT * 33\na = 5: b = -1\nPRINT a; b\n\
                   DIM u AS _UNSIGNED _BIT * 3, w AS _BIT * 40\nu = 2: w = 2\nPRINT u; w\nSYSTEM\n";
    assert_eq!(build_and_run(&d, program), " 5 -1 \n 2  2 \n");
}

/// `-f:ExtraLinkerFlags=` puts a source file on the link line: the screen-state file of `tools/screen`, which writes
/// the state of the screen when the program exits (scenario "An extra source file on the link line").
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn extra_linker_flags_link_the_screen_state_file() {
    let d = scratch("extra-link");
    let exe = build_with_screen_state(&d, "$CONSOLE:ONLY\nPRINT \"hi\"\nSYSTEM\n");
    let run = run_screen_state(&d, &exe, None, None);
    assert_eq!(run.status.code(), Some(0), "{}", stdout(&run));
    let text = std::fs::read(d.join("state.txt")).unwrap();
    assert!(
        text.starts_with(b"screen-state 1\npages 8 display 0 write image read image\n"),
        "{}",
        text.escape_ascii()
    );
    assert!(text.ends_with(b"end\n"), "{}", text.escape_ascii());
}

/// Spec `testing/screen-state`, scenario "A prompt that never comes": the program waits for a key without
/// announcing it, so the keys file's `prompt` is ended after its time (`QB64_SCREEN_PROMPT_MS`, shortened here)
/// with exit code 124, the state as it was then, and a last line that names the line of the keys file (libqb
/// points stderr at the console the program was started from, so the message on stderr is not read here).
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn screen_state_prompt_that_never_comes() {
    let d = scratch("prompt");
    let exe = build_with_screen_state(
        &d,
        "SCREEN 13\nLINE (0, 0)-(9, 9), 4, BF\nDO: k$ = INKEY$: LOOP WHILE k$ = \"\"\nSYSTEM\n",
    );
    let keys = "# nothing is announced\nprompt\ntext x\n";
    // Long enough that the box is drawn on a loaded machine (500 ms failed once, `studies\archive\30` §8).
    let run = run_screen_state(&d, &exe, Some(keys), Some("5000"));
    assert_eq!(run.status.code(), Some(124));
    let text = std::fs::read(d.join("state.txt")).unwrap();
    assert!(text.starts_with(b"screen-state 1\n"), "{}", text.escape_ascii());
    assert!(
        text.windows(10).any(|w| w == b"p 04*10 00"),
        "the box: {}",
        text.escape_ascii()
    );
    assert!(
        text.ends_with(b"p.keys line 2: no prompt in time\n"),
        "{}",
        text.escape_ascii()
    );
}

/// Spec `testing/screen-state`, scenario "A state after the program's next read" (OpenSpec change `guide-topics`):
/// the program works for 0.3 s after the key before it draws its box, and announces nothing. The `read` step waits
/// for the program's next read of its input after it took the key, so the `state` after it holds the box.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn screen_state_read_after_a_key() {
    let d = scratch("read");
    let exe = build_with_screen_state(
        &d,
        "SCREEN 13\nDO: k$ = INKEY$: LOOP WHILE k$ = \"\"\nt# = TIMER: DO: LOOP WHILE TIMER - t# < .3\n\
         LINE (0, 0)-(9, 9), 4, BF\nDO: k$ = INKEY$: LOOP WHILE k$ = \"\"\nSYSTEM\n",
    );
    let run = run_screen_state(&d, &exe, Some("text x\nread\nstate\ntext y\n"), None);
    assert_eq!(run.status.code(), Some(0), "{}", stdout(&run));
    let text = std::fs::read(d.join("state.txt")).unwrap();
    let second = text.windows(15).rposition(|w| w == b"screen-state 1\n").unwrap();
    assert!(second > 0, "two states: {}", text.escape_ascii());
    assert!(
        text[..second].windows(10).any(|w| w == b"p 04*10 00"),
        "the box in the state of `state`: {}",
        text.escape_ascii()
    );
}

/// Spec `testing/screen-state`, scenario "A wait no rule answers" (design D4 of `cws-whole-game`): during `play until
/// 14:M` the program waits at place 9, for which the keys file has no rule; the run ends with exit code 125 and a
/// last line in the state file that names the place and the line of the `play until`. The wait at place 7 before it
/// is answered by its rule.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn screen_state_wait_no_rule_answers() {
    let d = scratch("no-rule");
    let wait = |place: u8| {
        format!(
            "DEF SEG = 0: POKE 1265, {place}: POKE 1266, 0: POKE 1264, (PEEK(1264) + 1) AND 255: DEF SEG\n\
             DO: k$ = INKEY$: LOOP WHILE k$ = \"\"\n"
        )
    };
    let exe = build_with_screen_state(&d, &format!("SCREEN 13\n{}{}SYSTEM\n", wait(7), wait(9)));
    let run = run_screen_state(&d, &exe, Some("rule 7 key space\nplay until 14:M\ntext e\n"), None);
    assert_eq!(run.status.code(), Some(125));
    let text = std::fs::read(d.join("state.txt")).unwrap();
    assert!(text.starts_with(b"screen-state 1\n"), "{}", text.escape_ascii());
    assert!(
        text.ends_with(b"p.keys line 2: no rule for the wait at place 9\n"),
        "{}",
        text.escape_ascii()
    );
}

/// Spec `testing/screen-state`, scenario "A mistake in a mouse step" (design D4 of `m3-images-fonts-mouse`): a
/// button that is not 1 to 3, or a `mouse` step without its second number, ends the program with exit code 125
/// before it runs, and stderr names the keys file and the line. The keys file is read when the program starts,
/// before libqb points stderr elsewhere, so the message is read here.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn screen_state_mistake_in_a_mouse_step() {
    let d = scratch("mouse-step");
    let exe = build_with_screen_state(&d, "SCREEN 13\nPSET (1, 1), 4\nSYSTEM\n");
    for (keys, line) in [
        ("mouse 40 30\npress 9\n", 2),
        ("# a move needs x and y\nmouse 10\npress 1\n", 2),
        ("mouse 4 3\nrelease 0\n", 2),
        ("wheel 0\n", 1),
    ] {
        let run = run_screen_state(&d, &exe, Some(keys), None);
        assert_eq!(run.status.code(), Some(125), "{keys:?}");
        let err = run.stderr.escape_ascii().to_string();
        assert!(
            err.contains("p.keys line ") && err.contains(&format!("line {line}: not a step")),
            "{keys:?}: {err}"
        );
    }
}

/// The same for the held keys (`tools/screen/README.md`): a `hold` of a key already held, a `lift` of one not held
/// (another key than the held one too), and the `end` of a `repeat` block that leaves a key held. A key held at the
/// end of the file is not a mistake: it stays down until the program exits.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn screen_state_mistake_in_a_held_key() {
    let d = scratch("held-key");
    let exe = build_with_screen_state(&d, "SCREEN 13\nPSET (1, 1), 4\nSYSTEM\n");
    for (keys, line) in [
        ("hold lshift\nhold lshift\n", 2),
        ("lift up\n", 1),
        ("hold rshift\nlift lshift\n", 2),
        ("repeat 2\nhold up\nend\n", 3),
        ("hold up\nrepeat 2\nlift up\nend\n", 4),
    ] {
        let run = run_screen_state(&d, &exe, Some(keys), None);
        assert_eq!(run.status.code(), Some(125), "{keys:?}");
        let err = run.stderr.escape_ascii().to_string();
        assert!(
            err.contains("p.keys line ") && err.contains(&format!("line {line}: not a step")),
            "{keys:?}: {err}"
        );
    }
    for keys in ["repeat 2\nhold up\nlift up\nend\n", "hold lshift\n"] {
        let run = run_screen_state(&d, &exe, Some(keys), None);
        assert_eq!(run.status.code(), Some(0), "{keys:?}");
    }
}

/// A mouse step waits until the window shows the displayed page, since `_MOUSEX` maps an event by the frame libqb
/// last drew (`tools/screen/README.md`). A window that never shows (`$SCREENHIDE`) ends the wait after its time
/// with exit code 124 and a last line of the state that names the step.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn screen_state_mouse_step_of_a_hidden_window() {
    let d = scratch("mouse-hidden");
    let exe = build_with_screen_state(
        &d,
        "$SCREENHIDE\nSCREEN 13\nDO: k$ = INKEY$: LOOP WHILE k$ = \"\"\nSYSTEM\n",
    );
    let run = run_screen_state(&d, &exe, Some("mouse 1 1\ntext x\n"), Some("500"));
    assert_eq!(run.status.code(), Some(124));
    let text = std::fs::read(d.join("state.txt")).unwrap();
    assert!(
        text.ends_with(b"p.keys line 1: the window never showed the screen\n"),
        "{}",
        text.escape_ascii()
    );
}

/// Writes `p.bas` in `d` and builds it with the screen-state file of `tools/screen` on the link line
/// (`-f:ExtraLinkerFlags=`); the executable.
fn build_with_screen_state(d: &Path, program: &str) -> PathBuf {
    std::fs::write(d.join("p.bas"), program).unwrap();
    let exe = d.join("p.exe");
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tools/screen/screen_state.cpp");
    let flag = format!("-f:ExtraLinkerFlags={}", file.to_str().unwrap().replace('\\', "/"));
    let o = qb64rust_build(d, &[&flag, "-q", "-x", "p.bas", "-o", exe.to_str().unwrap()]);
    assert!(o.status.success(), "{}", stdout(&o));
    exe
}

/// Runs a program of [`build_with_screen_state`] in `d`, its state written to `state.txt` there; with `keys`, given
/// a keys file `p.keys` of that text, and with `prompt_ms`, that time for a `prompt` (`QB64_SCREEN_PROMPT_MS`).
fn run_screen_state(d: &Path, exe: &Path, keys: Option<&str>, prompt_ms: Option<&str>) -> Output {
    let mut cmd = unattended(exe);
    cmd.current_dir(d).env("QB64_SCREEN_STATE", d.join("state.txt"));
    if let Some(keys) = keys {
        std::fs::write(d.join("p.keys"), keys).unwrap();
        cmd.env("QB64_SCREEN_KEYS", d.join("p.keys"));
    }
    if let Some(ms) = prompt_ms {
        cmd.env("QB64_SCREEN_PROMPT_MS", ms);
    }
    run(&mut cmd, None, PROGRAM_LIMIT, "program")
}

/// The smallest icon file: one image of 16 by 16 pixels with 32 bits each, every pixel of colour `fill` (four
/// bytes: blue, green, red, alpha). The resource compiler puts the image, the bytes from offset 22 on, into the
/// executable as they are.
fn icon_16(fill: [u8; 4]) -> Vec<u8> {
    let image_len: u32 = 40 + 16 * 16 * 4 + 16 * 4;
    let mut ico = Vec::new();
    // The file's header: reserved, type 1 (an icon), one image.
    ico.extend([0, 0, 1, 0, 1, 0]);
    // The entry of the image: width, height, no palette, reserved, 1 plane, 32 bits, its length and its offset.
    ico.extend([16, 16, 0, 0, 1, 0, 32, 0]);
    ico.extend(image_len.to_le_bytes());
    ico.extend(22u32.to_le_bytes());
    // The image: a bitmap header (its height counts the mask too), the pixels, the mask.
    ico.extend(40u32.to_le_bytes());
    ico.extend(16i32.to_le_bytes());
    ico.extend(32i32.to_le_bytes());
    ico.extend([1, 0, 32, 0]);
    ico.extend([0; 24]);
    for _ in 0..16 * 16 {
        ico.extend(fill);
    }
    ico.extend([0; 16 * 4]);
    ico
}

fn holds(haystack: &[u8], needle: &[u8]) -> bool {
    haystack.windows(needle.len()).any(|w| w == needle)
}

/// Spec `language/embedded-files`, "Where the file is", scenario "Missing file or a folder" (measured,
/// `verification\v44_x07`, `x27`): an error at the line that names the file as written, for every command that
/// reports diagnostics; no executable. With the file there the program has no diagnostic.
#[test]
fn embedded_file_is_missing_or_a_folder() {
    let d = scratch("embed-missing");
    std::fs::create_dir_all(d.join("folder")).unwrap();
    std::fs::write(
        d.join("p.bas"),
        "$CONSOLE:ONLY\n$EMBED:'./none.txt','a'\n$EMBED:'./folder','b'\nPRINT _EMBEDDED$(\"a\")\nSYSTEM\n",
    )
    .unwrap();
    let lines = "p.bas:2:1: error: the file `./none.txt` of `$EMBED` is not found\n\
                 p.bas:3:1: error: the file `./folder` of `$EMBED` is not found\n2 errors\n";
    for args in [&["-x", "p.bas"][..], &["-z", "p.bas"], &["p.bas", "--dump", "ir"]] {
        let o = qb64rust(&d, args);
        assert_eq!(o.status.code(), Some(1), "{args:?}: {}", stdout(&o));
        assert_eq!(stdout(&o), lines, "{args:?}");
    }
    assert!(!d.join(default_exe("p")).exists());
    let o = qb64rust(&d, &["--report", "unsupported", "p.bas"]);
    assert!(stdout(&o).contains("1 with other errors"), "{}", stdout(&o));
    std::fs::write(d.join("none.txt"), "x").unwrap();
    std::fs::remove_dir(d.join("folder")).unwrap();
    std::fs::write(d.join("folder"), "y").unwrap();
    let o = qb64rust(&d, &["p.bas", "--dump", "ir"]);
    assert!(o.status.success(), "{}", stdout(&o));
    assert!(
        stdout(&o).starts_with("Settings: console, no window, runtime parts: embedded files\n"),
        "{}",
        stdout(&o)
    );
}

/// Only a file a compiled `_EMBEDDED$` names is built in (spec `language/embedded-files`, "Only used files are
/// built in"; design D3 of `m3-network-embed`): the kept build folder's `embedded.cpp` holds the used file's
/// handle and not the other's, and the program prints the file's bytes. A program whose only file is unused links
/// no embed part and gets no `embedded.cpp`.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn only_used_embedded_files_are_built_in() {
    let d = scratch("embed-used");
    std::fs::write(d.join("used.txt"), "used!").unwrap();
    std::fs::write(d.join("unused.txt"), "unused").unwrap();
    std::fs::write(
        d.join("p.bas"),
        "$CONSOLE:ONLY\n$EMBED:'./used.txt','u'\n$EMBED:'./unused.txt','n'\nPRINT _EMBEDDED$(\"u\")\nSYSTEM\n",
    )
    .unwrap();
    let exe = d.join("p.exe");
    let o = qb64rust_build(&d, &["-q", "-x", "p.bas", "-o", exe.to_str().unwrap(), "--keep-build"]);
    assert!(o.status.success(), "{}", stdout(&o));
    let cpp = std::fs::read(d.join("p.exe.qb64rust/temp/embedded.cpp")).unwrap();
    assert!(holds(&cpp, b"qbs_new_txt(\"u\")"));
    assert!(!holds(&cpp, b"qbs_new_txt(\"n\")"));
    let ran = run(unattended(&exe).current_dir(&d), None, PROGRAM_LIMIT, "program");
    assert_eq!(stdout(&ran).replace("\r\n", "\n"), "used!\n");
    // Only the unused file: no embed part, and the earlier build's `embedded.cpp` is gone.
    std::fs::write(
        d.join("p.bas"),
        "$CONSOLE:ONLY\n$EMBED:'./unused.txt','n'\nPRINT \"none\"\nSYSTEM\n",
    )
    .unwrap();
    let o = qb64rust_build(&d, &["-q", "-x", "p.bas", "-o", exe.to_str().unwrap(), "--keep-build"]);
    assert!(o.status.success(), "{}", stdout(&o));
    assert!(!d.join("p.exe.qb64rust/temp/embedded.cpp").exists());
    let ran = run(unattended(&exe).current_dir(&d), None, PROGRAM_LIMIT, "program");
    assert_eq!(stdout(&ran).replace("\r\n", "\n"), "none\n");
}

/// Each part of libqb that a program links only when it uses it (`OWN_PARTS`) holds exactly the built-ins whose
/// C entry point asks for it: every built-in of the table whose callname the part's object defines maps to that
/// part (`RuntimePart::of_callname`), and every callname that maps to a part is defined in its object. Otherwise a
/// program using only that built-in would not link. One program asks for every part, so that `make` builds each
/// part's object; it is built, not run. The object of each flag is read from `build.mk`.
#[test]
#[ignore = "builds a program"]
fn own_parts_hold_the_builtins_that_ask_for_them() {
    use qb64rust_driver::build::OWN_PARTS;
    let d = scratch("own-parts");
    std::fs::write(
        d.join("p.bas"),
        "$CONSOLE:ONLY\nDIM a(0) AS INTEGER, b(0) AS INTEGER\nIF 0 THEN CALL ABSOLUTE(0)\n\
         IF 0 THEN PRINT USING \"#\"; 0\nIF 0 THEN DRAW \"\"\nIF 0 THEN GET (0, 0)-(0, 0), a()\nIF 0 THEN _PUTIMAGE\n\
         IF 0 THEN c~& = _RGB(0, 0, 0)\nIF 0 THEN c~& = _HSB32(0, 0, 0)\nIF 0 THEN _ARRAYCOPY a() TO b()\n\
         IF 0 THEN s$ = MKI$(0)\nIF 0 THEN s$ = HEX$(a(0))\nIF 0 THEN s$ = _TOSTR$(0)\n\
         IF 0 THEN s$ = ENVIRON$(\"A\")\nIF 0 THEN SHELL \"\"\nIF 0 THEN INPUT s$\nSYSTEM\n",
    )
    .unwrap();
    // The program asks for every part and no other, so that each object read below is this build's, not one an
    // earlier build left behind.
    let o = qb64rust(&d, &["p.bas", "--dump", "ir"]);
    assert!(o.status.success(), "{}", stdout(&o));
    let dump = stdout(&o);
    let parts = dump
        .lines()
        .find_map(|l| l.split_once("runtime parts: ").map(|(_, p)| p.split(", ").count()))
        .unwrap_or(0);
    assert_eq!(
        parts,
        OWN_PARTS.len(),
        "the program's parts: {}",
        dump.lines().next().unwrap_or("")
    );
    let exe = d.join(default_exe("p"));
    let o = qb64rust_build(&d, &["-q", "-c", "p.bas", "-o", exe.to_str().unwrap()]);
    assert!(o.status.success(), "{}", stdout(&o));
    let src = support::repo().join("libqb/internal/c/libqb");
    #[expect(clippy::disallowed_methods, reason = "a makefile of this repo, read as text")]
    let mk = std::fs::read_to_string(src.join("build.mk")).unwrap();
    let lines: Vec<&str> = mk.lines().collect();
    let nm = support::toolchain("nm.exe");
    let built = desktop_objects(&support::repo().join("libqb"));
    let mut objects = Vec::new();
    for (part, flag) in OWN_PARTS {
        let name = flag.trim_end_matches("=y");
        let var = format!("$({name})");
        // The object is named on the line that tests the flag or on the next one.
        let object = lines
            .iter()
            .position(|l| l.contains(&var))
            .and_then(|i| {
                lines[i..(i + 2).min(lines.len())].iter().find_map(|l| {
                    let at = l.find("/src/")? + "/src/".len();
                    let len = l[at..].find(".o")?;
                    Some(l[at..at + len].to_string())
                })
            })
            .unwrap_or_else(|| panic!("no object of {name} in build.mk"));
        let path = built.join("libqb").join("src").join(format!("{object}.o"));
        let out = run(
            Command::new(&nm).args(["-C", "-g", "--defined-only"]).arg(&path),
            None,
            COMPILER_LIMIT,
            "nm",
        );
        assert!(out.status.success(), "nm {}: {}", path.display(), stdout(&out));
        // `<address> <type> <name>(<parameters>)`: the name before its parameters and template arguments.
        let names: std::collections::BTreeSet<String> = stdout(&out)
            .lines()
            .filter_map(|l| l.splitn(3, ' ').nth(2))
            .map(|n| n.split(['(', '<']).next().unwrap_or(n).trim().to_string())
            .collect();
        objects.push((part, object, names));
    }
    for b in qb64rust_builtins::BUILTINS {
        let mapped = qb64rust_ir::RuntimePart::of_callname(b.callname);
        for (part, object, names) in &objects {
            if names.contains(b.callname) {
                assert_eq!(mapped, Some(*part), "`{}` ({}) is in {object}.o", b.name, b.callname);
            }
            if mapped == Some(*part) {
                assert!(
                    names.contains(b.callname),
                    "`{}` ({}) is not in {object}.o",
                    b.name,
                    b.callname
                );
            }
        }
    }
}

/// `CHAIN` starts the chained program with `SHELL` on Windows, which `qbx.cpp` compiles only when the `Makefile`
/// passes `DEPENDENCY_SHELL` (spec `compiler/pipeline`, scenario "SHELL and console INPUT"). Without the define
/// `sub_chain` would compile to nothing, and `CHAIN` would return without running anything: the kept `qbx.o` must
/// call `sub_shell`.
#[test]
#[cfg(windows)]
#[ignore = "builds a program"]
fn chain_compiles_its_shell_call() {
    let d = scratch("chain-shell");
    std::fs::write(d.join("p.bas"), "$CONSOLE:ONLY\nIF 0 THEN CHAIN \"x\"\nSYSTEM\n").unwrap();
    // Not from the build cache, which would leave no `qbx.o` in the kept build folder.
    let o = run(
        compiler().current_dir(&d).env_remove("QB64RUST_BUILD_CACHE").args([
            "-q",
            "-x",
            "p.bas",
            "-o",
            "p.exe",
            "--keep-build",
        ]),
        None,
        COMPILER_LIMIT,
        "compiler",
    );
    assert!(o.status.success(), "{}", stdout(&o));
    let out = run(
        Command::new(support::toolchain("nm.exe"))
            .args(["-C", "-u"])
            .arg(d.join("p.exe.qb64rust/c/qbx.o")),
        None,
        COMPILER_LIMIT,
        "nm",
    );
    assert!(out.status.success(), "{}", stdout(&out));
    assert!(stdout(&out).contains("sub_shell("), "qbx.o does not call sub_shell");
}

/// Spec `language/console-and-window`, "Errors of $EXEICON", scenario "A missing file": an error at the line for
/// every command that reports diagnostics, naming the file as written; no executable and nothing built.
#[test]
fn exe_icon_file_is_missing() {
    let d = scratch("icon-missing");
    std::fs::write(
        d.join("p.bas"),
        "$CONSOLE:ONLY\n$EXEICON:'./none.ico'\nPRINT 1\nSYSTEM\n",
    )
    .unwrap();
    let line = "p.bas:2:1: error: the file `./none.ico` of `$EXEICON` is not found\n1 error\n";
    for args in [
        &["-x", "p.bas"][..],
        &["-z", "p.bas"],
        &["p.bas", "--dump", "ir"],
        &["p.bas", "--dump", "typed"],
    ] {
        let o = qb64rust(&d, args);
        assert_eq!(o.status.code(), Some(1), "{args:?}: {}", stdout(&o));
        assert_eq!(stdout(&o), line, "{args:?}");
    }
    assert!(!d.join(default_exe("p")).exists());
    let o = qb64rust(&d, &["--report", "unsupported", "p.bas"]);
    assert!(
        stdout(&o).contains("0 without errors, 0 with only \"not supported yet\" errors, 1 with other errors"),
        "{}",
        stdout(&o)
    );
    // With the file there, the same program has no diagnostic.
    std::fs::write(d.join("none.ico"), icon_16([1, 2, 3, 255])).unwrap();
    let o = qb64rust(&d, &["p.bas", "--dump", "ir"]);
    assert!(o.status.success(), "{}", stdout(&o));
    assert!(
        stdout(&o).starts_with("Settings: console, no window, runtime parts: icon, an icon for the executable\n"),
        "{}",
        stdout(&o)
    );
}

/// Where the icon of a `./` name is looked for: the rest of the name is added to the source file's folder as text
/// (`qb64pe.bas` 3853), so a rest that starts with a slash stays in that folder; a name is taken as UTF-8, as an
/// included file's is. A drive with no slash after it is no absolute name.
#[test]
fn exe_icon_name_forms() {
    let d = scratch("icon-names");
    std::fs::create_dir_all(d.join("sub")).unwrap();
    std::fs::write(d.join("sub").join("a.ico"), icon_16([1, 2, 3, 255])).unwrap();
    std::fs::write(d.join("ícone.ico"), icon_16([1, 2, 3, 255])).unwrap();
    for name in [".//sub/a.ico", "./ícone.ico"] {
        std::fs::write(d.join("p.bas"), format!("$CONSOLE:ONLY\n$EXEICON:'{name}'\nSYSTEM\n")).unwrap();
        let o = qb64rust(&d, &["p.bas", "--dump", "ir"]);
        assert!(o.status.success(), "{name}: {}", stdout(&o));
    }
    std::fs::write(d.join("p.bas"), "$CONSOLE:ONLY\n$EXEICON:'./não.ico'\nSYSTEM\n").unwrap();
    let o = qb64rust(&d, &["p.bas", "--dump", "ir"]);
    assert_eq!(
        stdout(&o),
        "p.bas:2:1: error: the file `./n\\xC3\\xA3o.ico` of `$EXEICON` is not found\n1 error\n"
    );
    // A byte that is no UTF-8 is shown as written.
    std::fs::write(d.join("p.bas"), b"$CONSOLE:ONLY\n$EXEICON:'./n\xE3o.ico'\nSYSTEM\n").unwrap();
    let o = qb64rust(&d, &["p.bas", "--dump", "ir"]);
    assert_eq!(
        stdout(&o),
        "p.bas:2:1: error: the file `./n\\xE3o.ico` of `$EXEICON` is not found\n1 error\n"
    );
    std::fs::write(d.join("p.bas"), "$CONSOLE:ONLY\n$EXEICON:'C:game.ico'\nSYSTEM\n").unwrap();
    let o = qb64rust(&d, &["p.bas", "--dump", "ir"]);
    assert_eq!(
        stdout(&o),
        "p.bas:2:1: error: not supported yet: a `$EXEICON` name with a drive and no slash after it\n\
         1 error (1 not supported yet)\n"
    );
}

/// Spec `compiler/cli`, "Compiler root for included files", scenario "An icon under the root", and
/// `language/embedded-files`, "Relative to the compiler's folder" (design D3 of `m4-devices-continue-paths`): a
/// relative name without `./` is looked for under `--include-root`, whatever the working directory is, and not
/// beside the program; missing there, the error names it as written. A name with one leading slash goes to the root
/// of the compiler root's drive, where this test puts nothing.
#[test]
fn relative_names_under_the_compiler_root() {
    let d = scratch("names-under-root");
    let root = d.join("root");
    std::fs::create_dir_all(root.join("icons")).unwrap();
    std::fs::create_dir_all(d.join("work").join("icons")).unwrap();
    std::fs::write(root.join("icons").join("a.ico"), icon_16([1, 2, 3, 255])).unwrap();
    std::fs::write(root.join("icons").join("t.txt"), "t").unwrap();
    // Beside the program it is not looked for: the old compiler's `v29_e02`.
    std::fs::write(d.join("work").join("icons").join("b.ico"), icon_16([1, 2, 3, 255])).unwrap();
    let root_arg = root.to_str().unwrap();
    let program = |text: &str| std::fs::write(d.join("work").join("p.bas"), text).unwrap();
    program("$CONSOLE:ONLY\n$EXEICON:'icons/a.ico'\n$EMBED:'icons/t.txt','h'\nPRINT _EMBEDDED$(\"h\")\nSYSTEM\n");
    let o = qb64rust(&d.join("work"), &["--include-root", root_arg, "p.bas", "--dump", "ir"]);
    assert!(o.status.success(), "{}", stdout(&o));
    assert!(stdout(&o).contains("an icon for the executable"), "{}", stdout(&o));
    program("$CONSOLE:ONLY\n$EXEICON:'icons/b.ico'\n$EMBED:'icons/none.txt','h'\nSYSTEM\n");
    let o = qb64rust(&d.join("work"), &["--include-root", root_arg, "p.bas", "--dump", "ir"]);
    assert_eq!(
        stdout(&o),
        "p.bas:2:1: error: the file `icons/b.ico` of `$EXEICON` is not found\n\
         p.bas:3:1: error: the file `icons/none.txt` of `$EMBED` is not found\n2 errors\n"
    );
    program("$CONSOLE:ONLY\n$EXEICON:'/qb64rust-test-none/a.ico'\nSYSTEM\n");
    let o = qb64rust(&d.join("work"), &["--include-root", root_arg, "p.bas", "--dump", "ir"]);
    assert_eq!(
        stdout(&o),
        "p.bas:2:1: error: the file `/qb64rust-test-none/a.ico` of `$EXEICON` is not found\n1 error\n"
    );
    program("$CONSOLE:ONLY\n$EMBED:'C:t.txt','h'\nSYSTEM\n");
    let o = qb64rust(&d.join("work"), &["--include-root", root_arg, "p.bas", "--dump", "ir"]);
    assert!(
        stdout(&o).contains("not supported yet: a `$EMBED` file name with a drive and no slash after it"),
        "{}",
        stdout(&o)
    );
}

/// Spec `compiler/pipeline`, "The build follows the program", scenarios "An icon in the executable" and "A changed
/// icon": the executable holds the image of the icon `$EXEICON` names, and after the file changes, the new one.
#[test]
#[ignore = "needs the QB64pe reference clone"]
#[cfg(windows)]
fn exe_icon_is_in_the_executable() {
    let d = scratch("icon");
    let (first, second) = (icon_16([0x11, 0x22, 0x33, 0xff]), icon_16([0x44, 0x55, 0x66, 0xff]));
    std::fs::write(d.join("game.ico"), &first).unwrap();
    let program = "$CONSOLE:ONLY\nPRINT \"before\"\n$EXEICON:'./game.ico'\nPRINT \"after\"\nSYSTEM\n";
    assert_eq!(build_and_run(&d, program), "before\nafter\n");
    let exe = std::fs::read(d.join("p.exe")).unwrap();
    assert!(holds(&exe, &first[22..]));
    assert!(!holds(&exe, &second[22..]));
    std::fs::write(d.join("game.ico"), &second).unwrap();
    assert_eq!(build_and_run(&d, program), "before\nafter\n");
    let exe = std::fs::read(d.join("p.exe")).unwrap();
    assert!(holds(&exe, &second[22..]));
    // A program without the line carries neither.
    assert_eq!(build_and_run(&d, "$CONSOLE:ONLY\nPRINT \"none\"\nSYSTEM\n"), "none\n");
    assert!(!holds(&std::fs::read(d.join("p.exe")).unwrap(), &second[22..]));
}

/// Spec `compiler/pipeline`, scenario "A file that is not an icon": the front end accepts it and the build fails,
/// as the old compiler's does (`verification\v29_e16`).
#[test]
#[ignore = "needs the QB64pe reference clone"]
#[cfg(windows)]
fn exe_icon_that_is_no_icon_fails_the_build() {
    let d = scratch("icon-text");
    std::fs::write(d.join("game.ico"), "this is not an icon\n").unwrap();
    std::fs::write(d.join("p.bas"), "$CONSOLE:ONLY\n$EXEICON:'./game.ico'\nSYSTEM\n").unwrap();
    let exe = d.join("p.exe");
    let o = qb64rust_build(&d, &["-q", "-x", "p.bas", "-o", exe.to_str().unwrap()]);
    assert_eq!(o.status.code(), Some(1), "{}", stdout(&o));
    assert!(!exe.exists());
}

/// Spec `testing/compiler-tests`, "A real program taken whole compiles", scenario "The executable": Civil War
/// Strategy builds, from a copy of its source and icon (its executable and build folder never touch the
/// repository), and the executable holds the first image of `cws.ico`. The game is not started: it needs its data
/// files and a player (`tests\programs\README.md`).
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn civil_war_strategy_builds() {
    let d = scratch("cws");
    let game = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/programs/civil-war-strategy");
    for file in ["CWSTRAT.BAS", "cws.ico"] {
        std::fs::copy(game.join(file), d.join(file)).unwrap();
    }
    let exe = d.join("CWSTRAT.exe");
    let o = qb64rust_build(&d, &["-q", "-x", "CWSTRAT.BAS", "-o", exe.to_str().unwrap()]);
    assert!(o.status.success(), "{}", stdout(&o));
    assert_eq!(stdout(&o), "", "a diagnostic or a warning");
    let ico = std::fs::read(d.join("cws.ico")).unwrap();
    // The first entry of the icon's directory (at offset 6): the length of its image at 8, the offset at 12.
    let field = |at: usize| u32::from_le_bytes(ico[at..at + 4].try_into().unwrap()) as usize;
    let (len, offset) = (field(6 + 8), field(6 + 12));
    // The icon is a Windows resource; on Linux `$EXEICON` writes none, as with QB64pe (task 3.2 of `m7-linux`).
    if cfg!(windows) {
        assert!(holds(&std::fs::read(&exe).unwrap(), &ico[offset..offset + len]));
    }
}

/// Builds `program` as `p.bas` in `d` with `-q -x`, runs it and gives its output with `\n` line ends.
fn build_and_run(d: &Path, program: &str) -> String {
    build_and_run_tracing(d, program, "")
}

/// [`build_and_run`] of a program that takes the paths of rows of `DIVERGENCES-QB64PE.md`: the run-time trace
/// (`QB64RUST_DIVERGENCES`, design D1 of `m3-divergence-trace`) must name exactly `rows`, one `D-0nn` line each, in
/// the order the program first takes them.
fn build_and_run_tracing(d: &Path, program: &str, rows: &str) -> String {
    std::fs::write(d.join("p.bas"), program).unwrap();
    let exe = d.join("p.exe");
    let o = qb64rust_build(d, &["-q", "-x", "p.bas", "-o", exe.to_str().unwrap()]);
    assert!(o.status.success(), "{}", stdout(&o));
    let trace = d.join("divergences.txt");
    let _ = std::fs::remove_file(&trace);
    let run = run(
        unattended(&exe).current_dir(d).env("QB64RUST_DIVERGENCES", &trace),
        None,
        PROGRAM_LIMIT,
        "program",
    );
    // A program ended by a runtime error exits with 1 and traces D-012 (`DIVERGENCES-QB64PE.md`), as the runner
    // wants it (design D2 of `basic-unit-tests`).
    let code = if rows.contains("D-012") { 1 } else { 0 };
    assert_eq!(run.status.code(), Some(code), "{}", stdout(&run));
    let taken: Vec<u8> = std::fs::read(&trace)
        .unwrap_or_default()
        .into_iter()
        .filter(|&b| b != b'\r')
        .collect();
    assert_eq!(
        taken,
        rows.as_bytes(),
        "the rows of DIVERGENCES-QB64PE.md the program took"
    );
    stdout(&run).replace("\r\n", "\n")
}

/// Spec `language/builtin-statements`, "CHAIN", scenario "Three programs": the `COMMON` values pass from `a` through
/// `b`, which lists arrays it never gives bounds, to `c`. The fixed-length strings are D-133. On Linux and macOS
/// `CHAIN` does nothing.
#[test]
#[ignore = "needs the QB64pe reference clone"]
#[cfg(windows)]
fn chain_passes_common_through_a_program_without_bounds() {
    let d = scratch("chain3");
    let common = "$CONSOLE:ONLY\nCOMMON n AS LONG, s() AS STRING, m() AS INTEGER, f() AS STRING * 3, last AS STRING\n";
    let bodies = [
        (
            "a",
            "DIM s(1 TO 2) AS STRING, m(1, 2) AS INTEGER, f(1) AS STRING * 3\nn = 1: s(1) = \"one\": m(0, 0) = 5\n\
             m(1, 2) = -7: f(1) = \"xyz\": last = \"end\"\nCHAIN \"b\"\n",
        ),
        ("b", "n = n + 1\nCHAIN \"c\"\n"),
        (
            "c",
            "OPEN \"out.tmp\" FOR OUTPUT AS #1\nPRINT #1, n; \"[\"; s(1); \"][\"; s(2); \"]\"; UBOUND(s); m(0, 0); m(1, 2);\n\
             PRINT #1, UBOUND(m, 2); f(1); last\nCLOSE\nNAME \"out.tmp\" AS \"out.txt\"\n",
        ),
    ];
    for (name, body) in bodies {
        let (bas, exe) = (format!("{name}.bas"), d.join(format!("{name}.exe")));
        std::fs::write(d.join(&bas), format!("{common}{body}SYSTEM\n")).unwrap();
        let o = qb64rust_build(&d, &["-q", "-x", &bas, "-o", exe.to_str().unwrap()]);
        assert!(o.status.success(), "{}", stdout(&o));
    }
    let o = run(
        unattended(&d.join("a.exe")).current_dir(&d),
        None,
        PROGRAM_LIMIT,
        "program",
    );
    assert!(o.status.success(), "{}", stdout(&o));
    // `CHAIN` ends its program at once, so the last one is still running.
    let out = d.join("out.txt");
    for _ in 0..200 {
        if out.exists() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    let text = std::fs::read(&out).expect("the last program wrote its file");
    assert_eq!(text.trim_ascii_end(), b" 2 [one][] 2  5 -7  2 xyzend");
}

/// A `--coverage` build (spec `compiler/cli`, "Coverage build"): three statements, the second inside a false `IF`,
/// counted 1, 0 and 1; a second run appends a second record; a statement of an included file is named by that file
/// and its own line; without `QB64RUST_COVERAGE` nothing is written. The `IF` block's own jump to `END IF` gets no
/// entry (design D1 of `cws-whole-game`).
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn coverage_build_counts_statements() {
    let d = scratch("coverage");
    std::fs::write(d.join("inc.bi"), "\nPRINT \"inc\"\n").unwrap();
    let program = "$CONSOLE:ONLY\nPRINT \"a\"\nIF 0 THEN\n    PRINT \"b\"\nEND IF\n'$INCLUDE: 'inc.bi'\nSYSTEM\n";
    std::fs::write(d.join("p.bas"), program).unwrap();
    let exe = d.join("p.exe");
    let o = qb64rust_build(&d, &["-q", "-x", "--coverage", "p.bas", "-o", exe.to_str().unwrap()]);
    assert!(o.status.success(), "{}", stdout(&o));
    let counts = d.join("c.txt");
    let run_it = |with: bool| {
        let mut cmd = unattended(&exe);
        cmd.current_dir(&d).env_remove("QB64RUST_COVERAGE");
        if with {
            cmd.env("QB64RUST_COVERAGE", &counts);
        }
        let r = run(&mut cmd, None, PROGRAM_LIMIT, "program");
        assert_eq!(r.status.code(), Some(0), "{}", stdout(&r));
        assert_eq!(stdout(&r).replace("\r\n", "\n"), "a\ninc\n");
    };
    run_it(false);
    assert!(!counts.exists(), "a run without QB64RUST_COVERAGE writes no counts");
    run_it(true);
    let hash = |bytes: &[u8]| format!("{:016x}", qb64rust_driver::fnv1a64(bytes));
    let record = format!(
        "coverage 2\nfile\t0\t{}\tp.bas\nfile\t1\t{}\tinc.bi\n0\t1\t1\t1\t\n0\t2\t1\t1\t\n0\t3\t4\t1\t\n0\t4\t5\t0\t\n\
         1\t2\t1\t1\t\n0\t7\t1\t1\t\nend\n",
        hash(program.as_bytes()),
        hash(b"\nPRINT \"inc\"\n")
    );
    let read = || text(&std::fs::read(&counts).unwrap()).replace("\r\n", "\n");
    assert_eq!(read(), record);
    run_it(true);
    assert_eq!(
        read(),
        format!("{record}{record}"),
        "a second run appends a second record"
    );
}

/// A `--coverage` build names each statement's built-ins (spec `testing/coverage`, "Built-ins named in the counts";
/// design D1 of `m4-coverage-review`): both of `PRINT LEFT$(a$, LEN(b$))`; an `IF`'s condition names its own, its
/// body's statement its own; a name after `SYSTEM` with the count 0; a member named like a built-in names none, and
/// so does the program's own `FUNCTION beep`.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn coverage_build_names_builtins() {
    let d = scratch("coverage-names");
    let program = "$CONSOLE:ONLY\nTYPE t: left AS LONG: END TYPE\nDIM r AS t\na$ = \"xy\": b$ = \"abc\"\n\
                   PRINT LEFT$(a$, LEN(b$)); r.left\nIF LEN(a$) THEN\n    PRINT UCASE$(a$)\nEND IF\nSYSTEM\n\
                   _TITLE \"x\"\nFUNCTION beep\n    beep = 1\nEND FUNCTION\n";
    std::fs::write(d.join("p.bas"), program).unwrap();
    let exe = d.join("p.exe");
    let o = qb64rust_build(&d, &["-q", "-x", "--coverage", "p.bas", "-o", exe.to_str().unwrap()]);
    assert!(o.status.success(), "{}", stdout(&o));
    let counts = d.join("c.txt");
    let r = run(
        unattended(&exe).current_dir(&d).env("QB64RUST_COVERAGE", &counts),
        None,
        PROGRAM_LIMIT,
        "program",
    );
    assert_eq!(stdout(&r).replace("\r\n", "\n"), "xy 0 \nXY\n");
    let record = text(&std::fs::read(&counts).unwrap()).replace("\r\n", "\n");
    let entries: Vec<&str> = record.lines().filter(|l| l.starts_with("0\t")).collect();
    // The program's own FUNCTION beep is no built-in.
    assert!(!record.contains("BEEP"), "{record}");
    let entries: Vec<&str> = entries.into_iter().filter(|l| !l.starts_with("0\t12\t")).collect();
    assert_eq!(
        entries,
        [
            "0\t1\t1\t1\t",
            "0\t4\t1\t1\t",
            "0\t4\t12\t1\t",
            "0\t5\t1\t1\tLEFT$ LEN",
            "0\t6\t4\t1\tLEN",
            "0\t7\t5\t1\tUCASE$",
            "0\t9\t1\t1\t",
            "0\t10\t1\t0\t_TITLE",
        ],
        "{record}"
    );
}

/// Without `--trace-values` the C++ holds nothing of a value-trace build (spec `compiler/cli`, "The build without
/// the option"; the `cpp` snapshots of `tests\frontend` hold the text itself). With it, each store has its record
/// call.
#[test]
fn cpp_without_trace_values_has_no_record_call() {
    let d = scratch("trace-dump");
    std::fs::write(d.join("p.bas"), "$CONSOLE:ONLY\na = 1\nDIM x(3)\nx(a) = 2\nSYSTEM\n").unwrap();
    let plain = qb64rust(&d, &["--dump", "cpp", "p.bas"]);
    assert!(plain.status.success(), "{}", stdout(&plain));
    assert!(!stdout(&plain).contains("qbr_trc"), "{}", stdout(&plain));
    let traced = qb64rust(&d, &["--trace-values", "--dump", "cpp", "p.bas"]);
    assert!(traced.status.success(), "{}", stdout(&traced));
    let cpp = stdout(&traced).replace("\r\n", "\n");
    assert!(
        cpp.contains("*__SINGLE_A=((float)(1));\n#line 2 \"p.bas\"\nqbr_trc_f32(0,*__SINGLE_A,0);"),
        "{cpp}"
    );
    assert!(
        cpp.contains("qbr_trc_f32(1,((float*)(__ARRAY_SINGLE_X[0]))[tmp_long],1);}"),
        "{cpp}"
    );
    assert!(cpp.contains("static void qbr_trc_write()"), "{cpp}");
}

/// A store into a place inside an item of a list is counted as an `untraced` line `item` under the list's name
/// (spec `compiler/value-trace`, "Lists and maps"): a member of a record item, a list or a record in it, the whole
/// item, an element of its member array, a whole member array assigned, and a member array or a list of it passed
/// to a procedure.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn trace_counts_stores_inside_an_item() {
    let d = scratch("trace-item-members");
    let program = "$EXTENSIONS:COLLECTIONS\n$CONSOLE:ONLY\nTYPE Pt\n    x AS LONG\nEND TYPE\nTYPE Person\n\
                   \x20   nm AS STRING\n    kids AS LIST OF STRING\n    at AS Pt\n    scores(0 TO 2) AS LONG\nEND TYPE\n\
                   DIM p AS LIST OF Person, one AS Person, q AS Pt, src(0 TO 2) AS LONG\np.Add one\n\
                   p[0].kids = [\"a\"]\np[0].nm = \"x\"\np[0].kids.Add \"b\"\np[0].at.x = 5\np[0].at = q\n\
                   p[0] = one\np[0].scores(1) = 7\np[0].scores() = src()\nFill p[0].scores()\nMore p[0].kids\n\
                   PRINT p[0].kids.Count; p[0].nm; p[0].scores(2)\nSYSTEM\n\
                   SUB Fill (a() AS LONG)\n    a(2) = 42\nEND SUB\n\
                   SUB More (k AS LIST OF STRING)\n    k.Add \"z\"\nEND SUB\n";
    let exe = build_traced(&d, program, &[]);
    let (out, record) = run_traced(&d, &exe, &[], None, 0);
    assert_eq!(out, " 1  42 \n");
    let mut want = vec!["0 13 1 ADD P -".to_string()];
    want.extend((14..=23).map(|line| format!("0 {line} 1 {} P -", if line == 16 { "ADD" } else { "item" })));
    want.push("0 30 1 ADD K MORE".to_string());
    assert_eq!(trace_lines(&record, "untraced"), want);
    assert_eq!(trace_lines(&record, "alias"), [""; 0]);
}

/// Builds `program` as `p.bas` in `d` with `--trace-values` and `args`; the executable.
fn build_traced(d: &Path, program: &str, args: &[&str]) -> PathBuf {
    std::fs::write(d.join("p.bas"), program).unwrap();
    let exe = d.join("p.exe");
    let mut line = vec!["-q", "-x", "--trace-values"];
    line.extend(args);
    line.extend(["p.bas", "-o", exe.to_str().unwrap()]);
    let o = qb64rust_build(d, &line);
    assert!(o.status.success(), "{}", stdout(&o));
    exe
}

/// Runs the value-trace build `exe` in `d` with `QB64RUST_TRACE` naming `t.txt` there (removed first) and with
/// `envs`, `input` typed into it. Its exit code must be `code`. Gives its output and its record, both with `\n`
/// line ends.
fn run_traced(d: &Path, exe: &Path, envs: &[(&str, &str)], input: Option<&[u8]>, code: i32) -> (String, String) {
    let record = d.join("t.txt");
    let _ = std::fs::remove_file(&record);
    let mut cmd = unattended(exe);
    cmd.current_dir(d).env("QB64RUST_TRACE", &record);
    for (name, value) in envs {
        cmd.env(name, value);
    }
    let r = run(&mut cmd, input, PROGRAM_LIMIT, "program");
    assert_eq!(r.status.code(), Some(code), "{}", stdout(&r));
    let record = text(&std::fs::read(&record).unwrap_or_default());
    (stdout(&r).replace("\r\n", "\n"), record)
}

/// The entry `name` of type `ty` and of `procedure` (`-`: the main module) in a trace record: its stores,
/// after-call records, distinct values, cut mark, smallest and largest value, then one line per value with its
/// count, the file and line that first recorded it, and its text. Empty when the record has no such entry.
fn trace_entry(record: &str, name: &str, ty: &str, procedure: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut number = None;
    for line in record.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        if f[0] == "entry" && f[2..5] == [name, ty, procedure] {
            number = Some(f[1]);
            out.push(f[5..].join(" "));
        } else if f[0] == "value" && Some(f[1]) == number {
            out.push(format!("{} {}:{} {}", f[2], f[3], f[4], f[5..].join(" ")));
        }
    }
    out
}

/// The `alias` and `untraced` lines of a trace record, each from its file on, the fields separated by a space.
fn trace_lines(record: &str, kind: &str) -> Vec<String> {
    record
        .lines()
        .filter_map(|l| l.strip_prefix(kind)?.strip_prefix('\t'))
        .map(|l| l.replace('\t', " "))
        .collect()
}

/// A `--trace-values` build (spec `compiler/cli`, "Value-trace build"; task 1.2 of `value-trace`): `a` set to 1, 2
/// and 2 has 3 stores and the values 1 (once) and 2 (twice). The record lists each file with the hash a coverage
/// record gives it, and a value stored in an included file names that file and its line (spec
/// `compiler/value-trace`, "An included file"). Without `QB64RUST_TRACE` nothing is written and the output is that
/// of the build without the option. A second run appends a second record.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn trace_build_writes_a_record() {
    let d = scratch("trace");
    std::fs::write(d.join("inc.bi"), "\nb = 7\n").unwrap();
    let program = "$CONSOLE:ONLY\na = 1\na = 2\na = 2\n'$INCLUDE: 'inc.bi'\nPRINT a; b\nSYSTEM\n";
    assert_eq!(build_and_run(&d, program), " 2  7 \n");
    let exe = build_traced(&d, program, &[]);
    let record = d.join("t.txt");
    let run_it = |with: bool| {
        let mut cmd = unattended(&exe);
        cmd.current_dir(&d).env_remove("QB64RUST_TRACE");
        if with {
            cmd.env("QB64RUST_TRACE", &record);
        }
        let r = run(&mut cmd, None, PROGRAM_LIMIT, "program");
        assert_eq!(r.status.code(), Some(0), "{}", stdout(&r));
        assert_eq!(stdout(&r).replace("\r\n", "\n"), " 2  7 \n");
    };
    run_it(false);
    assert!(!record.exists(), "a run without QB64RUST_TRACE writes no record");
    run_it(true);
    let hash = |bytes: &[u8]| format!("{:016x}", qb64rust_driver::fnv1a64(bytes));
    let one = format!(
        "trace 1\nfile\t0\t{}\tp.bas\nfile\t1\t{}\tinc.bi\n\
         entry\t0\tA\tSINGLE\t-\t3\t0\t2\t0\t1\t2\nvalue\t0\t1\t0\t2\t1\nvalue\t0\t2\t0\t3\t2\n\
         entry\t1\tB\tSINGLE\t-\t1\t0\t1\t0\t7\t7\nvalue\t1\t1\t1\t2\t7\nend\n",
        hash(program.as_bytes()),
        hash(b"\nb = 7\n")
    );
    let read = || text(&std::fs::read(&record).unwrap());
    assert_eq!(read(), one);
    run_it(true);
    assert_eq!(read(), format!("{one}{one}"), "a second run appends a second record");
}

/// `--trace-values` combines with `--coverage` and with `--debug` (spec `compiler/cli`, "With coverage"): each file
/// holds its own record, and the counts are those of the build with `--coverage` alone.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn trace_build_with_coverage_and_debug() {
    let d = scratch("trace-coverage");
    let program = "$CONSOLE:ONLY\na = 1\nIF a THEN a = 2\nPRINT a\nSYSTEM\n";
    std::fs::write(d.join("p.bas"), program).unwrap();
    let exe = d.join("p.exe");
    let counts = d.join("c.txt");
    let counts_of = |args: &[&str]| {
        let mut line = vec!["-q", "-x"];
        line.extend(args);
        line.extend(["p.bas", "-o", exe.to_str().unwrap()]);
        let o = qb64rust_build(&d, &line);
        assert!(o.status.success(), "{}", stdout(&o));
        let _ = std::fs::remove_file(&counts);
        let (out, record) = run_traced(&d, &exe, &[("QB64RUST_COVERAGE", counts.to_str().unwrap())], None, 0);
        assert_eq!(out, " 2 \n");
        (text(&std::fs::read(&counts).unwrap()), record)
    };
    let (alone, none) = counts_of(&["--coverage"]);
    assert!(alone.starts_with("coverage 2\n") && alone.ends_with("end\n"), "{alone}");
    assert_eq!(none, "", "a build without --trace-values writes no record");
    let (both, record) = counts_of(&["--trace-values", "--coverage"]);
    assert_eq!(both, alone);
    assert_eq!(
        trace_entry(&record, "A", "SINGLE", "-"),
        ["2 0 2 0 1 2", "1 0:2 1", "1 0:3 2"]
    );
    assert!(record.starts_with("trace 1\n") && record.ends_with("end\n"), "{record}");
    // A debug build records the same.
    let exe = build_traced(&d, program, &["--debug"]);
    let (out, debug) = run_traced(&d, &exe, &[], None, 0);
    assert_eq!(out, " 2 \n");
    assert_eq!(debug, record);
}

/// The stores by name of a value-trace build (spec `compiler/value-trace`, "The traced variables", "What an entry
/// says", "The stores that are traced" and "A FUNCTION in an index"; task 2.3 of `value-trace`). Each store is
/// recorded once, with the value the place holds after it. A store that a pending error skips is not recorded, and
/// one that `RESUME` runs again is recorded again. The output is that of the build without the option.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn trace_records_stores_by_name() {
    let d = scratch("trace-stores");
    let program = [
        "$CONSOLE:ONLY",
        "TYPE pt",
        "    x AS INTEGER",
        "    y AS INTEGER",
        "    n AS STRING",
        "END TYPE",
        "DIM p AS pt, q AS pt, ships(2) AS pt",
        "DIM x(5) AS LONG, a(3) AS LONG",
        "DIM b AS _BIT * 3, ba(4) AS _BIT * 3",
        "ON ERROR GOTO handler", // line 10
        "FOR i = 1 TO 3: NEXT",
        "c = 1: e = 2: SWAP c, e",
        "x(1) = 5: x(2) = 7",
        "p.x = 4",
        "b = 5",
        "ba(2) = 5",
        "a(1) = 3",
        "a(9) = 5",
        "x(f(1)) = 6",
        "$CHECKING:OFF", // line 20
        "co = 11",
        "$CHECKING:ON",
        "w = 10 \\ dv",
        "INPUT \"\", v1, v$",
        "LINE INPUT l$",
        "READ rd, rs$",
        "DATA 3,abc",
        "t$ = \"hello\": MID$(t$, 1, 1) = \"J\"",
        "ls$ = \"abcd\": LSET ls$ = \"x\"",
        "rs2$ = \"abcd\": RSET rs2$ = \"y\"", // line 30
        "lng& = 77",
        "OPEN \"f.bin\" FOR BINARY AS #1",
        "PUT #1, 1, lng&",
        "GET #1, 1, lg2&",
        "CLOSE #1",
        "DIM m AS _MEM",
        "m = _MEM(lng&)",
        "_MEMGET m, m.OFFSET, mg&",
        "ships(1).x = 9: ships(2).n = \"two\"",
        "q = p", // line 40
        "a% = 1: a$ = \"s\"",
        "SWAP x(1), x(2)",
        "one: two",
        "PRINT c; e; x(1); w; v1; v$; l$; t$",
        "SYSTEM",
        "handler:",
        "IF ERR = 11 THEN dv = 2: RESUME",
        "RESUME NEXT",
        "FUNCTION f (n)",
        "    PRINT \"f called\"", // line 50
        "    f = n",
        "END FUNCTION",
        "SUB one",
        "    i = 1",
        "END SUB",
        "SUB two",
        "    i = 2",
        "END SUB",
        "",
    ]
    .join("\n");
    let input: &[u8] = b"12,hi\nline two\n";
    let said = "f called\n 2  1  7  5  12 hiline twoJello\n";
    // The build without the option.
    std::fs::write(d.join("p.bas"), &program).unwrap();
    let plain = d.join("plain.exe");
    let o = qb64rust_build(&d, &["-q", "-x", "p.bas", "-o", plain.to_str().unwrap()]);
    assert!(o.status.success(), "{}", stdout(&o));
    let r = run(
        unattended(&plain).current_dir(&d),
        Some(input),
        PROGRAM_LIMIT,
        "program",
    );
    assert_eq!(stdout(&r).replace("\r\n", "\n"), said);

    let exe = build_traced(&d, &program, &[]);
    let (out, record) = run_traced(&d, &exe, &[], Some(input), 0);
    assert_eq!(out, said, "the FUNCTION in the index is called once");
    let entry = |name: &str, ty: &str, procedure: &str| trace_entry(&record, name, ty, procedure);
    // A FOR loop: 1, 2, 3 and 4.
    assert_eq!(
        entry("I", "SINGLE", "-"),
        ["4 0 4 0 1 4", "1 0:11 1", "1 0:11 2", "1 0:11 3", "1 0:11 4"]
    );
    // SWAP: both hold 1 and 2.
    assert_eq!(entry("C", "SINGLE", "-"), ["2 0 2 0 1 2", "1 0:12 1", "1 0:12 2"]);
    assert_eq!(entry("E", "SINGLE", "-"), ["2 0 2 0 1 2", "1 0:12 2", "1 0:12 1"]);
    // An array is one entry: 5 and 7, the 6 stored through the FUNCTION's index, and the 7 and 6 that
    // `SWAP x(1), x(2)` leaves in the two elements.
    assert_eq!(
        entry("X()", "LONG", "-"),
        ["5 0 3 0 5 7", "1 0:13 5", "2 0:13 7", "2 0:19 6"]
    );
    // A member path: `P.X` is stored into, `P.Y` is not.
    assert_eq!(entry("P.X", "INTEGER", "-"), ["1 0 1 0 4 4", "1 0:14 4"]);
    assert_eq!(entry("P.Y", "INTEGER", "-"), [""; 0]);
    assert_eq!(entry("SHIPS().X", "INTEGER", "-"), ["1 0 1 0 9 9", "1 0:39 9"]);
    assert_eq!(entry("SHIPS().N", "STRING", "-"), ["1 0 1 0 3 3", "1 0:39 \"two\""]);
    // A `_BIT * 3` holds -3 after 5 is stored, a variable and an element.
    assert_eq!(entry("B", "_BIT * 3", "-"), ["1 0 1 0 -3 -3", "1 0:15 -3"]);
    assert_eq!(entry("BA()", "_BIT * 3", "-"), ["1 0 1 0 -3 -3", "1 0:16 -3"]);
    // `a(9) = 5` raised error 9: it stored nothing and is not counted.
    assert_eq!(entry("A()", "LONG", "-"), ["1 0 1 0 3 3", "1 0:17 3"]);
    // Below `$CHECKING:OFF`.
    assert_eq!(entry("CO", "SINGLE", "-"), ["1 0 1 0 11 11", "1 0:21 11"]);
    // `w = 10 \ dv` stored 0 with the error pending, and 5 when `RESUME` ran it again.
    assert_eq!(entry("W", "SINGLE", "-"), ["2 0 2 0 0 5", "1 0:23 0", "1 0:23 5"]);
    // INPUT, LINE INPUT and READ.
    assert_eq!(entry("V1", "SINGLE", "-"), ["1 0 1 0 12 12", "1 0:24 12"]);
    assert_eq!(entry("V", "STRING", "-"), ["1 0 1 0 2 2", "1 0:24 \"hi\""]);
    assert_eq!(entry("L", "STRING", "-"), ["1 0 1 0 8 8", "1 0:25 \"line two\""]);
    assert_eq!(entry("RD", "SINGLE", "-"), ["1 0 1 0 3 3", "1 0:26 3"]);
    assert_eq!(entry("RS", "STRING", "-"), ["1 0 1 0 3 3", "1 0:26 \"abc\""]);
    // MID$ as a statement, LSET and RSET.
    assert_eq!(
        entry("T", "STRING", "-"),
        ["2 0 2 0 5 5", "1 0:28 \"hello\"", "1 0:28 \"Jello\""]
    );
    assert_eq!(
        entry("LS", "STRING", "-"),
        ["2 0 2 0 4 4", "1 0:29 \"abcd\"", "1 0:29 \"x   \""]
    );
    assert_eq!(
        entry("RS2", "STRING", "-"),
        ["2 0 2 0 4 4", "1 0:30 \"abcd\"", "1 0:30 \"   y\""]
    );
    // GET # and _MEMGET into a variable.
    assert_eq!(entry("LG2", "LONG", "-"), ["1 0 1 0 77 77", "1 0:34 77"]);
    assert_eq!(entry("MG", "LONG", "-"), ["1 0 1 0 77 77", "1 0:38 77"]);
    // A copy of a whole user type: each scalar member.
    assert_eq!(entry("Q.X", "INTEGER", "-"), ["1 0 1 0 4 4", "1 0:40 4"]);
    assert_eq!(entry("Q.Y", "INTEGER", "-"), ["1 0 1 0 0 0", "1 0:40 0"]);
    assert_eq!(entry("Q.N", "STRING", "-"), ["1 0 1 0 0 0", "1 0:40 \"\""]);
    // One name, two types; two procedures, one name.
    assert_eq!(entry("A", "INTEGER", "-"), ["1 0 1 0 1 1", "1 0:41 1"]);
    assert_eq!(entry("A", "STRING", "-"), ["1 0 1 0 1 1", "1 0:41 \"s\""]);
    assert_eq!(entry("I", "SINGLE", "ONE"), ["1 0 1 0 1 1", "1 0:54 1"]);
    assert_eq!(entry("I", "SINGLE", "TWO"), ["1 0 1 0 2 2", "1 0:57 2"]);
    // The store of the whole `_MEM` is listed, not traced.
    assert_eq!(trace_lines(&record, "untraced"), ["0 37 1 whole value M -"]);
}

/// The arguments passed by reference (spec `compiler/value-trace`, "A variable passed by reference" and "An array
/// passed by reference"; task 2.4 of `value-trace`): a variable is read after the statement and recorded when it
/// changed, in a `CALL` and in an expression; an array gets an alias to the parameter.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn trace_records_arguments_by_reference() {
    let d = scratch("trace-by-reference");
    let program = [
        "$CONSOLE:ONLY",
        "TYPE pt",
        "    x AS INTEGER",
        "    v(2) AS INTEGER",
        "END TYPE",
        "DIM grid(3), p AS pt",
        "k = 4",
        "CALL inc(k)",
        "m = 4",
        "FOR j = 1 TO 1000: CALL show(m): NEXT", // line 10
        "fill grid()",
        "inc grid(2)",
        "t = 3",
        "z = twice(t) + 1",
        "IF twice(t) > 100 THEN PRINT \"no\"",
        "move p",
        "PRINT k; m; grid(1); grid(2); t; z; p.x",
        "SYSTEM",
        "SUB inc (n)",
        "    n = n + 1", // line 20
        "END SUB",
        "SUB show (n)",
        "    IF n <> 4 THEN PRINT n",
        "END SUB",
        "SUB fill (a())",
        "    a(1) = 7",
        "END SUB",
        "FUNCTION twice (n)",
        "    n = n * 2",
        "    twice = n", // line 30
        "END FUNCTION",
        "SUB move (q AS pt)",
        "    q.x = 8",
        "END SUB",
        "",
    ]
    .join("\n");
    assert_eq!(build_and_run(&d, &program), " 5  4  7  1  12  7  8 \n");
    let exe = build_traced(&d, &program, &[]);
    let (out, record) = run_traced(&d, &exe, &[], None, 0);
    assert_eq!(out, " 5  4  7  1  12  7  8 \n");
    let entry = |name: &str, ty: &str, procedure: &str| trace_entry(&record, name, ty, procedure);
    // A SUB that changes its argument: one store, one after-call record.
    assert_eq!(entry("K", "SINGLE", "-"), ["1 1 2 0 4 5", "1 0:7 4", "1 0:8 5"]);
    assert_eq!(entry("N", "SINGLE", "INC"), ["2 0 2 0 1 5", "1 0:20 5", "1 0:20 1"]);
    // A SUB that leaves its argument alone, 1000 times.
    assert_eq!(entry("M", "SINGLE", "-"), ["1 0 1 0 4 4", "1 0:9 4"]);
    // An array passed to a SUB, and an element passed to one: aliases, and nothing read after the call.
    assert_eq!(entry("A()", "SINGLE", "FILL"), ["1 0 1 0 7 7", "1 0:26 7"]);
    assert_eq!(entry("GRID()", "SINGLE", "-"), [""; 0]);
    // A FUNCTION that changes its argument inside an expression, and inside a condition.
    assert_eq!(
        entry("T", "SINGLE", "-"),
        ["1 2 3 0 3 12", "1 0:13 3", "1 0:14 6", "1 0:15 12"]
    );
    // A variable of a user type: its scalar members are read after the call, its member array gets an alias.
    assert_eq!(entry("P.X", "INTEGER", "-"), ["0 1 1 0 8 8", "1 0:16 8"]);
    assert_eq!(entry("Q.X", "INTEGER", "MOVE"), ["1 0 1 0 8 8", "1 0:33 8"]);
    assert_eq!(
        trace_lines(&record, "alias"),
        [
            "0 11 1 GRID() - FILL A()",
            "0 12 1 GRID() - INC N",
            "0 16 1 P.V() - MOVE Q.V()"
        ]
    );
}

/// The stores that are counted and not traced (spec `compiler/value-trace`, "Stores at an address" and "Bulk
/// stores"; task 2.5 of `value-trace`): a store at an address has no name, a bulk store names its array. A copy
/// of a whole array and a file read into one are traced by value, so they are not among them.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn trace_counts_untraced_stores() {
    let d = scratch("trace-untraced");
    let program = [
        "$SCREENHIDE",
        "SCREEN 13",
        "DIM g%(100)",
        "DIM m AS _MEM",
        "v& = 1",
        "m = _MEM(v&)",
        "POKE 100, 7: POKE 100, 7",
        "_MEMPUT m, m.OFFSET, 5 AS LONG",
        "GET (0, 0)-(3, 3), g%",
        "REDIM c(3), d(3)", // line 10
        "d(1) = 6",
        "OPEN \"f.bin\" FOR BINARY AS #1",
        "PUT #1, 1, g%()",
        "GET #1, 1, g%()",
        "CLOSE #1",
        "work c(), d()",
        "SYSTEM",
        "SUB work (b(), a())",
        "    b() = a()",
        "    ERASE b", // line 20
        "    REDIM b(5)",
        "END SUB",
        "",
    ]
    .join("\n");
    let exe = build_traced(&d, &program, &[]);
    let (_, record) = run_traced(&d, &exe, &[], None, 0);
    assert_eq!(
        trace_lines(&record, "untraced"),
        [
            "0 6 1 whole value M -",
            "0 7 2 POKE - -",
            "0 8 1 _MEMPUT - -",
            "0 9 1 GET - -",
            "0 10 1 REDIM C() -",
            "0 10 1 REDIM D() -",
            "0 20 1 ERASE B() WORK",
            "0 21 1 REDIM B() WORK",
        ]
    );
    // `b() = a()` recorded the four elements it copied; `ERASE` and `REDIM` gave `B()` no value.
    assert_eq!(
        trace_entry(&record, "B()", "SINGLE", "WORK"),
        ["4 0 2 0 0 6", "3 0:19 0", "1 0:19 6"]
    );
    // `GET #1, 1, g%()` recorded the 101 elements it read; `PUT #` stores nothing.
    let g = trace_entry(&record, "G()", "INTEGER", "-");
    assert!(g[0].starts_with("101 0 "), "{g:?}");
    // The store at an address gave `V` no value.
    assert_eq!(trace_entry(&record, "V", "LONG", "-"), ["1 0 1 0 1 1", "1 0:5 1"]);
    assert_eq!(
        trace_lines(&record, "alias"),
        ["0 16 1 C() - WORK B()", "0 16 1 D() - WORK A()"]
    );
}

/// The stores that write many elements at once and bring new values are recorded element by element (spec
/// `compiler/value-trace`, "Bulk stores that are traced" and "The strings of a FIELD"): a copy of a whole array,
/// `_ARRAYCOPY` of one dimension, `GET #` and `_MEMGET` into a whole array, a member array inside a copy of a
/// whole user type, and a copy of a type that owns `_DYNAMIC` member arrays through an index. The strings of a
/// `FIELD` are read again after `FIELD` and after `GET #` into the record buffer. The output is that of the build
/// without the option.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn trace_records_bulk_stores() {
    let d = scratch("trace-bulk");
    let program = [
        "$CONSOLE:ONLY",
        "$UNSTABLE:TYPEFIELDS",
        "TYPE pt",
        "    x AS INTEGER",
        "    v(2) AS LONG",
        "END TYPE",
        "TYPE own",
        "    n AS INTEGER",
        "    d(1) _DYNAMIC AS LONG",
        "END TYPE", // line 10
        "DIM a(3) AS LONG, b(3) AS LONG, c(5) AS LONG",
        "DIM p AS pt, q AS pt",
        "DIM f(3) AS INTEGER, g(3) AS INTEGER",
        "DIM o(2) AS own, one AS own",
        "DIM bits(3) AS _BIT * 3, bits2(3) AS _BIT * 3",
        "a(0) = 10: a(1) = 11: a(2) = 12: a(3) = 13",
        "b() = a()",
        "_ARRAYCOPY a(1 TO 2) TO c(4)",
        "p.x = 1: p.v(0) = 5: p.v(2) = 7",
        "q = p", // line 20
        "OPEN \"f.bin\" FOR BINARY AS #1",
        "PUT #1, 1, a()",
        "GET #1, 1, f()",
        "CLOSE #1",
        "DIM m AS _MEM",
        "m = _MEM(f())",
        "_MEMGET m, m.OFFSET, g()",
        "one.n = 3",
        "i = 1",
        "o(f1(i)) = one", // line 30
        "bits(1) = 5",
        "bits2() = bits()",
        "OPEN \"r.dat\" FOR RANDOM AS #2 LEN = 8",
        "FIELD #2, 4 AS fa$, 4 AS fb$",
        "LSET fa$ = \"abcd\": LSET fb$ = \"wxyz\"",
        "PUT #2, 1",
        "LSET fa$ = \"1234\": LSET fb$ = \"5678\"",
        "PUT #2, 2",
        "GET #2, 1",
        "PRINT fa$; fb$", // line 40
        "CLOSE #2",
        "PRINT b(3); c(4); c(5); q.v(2); g(0); o(1).n",
        "DIM fl(1) AS _FLOAT, fl2(1) AS _FLOAT",
        "fl(0) = 1.5: fl(1) = 2.5",
        "fl2() = fl()",
        "ON ERROR GOTO handler",
        "DIM oa(2) AS own, ob(1) AS own",
        "oa(0).n = 7: oa(1).n = 8",
        "ob() = oa()",
        "SYSTEM", // line 50
        "handler:",
        "RESUME NEXT",
        "FUNCTION f1 (n)",
        "    PRINT \"f1 called\"",
        "    f1 = n",
        "END FUNCTION",
        "",
    ]
    .join("\n");
    // The copy of line 30 finds its target once for each of its three parts, in the build without the option too.
    let said = "f1 called\nf1 called\nf1 called\nabcdwxyz\n 13  11  12  7  10  3 \n";
    assert_eq!(build_and_run(&d, &program), said);
    let _ = std::fs::remove_file(d.join("f.bin"));
    let _ = std::fs::remove_file(d.join("r.dat"));
    let exe = build_traced(&d, &program, &[]);
    let (out, record) = run_traced(&d, &exe, &[], None, 0);
    assert_eq!(
        out, said,
        "the FUNCTION in the index of the copy's target is called as often"
    );
    let entry = |name: &str, ty: &str| trace_entry(&record, name, ty, "-");
    // A copy of a whole array: every element of the target.
    assert_eq!(
        entry("B()", "LONG"),
        ["4 0 4 0 10 13", "1 0:17 10", "1 0:17 11", "1 0:17 12", "1 0:17 13"]
    );
    // A packed `_BIT` array is read element by element too.
    assert_eq!(entry("BITS2()", "_BIT * 3"), ["4 0 2 0 -3 0", "3 0:32 0", "1 0:32 -3"]);
    // `_ARRAYCOPY` of one dimension: the two elements it wrote, and not the rest of the target.
    assert_eq!(entry("C()", "LONG"), ["2 0 2 0 11 12", "1 0:18 11", "1 0:18 12"]);
    // A member array inside a copy of a whole user type.
    assert_eq!(entry("Q.X", "INTEGER"), ["1 0 1 0 1 1", "1 0:20 1"]);
    assert_eq!(
        entry("Q.V()", "LONG"),
        ["3 0 3 0 0 7", "1 0:20 5", "1 0:20 0", "1 0:20 7"]
    );
    // `GET #` and `_MEMGET` into a whole array: the four LONGs' bytes read as INTEGERs.
    assert_eq!(
        entry("F()", "INTEGER"),
        ["4 0 3 0 0 11", "1 0:23 10", "2 0:23 0", "1 0:23 11"]
    );
    assert_eq!(
        entry("G()", "INTEGER"),
        ["4 0 3 0 0 11", "1 0:27 10", "2 0:27 0", "1 0:27 11"]
    );
    // A copy of a type that owns a `_DYNAMIC` member array, into an element: its number is recorded through the
    // address the copy held, and the `_DYNAMIC` member array is counted.
    assert_eq!(entry("O().N", "INTEGER"), ["1 0 1 0 3 3", "1 0:30 3"]);
    // The strings of a FIELD: NUL bytes after `FIELD`, the two `LSET`s as stores, and the record `GET #` read.
    assert_eq!(
        entry("FA", "STRING"),
        [
            "2 2 3 0 4 4",
            "1 0:34 \"\\u0000\\u0000\\u0000\\u0000\"",
            "2 0:35 \"abcd\"",
            "1 0:37 \"1234\""
        ]
    );
    // `_FLOAT` elements of an array variable are 16 bytes apart, not the 32 of their size.
    assert_eq!(
        entry("FL2()", "_FLOAT"),
        ["2 0 2 0 1.5 2.5", "1 0:45 1.5", "1 0:45 2.5"]
    );
    // A copy of an array of an owner type with other bounds raises error 9 and is still made: it is recorded.
    assert_eq!(entry("OB().N", "INTEGER"), ["2 0 2 0 7 8", "1 0:49 7", "1 0:49 8"]);
    assert_eq!(
        trace_lines(&record, "untraced"),
        [
            "0 26 1 whole value M -",
            "0 30 1 TYPE copy O().D() -",
            "0 49 1 OB() = OA() OB().D() -"
        ]
    );
}

/// The values kept (spec `compiler/value-trace`, "The values kept" and "The range of an entry"; task 3.1 of
/// `value-trace`): an entry at its limit keeps counting its stores and its range and marks itself as cut; a
/// `SINGLE`'s text reads back as the `SINGLE`; a NaN leaves the range as it is; a tab, a line end and a quote in a
/// string do not break its line; a string above 200 bytes is cut to them, with its length and its hash beside it.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn trace_keeps_values_to_a_limit() {
    let d = scratch("trace-values");
    let program = [
        "$CONSOLE:ONLY",
        "FOR i = 1 TO 1000: NEXT",
        "s! = 0.1",
        "d# = 1: d# = zero# / zero#: d# = 3",
        "t$ = \"a\" + CHR$(9) + \"b\" + CHR$(10) + CHR$(34) + CHR$(200)",
        "long$ = STRING$(300, \"y\")",
        "big$ = STRING$(5000, \"x\"): big$ = STRING$(4999, \"x\") + \"z\"",
        "u~&& = 18446744073709551615",
        "f## = 0.1",
        "n%% = -128", // line 10
        "SYSTEM",
        "",
    ]
    .join("\n");
    let exe = build_traced(&d, &program, &[]);
    let (_, record) = run_traced(&d, &exe, &[("QB64RUST_TRACE_LIMIT", "10")], None, 0);
    let entry = |name: &str, ty: &str| trace_entry(&record, name, ty, "-");
    // The limit, and a range past it.
    let i = entry("I", "SINGLE");
    assert_eq!(i[0], "1001 0 10 1 1 1001");
    assert_eq!(i.len(), 11);
    assert_eq!(i[10], "1 0:2 10");
    // A SINGLE: nine digits, which read back as the SINGLE 0.1 and not as the DOUBLE 0.1.
    let s = entry("S", "SINGLE");
    assert_eq!(s, ["1 0 1 0 0.100000001 0.100000001", "1 0:3 0.100000001"]);
    let read: f32 = "0.100000001".parse().unwrap();
    assert_eq!(read, 0.1f32);
    // A NaN is a value and leaves the range as it is.
    let nan = entry("D", "DOUBLE");
    assert_eq!(nan[0], "3 0 3 0 1 3");
    assert!(nan[2].starts_with("1 0:4 ") && nan[2].contains("nan"), "{nan:?}");
    // A string: a JSON string of ASCII.
    assert_eq!(
        entry("T", "STRING"),
        ["1 0 1 0 6 6", "1 0:5 \"a\\u0009b\\u000a\\\"\\u00c8\""]
    );
    // Above 200 bytes: the first 200, the length and the FNV-1a 64 hash of all the bytes. Above 4096 the key is the
    // length and the hash, which tells the two values of `big$` apart; the hash does the same in the record, where
    // their first 200 bytes are alike.
    let hash = |bytes: &[u8]| format!("{:016x}", qb64rust_driver::fnv1a64(bytes));
    let y200 = format!("\"{}\"", "y".repeat(200));
    let y300 = hash("y".repeat(300).as_bytes());
    assert_eq!(
        entry("LONG", "STRING"),
        ["1 0 1 0 300 300".to_string(), format!("1 0:6 {y200} 300 {y300}")]
    );
    let x200 = format!("\"{}\"", "x".repeat(200));
    let (x5000, x4999z) = (
        hash("x".repeat(5000).as_bytes()),
        hash(format!("{}z", "x".repeat(4999)).as_bytes()),
    );
    assert_eq!(
        entry("BIG", "STRING"),
        [
            "2 0 2 0 5000 5000".to_string(),
            format!("1 0:7 {x200} 5000 {x5000}"),
            format!("1 0:7 {x200} 5000 {x4999z}")
        ]
    );
    // The widest integer, a _FLOAT and the narrowest integer.
    assert_eq!(
        entry("U", "_UNSIGNED _INTEGER64"),
        [
            "1 0 1 0 18446744073709551615 18446744073709551615",
            "1 0:8 18446744073709551615"
        ]
    );
    let f = entry("F", "_FLOAT");
    assert!(f[1].starts_with("1 0:9 0.1000000000000000"), "{f:?}");
    assert_eq!(entry("N", "_BYTE"), ["1 0 1 0 -128 -128", "1 0:10 -128"]);
    // Without the variable the limit is 256.
    let (_, record) = run_traced(&d, &exe, &[], None, 0);
    assert_eq!(trace_entry(&record, "I", "SINGLE", "-")[0], "1001 0 256 1 1 1001");
}

/// A value-trace build that stops at a runtime error reports the error as the build without the option does, and
/// its record is still written (spec `compiler/value-trace`, "A runtime error"; task 3.2 of `value-trace`).
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn trace_record_at_a_runtime_error() {
    let d = scratch("trace-error");
    let program = "$CONSOLE:ONLY\na = 1\nDIM x(3)\nx(9) = 5\nPRINT \"not reached\"\n";
    std::fs::write(d.join("p.bas"), program).unwrap();
    let plain = d.join("plain.exe");
    let o = qb64rust_build(&d, &["-q", "-x", "p.bas", "-o", plain.to_str().unwrap()]);
    assert!(o.status.success(), "{}", stdout(&o));
    let expected = run(unattended(&plain).current_dir(&d), None, PROGRAM_LIMIT, "program");
    assert_eq!(expected.status.code(), Some(1));
    let said = text(&expected.stderr);
    assert!(said.contains("Line: 4"), "{said}");

    let exe = build_traced(&d, program, &[]);
    let record = d.join("t.txt");
    let r = run(
        unattended(&exe).current_dir(&d).env("QB64RUST_TRACE", &record),
        None,
        PROGRAM_LIMIT,
        "program",
    );
    assert_eq!(r.status.code(), Some(1));
    assert_eq!(text(&r.stderr), said);
    assert_eq!(r.stdout, expected.stdout);
    let record = text(&std::fs::read(&record).unwrap());
    assert_eq!(trace_entry(&record, "A", "SINGLE", "-"), ["1 0 1 0 1 1", "1 0:2 1"]);
    assert_eq!(trace_entry(&record, "X()", "SINGLE", "-"), [""; 0]);
    assert!(record.ends_with("end\n"), "{record}");
}

/// The window of a value-trace build closed while the program stores in a loop: the program ends as the build
/// without the option does, and its record is whole (spec `compiler/value-trace`, "The window closed during a
/// loop"; design D3 of `value-trace`, "Threads"). The window is closed as a person closes it, by its close message.
#[test]
#[ignore = "needs the QB64pe reference clone"]
#[cfg(windows)]
fn trace_record_when_the_window_is_closed() {
    let d = scratch("trace-window");
    let program = "DO\n    i = i + 1\n    IF i > 100 THEN i = 0\nLOOP\n";
    std::fs::write(d.join("p.bas"), program).unwrap();
    let plain = d.join("plain.exe");
    let o = qb64rust_build(&d, &["-q", "-x", "p.bas", "-o", plain.to_str().unwrap()]);
    assert!(o.status.success(), "{}", stdout(&o));
    let exe = build_traced(&d, program, &[]);
    let record = d.join("t.txt");
    // Starts the program, closes its window once it has one, and gives its exit code.
    let closed = |exe: &Path| {
        let mut child = unattended(exe)
            .current_dir(&d)
            .env("QB64RUST_TRACE", &record)
            .spawn()
            .unwrap();
        // Sent again until the program ends: in the suites VM a close sent soon after the window appears was lost
        // now and then, also by the build without the option (the merges of 2026-11-07 and 2026-11-13).
        let close = format!(
            "$p = Get-Process -Id {}; while (-not $p.MainWindowHandle) {{ Start-Sleep -Milliseconds 100; \
             $p.Refresh() }}; Start-Sleep -Milliseconds 500; $n = 0; \
             while (-not $p.HasExited -and $n -lt 60) {{ [void]$p.CloseMainWindow(); $n++; \
             [void]$p.WaitForExit(500) }}",
            child.id()
        );
        let o = run(
            Command::new("powershell").args(["-NoProfile", "-Command", &close]),
            None,
            PROGRAM_LIMIT,
            "closing the window",
        );
        assert!(o.status.success(), "{}", text(&o.stderr));
        let deadline = std::time::Instant::now() + PROGRAM_LIMIT;
        loop {
            if let Some(status) = child.try_wait().unwrap() {
                return status.code();
            }
            if std::time::Instant::now() > deadline {
                let _ = child.kill();
                panic!("the program did not end after its window was closed");
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    };
    let expected = closed(&plain);
    assert!(!record.exists(), "the build without the option writes no record");
    assert_eq!(closed(&exe), expected);
    let record = text(&std::fs::read(&record).unwrap());
    assert!(record.starts_with("trace 1\n") && record.ends_with("end\n"), "{record}");
    let i = trace_entry(&record, "I", "SINGLE", "-");
    // 0 to 101: every value of the loop, once it has gone round.
    assert_eq!(i.len(), 103, "{}", i[0]);
    assert!(i[0].ends_with(" 0 102 0 0 101"), "{}", i[0]);
}

/// `a IMP b IMP c` is `(a IMP b) IMP c` (`DIVERGENCES-QB64PE.md` D-005: the old compiler computes `5 OR 3 OR 0`, 7, so this
/// cannot be a recorded corpus program).
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn imp_chain_is_left_to_right() {
    let d = scratch("imp-chain");
    let program = "$CONSOLE:ONLY\nPRINT 5 IMP 3 IMP 0\na = 5: b = 3: c = 0\nPRINT a IMP b IMP c\nSYSTEM\n";
    assert_eq!(build_and_run(&d, program), " 4 \n 4 \n");
}

/// The smallest LONG or `_INTEGER64` divided by -1 raises error 6, and `MOD -1` gives 0 (`DIVERGENCES-QB64PE.md` D-006: the
/// old program crashes).
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn smallest_integer_divided_by_minus_one() {
    let d = scratch("min-div");
    let program = "$CONSOLE:ONLY\nON ERROR GOTO h\nl& = -2147483648: m& = -1\nPRINT l& \\ m&\nPRINT l& MOD m&\n\
                   q&& = -9223372036854775808: r&& = -1\nPRINT q&& \\ r&&\nPRINT q&& MOD r&&\n\
                   PRINT 7 \\ m&; -7 MOD m&; l& \\ 2\nSYSTEM\nh:\nPRINT \"[handler\"; ERR; \"]\"\nRESUME NEXT\n";
    assert_eq!(
        build_and_run_tracing(&d, program, "D-006\n"),
        "[handler 6 ]\n 0 \n[handler 6 ]\n 0 \n-7  0 -1073741824 \n"
    );
}

/// A FUNCTION in a bound of a `REDIM` that gives the same array new bounds or erases it (`DIVERGENCES-QB64PE.md` D-018:
/// the old compiler takes the old block before the bounds and frees it twice, ending the program with no output,
/// `verification\v34_d`). Here the old block is taken after the bounds: plain `REDIM` gives new elements,
/// `_PRESERVE` keeps the FUNCTION's elements by flat position and `_RETAIN` by their indexes.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn redim_with_a_bound_that_redims() {
    let d = scratch("redim-bound");
    let program = "$CONSOLE:ONLY\nREDIM SHARED z(1 TO 3) AS LONG\n\
                   z(3) = 3: REDIM z(2 TO shrinkz) AS LONG: PRINT LBOUND(z); UBOUND(z); z(2); z(3)\n\
                   z(3) = 3: REDIM _PRESERVE z(2 TO shrinkz) AS LONG: PRINT z(2); z(3)\n\
                   z(3) = 3: REDIM _RETAIN z(2 TO shrinkz) AS LONG: PRINT z(2); z(3)\n\
                   z(3) = 3: REDIM _RETAIN z(2 TO erasez) AS LONG: PRINT LBOUND(z); UBOUND(z); z(2); z(3)\n\
                   SYSTEM\nFUNCTION shrinkz\nREDIM z(1 TO 2) AS LONG\nz(2) = 20\nshrinkz = 3\nEND FUNCTION\n\
                   FUNCTION erasez\nERASE z\nerasez = 3\nEND FUNCTION\n";
    assert_eq!(
        build_and_run_tracing(&d, program, "D-018\n"),
        " 2  3  0  0 \n 0  20 \n 20  0 \n 2  3  0  0 \n"
    );
}

/// `GET` of a whole array whose type has a dynamic member array, into an element whose member has other bounds and
/// fewer elements than declared, raises error 9, reads the rest and keeps that member as it was (`DIVERGENCES-QB64PE.md`
/// D-019: the old compiler writes the declared bytes past the member's block, `verification\v35_e_dyn_statements`
/// 6., `v38_b` 4.).
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn get_into_a_dynamic_member_with_other_bounds() {
    let d = scratch("get-dyn-bounds");
    let program = "$CONSOLE:ONLY\n$UNSTABLE:TYPEFIELDS\nTYPE t\na AS INTEGER\nv(1) _DYNAMIC AS LONG\nEND TYPE\n\
                   ON ERROR GOTO trap\nREDIM p(1) AS t\np(0).a = 1: p(0).v(0) = 10: p(0).v(1) = 11: p(1).a = 2\n\
                   OPEN \"g.bin\" FOR BINARY AS #1\nPUT #1, 1, p()\nREDIM q(1) AS t\n\
                   REDIM q(0).v(5 TO 5) AS LONG: q(0).v(5) = 5\nGET #1, 1, q()\nCLOSE #1\n\
                   PRINT q(0).a; LBOUND(q(0).v); UBOUND(q(0).v); q(0).v(5); q(1).a\nSYSTEM\n\
                   trap:\nPRINT \"[\"; ERR; \"]\";\nRESUME NEXT\n";
    assert_eq!(build_and_run_tracing(&d, program, "D-019\n"), "[ 9 ] 1  5  5  5  2 \n");
}

/// A `REDIM` of a dynamic member array to more than memory holds ends the program with "Out of memory"
/// (`DIVERGENCES-QB64PE.md` D-020: the old compiler's size overflows unchecked, `verification\v35_g3_dyn_bound_too_large`).
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn redim_of_a_dynamic_member_too_large() {
    let d = scratch("dyn-too-large");
    let program = "$CONSOLE:ONLY\n$UNSTABLE:TYPEFIELDS\nTYPE t\nv(1) _DYNAMIC AS _INTEGER64\nEND TYPE\n\
                   ON ERROR GOTO trap\nDIM x AS t\nDIM hi AS _INTEGER64: hi = 2147483647\n\
                   REDIM x.v(0 TO hi, 0 TO hi) AS _INTEGER64\nPRINT \"not reached\"\nSYSTEM\n\
                   trap:\nPRINT \"[\"; ERR; \"]\";\nRESUME NEXT\n";
    // "Out of memory" goes to stderr; the handler is not called and the program stops there.
    assert_eq!(build_and_run_tracing(&d, program, "D-020\nD-012\n"), "");
}

/// `_MEM` of a dynamic member array that is not allocated, and `GET` of a whole array of its type into an erased
/// array, raise error 9 and go on (`DIVERGENCES-QB64PE.md` D-021: the old program crashes, or ends with "Out of memory",
/// `verification\v35_x66`, `x67`).
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn dynamic_member_not_allocated_in_mem_and_get() {
    let d = scratch("dyn-not-allocated");
    let program = "$CONSOLE:ONLY\n$UNSTABLE:TYPEFIELDS\nTYPE t\na AS INTEGER\nv(1) _DYNAMIC AS LONG\nEND TYPE\n\
                   ON ERROR GOTO trap\nDIM x AS t\nDIM m AS _MEM\nERASE x.v\nm = _MEM(x.v())\n\
                   PRINT \"mem\"; _MEMEXISTS(m)\nREDIM p(1) AS t\nOPEN \"g.bin\" FOR BINARY AS #1\nPUT #1, 1, p()\n\
                   ERASE p\nGET #1, 1, p()\nCLOSE #1\nPRINT \"get\"\nSYSTEM\n\
                   trap:\nPRINT \"[\"; ERR; \"]\";\nRESUME NEXT\n";
    // The `GET` into the erased whole array is row 7's (D-042, `fixes-switch`): error 9 before anything is read.
    assert_eq!(
        build_and_run_tracing(&d, program, "D-021\nD-042\n"),
        "[ 9 ]mem 0 \n[ 9 ]get\n"
    );
}

/// D-003 and D-004 differ from the old compiler only in a program that goes on after the error: with no handler and
/// `QB64PE_NOPROMPT=y` the error ends the program, with exit code 1 where the old one exits 0, and the trace names
/// only D-012; with `continue` the program goes on and the trace names both.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn an_error_that_ends_the_program_traces_only_d012() {
    let d = scratch("trace-ends");
    let program = "$CONSOLE:ONLY\nTYPE t\nm AS LONG\nEND TYPE\nDIM a(3) AS t\nPRINT \"before\"\nRETURN back\nback:\n\
                   a(9).m = 5\nPRINT \"after\"\nSYSTEM\n";
    let exe = build_for_errors(&d, program);
    for (noprompt, rows, output, code) in [
        ("y", "D-012\n", "before\n", 1),
        ("continue", "D-003\nD-004\n", "before\nafter\n", 0),
    ] {
        let (run, taken) = run_with_noprompt(&d, &exe, noprompt);
        assert_eq!(stdout(&run).replace("\r\n", "\n"), output, "QB64PE_NOPROMPT={noprompt}");
        assert_eq!(taken, rows, "QB64PE_NOPROMPT={noprompt}");
        assert_eq!(run.status.code(), Some(code), "QB64PE_NOPROMPT={noprompt}");
    }
}

/// Builds `program` as `p.bas` in `d` and returns its executable.
fn build_for_errors(d: &Path, program: &str) -> PathBuf {
    std::fs::write(d.join("p.bas"), program).unwrap();
    let exe = d.join("p.exe");
    let o = qb64rust_build(d, &["-q", "-x", "p.bas", "-o", exe.to_str().unwrap()]);
    assert!(o.status.success(), "{}", stdout(&o));
    exe
}

/// Runs `exe` in `d` with `QB64PE_NOPROMPT=noprompt` and the run-time trace on; its output and the trace's rows,
/// without carriage returns.
fn run_with_noprompt(d: &Path, exe: &Path, noprompt: &str) -> (Output, String) {
    let trace = d.join("divergences.txt");
    let _ = std::fs::remove_file(&trace);
    let run = run(
        unattended(exe)
            .current_dir(d)
            .env("QB64PE_NOPROMPT", noprompt)
            .env("QB64RUST_DIVERGENCES", &trace),
        None,
        PROGRAM_LIMIT,
        "program",
    );
    // The trace's rows are ASCII: one character per byte.
    let rows = std::fs::read(&trace).unwrap_or_default();
    let taken = rows.iter().filter(|&&b| b != b'\r').map(|&b| char::from(b)).collect();
    (run, taken)
}

#[expect(clippy::disallowed_methods, reason = "the program's own messages")]
fn stderr(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).replace("\r\n", "\n")
}

const ERROR_5: &str = "$CONSOLE:ONLY\nPRINT \"before\"\nERROR 5\nSYSTEM\n";

/// Spec `language/error-handling`, "The exit code of a program ended by an error", scenarios "No handler" and "The
/// trace": the program prints the old compiler's message on stderr and exits with code 1 (`DIVERGENCES-QB64PE.md`
/// D-012, where the old one exits 0), and the trace names D-012.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn an_untrapped_error_exits_with_1() {
    let d = scratch("d012-no-handler");
    let exe = build_for_errors(&d, ERROR_5);
    let (run, taken) = run_with_noprompt(&d, &exe, "y");
    assert_eq!(stdout(&run).replace("\r\n", "\n"), "before\n");
    let err = stderr(&run);
    assert!(
        err.contains("Runtime error: Line: 3 (in main module)\nIllegal function call"),
        "{err}"
    );
    assert_eq!(run.status.code(), Some(1));
    assert_eq!(taken, "D-012\n");
}

/// The same spec, "A critical error": a failed `_ASSERT` ends the program with code 1 and traces D-012.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn a_critical_error_exits_with_1() {
    let d = scratch("d012-critical");
    let exe = build_for_errors(&d, "$CONSOLE:ONLY\n$ASSERTS\n_ASSERT 0\nSYSTEM\n");
    let (run, taken) = run_with_noprompt(&d, &exe, "y");
    let err = stderr(&run);
    assert!(err.contains("_ASSERT failed"), "{err}");
    assert_eq!(run.status.code(), Some(1));
    assert_eq!(taken, "D-012\n");
}

/// The same spec, "Going on after the error" and "The trace": with `QB64PE_NOPROMPT=continue` the program prints the
/// message, goes on to `SYSTEM` and exits with code 0, and the trace does not name D-012.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn going_on_after_an_error_exits_with_0() {
    let d = scratch("d012-continue");
    let exe = build_for_errors(&d, ERROR_5);
    let (run, taken) = run_with_noprompt(&d, &exe, "continue");
    assert!(stderr(&run).contains("Illegal function call"), "{}", stderr(&run));
    assert_eq!(run.status.code(), Some(0));
    assert_eq!(taken, "");
}

/// The same spec, "A trapped error": a handler that does `RESUME NEXT`, then the program runs off its last line and
/// exits with code 0.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn a_trapped_error_exits_with_0() {
    let d = scratch("d012-trapped");
    let exe = build_for_errors(
        &d,
        "$CONSOLE:ONLY\nON ERROR GOTO h\nGOTO main\nh:\nPRINT \"ERR\"; ERR\nRESUME NEXT\nmain:\nERROR 5\nPRINT \"after\"\n",
    );
    let (run, taken) = run_with_noprompt(&d, &exe, "y");
    assert!(
        stdout(&run).replace("\r\n", "\n").starts_with("ERR 5 \nafter\n"),
        "{}",
        stdout(&run)
    );
    assert_eq!(run.status.code(), Some(0));
    assert_eq!(taken, "");
}

/// `GET` of a whole array whose type has a dynamic member array unpacks the statement's buffer whatever its read
/// raised, as the old compiler does; where that statement never read, the buffer holds zeros (`DIVERGENCES-QB64PE.md`
/// D-021: the old program reads memory nobody wrote, which gave other values on each run, `verification\v38_a`).
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn get_after_a_failed_read_unpacks_zeros() {
    let d = scratch("get-failed-read");
    let program = "$CONSOLE:ONLY\n$UNSTABLE:TYPEFIELDS\nTYPE t\na AS INTEGER\nv(1) _DYNAMIC AS LONG\nEND TYPE\n\
                   ON ERROR GOTO trap\nREDIM p(1) AS t\np(0).a = 5: p(1).v(1) = 6\nGET #2, 1, p()\n\
                   PRINT p(0).a; p(1).v(1)\nOPEN \"g.bin\" FOR RANDOM AS #1 LEN = 4\np(0).a = 7\nGET #1, 1, p()\n\
                   PRINT p(0).a\nCLOSE #1\nSYSTEM\ntrap:\nPRINT \"[\"; ERR; \"]\";\nRESUME NEXT\n";
    assert_eq!(
        build_and_run_tracing(&d, program, "D-021\n"),
        "[ 52 ] 0  0 \n[ 59 ] 0 \n"
    );
}

/// A whole-array assignment to a member array of an element whose index is outside its bounds raises error 9 and
/// copies nothing, a `STRING` member array included (`DIVERGENCES-QB64PE.md` D-004: the old compiler copies the strings
/// into the member of element 0, `verification\v36_x48`).
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn whole_array_to_a_member_through_an_index_outside() {
    let d = scratch("whole-member-outside");
    let program = "$CONSOLE:ONLY\nTYPE t\nv(1) AS LONG\nw(1) AS STRING\nEND TYPE\nON ERROR GOTO trap\n\
                   DIM e(2) AS t, a(1) AS LONG, s(1) AS STRING\na(1) = 7: s(1) = \"z\"\ni = 5\n\
                   e(i).v() = a(): e(i).w() = s()\nPRINT e(0).v(1); \"[\"; e(0).w(1); \"]\"\nSYSTEM\n\
                   trap:\nPRINT \"[\"; ERR; \"]\";\nRESUME NEXT\n";
    assert_eq!(build_and_run_tracing(&d, program, "D-004\n"), "[ 9 ][ 9 ] 0 []\n");
}

/// `_ARRAYCOPY` to or from a member array of an element whose index is outside its bounds raises error 9 and copies
/// nothing, numbers and `STRING * n` alike (`DIVERGENCES-QB64PE.md` D-004: the old compiler copies through the member of
/// element 0, `verification\v41_j`; design D5 of `m3-arraycopy`). A FUNCTION in a bound is entered with the error
/// pending and so runs no line (its first line in both compilers).
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn arraycopy_through_an_index_outside() {
    let d = scratch("arraycopy-outside");
    let program = "$CONSOLE:ONLY\nTYPE t\nb(1 TO 3) AS LONG\ns(1 TO 2) AS STRING * 2\nEND TYPE\nON ERROR GOTO trap\n\
                   DIM tt(1 TO 2) AS t, src(1 TO 3) AS LONG, d(1 TO 3) AS LONG, fs(1 TO 2) AS STRING * 2\n\
                   src(1) = 7: src(2) = 14: src(3) = 21: fs(1) = \"ab\": fs(2) = \"cd\"\n\
                   tt(1).b(1) = 51: tt(1).s(1) = \"zz\": tt(0 + 1).b(2) = 52\n\
                   _ARRAYCOPY src() TO tt(3).b()\n_ARRAYCOPY fs() TO tt(-5).s()\n\
                   _ARRAYCOPY tt(0).b(1 TO 2) TO d(2)\n_ARRAYCOPY src(1 TO f(2)) TO tt(3).b(1)\n\
                   PRINT tt(1).b(1); tt(1).b(2); \"[\"; tt(1).s(1); \"]\"; d(2)\nSYSTEM\n\
                   trap:\nPRINT \"[\"; ERR; \"]\";\nRESUME NEXT\n\
                   FUNCTION f (n)\nPRINT \"f\";\nf = n\nEND FUNCTION\n";
    assert_eq!(
        build_and_run_tracing(&d, program, "D-004\n"),
        "[ 9 ][ 9 ][ 9 ][ 9 ] 51  52 [zz] 0 \n"
    );
}

/// `_ARRAYCOPY` between a `_DYNAMIC` member that a `REDIM` gave another number of dimensions and a member array
/// through an index outside its bounds copies nothing and takes no D-004 trace: the old compiler copies nothing
/// either, its stand-in descriptor being not allocated (read from its C++: `UDTDynArrayDescGuard` never sets slot
/// 2; `verification\v41_l`; design D5 of `m3-arraycopy`). The trace writes a row once per run, so no other statement
/// stands here: a member of its own number beside an index outside, which takes the row, is
/// `arraycopy_through_an_index_outside`.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn arraycopy_reshaped_member_beside_an_index_outside() {
    let d = scratch("arraycopy-reshaped");
    let program = "$CONSOLE:ONLY\n$UNSTABLE:TYPEFIELDS\nTYPE dy\n_DYNAMIC n(1 TO 3) AS LONG\nEND TYPE\n\
                   TYPE t\nb(1 TO 3) AS LONG\nEND TYPE\nON ERROR GOTO trap\nDIM v AS dy, tt(1 TO 2) AS t\n\
                   tt(1).b(1) = 51\nREDIM v.n(1 TO 2, 1 TO 2) AS LONG\n\
                   _ARRAYCOPY v.n() TO tt(9).b()\n_ARRAYCOPY tt(9).b() TO v.n()\nPRINT tt(1).b(1)\nSYSTEM\n\
                   trap:\nPRINT \"[\"; ERR; \"]\";\nRESUME NEXT\n";
    assert_eq!(build_and_run_tracing(&d, program, ""), "[ 9 ][ 9 ] 51 \n");
}

/// `_ARRAYCOPY` of `_FLOAT` arrays copies the elements the program names (`DIVERGENCES-QB64PE.md` D-025: the old compiler
/// passes 32 as the size of an element, which lie 16 bytes apart, and copies others, `verification\v41_i`).
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn arraycopy_of_float_arrays() {
    let d = scratch("arraycopy-float");
    let program = "$CONSOLE:ONLY\nDIM g1(1 TO 4) AS _FLOAT, g3(0 TO 7) AS _FLOAT\n\
                   DIM h(1 TO 2, 1 TO 2) AS _FLOAT, k(1 TO 2, 1 TO 2) AS _FLOAT\n\
                   FOR i = 1 TO 4: g1(i) = i + 0.25: NEXT\nh(1, 2) = 1.5: h(2, 2) = 2.5\n\
                   _ARRAYCOPY g1(2 TO 3) TO g3(0): PRINT g3(0); g3(1); g3(2)\n\
                   _ARRAYCOPY g1() TO g3(2): PRINT g3(2); g3(5); g3(6)\n\
                   _ARRAYCOPY h(1 TO 2, 2 TO 2) TO k(1, 1): PRINT k(1, 1); k(2, 1); k(1, 2)\nSYSTEM\n";
    assert_eq!(
        build_and_run(&d, program),
        " 2.25  3.25  0 \n 1.25  4.25  0 \n 1.5  2.5  0 \n"
    );
}

/// Event handlers built and run (design D4 of `m3-events`): a SUB with its argument, then a label of the main
/// module set up from a SUB, after an error handler, a loop and a `SELECT`, which `QBMAIN` is re-entered to reach.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn event_handlers_run() {
    let d = scratch("event-handlers");
    let program = "$CONSOLE:ONLY\nDIM SHARED n AS LONG\nON ERROR GOTO oops\nERROR 5\n\
                   FOR i = 1 TO 2\nSELECT CASE i\nCASE 1: n = 0\nEND SELECT\nNEXT\n\
                   ON TIMER(0.3) show 7\nTIMER ON: _DELAY 0.45: TIMER OFF\n\
                   setup\nTIMER ON: _DELAY 0.45: TIMER OFF\nPRINT n\nSYSTEM\n\
                   oops:\nPRINT \"e\"; ERR\nRESUME NEXT\ntick:\nn = n + 1\nPRINT \"tick\"\nRETURN\n\
                   SUB show (k AS INTEGER)\nPRINT \"show\"; k\nEND SUB\n\
                   SUB setup\nON TIMER(0.3) GOSUB tick\nEND SUB\n";
    assert_eq!(build_and_run(&d, program), "e 5 \nshow 7 \ntick\n 1 \n");
}

/// `ON STRIG` built and run (design D4 of `m4-devices-continue-paths`; `verification\v47_x13`, `x30`): its C++
/// builds with libqb's device-input part, a label and a SUB handler set up, the switch, and an odd button number
/// raising error 5 in libqb. No game controller fires an event.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn strig_handlers_build_and_run() {
    let d = scratch("strig-handlers");
    let program = "$CONSOLE:ONLY\nON ERROR GOTO oops\nON STRIG(0) GOSUB h\nON STRIG(4, 2) s 3\nSTRIG(0) ON\n\
                   ON STRIG(1) GOSUB h\nPRINT _DEVICES > 1\nSYSTEM\n\
                   oops:\nPRINT \"e\"; ERR\nRESUME NEXT\nh:\nRETURN\n\
                   SUB s (k AS INTEGER)\nPRINT k\nEND SUB\n";
    assert_eq!(build_and_run(&d, program), "e 5 \n-1 \n");
}

/// `LEN` of a whole array built and run (design D5 of `m4-names-arrays`; `verification\v48_d_len_whole`): a
/// static, a fixed-length-string, a user-type and a whole member array, a dynamic one before and after `ERASE`, and
/// an array parameter.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn len_of_whole_arrays_builds_and_runs() {
    let d = scratch("len-whole");
    let program = "$CONSOLE:ONLY\nTYPE test\na(1 TO 50) AS LONG\nEND TYPE\n\
                   DIM a(3 TO 7) AS INTEGER, f(4) AS STRING * 3, parent(1) AS test\n\
                   n = 7\nREDIM d(3 TO n) AS INTEGER\n\
                   PRINT LEN(a()); LEN(f()); LEN(parent(0).a()); LEN(parent()); LEN(d())\n\
                   ERASE d\nPRINT LEN(d())\nparam a()\nSYSTEM\n\
                   SUB param (x() AS INTEGER)\nPRINT LEN(x())\nEND SUB\n";
    assert_eq!(build_and_run(&d, program), " 10  15  200  400  10 \n 0 \n 10 \n");
}

/// `_CAST` built and run (design D2 of `m4-builtins-param-types`; `verification\v49_a_cast`): an integer narrowed
/// to its low bits, a float truncated toward zero, the result in arithmetic and in `HEX$` as the type named.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn cast_builds_and_runs() {
    let d = scratch("cast");
    let program = "$CONSOLE:ONLY\nn& = 300: f! = -6.75\n\
                   PRINT _CAST(_BYTE, n&); _CAST(INTEGER, 2.5); _CAST(LONG, f!); _CAST(_UNSIGNED _BYTE, -1) + 1\n\
                   PRINT HEX$(_CAST(_BYTE, -1)); \" \"; HEX$(_CAST(INTEGER, -1))\nSYSTEM\n";
    assert_eq!(build_and_run(&d, program), " 44  2 -6  256 \nFF FFFF\n");
}

/// A whole-array assignment of arrays of an owner type with other bounds raises error 9 and copies the target's
/// number of elements, as the old compiler does, but nothing when the source has fewer (`DIVERGENCES-QB64PE.md` D-022: the
/// old compiler reads past the source's block, `verification\v36_x52`, `v38_d`).
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn whole_array_of_an_owner_type_with_other_bounds() {
    let d = scratch("whole-owner-bounds");
    let program = "$CONSOLE:ONLY\n$UNSTABLE:TYPEFIELDS\nTYPE own\nv(1) _DYNAMIC AS LONG\nk AS LONG\nEND TYPE\n\
                   ON ERROR GOTO trap\nDIM s(1 TO 2) AS own, d(0 TO 1) AS own, e(1 TO 3) AS own\n\
                   s(1).k = 4: s(2).k = 5: d(0).k = 9: e(1).k = 8\nd() = s(): PRINT d(0).k; d(1).k\n\
                   e() = s(): PRINT e(1).k; e(2).k; e(3).k\nSYSTEM\n\
                   trap:\nPRINT \"[\"; ERR; \"]\";\nRESUME NEXT\n";
    assert_eq!(
        build_and_run_tracing(&d, program, "D-022\n"),
        "[ 9 ] 4  5 \n[ 9 ] 8  0  0 \n"
    );
}

/// `_MEM` of an element of a dynamic member array, where an index of the value the member is part of reads another
/// dynamic member, takes the element's own lock: `ERASE` of the other member leaves the block, `ERASE` of its own
/// ends it (`verification\v35_x66` 13. for the lock).
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn mem_of_a_dynamic_element_through_a_dynamic_index() {
    let d = scratch("dyn-mem-index");
    let program = "$CONSOLE:ONLY\n$UNSTABLE:TYPEFIELDS\nTYPE t\na AS INTEGER\nv(1) _DYNAMIC AS LONG\nEND TYPE\n\
                   DIM x AS t\nDIM m AS _MEM\nREDIM p(1) AS t\nx.v(0) = 1\nm = _MEM(p(x.v(0)).v(1))\n\
                   ERASE x.v\ne = _MEMEXISTS(m)\nERASE p(1).v\nPRINT e; _MEMEXISTS(m)\nSYSTEM\n";
    assert_eq!(build_and_run(&d, program), "-1  0 \n");
}

/// `_MEM(q())` of an array parameter that nothing above it has given its number of dimensions takes the array's
/// own lock, so the block stays valid when an element changes (`DIVERGENCES-QB64PE.md` D-016: the old compiler reads the
/// lock from slot 0, the pointer to the elements, and the block ends at `q(0) = 6`, `verification\v32_a_blocks`
/// SUB `y`).
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn mem_of_an_array_parameter_with_no_number_yet() {
    let d = scratch("mem-param-slot");
    let program = "$CONSOLE:ONLY\nCALL zz\nSYSTEM\nSUB y (q() AS LONG)\nDIM m AS _MEM\nm = _MEM(q())\nq(0) = 6\n\
                   PRINT _MEMEXISTS(m)\nEND SUB\nSUB zz\nDIM q2(3) AS LONG\nCALL y(q2())\nEND SUB\n";
    assert_eq!(build_and_run_tracing(&d, program, "D-016\n"), "-1 \n");
}

/// An integer power beyond `_INTEGER64` in a `CONST` is the float it is, a `_FLOAT` by its text, printed as a DOUBLE
/// (`DIVERGENCES-QB64PE.md` D-007: the old evaluator wraps it to -9223372036854775808).
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn const_power_beyond_integer64() {
    let d = scratch("const-pow");
    let program = "$CONSOLE:ONLY\nCONST c = 2 ^ 70\nPRINT c\nSYSTEM\n";
    assert_eq!(build_and_run(&d, program), " 1.180591620717411D+21 \n");
}

/// The `CONST` rulings of 2026-10-18, built and run: an unsuffixed literal beyond `_INTEGER64` and the limits
/// (`DIVERGENCES-QB64PE.md` D-027; the old compiler prints 9223372036854775807 and -9223372036854775807), `2 ^ -1` (D-028;
/// 0 there), and `_COTH` at run time from the edited copy of libqb (D-031; `2 * EXP(x) - 1` and error 5 above
/// 44.014845 there), error 5 at 0.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn const_rulings_run() {
    let d = scratch("const-rulings");
    let program = "$CONSOLE:ONLY\nCONST plain = 18446744073709551615, half = 2 ^ -1\n\
                   PRINT plain; half; _UINTEGER64_MAX; _INTEGER64_MIN\n\
                   x# = .2: y# = -.5: z# = 45: PRINT CLNG(_COTH(x#) * 1000); CLNG(_COTH(y#) * 1000); _COTH(z#)\n\
                   ON ERROR GOTO h\nPRINT _COTH(0)\nSYSTEM\nh: PRINT \"error\"; ERR: RESUME NEXT\n";
    assert_eq!(
        build_and_run_tracing(&d, program, "D-031\n"),
        " 18446744073709551615  .5  18446744073709551615 -9223372036854775808 \n 5066 -2164  1 \nerror 5 \n"
    );
}

/// `STOP` inside `SUB _GL` ends the program with error 271, as `END` and `SYSTEM` do there (`DIVERGENCES-QB64PE.md` D-036;
/// the old compiler's program hangs, `verification\v59_f9`). The program has a window, which libqb shows for the
/// moment the SUB takes; its critical error's message goes to stderr, not read here.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn stop_inside_sub_gl_ends_with_error_271() {
    let d = scratch("stop-gl");
    let program = "$CONSOLE\nt# = TIMER(.001)\nDO: _LIMIT 100: LOOP UNTIL TIMER(.001) - t# > 20\n\
                   _DEST _CONSOLE: PRINT \"main\"\nSYSTEM\n\
                   SUB _GL\n    _DEST _CONSOLE: PRINT \"in\"\n    STOP\nEND SUB\n";
    assert_eq!(build_and_run_tracing(&d, program, "D-036\nD-012\n"), "in\n");
}

/// A `TYPE` that holds a `STRING`, in conventional memory, has its strings made (`DIVERGENCES-QB64PE.md` D-037; design D3
/// of `m4-left-marked`): `verification\v56_a5` prints the old compiler's two lines, then the string it sets, where
/// the old compiler's program crashes (exit 139).
#[test]
#[ignore = "needs the QB64pe reference clone"]
#[expect(
    clippy::disallowed_methods,
    reason = "the program and its record are ASCII text, compared as lines"
)]
fn type_with_string_in_conventional_memory_has_its_strings() {
    let d = scratch("cmem-type-string");
    let verification = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../verification");
    let read = |name: &str| String::from_utf8(std::fs::read(verification.join(name)).unwrap()).unwrap();
    let program = read("v56_a5_type_string_member.bas");
    let recorded = read("v56_a5_type_string_member.out.txt");
    let first: Vec<&str> = recorded.lines().take(2).collect();
    let out = build_and_run_tracing(&d, &program, "D-037\n");
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines[..2], first[..], "{out}");
    assert_eq!(lines[2..], ["abc 3 "], "{out}");
}

/// A variable larger than all the room left in conventional memory ends the program with "Out of memory"
/// (`DIVERGENCES-QB64PE.md` D-126: the old compiler's program crashes, `verification\v104_a3_cmem_over_64k`).
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn variable_larger_than_conventional_memory() {
    let d = scratch("cmem-too-large");
    let program = "$CONSOLE:ONLY\nDIM f AS STRING * 70000\nPRINT VARPTR(f)\nPRINT \"not reached\"\nSYSTEM\n";
    // "Out of memory" goes to stderr, and the program stops there.
    assert_eq!(build_and_run_tracing(&d, program, "D-126\nD-012\n"), "");
}

/// A label and a `CONST` on one line (`DIVERGENCES-QB64PE.md` D-008: the old compiler fails to compile it).
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn label_then_const() {
    let d = scratch("label-const");
    let program = "$CONSOLE:ONLY\nlbl1: CONST k = 4\nPRINT k: GOTO done\nPRINT \"skipped\"\ndone:\nSYSTEM\n";
    assert_eq!(build_and_run(&d, program), " 4 \n");
}

/// Each call of a FUNCTION `f$n` gives its own string (`DIVERGENCES-QB64PE.md` D-014: the old compiler returns bytes the
/// FUNCTION has released, so `fs$5("ab") + fs$5("cd")` is `cd   cd   ` there).
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn fixed_function_results_are_copies() {
    let d = scratch("fixed-function");
    let program = "$CONSOLE:ONLY\nPRINT \"[\"; fs$5(\"ab\") + fs$5(\"cd\"); \"]\"\n\
                   x$ = fs$5(\"12\") + fs$5(\"34\"): PRINT \"[\"; x$; \"]\"; LEN(x$)\nSYSTEM\n\
                   FUNCTION fs$5 (x AS STRING)\nfs$5 = x\nEND FUNCTION\n";
    assert_eq!(build_and_run(&d, program), "[ab   cd   ]\n[12   34   ] 10 \n");
}

/// The chained-`^` warning: printed with `-w` at the `CONST`'s line, not counted, the executable built (scenario
/// "Warning shown with -w"); not printed without `-w` (scenario "Warning hidden without -w").
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn chained_power_warning() {
    let d = scratch("pow-warning");
    std::fs::write(d.join("p.bas"), "$CONSOLE:ONLY\nCONST c = 2 ^ 3 ^ 2\nPRINT c\nSYSTEM\n").unwrap();
    let exe = d.join("p.exe");
    let o = qb64rust_build(&d, &["-w", "-x", "p.bas", "-o", exe.to_str().unwrap()]);
    assert_eq!(o.status.code(), Some(0), "{}", stdout(&o));
    let out = stdout(&o);
    assert!(
        out.lines().any(|l| l.starts_with("p.bas:2:") && l.contains("warning:")),
        "{out}"
    );
    assert!(!out.contains("error"), "{out}");
    assert!(exe.is_file());
    let run = run(unattended(&exe).current_dir(&d), None, PROGRAM_LIMIT, "program");
    assert_eq!(stdout(&run).replace("\r\n", "\n"), " 512 \n");

    std::fs::remove_file(&exe).unwrap();
    let o = qb64rust_build(&d, &["-q", "-m", "-x", "p.bas", "-o", exe.to_str().unwrap()]);
    assert_eq!(o.status.code(), Some(0), "{}", stdout(&o));
    assert!(!stdout(&o).contains("warning"), "{}", stdout(&o));
    assert!(exe.is_file());
}

/// The lint `hides-standard-module` (spec `compiler/lints`, "A file that hides a standard module"; OpenSpec change
/// `utf8-strings`): "A project's own text.bas" gives one warning at `Text` in the main file, and "A named file"
/// none. "In a module": a module that imports `Text` the same way gets one too. The C++ only, so no clone is
/// needed.
#[test]
fn hides_standard_module_lint() {
    let d = scratch("hides-standard");
    let on = "$CONSOLE:ONLY\n$EXTENSIONS:MODULES\n";
    std::fs::write(d.join("text.bas"), "$EXTENSIONS:MODULES\nMODULE Text\n").unwrap();
    std::fs::write(d.join("main.bas"), format!("{on}IMPORT Text\nSYSTEM\n")).unwrap();
    let o = qb64rust(&d, &["-w", "-z", "main.bas"]);
    assert_eq!(o.status.code(), Some(0), "{}", stdout(&o));
    assert_eq!(
        stdout(&o).lines().filter(|l| l.contains("warning")).collect::<Vec<_>>(),
        [
            "main.bas:3:8: warning: `Text` is the file `text.bas`, so the standard module `Text` is not used: name \
          the file with `FROM` to say it is meant"
        ],
        "{}",
        stdout(&o)
    );
    // Its code (spec `compiler/lints`, "Codes").
    let o = qb64rust(&d, &["--report", "warnings", "main.bas"]);
    assert!(
        stdout(&o)
            .lines()
            .any(|l| l.split_whitespace().eq(["1", "1", "hides-standard-module"])),
        "{}",
        stdout(&o)
    );

    std::fs::create_dir(d.join("lib")).unwrap();
    std::fs::rename(d.join("text.bas"), d.join("lib").join("text.bas")).unwrap();
    std::fs::write(
        d.join("named.bas"),
        format!("{on}IMPORT Text FROM \"lib/text.bas\"\nSYSTEM\n"),
    )
    .unwrap();
    let o = qb64rust(&d, &["-w", "-z", "named.bas"]);
    assert_eq!(o.status.code(), Some(0), "{}", stdout(&o));
    assert!(!stdout(&o).contains("warning"), "{}", stdout(&o));

    // "In a module": `Words` imports `Text` with no file and finds `lib\text.bas` beside it, a warning in
    // `words.bas` though it is not the file being compiled.
    std::fs::write(
        d.join("lib").join("words.bas"),
        "$EXTENSIONS:MODULES\nMODULE Words\nIMPORT Text\n",
    )
    .unwrap();
    std::fs::write(
        d.join("user.bas"),
        format!("{on}IMPORT Words FROM \"lib/words.bas\"\nSYSTEM\n"),
    )
    .unwrap();
    let o = qb64rust(&d, &["-w", "-z", "user.bas"]);
    assert_eq!(o.status.code(), Some(0), "{}", stdout(&o));
    let out = stdout(&o);
    let warnings: Vec<_> = out.lines().filter(|l| l.contains("warning")).collect();
    assert_eq!(warnings.len(), 1, "{out}");
    assert!(
        warnings[0].contains("words.bas:3:8: warning: `Text` is the file "),
        "{out}"
    );
}

/// The lint `chr-above-127` (spec `compiler/lints`, "CHR$ of a byte above 127 in a UTF-8 program"; OpenSpec change
/// `utf8-strings`): "A box line from an old include file" at line 4 of `box.bi`, "A constant by name", and none
/// for "A value known only at run time" or in "A code page 437 program". The C++ only, so no clone is needed.
#[test]
fn chr_above_127_lint() {
    let d = scratch("chr-above-127");
    std::fs::write(
        d.join("box.bi"),
        "' box lines\nDIM bar AS STRING\n' a bar\nbar$ = STRING$(10, CHR$(196))\n",
    )
    .unwrap();
    let program = "$CONSOLE:ONLY\n'$INCLUDE:'box.bi'\nCONST BLOCK = 219\nPRINT CHR$(BLOCK); CHR$(n); bar$\nSYSTEM\n";
    std::fs::write(d.join("utf8.bas"), format!("$STRINGS:UTF8\n{program}")).unwrap();
    let o = qb64rust(&d, &["-w", "-z", "utf8.bas"]);
    assert_eq!(o.status.code(), Some(0), "{}", stdout(&o));
    let out = stdout(&o);
    let warnings: Vec<&str> = out.lines().filter(|l| l.contains("warning: `CHR$")).collect();
    assert_eq!(
        warnings,
        [
            "utf8.bas:5:7: warning: `CHR$(219)` is one byte, which is no character by itself in a UTF-8 string: in \
             code page 437 it is `█`, U+2588, which `Text.Char$(9608)` gives",
            "box.bi:4:20: warning: `CHR$(196)` is one byte, which is no character by itself in a UTF-8 string: in \
             code page 437 it is `─`, U+2500, which `Text.Char$(9472)` gives",
        ],
        "{}",
        stdout(&o)
    );
    std::fs::write(d.join("cp437.bas"), program).unwrap();
    let o = qb64rust(&d, &["-w", "-z", "cp437.bas"]);
    assert_eq!(o.status.code(), Some(0), "{}", stdout(&o));
    assert!(!stdout(&o).contains("CHR$"), "{}", stdout(&o));
}

/// No warning for a parenthesised chain, with `-w` (the constants delta's scenario "Parenthesised chain"); the C++
/// only, so no clone is needed.
#[test]
fn parenthesised_power_no_warning() {
    let d = scratch("pow-parens");
    std::fs::write(
        d.join("p.bas"),
        "$CONSOLE:ONLY\nCONST c = (2 ^ 3) ^ 2, e = 2 ^ (3 ^ 2)\nPRINT c; e\nSYSTEM\n",
    )
    .unwrap();
    let o = qb64rust(&d, &["-w", "-z", "p.bas"]);
    assert_eq!(o.status.code(), Some(0), "{}", stdout(&o));
    assert!(!stdout(&o).contains("warning"), "{}", stdout(&o));
    std::fs::write(d.join("q.bas"), "$CONSOLE:ONLY\nCONST c = 2 ^ 3 ^ 2\nSYSTEM\n").unwrap();
    let o = qb64rust(&d, &["-w", "-z", "q.bas"]);
    assert_eq!(o.status.code(), Some(0), "{}", stdout(&o));
    assert!(stdout(&o).starts_with("q.bas:2:11: warning:"), "{}", stdout(&o));
}

/// `$DEBUG` writes no debugger code and, with `-w`, gives the old compiler's warning at its line (spec
/// `language/asserts-and-debug`, "The warning"; `qb64pe.bas` 3556, read by hand in task 1.1 of
/// `m3-asserts-debug-zlib`); without `-w` there is none. The C++ only, so no clone is needed.
#[test]
fn debug_warning() {
    let d = scratch("debug-meta");
    std::fs::write(d.join("p.bas"), "$CONSOLE:ONLY\nPRINT 1\n$DEBUG\nSYSTEM\n").unwrap();
    let o = qb64rust(&d, &["-w", "-z", "p.bas"]);
    assert_eq!(o.status.code(), Some(0), "{}", stdout(&o));
    assert!(
        stdout(&o)
            .lines()
            .any(|l| l == "p.bas:3:1: warning: $DEBUG features only work from the IDE"),
        "{}",
        stdout(&o)
    );
    let o = qb64rust(&d, &["-z", "p.bas"]);
    assert_eq!(o.status.code(), Some(0), "{}", stdout(&o));
    assert!(!stdout(&o).contains("warning"), "{}", stdout(&o));
}

/// A program with `$DEBUG` and no network function links libqb's sockets and HTTP part, as the old compiler's
/// build does (spec `language/asserts-and-debug`, "The sockets part"; `DIVERGENCES-QB64PE.md` D-017, narrowed by
/// `m3-network-embed`): `_SOCKETS_` is 1, so QB64pe's file included after the last line compiles `_WhatIsMyIP$`,
/// and the licence file names libcurl. The program prints what it prints without `$DEBUG`.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn debug_links_the_sockets_part() {
    let d = scratch("debug-sockets");
    std::fs::write(
        d.join("p.bas"),
        "$CONSOLE:ONLY\n$IF _SOCKETS_ THEN\nPRINT \"on\"\n$END IF\nSYSTEM\n$DEBUG\n",
    )
    .unwrap();
    let mut cmd = compiler();
    cmd.current_dir(&d)
        .args(["-f:GenerateLicenseFile=true", "-q", "-m", "-x", "p.bas", "-o", "p.exe"]);
    let o = run(&mut cmd, None, COMPILER_LIMIT, "compiler");
    assert_eq!(o.status.code(), Some(0), "{}", stdout(&o));
    let license = std::fs::read(d.join("p.exe.license.txt")).unwrap();
    let has = |what: &str| license.windows(what.len()).any(|w| w == what.as_bytes());
    assert!(has("License of libcurl"));
    let o = run(
        unattended(&d.join("p.exe")).current_dir(&d),
        None,
        PROGRAM_LIMIT,
        "program",
    );
    assert_eq!(o.status.code(), Some(0), "{}", stdout(&o));
    assert_eq!(stdout(&o).replace("\r\n", "\n"), "on\n");
}

/// `$UNSTABLE:MIDI` and `$UNSTABLE:HTTP` compile and, with `-w`, give the old compiler's warning at their line
/// (spec `language/unstable-features`, "Stable flags"; `qb64pe.bas` 3891, 3895); `TYPEFIELDS` gives none. The C++
/// only, so no clone is needed.
#[test]
fn unstable_stable_flag_warning() {
    let d = scratch("unstable-meta");
    let src = "$CONSOLE:ONLY\n$UNSTABLE:MIDI\n$unstable: http\n$UNSTABLE:TYPEFIELDS\nPRINT 1\nSYSTEM\n";
    std::fs::write(d.join("p.bas"), src).unwrap();
    let o = qb64rust(&d, &["-w", "-z", "p.bas"]);
    assert_eq!(o.status.code(), Some(0), "{}", stdout(&o));
    let out = stdout(&o);
    let warnings: Vec<&str> = out.lines().filter(|l| l.contains("warning")).collect();
    let expected = [
        "p.bas:2:1: warning: No longer required, feature is stable now",
        "p.bas:3:1: warning: No longer required, feature is stable now",
    ];
    assert_eq!(warnings, expected, "{out}");
    let o = qb64rust(&d, &["-z", "p.bas"]);
    assert_eq!(o.status.code(), Some(0), "{}", stdout(&o));
    assert!(!stdout(&o).contains("warning"), "{}", stdout(&o));
}

/// A `$VERSIONINFO` string value without enclosing `'` compiles and, with `-w`, gives the old compiler's warning
/// with the value on the next line (spec `language/console-and-window`, "A value without quotes"; measured,
/// `verification\v40_d`, its `v40_rc\v40_d_forms.z.txt`). The C++ only, so no clone is needed.
#[test]
fn versioninfo_missing_quotes_warning() {
    let d = scratch("versioninfo-quotes");
    let src = "$CONSOLE:ONLY\n$VERSIONINFO:CompanyName='quoted'\n$VERSIONINFO:ProductName=no quotes\n\
               $VERSIONINFO:Comments='a' ' trailing comment\nPRINT 1\nSYSTEM\n";
    std::fs::write(d.join("p.bas"), src).unwrap();
    let o = qb64rust(&d, &["-w", "-z", "p.bas"]);
    assert_eq!(o.status.code(), Some(0), "{}", stdout(&o));
    let out = stdout(&o);
    let at = out.find("p.bas:3:1: warning").unwrap_or_else(|| panic!("{out}"));
    let expected = "p.bas:3:1: warning: Missing string bracket delimiters ('')\n    no quotes\n\
                    p.bas:4:1: warning: Missing string bracket delimiters ('')\n    'a' ' trailing comment\n";
    assert!(out[at..].replace("\r\n", "\n").starts_with(expected), "{out}");
    let o = qb64rust(&d, &["-z", "p.bas"]);
    assert_eq!(o.status.code(), Some(0), "{}", stdout(&o));
    assert!(!stdout(&o).contains("warning"), "{}", stdout(&o));
}

/// Deeply nested expressions are one "not supported yet" error, not a stack overflow (the known bug of
/// 2026-10-07). Through the binary, which runs on its own large stack; a test thread's 2 MiB would not hold the
/// later walks of an expression 1,000 levels deep in a debug build.
#[test]
fn deep_expressions() {
    let d = scratch("deep");
    let depth = 990;
    let cases = [
        ("chain_ok", format!("x = 1{}", " + 1".repeat(depth)), true),
        (
            "parens_ok",
            format!("x = {}1{}", "(".repeat(depth), ")".repeat(depth)),
            true,
        ),
        ("chain", format!("x = 1{}", " + 1".repeat(20_000)), false),
        (
            "parens",
            format!("x = {}1{}", "(".repeat(3_000), ")".repeat(3_000)),
            false,
        ),
        // Not minus signs: pairs of them after an operator are dropped, as the old compiler does.
        ("negations", format!("x = {}1", "NOT ".repeat(20_000)), false),
        ("members", format!("x = a(1){}", ".b".repeat(20_000)), false),
        ("target", format!("a(1){} = 1", ".b".repeat(20_000)), false),
        // A call without `CALL`, whose arguments are parsed with errors held back.
        (
            "quiet_args",
            format!("CLS {}1{}", "(".repeat(3_000), ")".repeat(3_000)),
            false,
        ),
    ];
    for (name, line, fits) in cases {
        let file = format!("{name}.bas");
        std::fs::write(d.join(&file), format!("$CONSOLE:ONLY\n{line}\nPRINT x\n")).unwrap();
        let o = qb64rust(&d, &["--dump", "typed", &file]);
        let out = stdout(&o);
        assert!(
            o.stderr.is_empty(),
            "{name}: no stack overflow or other message on stderr"
        );
        if fits {
            assert_eq!(o.status.code(), Some(0), "{name}: {out}");
        } else {
            assert_eq!(o.status.code(), Some(1), "{name}: {out}");
            assert!(
                out.contains("error: not supported yet: an expression nested more than 1000 levels deep\n1 error (1 not supported yet)"),
                "{name}: {out}"
            );
        }
    }
}

/// Scenario "Forced panic" (change `m2-parser-breadth`, D11).
#[test]
fn internal_compiler_error() {
    let d = scratch("ice");
    std::fs::write(d.join("p.bas"), SLICE_PROGRAM).unwrap();
    let run = |args: &[&str]| {
        support::run(
            compiler().current_dir(&d).env("QB64RUST_TEST_PANIC", "1").args(args),
            None,
            COMPILER_LIMIT,
            "compiler",
        )
    };

    write_stale(&d, "p");
    let o = run(&["-q", "p.bas"]);
    assert_eq!(o.status.code(), Some(3));
    let out = stdout(&o);
    assert!(
        out.starts_with("qb64rust: internal compiler error: QB64RUST_TEST_PANIC=1 is set at "),
        "{out}"
    );
    assert!(out.contains("while compiling p.bas"), "{out}");
    assert!(o.stderr.is_empty(), "the default panic message is replaced");
    assert!(!d.join(default_exe("p")).exists(), "no executable left behind");

    // A dump never touches the executable.
    std::fs::write(d.join(default_exe("p")), b"kept").unwrap();
    let o = run(&["--dump", "typed", "p.bas"]);
    assert_eq!(o.status.code(), Some(3));
    assert!(d.join(default_exe("p")).exists());
}

/// Scenario "Subcommand" (change `m2-language-server`): the language server over stdin and stdout, ending with
/// exit code 0 after `shutdown` and `exit`.
#[test]
fn language_server() {
    let d = scratch("lsp");
    let messages = [
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"processId":null,"rootUri":null,"capabilities":{}}}"#,
        r#"{"jsonrpc":"2.0","method":"initialized","params":{}}"#,
        r#"{"jsonrpc":"2.0","id":2,"method":"shutdown"}"#,
        r#"{"jsonrpc":"2.0","method":"exit"}"#,
    ];
    let input: String = messages
        .iter()
        .map(|m| format!("Content-Length: {}\r\n\r\n{m}", m.len()))
        .collect();
    let o = run(
        compiler().current_dir(&d).arg("lsp"),
        Some(input.as_bytes()),
        COMPILER_LIMIT,
        "language server",
    );
    let out = stdout(&o);
    assert_eq!(o.status.code(), Some(0), "{out}");
    assert!(
        out.contains(r#""id":1"#) && out.contains("documentSymbolProvider"),
        "{out}"
    );
    assert!(out.contains(r#""id":2"#), "{out}");

    // Only the exact word, alone.
    let o = qb64rust(&d, &["lsp", "extra"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(o.stdout.is_empty(), "stdout is the protocol's");
}

/// `dap` (changes `m5-dap-proxy`, `m6-toolchain`), scenario "Another option": only `--toolchain-root` and
/// `--qb64pe-root` are taken, each once; and "Not a file name": `dap.bas` is a program.
#[test]
#[expect(clippy::disallowed_methods, reason = "the compiler's own messages")]
fn dap_rejects_other_options() {
    let d = scratch("dap-options");
    for args in [
        &["dap", "-x", "p.bas"][..],
        &["dap", "--qb64pe-root"],
        &["dap", "--toolchain-root"],
        &["dap", "--qb64pe-root", "a", "--qb64pe-root", "b"],
        &["dap", "--toolchain-root", "a", "--toolchain-root", "b"],
    ] {
        let o = qb64rust(&d, args);
        assert_eq!(o.status.code(), Some(1), "{args:?}");
        assert!(o.stdout.is_empty(), "stdout is the protocol's");
        assert!(
            String::from_utf8_lossy(&o.stderr)
                .contains("`dap` takes only --toolchain-root <dir> and --qb64pe-root <dir>"),
            "{args:?}"
        );
    }
    std::fs::write(d.join("dap.bas"), SLICE_PROGRAM).unwrap();
    let o = qb64rust(&d, &["dap.bas", "--dump", "typed"]);
    assert!(o.status.success(), "{}", stdout(&o));
    assert!(stdout(&o).contains("INSTR"), "{}", stdout(&o));
}

/// `dap`, spec `editor/debug-adapter` scenario "No lldb-dap": a toolchain folder without `bin\lldb-dap.exe` given by
/// `--toolchain-root`; `initialize` fails naming that path, and `disconnect` ends the adapter with code 0.
#[test]
#[cfg(windows)]
fn dap_without_lldb_dap() {
    let d = scratch("dap-no-lldb-dap");
    fake_toolchain(&d.join("tools"));
    let mut cmd = compiler();
    cmd.current_dir(&d).args(["dap", "--toolchain-root", "tools"]);
    let mut dap = support::dap::Dap::start(cmd);
    let r = dap.request("initialize", serde_json::json!({"adapterID": "qb64rust"}));
    assert_eq!(r["success"], false, "{r}");
    let want = std::path::absolute(d.join("tools"))
        .unwrap()
        .join("bin")
        .join("lldb-dap.exe");
    assert!(
        r["message"].as_str().unwrap().contains(&want.display().to_string()),
        "{r}"
    );
    dap.ok("disconnect", serde_json::json!({}));
    assert_eq!(dap.finish().code(), Some(0));
}

/// `dap`, spec `editor/debug-adapter` scenario "No toolchain": `initialize` fails with the message naming
/// `qb64rust toolchain install`.
#[test]
#[cfg(windows)]
fn dap_without_a_toolchain() {
    let d = scratch("dap-no-toolchain");
    let mut cmd = compiler();
    without_qb64pe(&mut cmd, &d.join("home")).current_dir(&d).arg("dap");
    let mut dap = support::dap::Dap::start(cmd);
    let r = dap.request("initialize", serde_json::json!({"adapterID": "qb64rust"}));
    assert_eq!(r["success"], false, "{r}");
    assert!(
        r["message"].as_str().unwrap().contains("qb64rust toolchain install"),
        "{r}"
    );
    dap.ok("disconnect", serde_json::json!({}));
    assert_eq!(dap.finish().code(), Some(0));
}

/// `dap`, spec `editor/debug-adapter` scenario "No lldb-dap on Linux": a system toolchain on `PATH` but no `lldb-dap`
/// or `lldb-dap-<n>`; `initialize` fails naming `lldb-dap` and the package, and `disconnect` ends the adapter with
/// code 0. Linux only: on macOS `lldb-dap` is `xcrun`'s, whatever `PATH` holds (unit test `macos_lldb_dap_lookup`).
#[test]
#[cfg(target_os = "linux")]
fn dap_without_lldb_dap_on_linux() {
    let d = scratch("dap-no-lldb-dap-linux");
    let bin = d.join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    for f in ["g++", "make", "objcopy"] {
        std::fs::write(bin.join(f), "").unwrap();
    }
    let mut cmd = compiler();
    cmd.current_dir(&d)
        .env("PATH", &bin)
        .env_remove("QB64RUST_TOOLCHAIN_ROOT")
        .arg("dap");
    let mut dap = support::dap::Dap::start(cmd);
    let r = dap.request("initialize", serde_json::json!({"adapterID": "qb64rust"}));
    assert_eq!(r["success"], false, "{r}");
    let message = r["message"].as_str().unwrap();
    assert!(
        message.contains("lldb-dap not found") && message.contains("lldb"),
        "{r}"
    );
    if on_debian() {
        assert!(message.contains("`sudo apt-get install lldb-20`"), "{r}");
    }
    dap.ok("disconnect", serde_json::json!({}));
    assert_eq!(dap.finish().code(), Some(0));
}

/// Debugging with no QB64pe folder and the toolchain given by `--toolchain-root` (the clone's own, which is the
/// pinned release byte for byte): a debug build, then `qb64rust dap` with that toolchain stops at a breakpoint on
/// line 3, and the adapter ends with code 0 after `disconnect` (spec `compiler/cli`, "Debug adapter subcommand";
/// spec `editor/debug-launch`, "Debugging without QB64pe").
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn dap_without_a_qb64pe_folder() {
    use serde_json::json;
    let d = scratch("dap-noqb64pe");
    let tools = support::toolchain_folder();
    std::fs::write(
        d.join("hello.bas"),
        "$CONSOLE:ONLY\nx = 1\nx = x + 1\nPRINT x\nSYSTEM\n",
    )
    .unwrap();
    let mut cmd = compiler();
    without_qb64pe(&mut cmd, &d.join("home"))
        .current_dir(&d)
        .env_remove("QB64RUST_BUILD_CACHE")
        .arg("--toolchain-root")
        .arg(&tools)
        .args(["--debug", "-q", "hello.bas"]);
    let o = run(&mut cmd, None, COMPILER_LIMIT, "compiler");
    assert!(o.status.success(), "{}", stdout(&o));
    let mut cmd = compiler();
    without_qb64pe(&mut cmd, &d.join("home"))
        .current_dir(&d)
        .arg("dap")
        .arg("--toolchain-root")
        .arg(&tools);
    let mut dap = launch_session(
        support::dap::Dap::start(cmd),
        &d.join(default_exe("hello")),
        &[],
        &[3],
        json!({}),
    );
    let (_, reason, name, line) = dap_stop(&mut dap);
    assert_eq!((reason.as_str(), name.as_str(), line), ("breakpoint", "Main module", 3));
    let t = dap.ok("threads", json!({}));
    dap.ok("continue", json!({"threadId": t["threads"][0]["id"]}));
    dap.event("exited");
    dap.ok("disconnect", json!({}));
    assert_eq!(dap.finish().code(), Some(0));
}

/// `dap`, scenario "Subcommand": the real `lldb-dap` answers `initialize` through the adapter, which adds its own
/// capabilities, and the adapter ends with exit code 0 after `disconnect`.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn dap_initialize_and_disconnect() {
    let d = scratch("dap-init");
    let mut cmd = compiler();
    cmd.current_dir(&d).arg("dap");
    let mut dap = support::dap::Dap::start(cmd);
    let caps = dap.ok(
        "initialize",
        serde_json::json!({"adapterID": "qb64rust", "linesStartAt1": true}),
    );
    assert_eq!(caps["supportsGotoTargetsRequest"], true, "{caps}");
    assert_eq!(caps["supportsDataBreakpoints"], true, "lldb-dap's own: {caps}");
    assert_eq!(caps["exceptionBreakpointFilters"][0]["label"], "BASIC runtime errors");
    dap.ok("disconnect", serde_json::json!({}));
    assert_eq!(dap.finish().code(), Some(0));
}

/// A breakpoint in a file included from a subfolder (`inc/lib.bi`) stops there, the frame naming that file by its
/// path: the source paths of `<exe>.debug.json` and the symbol reader on either platform (task 4.3 of `m7-linux`; on
/// Linux the paths are case-sensitive and use `/`).
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn dap_breakpoint_in_a_file_included_from_a_subfolder() {
    use serde_json::json;
    let d = scratch("dap-include-folder");
    std::fs::create_dir_all(d.join("inc")).unwrap();
    std::fs::write(
        d.join("inc").join("lib.bi"),
        "FUNCTION twice& (k AS LONG)\n    twice& = 2 * k\nEND FUNCTION\n",
    )
    .unwrap();
    let exe = debug_build(
        &d,
        "main",
        "$CONSOLE:ONLY\ny& = twice&(3)\nPRINT y&\nSYSTEM\n'$INCLUDE:'inc/lib.bi'\n",
    );
    let mut cmd = compiler();
    cmd.current_dir(&d).arg("dap");
    let mut dap = support::dap::Dap::start(cmd);
    dap.ok(
        "initialize",
        json!({"adapterID": "qb64rust", "linesStartAt1": true, "columnsStartAt1": true}),
    );
    let launch = dap.send(
        "launch",
        json!({"program": exe, "cwd": d.to_path_buf(), "env": {"QB64PE_NOPROMPT": "y"}}),
    );
    dap.event("initialized");
    let lib = d.join("inc").join("lib.bi");
    let set = dap.ok(
        "setBreakpoints",
        json!({"source": {"path": lib}, "breakpoints": [{"line": 2}]}),
    );
    assert_eq!(set["breakpoints"][0]["verified"], true, "{set}");
    dap.ok("configurationDone", json!({}));
    assert_eq!(dap.response(launch)["success"], true);
    let (s, reason, name, line) = dap_stop(&mut dap);
    assert_eq!(
        (reason.as_str(), name.as_str(), line),
        ("breakpoint", "FUNCTION twice&", 2)
    );
    let st = dap.ok("stackTrace", json!({"threadId": s["body"]["threadId"], "levels": 1}));
    let source = &st["stackFrames"][0]["source"];
    assert_eq!(source["name"], "lib.bi", "{st}");
    assert_eq!(
        Path::new(source["path"].as_str().unwrap()).canonicalize().unwrap(),
        lib.canonicalize().unwrap(),
        "{st}"
    );
    dap.ok("continue", json!({"threadId": s["body"]["threadId"]}));
    dap.event("exited");
    dap.ok("disconnect", json!({}));
    assert_eq!(dap.finish().code(), Some(0));
}

/// Breakpoint conditions, a log message and a watch for a value, in BASIC terms, on a real build (OpenSpec change
/// `debugger-conditions`); a step over a SUB passes a breakpoint in it whose condition does not hold; and a pause stops
/// the program while such a condition is checked again and again.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn dap_conditions_in_basic_terms() {
    use serde_json::json;
    let d = scratch("dap-conditions");
    let exe = debug_build(
        &d,
        "cond",
        "$CONSOLE:ONLY\nDIM SHARED total AS LONG\nDIM i AS LONG, s AS STRING\nFOR i = 1 TO 30\n    total = total + i\n\
         NEXT\ns = \"done\"\nCALL work(3)\ntotal = 0\nFOR i = 1 TO 20\n    total = total + 10\nNEXT\nDO\n\
         \x20   total = total + 1\nLOOP UNTIL total < 0\nSUB work (n AS INTEGER)\n    n = n + 1\n    total = n\nEND SUB\n",
    );
    let bas = exe.with_extension("bas");
    let mut dap = dap_launch(&exe, &[], &[4], json!({}));
    let (s, _, _, line) = dap_stop(&mut dap);
    assert_eq!(line, 4);
    let thread = s["body"]["threadId"].clone();
    let set = dap.ok(
        "setBreakpoints",
        json!({"source": {"path": bas}, "breakpoints": [
            {"line": 5, "condition": "i = 25"},
            {"line": 7, "logMessage": "total is {total}"},
            {"line": 8, "condition": "s = \"done\""},
            {"line": 17, "condition": "n = 99"},
            {"line": 9, "condition": "total = 99"},
            {"line": 13, "condition": "wrong ="},
        ]}),
    );
    let verified: Vec<bool> = (0..6).map(|i| set["breakpoints"][i]["verified"] == true).collect();
    assert_eq!(verified, [true, true, true, true, true, false], "{set}");
    let value = |dap: &mut support::dap::Dap, name: &str| {
        let st = dap.ok("stackTrace", json!({"threadId": thread, "levels": 1}));
        let frame = &st["stackFrames"][0]["id"];
        let v = dap.ok(
            "evaluate",
            json!({"expression": name, "frameId": frame, "context": "watch"}),
        );
        v["result"].as_str().unwrap().to_string()
    };
    dap.ok("continue", json!({"threadId": thread}));
    let (_, reason, _, line) = dap_stop(&mut dap);
    assert_eq!((reason.as_str(), line), ("breakpoint", 5));
    assert_eq!(value(&mut dap, "i"), "25");
    dap.ok("continue", json!({"threadId": thread}));
    let (_, _, _, line) = dap_stop(&mut dap);
    assert_eq!(line, 8, "the log message of line 7 does not stop, `s` is \"done\"");
    let logged = dap.drain_events("output");
    assert!(
        logged.iter().any(|o| o["body"]["output"] == "total is 465\n"),
        "{logged:?}"
    );
    // Over the SUB, whose breakpoint does not hold, to line 9, whose breakpoint does not hold either.
    dap.ok("next", json!({"threadId": thread}));
    let (_, reason, _, line) = dap_stop(&mut dap);
    assert_eq!((reason.as_str(), line), ("step", 9));
    let st = dap.ok("stackTrace", json!({"threadId": thread, "levels": 1}));
    let info = dap.ok(
        "dataBreakpointInfo",
        json!({"name": "total", "frameId": st["stackFrames"][0]["id"]}),
    );
    dap.ok(
        "setDataBreakpoints",
        json!({"breakpoints": [{"dataId": info["dataId"], "accessType": "write", "condition": "> 100"}]}),
    );
    // A step on a line that changes the watched value ends on the next line.
    dap.ok("next", json!({"threadId": thread}));
    let (_, reason, _, line) = dap_stop(&mut dap);
    assert_eq!((reason.as_str(), line), ("step", 10));
    dap.ok("continue", json!({"threadId": thread}));
    let (_, reason, _, line) = dap_stop(&mut dap);
    assert_eq!((reason.as_str(), line), ("data breakpoint", 11));
    assert_eq!(value(&mut dap, "total"), "110");
    dap.ok("setDataBreakpoints", json!({"breakpoints": []}));
    // The program stands on such a line most of the time, where `lldb-dap` does nothing with a pause, or refuses it.
    dap.ok(
        "setBreakpoints",
        json!({"source": {"path": bas}, "breakpoints": [{"line": 14, "condition": "total = -1"}]}),
    );
    for n in 0..5 {
        dap.ok("continue", json!({"threadId": thread}));
        std::thread::sleep(Duration::from_millis(300 + 13 * n));
        dap.ok("pause", json!({"threadId": thread}));
        let (_, reason, name, line) = dap_stop(&mut dap);
        assert_eq!((reason.as_str(), name.as_str()), ("pause", "Main module"), "pause {n}");
        assert!((13..=15).contains(&line), "pause {n}: line {line}");
    }
    dap.ok("disconnect", json!({"terminateDebuggee": true}));
    assert_eq!(dap.finish().code(), Some(0));
}

/// The elements of a `_BIT` array, packed by the program, as the adapter reads and sets them; the program then reads
/// what was set, and the elements beside it are unchanged.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn dap_reads_and_sets_packed_bits() {
    use serde_json::json;
    let d = scratch("dap-bits");
    let exe = debug_build(
        &d,
        "bits",
        "$CONSOLE:ONLY\nDIM flags(1 TO 10) AS _BIT * 3\nDIM b AS _UNSIGNED _BIT * 5\n\
         flags(2) = 2: flags(3) = 3: flags(4) = -1: b = 31\nx& = 0\nx& = flags(3)\nPRINT x&\nSYSTEM\n",
    );
    let mut dap = dap_launch(&exe, &[], &[5, 7], json!({}));
    let (s, reason, _, line) = dap_stop(&mut dap);
    assert_eq!((reason.as_str(), line), ("breakpoint", 5));
    let value = |dap: &mut support::dap::Dap, thread: &serde_json::Value, name: &str| {
        let st = dap.ok("stackTrace", json!({"threadId": thread, "levels": 1}));
        let frame = st["stackFrames"][0]["id"].clone();
        let v = dap.ok(
            "evaluate",
            json!({"expression": name, "frameId": frame, "context": "watch"}),
        );
        (v["result"].as_str().unwrap().to_string(), frame)
    };
    let thread = s["body"]["threadId"].clone();
    for (name, shown) in [
        ("flags(1)", "0"),
        ("flags(2)", "2"),
        ("flags(3)", "3"),
        ("flags(4)", "-1"),
        ("b", "31"),
    ] {
        assert_eq!(value(&mut dap, &thread, name).0, shown, "{name}");
    }
    let (_, frame) = value(&mut dap, &thread, "b");
    dap.ok(
        "setExpression",
        json!({"expression": "flags(3)", "value": "-4", "frameId": frame}),
    );
    for (name, shown) in [("flags(2)", "2"), ("flags(3)", "-4"), ("flags(4)", "-1")] {
        assert_eq!(value(&mut dap, &thread, name).0, shown, "{name} after the set");
    }
    dap.ok("continue", json!({"threadId": thread}));
    let (_, _, _, line) = dap_stop(&mut dap);
    assert_eq!(line, 7);
    assert_eq!(value(&mut dap, &thread, "x&").0, "-4", "as the program read it");
    dap.ok("continue", json!({"threadId": thread}));
    dap.event("exited");
    dap.ok("disconnect", json!({}));
    assert_eq!(dap.finish().code(), Some(0));
}

/// A session of `qb64rust dap` on a debug build: `initialize`, then `launch` with `extra` merged into its
/// arguments, the function breakpoints and the breakpoints by line of the main file (`lines`), and
/// `configurationDone`. The program then runs.
fn dap_launch(exe: &Path, functions: &[&str], lines: &[u64], extra: serde_json::Value) -> support::dap::Dap {
    let mut cmd = compiler();
    cmd.current_dir(exe.parent().unwrap()).arg("dap");
    launch_session(support::dap::Dap::start(cmd), exe, functions, lines, extra)
}

/// A session of the toolchain's `lldb-dap` itself (the one the proxy starts), with no proxy, in the environment the
/// proxy gives it (the measurements of task 3.1 of `m5-dap-proxy`).
#[cfg(windows)]
fn lldb_dap_launch(exe: &Path, functions: &[&str], lines: &[u64]) -> support::dap::Dap {
    use qb64rust_driver::toolchain;
    let found = toolchain::find(qb64rust_base::Platform::host(), None, None).expect("a C++ toolchain");
    let mut cmd = Command::new(toolchain::lldb_dap(&found, None).expect("lldb-dap"));
    cmd.current_dir(exe.parent().unwrap())
        .envs(qb64rust_dap::LLDB_ENV.iter().copied());
    launch_session(
        support::dap::Dap::start(cmd),
        exe,
        functions,
        lines,
        serde_json::json!({}),
    )
}

fn launch_session(
    mut dap: support::dap::Dap,
    exe: &Path,
    functions: &[&str],
    lines: &[u64],
    extra: serde_json::Value,
) -> support::dap::Dap {
    use serde_json::json;
    dap.ok(
        "initialize",
        json!({"adapterID": "qb64rust", "linesStartAt1": true, "columnsStartAt1": true}),
    );
    let mut args = json!({"program": exe, "cwd": exe.parent().unwrap(), "env": {"QB64PE_NOPROMPT": "y"}});
    if let (Some(a), Some(e)) = (args.as_object_mut(), extra.as_object()) {
        a.extend(e.clone());
    }
    let launch = dap.send("launch", args);
    dap.event("initialized");
    if !functions.is_empty() {
        let bps: Vec<_> = functions.iter().map(|f| json!({"name": f})).collect();
        dap.ok("setFunctionBreakpoints", json!({"breakpoints": bps}));
    }
    if !lines.is_empty() {
        let bas = exe.with_extension("bas");
        let bps: Vec<_> = lines.iter().map(|l| json!({"line": l})).collect();
        dap.ok("setBreakpoints", json!({"source": {"path": bas}, "breakpoints": bps}));
    }
    dap.ok("configurationDone", json!({}));
    let r = dap.response(launch);
    assert_eq!(r["success"], true, "launch: {r}");
    dap
}

/// The top frame of the thread of a `stopped` event: its name, line and column.
#[cfg(windows)]
fn dap_top(dap: &mut support::dap::Dap, stopped: &serde_json::Value) -> (String, u64, u64) {
    let thread = stopped["body"]["threadId"].clone();
    let st = dap.ok("stackTrace", serde_json::json!({"threadId": thread, "levels": 1}));
    let f = &st["stackFrames"][0];
    (
        f["name"].as_str().unwrap_or("").to_string(),
        f["line"].as_u64().unwrap_or(0),
        f["column"].as_u64().unwrap_or(0),
    )
}

/// Measured (task 3.1 of `m5-dap-proxy`, design "Measured"), the clone's `lldb-dap` alone: a function breakpoint on
/// `QBMAIN` stops in `qbx.cpp`, before any BASIC line; `evaluate` of `(unsigned long long)<c_name>` gives the
/// address in decimal, `readMemory` there the value's bytes (base64), `writeMemory` changes it; `dataBreakpointInfo`
/// of one of `lldb-dap`'s own variables gives a `dataId` `<hex address>/<size>`; libqb's `qbs_set` and
/// `qbs_new_txt_len`, which have no debug information, can be called through function pointers of their C types;
/// `` `thread jump --line n`` in the `repl` context moves the next line. Windows only: it measures the toolchain's
/// `lldb-dap`; Ubuntu's 19 and 20 have no `writeMemory` and end when sent one (`m7-linux` design, "Measured"), which
/// the adapter's own tests cover (`set_value_without_write_memory`).
#[test]
#[cfg(windows)]
#[ignore = "needs the QB64pe reference clone"]
fn lldb_dap_measured_memory() {
    use serde_json::json;
    let d = scratch("dap-measure");
    let program = "$CONSOLE:ONLY\nDIM SHARED total AS LONG\ns$ = \"hi\"\ntotal = 7\ntotal = total + 1\n\
                   PRINT total; s$\nSYSTEM\n";
    let exe = debug_build(&d, "probe", program);
    let mut dap = lldb_dap_launch(&exe, &["QBMAIN"], &[5]);
    let s = dap.event("stopped");
    let thread = s["body"]["threadId"].clone();
    let st = dap.ok("stackTrace", json!({"threadId": thread, "levels": 1}));
    assert!(
        st["stackFrames"][0]["name"].as_str().unwrap().starts_with("QBMAIN"),
        "{st}"
    );
    assert_eq!(st["stackFrames"][0]["source"]["name"], "qbx.cpp", "{st}");
    dap.ok("continue", json!({"threadId": thread}));
    let s = dap.event("stopped");
    assert_eq!(dap_top(&mut dap, &s).1, 5);
    let st = dap.ok("stackTrace", json!({"threadId": thread, "levels": 1}));
    let frame = st["stackFrames"][0]["id"].clone();
    let watch = |dap: &mut support::dap::Dap, e: &str| {
        dap.ok(
            "evaluate",
            json!({"expression": e, "frameId": frame, "context": "watch"}),
        )["result"]
            .as_str()
            .unwrap()
            .to_string()
    };
    let addr: u64 = watch(&mut dap, "(unsigned long long)__LONG_TOTAL").parse().unwrap();
    let r = dap.ok(
        "readMemory",
        json!({"memoryReference": format!("0x{addr:x}"), "count": 4}),
    );
    assert_eq!(r["data"], "BwAAAA==", "7 as a LONG: {r}");
    dap.ok(
        "writeMemory",
        json!({"memoryReference": format!("0x{addr:x}"), "data": "KgAAAA=="}),
    );
    assert_eq!(watch(&mut dap, "*__LONG_TOTAL"), "42");
    let sc = dap.ok("scopes", json!({"frameId": frame}));
    let locals = sc["scopes"][0]["variablesReference"].clone();
    let v = dap.ok("variables", json!({"variablesReference": locals}));
    let name = v["variables"][0]["name"].clone();
    let i = dap.ok(
        "dataBreakpointInfo",
        json!({"variablesReference": locals, "name": name}),
    );
    let id = i["dataId"].as_str().unwrap();
    let (hex, size) = id.split_once('/').unwrap();
    assert!(
        u64::from_str_radix(hex, 16).is_ok() && size.parse::<u64>().is_ok(),
        "{id}"
    );
    let set = "((void*(*)(void*,void*))&qbs_set)((void*)__STRING_S, \
               ((void*(*)(const char*,int))&qbs_new_txt_len)(\"xyz\", 3))";
    watch(&mut dap, set);
    assert_eq!(watch(&mut dap, "__STRING_S->len"), "3");
    let j = dap.ok(
        "evaluate",
        json!({"expression": "`thread jump --line 4", "frameId": frame, "context": "repl"}),
    );
    assert!(!j["result"].as_str().unwrap().contains("error:"), "{j}");
    assert_eq!(dap_top(&mut dap, &s).1, 4);
    dap.ok("disconnect", json!({"terminateDebuggee": true}));
    assert_eq!(dap.finish().code(), Some(0));
}

/// Measured (task 3.1), the clone's `lldb-dap` alone: from the `QBMAIN` breakpoint, `next` reaches the main file
/// through `qbx.cpp`, `maindata.txt`, `mainerr.txt` and `main0.txt` (22 steps on 2026-10-25); a `dataId` of the
/// proxy's form stops with reason `data breakpoint` at the line that writes the value; a `pause` stops the process
/// on a thread of its own (reason `exception`), while the program's thread is at the loop's line; `lldb-dap`'s
/// `threads` need not list the program's thread at all; the program's output comes as `output` events of category
/// `stdout`. Windows only, as `lldb_dap_measured_memory`: Ubuntu's `lldb-dap` 19 and 20 name a stop at a data
/// breakpoint `breakpoint` (`m7-linux` design, "Measured"), which the adapter names `data breakpoint`.
#[test]
#[cfg(windows)]
#[ignore = "needs the QB64pe reference clone"]
fn lldb_dap_measured_stops() {
    use serde_json::json;
    let d = scratch("dap-measure2");
    let program = "$CONSOLE:ONLY\nDIM SHARED total AS LONG\nPRINT \"start\"\ntotal = 1\ntotal = total + 1\nx = 0\n\
                   DO: x = x + 1: LOOP\n";
    let exe = debug_build(&d, "probe2", program);
    let mut dap = lldb_dap_launch(&exe, &["QBMAIN"], &[]);
    let s = dap.event("stopped");
    let thread = s["body"]["threadId"].clone();
    let mut files = Vec::new();
    for _ in 0..200 {
        let st = dap.ok("stackTrace", json!({"threadId": thread, "levels": 1}));
        let file = st["stackFrames"][0]["source"]["name"]
            .as_str()
            .unwrap_or("")
            .to_string();
        if !files.contains(&file) {
            files.push(file.clone());
        }
        if file == "probe2.bas" {
            break;
        }
        dap.ok("next", json!({"threadId": thread}));
        dap.event("stopped");
    }
    eprintln!("lldb-dap entry files: {files:?}");
    assert_eq!(files.first().map(String::as_str), Some("qbx.cpp"));
    assert_eq!(files.last().map(String::as_str), Some("probe2.bas"));
    let st = dap.ok("stackTrace", json!({"threadId": thread, "levels": 1}));
    let frame = st["stackFrames"][0]["id"].clone();
    let r = dap.ok(
        "evaluate",
        json!({"expression": "(unsigned long long)__LONG_TOTAL", "frameId": frame, "context": "watch"}),
    );
    let addr: u64 = r["result"].as_str().unwrap().parse().unwrap();
    dap.ok(
        "setDataBreakpoints",
        json!({"breakpoints": [{"dataId": format!("{addr:X}/4"), "accessType": "write"}]}),
    );
    dap.ok("continue", json!({"threadId": thread}));
    let s = dap.event("stopped");
    assert_eq!(s["body"]["reason"], "data breakpoint", "{s}");
    assert_eq!(dap_top(&mut dap, &s).1, 4, "the line that writes it");
    dap.ok("setDataBreakpoints", json!({"breakpoints": []}));
    dap.ok("continue", json!({"threadId": thread}));
    std::thread::sleep(Duration::from_secs(1));
    dap.ok("pause", json!({"threadId": thread}));
    let s = dap.event("stopped");
    assert_eq!(s["body"]["reason"], "exception", "{s}");
    assert_ne!(s["body"]["threadId"], thread, "a thread of its own: {s}");
    let top = dap_top(&mut dap, &json!({"body": {"threadId": thread}}));
    assert!(top.0.starts_with("QBMAIN") && top.1 == 7, "{top:?}");
    let out = dap.drain_events("output");
    assert!(
        out.iter()
            .any(|o| o["body"]["category"] == "stdout" && o["body"]["output"].as_str().unwrap().contains("start")),
        "{out:?}"
    );
    dap.ok("disconnect", json!({"terminateDebuggee": true}));
    assert_eq!(dap.finish().code(), Some(0));
}

/// The variables a reference lists: name to (value, type, reference).
fn dap_vars(dap: &mut support::dap::Dap, reference: &serde_json::Value) -> Vec<(String, String, String, i64)> {
    let v = dap.ok("variables", serde_json::json!({"variablesReference": reference}));
    v["variables"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| {
            (
                x["name"].as_str().unwrap_or("").to_string(),
                x["value"].as_str().unwrap_or("").to_string(),
                x["type"].as_str().unwrap_or("").to_string(),
                x["variablesReference"].as_i64().unwrap_or(0),
            )
        })
        .collect()
}

/// The frames `stackTrace` gives the program's thread: name and line.
fn dap_frames(dap: &mut support::dap::Dap, stopped: &serde_json::Value) -> Vec<(String, u64, i64)> {
    let st = dap.ok(
        "stackTrace",
        serde_json::json!({"threadId": stopped["body"]["threadId"]}),
    );
    st["stackFrames"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| {
            (
                f["name"].as_str().unwrap().to_string(),
                f["line"].as_u64().unwrap(),
                f["id"].as_i64().unwrap(),
            )
        })
        .collect()
}

/// The next `stopped` event, its reason and the top frame's name and line.
fn dap_stop(dap: &mut support::dap::Dap) -> (serde_json::Value, String, String, u64) {
    let s = dap.event("stopped");
    let frames = dap_frames(dap, &s);
    let (name, line) = frames.first().map_or((String::new(), 0), |f| (f.0.clone(), f.1));
    let reason = s["body"]["reason"].as_str().unwrap_or("").to_string();
    (s, reason, name, line)
}

/// What the program printed (the `stdout` output events so far).
fn dap_output(dap: &mut support::dap::Dap) -> String {
    dap.drain_events("output")
        .iter()
        .filter(|o| o["body"]["category"] == "stdout")
        .map(|o| o["body"]["output"].as_str().unwrap_or("").to_string())
        .collect()
}

/// The program of the spec's scenario "Each kind" (spec `editor/debug-adapter`, "Variables"), with a SUB called
/// from another SUB.
const DAP_KINDS: &str = "$CONSOLE:ONLY\nTYPE pt\n    x AS INTEGER\n    nm AS STRING * 4\nEND TYPE\n\
DIM SHARED total AS LONG\nDIM s AS STRING\nDIM a(1 TO 3) AS SINGLE\nDIM p AS pt\n\
total = 7: s = \"hi\": a(2) = 1.5: p.x = 3: p.nm = \"abcd\"\nCALL outer(5)\nPRINT total\nSYSTEM\n\
SUB outer (k AS LONG)\n    DIM y AS LONG\n    y = k * 2\n    CALL show(y)\nEND SUB\n\
SUB show (n AS LONG)\n    STATIC calls AS INTEGER\n    DIM x AS SINGLE\n    x = n + 0.5\n    calls = calls + 1\n\
    total = total + n\nEND SUB\n";

/// "Stop on entry": the first statement is on line 3, after a metacommand and a comment.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn dap_stop_on_entry() {
    use serde_json::json;
    let d = scratch("dap-entry");
    let exe = debug_build(&d, "entry", "$CONSOLE:ONLY\n' first\nx = 1\nPRINT x\nSYSTEM\n");
    let mut dap = dap_launch(&exe, &[], &[], json!({"stopOnEntry": true}));
    let (_, reason, name, line) = dap_stop(&mut dap);
    assert_eq!((reason.as_str(), name.as_str(), line), ("entry", "Main module", 3));
    let t = dap.ok("threads", json!({}));
    assert_eq!(t["threads"].as_array().unwrap().len(), 1, "{t}");
    assert_eq!(t["threads"][0]["name"], "Program");
    dap.ok("continue", json!({"threadId": t["threads"][0]["id"]}));
    dap.event("exited");
    dap.ok("disconnect", json!({}));
    assert_eq!(dap.finish().code(), Some(0));
}

/// "Stop on entry with many variables": more setup than the adapter steps through.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn dap_stop_on_entry_with_many_variables() {
    use serde_json::json;
    let d = scratch("dap-entry-many");
    let arrays: String = (0..150).map(|i| format!("DIM SHARED a{i}(10) AS LONG\n")).collect();
    let exe = debug_build(&d, "many", &format!("$CONSOLE:ONLY\n{arrays}x = 1\nPRINT x\nSYSTEM\n"));
    let mut dap = dap_launch(&exe, &[], &[], json!({"stopOnEntry": true}));
    let (s, reason, name, line) = dap_stop(&mut dap);
    assert_eq!((reason.as_str(), name.as_str(), line), ("entry", "Main module", 152));
    dap.ok("continue", json!({"threadId": s["body"]["threadId"]}));
    dap.event("exited");
    dap.ok("disconnect", json!({}));
    assert_eq!(dap.finish().code(), Some(0));
}

/// "Stop on entry at a breakpoint": with a breakpoint of each kind on the first statement, in straight code and in a
/// loop, the program stops there once at its start, and later where the breakpoint says.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn dap_stop_on_entry_at_a_breakpoint() {
    use serde_json::json;
    let d = scratch("dap-entry-breakpoint");
    let straight = debug_build(&d, "straight", "$CONSOLE:ONLY\nx = x + 1\nPRINT x\nSYSTEM\n");
    // Four passes, `x` from 0 to 3 at line 3.
    let around = debug_build(&d, "loop", "$CONSOLE:ONLY\nDO\nx = x + 1\nLOOP UNTIL x > 3\nSYSTEM\n");
    let (plain, never) = (json!({}), json!({"condition": "x = 99"}));
    let (log, second) = (json!({"logMessage": "x is {x}"}), json!({"hitCondition": "2"}));
    let cases = [
        (&straight, 2, &plain, vec!["breakpoint"], 0),
        (&straight, 2, &never, vec!["entry"], 0),
        (&straight, 2, &log, vec!["entry"], 1),
        (&straight, 2, &second, vec!["entry"], 0),
        (&around, 3, &plain, vec!["breakpoint"; 4], 0),
        (&around, 3, &never, vec!["entry"], 0),
        (
            &around,
            3,
            &json!({"condition": "x = 2"}),
            vec!["entry", "breakpoint"],
            0,
        ),
        (&around, 3, &log, vec!["entry"], 4),
        (
            &around,
            3,
            &second,
            vec!["entry", "breakpoint", "breakpoint", "breakpoint"],
            0,
        ),
    ];
    for (exe, line, kind, stops, messages) in cases {
        let mut breakpoint = kind.clone();
        breakpoint["line"] = json!(line);
        let mut cmd = compiler();
        cmd.current_dir(exe.parent().unwrap()).arg("dap");
        let mut dap = support::dap::Dap::start(cmd);
        dap.ok("initialize", json!({"adapterID": "qb64rust"}));
        let launch = dap.send("launch", json!({"program": exe, "noPrompt": true, "stopOnEntry": true}));
        dap.event("initialized");
        dap.ok(
            "setBreakpoints",
            json!({"source": {"path": exe.with_extension("bas")}, "breakpoints": [breakpoint]}),
        );
        dap.ok("configurationDone", json!({}));
        assert_eq!(dap.response(launch)["success"], true);
        for stop in stops {
            let (s, reason, _, at) = dap_stop(&mut dap);
            assert_eq!((reason.as_str(), at), (stop, line), "{breakpoint}");
            dap.ok("continue", json!({"threadId": s["body"]["threadId"]}));
        }
        dap.event("exited");
        assert!(dap.drain_events("stopped").is_empty(), "one more stop: {breakpoint}");
        let said = dap.drain_events("output");
        let logged = said
            .iter()
            .filter(|o| o["body"]["output"].as_str().is_some_and(|t| t.starts_with("x is ")));
        assert_eq!(logged.count(), messages, "{breakpoint}");
        dap.ok("disconnect", json!({}));
        assert_eq!(dap.finish().code(), Some(0));
    }
}

/// Spec `editor/debug-adapter`, "A debug build can be debugged after its objects are gone" (task 5.2 of `m8-macos`):
/// on macOS a debug build writes `<exe>.dSYM`, and with the build folder removed a breakpoint by line still stops
/// there; a plain build removes the `.dSYM` and writes none.
#[test]
#[cfg(target_os = "macos")]
#[ignore = "builds a program"]
fn dap_debugs_from_the_dsym_on_macos() {
    use serde_json::json;
    let d = scratch("dap-dsym");
    let exe = debug_build(&d, "dsym", "$CONSOLE:ONLY\nx = 1\nx = x + 1\nPRINT x\nSYSTEM\n");
    let dsym = qb64rust_driver::build::dsym_path(&exe);
    assert!(dsym.is_dir(), "no {}", dsym.display());
    let mut folder = exe.clone().into_os_string();
    folder.push(".qb64rust");
    let _ = std::fs::remove_dir_all(&folder);
    let mut dap = dap_launch(&exe, &[], &[3], json!({}));
    let (s, reason, name, line) = dap_stop(&mut dap);
    assert_eq!((reason.as_str(), name.as_str(), line), ("breakpoint", "Main module", 3));
    dap.ok("continue", json!({"threadId": s["body"]["threadId"]}));
    dap.event("exited");
    dap.ok("disconnect", json!({}));
    assert_eq!(dap.finish().code(), Some(0));
    let o = qb64rust_build(&d, &["-q", "-x", "dsym.bas", "-o", exe.to_str().unwrap()]);
    assert!(o.status.success(), "{}", stdout(&o));
    assert!(!dsym.exists(), "a plain build left {}", dsym.display());
}

/// "The stack in BASIC terms", "Variables" (each kind, a frame further down), "Evaluate in BASIC terms" (hover,
/// hex), "Set value" (a number, out of range): a breakpoint in a SUB called from another SUB.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn dap_stack_variables_evaluate_set() {
    use serde_json::json;
    let d = scratch("dap-kinds");
    let exe = debug_build(&d, "kinds", DAP_KINDS);
    let mut dap = dap_launch(&exe, &[], &[24], json!({}));
    let (s, reason, _, _) = dap_stop(&mut dap);
    assert_eq!(reason, "breakpoint");
    let frames = dap_frames(&mut dap, &s);
    let names: Vec<(&str, u64)> = frames.iter().map(|f| (f.0.as_str(), f.1)).collect();
    assert_eq!(names, [("SUB show", 24), ("SUB outer", 17), ("Main module", 11)]);
    let scopes = dap.ok("scopes", json!({"frameId": frames[0].2}));
    assert_eq!(scopes["scopes"][0]["name"], "Locals");
    assert_eq!(scopes["scopes"][1]["name"], "Main module");
    let locals = dap_vars(&mut dap, &scopes["scopes"][0]["variablesReference"]);
    let short: Vec<(&str, &str, &str)> = locals
        .iter()
        .map(|v| (v.0.as_str(), v.1.as_str(), v.2.as_str()))
        .collect();
    assert_eq!(
        short,
        [("N", "10", "LONG"), ("CALLS", "1", "INTEGER"), ("X", "10.5", "SINGLE")]
    );
    let main = dap_vars(&mut dap, &scopes["scopes"][1]["variablesReference"]);
    let get = |n: &str| {
        main.iter()
            .find(|v| v.0 == n)
            .unwrap_or_else(|| panic!("{n}: {main:?}"))
            .clone()
    };
    assert_eq!(get("TOTAL").1, "7");
    assert_eq!(get("S").1, "\"hi\"");
    let a = get("A");
    assert_eq!(a.1, "(1 TO 3) AS SINGLE");
    let elements = dap_vars(&mut dap, &json!(a.3));
    let e: Vec<(&str, &str)> = elements.iter().map(|v| (v.0.as_str(), v.1.as_str())).collect();
    assert_eq!(e, [("A(1)", "0"), ("A(2)", "1.5"), ("A(3)", "0")]);
    let members = dap_vars(&mut dap, &json!(get("P").3));
    let m: Vec<(&str, &str)> = members.iter().map(|v| (v.0.as_str(), v.1.as_str())).collect();
    assert_eq!(m, [("X", "3"), ("NM", "\"abcd\"")]);
    // The caller's own locals, read in its frame.
    let outer = dap.ok("scopes", json!({"frameId": frames[1].2}));
    let o = dap_vars(&mut dap, &outer["scopes"][0]["variablesReference"]);
    let o: Vec<(&str, &str)> = o.iter().map(|v| (v.0.as_str(), v.1.as_str())).collect();
    assert_eq!(o, [("K", "5"), ("Y", "10")]);
    // Hover from the SUB: the main module's TOTAL; an element; a member; hex; a name of neither.
    let ev = |dap: &mut support::dap::Dap, e: &str| {
        dap.request(
            "evaluate",
            json!({"expression": e, "frameId": frames[0].2, "context": "hover"}),
        )
    };
    assert_eq!(ev(&mut dap, "total")["body"]["result"], "7");
    assert_eq!(ev(&mut dap, "a(2)")["body"]["result"], "1.5");
    assert_eq!(ev(&mut dap, "p.nm")["body"]["result"], "\"abcd\"");
    assert_eq!(ev(&mut dap, "n,h")["body"]["result"], "&HA");
    let none = ev(&mut dap, "nosuch");
    assert_eq!(none["success"], false);
    assert!(
        none["message"].as_str().unwrap().contains("not a variable here"),
        "{none}"
    );
    // Set value: a LONG, and an INTEGER out of range.
    let set = dap.request(
        "setExpression",
        json!({"expression": "total", "value": "42", "frameId": frames[0].2}),
    );
    assert_eq!(set["body"]["value"], "42", "{set}");
    let bad = dap.request(
        "setExpression",
        json!({"expression": "calls", "value": "40000", "frameId": frames[0].2}),
    );
    assert_eq!(bad["success"], false, "{bad}");
    assert_eq!(ev(&mut dap, "calls")["body"]["result"], "1");
    // A STRING through libqb's own assignment.
    let set = dap.request(
        "setExpression",
        json!({"expression": "s", "value": "\"x\" + CHR$(0)", "frameId": frames[0].2}),
    );
    assert_eq!(set["body"]["value"], "\"x\" + CHR$(0)", "{set}");
    dap.ok("continue", json!({"threadId": s["body"]["threadId"]}));
    dap.event("exited");
    let out = dap_output(&mut dap);
    assert!(out.contains(" 52 "), "42 + 10 printed: {out:?}");
    dap.ok("disconnect", json!({}));
    assert_eq!(dap.finish().code(), Some(0));
}

/// "A list or a map in the variables view" (task 6.3 of `lists-and-maps`, design D13): a list of two items and a
/// map of none show their type and count with no children, and so does a record's member that is a list, also in
/// a record nothing has stored into. `evaluate` answers the same.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn dap_lists_and_maps() {
    use serde_json::json;
    let d = scratch("dap-colls");
    let program = "$EXTENSIONS:COLLECTIONS\n$CONSOLE:ONLY\nTYPE Team\n    members AS LIST OF STRING\nEND TYPE\n\
                   DIM names AS LIST OF STRING, ages AS MAP OF STRING TO LONG, t AS Team, u AS Team\n\
                   names.Add \"a\": names.Add \"b\"\nt.members.Add \"m\"\nPRINT names.Count\nSYSTEM\n";
    let exe = debug_build(&d, "colls", program);
    let mut dap = dap_launch(&exe, &[], &[9], json!({}));
    let (s, reason, _, line) = dap_stop(&mut dap);
    assert_eq!((reason.as_str(), line), ("breakpoint", 9));
    let frames = dap_frames(&mut dap, &s);
    let scopes = dap.ok("scopes", json!({"frameId": frames[0].2}));
    let main = dap_vars(&mut dap, &scopes["scopes"][1]["variablesReference"]);
    let get = |n: &str| {
        main.iter()
            .find(|v| v.0 == n)
            .unwrap_or_else(|| panic!("{n}: {main:?}"))
            .clone()
    };
    assert_eq!(
        get("NAMES"),
        ("NAMES".into(), "2 items".into(), "LIST OF STRING".into(), 0)
    );
    assert_eq!(
        get("AGES"),
        ("AGES".into(), "0 items".into(), "MAP OF STRING TO LONG".into(), 0)
    );
    for (record, count) in [("T", "1 item"), ("U", "0 items")] {
        let members = dap_vars(&mut dap, &json!(get(record).3));
        assert_eq!(
            members,
            [("MEMBERS".into(), count.into(), "LIST OF STRING".into(), 0)],
            "{record}"
        );
    }
    let ev = |dap: &mut support::dap::Dap, e: &str| {
        dap.request(
            "evaluate",
            json!({"expression": e, "frameId": frames[0].2, "context": "hover"}),
        )
    };
    assert_eq!(ev(&mut dap, "names")["body"]["result"], "2 items");
    assert_eq!(ev(&mut dap, "t.members")["body"]["result"], "1 item");
    dap.ok("continue", json!({"threadId": s["body"]["threadId"]}));
    dap.event("exited");
    dap.ok("disconnect", json!({}));
    assert_eq!(dap.finish().code(), Some(0));
}

/// A reference to a shared record in the variables view (OpenSpec change `ref-type`, design D11): its type, and
/// whether it is `NOTHING`; of a variable, a parameter, an array's element and a record's member.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn dap_shared_records() {
    use serde_json::json;
    let d = scratch("dap-refs");
    let program = "$EXTENSIONS:QB64RUST\n$CONSOLE:ONLY\nREF TYPE City\n    n AS LONG\nEND TYPE\n\
                   TYPE Order\n    dest AS City OR NOTHING\nEND TYPE\nDIM a AS City = NEW City(n = 4)\n\
                   DIM b AS City OR NOTHING\nDIM o AS Order\nDIM q(2) AS City OR NOTHING\nq(1) = a\n\
                   Show(a, b)\nPRINT a.n\nSYSTEM\nSUB Show (x AS City, y AS City OR NOTHING)\n    PRINT x.n\nEND SUB\n";
    let exe = debug_build(&d, "refs", program);
    let mut dap = dap_launch(&exe, &[], &[18], json!({}));
    let (s, reason, _, line) = dap_stop(&mut dap);
    assert_eq!((reason.as_str(), line), ("breakpoint", 18));
    let frames = dap_frames(&mut dap, &s);
    let scopes = dap.ok("scopes", json!({"frameId": frames[0].2}));
    let own = dap_vars(&mut dap, &scopes["scopes"][0]["variablesReference"]);
    let main = dap_vars(&mut dap, &scopes["scopes"][1]["variablesReference"]);
    let city = "City (a shared record)";
    assert_eq!(
        own,
        [
            ("X".into(), city.into(), "REF City".into(), 0),
            ("Y".into(), "NOTHING".into(), "REF City OR NOTHING".into(), 0)
        ]
    );
    let get = |n: &str| {
        main.iter()
            .find(|v| v.0 == n)
            .unwrap_or_else(|| panic!("{n}: {main:?}"))
    };
    assert_eq!((get("A").1.as_str(), get("A").3), (city, 0));
    assert_eq!((get("B").1.as_str(), get("B").3), ("NOTHING", 0));
    let (o, q) = (get("O").3, get("Q").3);
    let dest = dap_vars(&mut dap, &json!(o));
    assert_eq!(
        dest,
        [("DEST".into(), "NOTHING".into(), "REF City OR NOTHING".into(), 0)]
    );
    let items = dap_vars(&mut dap, &json!(q));
    let items: Vec<&str> = items.iter().map(|v| v.1.as_str()).collect();
    assert_eq!(items, ["NOTHING", city, "NOTHING"]);
    dap.ok("continue", json!({"threadId": s["body"]["threadId"]}));
    dap.event("exited");
    dap.ok("disconnect", json!({}));
    assert_eq!(dap.finish().code(), Some(0));
}

/// "Stepping by BASIC line": into a SUB, out of it, into a FUNCTION of an included file, and `next` past a
/// handler's `RESUME`.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn dap_stepping() {
    use serde_json::json;
    let d = scratch("dap-steps");
    std::fs::write(
        d.join("lib.bi"),
        "FUNCTION twice& (k AS LONG)\n    twice& = 2 * k\nEND FUNCTION\n",
    )
    .unwrap();
    let program = "$CONSOLE:ONLY\nx = 1\nCALL show(x)\ny& = twice&(3)\nPRINT y&\nSYSTEM\nSUB show (n)\n    n = n + 1\n\
                   PRINT n\nEND SUB\n'$INCLUDE:'lib.bi'\n";
    let exe = debug_build(&d, "steps", program);
    let mut dap = dap_launch(&exe, &[], &[3], json!({}));
    let (s, _, _, line) = dap_stop(&mut dap);
    assert_eq!(line, 3);
    let thread = s["body"]["threadId"].clone();
    let step = |dap: &mut support::dap::Dap, how: &str| {
        dap.ok(how, json!({"threadId": thread}));
        let (s, reason, name, line) = dap_stop(dap);
        let st = dap.ok("stackTrace", json!({"threadId": s["body"]["threadId"], "levels": 1}));
        let file = st["stackFrames"][0]["source"]["name"]
            .as_str()
            .unwrap_or("")
            .to_string();
        (reason, name, file, line)
    };
    assert_eq!(
        step(&mut dap, "stepIn"),
        ("step".into(), "SUB show".into(), "steps.bas".into(), 8)
    );
    assert_eq!(
        step(&mut dap, "stepOut"),
        ("step".into(), "Main module".into(), "steps.bas".into(), 4)
    );
    assert_eq!(
        step(&mut dap, "stepIn"),
        ("step".into(), "FUNCTION twice&".into(), "lib.bi".into(), 2)
    );
    assert_eq!(step(&mut dap, "next").3, 3, "END FUNCTION");
    assert_eq!(
        step(&mut dap, "next"),
        ("step".into(), "Main module".into(), "steps.bas".into(), 5)
    );
    dap.ok("disconnect", json!({}));
    assert_eq!(dap.finish().code(), Some(0));

    // `stepIn` on `END SUB` goes past the rest of the CALL to the next line.
    let mut dap = dap_launch(&exe, &[], &[10], json!({}));
    let (s, _, name, line) = dap_stop(&mut dap);
    assert_eq!((name.as_str(), line), ("SUB show", 10));
    dap.ok("stepIn", json!({"threadId": s["body"]["threadId"]}));
    let (_, reason, name, line) = dap_stop(&mut dap);
    assert_eq!((reason.as_str(), name.as_str(), line), ("step", "Main module", 4));
    dap.ok("disconnect", json!({}));
    assert_eq!(dap.finish().code(), Some(0));

    let program = "$CONSOLE:ONLY\nON ERROR GOTO h\nn = -1\ns$ = CHR$(n)\nPRINT s$\nSYSTEM\nh:\nn = 65\nRESUME\n";
    let exe = debug_build(&d, "retry", program);
    let mut dap = dap_launch(&exe, &[], &[9], json!({}));
    let (s, _, _, line) = dap_stop(&mut dap);
    assert_eq!(line, 9);
    let thread = s["body"]["threadId"].clone();
    for _ in 0..2 {
        dap.ok("next", json!({"threadId": thread}));
        let s = dap.event("stopped");
        let st = dap.ok("stackTrace", json!({"threadId": s["body"]["threadId"], "levels": 1}));
        let f = &st["stackFrames"][0];
        assert_eq!(f["source"]["name"], "retry.bas", "{st}");
        assert!(f["line"].as_u64().unwrap() <= 9, "not past the file's end: {st}");
    }
    dap.ok("disconnect", json!({}));
    assert_eq!(dap.finish().code(), Some(0));
}

/// "Stepping by BASIC line": `stepIn` on lines that call no procedure goes one line on each time, also when `lldb`
/// steps into a function of libqb's inline headers and out of it again, back on the same line.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn dap_step_in_on_lines_without_a_call() {
    use serde_json::json;
    let d = scratch("dap-plain-steps");
    let program = "$CONSOLE:ONLY\nx = 1\ny = 2\nz = x + y\ns$ = STR$(z)\nPRINT s$\nSYSTEM\n";
    let exe = debug_build(&d, "plain", program);
    let mut dap = dap_launch(&exe, &[], &[2], json!({}));
    let (s, _, _, line) = dap_stop(&mut dap);
    assert_eq!(line, 2);
    let thread = s["body"]["threadId"].clone();
    for want in 3..=6 {
        dap.ok("stepIn", json!({"threadId": thread}));
        let (_, reason, name, line) = dap_stop(&mut dap);
        assert_eq!((reason.as_str(), name.as_str(), line), ("step", "Main module", want));
    }
    dap.ok("disconnect", json!({}));
    assert_eq!(dap.finish().code(), Some(0));
}

/// "Data breakpoints" and "Set next line".
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn dap_data_breakpoint_and_goto() {
    use serde_json::json;
    let d = scratch("dap-data");
    let program = "$CONSOLE:ONLY\nDIM SHARED total AS LONG\ntotal = 1\nx = 2\nx = 3\ntotal = total + x\nPRINT total\n\
                   SYSTEM\n";
    let exe = debug_build(&d, "data", program);
    let mut dap = dap_launch(&exe, &[], &[4], json!({}));
    let (s, _, _, _) = dap_stop(&mut dap);
    let thread = s["body"]["threadId"].clone();
    let frames = dap_frames(&mut dap, &s);
    let info = dap.ok("dataBreakpointInfo", json!({"name": "total", "frameId": frames[0].2}));
    assert!(info["dataId"].as_str().unwrap().ends_with("/4"), "{info}");
    let big = dap.ok("dataBreakpointInfo", json!({"name": "x", "frameId": frames[0].2}));
    assert!(!big["dataId"].is_null(), "a SINGLE: {big}");
    dap.ok(
        "setDataBreakpoints",
        json!({"breakpoints": [{"dataId": info["dataId"], "accessType": "write"}]}),
    );
    dap.ok("continue", json!({"threadId": thread}));
    let (_, reason, _, line) = dap_stop(&mut dap);
    assert_eq!(
        (reason.as_str(), line),
        ("data breakpoint", 6),
        "stopped at the line that writes it"
    );
    dap.ok("setDataBreakpoints", json!({"breakpoints": []}));
    // Back to line 4 from line 6.
    let source = json!({"path": exe.with_extension("bas")});
    let t = dap.ok("gotoTargets", json!({"source": source, "line": 4}));
    let target = t["targets"][0]["id"].clone();
    assert!(!target.is_null(), "{t}");
    let none = dap.ok("gotoTargets", json!({"source": source, "line": 99}));
    assert_eq!(none["targets"], json!([]));
    dap.ok("goto", json!({"threadId": thread, "targetId": target}));
    let (_, reason, _, line) = dap_stop(&mut dap);
    assert_eq!((reason.as_str(), line), ("goto", 4));
    dap.ok("next", json!({"threadId": thread}));
    let (_, _, _, line) = dap_stop(&mut dap);
    assert_eq!(line, 5, "line 4 ran");
    dap.ok("disconnect", json!({}));
    assert_eq!(dap.finish().code(), Some(0));
}

/// "Stop on a runtime error": with the filter, error 5 on line 3 stops there; without it, a handler runs on.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn dap_error_stop() {
    use serde_json::json;
    let d = scratch("dap-error");
    let program =
        "$CONSOLE:ONLY\nON ERROR GOTO h\nx$ = CHR$(-1)\nPRINT \"after\"\nSYSTEM\nh:\nPRINT \"handled\"\nRESUME NEXT\n";
    let exe = debug_build(&d, "err", program);
    let launch = |filters: serde_json::Value| {
        let mut cmd = compiler();
        cmd.current_dir(&d).arg("dap");
        let mut dap = support::dap::Dap::start(cmd);
        dap.ok("initialize", json!({"adapterID": "qb64rust", "linesStartAt1": true}));
        let l = dap.send("launch", json!({"program": exe, "noPrompt": true}));
        dap.event("initialized");
        dap.ok("setExceptionBreakpoints", json!({"filters": filters}));
        dap.ok("configurationDone", json!({}));
        assert_eq!(dap.response(l)["success"], true);
        dap
    };
    let mut dap = launch(json!(["qbError"]));
    let (s, reason, name, line) = dap_stop(&mut dap);
    assert_eq!((reason.as_str(), name.as_str(), line), ("exception", "Main module", 3));
    assert!(s["body"]["description"].as_str().unwrap().contains("Error 5"), "{s}");
    let info = dap.ok("exceptionInfo", json!({"threadId": s["body"]["threadId"]}));
    assert_eq!(info["description"], "Error 5: Illegal function call");
    dap.ok("disconnect", json!({}));
    assert_eq!(dap.finish().code(), Some(0));
    let mut dap = launch(json!([]));
    dap.event("exited");
    let out = dap_output(&mut dap);
    assert!(out.contains("handled") && out.contains("after"), "{out:?}");
    assert!(dap.drain_events("stopped").is_empty());
    dap.ok("disconnect", json!({}));
    assert_eq!(dap.finish().code(), Some(0));
}

/// "One thread, the program's", scenario "Pause"; and `disconnect` ends a program that would run for ever.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn dap_pause_and_disconnect() {
    use serde_json::json;
    let d = scratch("dap-pause");
    let exe = debug_build(&d, "spin", "$CONSOLE:ONLY\nx = 0\nDO: x = x + 1: LOOP\n");
    let mut dap = dap_launch(&exe, &[], &[], json!({}));
    // Paused once the program runs: the adapter names its thread "Program" from then on. On the `macos-15` runner
    // the program had not started after one second (2026-12-04).
    let start = std::time::Instant::now();
    let t = loop {
        let t = dap.ok("threads", json!({}));
        if t["threads"][0]["name"] == "Program" || start.elapsed() > PROGRAM_LIMIT {
            break t;
        }
        std::thread::sleep(Duration::from_millis(200));
    };
    let thread = t["threads"][0]["id"].clone();
    dap.ok("pause", json!({"threadId": thread}));
    let (s, reason, name, line) = dap_stop(&mut dap);
    assert_eq!((reason.as_str(), name.as_str(), line), ("pause", "Main module", 3));
    let t = dap.ok("threads", json!({}));
    assert_eq!(t["threads"], json!([{"id": s["body"]["threadId"], "name": "Program"}]));
    dap.ok("disconnect", json!({"terminateDebuggee": true}));
    assert_eq!(dap.finish().code(), Some(0));
    std::thread::sleep(Duration::from_millis(500));
    let alive = if cfg!(windows) {
        let o = Command::new("tasklist")
            .args(["/FI", "IMAGENAME eq spin.exe", "/NH"])
            .output()
            .unwrap();
        stdout(&o).contains("spin.exe")
    } else {
        // By its path, which is this test's own.
        let o = Command::new("pgrep").arg("-f").arg(&exe).output().unwrap();
        !stdout(&o).trim().is_empty()
    };
    assert!(!alive, "the program ended with the session");
}

/// "One thread, the program's", scenario "Pause while the program waits": the line, a variable's value and a step, in a
/// loop with `_LIMIT` in a SUB. On Windows `lldb` must be given the DLLs of the wait first (`waits.rs`).
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn dap_pause_while_the_program_waits() {
    use serde_json::json;
    let d = scratch("dap-wait");
    let exe = debug_build(
        &d,
        "waits",
        "$CONSOLE:ONLY\nCALL turn\nSUB turn\nk = 41\nDO\n_LIMIT 2\nk = k + 1\nk = k - 1\nLOOP\nEND SUB\n",
    );
    // At the loop once, so that the program is known to run; then only pauses stop it.
    let mut dap = dap_launch(&exe, &[], &[6], json!({}));
    let (s, reason, name, line) = dap_stop(&mut dap);
    assert_eq!((reason.as_str(), name.as_str(), line), ("breakpoint", "SUB turn", 6));
    let thread = s["body"]["threadId"].clone();
    let bas = exe.with_file_name("waits.bas");
    dap.ok("setBreakpoints", json!({"source": {"path": bas}, "breakpoints": []}));
    for pause in 0..2 {
        dap.ok("continue", json!({"threadId": thread}));
        std::thread::sleep(Duration::from_millis(250));
        dap.ok("pause", json!({"threadId": thread}));
        let (_, reason, name, line) = dap_stop(&mut dap);
        assert_eq!(
            (reason.as_str(), name.as_str(), line),
            ("pause", "SUB turn", 6),
            "pause {pause}"
        );
        let st = dap.ok("stackTrace", json!({"threadId": thread}));
        let frame = st["stackFrames"][0]["id"].clone();
        assert_eq!(st["stackFrames"][1]["line"], 2, "{st}");
        let k = dap.ok(
            "evaluate",
            json!({"expression": "k", "frameId": frame, "context": "watch"}),
        );
        assert_eq!(k["result"], "41");
        dap.ok("next", json!({"threadId": thread}));
        let (_, reason, name, line) = dap_stop(&mut dap);
        assert_eq!((reason.as_str(), name.as_str(), line), ("step", "SUB turn", 7));
    }
    dap.ok("disconnect", json!({"terminateDebuggee": true}));
    assert_eq!(dap.finish().code(), Some(0));
}

/// `stepOut` from a pause in a SUB's wait ends at the line after the `CALL`, as from a breakpoint (spec "Stepping by
/// BASIC line").
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn dap_step_out_of_a_wait() {
    use serde_json::json;
    let d = scratch("dap-wait-out");
    let program = "$CONSOLE:ONLY\nCALL turn\nk = 2\nDO\n_LIMIT 5\nLOOP\nSUB turn\nn = 5\n_DELAY 3\nEND SUB\n";
    let exe = debug_build(&d, "waitout", program);
    let mut dap = dap_launch(&exe, &[], &[8], json!({}));
    let (s, ..) = dap_stop(&mut dap);
    let thread = s["body"]["threadId"].clone();
    dap.ok("continue", json!({"threadId": thread}));
    std::thread::sleep(Duration::from_millis(400));
    dap.ok("pause", json!({"threadId": thread}));
    let (_, reason, name, line) = dap_stop(&mut dap);
    assert_eq!((reason.as_str(), name.as_str(), line), ("pause", "SUB turn", 9));
    dap.ok("stepOut", json!({"threadId": thread}));
    let (_, reason, name, line) = dap_stop(&mut dap);
    assert_eq!((reason.as_str(), name.as_str(), line), ("step", "Main module", 3));
    dap.ok("disconnect", json!({"terminateDebuggee": true}));
    assert_eq!(dap.finish().code(), Some(0));
}

/// A prompt without a line end reaches a pipe before the program waits for its answer (D-132; spec
/// `language/console-and-window`, "A prompt arrives before its answer"), as an editor that shows a program's output needs.
#[test]
#[ignore = "builds a program"]
fn a_prompt_reaches_a_pipe_before_its_answer() {
    use std::io::{Read as _, Write as _};
    let d = scratch("prompt-pipe");
    let program = "$CONSOLE:ONLY\nPRINT \"One\"; \"? \";\nLINE INPUT a$\nLINE INPUT \"Two? \"; b$\n\
         PRINT \"Three? \";\nc$ = INPUT$(1)\nPRINT a$; b$; c$\nSYSTEM\n";
    std::fs::write(d.join("ask.bas"), program).unwrap();
    let exe = d.join("ask.exe");
    let o = qb64rust_build(&d, &["-q", "-x", "ask.bas", "-o", exe.to_str().unwrap()]);
    assert!(o.status.success(), "{}", stdout(&o));
    let mut child = unattended(&exe)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let mut out = child.stdout.take().unwrap();
    // Read on a thread of its own: without the flush the prompt never comes, and the test must end.
    let (send, seen) = std::sync::mpsc::channel();
    let reader = std::thread::spawn(move || {
        let mut byte = [0];
        while out.read(&mut byte).is_ok_and(|n| n == 1) && send.send(byte[0]).is_ok() {}
    });
    let until = |end: &str| {
        let mut got = String::new();
        while !got.ends_with(end) {
            match seen.recv_timeout(PROGRAM_LIMIT) {
                Ok(byte) => got.push(char::from(byte)),
                Err(e) => return Err(format!("{e} after {got:?}")),
            }
        }
        Ok(got)
    };
    let mut answer = |text: &[u8]| child.stdin.as_mut().unwrap().write_all(text).unwrap();
    let first = until("One? ");
    answer(b"a\n");
    let second = until("Two? ");
    answer(b"b\n");
    let third = until("Three? ");
    answer(b"c");
    let last = until("abc");
    let _ = child.kill();
    let _ = child.wait();
    reader.join().unwrap();
    for part in [first, second, third, last] {
        part.unwrap();
    }
}

/// Measured for change `m5-debug-launch` (its design D6, "Measured"): `console` `integratedTerminal` through the
/// proxy. `lldb-dap` asks the client to start a command (`runInTerminal`); the test starts it as a terminal would,
/// with its stdin a pipe, types a number there for the program's `INPUT`, and the program stops at a breakpoint
/// after it with `X` holding the number.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn dap_run_in_terminal() {
    use serde_json::json;
    use std::io::Write as _;
    let d = scratch("dap-terminal");
    let exe = debug_build(&d, "ask", "$CONSOLE:ONLY\nINPUT x\ny = x * 2\nPRINT y\nSYSTEM\n");
    let mut cmd = compiler();
    cmd.current_dir(&d).arg("dap");
    let mut dap = support::dap::Dap::start(cmd);
    dap.ok(
        "initialize",
        json!({"adapterID": "qb64rust", "linesStartAt1": true, "columnsStartAt1": true,
               "supportsRunInTerminalRequest": true}),
    );
    let launch = dap.send(
        "launch",
        json!({"program": exe, "cwd": exe.parent().unwrap(), "noPrompt": true, "console": "integratedTerminal"}),
    );
    // `lldb-dap` asks for the terminal while it handles `launch`, before `initialized`.
    let r = dap.reverse_request("runInTerminal");
    eprintln!("runInTerminal: {r}");
    let a = &r["arguments"];
    let argv: Vec<String> = a["args"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| x.as_str().unwrap().to_string())
        .collect();
    let mut term = Command::new(&argv[0]);
    term.args(&argv[1..])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped());
    if let Some(cwd) = a["cwd"].as_str() {
        term.current_dir(cwd);
    }
    if let Some(env) = a["env"].as_object() {
        for (k, v) in env {
            match v.as_str() {
                Some(v) => term.env(k, v),
                None => term.env_remove(k),
            };
        }
    }
    let mut term = term.spawn().expect("the terminal's command starts");
    dap.reply(&r, json!({"processId": term.id()}));
    dap.event("initialized");
    dap.ok(
        "setBreakpoints",
        json!({"source": {"path": exe.with_extension("bas")}, "breakpoints": [{"line": 3}]}),
    );
    dap.ok("configurationDone", json!({}));
    let l = dap.response(launch);
    assert_eq!(l["success"], true, "launch: {l}");
    term.stdin.as_mut().unwrap().write_all(b"7\r\n").unwrap();
    let (s, reason, name, line) = dap_stop(&mut dap);
    assert_eq!((reason.as_str(), name.as_str(), line), ("breakpoint", "Main module", 3));
    let frames = dap_frames(&mut dap, &s);
    let x = dap.ok(
        "evaluate",
        json!({"expression": "x", "frameId": frames[0].2, "context": "hover"}),
    );
    assert_eq!(x["result"], "7", "{x}");
    dap.ok("disconnect", json!({"terminateDebuggee": true}));
    assert_eq!(dap.finish().code(), Some(0));
    // The launcher may have ended with the program already.
    let _ = term.kill();
    let _ = term.wait();
}

/// Measured for change `m5-debug-launch` (its design D3): `launch`'s `args` reach the program as they are, through
/// the proxy and `lldb-dap`, which joins them into a Windows command line: a word, one with a space (spec
/// `editor/debug-launch`, "Run arguments") and one ending in a backslash.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn dap_args() {
    use serde_json::json;
    let d = scratch("dap-args");
    let program = "$CONSOLE:ONLY\nFOR i = 1 TO _COMMANDCOUNT: PRINT \"[\"; COMMAND$(i); \"]\": NEXT\nSYSTEM\n";
    let exe = debug_build(&d, "args", program);
    let mut dap = dap_launch(&exe, &[], &[], json!({"args": ["a", "b c", "d\\"]}));
    dap.event("exited");
    let out = dap_output(&mut dap).replace("\r\n", "\n");
    assert_eq!(out, "[a]\n[b c]\n[d\\]\n");
    dap.ok("disconnect", json!({}));
    assert_eq!(dap.finish().code(), Some(0));
}

/// "Launch", scenario "Not a debug build".
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn dap_refuses_a_build_without_debug() {
    use serde_json::json;
    let d = scratch("dap-plain");
    std::fs::write(d.join("plain.bas"), SLICE_PROGRAM).unwrap();
    let o = qb64rust_build(&d, &["-q", "-x", "plain.bas", "-o", "plain.exe"]);
    assert!(o.status.success(), "{}", stdout(&o));
    let mut cmd = compiler();
    cmd.current_dir(&d).arg("dap");
    let mut dap = support::dap::Dap::start(cmd);
    dap.ok("initialize", json!({"adapterID": "qb64rust"}));
    let r = dap.request("launch", json!({"program": d.join("plain.exe")}));
    assert_eq!(r["success"], false);
    let message = r["message"].as_str().unwrap();
    assert!(
        message.contains("plain.exe.debug.json") && message.contains("--debug"),
        "{message}"
    );
    dap.ok("disconnect", json!({}));
    assert_eq!(dap.finish().code(), Some(0));
}

/// Scenario "Not a file name": `lsp.bas` is a program.
#[test]
fn lsp_named_program() {
    let d = scratch("lsp-file");
    std::fs::write(d.join("lsp.bas"), SLICE_PROGRAM).unwrap();
    let o = qb64rust(&d, &["lsp.bas", "--dump", "typed"]);
    assert!(o.status.success(), "{}", stdout(&o));
    assert!(stdout(&o).contains("INSTR"), "{}", stdout(&o));
}

/// "Demand report", scenario "A folder of programs": every `.bas` file below the folder is counted, a program the
/// old compiler rejects is left out, and a program with more errors than a compile run reports is counted in full.
/// `VARSEG` of an element of a `_BIT` array stands for any statement not compiled yet (it was `STOP` until
/// `m4-qb64pe-sources`, `RUN` until `m4-statements-metacommands`, `FILES` until `m4-builtins-remaining`, `FOR` over
/// an element of a member array until `m4-left-marked`); when it is, take another.
#[test]
fn report_unsupported_counts_a_folder() {
    let d = scratch("report");
    std::fs::create_dir(d.join("sub")).unwrap();
    std::fs::write(d.join("clean.bas"), SLICE_PROGRAM).unwrap();
    let uses = qb64rust_base::MAX_ERRORS + 5;
    let many = format!("{MARKED_PREAMBLE}{}SYSTEM\n", MARKED.repeat(uses));
    std::fs::write(d.join("sub").join("MANY.BAS"), many).unwrap();
    std::fs::write(d.join("one.bas"), format!("{MARKED_PREAMBLE}{MARKED}SYSTEM\n")).unwrap();
    std::fs::write(d.join("rejected.bas"), format!("{MARKED_PREAMBLE}{MARKED}x =\n")).unwrap();
    std::fs::write(d.join("rejected.err"), "Expected expression\n").unwrap();
    let o = qb64rust(&d, &["--report", "unsupported", "."]);
    assert!(o.status.success(), "{}", stdout(&o));
    let expected = format!(
        "3 programs: 1 without errors, 2 with only \"not supported yet\" errors, 0 with other errors\n\
         1 left out: an .err file beside them (the old compiler rejects them)\n\
         programs  alone   uses  not supported yet\n       \
         2      2 {:>6}  `VARSEG` of a `_BIT` array\n",
        uses + 1
    );
    assert_eq!(stdout(&o), expected);
    // A program the inputs reach more than once, under other spellings too, is counted once.
    let o = qb64rust(&d, &["--report", "unsupported", ".", "sub", "./sub", "one.bas"]);
    assert!(o.status.success(), "{}", stdout(&o));
    assert_eq!(stdout(&o), expected);
}

/// A program with a library block is clean in the demand report, which looks for no file; the dumps show its
/// declarations and calls.
#[test]
fn a_library_block_in_the_report_and_the_dumps() {
    let d = scratch("report-library");
    let program = "$CONSOLE:ONLY\nDECLARE LIBRARY\n    FUNCTION isdigit& (BYVAL c AS LONG)\nEND DECLARE\n\
                   PRINT isdigit&(48)\n";
    std::fs::write(d.join("lib.bas"), program).unwrap();
    let o = qb64rust(&d, &["--report", "unsupported", "lib.bas"]);
    assert!(o.status.success(), "{}", stdout(&o));
    assert!(stdout(&o).starts_with("1 program: 1 without errors"), "{}", stdout(&o));
    // A block with no name needs no lookup, so no clone either.
    for (stage, call) in [
        ("ir", "CallProc ISDIGIT:I32 [Value(Const 48:I32)]"),
        ("cpp", "((int32)isdigit(48))"),
    ] {
        let o = qb64rust(&d, &["--dump", stage, "lib.bas"]);
        assert!(o.status.success(), "{stage}: {}", stdout(&o));
        assert!(stdout(&o).contains(call), "{stage}: {}", stdout(&o));
    }
    let o = qb64rust(&d, &["--dump", "typed", "lib.bas"]);
    assert!(o.status.success(), "{}", stdout(&o));
    assert!(
        stdout(&o).contains("external isdigit of LIBRARY 0 (byval)"),
        "{}",
        stdout(&o)
    );
}

/// "Demand report", scenarios "A program with another error" and "Unknown report".
#[test]
fn report_unsupported_names_programs_with_other_errors() {
    let d = scratch("report-other");
    std::fs::write(d.join("bad.bas"), "$CONSOLE:ONLY\nx =\n").unwrap();
    let o = qb64rust(&d, &["--report", "unsupported", "bad.bas"]);
    assert!(o.status.success(), "{}", stdout(&o));
    assert_eq!(
        stdout(&o),
        "1 program: 0 without errors, 0 with only \"not supported yet\" errors, 1 with other errors\n\
         with other errors:\n       1  bad.bas\n"
    );
    let o = qb64rust(&d, &["--report", "typed", "bad.bas"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(stdout(&o).contains("unknown --report `typed`"), "{}", stdout(&o));
    // Without --report there is one input file, as before.
    let o = qb64rust(&d, &["bad.bas", "bad.bas"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(stdout(&o).contains("more than one input file"), "{}", stdout(&o));
}

/// "Warning report", scenarios "Counts by code" and "A program with errors" (spec `compiler/cli`): the lines per
/// code, then the four warnings; a program with an error is counted and gives none.
#[test]
fn report_warnings_counts_by_code() {
    let d = scratch("report-warnings");
    std::fs::create_dir(d.join("sub")).unwrap();
    std::fs::write(d.join("one.bas"), "$CONSOLE:ONLY\na:\nb:\nPRINT 1\n").unwrap();
    std::fs::write(d.join("sub").join("two.bas"), "$CONSOLE:ONLY\nc:\nSUB S\nEND SUB\n").unwrap();
    let o = qb64rust(&d, &["--report", "warnings", "."]);
    assert!(o.status.success(), "{}", stdout(&o));
    let sep = std::path::MAIN_SEPARATOR;
    let expected = format!(
        "2 programs: 0 with errors, which get no lint warnings\n\
         programs  times  code\n       \
         0      0  used-once\n       \
         1      1  unused-procedure\n       \
         2      3  unused-label\n       \
         0      0  hides-shared\n       \
         0      0  unreachable\n       \
         0      0  undeclared-utf8\n       \
         0      0  pds-function\n       \
         0      0  never-set\n       \
         0      0  single-fraction\n       \
         0      0  sets-clock\n       \
         0      0  chr-above-127\n       \
         0      0  hides-standard-module\n       \
         0      0  gosub-no-return\n       \
         0      0  power-chain\n       \
         0      0  computed-equality\n       \
         0      0  unused-variable\n       \
         0      0  empty-select\n       \
         0      0  duplicate-const\n       \
         0      0  debug-incompatible\n\
         .{sep}one.bas:2:1: warning: label `a` is never used\n\
         .{sep}one.bas:3:1: warning: label `b` is never used\n\
         .{sep}sub{sep}two.bas:2:1: warning: label `c` is never used\n\
         .{sep}sub{sep}two.bas:3:5: warning: SUB `S` is never called\n"
    );
    assert_eq!(stdout(&o), expected);

    std::fs::write(d.join("bad.bas"), "$CONSOLE:ONLY\nd:\nGOTO nowhere\n").unwrap();
    let o = qb64rust(&d, &["--report", "warnings", "bad.bas"]);
    assert!(o.status.success(), "{}", stdout(&o));
    assert!(
        stdout(&o).starts_with("1 program: 1 with errors, which get no lint warnings\n"),
        "{}",
        stdout(&o)
    );
    assert!(!stdout(&o).contains("warning:"), "{}", stdout(&o));
}

/// A lint warning is printed with `-w` as any warning is, and not without it; a program with an error gets the error
/// and no lint warning (spec `compiler/lints`, "When lints run"). The C++ only, so no clone is needed.
#[test]
fn lint_warning_with_w() {
    let d = scratch("lint-w");
    std::fs::write(d.join("p.bas"), "$CONSOLE:ONLY\nagain:\nPRINT 1\nSYSTEM\n").unwrap();
    let o = qb64rust(&d, &["-w", "-z", "p.bas"]);
    assert_eq!(o.status.code(), Some(0), "{}", stdout(&o));
    assert!(
        stdout(&o)
            .lines()
            .any(|l| l == "p.bas:2:1: warning: label `again` is never used"),
        "{}",
        stdout(&o)
    );
    let o = qb64rust(&d, &["-z", "p.bas"]);
    assert_eq!(o.status.code(), Some(0), "{}", stdout(&o));
    assert!(!stdout(&o).contains("warning"), "{}", stdout(&o));

    std::fs::write(
        d.join("e.bas"),
        "$CONSOLE:ONLY\nagain:\nPRINT 1\nSYSTEM\nGOTO nowhere\n",
    )
    .unwrap();
    let o = qb64rust(&d, &["-w", "-z", "e.bas"]);
    assert_eq!(o.status.code(), Some(1), "{}", stdout(&o));
    assert!(stdout(&o).contains("e.bas:5:"), "{}", stdout(&o));
    assert!(!stdout(&o).contains("warning"), "{}", stdout(&o));
}

/// The headers of the warnings `qb64pe -w` gives that the new compiler gives too, as it words them.
const QB64PE_WARNINGS: &[&str] = &[
    "Unused variable",
    "Empty SELECT CASE block",
    "Duplicate constant definition",
    "Feature incompatible with $DEBUG mode",
    "$DEBUG features only work from the IDE",
];

/// The warnings of `-w` output with a header of [`QB64PE_WARNINGS`], each as (file, line, header, detail), sorted
/// and each once. QB64pe prints `file:line: warning: header`, we print `file:line:column: warning: header`; both put
/// the detail on the next line, indented. QB64pe prints its unused variables after the other warnings, and prints
/// a pass's warnings again when it compiles a program twice (`verification\v68_f1_const_same`).
fn qb64pe_warnings(text: &str) -> Vec<(String, u32, String, String)> {
    let lines: Vec<&str> = text.lines().collect();
    let mut found = std::collections::BTreeSet::new();
    for (i, line) in lines.iter().enumerate() {
        let Some((at, header)) = line.split_once(": warning: ") else {
            continue;
        };
        if !QB64PE_WARNINGS.contains(&header) {
            continue;
        }
        let mut parts = at.split(':');
        let (file, line_no) = (parts.next().unwrap(), parts.next().unwrap().parse().unwrap());
        let detail = lines
            .get(i + 1)
            .and_then(|l| l.strip_prefix("    "))
            .unwrap_or("")
            .to_string();
        found.insert((file.to_string(), line_no, header.to_string(), detail));
    }
    found.into_iter().collect()
}

/// QB64pe's warnings (spec `compiler/lints`, "QB64pe's warnings"): for each program of `verification\v68_*`, the
/// warnings of `qb64rust -w -z` with QB64pe's headers are those `qb64pe -w -z` gave, recorded in
/// `verification\v68_warnings\<name>.txt` (by `verification\v68_warnings.py`): file, line, header and detail.
#[test]
#[expect(clippy::disallowed_methods, reason = "QB64pe's recorded messages, not BASIC source")]
fn qbpe_warnings_as_recorded() {
    let verification = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../verification");
    let mut programs: Vec<PathBuf> = std::fs::read_dir(&verification)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| {
            let name = p.file_name().unwrap().to_string_lossy();
            name.starts_with("v68_") && name.ends_with(".bas")
        })
        .collect();
    programs.sort();
    assert!(programs.len() >= 13, "{} v68 programs", programs.len());
    let d = scratch("v68");
    for f in std::fs::read_dir(&verification).unwrap() {
        let p = f.unwrap().path();
        let name = p.file_name().unwrap().to_string_lossy().to_string();
        if name.starts_with("v68_") && (name.ends_with(".bas") || name.ends_with(".bi")) {
            std::fs::copy(&p, d.join(&name)).unwrap();
        }
    }
    let mut compared = 0;
    for p in programs {
        let stem = p.file_stem().unwrap().to_string_lossy().to_string();
        let recorded = std::fs::read_to_string(verification.join("v68_warnings").join(format!("{stem}.txt")))
            .unwrap_or_else(|e| panic!("{stem}: no recording: {e}"));
        let o = qb64rust(&d, &["-w", "-z", &format!("{stem}.bas")]);
        let ours = qb64pe_warnings(&stdout(&o).replace("\r\n", "\n"));
        assert_eq!(ours, qb64pe_warnings(&recorded), "{stem}:\n{}", stdout(&o));
        compared += ours.len();
    }
    assert!(compared >= 40, "only {compared} warnings compared");
}

/// A program whose only diagnostic is a lint warning is built, with `-w` and without it (spec `compiler/lints`,
/// "Hidden without -w").
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn lint_warning_still_builds() {
    let d = scratch("lint-build");
    std::fs::write(d.join("p.bas"), "$CONSOLE:ONLY\nagain:\nPRINT 1\nSYSTEM\n").unwrap();
    let exe = d.join("p.exe");
    let o = qb64rust_build(&d, &["-w", "-x", "p.bas", "-o", exe.to_str().unwrap()]);
    assert_eq!(o.status.code(), Some(0), "{}", stdout(&o));
    assert!(
        stdout(&o).contains("p.bas:2:1: warning: label `again` is never used"),
        "{}",
        stdout(&o)
    );
    assert!(exe.is_file());
    std::fs::remove_file(&exe).unwrap();
    let o = qb64rust_build(&d, &["-q", "-m", "-x", "p.bas", "-o", exe.to_str().unwrap()]);
    assert_eq!(o.status.code(), Some(0), "{}", stdout(&o));
    assert!(!stdout(&o).contains("warning"), "{}", stdout(&o));
    assert!(exe.is_file());
}

#[expect(clippy::disallowed_methods, reason = "a tool's messages")]
fn text(b: &[u8]) -> String {
    String::from_utf8_lossy(b).to_string()
}

/// A stand-in toolchain folder: the two programs a lookup asks for, empty (spec `compiler/toolchain`, "Toolchain
/// lookup"). Nothing can be built with it.
fn fake_toolchain(dir: &Path) {
    std::fs::create_dir_all(dir.join("bin")).unwrap();
    // Windows' names, Linux's and macOS's, so that the folder is a toolchain on each.
    for f in ["c++.exe", "mingw32-make.exe", "g++", "clang++", "make"] {
        std::fs::write(dir.join("bin").join(f), "").unwrap();
    }
}

/// The libraries of `verification\v37_lib` built into `dir` with the toolchain a build uses, as `build_libs.py`
/// builds them: `v37c.a` (C), `v37cpp.a` (C++), `v37o.o` (C), `v37dll.dll`.
#[cfg(windows)]
fn build_v37_libraries(dir: &Path) {
    let bin = support::toolchain("");
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../verification/v37_lib");
    let out = |name: &str| dir.join(name).to_string_lossy().into_owned();
    let run = |tool: &str, args: &[&str]| {
        let o = support::run(
            Command::new(bin.join(format!("{tool}.exe")))
                .current_dir(&src)
                .args(args),
            None,
            COMPILER_LIMIT,
            "toolchain",
        );
        assert!(o.status.success(), "{tool} {args:?}: {}", text(&o.stderr));
    };
    run("gcc", &["-O2", "-c", "v37c.c", "-o", &out("v37c.o")]);
    run("ar", &["rcs", &out("v37c.a"), &out("v37c.o")]);
    run("gcc", &["-O2", "-c", "v37o.c", "-o", &out("v37o.o")]);
    run("g++", &["-O2", "-c", "v37cpp.cpp", "-o", &out("v37cpp.o")]);
    run("ar", &["rcs", &out("v37cpp.a"), &out("v37cpp.o")]);
    run("gcc", &["-O2", "-shared", "v37dll.c", "-o", &out("v37dll.dll")]);
}

/// `language/external-libraries`, "A library beside the program", "A C++ library without a header", and
/// `compiler/pipeline`, "A library on the link command": a C `.a`, a C++ `.a` (its linkage from `nm`), a `.o`, a
/// `CUSTOMTYPE` function of the C++ library and a DLL, each found by `./` beside the program.
#[test]
#[ignore = "needs the QB64pe reference clone"]
#[cfg(windows)]
fn library_files_are_linked_and_called() {
    let d = scratch("library-files");
    build_v37_libraries(&d);
    let program = "$CONSOLE:ONLY\n\
                   DECLARE LIBRARY \"./v37c\"\n\
                   FUNCTION c_add& (BYVAL a AS LONG, BYVAL b AS LONG)\nSUB c_inc (v AS LONG)\nFUNCTION c_hello$\n\
                   END DECLARE\n\
                   DECLARE LIBRARY \"./v37cpp\"\nFUNCTION cpp_add& (BYVAL a AS LONG, BYVAL b AS LONG)\nEND DECLARE\n\
                   DECLARE STATIC LIBRARY \"./v37o\"\nSUB o_tick\nFUNCTION o_ticks&\nEND DECLARE\n\
                   DECLARE CUSTOMTYPE LIBRARY \"./v37cpp\"\nFUNCTION ct_half# ALIAS cpp_half (BYVAL v AS DOUBLE)\n\
                   END DECLARE\n\
                   DECLARE DYNAMIC LIBRARY \"./v37dll\"\nFUNCTION d_add& (BYVAL a AS LONG, BYVAL b AS LONG)\n\
                   FUNCTION d_hello$\nEND DECLARE\n\
                   DIM x AS LONG\nx = 41: c_inc x\no_tick: o_tick\n\
                   PRINT c_add&(1, 2); x; c_hello$; cpp_add&(20, 22); o_ticks&; ct_half#(5); d_add&(2, 3); d_hello$\nSYSTEM\n";
    std::fs::write(d.join("lib.bas"), program).unwrap();
    let exe = d.join("lib.exe");
    let o = qb64rust_build(&d, &["-q", "lib.bas", "-o", exe.to_str().unwrap()]);
    assert!(o.status.success(), "{}", stdout(&o));
    let run = run(unattended(&exe).current_dir(&d), None, PROGRAM_LIMIT, "program");
    assert_eq!(text(&run.stdout), " 3  42 c-hello 42  2  2.5  5 d-hello\r\n");
}

/// `language/external-libraries`, "A name the DLL does not export": error 260 before the first statement, which
/// `ON ERROR` does not catch (measured, `verification\v37_j`). libqb writes the error to stderr and, unless
/// `QB64PE_NOPROMPT` is set, then opens a dialog that waits for a person (`gui_alert`); `support::unattended` sets
/// it.
#[test]
#[ignore = "needs the QB64pe reference clone"]
#[cfg(windows)]
fn a_function_the_dll_does_not_export_is_error_260() {
    let d = scratch("library-260");
    build_v37_libraries(&d);
    let program = "$CONSOLE:ONLY\nON ERROR GOTO handler\nDECLARE DYNAMIC LIBRARY \"./v37dll\"\n\
                   FUNCTION d_add& (BYVAL a AS LONG, BYVAL b AS LONG)\nFUNCTION d_none& (BYVAL a AS LONG)\n\
                   END DECLARE\nPRINT \"start\"\nSYSTEM\nhandler:\nPRINT \"handled\"; ERR\nRESUME NEXT\n";
    std::fs::write(d.join("dll.bas"), program).unwrap();
    let exe = d.join("dll.exe");
    let o = qb64rust_build(&d, &["-q", "dll.bas", "-o", exe.to_str().unwrap()]);
    assert!(o.status.success(), "{}", stdout(&o));
    let run = run(unattended(&exe).current_dir(&d), None, PROGRAM_LIMIT, "program");
    assert_eq!(text(&run.stdout), "");
    assert!(
        text(&run.stderr).contains("Runtime error: Sub/Function does not exist in dynamic library"),
        "{}",
        text(&run.stderr)
    );
}

/// The lookup's and `nm`'s errors at the block, before the C++ (`language/external-libraries`, "Rejected library
/// names"; `DECISIONS.md` 2026-10-16: the old compiler's way where it rejects a program, a clear error where its
/// C++ fails): a library that is not found (`v37_x18`), a name the library does not hold (`x13`), a name of the
/// first of two libraries, looked for in the last only (`x24`), a header without a guard that defines and that two
/// blocks name (`x16`; one with a guard and one that only declares are accepted, `x68`), two `DYNAMIC` blocks of
/// one DLL (`x67`) and of two DLLs whose names give one handle, a block without a header whose last name finds no
/// file (`x69`), and a library file whose path holds a `$`. With `-z`, which runs `nm` too.
#[test]
#[ignore = "needs the QB64pe reference clone"]
#[cfg(windows)]
fn library_errors_before_the_cpp() {
    let d = scratch("library-errors");
    build_v37_libraries(&d);
    std::fs::write(d.join("g.h"), "int g_one(void) { return 1; }\n").unwrap();
    std::fs::write(d.join("p.h"), "#pragma once\nint p_one(void) { return 1; }\n").unwrap();
    std::fs::write(d.join("q.h"), "int q_one(void);\nint q_two(void);\n").unwrap();
    for copy in ["v37.dll.dll", "v37_dll.dll"] {
        std::fs::copy(d.join("v37dll.dll"), d.join(copy)).unwrap();
    }
    let cases = [
        (
            "DECLARE LIBRARY \"v37c\"\nFUNCTION c_add& (BYVAL a AS LONG, BYVAL b AS LONG)\nEND DECLARE\n",
            Some("2:17: error: LIBRARY not found"),
        ),
        (
            "DECLARE LIBRARY \"./v37c\"\nFUNCTION c_none& (BYVAL v AS LONG)\nEND DECLARE\n",
            Some("2:1: error: Could not find sub/function 'c_none' in './v37c.a'"),
        ),
        (
            "DECLARE LIBRARY \"./v37c\", \"./v37cpp\"\nFUNCTION c_add& (BYVAL a AS LONG, BYVAL b AS LONG)\n\
             END DECLARE\n",
            Some("2:1: error: Could not find sub/function 'c_add' in './v37cpp.a'"),
        ),
        (
            "DECLARE LIBRARY \"./g\"\nFUNCTION g_one& ()\nEND DECLARE\n\
             DECLARE LIBRARY \"./g\"\nFUNCTION g_two& ()\nEND DECLARE\n",
            Some(
                "5:17: error: the header of `./g` is named by an earlier `DECLARE LIBRARY` too, defines what it \
                 declares and has no include guard",
            ),
        ),
        (
            "DECLARE LIBRARY \"./p\"\nFUNCTION p_one& ()\nEND DECLARE\n\
             DECLARE LIBRARY \"./p\"\nFUNCTION p_two& ALIAS p_one ()\nEND DECLARE\n",
            None,
        ),
        (
            "DECLARE LIBRARY \"./q\"\nFUNCTION q_one& ()\nEND DECLARE\n\
             DECLARE LIBRARY \"./q\"\nFUNCTION q_two& ()\nEND DECLARE\n",
            None,
        ),
        (
            "DECLARE DYNAMIC LIBRARY \"kernel32\"\nFUNCTION lstrlenA& (s AS STRING)\nEND DECLARE\n\
             DECLARE DYNAMIC LIBRARY \"kernel32\"\nFUNCTION GetTickCount&\nEND DECLARE\n",
            Some(
                "5:1: error: an earlier `DECLARE DYNAMIC LIBRARY` block has the DLL handle `DLL_kernel32` too: the \
                 old compiler declares it once per block and its C++ fails; declare the functions in one block",
            ),
        ),
        (
            "DECLARE DYNAMIC LIBRARY \"./v37dll\"\nFUNCTION d_add& (BYVAL a AS LONG, BYVAL b AS LONG)\nEND DECLARE\n\
             DECLARE DYNAMIC LIBRARY \"v37dll\"\nFUNCTION d_hello$\nEND DECLARE\n",
            Some("5:1: error: an earlier `DECLARE DYNAMIC LIBRARY` block has the DLL handle `DLL_v37dll` too"),
        ),
        (
            "DECLARE DYNAMIC LIBRARY \"./v37.dll\"\nFUNCTION d_add& (BYVAL a AS LONG, BYVAL b AS LONG)\nEND DECLARE\n\
             DECLARE DYNAMIC LIBRARY \"./v37_dll\"\nFUNCTION d_hello$\nEND DECLARE\n",
            Some(
                "5:1: error: an earlier `DECLARE DYNAMIC LIBRARY` block has the DLL handle `DLL_v37_dll` too: the \
                 old compiler declares it once per block and its C++ fails; `./v37.dll` and `./v37_dll` are two \
                 DLLs whose names give one handle; rename one of them",
            ),
        ),
        (
            "DECLARE LIBRARY \"./v37c\", \"sub/\"\nFUNCTION c_add& (BYVAL a AS LONG, BYVAL b AS LONG)\nEND DECLARE\n",
            Some("2:1: error: the last name of the block, `sub/`, finds no library file"),
        ),
    ];
    for (i, (blocks, error)) in cases.iter().enumerate() {
        let name = format!("e{i}.bas");
        std::fs::write(d.join(&name), format!("$CONSOLE:ONLY\n{blocks}PRINT 1\n")).unwrap();
        let o = qb64rust(&d, &["-z", &name]);
        match error {
            Some(e) => {
                assert_eq!(o.status.code(), Some(1), "{name}: {}", stdout(&o));
                assert!(stdout(&o).contains(&format!("{name}:{e}")), "{name}: {}", stdout(&o));
            }
            None => assert!(o.status.success(), "{name}: {}", stdout(&o)),
        }
    }
    // A library beside a program in a folder whose name holds a `$`.
    let dollar = d.join("lib$dir");
    std::fs::create_dir_all(&dollar).unwrap();
    std::fs::copy(d.join("v37c.a"), dollar.join("v37c.a")).unwrap();
    std::fs::write(
        dollar.join("e.bas"),
        "DECLARE LIBRARY \"./v37c\"\nFUNCTION c_add& (BYVAL a AS LONG, BYVAL b AS LONG)\nEND DECLARE\nPRINT 1\n",
    )
    .unwrap();
    let o = qb64rust(&dollar, &["-z", "e.bas"]);
    assert_eq!(o.status.code(), Some(1), "{}", stdout(&o));
    assert!(
        stdout(&o).contains("e.bas:1:17: error: the path of the library file of `./v37c` holds a `$`"),
        "{}",
        stdout(&o)
    );
}

/// `support::try_run` past its deadline (`studies\archive\31` item 1): the child is ended in time with the process it
/// started, and what it printed is kept. The child, `cmd`, starts a second `cmd` that writes a tick to a file every
/// second; once the tree is killed, the file stops growing.
#[cfg(windows)]
#[test]
fn a_child_past_its_deadline_is_killed_with_its_tree() {
    use std::os::windows::process::CommandExt as _;
    let d = scratch("deadline");
    let ticks = d.join("ticks.txt");
    let mut cmd = Command::new("cmd");
    cmd.current_dir(&d).raw_arg(
        r#"/D /C cmd /D /C "for /L %i in (1,1,60) do @(echo tick%i & echo x>>ticks.txt & ping -n 2 127.0.0.1 >nul)""#,
    );
    let start = std::time::Instant::now();
    let Err(timeout) = support::try_run(&mut cmd, None, Duration::from_secs(3)) else {
        panic!("the child ended by itself");
    };
    assert!(start.elapsed() < Duration::from_secs(15), "{:?}", start.elapsed());
    assert_eq!(timeout.reason, "did not end in time; its process tree was killed");
    assert!(timeout.stdout.starts_with(b"tick1"), "{}", timeout);
    let written = std::fs::metadata(&ticks).unwrap().len();
    assert!(written > 0);
    std::thread::sleep(Duration::from_millis(2500));
    assert_eq!(
        std::fs::metadata(&ticks).unwrap().len(),
        written,
        "the grandchild still writes"
    );
}

/// A child that writes more than a pipe holds to both stdout and stderr ends, with both read whole.
#[cfg(windows)]
#[test]
fn a_child_with_much_output_is_read_whole() {
    use std::os::windows::process::CommandExt as _;
    let d = scratch("much-output");
    let text = "0123456789abcdef".repeat(4) + "\r\n";
    let text = text.repeat(20_000).into_bytes();
    std::fs::write(d.join("big.txt"), &text).unwrap();
    let mut cmd = Command::new("cmd");
    cmd.current_dir(&d)
        .raw_arg(r#"/D /C "type big.txt 1>&2 & type big.txt""#);
    let o = run(&mut cmd, None, PROGRAM_LIMIT, "type");
    assert!(o.status.success());
    assert!(o.stdout == text, "stdout: {} of {} bytes", o.stdout.len(), text.len());
    assert!(o.stderr == text, "stderr: {} of {} bytes", o.stderr.len(), text.len());
}

/// QB64pe's six layout defaults, as the format suites give them (spec `compiler/format`).
const LAYOUT_DEFAULTS: [&str; 6] = [
    "-f:autoindent=1",
    "-f:autoindentsize=4",
    "-f:indentsubs=1",
    "-f:autolayout=1",
    "-f:keywordcapitals=0",
    "-f:keywordlowercase=0",
];

/// `-y` without `-o` writes nothing and says why (spec `compiler/format`, "No output file").
#[test]
fn format_needs_an_output_file() {
    let d = scratch("format-no-out");
    std::fs::write(d.join("prog.bas"), "print 1\r\n").unwrap();
    let o = qb64rust(&d, &["-y", "prog.bas"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(
        stdout(&o).contains("formatting requires an output file"),
        "{}",
        stdout(&o)
    );
    let names: Vec<_> = std::fs::read_dir(&*d)
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    assert_eq!(names, ["prog.bas"], "no file is written");
}

/// `-y -o` writes the file and leaves the input as it was, with CRLF after each line; nothing is built (spec
/// `compiler/format`, "Format command").
#[test]
fn format_writes_the_output_file() {
    let d = scratch("format-out");
    std::fs::write(d.join("prog.bas"), "PRINT 1\nPRINT 2").unwrap();
    let o = qb64rust(&d, &["-y", "-q", "-m", "prog.bas", "-o", "out.bas"]);
    assert!(o.status.success(), "{}", stdout(&o));
    assert_eq!(std::fs::read(d.join("prog.bas")).unwrap(), b"PRINT 1\nPRINT 2");
    let out = std::fs::read(d.join("out.bas")).unwrap();
    assert!(
        out.ends_with(b"\r\n") && out.split(|&c| c == b'\n').count() == 3,
        "{out:?}"
    );
    let mut names: Vec<_> = std::fs::read_dir(&*d)
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    names.sort();
    assert_eq!(names, ["out.bas", "prog.bas"], "no executable or build folder");
}

/// The format suite's command line on QB64pe's `format_tests\general` gives its `full-cc.out` (spec `compiler/format`,
/// "Runner's format line"). The test's files are read from the reference clone.
#[test]
#[ignore = "needs the QB64pe reference clone"]
#[cfg(windows)]
fn runners_format_line() {
    let clone = qb64rust_driver::build::clone_root().expect("the QB64pe reference clone");
    let tests = clone.join("tests/format_tests/general");
    let d = scratch("format-general");
    for f in ["general.bas", "included.file"] {
        std::fs::copy(tests.join(f), d.join(f)).unwrap();
    }
    let mut args = vec!["-y", "-m"];
    args.extend(LAYOUT_DEFAULTS);
    args.extend(["general.bas", "-o", "out"]);
    let o = qb64rust(&d, &args);
    assert!(o.status.success(), "{}", stdout(&o));
    let lf = |b: Vec<u8>| b.into_iter().filter(|&c| c != b'\r').collect::<Vec<u8>>();
    let got = lf(std::fs::read(d.join("out")).unwrap());
    let want = lf(std::fs::read(tests.join("full-cc.out")).unwrap());
    assert!(got.trim_ascii_end() == want.trim_ascii_end(), "{}", stdout(&o));
}

/// Both keyword settings true is CamelCase, as `qb64pe` takes them (spec `compiler/format`, "Both keyword
/// settings").
#[test]
fn format_both_keyword_settings() {
    let d = scratch("format-keywords");
    std::fs::write(d.join("prog.bas"), "print 1\r\n").unwrap();
    let o = qb64rust(
        &d,
        &[
            "-y",
            "-f:KeywordCapitals=true",
            "-f:KeywordLowercase=true",
            "prog.bas",
            "-o",
            "out.bas",
        ],
    );
    assert!(o.status.success(), "{}", stdout(&o));
    assert_eq!(std::fs::read(d.join("out.bas")).unwrap(), b"Print 1\r\n");
    let o = qb64rust(&d, &["-y", "-f:KeywordCapitals=true", "prog.bas", "-o", "up.bas"]);
    assert!(o.status.success(), "{}", stdout(&o));
    assert_eq!(std::fs::read(d.join("up.bas")).unwrap(), b"PRINT 1\r\n");
}

/// An indent size out of range is an error (spec `compiler/format`, "Indent size out of range"), and so is a value
/// that is not boolean; the boolean words `qb64pe` takes are taken.
#[test]
fn format_layout_setting_values() {
    let d = scratch("format-settings");
    std::fs::write(d.join("prog.bas"), "print 1\r\n").unwrap();
    let o = qb64rust(&d, &["-y", "-f:AutoIndentSize=65", "prog.bas", "-o", "out.bas"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(stdout(&o).contains("range 1 to 64"), "{}", stdout(&o));
    assert!(!d.join("out.bas").exists());
    let o = qb64rust(&d, &["-y", "-f:AutoLayout=maybe", "prog.bas", "-o", "out.bas"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(stdout(&o).contains("needs `true` or `false`"), "{}", stdout(&o));
    let words = [
        "-f:AUTOINDENT=yes",
        "-f:IndentSubs=off",
        "-f:autolayout=-1",
        "-f:KeywordCapitals=on",
    ];
    let o = qb64rust(
        &d,
        &[
            "-y", words[0], words[1], words[2], words[3], "prog.bas", "-o", "out.bas",
        ],
    );
    assert!(o.status.success(), "{}", stdout(&o));
}

/// No `-f:` setting formats as the six defaults given (spec `compiler/format`, "No settings").
#[test]
fn format_defaults_are_qb64pes() {
    let d = scratch("format-defaults");
    let program = "sub s\r\nif x   =   1 then\r\nprint   \"a\"\r\nend if\r\nend sub\r\n";
    std::fs::write(d.join("prog.bas"), program).unwrap();
    let o = qb64rust(&d, &["-y", "prog.bas", "-o", "plain.bas"]);
    assert!(o.status.success(), "{}", stdout(&o));
    let mut args = vec!["-y"];
    args.extend(LAYOUT_DEFAULTS);
    args.extend(["prog.bas", "-o", "given.bas"]);
    let o = qb64rust(&d, &args);
    assert!(o.status.success(), "{}", stdout(&o));
    assert_eq!(
        std::fs::read(d.join("plain.bas")).unwrap(),
        std::fs::read(d.join("given.bas")).unwrap()
    );
}

/// A program with an error is reported as a compile reports it, and nothing is written (spec `compiler/format`,
/// "Syntax error").
#[test]
fn format_of_a_program_with_an_error() {
    let d = scratch("format-error");
    std::fs::write(d.join("prog.bas"), "print 1\r\nx = 1 +\r\n").unwrap();
    let o = qb64rust(&d, &["-y", "-q", "prog.bas", "-o", "out.bas"]);
    assert_eq!(o.status.code(), Some(1));
    let out = stdout(&o);
    assert!(out.contains("prog.bas:2:") && out.contains("1 error"), "{out}");
    assert!(!d.join("out.bas").exists(), "no output file");
}

/// The formatter writes nothing for a file saved in an old editor's binary form, also over the file itself (spec
/// `compiler/pipeline`, "A file saved in a binary form").
#[test]
fn format_of_a_binary_file() {
    let d = scratch("format-binary");
    let binary: &[u8] = &[0xFC, 0, 1, 0, 12, 0, 0x81, 0, b'A', b'"', 10, 7];
    std::fs::write(d.join("prog.bas"), binary).unwrap();
    for out in ["out.bas", "prog.bas"] {
        let o = qb64rust(&d, &["-y", "-q", "prog.bas", "-o", out]);
        assert_eq!(o.status.code(), Some(1), "{out}");
        let said = stdout(&o);
        assert!(
            said.contains("QuickBASIC 4.5's binary format") && said.contains("1 error"),
            "{said}"
        );
    }
    assert!(!d.join("out.bas").exists(), "no output file");
    assert_eq!(std::fs::read(d.join("prog.bas")).unwrap(), binary);
}

/// An error of a later stage does not stop `-y` (spec `compiler/format`, "A SUB that is not defined"; design D1 of
/// `include-file-program`): the error is printed, the file is written, and the exit status is 0.
#[test]
fn format_of_a_program_with_a_missing_sub() {
    let d = scratch("format-missing-sub");
    std::fs::write(d.join("prog.bas"), "call   missing\r\n").unwrap();
    let o = qb64rust(&d, &["-y", "-q", "prog.bas", "-o", "out.bas"]);
    assert_eq!(o.status.code(), Some(0), "{}", stdout(&o));
    let out = stdout(&o);
    assert!(
        out.contains("`CALL missing`: no SUB of this name") && out.contains("1 error"),
        "{out}"
    );
    assert_eq!(std::fs::read(d.join("out.bas")).unwrap(), b"Call missing\r\n");
}

/// An include file formatted alone (spec `compiler/format`, "Names in an incomplete program"): a variable its
/// statements do not declare is written as read, a declared name takes its declaration's spelling.
#[test]
fn format_of_an_include_file_alone() {
    let d = scratch("format-include-alone");
    let text = "SUB Bump\r\nDIM Total AS LONG\r\nTOTAL = 1\r\natkfac = 1\r\nATKFAC = 2\r\nEND SUB\r\n";
    std::fs::write(d.join("lib.bm"), text).unwrap();
    let o = qb64rust(&d, &["-y", "-q", "lib.bm", "-o", "out.bm"]);
    assert_eq!(o.status.code(), Some(0), "{}", stdout(&o));
    let want = "Sub Bump\r\n    Dim Total As Long\r\n    Total = 1\r\n    atkfac = 1\r\n    ATKFAC = 2\r\nEnd Sub\r\n";
    assert_eq!(std::fs::read(d.join("out.bm")).unwrap(), want.as_bytes());
}

/// An include file formatted as a file of the program `--program` names (spec `compiler/format`, "An include file
/// inside its program"): its names take the program's spelling, the program's settings file is read, the
/// rewrites apply, and only the include file is written.
#[test]
fn format_of_an_include_file_inside_its_program() {
    let d = scratch("format-include-program");
    std::fs::create_dir_all(d.join("game").join("lib")).unwrap();
    let main = "DIM SHARED Total AS LONG\r\nBump\r\nPRINT Total\r\n'$INCLUDE: 'lib/bump.bm'\r\n";
    std::fs::write(d.join("game").join("main.bas"), main).unwrap();
    let lib = "SUB Bump\r\nIF TOTAL < 9 THEN TOTAL = TOTAL + 1: PRINT TOTAL\r\nEND SUB\r\n";
    std::fs::write(d.join("game").join("lib").join("bump.bm"), lib).unwrap();
    std::fs::write(d.join("game").join("qb64rust.toml"), "[format]\nblock-if = true\n").unwrap();
    let o = qb64rust(
        &d,
        &[
            "-y",
            "-q",
            "game/lib/bump.bm",
            "--program",
            "game/main.bas",
            "-o",
            "out.bm",
        ],
    );
    assert_eq!(o.status.code(), Some(0), "{}{}", stdout(&o), stderr(&o));
    let want =
        "Sub Bump\r\n    If Total < 9 Then\r\n        Total = Total + 1: Print Total\r\n    End If\r\nEnd Sub\r\n";
    assert_eq!(std::fs::read(d.join("out.bm")).unwrap(), want.as_bytes());
    assert_eq!(std::fs::read(d.join("game").join("main.bas")).unwrap(), main.as_bytes());

    // Alone, the same file is incomplete: no rewrite, and `TOTAL` is written as read.
    let o = qb64rust(&d.join("game"), &["-y", "-q", "lib/bump.bm", "-o", "alone.bm"]);
    assert_eq!(o.status.code(), Some(0), "{}", stdout(&o));
    let alone = std::fs::read(d.join("game").join("alone.bm")).unwrap();
    let line = b"If TOTAL < 9 Then TOTAL = TOTAL + 1: Print TOTAL\r\n";
    assert!(alone.windows(line.len()).any(|w| w == line), "{}", text(&alone));

    // The program named as its own file is formatted as without `--program`.
    let o = qb64rust(
        &d,
        &[
            "-y",
            "-q",
            "game/main.bas",
            "--program",
            "game/main.bas",
            "-o",
            "main_out.bas",
        ],
    );
    assert_eq!(o.status.code(), Some(0), "{}", stdout(&o));
    let o2 = qb64rust(&d, &["-y", "-q", "game/main.bas", "-o", "main_plain.bas"]);
    assert_eq!(o2.status.code(), Some(0), "{}", stdout(&o2));
    assert_eq!(
        std::fs::read(d.join("main_out.bas")).unwrap(),
        std::fs::read(d.join("main_plain.bas")).unwrap()
    );
}

/// `--program` that does not include the input file, and `--program` without `-y` (spec `compiler/format`, "An
/// include file inside its program"; spec `compiler/cli`, "Lints and format options").
#[test]
fn format_program_option_errors() {
    let d = scratch("format-program-errors");
    std::fs::write(d.join("main.bas"), "PRINT 1\r\n").unwrap();
    std::fs::write(d.join("other.bm"), "SUB s\r\nEND SUB\r\n").unwrap();
    let o = qb64rust(&d, &["-y", "-q", "other.bm", "--program", "main.bas", "-o", "out.bm"]);
    assert_eq!(o.status.code(), Some(1));
    let text = format!("{}{}", stdout(&o), stderr(&o));
    assert!(
        text.contains("other.bm is not a file of the program main.bas"),
        "{text}"
    );
    assert!(!d.join("out.bm").exists(), "no output file");
    let o = qb64rust(&d, &["--program", "main.bas", "main.bas"]);
    assert_eq!(o.status.code(), Some(1));
    let text = format!("{}{}", stdout(&o), stderr(&o));
    assert!(text.contains("--program is for -y only"), "{text}");
}

/// A warning does not stop `-y` (spec `compiler/format`, "Program with an error").
#[test]
fn format_with_a_warning() {
    let d = scratch("format-warning");
    std::fs::write(d.join("prog.bas"), "$DEBUG\r\nx = 1\r\n").unwrap();
    let o = qb64rust(&d, &["-y", "-w", "prog.bas", "-o", "out.bas"]);
    assert!(o.status.success(), "{}", stdout(&o));
    assert!(stdout(&o).contains("warning"), "{}", stdout(&o));
    assert!(d.join("out.bas").is_file());
}

/// `-y` of `prog.bas` in `d` with `args` before it: its output file, or the exit status 1 and the compiler's text.
fn formatted(d: &Path, args: &[&str]) -> Result<String, String> {
    let _ = std::fs::remove_file(d.join("out.bas"));
    let mut all = vec!["-y", "-q"];
    all.extend(args);
    all.extend(["prog.bas", "-o", "out.bas"]);
    let o = qb64rust(d, &all);
    if o.status.success() {
        #[expect(clippy::disallowed_methods, reason = "the formatter's output of an ASCII program")]
        Ok(String::from_utf8(std::fs::read(d.join("out.bas")).unwrap()).unwrap())
    } else {
        assert_eq!(o.status.code(), Some(1), "{}", stdout(&o));
        assert!(!d.join("out.bas").exists(), "no output file: {}", stdout(&o));
        Err(stdout(&o))
    }
}

/// The layout of an `ENUM` block and of `FOR EACH` (spec `compiler/format`, "Layout of an ENUM block": "A block with
/// the defaults", "A loop over the members", "The feature is off"; "Enum names spelled as declared"), in CamelCase
/// and in capitals; and the formatted file compiles to the same C++ as the file before.
#[test]
fn format_enum_block() {
    let d = scratch("format-enum");
    let program = "$EXTENSIONS:ENUM\r\nenum hue\r\nred\r\nblue=10\r\nend enum\r\ndim c as HUE\r\n\
                   for each c in HUE\r\nprint enumname$(c)\r\nnext\r\nc = HUE.RED\r\n";
    std::fs::write(d.join("prog.bas"), program).unwrap();
    let want = "$EXTENSIONS:ENUM\r\nEnum hue\r\n    red\r\n    blue = 10\r\nEnd Enum\r\nDim c As hue\r\n\
                For Each c In hue\r\n    Print EnumName$(c)\r\nNext\r\nc = hue.red\r\n";
    assert_eq!(formatted(&d, &[]).unwrap(), want);
    let upper = formatted(&d, &["-f:keywordcapitals=1"]).unwrap();
    assert!(
        upper.contains("ENUM hue\r\n") && upper.contains("FOR EACH c IN hue\r\n"),
        "{upper}"
    );
    // The formatted file compiles to the same C++.
    let cpp = |file: &str| {
        let o = qb64rust(&d, &["--dump", "cpp", file]);
        assert!(o.status.success(), "{}", stdout(&o));
        stdout(&o)
    };
    // The `#line` directives name the file.
    assert_eq!(cpp("prog.bas"), cpp("out.bas").replace("\"out.bas\"", "\"prog.bas\""));
    std::fs::write(d.join("prog.bas"), "enum = 3\r\nprint enum\r\n").unwrap();
    assert_eq!(formatted(&d, &[]).unwrap(), "enum = 3\r\nPrint enum\r\n");
}

/// The layout of `MODULE`, `EXPORT` and `IMPORT` lines (spec `compiler/format`, "Layout of MODULE, EXPORT and IMPORT
/// lines": "A module's head with the defaults", "Bare names and a file", "The feature is off"; "Module names spelled
/// as declared": "A qualified call"; task 4.1 of `modules`), in CamelCase and in capitals; and the formatted program
/// compiles to the same C++ as the program before.
#[test]
fn format_module_lines() {
    let d = scratch("format-modules");
    std::fs::write(
        d.join("words.bas"),
        "$EXTENSIONS:MODULES\r\nMODULE Words\r\nEXPORT Tidy, Pad\r\nFUNCTION Tidy$ (s AS STRING)\r\n\
         Tidy$ = LTRIM$(s)\r\nEND FUNCTION\r\nFUNCTION Pad$ (s AS STRING)\r\nPad$ = s + \" \"\r\nEND FUNCTION\r\n",
    )
    .unwrap();
    std::fs::create_dir(d.join("lib")).unwrap();
    std::fs::write(
        d.join("lib/lists.bas"),
        "$EXTENSIONS:MODULES\r\nMODULE Lists\r\nEXPORT Last\r\nFUNCTION Last$ (s AS STRING)\r\nLast$ = RIGHT$(s, 1)\r\n\
         END FUNCTION\r\n",
    )
    .unwrap();
    // A module file alone, which imports a module spelled `lists`: each line at the left margin.
    let h = scratch("format-module-head");
    std::fs::write(
        h.join("lists.bas"),
        "$EXTENSIONS:MODULES\r\nMODULE lists\r\nEXPORT Last\r\nFUNCTION Last$ (s AS STRING)\r\nLast$ = s\r\n\
         END FUNCTION\r\n",
    )
    .unwrap();
    std::fs::write(
        h.join("prog.bas"),
        "$EXTENSIONS:MODULES\r\n  module words\r\n  export tidy,pad\r\n  import lists as l\r\n\
         function tidy$\r\nend function\r\nfunction pad$\r\nend function\r\n",
    )
    .unwrap();
    let head = formatted(&h, &[]).unwrap();
    assert!(
        head.starts_with("$EXTENSIONS:MODULES\r\nModule words\r\nExport tidy, pad\r\nImport lists As l\r\n"),
        "{head}"
    );
    let program = "$EXTENSIONS:MODULES\r\nimport words\r\nimport tidy , pad from words\r\n\
                   import lists as l from \"lib/lists.bas\"\r\nprint WORDS.tidy$(a$); TIDY$(\"x\"); L.last$(\"y\")\r\n";
    std::fs::write(d.join("prog.bas"), program).unwrap();
    let want = "$EXTENSIONS:MODULES\r\nImport Words\r\nImport Tidy, Pad From Words\r\n\
                Import Lists As l From \"lib/lists.bas\"\r\nPrint Words.Tidy$(a$); Tidy$(\"x\"); l.Last$(\"y\")\r\n";
    assert_eq!(formatted(&d, &[]).unwrap(), want);
    let upper = formatted(&d, &["-f:keywordcapitals=1"]).unwrap();
    assert!(upper.contains("IMPORT Tidy, Pad FROM Words\r\n"), "{upper}");
    let cpp = |file: &str| {
        let o = qb64rust(&d, &["--dump", "cpp", file]);
        assert!(o.status.success(), "{}", stdout(&o));
        stdout(&o)
    };
    assert_eq!(cpp("prog.bas"), cpp("out.bas").replace("\"out.bas\"", "\"prog.bas\""));
    std::fs::write(d.join("prog.bas"), "import = 3\r\nprint import\r\n").unwrap();
    assert_eq!(formatted(&d, &[]).unwrap(), "import = 3\r\nPrint import\r\n");
}

/// The `[format]` table of `qb64rust.toml` (spec `compiler/format`, "Format table of the settings file": "Capitals
/// for the project", "Only one key", "No table").
#[test]
fn format_table_of_the_settings_file() {
    let d = scratch("format-table");
    std::fs::write(d.join("prog.bas"), "if x then\r\nprint 1\r\nend if\r\n").unwrap();
    let toml = |text: &str| std::fs::write(d.join("qb64rust.toml"), text).unwrap();
    toml("[format]\nkeyword-case = \"upper\"\n");
    assert_eq!(formatted(&d, &[]).unwrap(), "IF x THEN\r\n    PRINT 1\r\nEND IF\r\n");
    toml("[format]\nindent-size = 2\n");
    assert_eq!(
        formatted(&d, &[]).unwrap(),
        "If x Then\r\n  Print 1\r\nEnd If\r\n",
        "only one key"
    );
    toml("[fixes]\nall = false\n");
    assert_eq!(
        formatted(&d, &[]).unwrap(),
        "If x Then\r\n    Print 1\r\nEnd If\r\n",
        "no table"
    );
}

/// The order of the layers (spec `compiler/format`, "Order of layout settings", "Format default option"): `-f:` over
/// the file, the file over `--format-default`; `--format-default` alone, and one that is not a layout setting.
#[test]
fn format_settings_in_their_order() {
    let d = scratch("format-order");
    std::fs::write(d.join("prog.bas"), "if x then\r\nprint 1\r\nend if\r\n").unwrap();
    let default = formatted(&d, &["--format-default", "KeywordCapitals=true"]).unwrap();
    assert_eq!(default, "IF x THEN\r\n    PRINT 1\r\nEND IF\r\n", "no settings file");
    std::fs::write(
        d.join("qb64rust.toml"),
        "[format]\nindent-size = 2\nkeyword-case = \"upper\"\n",
    )
    .unwrap();
    assert_eq!(
        formatted(&d, &["-f:AutoIndentSize=8"]).unwrap(),
        "IF x THEN\r\n        PRINT 1\r\nEND IF\r\n",
        "the command line over the file"
    );
    assert_eq!(
        formatted(&d, &["-f:KeywordCapitals=0", "-f:KeywordLowercase=0"]).unwrap(),
        "If x Then\r\n  Print 1\r\nEnd If\r\n",
        "CamelCase asked for on the command line"
    );
    assert_eq!(
        formatted(&d, &["--format-default", "KeywordLowercase=true"]).unwrap(),
        "IF x THEN\r\n  PRINT 1\r\nEND IF\r\n",
        "the file over a format default"
    );
    assert_eq!(
        formatted(&d, &["--no-settings"]).unwrap(),
        "If x Then\r\n    Print 1\r\nEnd If\r\n",
        "--no-settings"
    );
    let e = formatted(&d, &["--format-default", "OptimizeCppProgram=true"]).unwrap_err();
    assert!(e.contains("`OptimizeCppProgram`"), "{e}");
    let e = formatted(&d, &["--format-default", "AutoIndentSize=65"]).unwrap_err();
    assert!(e.contains("range 1 to 64"), "{e}");
    let o = qb64rust(
        &d,
        &[
            "--format-default",
            "KeywordCapitals=true",
            "--dump",
            "typed",
            "prog.bas",
        ],
    );
    assert_eq!(o.status.code(), Some(1), "a format default in a build");
    assert!(stdout(&o).contains("--format-default is for -y only"), "{}", stdout(&o));
}

/// A `[format]` table that cannot be used stops `-y` (spec `compiler/format`, "Program with an error", "A bad
/// format table"): the error names the file and the line, and no output file is written.
#[test]
fn format_table_errors() {
    let d = scratch("format-table-bad");
    std::fs::write(d.join("prog.bas"), "print 1\r\n").unwrap();
    for (text, words) in [
        (
            "[format]\nkeyword-case = \"uper\"\n",
            "qb64rust.toml:2: `keyword-case` must be",
        ),
        (
            "[format]\nindent = 2\n",
            "qb64rust.toml:2: unknown format setting `indent`; the settings are auto-indent,",
        ),
        ("[format]\nindent-size = 65\n", "must be in the range 1 to 64"),
    ] {
        std::fs::write(d.join("qb64rust.toml"), text).unwrap();
        let e = formatted(&d, &[]).unwrap_err();
        assert!(e.contains(words), "{text}: {e}");
    }
    assert_eq!(formatted(&d, &["--no-settings"]).unwrap(), "Print 1\r\n");
}

/// The rewrite settings on the command line and in the `[format]` table (spec `compiler/format`, "Rewrite
/// settings": "On the command line", "A bad value"; "Format table of the settings file": "Rewrites for the
/// project", "The command line turns a rewrite off"; "A bad format table": "A rewrite key that is not a boolean").
#[test]
fn format_rewrite_settings() {
    let d = scratch("format-rewrites");
    std::fs::write(d.join("prog.bas"), "x = 0: y = 0\r\n").unwrap();
    assert_eq!(formatted(&d, &[]).unwrap(), "x = 0: y = 0\r\n", "off by default");
    assert_eq!(
        formatted(&d, &["-f:OneStatementPerLine=true"]).unwrap(),
        "x = 0\r\ny = 0\r\n"
    );
    assert_eq!(
        formatted(&d, &["--format-default", "OneStatementPerLine=true"]).unwrap(),
        "x = 0\r\ny = 0\r\n"
    );
    let e = formatted(&d, &["-f:BlockIf=maybe"]).unwrap_err();
    assert!(e.contains("`BlockIf` needs `true` or `false`"), "{e}");
    let toml = |text: &str| std::fs::write(d.join("qb64rust.toml"), text).unwrap();
    toml("[format]\none-statement-per-line = true\n");
    assert_eq!(formatted(&d, &[]).unwrap(), "x = 0\r\ny = 0\r\n", "the file");
    assert_eq!(
        formatted(&d, &["-f:OneStatementPerLine=false"]).unwrap(),
        "x = 0: y = 0\r\n",
        "the command line turns it off"
    );
    toml("[format]\none-statement-per-line = true\nblock-if = true\n");
    std::fs::write(d.join("prog.bas"), "IF a THEN x = 1: y = 2\r\n").unwrap();
    assert_eq!(
        formatted(&d, &[]).unwrap(),
        "If a Then\r\n    x = 1\r\n    y = 2\r\nEnd If\r\n"
    );
    toml("[format]\nblock-if = \"yes\"\n");
    let e = formatted(&d, &[]).unwrap_err();
    assert!(
        e.contains("qb64rust.toml:2: the value of `block-if` must be true or false"),
        "{e}"
    );
}

/// The rewrite `CallParens` from the command line and from the `[format]` table (spec `compiler/format`, "Calls
/// rewritten with parentheses": "A file of old calls", "A copy stays a copy"; "Format table of the settings file":
/// "Calls rewritten for the project"), and the note `-y` writes for each call that keeps a copy.
#[test]
fn format_call_parens() {
    let d = scratch("format-call-parens");
    // `abs` is a built-in function's name, which a SUB may take: its copy is noted too.
    let subs = "SUB Show (a AS LONG, b AS LONG)\r\nEND SUB\r\nSUB Bump (x AS LONG)\r\nEND SUB\r\nSUB abs (x AS LONG)\r\nEND SUB\r\n";
    std::fs::write(
        d.join("prog.bas"),
        format!("DIM n AS LONG\r\nShow 3, 4\r\nBump n\r\nCALL Show(1, 2)\r\nBump (n)\r\nabs (n)\r\n{subs}"),
    )
    .unwrap();
    let want = "Dim n As Long\r\nShow(3, 4)\r\nBump(n)\r\nShow(1, 2)\r\nBump((n))\r\nabs((n))\r\n";
    assert!(formatted(&d, &["-f:CallParens=true"]).unwrap().starts_with(want));
    assert!(
        formatted(&d, &[])
            .unwrap()
            .starts_with("Dim n As Long\r\nShow 3, 4\r\n"),
        "off by default"
    );
    let o = qb64rust(&d, &["-y", "-q", "-f:CallParens=true", "prog.bas", "-o", "out.bas"]);
    assert!(o.status.success());
    #[expect(clippy::disallowed_methods, reason = "the compiler's own messages")]
    let err = String::from_utf8_lossy(&o.stderr).into_owned();
    assert_eq!(
        err.lines().filter(|l| l.starts_with("note: ")).collect::<Vec<_>>(),
        [
            "note: prog.bas:5: an argument in parentheses is a copy; it is written with a second pair",
            "note: prog.bas:6: an argument in parentheses is a copy; it is written with a second pair"
        ]
    );
    std::fs::write(d.join("qb64rust.toml"), "[format]\ncall-parens = true\n").unwrap();
    assert!(formatted(&d, &[]).unwrap().starts_with(want), "the file");
    let want = "Dim n As Long\r\nCall Show(3, 4)\r\nCall Bump(n)\r\nCall Show(1, 2)\r\nCall Bump((n))\r\n";
    std::fs::write(
        d.join("qb64rust.toml"),
        "[format]\ncall-parens = true\ncall-keyword = true\n",
    )
    .unwrap();
    assert!(formatted(&d, &[]).unwrap().starts_with(want), "with CALL");
}

/// A rewrite setting while `AutoIndent` or `AutoLayout` is off (spec `compiler/format`, "A rewrite setting without
/// effect"): one warning on standard error, the file written as without the rewrite, exit status 0.
#[test]
fn format_rewrite_without_effect() {
    let d = scratch("format-rewrite-warning");
    std::fs::write(d.join("prog.bas"), "x = 0: y = 0\r\n").unwrap();
    let run = |args: &[&str]| {
        let _ = std::fs::remove_file(d.join("out.bas"));
        let mut all = vec!["-y", "-q"];
        all.extend(args);
        all.extend(["prog.bas", "-o", "out.bas"]);
        let o = qb64rust(&d, &all);
        assert!(o.status.success(), "{}", stdout(&o));
        assert_eq!(std::fs::read(d.join("out.bas")).unwrap(), b"x = 0: y = 0\r\n");
        stderr(&o)
    };
    std::fs::write(
        d.join("qb64rust.toml"),
        "[format]\none-statement-per-line = true\nauto-layout = false\n",
    )
    .unwrap();
    assert_eq!(
        run(&[]),
        "warning: `OneStatementPerLine` has no effect while `AutoLayout` is off\n",
        "layout off in the settings file"
    );
    std::fs::remove_file(d.join("qb64rust.toml")).unwrap();
    assert_eq!(
        run(&["-f:OneStatementPerLine=true", "-f:BlockIf=true", "-f:AutoIndent=false"]),
        "warning: `OneStatementPerLine` and `BlockIf` have no effect while `AutoIndent` is off\n",
        "both rewrites, one warning"
    );
    std::fs::write(d.join("prog.bas"), "'$FORMAT:OFF\r\nx = 0: y = 0\r\n").unwrap();
    let _ = std::fs::remove_file(d.join("out.bas"));
    let o = qb64rust(
        &d,
        &["-y", "-q", "-f:OneStatementPerLine=true", "prog.bas", "-o", "out.bas"],
    );
    assert!(o.status.success(), "{}", stdout(&o));
    assert_eq!(stderr(&o), "", "format off in the file");
    assert_eq!(
        std::fs::read(d.join("out.bas")).unwrap(),
        b"'$Format:Off\r\nx = 0: y = 0\r\n"
    );
}

/// A program with an unused label (line 3) and an unused SUB (line 4).
const LINTED: &str = "x = 1\r\nPRINT x\r\nagain:\r\nSUB Spare\r\nEND SUB\r\n";

/// The lint warnings of `p.bas` in `d` (one of [`LINTED`]'s two, both or none), as `-w --dump typed` prints them
/// with `args` before it, by code.
fn lint_codes(d: &Path, args: &[&str]) -> Vec<&'static str> {
    let mut all = args.to_vec();
    all.extend(["-w", "--dump", "typed", "p.bas"]);
    let o = qb64rust(d, &all);
    let out = stdout(&o);
    assert_eq!(o.status.code(), Some(0), "{out}");
    let mut codes = Vec::new();
    if out.contains("label `again` is never used") {
        codes.push("unused-label");
    }
    if out.contains("SUB `Spare` is never called") {
        codes.push("unused-procedure");
    }
    codes
}

/// The `[lints]` table and the command line over it (spec `compiler/lints`, "Lints table of the settings file",
/// "Command-line lints").
#[test]
fn lints_from_the_file_and_the_command_line() {
    let d = scratch("lints-set");
    std::fs::write(d.join("p.bas"), LINTED).unwrap();
    let both = ["unused-label", "unused-procedure"];
    assert_eq!(lint_codes(&d, &[]), both, "no file");
    let toml = |text: &str| std::fs::write(d.join("qb64rust.toml"), text).unwrap();
    toml("[lints]\nunused-label = false\n");
    assert_eq!(lint_codes(&d, &[]), ["unused-procedure"], "one lint off");
    toml("[lints]\nall = false\nunused-label = true\n");
    assert_eq!(lint_codes(&d, &[]), ["unused-label"], "all off but one");
    toml("[fixes]\nall = false\n");
    assert_eq!(lint_codes(&d, &[]), both, "no table");
    toml("[lints]\nall = false\n");
    assert_eq!(lint_codes(&d, &[]), Vec::<&str>::new());
    assert_eq!(lint_codes(&d, &["--lints", "on"]), both, "on again for one run");
    assert_eq!(lint_codes(&d, &["--lint", "unused-procedure=on"]), ["unused-procedure"]);
    assert_eq!(lint_codes(&d, &["--no-settings"]), both);
    std::fs::remove_file(d.join("qb64rust.toml")).unwrap();
    assert_eq!(lint_codes(&d, &["--lint", "unused-label=off"]), ["unused-procedure"]);

    // A warning without a code stays.
    std::fs::write(d.join("p.bas"), "PRINT 1\r\nCONST c = 2 ^ 3 ^ 2\r\nPRINT c\r\n").unwrap();
    let o = qb64rust(&d, &["--lints", "off", "-w", "--dump", "typed", "p.bas"]);
    assert!(
        stdout(&o).contains("p.bas:2:") && stdout(&o).contains("warning"),
        "{}",
        stdout(&o)
    );

    // `-y` takes them too (spec `compiler/cli`, "A lint off in a format run").
    std::fs::write(d.join("p.bas"), LINTED).unwrap();
    let o = qb64rust(
        &d,
        &["-y", "-w", "--lint", "unused-label=off", "p.bas", "-o", "out.bas"],
    );
    assert!(o.status.success(), "{}", stdout(&o));
    assert!(
        !stdout(&o).contains("label `again`") && stdout(&o).contains("SUB `Spare`"),
        "{}",
        stdout(&o)
    );
    assert!(d.join("out.bas").is_file());
}

/// `--lint unreachable=off` drops the warning for code after a `GOTO` (spec `compiler/lints`, "One lint off").
#[test]
fn lint_unreachable_off() {
    let d = scratch("lints-unreachable");
    std::fs::write(d.join("p.bas"), "GOTO done\r\nPRINT 1\r\ndone:\r\nPRINT 2\r\n").unwrap();
    let o = qb64rust(&d, &["-w", "--dump", "typed", "p.bas"]);
    assert!(stdout(&o).contains("this code is never run"), "{}", stdout(&o));
    let o = qb64rust(&d, &["-w", "--lint", "unreachable=off", "--dump", "typed", "p.bas"]);
    assert!(!stdout(&o).contains("this code is never run"), "{}", stdout(&o));
}

/// A `[lints]` table or option that cannot be used (spec `compiler/lints`, "A bad lints table", "An unknown code").
#[test]
fn lints_errors() {
    let d = scratch("lints-bad");
    std::fs::write(d.join("p.bas"), LINTED).unwrap();
    std::fs::write(d.join("qb64rust.toml"), "[lints]\nunused-labl = false\n").unwrap();
    let o = qb64rust(&d, &["--dump", "typed", "p.bas"]);
    let out = stdout(&o);
    assert_eq!(o.status.code(), Some(1), "{out}");
    assert!(
        out.contains("qb64rust.toml:2: unknown lint `unused-labl`; the lints are `all`, used-once,")
            && out.contains("debug-incompatible"),
        "{out}"
    );
    std::fs::remove_file(d.join("qb64rust.toml")).unwrap();
    for bad in [
        &["--lints", "maybe"][..],
        &["--lint", "unused-labl=off"],
        &["--lint", "unused-label"],
    ] {
        let mut args = bad.to_vec();
        args.push("p.bas");
        let o = qb64rust(&d, &args);
        assert_eq!(o.status.code(), Some(1), "{bad:?}");
        assert!(stdout(&o).contains("usage: qb64rust"), "{bad:?}");
    }
    let o = qb64rust(&d, &["--lint", "unused-labl=off", "p.bas"]);
    assert!(stdout(&o).contains("the lints are used-once,"), "{}", stdout(&o));
}

/// A layout setting given to a run that is not `-y` is checked and changes nothing (spec `compiler/cli`, "A layout
/// setting in a build"): the C++ is the same as without it.
#[test]
fn layout_setting_in_a_build_changes_nothing() {
    let d = scratch("layout-in-build");
    std::fs::write(d.join("prog.bas"), SLICE_PROGRAM).unwrap();
    let plain = qb64rust(&d, &["--dump", "cpp", "prog.bas"]);
    let with = qb64rust(&d, &["-f:AutoIndent=false", "--dump", "cpp", "prog.bas"]);
    assert!(plain.status.success() && with.status.success(), "{}", stdout(&with));
    assert_eq!(plain.stdout, with.stdout);
    let bad = qb64rust(&d, &["-f:AutoIndentSize=0", "-z", "prog.bas"]);
    assert_eq!(bad.status.code(), Some(1), "{}", stdout(&bad));
}

/// The same with a build (spec `compiler/cli`, "A layout setting in a build").
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn layout_setting_in_a_build() {
    let d = scratch("layout-build");
    // Ends with `SYSTEM`: an `END` would wait for a key.
    std::fs::write(d.join("prog.bas"), SLICE_PROGRAM.replace("END\n", "SYSTEM\n")).unwrap();
    let exe = d.join("prog.exe");
    let o = qb64rust_build(
        &d,
        &[
            "-f:AutoIndent=false",
            "-q",
            "-x",
            "prog.bas",
            "-o",
            exe.to_str().unwrap(),
        ],
    );
    assert!(o.status.success(), "{}", stdout(&o));
    let ran = run(&mut unattended(&exe), None, PROGRAM_LIMIT, "program");
    assert!(stdout(&ran).starts_with("x= .25"), "{}", stdout(&ran));
}

// The always-on fixes of `studies\39` (OpenSpec change `fixes-switch`, design D5), each with the rows of
// `DIVERGENCES-QB64PE.md` its program takes.

/// The handler that every program below sets: it prints `ERR` and resumes next.
const ERR_HANDLER: &str = "SYSTEM\nh:\nPRINT \"error\"; ERR\nRESUME NEXT\n";

/// `DIM` and `REDIM` with a count below zero raise error 5 and allocate nothing (D-040, spec
/// `language/arrays-and-types`, "Fewer than no element"); a `REDIM` releases the array.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn dim_below_zero_raises_error_5() {
    let d = scratch("dim-below-zero");
    let program = format!(
        "$CONSOLE:ONLY\nON ERROR GOTO h\nn = -3\nDIM d(n) AS LONG\nPRINT UBOUND(d)\nREDIM r(4) AS LONG\n\
         REDIM r(2 TO n) AS LONG\nPRINT UBOUND(r)\nPRINT \"end\"\n{ERR_HANDLER}"
    );
    let out = build_and_run_tracing(&d, &program, "D-040\n");
    assert_eq!(out, "error 5 \nerror 9 \nerror 5 \nerror 9 \nend\n");
}

/// A comma in `PRINT` to the console ends when the program's output is a pipe, as here, or a file, and pads to the
/// console's zones of 10 columns, with a new line past column 70 (D-011). QB64pe's program writes spaces for ever
/// there, so no recording can hold this.
#[test]
#[cfg(windows)]
#[ignore = "needs the QB64pe reference clone"]
fn print_comma_ends_when_the_output_is_no_console() {
    let d = scratch("print-comma-pipe");
    let program = "$CONSOLE:ONLY\nPRINT \"a\", \"b\", \"c\"\nPRINT 1, 2, 3\nPRINT \"short\", \"longer string\", \"x\"\n\
                   PRINT 1, 2, 3, 4, 5, 6, 7, 8, 9\nPRINT \"1234567890\", \"b\"\nPRINT \"x\";\nPRINT , \"y\"\nSYSTEM\n";
    let out = build_and_run(&d, program);
    assert_eq!(
        out,
        "a        b         c\n 1        2         3 \nshort    longer string       x\n \
         1        2         3         4         5         6         7         8 \n 9 \n\
         1234567890         b\nx        y\n"
    );
}

/// A whole array with no storage used whole raises error 9 and reads and writes nothing (D-042, spec
/// `language/arrays-and-types`, "An erased array"): no later `PRINT` shows the text a `READ` would have stored, and a
/// `SWAP` with an allocated array leaves it as it was.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn whole_array_without_storage_raises_error_9() {
    let d = scratch("whole-erased");
    let program = format!(
        "$CONSOLE:ONLY\nON ERROR GOTO h\nDATA \"xyz\"\nREDIM a(2) AS STRING, b(2) AS STRING\nb(0) = \"kept\"\n\
         ERASE a\nPRINT a()\nREAD a()\nSWAP a(), b()\nPRINT b(0)\nPRINT \"after\"\n{ERR_HANDLER}"
    );
    let out = build_and_run_tracing(&d, &program, "D-042\n");
    assert_eq!(out, "error 9 \nerror 9 \nerror 9 \nkept\nafter\n");
}

/// `RESUME NEXT` that leaves a SUB leaves it through its exit, so the `_MEM` block of a local is no longer valid
/// (D-045, spec `language/error-handling`, "A block of a local after RESUME").
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn resume_leaves_a_sub_through_its_exit() {
    let d = scratch("resume-exit");
    let program = "$CONSOLE:ONLY\nON ERROR GOTO eh\nDIM SHARED gm AS _MEM\nERROR 5\nback:\nPRINT _MEMEXISTS(gm)\nSYSTEM\n\
                   eh:\ns\nGOTO back\nSUB s\nDIM x AS LONG\ngm = _MEM(x)\nRESUME NEXT\nEND SUB\n";
    assert_eq!(build_and_run_tracing(&d, program, "D-045\n"), " 0 \n");
}

/// `RUN` from a SUB leaves the active procedures first, so a program runs it 100,000 times and ends normally (D-046,
/// spec `language/control-flow`, "RUN from a SUB many times"; the old compiler's runs out of stack after about 2,400);
/// in a `$CONSOLE:ONLY` program the output after `RUN label` stays on the console ("Output after RUN label").
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn run_from_a_sub_unwinds() {
    let d = scratch("run-unwind");
    let program = "$CONSOLE:ONLY\nc = VAL(ENVIRON$(\"QBR_RUNS\")) + 1\nENVIRON \"QBR_RUNS=\" + LTRIM$(STR$(c))\n\
                   IF c < 100000 THEN s\nPRINT \"done\"; c\nSYSTEM\nSUB s\nDIM t AS STRING\nt = SPACE$(100)\nRUN\nEND SUB\n";
    assert_eq!(build_and_run_tracing(&d, program, "D-046\n"), "done 100000 \n");
    let d = scratch("run-console");
    let program = "$CONSOLE:ONLY\nIF ENVIRON$(\"QBR_RAN\") = \"\" THEN PRINT \"one\"\nagain:\n\
                   IF ENVIRON$(\"QBR_RAN\") = \"\" THEN ENVIRON \"QBR_RAN=1\": RUN again\nPRINT \"two\"\nSYSTEM\n";
    assert_eq!(build_and_run_tracing(&d, program, "D-046\n"), "one\ntwo\n");
}

/// With its standard input from the null device, `END` prints its line and ends at once, and a `LINE INPUT` with no
/// handler ends the program with error 62 rather than waiting (D-048, spec `language/console-and-window`, "END with
/// its input from the null device", "LINE INPUT with no handler"; the old compiler's programs wait for ever). The
/// limit of 20 s is far below the runner's 60 s, so a wait fails the test.
#[test]
#[ignore = "needs the QB64pe reference clone"]
#[expect(clippy::disallowed_methods, reason = "the runtime's own message")]
fn end_and_input_at_the_end_of_the_input() {
    let limit = std::time::Duration::from_secs(20);
    let d = scratch("end-null-input");
    std::fs::write(d.join("p.bas"), "$CONSOLE:ONLY\nPRINT \"before END\"\nEND\n").unwrap();
    let exe = d.join("p.exe");
    let o = qb64rust_build(&d, &["-q", "-x", "p.bas", "-o", exe.to_str().unwrap()]);
    assert!(o.status.success(), "{}", stdout(&o));
    let ran = run(&mut unattended(&exe), None, limit, "program");
    assert_eq!(ran.status.code(), Some(0));
    // libqb's own words on each platform, as QB64pe's builds print them.
    let prompt = if cfg!(windows) {
        "Press any key to continue"
    } else {
        "Press enter to continue"
    };
    assert_eq!(stdout(&ran).replace("\r\n", "\n"), format!("before END\n\n{prompt}"));
    let d = scratch("line-input-null");
    std::fs::write(
        d.join("p.bas"),
        "$CONSOLE:ONLY\nLINE INPUT s$\nPRINT \"not reached\"\nSYSTEM\n",
    )
    .unwrap();
    let exe = d.join("p.exe");
    let o = qb64rust_build(&d, &["-q", "-x", "p.bas", "-o", exe.to_str().unwrap()]);
    assert!(o.status.success(), "{}", stdout(&o));
    let ran = run(&mut unattended(&exe), None, limit, "program");
    let (out, err) = (stdout(&ran), String::from_utf8_lossy(&ran.stderr).to_string());
    assert!(
        err.contains("Input past end of file") && !out.contains("not reached"),
        "{out}{err}"
    );
}

/// `INPUT$` reads a redirected input in text mode, as `INPUT` and `LINE INPUT` read it: a CR LF pair comes as one LF,
/// a CR alone stays, and a byte 26 (Ctrl+Z) ends the input, so the next read raises error 62 (D-048). The old
/// compiler's `INPUT$` waits for ever on such an input, so no recording can hold this; `verification\v63_a6` records
/// how its `LINE INPUT` and `INPUT` read the same kind of input. On Linux standard input has no text mode: the bytes
/// come as they are, a byte 26 among them, and only the end of the input raises error 62 (task 5.5 of `m7-linux`).
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn input_string_reads_redirected_input_in_text_mode() {
    let d = scratch("input-string-crlf");
    std::fs::write(
        d.join("p.bas"),
        "$CONSOLE:ONLY\nON ERROR GOTO h\ns$ = INPUT$(6)\nFOR i = 1 TO LEN(s$): PRINT ASC(s$, i);: NEXT\nPRINT\n\
         s$ = INPUT$(1)\nPRINT \"not reached\"\nSYSTEM\nh:\nPRINT \"error\"; ERR\nSYSTEM\n",
    )
    .unwrap();
    let exe = d.join(default_exe("p"));
    let o = qb64rust_build(&d, &["-q", "-x", "p.bas", "-o", exe.to_str().unwrap()]);
    assert!(o.status.success(), "{}", stdout(&o));
    let (input, expected): (&[u8], _) = if cfg!(windows) {
        (b"ab\r\ne\r\r\n\x1azz\r\n", " 97  98  10  101  13  10 \nerror 62 \n")
    } else {
        (b"ab\r\ne\x1a", " 97  98  13  10  101  26 \nerror 62 \n")
    };
    let ran = run(&mut unattended(&exe), Some(input), PROGRAM_LIMIT, "program");
    assert_eq!(stdout(&ran).replace("\r\n", "\n"), expected);
}

/// `_CAST` of a float constant out of range gives what the same conversion of a variable gives, with and without
/// constant folding (D-047, spec `language/builtin-functions`, "A constant out of range", "Without folding").
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn cast_of_a_float_constant_is_a_variables() {
    let program = "$CONSOLE:ONLY\nx# = 3E9: PRINT _CAST(LONG, 3E9); _CAST(LONG, x#)\n\
                   y# = 1E20: PRINT _CAST(_BYTE, 1000.7); _CAST(_UNSIGNED _INTEGER64, 1E20); _CAST(_UNSIGNED _INTEGER64, y#)\n\
                   SYSTEM\n";
    let expected = "-2147483648 -2147483648 \n-24  9223372036854775808  9223372036854775808 \n";
    let d = scratch("cast-const");
    assert_eq!(build_and_run(&d, program), expected);
    let d = scratch("cast-const-nofold");
    std::fs::write(d.join("p.bas"), program).unwrap();
    let exe = d.join("p.exe");
    let o = run(
        compiler().current_dir(&d).env("QB64RUST_NO_FOLD", "1").args([
            "-q",
            "-x",
            "p.bas",
            "-o",
            exe.to_str().unwrap(),
        ]),
        None,
        COMPILER_LIMIT,
        "compiler",
    );
    assert!(o.status.success(), "{}", stdout(&o));
    let ran = run(&mut unattended(&exe), None, PROGRAM_LIMIT, "program");
    assert_eq!(stdout(&ran).replace("\r\n", "\n"), expected);
}

/// `ERASE` and `CLEAR` of a dynamic array make its `_MEM` blocks invalid, as `REDIM` does (D-043, spec
/// `language/mem-blocks`, "Block of an erased array"); `ERASE` of a static array leaves them valid.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn erase_makes_blocks_invalid() {
    let d = scratch("erase-blocks");
    let program = "$CONSOLE:ONLY\nDIM SHARED m AS _MEM, k AS _MEM\nREDIM d(5) AS LONG\nm = _MEM(d())\nERASE d\n\
                   PRINT _MEMEXISTS(m)\nDIM s(5) AS LONG\nk = _MEM(s())\nERASE s\nPRINT _MEMEXISTS(k)\n\
                   REDIM e(5) AS LONG\nm = _MEM(e())\nCLEAR\nPRINT _MEMEXISTS(m)\nSYSTEM\n";
    assert_eq!(build_and_run(&d, program), " 0 \n-1 \n 0 \n");
}

/// A `STRING * n` element and member passed to a library's `char*` reach C with a NUL after their bytes and get its
/// writes back, the element's index taken once (D-044, spec `language/external-libraries`, "A member read by strlen",
/// "A write comes back").
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn fixed_strings_to_char_pointer() {
    let d = scratch("fixed-char");
    std::fs::write(
        d.join("h.h"),
        "#include <string.h>\nint32_t h_len(const char *s) { return (int32_t)strlen(s); }\n\
         void h_upper(char *s) { for (; *s; s++) if (*s >= 'a' && *s <= 'z') *s -= 32; }\n",
    )
    .unwrap();
    let program = "$CONSOLE:ONLY\nDECLARE LIBRARY \"h\"\n    FUNCTION h_len& (s AS STRING)\n    SUB h_upper (s AS STRING)\n\
                   END DECLARE\nTYPE t\n    a AS STRING * 4\n    b AS STRING * 4\nEND TYPE\nDIM SHARED calls AS LONG\n\
                   DIM v AS t, e(3) AS STRING * 3\nv.a = \"abcd\": v.b = \"efgh\"\ne(1) = \"def\": e(2) = \"ghi\"\n\
                   PRINT h_len&(v.a); h_len&(e(1))\nh_upper e(ix): h_upper v.a\nPRINT v.a; v.b; e(1); e(2); calls\n\
                   SYSTEM\nFUNCTION ix&\ncalls = calls + 1\nix& = 1\nEND FUNCTION\n";
    assert_eq!(build_and_run(&d, program), " 4  3 \nABCDefghDEFghi 1 \n");
}

/// Spec `compiler/cli`, "The target option", scenario "An unknown name": status 1, nothing built, and the message
/// lists the two names.
#[test]
fn target_unknown_name() {
    let d = scratch("target-unknown");
    std::fs::write(d.join("p.bas"), SLICE_PROGRAM).unwrap();
    let o = qb64rust(&d, &["-x", "--target", "dos", "p.bas"]);
    assert_eq!(o.status.code(), Some(1));
    let out = stdout(&o);
    assert!(
        out.contains("unknown --target `dos`") && out.contains("`host`") && out.contains("`wasm`"),
        "{out}"
    );
    assert!(
        out.contains("[--target host|wasm]") && out.contains("experimental"),
        "{out}"
    );
    assert!(!d.join(default_exe("p")).exists() && !d.join("build/p.js").exists());
}

/// Spec `compiler/cli`, "The target option", scenario "The default": `--target host` is the build without the
/// option. Checked without a build: `-z` writes the same fragments, byte for byte.
#[test]
fn target_host_is_the_default() {
    let d = scratch("target-host");
    std::fs::write(d.join("p.bas"), SLICE_PROGRAM).unwrap();
    let fragments = |args: &[&str]| {
        let o = qb64rust(&d, args);
        assert!(o.status.success(), "{args:?}: {}", stdout(&o));
        let temp = PathBuf::from(stdout(&o).trim());
        qb64rust_codegen_cpp::FRAGMENTS
            .iter()
            .map(|f| std::fs::read(temp.join(f)).unwrap_or_default())
            .collect::<Vec<_>>()
    };
    let plain = fragments(&["-z", "p.bas", "-o", "a.exe"]);
    let host = fragments(&["-z", "--target", "host", "p.bas", "-o", "b.exe"]);
    assert!(plain == host, "the fragments differ");
}

/// Spec `compiler/cli`, "The output of a wasm build", scenario "A wrong ending": `-o` of a wasm build ends in `.js`.
#[test]
fn target_wasm_output_ends_in_js() {
    let d = scratch("target-js");
    std::fs::write(d.join("p.bas"), SLICE_PROGRAM).unwrap();
    for out in ["p.exe", "p", "p.wasm"] {
        let o = qb64rust(&d, &["-x", "--target", "wasm", "p.bas", "-o", out]);
        assert_eq!(o.status.code(), Some(1), "{out}");
        let text = stdout(&o);
        assert!(
            text.contains("the output of a wasm build ends in `.js`"),
            "{out}: {text}"
        );
        assert!(!d.join(out).exists(), "{out}");
    }
}

/// Spec `compiler/cli`, "Options that a wasm build does not take": the debug, coverage and value-trace builds, the
/// unit-test run and the debug adapter are refused with status 1, naming the option and the target.
#[test]
fn target_wasm_refused_options() {
    let d = scratch("target-refused");
    std::fs::write(d.join("p.bas"), SLICE_PROGRAM).unwrap();
    for (option, said) in [
        ("--debug", "--debug: debug builds are not available on the wasm target"),
        (
            "--coverage",
            "--coverage: coverage builds are not available on the wasm target",
        ),
        (
            "--trace-values",
            "--trace-values: value-trace builds are not available on the wasm target",
        ),
    ] {
        let o = qb64rust(&d, &["-x", "--target", "wasm", option, "p.bas"]);
        assert_eq!(o.status.code(), Some(1), "{option}");
        assert!(stdout(&o).contains(said), "{option}: {}", stdout(&o));
        assert!(
            !d.join("build/p.js").exists() && !d.join("build/p.wasm").exists(),
            "{option}"
        );
    }
    let o = qb64rust(&d, &["-x", "--target", "wasm", "--sanitize", "address", "p.bas"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(
        stdout(&o).contains("--sanitize: sanitizer builds are not available on the wasm target"),
        "{}",
        stdout(&o)
    );
    let o = qb64rust(&d, &["test", "--target", "wasm", "."]);
    assert_eq!(o.status.code(), Some(1));
    assert!(
        stdout(&o).contains("--target wasm: unit-test runs are not available on the wasm target"),
        "{}",
        stdout(&o)
    );
    let o = qb64rust(&d, &["dap", "--target", "wasm"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(
        stderr(&o).contains("--target wasm: the debugger is not available on the wasm target"),
        "{}",
        stderr(&o)
    );
}

/// Spec `compiler/toolchain`, "The wasm path of the toolchain subcommand": `toolchain path --target wasm` prints the
/// SDK folder and that it came from the variable or the option, status 0; with none it prints the message of "The
/// Emscripten SDK", status 1; an installed SDK is found last (scenarios "Found by variable", "Found installed").
/// `toolchain install --target wasm` with the SDK installed downloads nothing (spec "The Emscripten SDK is
/// installed on Windows", scenario "Already installed"); on Linux without one it prints the `emsdk` commands,
/// status 1 ("Install is by hand for now"). The install root is a folder of the test's, so that an SDK installed
/// on this machine is not seen, and nothing is ever downloaded here.
#[test]
fn toolchain_wasm_forms() {
    let d = scratch("toolchain-wasm");
    let sdk = d.join("emsdk");
    let em = sdk.join("upstream/emscripten");
    std::fs::create_dir_all(&em).unwrap();
    let exe = std::env::consts::EXE_SUFFIX;
    std::fs::write(em.join(format!("emcc{exe}")), "").unwrap();
    std::fs::write(em.join("emscripten-version.txt"), "\"7.0.0\"\n").unwrap();
    std::fs::write(sdk.join(".emscripten"), "").unwrap();
    let node = sdk.join(if cfg!(windows) {
        "node/24.19.0_64bit/node.exe"
    } else {
        "node/24.19.0_64bit/bin/node"
    });
    std::fs::create_dir_all(node.parent().unwrap()).unwrap();
    std::fs::write(&node, "").unwrap();
    let run_with = |var: Option<&Path>, args: &[&str]| {
        let mut cmd = compiler();
        cmd.current_dir(&d)
            .args(args)
            .env_remove("QB64RUST_EMSDK_ROOT")
            .env("QB64RUST_TOOLCHAIN_HOME", d.join("home"));
        if let Some(v) = var {
            cmd.env("QB64RUST_EMSDK_ROOT", v);
        }
        run(&mut cmd, None, COMPILER_LIMIT, "compiler")
    };
    let o = run_with(Some(&sdk), &["toolchain", "path", "--target", "wasm"]);
    assert!(o.status.success(), "{}", stdout(&o));
    let out = stdout(&o);
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.len(), 2, "{out}");
    assert!(lines[0].ends_with("emsdk"), "{out}");
    assert_eq!(lines[1], "variable: given by QB64RUST_EMSDK_ROOT");
    let o = run_with(
        None,
        &["toolchain", "path", "--target", "wasm", "--emsdk-root", "emsdk"],
    );
    assert!(o.status.success(), "{}", stdout(&o));
    assert!(stdout(&o).contains("option: given by --emsdk-root"), "{}", stdout(&o));
    let o = run_with(None, &["toolchain", "path", "--target", "wasm"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(stdout(&o).contains("no Emscripten SDK found"), "{}", stdout(&o));
    let out = stdout(&o);
    assert!(
        out.contains("emsdk install 7.0.0") && out.contains("qb64rust toolchain install --target wasm"),
        "{out}"
    );
    // On Linux nothing is downloaded: without an SDK the `emsdk` commands are the error. On Windows this would
    // download the SDK, so it is not run.
    if !cfg!(windows) {
        let o = run_with(None, &["toolchain", "install", "--target", "wasm"]);
        assert_eq!(o.status.code(), Some(1));
        let out = stdout(&o);
        assert!(
            out.contains("emsdk install 7.0.0") && out.contains("emsdk activate 7.0.0"),
            "{out}"
        );
    }
    // An installed SDK: the folder under the install root, with the marker an install writes last.
    let installed = d.join("home/emsdk-7.0.0");
    std::fs::create_dir_all(installed.parent().unwrap()).unwrap();
    std::fs::rename(&sdk, &installed).unwrap();
    std::fs::write(installed.join("qb64rust-toolchain.txt"), "emsdk-7.0.0\n").unwrap();
    let o = run_with(None, &["toolchain", "path", "--target", "wasm"]);
    assert!(o.status.success(), "{}", stdout(&o));
    let out = stdout(&o);
    assert!(
        out.lines().next().is_some_and(|l| l.ends_with("emsdk-7.0.0"))
            && out.contains("installed: by qb64rust toolchain install --target wasm"),
        "{out}"
    );
    let o = run_with(None, &["toolchain", "install", "--target", "wasm"]);
    assert!(o.status.success(), "{}", stdout(&o));
    assert!(stdout(&o).contains("emsdk-7.0.0"), "{}", stdout(&o));
    let o = run_with(None, &["toolchain", "path", "--target", "dos"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(stdout(&o).contains("unknown --target `dos`"), "{}", stdout(&o));
}

/// Spec `compiler/wasm-target`, "A wasm build" (scenarios "Hello", "A file beside the program", "The exit status")
/// and "The target's name in a program" ("A branch for the target", "_OS$"); spec `compiler/cli`, "A named output".
/// Needs the Emscripten SDK of `QB64RUST_EMSDK_ROOT` and the host's `make`; without the SDK it says so and passes.
#[test]
#[ignore = "builds with the Emscripten SDK (QB64RUST_EMSDK_ROOT) and the C++ toolchain"]
fn wasm_builds_and_runs() {
    let sdk = match qb64rust_driver::toolchain::find_emsdk(None) {
        Ok(sdk) => sdk,
        Err(why) => {
            eprintln!("skipped: no Emscripten SDK ({why})");
            return;
        }
    };
    let d = scratch("wasm-run");
    let node = |dir: &Path, js: &Path| {
        let mut cmd = Command::new(&sdk.node);
        cmd.current_dir(dir).arg(js);
        run(&mut cmd, None, PROGRAM_LIMIT, "node")
    };
    let build = |args: &[&str]| {
        let o = qb64rust_build(&d, args);
        assert!(o.status.success(), "{args:?}: {}", stdout(&o));
    };
    std::fs::write(
        d.join("hello.bas"),
        "$CONSOLE:ONLY\nPRINT \"Hello\"\n$IF WASM THEN\nPRINT \"wasm\"\n$ELSE\nPRINT \"other\"\n$END IF\nPRINT _OS$\n\
         OPEN \"data.txt\" FOR INPUT AS #1\nLINE INPUT #1, l$\nCLOSE #1\nPRINT l$\nSYSTEM 3\n",
    )
    .unwrap();
    // The data file reaches the output folder through `copy` (spec `compiler/wasm-target`, "A copied data file").
    std::fs::write(d.join("data.txt"), "a line beside the program\n").unwrap();
    std::fs::write(d.join("qb64rust.toml"), "[build]\ncopy = [\"data.txt\"]\n").unwrap();
    build(&["-q", "-x", "--target", "wasm", "hello.bas"]);
    assert!(d.join("build/hello.js").is_file() && d.join("build/hello.wasm").is_file());
    assert!(d.join("build/data.txt").is_file());
    assert!(!d.join(default_exe("hello")).exists() && !d.join("hello.js").exists());
    // Started from another folder: the program's folder is the one of its `.js` file.
    let elsewhere = scratch("wasm-run-cwd");
    let o = node(&elsewhere, &d.join("build/hello.js"));
    assert_eq!(o.status.code(), Some(3), "{}", stdout(&o));
    assert_eq!(
        stdout(&o).replace("\r\n", "\n"),
        "Hello\nwasm\n[WASM][32BIT]\na line beside the program\n"
    );
    // A named output in another folder: both files there, and they run.
    std::fs::create_dir_all(d.join("out")).unwrap();
    build(&["-q", "-x", "--target", "wasm", "hello.bas", "-o", "out/app.js"]);
    assert!(d.join("out/app.js").is_file() && d.join("out/app.wasm").is_file());
    std::fs::write(d.join("out/data.txt"), "the other folder\n").unwrap();
    let o = node(&d, &d.join("out/app.js"));
    assert_eq!(o.status.code(), Some(3), "{}", stdout(&o));
    assert!(stdout(&o).ends_with("the other folder\n"), "{}", stdout(&o));
}

/// OpenSpec change `wasm-window`, "A window program runs in a page": a window program builds to a page, its script
/// and its module, and the same name built as `$CONSOLE:ONLY` afterwards leaves no page. Running the page needs a
/// browser, which `tools\wasm\browser.mjs` drives for the screen corpus. Needs the Emscripten SDK, as
/// [`wasm_builds_and_runs`].
#[test]
#[ignore = "builds with the Emscripten SDK (QB64RUST_EMSDK_ROOT) and the C++ toolchain"]
fn wasm_window_page() {
    if let Err(why) = qb64rust_driver::toolchain::find_emsdk(None) {
        eprintln!("skipped: no Emscripten SDK ({why})");
        return;
    }
    let d = scratch("wasm-window");
    let window = "SCREEN 12\nLINE (1, 1)-(9, 9), 4, BF\nSYSTEM\n";
    std::fs::write(d.join("game.bas"), window).unwrap();
    // With `-o` the page is beside its script, with the script's name, and starts the program at once.
    std::fs::create_dir_all(d.join("out")).unwrap();
    let o = qb64rust_build(&d, &["-q", "-x", "--target", "wasm", "game.bas", "-o", "out/game.js"]);
    assert!(o.status.success(), "{}", stdout(&o));
    for f in ["game.html", "game.js", "game.wasm"] {
        assert!(d.join("out").join(f).is_file(), "{f}");
    }
    assert!(!d.join("out/web").exists() && !d.join("build").exists());
    let page = text(&std::fs::read(d.join("out/game.html")).unwrap());
    assert!(page.contains("<script src=\"game.js\"></script>"), "{page}");
    std::fs::write(d.join("game.bas"), "$CONSOLE:ONLY\nPRINT 1\nSYSTEM\n").unwrap();
    let o = qb64rust_build(&d, &["-q", "-x", "--target", "wasm", "game.bas", "-o", "out/game.js"]);
    assert!(o.status.success(), "{}", stdout(&o));
    assert!(!d.join("out/game.html").exists());
    // Without `-o` a `$CONSOLE:ONLY` program goes into `build` and writes no web folder.
    let o = qb64rust_build(&d, &["-q", "-x", "--target", "wasm", "game.bas"]);
    assert!(o.status.success(), "{}", stdout(&o));
    assert!(d.join("build/game.js").is_file() && !d.join("build/web").exists());
}

/// OpenSpec change `wasm-publish`: spec `compiler/wasm-target`, "A window program runs in a page" (scenario "A
/// drawing", as far as the files), "The web folder is uploaded whole" and "The headers file"; spec `compiler/cli`,
/// "The output of a wasm build" (scenario "A window program"). Needs the Emscripten SDK, as
/// [`wasm_builds_and_runs`].
#[test]
#[ignore = "builds with the Emscripten SDK (QB64RUST_EMSDK_ROOT) and the C++ toolchain"]
fn wasm_web_folder() {
    if let Err(why) = qb64rust_driver::toolchain::find_emsdk(None) {
        eprintln!("skipped: no Emscripten SDK ({why})");
        return;
    }
    let d = scratch("wasm-web");
    let names = |dir: &Path| {
        let mut names: Vec<String> = std::fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    };
    std::fs::write(d.join("game.bas"), "SCREEN 12\nLINE (1, 1)-(9, 9), 4, BF\nSYSTEM\n").unwrap();
    std::fs::create_dir_all(d.join("data")).unwrap();
    std::fs::write(d.join("data/hello.txt"), "hello\n").unwrap();
    std::fs::write(d.join("qb64rust.toml"), "[build]\ncopy = [\"data\"]\n").unwrap();
    // A page and a script that an earlier version left in `build` go.
    std::fs::create_dir_all(d.join("build")).unwrap();
    for stale in ["game.html", "game.js", "game.wasm"] {
        std::fs::write(d.join("build").join(stale), "old").unwrap();
    }
    let o = qb64rust_build(&d, &["-x", "--target", "wasm", "game.bas"]);
    assert!(o.status.success(), "{}", stdout(&o));
    let web = d.join("build/web");
    assert_eq!(
        names(&web),
        [
            "_headers",
            "game.data",
            "game.js",
            "game.wasm",
            "index.html",
            "qb64rust-sw.js"
        ]
    );
    // The copied folder is in `build`, for the desktop program, and packed for the page; not in the web folder.
    assert_eq!(names(&d.join("build")), ["data", "web"]);
    let out = stdout(&o);
    let last = out.lines().last().unwrap_or_default();
    assert!(
        Path::new(last).ends_with("build/web/index.html"),
        "the build names its page: {out}"
    );
    let page = text(&std::fs::read(web.join("index.html")).unwrap());
    assert!(
        page.contains("program.src = \"game.js\";") && !page.contains("<script src="),
        "{page}"
    );
    assert_eq!(
        std::fs::read(web.join("_headers")).unwrap(),
        qb64rust_driver::build::WASM_HEADERS.as_bytes()
    );
    let data = std::fs::read(web.join("game.data")).unwrap();
    assert!(data.windows(6).any(|w| w == b"hello\n"));
    // The folder is uploaded as it is, so no file of it names the folder it was built in.
    let here = d.to_string_lossy().replace('\\', "/");
    for name in names(&web) {
        let bytes = std::fs::read(web.join(&name)).unwrap();
        for form in [here.clone(), here.replace('/', "\\")] {
            assert!(
                !bytes.windows(form.len()).any(|w| w == form.as_bytes()),
                "{name} names the build's folder {form}"
            );
        }
    }
    // Nor does the script name the folder of an earlier build, which the SDK's cache of generated script keeps.
    let js = std::fs::read(web.join("game.js")).unwrap();
    for line in js.split(|&b| b == b'\n') {
        let comment = [&b"// include: "[..], &b"// end include: "[..]]
            .into_iter()
            .find(|p| line.starts_with(p));
        if let Some(prefix) = comment {
            let named = &line[prefix.len()..];
            assert!(
                !named.iter().any(|&b| b == b'/' || b == b'\\'),
                "game.js names a folder: {}",
                line.escape_ascii()
            );
        }
    }
    // A file of the user's stays; the data file goes with the copy list.
    std::fs::write(web.join("favicon.ico"), "mine").unwrap();
    std::fs::remove_file(d.join("qb64rust.toml")).unwrap();
    let o = qb64rust_build(&d, &["-q", "-x", "--target", "wasm", "game.bas"]);
    assert!(o.status.success(), "{}", stdout(&o));
    assert_eq!(
        names(&web),
        [
            "_headers",
            "favicon.ico",
            "game.js",
            "game.wasm",
            "index.html",
            "qb64rust-sw.js"
        ]
    );

    // The page in headless Chrome (`tools\wasm\browser.mjs`), where there is one: spec `compiler/wasm-target`, "A
    // page on a host without the headers" and "A page that cannot start says why".
    let sdk = qb64rust_driver::toolchain::find_emsdk(None).unwrap();
    let launcher = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tools/wasm/browser.mjs");
    let browser = |args: &[&str]| {
        let mut cmd = Command::new(&sdk.node);
        cmd.current_dir(&web).arg(&launcher).args(args);
        run(&mut cmd, None, PROGRAM_LIMIT, "browser.mjs")
    };
    if browser(&["--find-chrome"]).status.code() != Some(0) {
        eprintln!("the page is not run: no Chrome found");
        return;
    }
    // A host that sends the two headers, then one that sends none: the worker adds them after one reload.
    for args in [
        &["index.html", "--for", "60"][..],
        &["index.html", "--for", "60", "--no-headers"][..],
    ] {
        let o = browser(args);
        assert_eq!(o.status.code(), Some(0), "{args:?}: {}", stderr(&o));
    }
    // Without its worker the page cannot start there, and says what the host must send.
    std::fs::remove_file(web.join("qb64rust-sw.js")).unwrap();
    let o = browser(&["index.html", "--for", "10", "--no-headers"]);
    let said = stderr(&o);
    assert_eq!(o.status.code(), Some(124), "{said}");
    assert!(
        said.contains("the page says: This game cannot start here.")
            && said.contains("Cross-Origin-Embedder-Policy: require-corp"),
        "{said}"
    );
}

/// Spec `compiler/wasm-target`, "Keys pressed over a page", "Sound in a page" and "Keys the browser would act on":
/// keys pressed over the page in headless Chrome reach `INKEY$`, the page blocks the
/// browser's own action for F3 and F7 and not for a letter, and the audio waits until a key other than Escape. The
/// launcher's `--env` gives the program a variable of any name. Needs the Emscripten SDK, as
/// [`wasm_builds_and_runs`], and Chrome.
#[test]
#[ignore = "builds with the Emscripten SDK (QB64RUST_EMSDK_ROOT) and the C++ toolchain"]
fn wasm_page_keys_and_sound() {
    let sdk = match qb64rust_driver::toolchain::find_emsdk(None) {
        Ok(sdk) => sdk,
        Err(why) => {
            eprintln!("skipped: no Emscripten SDK ({why})");
            return;
        }
    };
    let d = scratch("wasm-keys");
    // Each of the four things it checks is one bit of the exit status: 15 when all hold.
    std::fs::write(
        d.join("keys.bas"),
        "SCREEN 12\nSOUND 440, 1\nIF ENVIRON$(\"GAME_SEED\") = \"42\" THEN e = 1\nDO\n    k$ = INKEY$\n    \
         IF k$ = \"a\" THEN a = 1\n    IF k$ = CHR$(0) + \"=\" THEN f3 = 1\n    IF k$ = CHR$(0) + \"A\" THEN f7 = 1\n    \
         _LIMIT 100\nLOOP UNTIL k$ = \"q\"\nSYSTEM 8 * e + 4 * a + 2 * f3 + f7\n",
    )
    .unwrap();
    std::fs::create_dir_all(d.join("out")).unwrap();
    let o = qb64rust_build(&d, &["-q", "-x", "--target", "wasm", "keys.bas", "-o", "out/keys.js"]);
    assert!(o.status.success(), "{}", stdout(&o));
    let launcher = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tools/wasm/browser.mjs");
    let browser = |args: &[&str]| {
        let mut cmd = Command::new(&sdk.node);
        cmd.current_dir(d.join("out")).arg(&launcher).args(args);
        run(&mut cmd, None, PROGRAM_LIMIT, "browser.mjs")
    };
    if browser(&["--find-chrome"]).status.code() != Some(0) {
        eprintln!("the page is not run: no Chrome found");
        return;
    }
    // The first key waits for the page to start its program. Escape does not count as acting on the page, so the
    // audio still waits after it; F3 does, and by the next key the audio runs.
    let o = browser(&[
        "keys.html",
        "--for",
        "60",
        "--gesture-audio",
        "--env",
        "GAME_SEED=42",
        "--press",
        "10:Escape",
        "--press",
        "1:F3",
        "--press",
        "1:a",
        "--press",
        "1:F7",
        "--press",
        "1:q",
    ]);
    let said = stderr(&o);
    assert_eq!(o.status.code(), Some(15), "{said}");
    for line in [
        "audio before the first key: suspended",
        "pressed Escape: not blocked, audio suspended",
        "pressed F3: blocked",
        "pressed a: not blocked, audio running",
        "pressed F7: blocked, audio running",
    ] {
        assert!(said.contains(line), "{line}: {said}");
    }
}

/// Spec `compiler/wasm-target`, "BEEP on this target": `BEEP` waits half a second and the program goes on, under
/// Node and in a page. It stopped both before: tinyfd's beep looks for a sound tool with `popen`, which Emscripten
/// does not have (2026-11-28). Each program's exit status says whether the wait was at least 0.4 seconds. Needs the
/// Emscripten SDK, as [`wasm_builds_and_runs`], and Chrome for the page.
#[test]
#[ignore = "builds with the Emscripten SDK (QB64RUST_EMSDK_ROOT) and the C++ toolchain"]
fn wasm_beep() {
    let sdk = match qb64rust_driver::toolchain::find_emsdk(None) {
        Ok(sdk) => sdk,
        Err(why) => {
            eprintln!("skipped: no Emscripten SDK ({why})");
            return;
        }
    };
    let d = scratch("wasm-beep");
    let body = "t# = TIMER(.001)\nPRINT \"before\"\nBEEP\nPRINT \"after\"\nIF TIMER(.001) - t# >= .4 THEN SYSTEM 5\nSYSTEM 6\n";
    std::fs::write(d.join("console.bas"), format!("$CONSOLE:ONLY\n{body}")).unwrap();
    std::fs::write(d.join("page.bas"), format!("SCREEN 12\n{body}")).unwrap();
    std::fs::create_dir_all(d.join("out")).unwrap();
    for name in ["console", "page"] {
        let o = qb64rust_build(
            &d,
            &[
                "-q",
                "-x",
                "--target",
                "wasm",
                &format!("{name}.bas"),
                "-o",
                &format!("out/{name}.js"),
            ],
        );
        assert!(o.status.success(), "{name}: {}", stdout(&o));
    }
    let mut cmd = Command::new(&sdk.node);
    cmd.current_dir(d.join("out")).arg("console.js");
    let o = run(&mut cmd, None, PROGRAM_LIMIT, "node");
    assert_eq!(o.status.code(), Some(5), "{}{}", stdout(&o), stderr(&o));
    assert_eq!(stdout(&o).replace("\r\n", "\n"), "before\nafter\n");
    let launcher = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tools/wasm/browser.mjs");
    let browser = |args: &[&str]| {
        let mut cmd = Command::new(&sdk.node);
        cmd.current_dir(d.join("out")).arg(&launcher).args(args);
        run(&mut cmd, None, PROGRAM_LIMIT, "browser.mjs")
    };
    if browser(&["--find-chrome"]).status.code() != Some(0) {
        eprintln!("the page is not run: no Chrome found");
        return;
    }
    let o = browser(&["page.html", "--for", "60"]);
    assert_eq!(o.status.code(), Some(5), "{}", stderr(&o));
}

/// Spec `compiler/wasm-target`, "A pointer is 4 bytes on this target", "Arithmetic on an _OFFSET on this target",
/// "Layouts with pointers on this target" and "Reading and writing an _OFFSET on this target": their scenarios in
/// one program, built for wasm and run under Node. Needs the Emscripten SDK, as [`wasm_builds_and_runs`].
#[test]
#[ignore = "builds with the Emscripten SDK (QB64RUST_EMSDK_ROOT) and the C++ toolchain"]
fn wasm_pointer_types_run() {
    let sdk = match qb64rust_driver::toolchain::find_emsdk(None) {
        Ok(sdk) => sdk,
        Err(why) => {
            eprintln!("skipped: no Emscripten SDK ({why})");
            return;
        }
    };
    let d = scratch("wasm-pointers");
    std::fs::write(
        d.join("p.bas"),
        "$CONSOLE:ONLY\n$UNSTABLE:TYPEFIELDS\nTYPE t\n    a AS LONG\n    p AS _OFFSET\n    s AS STRING * 2\nEND TYPE\n\
         TYPE words\n    w(0 TO 1) AS STRING\nEND TYPE\nDIM p AS _OFFSET, v AS t, m AS _MEM, a AS LONG\n\
         DIM u AS _UNSIGNED _OFFSET, both AS words, blocks(2) AS _MEM\n\
         PRINT LEN(p)\nPRINT LEN(v)\nPRINT LEN(m)\n\
         m = _MEM(a)\n_MEMPUT m, m.OFFSET, 7 AS LONG\nPRINT a; m.SIZE\n\
         u = -1\nPRINT u; HEX$(u)\n\
         both.w(0) = \"one\": both.w(1) = \"two\"\nPRINT both.w(0); both.w(1)\n\
         PRINT LEN(_MK$(_OFFSET, 5)); _CV(_OFFSET, _MK$(_OFFSET, 5))\n\
         blocks(2) = m: a = 9\nPRINT _MEMGET(blocks(2), blocks(2).OFFSET, LONG); blocks(2).ELEMENTSIZE\n\
         p = m.OFFSET\nPRINT p = blocks(2).OFFSET\nSYSTEM\n",
    )
    .unwrap();
    let o = qb64rust_build(&d, &["-q", "-x", "--target", "wasm", "p.bas"]);
    assert!(o.status.success(), "{}", stdout(&o));
    let mut cmd = Command::new(&sdk.node);
    cmd.current_dir(&d).arg(d.join("build/p.js"));
    let o = run(&mut cmd, None, PROGRAM_LIMIT, "node");
    assert_eq!(
        stdout(&o).replace("\r\n", "\n"),
        " 4 \n 10 \n 40 \n 7  4 \n 4294967295 FFFFFFFF\nonetwo\n 4  5 \n 9  4 \n-1 \n"
    );
    assert_eq!(o.status.code(), Some(0), "{}", stdout(&o));
}

/// Spec `compiler/toolchain`, "The Emscripten SDK", scenario "No SDK": a wasm build with neither the option nor the
/// variable fails with status 1, names both and the `emsdk` command, and writes nothing.
#[test]
fn target_wasm_without_sdk() {
    let d = scratch("target-no-sdk");
    std::fs::write(d.join("p.bas"), SLICE_PROGRAM).unwrap();
    let mut cmd = compiler();
    cmd.current_dir(&d)
        .args(["-x", "--target", "wasm", "p.bas"])
        .env_remove("QB64RUST_EMSDK_ROOT")
        // An install root of the test's: an SDK installed on this machine is not seen.
        .env("QB64RUST_TOOLCHAIN_HOME", d.join("home"));
    let o = run(&mut cmd, None, COMPILER_LIMIT, "compiler");
    assert_eq!(o.status.code(), Some(1));
    let out = stdout(&o);
    for part in [
        "--emsdk-root",
        "QB64RUST_EMSDK_ROOT",
        "emsdk install 7.0.0",
        "qb64rust toolchain install --target wasm",
    ] {
        assert!(out.contains(part), "{part}: {out}");
    }
    assert!(!d.join("build/p.js").exists() && !d.join("build/p.wasm").exists());
}

/// Spec `compiler/toolchain`, "The Emscripten SDK", scenario "No make": with the SDK found and no host toolchain, a
/// wasm build fails with the message of "No toolchain found", since `make` comes from the toolchain. The SDK is a
/// folder of empty files in its layout: nothing of it is run before the toolchain is looked for.
#[test]
#[cfg(windows)]
fn target_wasm_without_make() {
    let d = scratch("target-no-make");
    std::fs::write(d.join("p.bas"), SLICE_PROGRAM).unwrap();
    let sdk = d.join("emsdk");
    let em = sdk.join("upstream/emscripten");
    std::fs::create_dir_all(&em).unwrap();
    for name in ["emcc.exe", "em++.exe", "emar.exe"] {
        std::fs::write(em.join(name), "").unwrap();
    }
    std::fs::write(em.join("emscripten-version.txt"), "\"7.0.0\"\n").unwrap();
    std::fs::write(sdk.join(".emscripten"), "").unwrap();
    std::fs::create_dir_all(sdk.join("node/24.19.0_64bit")).unwrap();
    std::fs::write(sdk.join("node/24.19.0_64bit/node.exe"), "").unwrap();
    let mut cmd = compiler();
    without_qb64pe(&mut cmd, &d.join("home"))
        .current_dir(&d)
        .args(["-q", "-x", "--target", "wasm", "p.bas"])
        .env("QB64RUST_EMSDK_ROOT", &sdk);
    let o = run(&mut cmd, None, COMPILER_LIMIT, "compiler");
    assert_eq!(o.status.code(), Some(1));
    let out = stdout(&o);
    for word in [
        "qb64rust toolchain install",
        "--toolchain-root",
        "QB64RUST_TOOLCHAIN_ROOT",
    ] {
        assert!(out.contains(word), "{word}: {out}");
    }
    assert!(!d.join("build/p.js").exists() && !d.join("build/p.wasm").exists());
}

/// Spec `compiler/wasm-target`, "What the target does not have is rejected", scenario "Checking only": `-z --target
/// wasm` reports the error and exits with status 1, and without `--target` the program is checked as before. The
/// error of a program that is not `$CONSOLE:ONLY` comes the same way ("Console programs only").
#[test]
fn target_wasm_check_only() {
    let d = scratch("target-check");
    std::fs::write(d.join("p.bas"), "$CONSOLE:ONLY\nPRINT 1\nPRINT 2\nSHELL \"dir\"\n").unwrap();
    let o = qb64rust(&d, &["-z", "--target", "wasm", "p.bas"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(
        stdout(&o).contains("p.bas:4:1: error: `SHELL` is not available on the wasm target"),
        "{}",
        stdout(&o)
    );
    let o = qb64rust(&d, &["-z", "p.bas"]);
    assert!(o.status.success(), "{}", stdout(&o));
    // A window program is taken (OpenSpec change `wasm-window`).
    std::fs::write(d.join("w.bas"), "PRINT 1\n").unwrap();
    let o = qb64rust(&d, &["-z", "--target", "wasm", "w.bas"]);
    assert!(o.status.success(), "{}", stdout(&o));
}

/// Spec `compiler/wasm-target`, scenario "A header-only library": a `DECLARE LIBRARY` that resolves to a header alone
/// is taken; one whose lookup finds a prebuilt file is "`DECLARE LIBRARY` is not available on the wasm target".
#[test]
fn target_wasm_libraries() {
    let d = scratch("target-libraries");
    std::fs::write(d.join("helper.h"), "int32_t twice(int32_t x) { return 2 * x; }\n").unwrap();
    std::fs::write(
        d.join("p.bas"),
        "$CONSOLE:ONLY\nDECLARE LIBRARY \"./helper\"\n    FUNCTION twice& (BYVAL x AS LONG)\nEND DECLARE\nPRINT twice&(2)\n",
    )
    .unwrap();
    let o = qb64rust(&d, &["-z", "--target", "wasm", "p.bas"]);
    assert!(o.status.success(), "{}", stdout(&o));
    std::fs::write(d.join("libprebuilt.a"), "not a real archive").unwrap();
    std::fs::write(
        d.join("q.bas"),
        "$CONSOLE:ONLY\nDECLARE LIBRARY \"./prebuilt\"\n    FUNCTION f& ()\nEND DECLARE\nPRINT f&\n",
    )
    .unwrap();
    let o = qb64rust(&d, &["-z", "--target", "wasm", "q.bas"]);
    assert_eq!(o.status.code(), Some(1));
    let out = stdout(&o);
    assert!(
        out.contains("q.bas:2:")
            && out.contains(
                "`DECLARE LIBRARY` is not available on the wasm target: `libprebuilt.a` is a prebuilt library"
            ),
        "{out}"
    );
}

/// Spec `compiler/web-serve`, "Serving a web folder" (scenario "Not a folder") and "The folder of a program"
/// ("Not built yet"); spec `compiler/cli`, "Serve subcommand". None of these listens.
#[test]
fn serve_refuses_what_it_cannot_serve() {
    let d = scratch("serve-refuses");
    let refused = |args: &[&str], parts: &[&str]| {
        let o = qb64rust(&d, args);
        let out = stdout(&o);
        assert_eq!(o.status.code(), Some(1), "{args:?}: {out}");
        for part in parts {
            assert!(out.contains(part), "{args:?} without `{part}`: {out}");
        }
    };
    refused(&["serve", "nowhere"], &["nowhere is not a folder"]);
    refused(&["serve"], &["web is not a folder"]);
    std::fs::write(d.join("game.bas"), "SCREEN 12\n").unwrap();
    refused(
        &["serve", "game.bas"],
        &["web is not a folder", "qb64rust -x --target wasm game.bas"],
    );
    // The output folder is the settings file's, as for a build.
    std::fs::write(d.join("qb64rust.toml"), "[build]\noutput = \"out\"\n").unwrap();
    std::fs::create_dir_all(d.join("out/web")).unwrap();
    refused(&["serve", "game.bas"], &["web has no index.html"]);
    refused(&["serve", "missing.bas"], &["cannot read missing.bas"]);
    for (args, part) in [
        (
            &["serve", "out/web", "--lan"][..],
            "serve does not know the option `--lan`",
        ),
        (&["serve", "out/web", "--port"][..], "--port needs a port number"),
        (&["serve", "out/web", "--port", "0"][..], "--port needs a port number"),
        (
            &["serve", "out/web", "--port", "70000"][..],
            "--port needs a port number",
        ),
        (
            &["serve", "out/web", "out"][..],
            "serve takes one folder or one program",
        ),
    ] {
        refused(args, &[part, "usage: qb64rust serve"]);
    }
    let o = qb64rust(&d, &["--help"]);
    for part in [
        "qb64rust serve [<folder>|<file.bas>]",
        "qb64rust test [<file or folder>...]",
    ] {
        assert!(stdout(&o).contains(part), "{part}: {}", stdout(&o));
    }
}

/// A running `qb64rust serve`, stopped when the test ends.
struct Served(std::process::Child);

impl Drop for Served {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// Starts `qb64rust serve` with `args` in `dir` and reads the port from the address on its first line.
fn serve(dir: &Path, args: &[&str]) -> (Served, u16, std::io::BufReader<std::process::ChildStdout>) {
    use std::io::BufRead as _;
    let mut child = compiler()
        .current_dir(dir)
        .arg("serve")
        .args(args)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let mut out = std::io::BufReader::new(child.stdout.take().unwrap());
    let served = Served(child);
    let mut line = Vec::new();
    out.read_until(b'\n', &mut line).unwrap();
    let line = text(&line);
    let port = line
        .trim()
        .strip_prefix("http://127.0.0.1:")
        .and_then(|rest| rest.strip_suffix('/'))
        .and_then(|port| port.parse().ok())
        .unwrap_or_else(|| panic!("the first line is the address: {line}"));
    (served, port, out)
}

/// The whole response to `request` from the server at `port` of `127.0.0.1`.
fn http(port: u16, request: &str) -> String {
    use std::io::{Read as _, Write as _};
    let mut stream = std::net::TcpStream::connect((std::net::Ipv4Addr::LOCALHOST, port)).unwrap();
    stream.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
    stream.write_all(request.as_bytes()).unwrap();
    let mut response = Vec::new();
    stream.read_to_end(&mut response).unwrap();
    text(&response)
}

/// Spec `compiler/web-serve`, "Serving a web folder", "Headers and content types" and "The address": a real server
/// on `127.0.0.1`, which is all it listens on, so Windows asks nothing (the user, 2026-11-25). The default port may
/// be taken by another run, so only the range is checked for the first server.
#[test]
fn serve_answers_on_the_loopback_address() {
    use std::io::BufRead as _;
    let d = scratch("serve");
    std::fs::create_dir_all(d.join("build/web")).unwrap();
    std::fs::write(d.join("build/web/index.html"), "<!doctype html><title>game</title>").unwrap();
    std::fs::write(d.join("build/web/game.wasm"), "wasm").unwrap();
    std::fs::write(d.join("qb64rust.toml"), "secret").unwrap();
    // Without an argument: `build/web` of the current folder.
    let (_first, port, _) = serve(&d, &[]);
    assert!((8064..=8083).contains(&port), "{port}");
    let page = http(port, "GET / HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n");
    assert!(page.starts_with("HTTP/1.1 200 OK\r\n"), "{page}");
    assert!(page.contains("Cross-Origin-Opener-Policy: same-origin\r\n"), "{page}");
    assert!(
        page.contains("Cross-Origin-Embedder-Policy: require-corp\r\n"),
        "{page}"
    );
    assert!(page.ends_with("\r\n\r\n<!doctype html><title>game</title>"), "{page}");
    let wasm = http(port, "HEAD /game.wasm HTTP/1.1\r\n\r\n");
    assert!(
        wasm.contains("Content-Type: application/wasm\r\n") && wasm.ends_with("\r\n\r\n"),
        "{wasm}"
    );
    let outside = http(port, "GET /../../qb64rust.toml HTTP/1.1\r\n\r\n");
    assert!(
        outside.starts_with("HTTP/1.1 404 ") && !outside.contains("secret"),
        "{outside}"
    );
    // A second server finds the port taken and takes a later one, with a note on saved games.
    let (_second, port2, mut out2) = serve(&d, &["build/web", "--no-headers"]);
    assert!(port2 > port && port2 <= 8083, "{port} then {port2}");
    let mut notes = Vec::new();
    for _ in 0..3 {
        out2.read_until(b'\n', &mut notes).unwrap();
    }
    let notes = text(&notes);
    assert!(
        notes.contains("port 8064 is taken") && notes.contains("saved games"),
        "{notes}"
    );
    let plain = http(port2, "GET /index.html HTTP/1.1\r\n\r\n");
    assert!(
        plain.starts_with("HTTP/1.1 200 OK\r\n") && !plain.contains("Cross-Origin"),
        "{plain}"
    );
    // A named port that is taken is an error.
    let o = qb64rust(&d, &["serve", "build/web", "--port", &port.to_string()]);
    assert_eq!(o.status.code(), Some(1));
    assert!(
        stdout(&o).contains(&format!("cannot serve on port {port} of 127.0.0.1")),
        "{}",
        stdout(&o)
    );
}

/// A server whose output nobody reads still serves, as with `qb64rust serve | head -1`. The pipe is closed before
/// the server's first line, which once ended the process with "Broken pipe" (CI, 2026-12-04).
#[test]
fn serve_outlives_a_closed_output() {
    let d = scratch("serve-closed");
    std::fs::create_dir_all(d.join("web")).unwrap();
    std::fs::write(d.join("web/index.html"), "page").unwrap();
    // A free port, named so that the server need not print it.
    let port = std::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0))
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let mut child = compiler()
        .current_dir(&d)
        .args(["serve", "web", "--port", &port.to_string()])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    drop(child.stdout.take());
    let mut served = Served(child);
    let start = std::time::Instant::now();
    while std::net::TcpStream::connect((std::net::Ipv4Addr::LOCALHOST, port)).is_err() {
        assert!(
            served.0.try_wait().unwrap().is_none(),
            "the server ended before it listened"
        );
        assert!(start.elapsed() < Duration::from_secs(20), "the server never listened");
        std::thread::sleep(Duration::from_millis(20));
    }
    let page = http(port, "GET / HTTP/1.1\r\n\r\n");
    assert!(
        page.starts_with("HTTP/1.1 200 OK\r\n") && page.ends_with("page"),
        "{page}"
    );
    assert!(served.0.try_wait().unwrap().is_none(), "the server ended");
}

/// A folder named `name` in `d`, made.
fn folder_in(d: &Path, name: &str) -> PathBuf {
    let folder = d.join(name);
    std::fs::create_dir_all(&folder).unwrap();
    folder
}

/// The build folder in libqb's copy of a program at `exe` whose own folder `make` does not take.
fn program_dir(exe: &Path) -> PathBuf {
    qb64rust_driver::build::program_dir(&support::repo().join("libqb"), exe)
}

/// A build with `make`, never from the build cache.
fn uncached_build(dir: &Path, args: &[&str]) -> Output {
    run(
        compiler()
            .current_dir(dir)
            .env_remove("QB64RUST_BUILD_CACHE")
            .args(args),
        None,
        COMPILER_LIMIT,
        "compiler",
    )
}

/// Builds `program` as `<stem>.bas` in `folder`, whose path has a space, with `options`; gives the output of its
/// run, with `\n` line ends. No build folder is left.
fn run_in_odd_folder(folder: &Path, stem: &str, program: &str, options: &[&str]) -> String {
    let bas = folder.join(format!("{stem}.bas"));
    std::fs::write(&bas, program).unwrap();
    let exe = folder.join(default_exe(stem));
    let mut args = options.to_vec();
    args.extend(["-q", "-x", bas.to_str().unwrap()]);
    let o = uncached_build(folder, &args);
    assert!(o.status.success(), "{}: {}", folder.display(), stdout(&o));
    assert!(
        !program_dir(&exe).exists(),
        "{}: a build folder is left",
        folder.display()
    );
    let ran = run(unattended(&exe).current_dir(folder), None, PROGRAM_LIMIT, "program");
    stdout(&ran).replace("\r\n", "\n")
}

/// Spec `compiler/pipeline`, "A program in any folder", scenarios "A space in the folder" and "Characters make and
/// the shell read" (OpenSpec change `build-path-spaces`): the program builds and runs, and only its executable is
/// new in its folder.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn a_program_in_any_folder_builds() {
    let d = scratch("any-folder");
    let mut names = vec!["my game", "a$b", "it's", "a&b", "a;b", "50%", "\u{65e5}"];
    if cfg!(unix) {
        names.push("a:b");
    }
    for name in names {
        let folder = folder_in(&d, name);
        let out = run_in_odd_folder(&folder, "p", "$CONSOLE:ONLY\nPRINT \"built\"\nSYSTEM\n", &[]);
        assert_eq!(out, "built\n", "{name}");
        let mut expected = vec!["p.bas".to_string(), default_exe("p")];
        expected.sort();
        // Mesa's DLLs are the test's own, put there to run the program (`support::link_opengl`).
        let mut files = files_under(&folder);
        files.retain(|f| !support::OPENGL_DLLS.contains(&f.as_str()));
        assert_eq!(files, expected, "{name}");
    }
}

/// The parts of a build that name a file of the build folder or of the program's, in a folder with a space:
/// `$EMBED`, a header of `DECLARE LIBRARY`, the license file; on Windows the icon and the version resource, and a
/// library file (OpenSpec change `build-path-spaces`, task 2.2).
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn the_parts_of_a_build_in_a_folder_with_a_space() {
    let d = scratch("space-parts");
    let folder = folder_in(&d, "my game");
    std::fs::write(folder.join("data.txt"), "embedded!").unwrap();
    std::fs::write(folder.join("twice.h"), "int32_t twice(int32_t x) { return 2 * x; }\n").unwrap();
    let embed = "$CONSOLE:ONLY\n$EMBED:'./data.txt','d'\nPRINT _EMBEDDED$(\"d\")\nSYSTEM\n";
    assert_eq!(run_in_odd_folder(&folder, "embed", embed, &[]), "embedded!\n");
    let header = "$CONSOLE:ONLY\nDECLARE LIBRARY \"./twice\"\n    FUNCTION twice& (BYVAL x AS LONG)\nEND DECLARE\n\
                  PRINT twice&(21)\nSYSTEM\n";
    assert_eq!(run_in_odd_folder(&folder, "header", header, &[]), " 42 \n");
    let plain = "$CONSOLE:ONLY\nPRINT \"licensed\"\nSYSTEM\n";
    assert_eq!(
        run_in_odd_folder(&folder, "license", plain, &["-f:GenerateLicenseFile=true"]),
        "licensed\n"
    );
    let license = std::fs::read(folder.join(format!("{}.license.txt", default_exe("license")))).unwrap();
    assert!(holds(&license, b"License of QB64-PE runtime"));
    #[cfg(windows)]
    {
        let icon = icon_16([0x11, 0x22, 0x33, 0xff]);
        std::fs::write(folder.join("game.ico"), &icon).unwrap();
        let resources =
            "$CONSOLE:ONLY\n$EXEICON:'./game.ico'\n$VERSIONINFO:ProductName=Spaced\nPRINT \"icon\"\nSYSTEM\n";
        assert_eq!(run_in_odd_folder(&folder, "icon", resources, &[]), "icon\n");
        let exe = std::fs::read(folder.join("icon.exe")).unwrap();
        let product: Vec<u8> = "Spaced".encode_utf16().flat_map(u16::to_le_bytes).collect();
        assert!(holds(&exe, &icon[22..]) && holds(&exe, &product));
        build_v37_libraries(&folder);
        let library = "$CONSOLE:ONLY\nDECLARE LIBRARY \"./v37c\"\n\
                       FUNCTION c_add& (BYVAL a AS LONG, BYVAL b AS LONG)\nEND DECLARE\nPRINT c_add&(20, 22)\nSYSTEM\n";
        assert_eq!(run_in_odd_folder(&folder, "library", library, &[]), " 42 \n");
    }
}

/// Requirement "A build folder that is kept": `--keep-build` in a folder with a space prints where the folder is, not
/// with `-q`; a C++ error names the kept folder and leaves no executable. `--print-build-inputs` gives the libqb half
/// that a program in an ordinary folder has.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn a_kept_build_folder_in_libqb_is_named() {
    let d = scratch("space-kept");
    let folder = folder_in(&d, "my game");
    let bas = folder.join("p.bas");
    std::fs::write(&bas, SLICE_PROGRAM).unwrap();
    let kept = program_dir(&folder.join(default_exe("p")));
    let line = format!("build folder kept: {}", kept.display());
    // On Unix the copy's path as the compiler finds it is not normalized, so the folder's own part is compared.
    let named = |text: &str| {
        text.contains("build folder kept: ") && text.contains(&*kept.file_name().unwrap().to_string_lossy())
    };
    let o = uncached_build(&folder, &["--keep-build", "-x", bas.to_str().unwrap()]);
    assert!(o.status.success() && named(&stdout(&o)), "no `{line}`: {}", stdout(&o));
    assert!(kept.join("temp/main.txt").is_file());
    let o = uncached_build(&folder, &["--keep-build", "-q", "-x", bas.to_str().unwrap()]);
    assert!(o.status.success() && !named(&stdout(&o)), "{}", stdout(&o));
    std::fs::remove_dir_all(&kept).unwrap();
    // The C++ error, in a header.
    std::fs::write(folder.join("bad.h"), "this is no C++;\n").unwrap();
    std::fs::write(
        &bas,
        "$CONSOLE:ONLY\nDECLARE LIBRARY \"./bad\"\n    FUNCTION f& ()\nEND DECLARE\nPRINT f&\n",
    )
    .unwrap();
    let o = uncached_build(&folder, &["-q", "-x", bas.to_str().unwrap()]);
    let said = format!("{}{}", stdout(&o), stderr(&o));
    assert_eq!(o.status.code(), Some(1), "{said}");
    assert!(named(&said), "no `{line}`: {said}");
    assert!(kept.is_dir() && !folder.join(default_exe("p")).exists());
    std::fs::remove_dir_all(&kept).unwrap();
    // The pass key's libqb half.
    let half = |dir: &Path| {
        std::fs::write(dir.join("p.bas"), SLICE_PROGRAM).unwrap();
        let o = uncached_build(dir, &["--print-build-inputs", dir.join("p.bas").to_str().unwrap()]);
        assert!(o.status.success(), "{}", stdout(&o));
        stdout(&o).lines().last().unwrap_or_default().to_string()
    };
    let odd = half(&folder);
    assert_eq!(odd.len(), 32, "{odd}");
    assert_eq!(odd, half(&folder_in(&d, "plain")));
    assert!(!kept.exists(), "--print-build-inputs left its folder inside libqb");
}

/// A program built inside libqb's copy has the permissions of its own folder, as any new file there, not those of the
/// copy (OpenSpec change `build-path-spaces`, design D5). The folder grants the group Guests, by its number, the
/// right to read, which no other folder does.
#[test]
#[ignore = "needs the QB64pe reference clone"]
#[cfg(windows)]
fn an_executable_has_the_permissions_of_its_folder() {
    let d = scratch("space-permissions");
    let folder = folder_in(&d, "my game");
    let icacls = |args: &[&str]| {
        let o = run(
            Command::new("icacls").current_dir(&folder).args(args),
            None,
            PROGRAM_LIMIT,
            "icacls",
        );
        assert!(o.status.success(), "{args:?}: {}", stdout(&o));
        stdout(&o)
    };
    icacls(&[".", "/grant", "*S-1-5-32-546:(OI)(CI)RX"]);
    run_in_odd_folder(&folder, "p", "$CONSOLE:ONLY\nPRINT 1\nSYSTEM\n", &[]);
    std::fs::write(folder.join("n.exe"), "a new file").unwrap();
    assert_eq!(icacls(&["p.exe"]), icacls(&["n.exe"]).replace("n.exe", "p.exe"));
}

/// Scenario "-z in a folder with a space": the C++ is beside the program, and its path is printed.
#[test]
fn generate_cpp_only_in_a_folder_with_a_space() {
    let d = scratch("z-space");
    let folder = folder_in(&d, "my game");
    std::fs::write(folder.join("p.bas"), SLICE_PROGRAM).unwrap();
    let o = qb64rust(&folder, &["-z", "p.bas"]);
    assert!(o.status.success(), "{}", stdout(&o));
    let temp = temp_of(&folder, &default_exe("p"));
    assert!(temp.join("main0.txt").is_file());
    let printed = PathBuf::from(stdout(&o).trim());
    assert!(
        printed.ends_with(
            Path::new("my game")
                .join(format!("{}.qb64rust", default_exe("p")))
                .join("temp")
        )
    );
}

/// A debug build made inside libqb's copy, whose C++ files its debug information names relative to the copy, stops at
/// a line of the program (OpenSpec change `build-path-spaces`, task 2.3).
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn dap_stops_in_a_program_in_a_folder_with_a_space() {
    use serde_json::json;
    let d = scratch("dap-space");
    let folder = folder_in(&d, "my game");
    let exe = debug_build(&folder, "spaced", "$CONSOLE:ONLY\nx = 1\nx = x + 1\nPRINT x\nSYSTEM\n");
    assert!(!program_dir(&exe).exists());
    let mut dap = dap_launch(&exe, &[], &[3], json!({}));
    let (s, reason, name, line) = dap_stop(&mut dap);
    assert_eq!((reason.as_str(), name.as_str(), line), ("breakpoint", "Main module", 3));
    dap.ok("continue", json!({"threadId": s["body"]["threadId"]}));
    dap.event("exited");
    dap.ok("disconnect", json!({}));
    assert_eq!(dap.finish().code(), Some(0));
}

/// The wasm target in a folder with a space: a console program runs under Node, a window program's web folder is
/// beside it, and neither names the program's folder or libqb's (OpenSpec change `build-path-spaces`, task 2.4).
#[test]
#[ignore = "builds with the Emscripten SDK (QB64RUST_EMSDK_ROOT) and the C++ toolchain"]
fn wasm_builds_in_a_folder_with_a_space() {
    let sdk = match qb64rust_driver::toolchain::find_emsdk(None) {
        Ok(sdk) => sdk,
        Err(why) => {
            eprintln!("skipped: no Emscripten SDK ({why})");
            return;
        }
    };
    let d = scratch("wasm-space");
    let folder = folder_in(&d, "my game");
    std::fs::write(folder.join("con.bas"), "$CONSOLE:ONLY\nPRINT \"spaced\"\nSYSTEM\n").unwrap();
    std::fs::write(folder.join("win.bas"), "SCREEN 13\nPRINT \"hi\"\n").unwrap();
    for name in ["con", "win"] {
        let bas = folder.join(format!("{name}.bas"));
        let o = uncached_build(&folder, &["-q", "-x", "--target", "wasm", bas.to_str().unwrap()]);
        assert!(o.status.success(), "{name}: {}", stdout(&o));
    }
    let build = folder.join("build");
    assert_eq!(
        files_under(&build),
        [
            "con.js",
            "con.wasm",
            "web/_headers",
            "web/index.html",
            "web/qb64rust-sw.js",
            "web/win.js",
            "web/win.wasm",
        ]
    );
    let mut node = Command::new(&sdk.node);
    node.current_dir(&folder).arg(build.join("con.js"));
    let o = run(&mut node, None, PROGRAM_LIMIT, "node");
    assert_eq!(stdout(&o).replace("\r\n", "\n"), "spaced\n");
    let repo = std::path::absolute(support::repo()).unwrap();
    for name in ["con.js", "con.wasm", "web/win.js", "web/win.wasm"] {
        let bytes = std::fs::read(build.join(name)).unwrap();
        for path in [&*d, repo.as_path()] {
            let path = path.to_string_lossy();
            for form in [path.replace('\\', "/"), path.replace('/', "\\")] {
                assert!(!holds(&bytes, form.as_bytes()), "{name} names {form}");
            }
        }
    }
}

/// A header that writes with `std::cout` and does not include `<iostream>`, and a program that calls it.
const SAY_H: &str = "void say(int n) { std::cout << \"library \" << n << std::endl; }\n";
const SAY_PROGRAM: &str = "$CONSOLE:ONLY\nDECLARE LIBRARY \"./say\"\n    SUB say (BYVAL n AS LONG)\n\
                           END DECLARE\nPRINT \"one\"\nsay 2\nPRINT \"three\"\nSYSTEM\n";

/// Builds `source`, beside `say.h`, with a linker map and gives the objects of the C++ library's streams, locales
/// and demangler that the map names, and the map.
#[cfg(windows)]
fn stream_objects(name: &str, source: &str) -> (Vec<&'static str>, String) {
    const OBJECTS: [&str; 5] = [
        "locale.cpp.obj",
        "iostream.cpp.obj",
        "ios.cpp.obj",
        "ios.instantiations.cpp.obj",
        "cxa_demangle.cpp.obj",
    ];
    let d = scratch(name);
    std::fs::write(d.join("say.h"), SAY_H).unwrap();
    std::fs::write(d.join("p.bas"), source).unwrap();
    let map = d.join("p.map");
    let flag = format!(
        "-f:ExtraLinkerFlags=-Wl,-Map={}",
        map.to_str().unwrap().replace('\\', "/")
    );
    let o = qb64rust_build(&d, &[&flag, "-q", "-x", "p.bas", "-o", "p.exe"]);
    assert!(o.status.success(), "{}", stdout(&o));
    let map = text(&std::fs::read(map).unwrap());
    let named = |object: &&str| map.split_whitespace().any(|w| w.starts_with(&format!("{object}:")));
    (OBJECTS.into_iter().filter(named).collect(), map)
}

/// A console program, and a program with sound and fonts, link none of the C++ library's streams, locales and
/// demangler (spec `compiler/pipeline`, "A program links no C++ stream or locale code"; OpenSpec change
/// `libqb-without-streams`, design D6). The last program uses `std::cout` itself, which shows that the names looked
/// for are the right ones.
#[test]
#[ignore = "needs the QB64pe reference clone"]
#[cfg(windows)]
fn a_program_links_no_stream_or_locale_code() {
    let (streams, _) = stream_objects("map-console", "$CONSOLE:ONLY\nPRINT \"hi\"\nSYSTEM\n");
    assert!(streams.is_empty(), "a console program links {streams:?}");
    let game = "$UNSTABLE:MIDI\nf& = _LOADFONT(\"x.ttf\", 16)\n_UPRINTSTRING (0, 0), \"text\"\n\
                s& = _SNDOPEN(\"x.mid\")\nSYSTEM\n";
    let (streams, map) = stream_objects("map-game", game);
    for object in ["primesynth.o:", "VSTiPlayer.o:", "font.o:"] {
        assert!(map.contains(object), "{object} is not linked");
    }
    assert!(streams.is_empty(), "a program with sound and fonts links {streams:?}");
    let (streams, _) = stream_objects("map-cout", SAY_PROGRAM);
    for object in ["locale.cpp.obj", "iostream.cpp.obj", "ios.cpp.obj"] {
        assert!(streams.contains(&object), "std::cout links no {object}: {streams:?}");
    }
}

/// A `DECLARE LIBRARY` header that writes with `std::cout`, without including `<iostream>`, builds and runs, and its
/// text comes in order with `PRINT`'s (spec `compiler/pipeline`, scenario "A library of the program's own").
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn a_library_may_use_streams() {
    let d = scratch("cout-library");
    std::fs::write(d.join("say.h"), SAY_H).unwrap();
    assert_eq!(build_and_run(&d, SAY_PROGRAM), "one\nlibrary 2\nthree\n");
}

/// The stack trace of a log entry names the program's procedures without their C++ types (spec `language/logging`,
/// "The stack trace of a log entry"; OpenSpec change `libqb-without-streams`, design D5).
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn a_log_entry_names_procedures_without_types() {
    let d = scratch("trace");
    let source = "$CONSOLE:ONLY\nOuter 3\nSYSTEM\nSUB Outer (n AS INTEGER)\n    x = Inner%(n, \"a\")\nEND SUB\n\
                  FUNCTION Inner% (k AS INTEGER, s AS STRING)\n    _LOGERROR \"here\"\n    Inner% = k\nEND FUNCTION\n";
    std::fs::write(d.join("p.bas"), source).unwrap();
    let exe = d.join("p.exe");
    let o = qb64rust_build(
        &d,
        &[
            "-f:StripDebugSymbols=false",
            "-q",
            "-x",
            "p.bas",
            "-o",
            exe.to_str().unwrap(),
        ],
    );
    assert!(o.status.success(), "{}", stdout(&o));
    let mut cmd = unattended(&exe);
    cmd.current_dir(&d)
        .env("QB64PE_LOG_HANDLERS", "file")
        .env("QB64PE_LOG_SCOPES", "qb64")
        .env("QB64PE_LOG_FILE_PATH", d.join("p.log"));
    let r = run(&mut cmd, None, PROGRAM_LIMIT, "program");
    assert_eq!(r.status.code(), Some(0), "{}", stdout(&r));
    let log = text(&std::fs::read(d.join("p.log")).unwrap());
    let names: Vec<&str> = log
        .lines()
        .filter(|l| l.starts_with('#'))
        .filter_map(|l| l.split_once("] in ").map(|(_, name)| name.trim_end()))
        .take(3)
        .collect();
    assert_eq!(names, ["INNER (QB64)", "OUTER (QB64)", "Main QB64 code"], "{log}");
}
