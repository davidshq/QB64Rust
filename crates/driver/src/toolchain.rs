//! The C++ toolchain a build and the debug adapter use (spec `compiler/toolchain`, design D1 to D4 of
//! `m6-toolchain`): where it is looked for ([`find`]), and its installation by `qb64rust toolchain install`
//! ([`install`]): the pinned upstream release of llvm-mingw, downloaded only when that command runs.
//!
//! On Windows a toolchain folder has llvm-mingw's layout (`bin\c++.exe`, `bin\mingw32-make.exe`, `bin\lldb-dap.exe`,
//! …); QB64pe's `internal\c\c_compiler` is one. On Linux the toolchain is the system's (design D1 of `m7-linux`):
//! `g++`, `make` and `objcopy` found on `PATH`, or a folder with `bin/g++` and `bin/make` given by the option or the
//! variable; nothing is downloaded, and what is missing is named with the distribution's packages
//! ([`packages_message`]). On macOS it is Apple's (design D3 of `m8-macos`): `clang++`, `make` and `nm` as `xcrun`
//! names them, or a folder with `bin/clang++` and `bin/make`; nothing is downloaded either
//! ([`macos_missing_message`]).

use crate::build;
use qb64rust_base::Platform;
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

/// The pinned release (design D1): byte for byte the reference clone's toolchain (design "Measured"). Changing it is
/// a change of its own, judged by the full test set.
pub const RELEASE: &str = "llvm-mingw-20260922-ucrt-x86_64";
pub const URL: &str =
    "https://github.com/mstorsjo/llvm-mingw/releases/download/20260922/llvm-mingw-20260922-ucrt-x86_64.zip";
pub const SIZE: u64 = 190_725_905;
pub const SHA256: &str = "e3ad77d117a4bea19a7a3b333341824d79a5a371004a10e25b8504e7b3047666";
/// The disk space the installed folder takes, in MB (design "Measured"), for the messages.
pub const DISK_MB: u64 = 460;

/// The release's tag, `20260922` of [`RELEASE`], as the messages name it.
pub fn release_tag() -> &'static str {
    RELEASE.split('-').nth(2).unwrap_or(RELEASE)
}

/// `--toolchain-root` as a variable.
pub const ROOT_ENV: &str = "QB64RUST_TOOLCHAIN_ROOT";
/// The folder the install goes into instead of `%LOCALAPPDATA%\qb64rust\toolchain` (design D3).
pub const HOME_ENV: &str = "QB64RUST_TOOLCHAIN_HOME";
/// The file an install writes into the toolchain folder last; a folder without it is not installed (design D3).
pub const MARKER: &str = "qb64rust-toolchain.txt";

/// What the install leaves out: the other three targets' folders and the Linux runtime libraries, none of which an
/// x86_64 Windows build reads (design "Measured").
const NOT_KEPT: [&str; 4] = [
    "aarch64-w64-mingw32",
    "armv7-w64-mingw32",
    "i686-w64-mingw32",
    "lib/clang/23/lib/linux",
];

/// Where the toolchain a lookup found came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// `--toolchain-root`.
    Option,
    /// `QB64RUST_TOOLCHAIN_ROOT`.
    Variable,
    /// The `internal\c\c_compiler` of a QB64pe folder given by `--qb64pe-root` or `QB64RUST_QB64PE_ROOT`.
    Qb64pe,
    /// The one `qb64rust toolchain install` put in place.
    Installed,
    /// The `internal\c\c_compiler` of the default clone, `..\QB64pe` next to the repository.
    Clone,
    /// Linux: the system's programs, found on `PATH` (design D1 of `m7-linux`). macOS: Apple's, as `xcrun` names
    /// them (design D3 of `m8-macos`).
    System,
}

impl Source {
    /// The line `qb64rust toolchain path` prints after the folder: a word, a colon, what it means. The extension
    /// reads the word.
    pub fn describe(self) -> &'static str {
        match self {
            Source::Option => "option: given by --toolchain-root",
            Source::Variable => "variable: given by QB64RUST_TOOLCHAIN_ROOT",
            Source::Qb64pe => "qb64pe: the toolchain of the QB64pe folder given",
            Source::Installed => "installed: the toolchain `qb64rust toolchain install` put in place",
            Source::Clone => "clone: the toolchain of the QB64pe clone next to the repository",
            Source::System => {
                "system: the system's C++ compiler and make (on Linux found on PATH, on macOS named by xcrun)"
            }
        }
    }
}

/// A program of the toolchain, named per platform by [`Tool::file_name`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    Cxx,
    Cc,
    Ar,
    Objcopy,
    Make,
    Windres,
    Nm,
    LldbDap,
    /// Apple's collector of a debug build's DWARF into a `.dSYM` (design D5 of `m8-macos`); run on macOS only.
    Dsymutil,
}

impl Tool {
    /// The tools a build runs, stamped for the build cache and the copy's objects (`build.rs`).
    pub const BUILD: [Tool; 5] = [Tool::Ar, Tool::Cc, Tool::Cxx, Tool::Objcopy, Tool::Make];

    pub fn file_name(self, platform: Platform) -> &'static str {
        match platform {
            Platform::Windows => match self {
                Tool::Cxx => "c++.exe",
                Tool::Cc => "gcc.exe",
                Tool::Ar => "ar.exe",
                Tool::Objcopy => "objcopy.exe",
                Tool::Make => "mingw32-make.exe",
                Tool::Windres => "windres.exe",
                Tool::Nm => "nm.exe",
                Tool::LldbDap => "lldb-dap.exe",
                Tool::Dsymutil => "dsymutil.exe",
            },
            Platform::Linux => match self {
                Tool::Cxx => "g++",
                Tool::Cc => "gcc",
                Tool::Ar => "ar",
                Tool::Objcopy => "objcopy",
                Tool::Make => "make",
                Tool::Windres => "windres",
                Tool::Nm => "nm",
                Tool::LldbDap => "lldb-dap",
                Tool::Dsymutil => "dsymutil",
            },
            // Apple's tools. `objcopy` and `windres` are none of them, and a build runs neither there.
            Platform::MacOs => match self {
                Tool::Cxx => "clang++",
                Tool::Cc => "clang",
                Tool::Ar => "ar",
                Tool::Objcopy => "objcopy",
                Tool::Make => "make",
                Tool::Windres => "windres",
                Tool::Nm => "nm",
                Tool::LldbDap => "lldb-dap",
                Tool::Dsymutil => "dsymutil",
            },
            Platform::Wasm => unreachable!("a toolchain is the host's (`Platform::toolchain`)"),
        }
    }
}

/// A toolchain folder and where it came from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    /// The toolchain folder; for [`Source::System`] the folder of the `g++` found (`/usr/bin`).
    pub folder: PathBuf,
    pub source: Source,
    pub platform: Platform,
    /// Where a system toolchain's programs and `lldb-dap` are looked for: on Linux the folders of `PATH`, on macOS the
    /// folders of the programs `xcrun` named.
    pub path: Vec<PathBuf>,
}

impl Found {
    /// A toolchain folder on a platform, with no `PATH` (the tests, and every Windows source).
    pub fn in_folder(folder: PathBuf, source: Source, platform: Platform) -> Found {
        Found {
            folder,
            source,
            platform,
            path: Vec::new(),
        }
    }

    /// A program of the toolchain: of a system toolchain the first on `PATH` (`<folder>/<name>` when none is), else
    /// `<folder>/bin/<name>`.
    pub fn tool(&self, tool: Tool) -> PathBuf {
        let name = tool.file_name(self.platform);
        if self.source == Source::System {
            return on_path(&self.path, name).unwrap_or_else(|| self.folder.join(name));
        }
        self.folder.join("bin").join(name)
    }
}

/// The first `<dir>/<name>` of `path` that is a file.
fn on_path(path: &[PathBuf], name: &str) -> Option<PathBuf> {
    path.iter().map(|d| d.join(name)).find(|p| p.is_file())
}

/// Whether `dir` holds the programs a build runs on `platform`.
fn is_toolchain(dir: &Path, platform: Platform) -> bool {
    [Tool::Cxx, Tool::Make]
        .iter()
        .all(|t| dir.join("bin").join(t.file_name(platform)).is_file())
}

/// The message of spec `compiler/toolchain`, "No toolchain found", for Windows.
pub fn missing_message() -> String {
    format!(
        "no C++ toolchain found: install it with `qb64rust toolchain install` (llvm-mingw {} from \
         github.com/mstorsjo/llvm-mingw, a {} MB download, about {DISK_MB} MB on disk), or give a toolchain folder \
         with --toolchain-root <dir> or the environment variable {ROOT_ENV}",
        release_tag(),
        SIZE / 1_000_000
    )
}

/// The message of spec `compiler/toolchain`, "No toolchain found on macOS" (design D3 of `m8-macos`).
pub fn macos_missing_message() -> String {
    format!(
        "no C++ toolchain found: install Apple's Command Line Tools with `xcode-select --install`, or give a \
         toolchain folder (with bin/clang++ and bin/make) with --toolchain-root <dir> or the environment variable \
         {ROOT_ENV}"
    )
}

/// What `xcrun` named on macOS: the system toolchain's programs (design D3 of `m8-macos`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Xcrun {
    cxx: PathBuf,
    make: PathBuf,
    nm: PathBuf,
}

/// Asks `xcrun` for Apple's `clang++`, `make` and `nm`: `None` when `xcode-select -p` names no folder or `xcrun`
/// names none of them. `xcode-select -p` comes first because it never opens the system's install dialog, which a
/// tool's stub in `/usr/bin` opens on a Mac without the tools (design D3 of `m8-macos`).
fn xcrun_tools() -> Option<Xcrun> {
    developer_folder()?;
    Some(Xcrun {
        cxx: xcrun_find("clang++")?,
        make: xcrun_find("make")?,
        nm: xcrun_find("nm")?,
    })
}

/// The folder `xcode-select -p` names, when it is one.
fn developer_folder() -> Option<PathBuf> {
    command_path("xcode-select", &["-p"]).filter(|p| p.is_dir())
}

/// The program `xcrun -f <name>` names, when it is a file. Asked only after [`developer_folder`].
fn xcrun_find(name: &str) -> Option<PathBuf> {
    command_path("xcrun", &["-f", name]).filter(|p| p.is_file())
}

/// The macOS SDK's folder, as `xcrun --show-sdk-path` names it. A build gives it to `make` as `SDKROOT`: Apple's
/// `clang++` started by its own path, not through the `/usr/bin` stub, does not know the SDK, which holds the C and
/// C++ headers (`'cstddef' file not found` on the `macos-15` runner, 2026-12-04).
pub fn macos_sdk() -> Option<PathBuf> {
    command_path("xcrun", &["--sdk", "macosx", "--show-sdk-path"]).filter(|p| p.is_dir())
}

/// The path a command prints on its first line, when it succeeds.
fn command_path(program: &str, args: &[&str]) -> Option<PathBuf> {
    let out = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    // The first line, as bytes: a path on macOS is bytes, as `OsStr` takes it there.
    let line = out.stdout.split(|&b| b == b'\n').next()?.trim_ascii();
    if !out.status.success() || line.is_empty() {
        return None;
    }
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt as _;
        Some(PathBuf::from(std::ffi::OsStr::from_bytes(line)))
    }
    // Never run off Unix (`xcrun` is macOS's); a path that is not ASCII is not taken there.
    #[cfg(not(unix))]
    {
        line.is_ascii()
            .then(|| PathBuf::from(line.iter().map(|&b| char::from(b)).collect::<String>()))
    }
}

/// The programs a system toolchain must have on `PATH` (spec `compiler/toolchain`, "Toolchain lookup").
const SYSTEM_TOOLS: [Tool; 3] = [Tool::Cxx, Tool::Make, Tool::Objcopy];

/// The message of "No toolchain found" on Linux: the programs `missing` from `PATH` and the packages of the
/// distribution `os_release` names.
pub fn linux_missing_message(missing: &[&str], os_release: Option<&[u8]>) -> String {
    let names = match missing {
        [] => String::new(),
        [one] => format!("{one} is"),
        [first @ .., last] => format!("{} and {last} are", first.join(", ")),
    };
    format!(
        "no C++ toolchain found: {names} not on PATH. {} Or give a toolchain folder (with bin/g++ and bin/make) with \
         --toolchain-root <dir> or the environment variable {ROOT_ENV}",
        packages_message(os_release)
    )
}

/// A distribution's packages for a build (spec `compiler/toolchain`, "The system packages"; design D1 of
/// `m7-linux`): the `ID`s and `ID_LIKE`s of `/etc/os-release` it covers, the install command and the packages.
/// QB64pe's `setup_lnx.sh` lists, less those no libqb build reads (measured, design "Measured"). `MANUAL.md` holds
/// the same lines; `vscode/scripts/package_download.py` (`manual_problems`) compares them.
pub const PACKAGES: [(&[&str], &str, &[&str]); 3] = [
    (
        &["debian", "ubuntu"],
        "sudo apt-get install",
        &[
            "build-essential",
            "libglu1-mesa-dev",
            "libasound2-dev",
            "libpng-dev",
            "libcurl4-openssl-dev",
            "libx11-dev",
            "libxcursor-dev",
            "libxrandr-dev",
            "libxinerama-dev",
            "libxi-dev",
        ],
    ),
    (
        &["fedora", "rhel", "centos"],
        "sudo dnf install",
        &[
            "gcc-c++",
            "make",
            "mesa-libGLU-devel",
            "alsa-lib-devel",
            "libpng-devel",
            "libcurl-devel",
            "libX11-devel",
            "libXcursor-devel",
            "libXrandr-devel",
            "libXinerama-devel",
            "libXi-devel",
        ],
    ),
    (
        &["arch"],
        "sudo pacman -S",
        &[
            "gcc",
            "make",
            "zlib",
            "curl",
            "glu",
            "alsa-lib",
            "libx11",
            "libxcursor",
            "libxrandr",
            "libxinerama",
            "libxi",
        ],
    ),
];

/// What a build needs where the distribution is none of [`PACKAGES`].
const GENERIC_PACKAGES: &str = "the C++ compiler (g++), make, and the development files of OpenGL, GLU, X11 (Xcursor, \
                                Xrandr, Xinerama, Xi), ALSA, libpng and libcurl";

/// The values of `ID` and `ID_LIKE` in the text of `/etc/os-release`, unquoted, in that order.
fn distribution_ids(os_release: &[u8]) -> Vec<String> {
    let mut ids = Vec::new();
    for key in ["ID=", "ID_LIKE="] {
        for line in os_release.split(|&b| b == b'\n') {
            if let Some(value) = line.strip_prefix(key.as_bytes()) {
                let value: Vec<u8> = value
                    .iter()
                    .copied()
                    .filter(|&b| b != b'"' && b != b'\'' && b != b'\r')
                    .collect();
                for word in value.split(|&b| b == b' ').filter(|w| !w.is_empty()) {
                    ids.push(word.iter().map(|&b| char::from(b.to_ascii_lowercase())).collect());
                }
            }
        }
    }
    ids
}

/// The install line of the distribution `os_release` names (the text of `/etc/os-release`): `ID` first, then each
/// word of `ID_LIKE`. `None` for a distribution none of [`PACKAGES`] covers.
pub fn install_command(os_release: Option<&[u8]>) -> Option<String> {
    distribution(os_release).map(|(_, command, packages)| format!("{command} {}", packages.join(" ")))
}

/// The row of [`PACKAGES`] for the distribution `os_release` names.
fn distribution(
    os_release: Option<&[u8]>,
) -> Option<&'static (&'static [&'static str], &'static str, &'static [&'static str])> {
    let ids = distribution_ids(os_release?);
    ids.iter()
        .find_map(|id| PACKAGES.iter().find(|(names, _, _)| names.contains(&id.as_str())))
}

/// The sentence that names the packages to install (design D1 of `m7-linux`): the install line of the distribution
/// detected, else what is needed.
pub fn packages_message(os_release: Option<&[u8]>) -> String {
    match install_command(os_release) {
        Some(line) => format!("Install the packages with `{line}`."),
        None => format!("Install {GENERIC_PACKAGES}."),
    }
}

/// The text of `/etc/os-release` (else `/usr/lib/os-release`, its fallback), if there is one.
pub fn os_release() -> Option<Vec<u8>> {
    std::fs::read("/etc/os-release")
        .or_else(|_| std::fs::read("/usr/lib/os-release"))
        .ok()
}

/// What a lookup reads, gathered so that the tests can give it without the process's environment.
#[derive(Default)]
struct Lookup {
    option: Option<PathBuf>,
    variable: Option<PathBuf>,
    /// The QB64pe folder given explicitly.
    qb64pe: Option<PathBuf>,
    /// The install root ([`home`]).
    home: Option<PathBuf>,
    /// The default clone, unless a QB64pe folder was given or `QB64RUST_QB64PE_ROOT` is set (empty: none).
    clone: Option<PathBuf>,
    /// Linux: the folders of `PATH`.
    path: Vec<PathBuf>,
    /// Linux: the text of `/etc/os-release`.
    os_release: Option<Vec<u8>>,
    /// macOS: what `xcrun` named ([`xcrun_tools`]).
    xcrun: Option<Xcrun>,
}

/// A variable's value, with an empty one as unset.
fn var(name: &str) -> Option<PathBuf> {
    std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from)
}

/// The install root: `QB64RUST_TOOLCHAIN_HOME`, else `%LOCALAPPDATA%\qb64rust\toolchain`.
pub fn home() -> Option<PathBuf> {
    var(HOME_ENV).or_else(|| var("LOCALAPPDATA").map(|d| d.join("qb64rust").join("toolchain")))
}

/// The installed toolchain under `home`: its folder, when it holds the marker an install writes last and the
/// programs a build runs.
pub fn installed(home: &Path) -> Option<PathBuf> {
    let folder = home.join(RELEASE);
    (folder.join(MARKER).is_file() && is_toolchain(&folder, Platform::Windows)).then_some(folder)
}

/// The folders of `PATH`, in order.
fn path_folders() -> Vec<PathBuf> {
    std::env::var_os("PATH")
        .map(|p| {
            std::env::split_paths(&p)
                .filter(|d| !d.as_os_str().is_empty())
                .collect()
        })
        .unwrap_or_default()
}

/// Finds the toolchain for `platform` in the order of spec `compiler/toolchain` (design D4 of `m6-toolchain`, D1 of
/// `m7-linux`): `--toolchain-root` (`toolchain_option`), `QB64RUST_TOOLCHAIN_ROOT`, then on Windows the
/// `internal\c\c_compiler` of a QB64pe folder given by `--qb64pe-root` (`qb64pe_option`) or `QB64RUST_QB64PE_ROOT`,
/// the installed toolchain, the default clone's, on Linux the system's programs on `PATH`, and on macOS the programs
/// `xcrun` names (design D3 of `m8-macos`). A folder named by the
/// option or the variable must be a toolchain; the others count only when they are one. A QB64pe folder given must be
/// one, as for a build ([`build::find_root`]), so that `toolchain path` and `dap` agree with it.
pub fn find(
    platform: Platform,
    toolchain_option: Option<&Path>,
    qb64pe_option: Option<&Path>,
) -> Result<Found, String> {
    let platform = platform.toolchain();
    let qb64pe_var = std::env::var_os(build::ROOT_ENV);
    let qb64pe_given = qb64pe_option.is_some() || qb64pe_var.as_ref().is_some_and(|v| !v.is_empty());
    let qb64pe = if qb64pe_given {
        build::find_root(qb64pe_option)?
    } else {
        None
    };
    let places = match platform {
        Platform::Windows => Lookup {
            option: toolchain_option.map(Path::to_path_buf),
            variable: var(ROOT_ENV),
            qb64pe,
            home: home(),
            clone: (qb64pe_option.is_none() && qb64pe_var.is_none()).then(build::default_clone),
            ..Lookup::default()
        },
        Platform::Linux => Lookup {
            option: toolchain_option.map(Path::to_path_buf),
            variable: var(ROOT_ENV),
            path: path_folders(),
            os_release: os_release(),
            ..Lookup::default()
        },
        Platform::MacOs => {
            let given = toolchain_option.map(Path::to_path_buf);
            let variable = var(ROOT_ENV);
            // `xcrun` is asked only when no folder is given.
            let xcrun = (given.is_none() && variable.is_none()).then(xcrun_tools).flatten();
            Lookup {
                option: given,
                variable,
                xcrun,
                ..Lookup::default()
            }
        }
        Platform::Wasm => unreachable!("a toolchain is the host's (`Platform::toolchain`)"),
    };
    find_in(platform, &places)
}

fn find_in(platform: Platform, p: &Lookup) -> Result<Found, String> {
    let found = |folder: &Path, source| Found {
        folder: std::path::absolute(folder).unwrap_or_else(|_| folder.to_path_buf()),
        source,
        platform,
        path: p.path.clone(),
    };
    for (given, source, how) in [
        (&p.option, Source::Option, "--toolchain-root"),
        (&p.variable, Source::Variable, ROOT_ENV),
    ] {
        if let Some(dir) = given {
            if is_toolchain(dir, platform) {
                return Ok(found(dir, source));
            }
            let (cxx, make) = match platform {
                Platform::Windows => ("bin\\c++.exe", "bin\\mingw32-make.exe"),
                Platform::Linux => ("bin/g++", "bin/make"),
                Platform::MacOs => ("bin/clang++", "bin/make"),
                Platform::Wasm => unreachable!("a toolchain is the host's (`Platform::toolchain`)"),
            };
            return Err(format!(
                "{} (given by {how}) is not a C++ toolchain folder: it has no {cxx} or {make}",
                dir.display()
            ));
        }
    }
    if platform == Platform::Linux {
        let missing: Vec<&str> = SYSTEM_TOOLS
            .iter()
            .map(|t| t.file_name(platform))
            .filter(|name| on_path(&p.path, name).is_none())
            .collect();
        if !missing.is_empty() {
            return Err(linux_missing_message(&missing, p.os_release.as_deref()));
        }
        let cxx = on_path(&p.path, Tool::Cxx.file_name(platform)).unwrap_or_default();
        let folder = cxx.parent().map(Path::to_path_buf).unwrap_or_default();
        return Ok(found(&folder, Source::System));
    }
    if platform == Platform::MacOs {
        let Some(x) = &p.xcrun else {
            return Err(macos_missing_message());
        };
        // Each program from the folders `xcrun` named: Xcode keeps `make` and `lldb-dap` apart from `clang++`.
        let mut path: Vec<PathBuf> = Vec::new();
        for dir in [&x.cxx, &x.make, &x.nm].into_iter().filter_map(|t| t.parent()) {
            if !path.iter().any(|d| d == dir) {
                path.push(dir.to_path_buf());
            }
        }
        return Ok(Found {
            folder: path.first().cloned().unwrap_or_default(),
            source: Source::System,
            platform,
            path,
        });
    }
    let compiler = |q: &PathBuf| q.join("internal").join("c").join("c_compiler");
    let is_windows_toolchain = |d: &PathBuf| is_toolchain(d, platform);
    if let Some(dir) = p.qb64pe.as_ref().map(compiler).filter(is_windows_toolchain) {
        return Ok(found(&dir, Source::Qb64pe));
    }
    if let Some(dir) = p.home.as_deref().and_then(installed) {
        return Ok(found(&dir, Source::Installed));
    }
    if let Some(dir) = p.clone.as_ref().map(compiler).filter(is_windows_toolchain) {
        return Ok(found(&dir, Source::Clone));
    }
    Err(missing_message())
}

/// The `lldb-dap` the debug adapter starts (spec `editor/debug-adapter`, "Adapter start and backend"; design D5 of
/// `m7-linux`). On Windows `bin\lldb-dap.exe` of the toolchain, whether it exists or not (the adapter names the path
/// when it does not). On Linux `bin/lldb-dap` of a toolchain folder given by the option or the variable, else the
/// `lldb-dap-<n>` on `PATH` with the highest `<n>` of at least [`LLDB_DAP_MINIMUM`] (Ubuntu's `lldb-20` installs
/// `lldb-dap-20`), else `lldb-dap` on `PATH` (of a version not known by its name). A versioned one of the minimum comes
/// before the plain name, which on Ubuntu 24.04 may be the distribution's older default (18). With none, the message
/// names the package and [`LLDB_DAP_MINIMUM`]; with only older versioned ones, it names the newest of them too: one is
/// not started, since 19's ends at the first value it reads (the review of the staged files, 2026-10-29). On macOS
/// see [`macos_lldb_dap`].
pub fn lldb_dap(found: &Found, os_release: Option<&[u8]>) -> Result<PathBuf, String> {
    match found.platform {
        Platform::Windows => return Ok(found.tool(Tool::LldbDap)),
        Platform::MacOs => {
            return macos_lldb_dap(found, || developer_folder().and_then(|_| xcrun_find("lldb-dap")));
        }
        Platform::Linux | Platform::Wasm => {}
    }
    let name = Tool::LldbDap.file_name(found.platform);
    if matches!(found.source, Source::Option | Source::Variable) {
        let p = found.folder.join("bin").join(name);
        if p.is_file() {
            return Ok(p);
        }
    }
    let mut best: Option<(u32, PathBuf)> = None;
    for dir in &found.path {
        let Ok(entries) = std::fs::read_dir(dir) else {
            continue;
        };
        for e in entries.flatten() {
            if let Some(v) = qb64rust_dap::lldb_dap_version(&e.path())
                && e.path().is_file()
                && best.as_ref().is_none_or(|(b, _)| v > *b)
            {
                best = Some((v, e.path()));
            }
        }
    }
    match best {
        Some((v, p)) if v >= LLDB_DAP_MINIMUM => Ok(p),
        older => on_path(&found.path, name).ok_or_else(|| lldb_dap_missing(older.as_ref(), os_release)),
    }
}

/// The `lldb-dap` on macOS (delta spec `editor/debug-adapter` of `m8-macos`): `bin/lldb-dap` of a toolchain folder
/// given by the option or the variable, else the one `xcrun -f lldb-dap` names (`xcrun`, asked only then), else
/// the message that Xcode 16 or its Command Line Tools provide it. Xcode 16.4 on the runner has one (task 1.5).
fn macos_lldb_dap(found: &Found, xcrun: impl FnOnce() -> Option<PathBuf>) -> Result<PathBuf, String> {
    if matches!(found.source, Source::Option | Source::Variable) {
        let p = found.folder.join("bin").join("lldb-dap");
        if p.is_file() {
            return Ok(p);
        }
    }
    xcrun().ok_or_else(|| {
        "lldb-dap not found: `xcrun -f lldb-dap` names none; Xcode 16 or its Command Line Tools, or later, \
         provide it (`xcode-select --install`)"
            .to_string()
    })
}

/// `qb64rust toolchain install` on Linux (spec `compiler/toolchain`, "Toolchain install"): downloads nothing; the
/// system toolchain found and the headers of the packages ([`crate::cpp_errors::SYSTEM_HEADERS`]) looked for in
/// `/usr/include` and `/usr/local/include`. The line to print when all are there, else the message of "No toolchain
/// found".
pub fn check_system() -> Result<String, String> {
    let found = find(Platform::Linux, None, None)?;
    let include = [Path::new("/usr/include"), Path::new("/usr/local/include")];
    let missing: Vec<&str> = crate::cpp_errors::SYSTEM_HEADERS
        .iter()
        .copied()
        .filter(|h| !include.iter().any(|d| d.join(h).is_file()))
        .collect();
    if !missing.is_empty() {
        return Err(format!(
            "the system toolchain is in {}, but the headers {} are missing. {}",
            found.folder.display(),
            missing.join(", "),
            packages_message(os_release().as_deref())
        ));
    }
    Ok(format!(
        "the system toolchain is used, nothing to install: {}",
        found.folder.display()
    ))
}

/// `qb64rust toolchain install` on macOS (spec `compiler/toolchain`, "Toolchain install on macOS"): downloads
/// nothing. The line to print when `xcrun` names Apple's tools, with the `clang++` found, else the message of "No
/// toolchain found on macOS".
pub fn check_macos() -> Result<String, String> {
    macos_install_line(find(Platform::MacOs, None, None))
}

/// [`check_macos`]'s answer for what the lookup found.
fn macos_install_line(found: Result<Found, String>) -> Result<String, String> {
    let found = found?;
    Ok(format!(
        "the system toolchain is used, nothing to install: {}",
        found.tool(Tool::Cxx).display()
    ))
}

/// The oldest `lldb-dap` the adapter's features work with (the adapter's [`qb64rust_dap::LLDB_DAP_MINIMUM`]).
pub const LLDB_DAP_MINIMUM: u32 = qb64rust_dap::LLDB_DAP_MINIMUM;

/// The message of spec `compiler/toolchain`, "The debugger's package". Debian and Ubuntu package each version apart
/// (`lldb-20`), and their plain `lldb` may be older than [`LLDB_DAP_MINIMUM`] (18 on Ubuntu 24.04). `older`: the newest
/// `lldb-dap-<n>` found below the minimum, which is named and not started.
fn lldb_dap_missing(older: Option<&(u32, PathBuf)>, os_release: Option<&[u8]>) -> String {
    let n = LLDB_DAP_MINIMUM;
    let package = match distribution(os_release) {
        Some((_, command, _)) if command.starts_with("sudo apt-get") => format!(
            "install lldb {n} or later with `{command} lldb-{n}` (where the distribution has none, from apt.llvm.org)"
        ),
        Some((_, command, _)) => format!("install lldb {n} or later with `{command} lldb`"),
        None => format!("install lldb {n} or later (its package is lldb on most distributions)"),
    };
    match older {
        Some((v, p)) => format!(
            "lldb-dap too old: {} is lldb-dap {v}, and the debugger needs {n} or later; {package}",
            p.display()
        ),
        None => format!("lldb-dap not found: no lldb-dap or lldb-dap-<n> on PATH; {package}"),
    }
}

/// `qb64rust toolchain install` (design D2, D3): the pinned release into [`home`].
pub fn install() -> Result<PathBuf, String> {
    let home = home().ok_or_else(|| format!("no folder to install into: set LOCALAPPDATA or {HOME_ENV}"))?;
    install_from(URL, SHA256, SIZE, &home)
}

/// `qb64rust toolchain install --from-zip <zip>`: the pinned release from a zip already downloaded, for a machine
/// whose own download fails. The zip is copied, checked against [`SHA256`] and unpacked exactly as a download is.
/// The suites VM uses it: in that VM, TLS downloads through Hyper-V's Default Switch broke partway through every
/// time on 2026-11-05, while the host's own download of the same file worked.
pub fn install_zip(zip: &Path) -> Result<PathBuf, String> {
    let home = home().ok_or_else(|| format!("no folder to install into: set LOCALAPPDATA or {HOME_ENV}"))?;
    let url = file_url(zip)?;
    install_inner(&url, SHA256, SIZE, &home, Some(zip))
}

/// The `file:///` URL of an existing file, for curl. Everything but letters, digits, `-._~/:` is percent-encoded,
/// so a space or a `#` in the path does not end the URL.
fn file_url(p: &Path) -> Result<String, String> {
    let abs = std::path::absolute(p).map_err(|e| format!("{}: {e}", p.display()))?;
    if !abs.is_file() {
        return Err(format!("no zip file at {}", abs.display()));
    }
    let text = abs
        .to_str()
        .ok_or_else(|| format!("the path {} is not Unicode", abs.display()))?;
    let mut url = String::from("file:///");
    for b in text.replace('\\', "/").bytes() {
        if b.is_ascii_alphanumeric() || b"-._~/:".contains(&b) {
            url.push(char::from(b));
        } else {
            url.push_str(&format!("%{b:02X}"));
        }
    }
    Ok(url)
}

/// `%SystemRoot%\System32\<name>`, by its full path: Git for Windows puts a GNU `tar` that cannot read a zip first
/// on many a `PATH` (design D2).
fn system_tool(name: &str) -> Result<PathBuf, String> {
    let root = var("SystemRoot").unwrap_or_else(|| PathBuf::from("C:\\Windows"));
    let p = root.join("System32").join(name);
    if p.is_file() {
        Ok(p)
    } else {
        Err(format!("{} not found", p.display()))
    }
}

/// What to do by hand when the install cannot: fetch the zip, unpack it, name the folder.
fn by_hand(url: &str) -> String {
    format!(
        "fetch {url} by hand, unpack it, and give its folder with --toolchain-root <dir> or the environment variable \
         {ROOT_ENV}"
    )
}

/// The message of an I/O error: what was done, on which path.
fn io_error(what: &str, p: &Path, e: std::io::Error) -> String {
    format!("{what} {}: {e}", p.display())
}

/// What an install holds once it may write its folder: the lock `home\install.lock`, `curl` and `tar`, and the
/// folder `home\download` made.
struct Prepared {
    _lock: std::fs::File,
    curl: PathBuf,
    tar: PathBuf,
    download: PathBuf,
}

/// The first steps of every install into `folder` under `home`: the lock taken, then nothing more when
/// `installed()` finds it installed already (`None`), else an unmarked folder (an interrupted install) deleted,
/// `curl` and `tar` found and `home\download` made. `what` names what is installed in the messages ("the
/// toolchain"), `hand` says how to install it by hand.
fn prepare_install(
    home: &Path,
    folder: &Path,
    installed: impl FnOnce() -> bool,
    what: &str,
    hand: &str,
) -> Result<Option<Prepared>, String> {
    std::fs::create_dir_all(home).map_err(|e| io_error("creating", home, e))?;
    let lock_path = home.join("install.lock");
    let lock = build::open_lock_file(&lock_path).map_err(|e| io_error("opening", &lock_path, e))?;
    lock.lock().map_err(|e| io_error("locking", &lock_path, e))?;
    if installed() {
        println!("installed already: {}", folder.display());
        return Ok(None);
    }
    if folder.exists() {
        println!("removing an interrupted install: {}", folder.display());
        std::fs::remove_dir_all(folder).map_err(|e| io_error("removing", folder, e))?;
    }
    let curl = system_tool("curl.exe").map_err(|e| format!("cannot fetch {what}: {e}; {hand}"))?;
    let tar = system_tool("tar.exe").map_err(|e| format!("cannot unpack {what}: {e}; {hand}"))?;
    let download = home.join("download");
    std::fs::create_dir_all(&download).map_err(|e| io_error("creating", &download, e))?;
    Ok(Some(Prepared {
        _lock: lock,
        curl,
        tar,
        download,
    }))
}

/// Fetches `url` into `zip` ([`fetch`]) and gives its SHA-256, for the caller to compare. A failed fetch says how
/// to install by hand (`hand`); one still waiting for the network does not.
fn fetch_and_hash(
    curl: &Path,
    url: &str,
    zip: &Path,
    size: u64,
    fetching: &str,
    what: &str,
    hand: &str,
) -> Result<String, String> {
    fetch(curl, url, zip, size, fetching, what).map_err(|e| match e {
        FetchError::Waiting(e) => e,
        FetchError::Failed(e) => format!("{e}; {hand}"),
    })?;
    println!("checking");
    sha256_of(zip)
}

/// Installs the release at `url`, whose SHA-256 is `sha256` and whose size is `size` (for the progress lines; 0:
/// unknown), into `home\<RELEASE>` (design D3): under the lock `home\install.lock`; nothing done when the folder is
/// installed already; an unmarked folder (an interrupted install) deleted first; the zip downloaded into
/// `home\download`, checked, unpacked into `home`, the folders of [`NOT_KEPT`] removed, the zip deleted, and the
/// marker written last. Progress goes to standard output. Folders of other releases are left alone. The released
/// binary calls it only with the pinned constants ([`install`]); the tests give a `file:///` URL.
pub fn install_from(url: &str, sha256: &str, size: u64, home: &Path) -> Result<PathBuf, String> {
    install_inner(url, sha256, size, home, None)
}

/// [`install_from`], or with `zip` the same steps for the user's own zip at `url` ([`install_zip`]). The zip's
/// messages say "copying" and "the zip", not "downloading", and its user's file is never touched: only the copy in
/// `home\download` is deleted.
fn install_inner(url: &str, sha256: &str, size: u64, home: &Path, zip_given: Option<&Path>) -> Result<PathBuf, String> {
    // What the messages call the fetch, and the address to fetch by hand: for a zip, the pinned release's.
    let (fetching, source, hand) = match zip_given {
        Some(p) => ("copying", p.display().to_string(), by_hand(URL)),
        None => ("downloading", url.to_string(), by_hand(url)),
    };
    let folder = home.join(RELEASE);
    let Some(Prepared {
        _lock,
        curl,
        tar,
        download,
    }) = prepare_install(home, &folder, || installed(home).is_some(), "the toolchain", &hand)?
    else {
        return Ok(folder);
    };
    let zip = download.join(url.rsplit('/').next().unwrap_or("toolchain.zip"));
    let _ = std::fs::remove_file(&zip);
    // Whatever goes wrong from here, nothing is left behind: not the zip, not a half-unpacked folder.
    let clean = || {
        let _ = std::fs::remove_file(&zip);
        let _ = std::fs::remove_dir(&download);
        let _ = std::fs::remove_dir_all(&folder);
    };

    println!("{fetching} {source}");
    let got = fetch_and_hash(&curl, url, &zip, size, fetching, "the toolchain", &hand).inspect_err(|_| clean())?;
    if !got.eq_ignore_ascii_case(sha256) {
        clean();
        return Err(match zip_given {
            Some(p) => format!(
                "the zip's SHA-256 is {got}, not {sha256}: {} is not the release qb64rust pins ({URL}), and nothing \
                 is installed; the zip itself is left as it was",
                p.display()
            ),
            None => format!(
                "the downloaded toolchain's SHA-256 is {got}, not {sha256}: the file is deleted and nothing is \
                 installed"
            ),
        });
    }

    println!("unpacking");
    let out = Command::new(&tar)
        .arg("-xf")
        .arg(&zip)
        .arg("-C")
        .arg(home)
        .output()
        .map_err(|e| {
            clean();
            format!("cannot run {}: {e}; {hand}", tar.display())
        })?;
    if !out.status.success() || !is_toolchain(&folder, Platform::Windows) {
        #[expect(clippy::disallowed_methods, reason = "tar's own message")]
        let why = String::from_utf8_lossy(&out.stderr).trim().to_string();
        clean();
        return Err(format!(
            "unpacking the toolchain failed (tar exit status {:?}{}{}); {hand}",
            out.status.code(),
            if why.is_empty() { "" } else { ": " },
            why,
        ));
    }
    for part in NOT_KEPT {
        let p = folder.join(part);
        if p.exists() {
            std::fs::remove_dir_all(&p).map_err(|e| {
                clean();
                io_error("removing", &p, e)
            })?;
        }
    }
    let _ = std::fs::remove_file(&zip);
    let _ = std::fs::remove_dir(&download);
    let marker = folder.join(MARKER);
    std::fs::write(&marker, format!("{RELEASE}\n{sha256}\n")).map_err(|e| {
        clean();
        io_error("writing", &marker, e)
    })?;
    println!("installed: {}", folder.display());
    Ok(folder)
}

/// Why [`fetch`] failed: waiting for curl failed, or curl could not run or did not fetch the file. The caller adds
/// what to do by hand to the second.
enum FetchError {
    Waiting(String),
    Failed(String),
}

/// Fetches `url` into `zip` with `curl`, with a progress line on standard output every 5 % of `size` (0: unknown,
/// no percentages). `fetching` is the verb of the lines, "downloading" or "copying", and `what` names what is
/// fetched in an error. The file is left as it is on a failure: the caller removes it.
fn fetch(curl: &Path, url: &str, zip: &Path, size: u64, fetching: &str, what: &str) -> Result<(), FetchError> {
    // `--retry-all-errors` makes `--retry` cover a connection that breaks partway through too: on 2026-11-04 a
    // download in the suites VM failed at 5% with curl exit 56 (schannel SEC_E_DECRYPT_FAILURE), which plain
    // `--retry` does not retry. A bad file still fails the caller's SHA-256 check.
    let mut child = Command::new(curl)
        .args(["-fL", "--retry", "3", "--retry-all-errors", "-sS", "-o"])
        .arg(zip)
        .arg(url)
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| FetchError::Failed(format!("cannot run {}: {e}", curl.display())))?;
    let mut shown = None;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => {}
            Err(e) => {
                let _ = child.kill();
                return Err(FetchError::Waiting(format!("waiting for {}: {e}", curl.display())));
            }
        }
        let have = std::fs::metadata(zip).map_or(0, |m| m.len());
        if let Some(percent) = have.saturating_mul(100).checked_div(size).map(|p| p.min(100)) {
            // Every 5 %, so that the extension's progress moves without a flood of lines.
            if shown.is_none_or(|s| percent >= s + 5) {
                println!("{fetching} {percent}%");
                shown = Some(percent - percent % 5);
            }
        }
        std::thread::sleep(Duration::from_millis(250));
    };
    if !status.success() {
        let mut why = Vec::new();
        if let Some(mut err) = child.stderr.take() {
            let _ = err.read_to_end(&mut why);
        }
        #[expect(clippy::disallowed_methods, reason = "curl's own message")]
        let why = String::from_utf8_lossy(&why).trim().to_string();
        return Err(FetchError::Failed(format!(
            "{fetching} {what} failed ({why}, curl exit status {})",
            status.code().map_or_else(|| "none".to_string(), |c| c.to_string()),
        )));
    }
    println!("{fetching} 100%");
    Ok(())
}

/// The SHA-256 of a file, in lower-case hex.
fn sha256_of(p: &Path) -> Result<String, String> {
    use sha2::Digest as _;
    let mut file = std::fs::File::open(p).map_err(|e| format!("reading {}: {e}", p.display()))?;
    let mut hasher = sha2::Sha256::new();
    let mut buf = vec![0; 1 << 20];
    loop {
        let n = file
            .read(&mut buf)
            .map_err(|e| format!("reading {}: {e}", p.display()))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hasher.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

/// The Emscripten release a build for the wasm target takes, and no other (spec `compiler/toolchain`, "The pinned
/// Emscripten release"; design D2 of `wasm-console`). Changing it is a change of its own, judged by the whole wasm
/// family.
pub const EMSDK_RELEASE: &str = "7.0.0";

/// The variable that names the Emscripten SDK's folder (spec `compiler/toolchain`, "The Emscripten SDK").
pub const EMSDK_ENV: &str = "QB64RUST_EMSDK_ROOT";

/// Where the Emscripten SDK came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EmsdkSource {
    /// `--emsdk-root`.
    Option,
    /// `QB64RUST_EMSDK_ROOT`.
    Variable,
    /// The one `qb64rust toolchain install --target wasm` put in place.
    Installed,
}

impl EmsdkSource {
    /// The line `qb64rust toolchain path --target wasm` prints after the folder, as [`Source::describe`].
    pub fn describe(self) -> &'static str {
        match self {
            EmsdkSource::Option => "option: given by --emsdk-root",
            EmsdkSource::Variable => "variable: given by QB64RUST_EMSDK_ROOT",
            EmsdkSource::Installed => "installed: by qb64rust toolchain install --target wasm",
        }
    }
}

/// An `emsdk` folder with [`EMSDK_RELEASE`] installed and activated, and the programs of it a wasm build runs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Emsdk {
    pub root: PathBuf,
    pub source: EmsdkSource,
    /// `upstream/emscripten/emcc`, `em++` and `emar` (on Windows with `.exe`, measured in `wasm-console`).
    pub emcc: PathBuf,
    pub empp: PathBuf,
    pub emar: PathBuf,
    /// The Node `emsdk` installed under `node/`, which runs a built program.
    pub node: PathBuf,
    /// The `.emscripten` file `emsdk activate` writes, given to the compiler as `EM_CONFIG`, so that no shell
    /// activation is needed.
    pub config: PathBuf,
    /// The Python `emsdk` installed under `python/` (on Windows; elsewhere it installs none), given to the compiler
    /// as `EMSDK_PYTHON`. Without it `emcc.exe` starts the `python.exe` of `PATH`, and fails where there is none
    /// (measured 2026-11-25, OpenSpec change `wasm-publish`, task 4.4).
    pub python: Option<PathBuf>,
}

/// The message of spec `compiler/toolchain`, "The Emscripten SDK", when none is found. A build downloads nothing:
/// on Windows `qb64rust toolchain install --target wasm` does ([`install_emsdk`]), and anywhere the SDK may be
/// installed by hand with Emscripten's own `emsdk`.
pub fn emsdk_missing_message() -> String {
    format!(
        "no Emscripten SDK found: a build for the wasm target needs Emscripten {EMSDK_RELEASE}. On Windows, \
         `qb64rust toolchain install --target wasm` downloads and installs it (about {EMSDK_DOWNLOAD_MB} MB). Or \
         install it with Emscripten's emsdk (github.com/emscripten-core/emsdk): `emsdk install {EMSDK_RELEASE}` and \
         `emsdk activate {EMSDK_RELEASE}`, and give its folder with --emsdk-root <dir> or the environment variable \
         {EMSDK_ENV}"
    )
}

/// The Emscripten SDK of a wasm build: `--emsdk-root` (`option`), else `QB64RUST_EMSDK_ROOT`, else the installed
/// one.
pub fn find_emsdk(option: Option<&Path>) -> Result<Emsdk, String> {
    find_emsdk_from(Platform::host(), option, var(EMSDK_ENV).as_deref(), home().as_deref())
}

/// [`find_emsdk`] on `host`, with the variable's value `variable` and no installed SDK.
pub fn find_emsdk_in(host: Platform, option: Option<&Path>, variable: Option<&Path>) -> Result<Emsdk, String> {
    find_emsdk_from(host, option, variable, None)
}

/// [`find_emsdk`] on `host`, with the variable's value `variable` and the install root `home`. A folder named by
/// the option or the variable is the one looked at, also when it holds no SDK: the installed one does not stand in
/// for it. The folder must hold `upstream/emscripten/emcc` and its `emscripten-version.txt` naming
/// [`EMSDK_RELEASE`], a Node under `node/`, and the `.emscripten` of `emsdk activate`.
pub fn find_emsdk_from(
    host: Platform,
    option: Option<&Path>,
    variable: Option<&Path>,
    home: Option<&Path>,
) -> Result<Emsdk, String> {
    let installed = home.and_then(emsdk_installed);
    let (dir, source, how) = match (option, variable, installed.as_deref()) {
        (Some(dir), ..) => (dir, EmsdkSource::Option, "--emsdk-root"),
        (None, Some(dir), _) => (dir, EmsdkSource::Variable, EMSDK_ENV),
        (None, None, Some(dir)) => (dir, EmsdkSource::Installed, "qb64rust toolchain install --target wasm"),
        (None, None, None) => return Err(emsdk_missing_message()),
    };
    let root = std::path::absolute(dir).unwrap_or_else(|_| dir.to_path_buf());
    let shown = root.display();
    let em = root.join("upstream").join("emscripten");
    let program = |name: &str| match host {
        Platform::Windows => em.join(format!("{name}.exe")),
        Platform::Linux | Platform::MacOs | Platform::Wasm => em.join(name),
    };
    let emcc = program("emcc");
    let version_file = em.join("emscripten-version.txt");
    if !emcc.is_file() || !version_file.is_file() {
        let name = emcc.file_name().unwrap_or_default().to_string_lossy();
        return Err(format!(
            "{shown} (given by {how}) is not an Emscripten SDK folder: it has no upstream/emscripten/{name} or \
             upstream/emscripten/emscripten-version.txt. {}",
            emsdk_missing_message()
        ));
    }
    let text = std::fs::read(&version_file).map_err(|e| format!("reading {}: {e}", version_file.display()))?;
    // The file holds the release in quotes, `"7.0.0"` (measured in `wasm-console`).
    // A release is ASCII: each byte is shown as its character.
    let text: String = text.trim_ascii().iter().map(|&b| char::from(b)).collect();
    let version = text.trim_matches('"').to_string();
    if version != EMSDK_RELEASE {
        return Err(format!(
            "the Emscripten SDK in {shown} (given by {how}) is release {version}; a build for the wasm target needs \
             release {EMSDK_RELEASE}: run `emsdk install {EMSDK_RELEASE}` and `emsdk activate {EMSDK_RELEASE}` in \
             that folder"
        ));
    }
    let config = root.join(".emscripten");
    if !config.is_file() {
        return Err(format!(
            "the Emscripten SDK in {shown} (given by {how}) is not activated: run `emsdk activate {EMSDK_RELEASE}` \
             in that folder"
        ));
    }
    // `node/<version>_64bit/node.exe` on Windows, `node/<version>_64bit/bin/node` elsewhere; the first in name
    // order when there are several.
    let node_name = match host {
        Platform::Windows => "node.exe",
        Platform::Linux | Platform::MacOs | Platform::Wasm => "bin/node",
    };
    let mut versions: Vec<PathBuf> = std::fs::read_dir(root.join("node"))
        .map(|d| d.flatten().map(|e| e.path()).collect())
        .unwrap_or_default();
    versions.sort();
    let Some(node) = versions.iter().map(|v| v.join(node_name)).find(|p| p.is_file()) else {
        return Err(format!(
            "the Emscripten SDK in {shown} (given by {how}) has no Node under node/: run `emsdk activate \
             {EMSDK_RELEASE}` in that folder"
        ));
    };
    // `python/<version>_64bit/python.exe`, the first in name order; none where `emsdk` installs none.
    let mut pythons: Vec<PathBuf> = std::fs::read_dir(root.join("python"))
        .map(|d| d.flatten().map(|e| e.path()).collect())
        .unwrap_or_default();
    pythons.sort();
    let python = pythons.iter().map(|v| v.join("python.exe")).find(|p| p.is_file());
    Ok(Emsdk {
        emcc,
        empp: program("em++"),
        emar: program("emar"),
        node,
        config,
        python,
        root,
        source,
    })
}

/// The folder of the installed Emscripten SDK under the install root ([`home`]).
pub const EMSDK_FOLDER: &str = "emsdk-7.0.0";

/// The download of the three archives of [`emsdk_archives`], in MB, for the messages (measured 2026-11-25).
pub const EMSDK_DOWNLOAD_MB: u64 = 815;
/// The disk space the installed SDK takes before its first build, in MB (measured 2026-11-25).
pub const EMSDK_DISK_MB: u64 = 2186;

/// One archive of the Emscripten SDK (OpenSpec change `wasm-publish`, design D4).
#[derive(Clone, Debug)]
pub struct Archive {
    pub url: String,
    pub sha256: String,
    /// The archive's size in bytes, for the progress lines (0: unknown).
    pub size: u64,
    /// The one folder at the archive's top whose contents are the part, or none when the part's files are at the
    /// top.
    pub top: Option<&'static str>,
    /// Where the part goes in the SDK's folder, as `emsdk install` lays it out.
    pub into: &'static str,
}

/// Where Emscripten keeps the builds of its releases and the Node and Python they run on (`emsdk.py`,
/// `emscripten_releases_builds_url`).
const EMSDK_STORE: &str = "https://storage.googleapis.com/webassembly/emscripten-releases-builds";

/// The three archives that `emsdk install 7.0.0` fetches on Windows x64, by the SDK's manifest
/// (`emsdk_manifest.json` and `emscripten-releases-tags.json` of `emsdk` at `708dcbc`): the compiler, whose build
/// is named by the release's hash, its Node and its Python. Emscripten publishes no checksum for them: these were
/// measured from one download on 2026-11-25.
pub fn emsdk_archives() -> [Archive; 3] {
    let archive = |path: &str, sha256: &str, size, top, into| Archive {
        url: format!("{EMSDK_STORE}/{path}"),
        sha256: sha256.to_string(),
        size,
        top,
        into,
    };
    [
        archive(
            "win/6afbd83493d647051772d491124187d4e9a0cda9/wasm-binaries.zip",
            "ada8333d584467723321ffe8928fb9dfb64f50bb22cc7c720722aad7fb3163d5",
            748_527_107,
            Some("install"),
            "upstream",
        ),
        archive(
            "deps/node-v24.19.0-win-x64.zip",
            "57f71ab3652e797d84acddc79c81cc9ff1c6ddb2a1974cdb83f00fee9bff4c73",
            37_304_352,
            Some("node-v24.19.0-win-x64"),
            "node/24.19.0_64bit",
        ),
        archive(
            "deps/python-3.13.3-0-win-amd64.zip",
            "6fe7a540c6b8b185780467cf7495e884ee62316ec4abb19e1c735b8a77c62465",
            29_736_374,
            None,
            "python/3.13.3_64bit",
        ),
    ]
}

/// The `.emscripten` file of the installed SDK: the five lines `emsdk activate` writes on Windows, where `$CFGDIR`
/// is the file's folder.
const EMSDK_CONFIG: &str = "NODE_JS = '$CFGDIR/node/24.19.0_64bit/node.exe'\n\
PYTHON = '$CFGDIR/python/3.13.3_64bit/python.exe'\n\
LLVM_ROOT = '$CFGDIR/upstream/bin'\n\
BINARYEN_ROOT = '$CFGDIR/upstream'\n\
EMSCRIPTEN_ROOT = '$CFGDIR/upstream/emscripten'\n";

/// The installed Emscripten SDK under `home`: its folder, when it holds the marker an install writes last.
pub fn emsdk_installed(home: &Path) -> Option<PathBuf> {
    let folder = home.join(EMSDK_FOLDER);
    folder.join(MARKER).is_file().then_some(folder)
}

/// What to do by hand when the SDK's install cannot.
fn emsdk_by_hand() -> String {
    format!(
        "install it by hand with Emscripten's emsdk (github.com/emscripten-core/emsdk): `emsdk install \
         {EMSDK_RELEASE}` and `emsdk activate {EMSDK_RELEASE}`, and give its folder with --emsdk-root <dir> or the \
         environment variable {EMSDK_ENV}"
    )
}

/// `qb64rust toolchain install --target wasm` (spec `compiler/toolchain`, "The Emscripten SDK is installed on
/// Windows"): the pinned release into [`home`]. On Linux nothing is downloaded: the SDK found is named, else the
/// `emsdk` commands are the error.
pub fn install_emsdk() -> Result<PathBuf, String> {
    if Platform::host() != Platform::Windows {
        return match find_emsdk(None) {
            Ok(sdk) => {
                println!("found: {}", sdk.root.display());
                Ok(sdk.root)
            }
            Err(_) => Err(format!(
                "qb64rust downloads the Emscripten SDK on Windows only; here, {}",
                emsdk_by_hand()
            )),
        };
    }
    let home = home().ok_or_else(|| format!("no folder to install into: set LOCALAPPDATA or {HOME_ENV}"))?;
    install_emsdk_from(&emsdk_archives(), &home)
}

/// Installs the Emscripten SDK from `archives` into `home\emsdk-7.0.0`, as [`install_from`] installs the C++
/// toolchain: under the lock `home\install.lock`; nothing done when the folder is installed already; an unmarked
/// folder (an interrupted install) deleted first; each archive downloaded into `home\download`, checked against
/// its SHA-256, unpacked and moved to its place, and deleted; then [`EMSDK_CONFIG`] written, the folder checked
/// as a build checks it, and the marker written last. Whatever fails, no folder is left that a build finds. The
/// released binary calls it only with [`emsdk_archives`]; the tests give `file:///` URLs.
pub fn install_emsdk_from(archives: &[Archive], home: &Path) -> Result<PathBuf, String> {
    let hand = emsdk_by_hand();
    let folder = home.join(EMSDK_FOLDER);
    let installed = || emsdk_installed(home).is_some();
    let Some(Prepared {
        _lock,
        curl,
        tar,
        download,
    }) = prepare_install(home, &folder, installed, "the Emscripten SDK", &hand)?
    else {
        return Ok(folder);
    };
    std::fs::create_dir_all(&folder).map_err(|e| io_error("creating", &folder, e))?;
    println!(
        "Emscripten {EMSDK_RELEASE}: about {EMSDK_DOWNLOAD_MB} MB to download, {EMSDK_DISK_MB} MB in {}",
        folder.display()
    );
    let result = (|| {
        for (n, archive) in archives.iter().enumerate() {
            let name = archive.url.rsplit('/').next().unwrap_or("archive.zip");
            let zip = download.join(name);
            let _ = std::fs::remove_file(&zip);
            println!("downloading {} ({} of {})", archive.url, n + 1, archives.len());
            let fetched = fetch_and_hash(
                &curl,
                &archive.url,
                &zip,
                archive.size,
                "downloading",
                "the Emscripten SDK",
                &hand,
            );
            let checked = fetched
                .and_then(|got| {
                    if got.eq_ignore_ascii_case(&archive.sha256) {
                        Ok(())
                    } else {
                        Err(format!(
                            "the SHA-256 of the downloaded {name} is {got}, not {}: the file is deleted and \
                             nothing is installed",
                            archive.sha256
                        ))
                    }
                })
                .and_then(|()| {
                    println!("unpacking");
                    unpack_part(&tar, &zip, &folder, archive).map_err(|e| format!("{e}; {hand}"))
                });
            let _ = std::fs::remove_file(&zip);
            checked?;
        }
        // The compiler's archive names its release `7.0.0-git`; `emsdk install` writes the release's own name over
        // it (`emsdk.py`, "Install an emscripten-version.txt file"), and that is its only step after unpacking.
        let version = folder.join("upstream/emscripten/emscripten-version.txt");
        if version.is_file() {
            std::fs::write(&version, format!("\"{EMSDK_RELEASE}\"\n")).map_err(|e| io_error("writing", &version, e))?;
        }
        let config = folder.join(".emscripten");
        std::fs::write(&config, EMSDK_CONFIG).map_err(|e| io_error("writing", &config, e))?;
        // As a build looks at it: the compiler, its release, a Node.
        find_emsdk_in(Platform::Windows, Some(&folder), None)
            .map_err(|e| format!("the archives did not give an Emscripten SDK: {e}"))?;
        let marker = folder.join(MARKER);
        let sums: String = archives.iter().map(|a| format!("{}\n", a.sha256)).collect();
        std::fs::write(&marker, format!("{EMSDK_FOLDER}\n{sums}")).map_err(|e| io_error("writing", &marker, e))
    })();
    let _ = std::fs::remove_dir(&download);
    if let Err(e) = result {
        let _ = std::fs::remove_dir_all(&folder);
        return Err(e);
    }
    println!("installed: {}", folder.display());
    Ok(folder)
}

/// Unpacks `zip` with `tar` and moves the part it holds to `archive.into` in `folder`: the contents of the
/// archive's one top folder, or all of it.
fn unpack_part(tar: &Path, zip: &Path, folder: &Path, archive: &Archive) -> Result<(), String> {
    let unpacked = folder.join(".unpacking");
    let _ = std::fs::remove_dir_all(&unpacked);
    std::fs::create_dir_all(&unpacked).map_err(|e| io_error("creating", &unpacked, e))?;
    let out = Command::new(tar)
        .arg("-xf")
        .arg(zip)
        .arg("-C")
        .arg(&unpacked)
        .output()
        .map_err(|e| format!("cannot run {}: {e}", tar.display()))?;
    let part = match archive.top {
        Some(top) => unpacked.join(top),
        None => unpacked.clone(),
    };
    if !out.status.success() || !part.is_dir() {
        #[expect(clippy::disallowed_methods, reason = "tar's own message")]
        let why = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(format!(
            "unpacking the Emscripten SDK failed (tar exit status {:?}{}{})",
            out.status.code(),
            if why.is_empty() { "" } else { ": " },
            why,
        ));
    }
    let to = folder.join(archive.into);
    if let Some(parent) = to.parent() {
        std::fs::create_dir_all(parent).map_err(|e| io_error("creating", parent, e))?;
    }
    // Windows refuses to move a folder while a scanner still reads its new files: tried again for a few seconds.
    let mut tries = 0;
    loop {
        match std::fs::rename(&part, &to) {
            Ok(()) => break,
            Err(_) if tries < 20 => {
                tries += 1;
                std::thread::sleep(Duration::from_millis(250));
            }
            Err(e) => return Err(io_error("moving the unpacked files to", &to, e)),
        }
    }
    let _ = std::fs::remove_dir_all(&unpacked);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fake toolchain folder: the two programs a lookup asks for, empty.
    fn fake(dir: &Path) -> PathBuf {
        std::fs::create_dir_all(dir.join("bin")).unwrap();
        std::fs::write(dir.join("bin/c++.exe"), "").unwrap();
        std::fs::write(dir.join("bin/mingw32-make.exe"), "").unwrap();
        dir.to_path_buf()
    }

    fn qb64pe(dir: &Path) -> PathBuf {
        fake(&dir.join("internal/c/c_compiler"));
        dir.to_path_buf()
    }

    fn marked(home: &Path) {
        fake(&home.join(RELEASE));
        std::fs::write(home.join(RELEASE).join(MARKER), "").unwrap();
    }

    fn abs(p: &Path) -> PathBuf {
        std::path::absolute(p).unwrap()
    }

    /// The order of spec `compiler/toolchain`, "Toolchain lookup": each place wins over those after it.
    #[test]
    fn toolchain_lookup_order() {
        let d = tempfile::tempdir().unwrap();
        let (option, variable) = (fake(&d.path().join("o")), fake(&d.path().join("v")));
        let (q, c) = (qb64pe(&d.path().join("q")), qb64pe(&d.path().join("c")));
        let home = d.path().join("home");
        marked(&home);
        let mut p = Lookup {
            option: Some(option.clone()),
            variable: Some(variable.clone()),
            qb64pe: Some(q.clone()),
            home: Some(home.clone()),
            clone: Some(c.clone()),
            ..Lookup::default()
        };
        let compiler = |q: &Path| abs(&q.join("internal/c/c_compiler"));
        let expect = [
            (abs(&option), Source::Option),
            (abs(&variable), Source::Variable),
            (compiler(&q), Source::Qb64pe),
            (abs(&home.join(RELEASE)), Source::Installed),
            (compiler(&c), Source::Clone),
        ];
        for (folder, source) in expect {
            assert_eq!(
                find_in(Platform::Windows, &p).unwrap(),
                Found::in_folder(folder, source, Platform::Windows)
            );
            // Take away the place that won.
            match source {
                Source::Option => p.option = None,
                Source::Variable => p.variable = None,
                Source::Qb64pe => p.qb64pe = None,
                Source::Installed => p.home = None,
                Source::Clone => p.clone = None,
                Source::System => unreachable!(),
            }
        }
        let err = find_in(Platform::Windows, &p).unwrap_err();
        assert_eq!(err, missing_message());
        assert!(
            err.contains("qb64rust toolchain install") && err.contains("190 MB"),
            "{err}"
        );
        assert!(err.contains("--toolchain-root") && err.contains(ROOT_ENV), "{err}");
    }

    /// A folder named by the option or the variable must be a toolchain; a QB64pe folder without one, an unmarked
    /// install and a clone without one are passed over.
    #[test]
    fn toolchain_lookup_skips_what_is_not_one() {
        let d = tempfile::tempdir().unwrap();
        let empty = d.path().join("empty");
        std::fs::create_dir_all(&empty).unwrap();
        let err = find_in(
            Platform::Windows,
            &Lookup {
                option: Some(empty.clone()),
                ..Lookup::default()
            },
        )
        .unwrap_err();
        assert!(
            err.contains("--toolchain-root") && err.contains("not a C++ toolchain"),
            "{err}"
        );
        let err = find_in(
            Platform::Windows,
            &Lookup {
                variable: Some(empty.clone()),
                ..Lookup::default()
            },
        )
        .unwrap_err();
        assert!(err.contains(ROOT_ENV), "{err}");
        // An unmarked folder (an interrupted install) is not installed.
        let home = d.path().join("home");
        fake(&home.join(RELEASE));
        assert_eq!(installed(&home), None);
        let c = qb64pe(&d.path().join("c"));
        let p = Lookup {
            qb64pe: Some(empty),
            home: Some(home),
            clone: Some(c.clone()),
            ..Lookup::default()
        };
        assert_eq!(find_in(Platform::Windows, &p).unwrap().source, Source::Clone);
    }

    /// Empty files named `names` in `dir`.
    fn files(dir: &Path, names: &[&str]) -> PathBuf {
        std::fs::create_dir_all(dir).unwrap();
        for n in names {
            std::fs::write(dir.join(n), "").unwrap();
        }
        dir.to_path_buf()
    }

    const UBUNTU: &str = "PRETTY_NAME=\"Ubuntu 24.04.4 LTS\"\nNAME=\"Ubuntu\"\nVERSION_ID=\"24.04\"\nID=ubuntu\n\
                          ID_LIKE=debian\n";

    /// The Linux order of spec `compiler/toolchain` (design D1 of `m7-linux`): the option, the variable, then the
    /// system's programs on `PATH`, the first folder that has each; a QB64pe folder, an install and the clone are
    /// Windows' places only.
    #[test]
    fn linux_lookup_order() {
        let d = tempfile::tempdir().unwrap();
        let folder = |n: &str| {
            files(&d.path().join(n).join("bin"), &["g++", "make"])
                .parent()
                .unwrap()
                .to_path_buf()
        };
        let (option, variable) = (folder("o"), folder("v"));
        let first = files(&d.path().join("p1"), &["make"]);
        let second = files(&d.path().join("p2"), &["g++", "make", "objcopy", "ar", "gcc"]);
        let home = d.path().join("home");
        marked(&home);
        let mut p = Lookup {
            option: Some(option.clone()),
            variable: Some(variable.clone()),
            qb64pe: Some(qb64pe(&d.path().join("q"))),
            home: Some(home),
            clone: Some(qb64pe(&d.path().join("c"))),
            path: vec![first.clone(), second.clone()],
            os_release: Some(UBUNTU.as_bytes().to_vec()),
            xcrun: None,
        };
        let got = find_in(Platform::Linux, &p).unwrap();
        assert_eq!((got.folder.clone(), got.source), (abs(&option), Source::Option));
        assert_eq!(got.tool(Tool::Cxx), abs(&option).join("bin/g++"));
        p.option = None;
        assert_eq!(find_in(Platform::Linux, &p).unwrap().source, Source::Variable);
        p.variable = None;
        let got = find_in(Platform::Linux, &p).unwrap();
        assert_eq!((got.folder.clone(), got.source), (abs(&second), Source::System));
        // Each program from the first folder of `PATH` that has it.
        assert_eq!(got.tool(Tool::Make), first.join("make"));
        assert_eq!(got.tool(Tool::Cxx), second.join("g++"));
        assert_eq!(got.tool(Tool::Objcopy), second.join("objcopy"));
        assert_eq!(Source::System.describe().split(':').next(), Some("system"));
    }

    /// No `g++` on Ubuntu: the message names it and the `apt-get` line (spec `compiler/toolchain`, "No g++ on
    /// Ubuntu"); a folder given that is not a toolchain names Linux's files.
    #[test]
    fn linux_no_toolchain() {
        let d = tempfile::tempdir().unwrap();
        let p = Lookup {
            path: vec![files(&d.path().join("p"), &["make"])],
            os_release: Some(UBUNTU.as_bytes().to_vec()),
            ..Lookup::default()
        };
        let err = find_in(Platform::Linux, &p).unwrap_err();
        assert!(err.contains("g++ and objcopy are not on PATH"), "{err}");
        assert!(err.contains("`sudo apt-get install build-essential "), "{err}");
        assert!(err.contains("--toolchain-root") && err.contains(ROOT_ENV), "{err}");
        assert!(!err.contains("qb64rust toolchain install"), "{err}");
        let empty = files(&d.path().join("empty"), &[]);
        let err = find_in(
            Platform::Linux,
            &Lookup {
                option: Some(empty),
                ..Lookup::default()
            },
        )
        .unwrap_err();
        assert!(err.contains("has no bin/g++ or bin/make"), "{err}");
    }

    /// The macOS order of spec `compiler/toolchain`, "Toolchain lookup on macOS" (design D3 of `m8-macos`): the
    /// option, the variable, then the programs `xcrun` named, each from its own folder as Xcode keeps them.
    #[test]
    fn macos_lookup_order() {
        let d = tempfile::tempdir().unwrap();
        let folder = |n: &str| {
            files(&d.path().join(n).join("bin"), &["clang++", "make"])
                .parent()
                .unwrap()
                .to_path_buf()
        };
        let (option, variable) = (folder("o"), folder("v"));
        let xcode = files(&d.path().join("toolchain"), &["clang++", "clang", "ar", "nm"]);
        let developer = files(&d.path().join("developer"), &["make", "lldb-dap"]);
        let mut p = Lookup {
            option: Some(option.clone()),
            variable: Some(variable.clone()),
            xcrun: Some(Xcrun {
                cxx: xcode.join("clang++"),
                make: developer.join("make"),
                nm: xcode.join("nm"),
            }),
            ..Lookup::default()
        };
        let got = find_in(Platform::MacOs, &p).unwrap();
        assert_eq!((got.folder.clone(), got.source), (abs(&option), Source::Option));
        assert_eq!(got.tool(Tool::Cxx), abs(&option).join("bin/clang++"));
        p.option = None;
        assert_eq!(find_in(Platform::MacOs, &p).unwrap().source, Source::Variable);
        p.variable = None;
        let got = find_in(Platform::MacOs, &p).unwrap();
        assert_eq!((got.folder.clone(), got.source), (xcode.clone(), Source::System));
        assert_eq!(got.tool(Tool::Cxx), xcode.join("clang++"));
        assert_eq!(got.tool(Tool::Cc), xcode.join("clang"));
        assert_eq!(got.tool(Tool::Ar), xcode.join("ar"));
        assert_eq!(got.tool(Tool::Make), developer.join("make"));
        assert_eq!(got.tool(Tool::Nm), xcode.join("nm"));
        // No `objcopy` is looked for, and none is there.
        assert!(!got.tool(Tool::Objcopy).exists());
        // `toolchain install` (spec "Toolchain install on macOS"): with the tools, the `clang++` found and exit 0.
        let line = macos_install_line(Ok(got)).unwrap();
        assert_eq!(
            line,
            format!(
                "the system toolchain is used, nothing to install: {}",
                xcode.join("clang++").display()
            )
        );
    }

    /// No Command Line Tools (`xcrun` named nothing): the message names `xcode-select --install`, the option and the
    /// variable, and no download (spec `compiler/toolchain`, "No toolchain found on macOS"); a folder given that is
    /// not a toolchain names macOS's files.
    #[test]
    fn macos_no_toolchain() {
        let err = find_in(Platform::MacOs, &Lookup::default()).unwrap_err();
        assert_eq!(err, macos_missing_message());
        assert!(err.contains("`xcode-select --install`"), "{err}");
        assert!(err.contains("--toolchain-root") && err.contains(ROOT_ENV), "{err}");
        assert!(
            !err.contains("qb64rust toolchain install") && !err.contains("download"),
            "{err}"
        );
        // `toolchain install` without them: the same message, as the failure (exit 1).
        assert_eq!(
            macos_install_line(find_in(Platform::MacOs, &Lookup::default())),
            Err(macos_missing_message())
        );
        let d = tempfile::tempdir().unwrap();
        let empty = files(&d.path().join("empty"), &[]);
        let err = find_in(
            Platform::MacOs,
            &Lookup {
                option: Some(empty),
                ..Lookup::default()
            },
        )
        .unwrap_err();
        assert!(err.contains("has no bin/clang++ or bin/make"), "{err}");
    }

    /// The install line by `/etc/os-release` (design D1 of `m7-linux`): `ID`, then `ID_LIKE`.
    #[test]
    fn packages_by_distribution() {
        let line = |text: &str| install_command(Some(text.as_bytes()));
        let apt = line(UBUNTU).unwrap();
        assert!(apt.starts_with("sudo apt-get install build-essential "), "{apt}");
        assert!(
            apt.contains(" libglu1-mesa-dev ") && apt.contains(" libasound2-dev "),
            "{apt}"
        );
        assert_eq!(line("ID=debian\nVERSION_ID=\"12\"\n"), Some(apt.clone()));
        // Linux Mint names Ubuntu in `ID_LIKE`.
        assert_eq!(line("ID=linuxmint\nID_LIKE=\"ubuntu debian\"\n"), Some(apt.clone()));
        let dnf = line("NAME=\"Fedora Linux\"\nID=fedora\n").unwrap();
        assert!(
            dnf.starts_with("sudo dnf install gcc-c++ make mesa-libGLU-devel "),
            "{dnf}"
        );
        assert_eq!(line("ID=\"rocky\"\nID_LIKE=\"rhel centos fedora\"\n"), Some(dnf));
        let pacman = line("NAME=\"Arch Linux\"\nID=arch\n").unwrap();
        assert!(pacman.starts_with("sudo pacman -S gcc make "), "{pacman}");
        assert_eq!(line("ID=manjaro\nID_LIKE=arch\n"), Some(pacman));
        assert_eq!(line("ID=alpine\n"), None);
        assert_eq!(install_command(None), None);
        let generic = packages_message(Some(b"ID=nixos\n"));
        assert!(generic.contains("g++") && generic.contains("ALSA"), "{generic}");
        assert!(packages_message(Some(UBUNTU.as_bytes())).contains(&apt));
    }

    /// The `lldb-dap` of design D5 of `m7-linux`: a given folder's, else the highest `lldb-dap-<n>` of the minimum,
    /// else `lldb-dap` on `PATH`, else the message with the package (naming the newest older `lldb-dap-<n>`, which is
    /// not started).
    #[test]
    fn linux_lldb_dap() {
        let d = tempfile::tempdir().unwrap();
        let tools = files(&d.path().join("usr"), &["g++", "make", "objcopy"]);
        let versions = files(
            &d.path().join("v"),
            &["lldb-dap-18", "lldb-dap-19", "lldb-dap-9", "lldb-dap-x"],
        );
        let found = |path: Vec<PathBuf>| Found {
            folder: tools.clone(),
            source: Source::System,
            platform: Platform::Linux,
            path,
        };
        let ubuntu = Some(UBUNTU.as_bytes());
        // Only older ones: refused, the newest named with the package.
        let err = lldb_dap(&found(vec![tools.clone(), versions.clone()]), ubuntu).unwrap_err();
        let newest_older = versions.join("lldb-dap-19").display().to_string();
        assert!(
            err.contains("lldb-dap too old")
                && err.contains(&format!("{newest_older} is lldb-dap 19"))
                && err.contains("`sudo apt-get install lldb-20`"),
            "{err}"
        );
        // The plain name, of a version not known, before an older versioned one.
        let plain = files(&d.path().join("plain"), &["lldb-dap"]);
        assert_eq!(
            lldb_dap(&found(vec![versions.clone(), plain.clone()]), ubuntu).unwrap(),
            plain.join("lldb-dap")
        );
        // A versioned one of the minimum before the plain name (Ubuntu 24.04's default `lldb-dap` is 18), the highest.
        let new = files(&d.path().join("new"), &["lldb-dap-20", "lldb-dap-21"]);
        let chosen = lldb_dap(&found(vec![plain.clone(), versions.clone(), new.clone()]), ubuntu).unwrap();
        assert_eq!(chosen, new.join("lldb-dap-21"));
        let err = lldb_dap(&found(vec![tools.clone()]), ubuntu).unwrap_err();
        assert!(
            err.contains("lldb-dap") && err.contains("lldb 20 or later with `sudo apt-get install lldb-20`"),
            "{err}"
        );
        // Elsewhere the plain package, with the same minimum.
        let fedora = Some(b"ID=fedora\n".as_slice());
        let err = lldb_dap(&found(vec![tools.clone()]), fedora).unwrap_err();
        assert!(
            err.contains("install lldb 20 or later with `sudo dnf install lldb`"),
            "{err}"
        );
        // A folder given by the option: its own, else `PATH`'s.
        let given = files(&d.path().join("given/bin"), &["g++", "make", "lldb-dap"]);
        let mut by_option = found(vec![plain.clone()]);
        by_option.source = Source::Option;
        by_option.folder = given.parent().unwrap().to_path_buf();
        assert_eq!(lldb_dap(&by_option, ubuntu).unwrap(), given.join("lldb-dap"));
        std::fs::remove_file(given.join("lldb-dap")).unwrap();
        assert_eq!(lldb_dap(&by_option, ubuntu).unwrap(), plain.join("lldb-dap"));
        // Windows: the toolchain's, as before.
        let win = Found::in_folder(tools.clone(), Source::Installed, Platform::Windows);
        assert_eq!(lldb_dap(&win, None).unwrap(), tools.join("bin").join("lldb-dap.exe"));
    }

    /// The `lldb-dap` on macOS (delta spec `editor/debug-adapter` of `m8-macos`): a given folder's, else
    /// `xcrun`'s answer, else the message naming Xcode 16; and the register of the first argument on arm64.
    #[test]
    fn macos_lldb_dap_lookup() {
        let d = tempfile::tempdir().unwrap();
        let given = files(&d.path().join("given/bin"), &["clang++", "make", "lldb-dap"]);
        let xcode = d.path().join("Xcode/usr/bin/lldb-dap");
        let system = Found {
            folder: d.path().join("Xcode/usr/bin"),
            source: Source::System,
            platform: Platform::MacOs,
            path: vec![],
        };
        // The system's: `xcrun`'s answer.
        assert_eq!(macos_lldb_dap(&system, || Some(xcode.clone())).unwrap(), xcode);
        // A folder given by the option or the variable: its own, and `xcrun` is not asked.
        for source in [Source::Option, Source::Variable] {
            let by = Found {
                folder: given.parent().unwrap().to_path_buf(),
                source,
                ..system.clone()
            };
            assert_eq!(
                macos_lldb_dap(&by, || panic!("xcrun asked")).unwrap(),
                given.join("lldb-dap")
            );
        }
        // A given folder without one: `xcrun`'s.
        std::fs::remove_file(given.join("lldb-dap")).unwrap();
        let by_option = Found {
            folder: given.parent().unwrap().to_path_buf(),
            source: Source::Option,
            ..system.clone()
        };
        assert_eq!(macos_lldb_dap(&by_option, || Some(xcode.clone())).unwrap(), xcode);
        // None: the message names lldb-dap and Xcode 16.
        let err = macos_lldb_dap(&system, || None).unwrap_err();
        assert!(
            err.contains("lldb-dap") && err.contains("Xcode 16 or its Command Line Tools, or later"),
            "{err}"
        );
        // The register of libqb's `error` argument: `w0` on arm64, whatever the system.
        assert_eq!(qb64rust_dap::first_arg(false, true), "$w0");
        assert_eq!(qb64rust_dap::first_arg(true, false), "$ecx");
        assert_eq!(qb64rust_dap::first_arg(false, false), "$edi");
    }

    // The install, in process (design D7), from a zip of a fake toolchain given by a `file:///` URL: no test
    // reaches the network.

    /// A zip as the release's: one top folder, the release's name, with a toolchain and one of the folders the
    /// install removes. Made by Windows' `tar.exe`. Gives its `file:///` URL, SHA-256 and size.
    #[cfg(windows)]
    fn release_zip(dir: &Path) -> (String, String, u64) {
        let src = dir.join("src");
        let top = fake(&src.join(RELEASE));
        std::fs::write(top.join("bin/lldb-dap.exe"), "x").unwrap();
        std::fs::create_dir_all(top.join("i686-w64-mingw32/lib")).unwrap();
        std::fs::write(top.join("i686-w64-mingw32/lib/a.a"), "x").unwrap();
        std::fs::create_dir_all(top.join("lib/clang/23/lib/linux")).unwrap();
        std::fs::write(top.join("lib/clang/23/lib/linux/b.a"), "x").unwrap();
        std::fs::create_dir_all(top.join("lib/clang/23/lib/windows")).unwrap();
        std::fs::write(top.join("lib/clang/23/lib/windows/c.a"), "x").unwrap();
        let zip = dir.join(format!("{RELEASE}.zip"));
        let o = Command::new(system_tool("tar.exe").unwrap())
            .arg("-a")
            .arg("-cf")
            .arg(&zip)
            .arg("-C")
            .arg(&src)
            .arg(RELEASE)
            .output()
            .unwrap();
        assert!(o.status.success(), "{o:?}");
        let url = format!("file:///{}", zip.to_string_lossy().replace('\\', "/"));
        let size = std::fs::metadata(&zip).unwrap().len();
        (url, sha256_of(&zip).unwrap(), size)
    }

    /// Nothing but the lock file (and, after an install, the toolchain folder) is left in the install root.
    #[cfg(windows)]
    fn left(home: &Path) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(home)
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    /// Install, then already installed: the second downloads nothing (the zip is gone before it runs).
    #[cfg(windows)]
    #[test]
    fn toolchain_install_then_installed_already() {
        let d = tempfile::tempdir().unwrap();
        let (url, sum, size) = release_zip(d.path());
        let home = d.path().join("home");
        let folder = install_from(&url, &sum, size, &home).unwrap();
        assert_eq!(folder, home.join(RELEASE));
        assert_eq!(installed(&home), Some(folder.clone()));
        assert_eq!(
            std::fs::read(folder.join(MARKER)).unwrap(),
            format!("{RELEASE}\n{sum}\n").into_bytes()
        );
        assert!(folder.join("bin/lldb-dap.exe").is_file());
        assert!(!folder.join("i686-w64-mingw32").exists());
        assert!(!folder.join("lib/clang/23/lib/linux").exists());
        assert!(folder.join("lib/clang/23/lib/windows/c.a").is_file());
        assert_eq!(left(&home), ["install.lock", RELEASE]);
        std::fs::remove_file(d.path().join(format!("{RELEASE}.zip"))).unwrap();
        assert_eq!(install_from(&url, &sum, size, &home).unwrap(), folder);
    }

    /// A wrong checksum: both sums in the message, nothing left.
    #[cfg(windows)]
    #[test]
    fn toolchain_install_wrong_checksum() {
        let d = tempfile::tempdir().unwrap();
        let (url, sum, size) = release_zip(d.path());
        let home = d.path().join("home");
        let wrong = "0".repeat(64);
        let err = install_from(&url, &wrong, size, &home).unwrap_err();
        assert!(err.contains(&sum) && err.contains(&wrong), "{err}");
        assert_eq!(left(&home), ["install.lock"]);
    }

    /// An unmarked folder, left by an interrupted install, is deleted and installed whole.
    #[cfg(windows)]
    #[test]
    fn toolchain_install_replaces_an_interrupted_one() {
        let d = tempfile::tempdir().unwrap();
        let (url, sum, size) = release_zip(d.path());
        let home = d.path().join("home");
        let partial = fake(&home.join(RELEASE));
        std::fs::write(partial.join("half.txt"), "x").unwrap();
        install_from(&url, &sum, size, &home).unwrap();
        assert!(!partial.join("half.txt").exists());
        assert!(installed(&home).is_some());
    }

    /// Two installs at once: one installs, the other waits on the lock and finds it installed.
    #[cfg(windows)]
    #[test]
    fn toolchain_install_twice_at_once() {
        let d = tempfile::tempdir().unwrap();
        let (url, sum, size) = release_zip(d.path());
        let home = d.path().join("home");
        let runs: Vec<_> = (0..2)
            .map(|_| {
                let (url, sum, home) = (url.clone(), sum.clone(), home.clone());
                std::thread::spawn(move || install_from(&url, &sum, size, &home))
            })
            .collect();
        for r in runs {
            assert_eq!(r.join().unwrap().unwrap(), home.join(RELEASE));
        }
        assert_eq!(left(&home), ["install.lock", RELEASE]);
    }

    /// A URL that fails: the URL and `--toolchain-root` named, nothing left.
    #[cfg(windows)]
    #[test]
    fn toolchain_install_url_fails() {
        let d = tempfile::tempdir().unwrap();
        let url = format!("file:///{}/no-such.zip", d.path().to_string_lossy().replace('\\', "/"));
        let home = d.path().join("home");
        let err = install_from(&url, SHA256, 0, &home).unwrap_err();
        assert!(err.contains(&url) && err.contains("--toolchain-root"), "{err}");
        assert_eq!(left(&home), ["install.lock"]);
    }

    /// `--from-zip`'s URL: a zip in a folder whose name has a space and a `#` installs, and the zip is kept.
    #[cfg(windows)]
    #[test]
    fn toolchain_install_from_a_zip_with_an_awkward_path() {
        let d = tempfile::tempdir().unwrap();
        let odd = d.path().join("a b#c");
        std::fs::create_dir_all(&odd).unwrap();
        let (_, sum, size) = release_zip(&odd);
        let zip = odd.join(format!("{RELEASE}.zip"));
        let url = file_url(&zip).unwrap();
        assert!(url.starts_with("file:///") && url.contains("a%20b%23c/"), "{url}");
        let home = d.path().join("home");
        assert_eq!(
            install_inner(&url, &sum, size, &home, Some(&zip)).unwrap(),
            home.join(RELEASE)
        );
        assert!(zip.is_file());
    }

    /// `--from-zip` with a zip that is not the pinned release: the message speaks of the zip, names it and the
    /// release's URL, says the zip is left as it was, and it is.
    #[cfg(windows)]
    #[test]
    fn toolchain_install_from_a_wrong_zip() {
        let d = tempfile::tempdir().unwrap();
        let (_, sum, size) = release_zip(d.path());
        let zip = d.path().join(format!("{RELEASE}.zip"));
        let home = d.path().join("home");
        let err = install_inner(&file_url(&zip).unwrap(), SHA256, size, &home, Some(&zip)).unwrap_err();
        assert!(
            err.starts_with(&format!("the zip's SHA-256 is {sum}, not {SHA256}: ")),
            "{err}"
        );
        assert!(err.contains(&zip.display().to_string()) && err.contains(URL), "{err}");
        assert!(
            err.contains("the zip itself is left as it was") && !err.contains("deleted"),
            "{err}"
        );
        assert!(zip.is_file());
        assert_eq!(left(&home), ["install.lock"]);
    }

    /// `--from-zip` with no such file: refused before anything is made.
    #[test]
    fn toolchain_install_from_a_missing_zip() {
        let d = tempfile::tempdir().unwrap();
        let err = file_url(&d.path().join("no-such.zip")).unwrap_err();
        assert!(
            err.starts_with("no zip file at ") && err.contains("no-such.zip"),
            "{err}"
        );
    }

    /// A fake `emsdk` folder for `host` with release `release`, activated, with a Node.
    fn fake_emsdk(dir: &Path, host: Platform, release: &str) -> PathBuf {
        let em = dir.join("upstream/emscripten");
        std::fs::create_dir_all(&em).unwrap();
        let (exe, node) = match host {
            Platform::Windows => (".exe", "node/24.19.0_64bit/node.exe"),
            _ => ("", "node/24.19.0_64bit/bin/node"),
        };
        for name in ["emcc", "em++", "emar"] {
            std::fs::write(em.join(format!("{name}{exe}")), "").unwrap();
        }
        std::fs::write(em.join("emscripten-version.txt"), format!("\"{release}\"\n")).unwrap();
        std::fs::write(dir.join(".emscripten"), "").unwrap();
        let node = dir.join(node);
        std::fs::create_dir_all(node.parent().unwrap()).unwrap();
        std::fs::write(&node, "").unwrap();
        dir.to_path_buf()
    }

    /// Spec `compiler/toolchain`, "The Emscripten SDK": the option wins over the variable, the variable is used
    /// alone, and with neither the message names both, the release and the two `emsdk` commands.
    #[test]
    fn emsdk_lookup() {
        let d = tempfile::tempdir().unwrap();
        for host in [Platform::Windows, Platform::Linux] {
            let o = fake_emsdk(&d.path().join(format!("o{host:?}")), host, EMSDK_RELEASE);
            let v = fake_emsdk(&d.path().join(format!("v{host:?}")), host, EMSDK_RELEASE);
            let found = find_emsdk_in(host, Some(&o), Some(&v)).unwrap();
            assert_eq!((found.root.clone(), found.source), (abs(&o), EmsdkSource::Option));
            assert!(
                found.emcc.is_file() && found.node.is_file() && found.config.is_file(),
                "{found:?}"
            );
            let found = find_emsdk_in(host, None, Some(&v)).unwrap();
            // An SDK without a Python of its own, as on Linux: the compiler takes the one of `PATH`.
            assert_eq!(found.python, None);
            assert_eq!((found.root, found.source), (abs(&v), EmsdkSource::Variable));
        }
        let err = find_emsdk_in(Platform::Windows, None, None).unwrap_err();
        for part in ["--emsdk-root", EMSDK_ENV, "emsdk install 7.0.0", "emsdk activate 7.0.0"] {
            assert!(err.contains(part), "{part}: {err}");
        }
        // A folder that is no SDK names what it lacks.
        let err = find_emsdk_in(Platform::Windows, Some(d.path()), None).unwrap_err();
        assert!(
            err.contains("is not an Emscripten SDK folder") && err.contains("emcc.exe"),
            "{err}"
        );
    }

    /// Spec `compiler/toolchain`, "The pinned Emscripten release", scenario "Another release"; and an SDK that is not
    /// activated or has no Node.
    #[test]
    fn emsdk_another_release() {
        let d = tempfile::tempdir().unwrap();
        let old = fake_emsdk(&d.path().join("old"), Platform::Windows, "6.0.13");
        let err = find_emsdk_in(Platform::Windows, Some(&old), None).unwrap_err();
        assert!(
            err.contains("release 6.0.13") && err.contains("needs release 7.0.0"),
            "{err}"
        );
        let sdk = fake_emsdk(&d.path().join("sdk"), Platform::Windows, EMSDK_RELEASE);
        std::fs::remove_file(sdk.join(".emscripten")).unwrap();
        let err = find_emsdk_in(Platform::Windows, Some(&sdk), None).unwrap_err();
        assert!(err.contains("is not activated"), "{err}");
        std::fs::write(sdk.join(".emscripten"), "").unwrap();
        std::fs::remove_dir_all(sdk.join("node")).unwrap();
        let err = find_emsdk_in(Platform::Windows, Some(&sdk), None).unwrap_err();
        assert!(err.contains("has no Node"), "{err}");
    }

    /// Spec `compiler/toolchain`, "The Emscripten SDK": the installed SDK is the third place, and a folder named
    /// by the option or the variable is not replaced by it.
    #[test]
    fn emsdk_lookup_finds_the_installed_one_last() {
        let d = tempfile::tempdir().unwrap();
        let home = d.path().join("home");
        let installed = fake_emsdk(&home.join(EMSDK_FOLDER), Platform::Windows, EMSDK_RELEASE);
        let find = |option: Option<&Path>, variable: Option<&Path>| {
            find_emsdk_from(Platform::Windows, option, variable, Some(&home))
        };
        // No marker: an install that did not finish is not found.
        assert!(find(None, None).unwrap_err().contains("no Emscripten SDK found"));
        std::fs::write(installed.join(MARKER), EMSDK_FOLDER).unwrap();
        let found = find(None, None).unwrap();
        assert_eq!((found.root, found.source), (abs(&installed), EmsdkSource::Installed));
        assert_eq!(
            EmsdkSource::Installed.describe(),
            "installed: by qb64rust toolchain install --target wasm"
        );
        let other = fake_emsdk(&d.path().join("other"), Platform::Windows, EMSDK_RELEASE);
        assert_eq!(find(None, Some(&other)).unwrap().source, EmsdkSource::Variable);
        assert_eq!(find(Some(&other), None).unwrap().source, EmsdkSource::Option);
        // A named folder that holds no SDK is the error; the installed one does not stand in.
        let empty = d.path().join("empty");
        std::fs::create_dir_all(&empty).unwrap();
        for err in [
            find(Some(&empty), None).unwrap_err(),
            find(None, Some(&empty)).unwrap_err(),
        ] {
            assert!(
                err.contains("is not an Emscripten SDK folder") && err.contains("empty"),
                "{err}"
            );
        }
        let err = find_emsdk_from(Platform::Windows, None, None, None).unwrap_err();
        assert!(err.contains("qb64rust toolchain install --target wasm"), "{err}");
    }

    /// Three archives as Emscripten's: the compiler under `install`, Node under its release's folder, and Python
    /// with its files at the top. Made by Windows' `tar.exe`; each with its `file:///` URL and SHA-256.
    /// `with_compiler` false leaves `emcc.exe` out, as an archive that is not the SDK's.
    #[cfg(windows)]
    fn sdk_archives(dir: &Path, with_compiler: bool) -> Vec<Archive> {
        let src = dir.join("src");
        let em = src.join("compiler/install/emscripten");
        std::fs::create_dir_all(&em).unwrap();
        std::fs::create_dir_all(src.join("compiler/install/bin")).unwrap();
        std::fs::write(src.join("compiler/install/bin/clang.exe"), "x").unwrap();
        for name in ["em++.exe", "emar.exe"] {
            std::fs::write(em.join(name), "x").unwrap();
        }
        if with_compiler {
            std::fs::write(em.join("emcc.exe"), "x").unwrap();
        }
        // As the real archive names its release (measured 2026-11-25).
        std::fs::write(em.join("emscripten-version.txt"), format!("\"{EMSDK_RELEASE}-git\"\n")).unwrap();
        std::fs::create_dir_all(src.join("node/node-v24.19.0-win-x64")).unwrap();
        std::fs::write(src.join("node/node-v24.19.0-win-x64/node.exe"), "x").unwrap();
        std::fs::create_dir_all(src.join("python/Lib")).unwrap();
        std::fs::write(src.join("python/python.exe"), "x").unwrap();
        std::fs::write(src.join("python/Lib/os.py"), "x").unwrap();
        [
            ("compiler", vec!["install"], Some("install"), "upstream"),
            (
                "node",
                vec!["node-v24.19.0-win-x64"],
                Some("node-v24.19.0-win-x64"),
                "node/24.19.0_64bit",
            ),
            ("python", vec!["python.exe", "Lib"], None, "python/3.13.3_64bit"),
        ]
        .into_iter()
        .map(|(name, members, top, into)| {
            let zip = dir.join(format!("{name}.zip"));
            let o = Command::new(system_tool("tar.exe").unwrap())
                .arg("-a")
                .arg("-cf")
                .arg(&zip)
                .arg("-C")
                .arg(src.join(name))
                .args(members)
                .output()
                .unwrap();
            assert!(o.status.success(), "{o:?}");
            Archive {
                url: file_url(&zip).unwrap(),
                sha256: sha256_of(&zip).unwrap(),
                size: std::fs::metadata(&zip).unwrap().len(),
                top,
                into,
            }
        })
        .collect()
    }

    /// Spec `compiler/toolchain`, "The Emscripten SDK is installed on Windows", scenarios "Install" and "Already
    /// installed": the three parts where `emsdk` puts them, the configuration, the marker last, and a build's
    /// lookup finds it. The second install downloads nothing (the archives are gone before it runs).
    #[cfg(windows)]
    #[test]
    fn emsdk_install_then_installed_already() {
        let d = tempfile::tempdir().unwrap();
        let archives = sdk_archives(d.path(), true);
        let home = d.path().join("home");
        let folder = install_emsdk_from(&archives, &home).unwrap();
        assert_eq!(folder, home.join(EMSDK_FOLDER));
        for file in [
            "upstream/emscripten/emcc.exe",
            "upstream/emscripten/emscripten-version.txt",
            "upstream/bin/clang.exe",
            "node/24.19.0_64bit/node.exe",
            "python/3.13.3_64bit/python.exe",
            "python/3.13.3_64bit/Lib/os.py",
        ] {
            assert!(folder.join(file).is_file(), "{file}");
        }
        assert_eq!(
            std::fs::read(folder.join(".emscripten")).unwrap(),
            EMSDK_CONFIG.as_bytes()
        );
        // The release's own name, as `emsdk install` writes it over the archive's `7.0.0-git`.
        assert_eq!(
            std::fs::read(folder.join("upstream/emscripten/emscripten-version.txt")).unwrap(),
            b"\"7.0.0\"\n"
        );
        let sums: String = archives.iter().map(|a| format!("{}\n", a.sha256)).collect();
        assert_eq!(
            std::fs::read(folder.join(MARKER)).unwrap(),
            format!("{EMSDK_FOLDER}\n{sums}").into_bytes()
        );
        assert!(!folder.join(".unpacking").exists());
        assert_eq!(left(&home), [EMSDK_FOLDER, "install.lock"]);
        let found = find_emsdk_from(Platform::Windows, None, None, Some(&home)).unwrap();
        // Its own Python is the compiler's, so that none is needed on `PATH`.
        assert_eq!(found.python, Some(folder.join("python/3.13.3_64bit/python.exe")));
        assert_eq!((found.root, found.source), (folder.clone(), EmsdkSource::Installed));
        for zip in ["compiler.zip", "node.zip", "python.zip"] {
            std::fs::remove_file(d.path().join(zip)).unwrap();
        }
        assert_eq!(install_emsdk_from(&archives, &home).unwrap(), folder);
    }

    /// Scenario "A wrong checksum", here of the second archive: both sums in the message, and nothing left, not
    /// the first archive's files either.
    #[cfg(windows)]
    #[test]
    fn emsdk_install_wrong_checksum() {
        let d = tempfile::tempdir().unwrap();
        let mut archives = sdk_archives(d.path(), true);
        let (right, wrong) = (archives[1].sha256.clone(), "0".repeat(64));
        archives[1].sha256.clone_from(&wrong);
        let home = d.path().join("home");
        let err = install_emsdk_from(&archives, &home).unwrap_err();
        assert!(
            err.contains(&right) && err.contains(&wrong) && err.contains("node.zip"),
            "{err}"
        );
        assert_eq!(left(&home), ["install.lock"]);
        assert_eq!(emsdk_installed(&home), None);
    }

    /// Spec `compiler/toolchain`, "An SDK install that does not finish": an unmarked folder is deleted and
    /// installed whole; a download that fails names the `emsdk` commands and leaves nothing; and two installs at
    /// once give one.
    #[cfg(windows)]
    #[test]
    fn emsdk_install_that_does_not_finish() {
        let d = tempfile::tempdir().unwrap();
        let archives = sdk_archives(d.path(), true);
        let home = d.path().join("home");
        let mut missing = archives.clone();
        missing[2].url = format!("file:///{}/no-such.zip", d.path().to_string_lossy().replace('\\', "/"));
        let err = install_emsdk_from(&missing, &home).unwrap_err();
        for part in [
            "no-such.zip",
            "emsdk install 7.0.0",
            "emsdk activate 7.0.0",
            "--emsdk-root",
        ] {
            assert!(err.contains(part), "{part}: {err}");
        }
        assert_eq!(left(&home), ["install.lock"]);
        // An interrupted install: the compiler unpacked, no marker.
        let partial = fake_emsdk(&home.join(EMSDK_FOLDER), Platform::Windows, EMSDK_RELEASE);
        std::fs::write(partial.join("half.txt"), "x").unwrap();
        assert_eq!(emsdk_installed(&home), None);
        let runs: Vec<_> = (0..2)
            .map(|_| {
                let (archives, home) = (archives.clone(), home.clone());
                std::thread::spawn(move || install_emsdk_from(&archives, &home))
            })
            .collect();
        for r in runs {
            assert_eq!(r.join().unwrap().unwrap(), home.join(EMSDK_FOLDER));
        }
        assert!(!partial.join("half.txt").exists());
        assert_eq!(left(&home), [EMSDK_FOLDER, "install.lock"]);
    }

    /// Archives that do not give an SDK (no `emcc.exe`): an error, and no folder that a build would find.
    #[cfg(windows)]
    #[test]
    fn emsdk_install_of_what_is_no_sdk() {
        let d = tempfile::tempdir().unwrap();
        let archives = sdk_archives(d.path(), false);
        let home = d.path().join("home");
        let err = install_emsdk_from(&archives, &home).unwrap_err();
        assert!(err.contains("the archives did not give an Emscripten SDK"), "{err}");
        assert_eq!(left(&home), ["install.lock"]);
    }

    /// The pinned archives: Emscripten's store, a checksum and a size each, and the folders of the configuration.
    #[test]
    fn emsdk_archives_are_pinned() {
        let archives = emsdk_archives();
        for a in &archives {
            assert!(
                a.url.starts_with("https://storage.googleapis.com/webassembly/"),
                "{}",
                a.url
            );
            assert!(a.sha256.len() == 64 && a.size > 0, "{a:?}");
            assert!(EMSDK_CONFIG.contains(a.into), "{}", a.into);
        }
        let total: u64 = archives.iter().map(|a| a.size).sum();
        assert_eq!(total / 1_000_000, EMSDK_DOWNLOAD_MB);
    }
}
