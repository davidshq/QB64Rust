//! Building an executable against this repo's copy of libqb with the C++ toolchain `toolchain.rs` finds (design
//! D8; design D2 of `libqb-copy`; design D4 of `m6-toolchain`).
//!
//! The fragments go into `<exe folder>\<exe name>.qb64rust\temp\` (or a folder inside the copy, for a path `make`
//! does not take: [`take_build_dir`]), a copy of the copy's `qbx.cpp` into `...\c\` (it includes the fragments as `../temp/*.txt`), and the copy's `Makefile` is run with command-line
//! overrides so that `qbx.o`, the `.sym` file and the executable stay outside it and the toolchain is the one
//! found. libqb objects are built into the copy's git-ignored places if missing and reused otherwise; nothing is
//! written into a QB64pe folder or the toolchain.

use crate::toolchain::{Found, Source, Tool};
use qb64rust_base::Platform;
use qb64rust_codegen_cpp::Fragments;
use std::path::{Path, PathBuf};
use std::process::Command;

pub const ROOT_ENV: &str = "QB64RUST_QB64PE_ROOT";
pub const LIBQB_ENV: &str = "QB64RUST_LIBQB_ROOT";

/// What a build reads: the C++ toolchain (`toolchain::find`), the QB64pe folder if there is one, the include root,
/// and this repo's copy of libqb (`libqb\`: the `Makefile`, `qbx.cpp`, libqb's sources and, once built, its
/// objects).
pub struct Roots {
    /// The toolchain found, with its platform: on Windows a folder with llvm-mingw's layout (`bin\c++.exe`,
    /// `bin\mingw32-make.exe`, …), on Linux the system's programs or a folder with `bin/g++` and `bin/make`.
    pub toolchain: crate::toolchain::Found,
    /// The QB64pe folder ([`find_root`]), which the extra link flags name files relative to, as the old compiler
    /// links in its own folder.
    pub qb64pe: Option<PathBuf>,
    /// The include root (spec `compiler/cli`), which takes the QB64pe folder's place when there is none (design D5
    /// of `m6-toolchain`).
    pub include: PathBuf,
    /// The copy of libqb `make` runs in, `libqb\`; its objects go into a folder of its `build` folder
    /// ([`ObjectsFolder`]).
    pub libqb: PathBuf,
    /// `--libqb-coverage`: libqb, the program and the link are built with [`LIBQB_COVERAGE_FLAGS`], libqb into a
    /// folder of objects of its own (OpenSpec change `libqb-coverage`, design D2; `libqb-build-folder`, design D4).
    /// Windows only.
    pub libqb_coverage: bool,
    /// The Emscripten SDK of a build for the wasm target; `None` for a desktop build (design D2 of `wasm-console`).
    pub emsdk: Option<crate::toolchain::Emsdk>,
}

impl Roots {
    /// The platform the build is for: the wasm target with an SDK, else the toolchain's.
    pub fn platform(&self) -> Platform {
        if self.emsdk.is_some() {
            Platform::Wasm
        } else {
            self.toolchain.platform
        }
    }
}

impl Roots {
    /// The old compiler's folder: the QB64pe folder, else the include root.
    pub fn old_compiler(&self) -> &Path {
        self.qb64pe.as_deref().unwrap_or(&self.include)
    }
}

/// Finds the copy of libqb ([`find_libqb_in`]) for this process: its option, its environment and its executable.
pub fn find_libqb(option: Option<&Path>) -> Result<PathBuf, String> {
    let env = std::env::var_os(LIBQB_ENV).map(PathBuf::from);
    let exe = std::env::current_exe().ok();
    let exe_dir = exe.as_deref().and_then(Path::parent);
    find_libqb_in(
        option,
        env.as_deref(),
        exe_dir,
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../libqb"),
    )
}

/// Finds the copy of libqb (spec `compiler/cli`, "Locating the reference runtime"; design D3 of
/// `m6-compiler-download`): `option` (`--libqb-root`), else `env` (`QB64RUST_LIBQB_ROOT`, empty counting as unset),
/// else `libqb` in `exe_dir` (the executable's folder, as a download unpacks it), else `repo` (the repository the
/// binary was built from). A folder given by the option or the variable is the only one looked in; the others count
/// only if they hold `internal\c\qbx.cpp` (design D3 of `libqb-copy`), and are passed over otherwise.
pub fn find_libqb_in(
    option: Option<&Path>,
    env: Option<&Path>,
    exe_dir: Option<&Path>,
    repo: &Path,
) -> Result<PathBuf, String> {
    let given = option.or(env.filter(|p| !p.as_os_str().is_empty()));
    let candidates: Vec<PathBuf> = match given {
        Some(p) => vec![p.to_path_buf()],
        None => exe_dir
            .map(|d| d.join("libqb"))
            .into_iter()
            .chain([repo.to_path_buf()])
            .collect(),
    };
    for c in &candidates {
        if c.join("internal/c/qbx.cpp").is_file() {
            return Ok(std::path::absolute(c).unwrap_or_else(|_| c.clone()));
        }
    }
    let looked: Vec<String> = candidates.iter().map(|c| c.display().to_string()).collect();
    Err(format!(
        "copy of libqb not found (looked in {}); give it with --libqb-root <dir> or the environment variable \
         {LIBQB_ENV}",
        looked.join(", ")
    ))
}

/// The default clone: `..\QB64pe` next to the repository this binary was built from.
pub fn default_clone() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../QB64pe")
}

/// Finds the QB64pe folder (spec `compiler/cli`, "Locating the reference runtime"; design D5 of `m6-toolchain`):
/// `--qb64pe-root`, else `QB64RUST_QB64PE_ROOT`, else the default clone. A folder given by the option or the
/// variable must hold `internal\c\qbx.cpp`; the default clone counts only if it does. `None` when nothing was given
/// and the default clone is missing, or when the variable is set and empty (the tests build so, as a machine without
/// the clone does).
pub fn find_root(option: Option<&Path>) -> Result<Option<PathBuf>, String> {
    let is_qb64pe = |c: &Path| c.join("internal/c/qbx.cpp").is_file();
    let absolute = |c: &Path| std::path::absolute(c).unwrap_or_else(|_| c.to_path_buf());
    let given = match option {
        Some(p) => Some(p.to_path_buf()),
        None => match std::env::var_os(ROOT_ENV) {
            Some(p) if p.is_empty() => return Ok(None),
            Some(p) => Some(PathBuf::from(p)),
            None => None,
        },
    };
    match given {
        Some(c) if is_qb64pe(&c) => Ok(Some(absolute(&c))),
        Some(c) => Err(format!(
            "{} is not a QB64pe folder (it has no internal\\c\\qbx.cpp); give one with --qb64pe-root <dir> or the \
             environment variable {ROOT_ENV}",
            c.display()
        )),
        None => {
            let c = default_clone();
            Ok(is_qb64pe(&c).then(|| absolute(&c)))
        }
    }
}

/// The reference clone, for the tests that compare with it or read its files: [`find_root`]'s folder.
pub fn clone_root() -> Option<PathBuf> {
    find_root(None).ok().flatten()
}

/// The build folder for an executable: `<exe folder>/<exe file name>.qb64rust`, with every byte of the file name
/// other than `A-Z a-z 0-9 . _ -` replaced by `_`. `make` splits paths at spaces and expands `$`, and the shell it
/// runs takes `'`; the compile suite has names such as `<test> - output.exe`, `dollar$sign`, `single'quote'test`.
pub fn build_dir(exe: &Path) -> PathBuf {
    let name: String = exe
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-') {
                c
            } else {
                '_'
            }
        })
        .collect();
    exe.with_file_name(format!("{name}.qb64rust"))
}

/// Whether `make`, `cmd`, `sh` and the compilers take every character of `path` as it is (design D2 of
/// `build-path-spaces`): a list of safe characters, since a list of the bad ones would miss what was not tried. `:`
/// and the backslash are safe only on Windows, in a drive and between folders: elsewhere `make` ends a target at a
/// `:`, and [`slash`] would change a backslash in a name.
pub fn make_takes(path: &Path) -> bool {
    path.to_string_lossy().chars().all(|c| {
        c.is_ascii_alphanumeric()
            || matches!(c, '.' | '_' | '-' | '~' | '+' | '@' | '/')
            || (cfg!(windows) && matches!(c, ':' | '\\'))
    })
}

/// The build folder inside the copy of libqb, for a program whose own folder `make` does not take
/// ([`make_takes`]): `<libqb>/build/programs/<key>`, the key 16 hex digits of a hash of the executable's absolute
/// path (design D1 of `build-path-spaces`).
pub fn program_dir(libqb: &Path, exe: &Path) -> PathBuf {
    let exe = std::path::absolute(exe).unwrap_or_else(|_| exe.to_path_buf());
    let mut h = Fnv128::new();
    h.write(exe.as_os_str().as_encoded_bytes());
    libqb
        .join(BUILD_FOLDER)
        .join(PROGRAMS_FOLDER)
        .join(format!("{:016x}", (h.0 >> 64) as u64))
}

/// The build folder a build of `exe` uses: [`build_dir`] where `make` takes its path, else [`program_dir`], which is
/// made and marked as used here, and the ones no build has used for [`UNUSED_FOLDER_DAYS`] days are removed.
pub fn take_build_dir(libqb: &Path, exe: &Path) -> Result<PathBuf, String> {
    let beside = build_dir(exe);
    if make_takes(&std::path::absolute(&beside).unwrap_or_else(|_| beside.clone())) {
        return Ok(beside);
    }
    let dir = program_dir(libqb, exe);
    std::fs::create_dir_all(&dir).map_err(|e| cannot_write_program(&dir, exe, &e))?;
    touch_folder(&dir);
    remove_unused_programs(&libqb.join(BUILD_FOLDER), std::time::SystemTime::now());
    Ok(dir)
}

/// The message when a program's build folder inside the copy of libqb cannot be written to.
pub fn cannot_write_program(dir: &Path, exe: &Path, e: &std::io::Error) -> String {
    format!(
        "cannot write into {}: {e}; {} is built there because the path of its own folder has a space or another \
         character that the build tools misread; unpack qb64rust where you can write, give a copy of libqb in such a \
         folder with --libqb-root <dir>, or move the program",
        dir.display(),
        exe.display()
    )
}

/// A path as `make` is given it (design D4 of `build-path-spaces`): relative to the copy of libqb, which `make -C`
/// makes the current folder, when it is inside the copy, else whole; with `/`.
fn make_path(libqb: &Path, path: &Path) -> String {
    slash(path.strip_prefix(libqb).unwrap_or(path))
}

/// Moves the finished file `from` to `to` by a copy (design D5 of `build-path-spaces`). A rename fails between two
/// drives, and on Windows it keeps the permissions of the folder the file comes from: a program built inside the
/// copy of libqb would have the copy's, not those of its own folder. A copy that fails removes what it wrote, so
/// that no half executable stays. A source that cannot be removed goes with the build folder.
fn move_file(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::copy(from, to).inspect_err(|_| {
        let _ = std::fs::remove_file(to);
    })?;
    let _ = std::fs::remove_file(from);
    Ok(())
}

/// Writes the fragments into `<build>/temp/`. Returns that folder.
pub fn write_fragments(build: &Path, fragments: &Fragments) -> std::io::Result<PathBuf> {
    let temp = build.join("temp");
    std::fs::create_dir_all(&temp)?;
    for (name, text) in &fragments.files {
        std::fs::write(temp.join(name), text)?;
    }
    Ok(temp)
}

/// The resources of the executable (design D5 of `m3-sound`, D4 of `m3-versioninfo`; `qb64pe.bas` 13551–13640):
/// for an icon a copy of the file as `<build>/temp/icon.ico`, and the files of [`version_files`]. With the make flag
/// `DEP_ICON_RC=y` the `Makefile` runs `windres` on `icon.rc` and links the result. A file that is no icon
/// fails there, as in the old compiler's build. The copy is of the bytes alone: `std::fs::copy` would make the copy
/// of a read-only icon read-only, and the next build into a kept folder could not replace it. `exe_name` is the
/// executable's file name (`game.exe`), which the manifest's file name follows. The resource files an earlier build
/// left in a kept folder are removed first, so the cache key ([`build_key`]) hashes this build's alone.
pub fn write_resources(
    build: &Path,
    icon: Option<&Path>,
    version: Option<&qb64rust_ir::VersionInfo>,
    exe_name: &str,
) -> Result<(), String> {
    if icon.is_none() && version.is_none() {
        return Ok(());
    }
    let temp = build.join("temp");
    let writing = |e: std::io::Error| format!("writing the resources into {}: {e}", temp.display());
    std::fs::create_dir_all(&temp).map_err(writing)?;
    for entry in std::fs::read_dir(&temp).map_err(writing)?.flatten() {
        if is_resource_file(&entry.file_name().to_string_lossy()) {
            std::fs::remove_file(entry.path()).map_err(writing)?;
        }
    }
    if let Some(icon) = icon {
        let bytes = std::fs::read(icon).map_err(|e| format!("copying {}: {e}", icon.display()))?;
        std::fs::write(temp.join("icon.ico"), bytes).map_err(|e| format!("copying {}: {e}", icon.display()))?;
    }
    for (name, bytes) in version_files(icon.is_some(), version, exe_name) {
        std::fs::write(temp.join(name), bytes).map_err(writing)?;
    }
    Ok(())
}

/// The resource script `icon.rc` and, with a version resource, the header and the manifest it includes, as the
/// old compiler writes them (`qb64pe.bas` 13561–13640; measured, `verification\v40_rc\`): with no version
/// resource the icon line alone, with a line end of its own (`windres` reads it as the old compiler's); with one
/// CRLF lines, the icon line first when there is an icon, every value's bytes as written. The manifest is named
/// `<exe_name>.manifest`.
pub fn version_files(icon: bool, version: Option<&qb64rust_ir::VersionInfo>, exe_name: &str) -> Vec<(String, Vec<u8>)> {
    let Some(v) = version else {
        return if icon {
            vec![("icon.rc".to_string(), b"0 ICON \"icon.ico\"\n".to_vec())]
        } else {
            Vec::new()
        };
    };
    fn lines(parts: &[&[u8]]) -> Vec<u8> {
        let mut out = Vec::new();
        for p in parts {
            out.extend_from_slice(p);
            out.extend_from_slice(b"\r\n");
        }
        out
    }
    let manifest_name = format!("{exe_name}.manifest");
    let mut rc: Vec<Vec<u8>> = Vec::new();
    if icon {
        rc.push(b"0 ICON \"icon.ico\"".to_vec());
    }
    rc.push(Vec::new());
    rc.push(b"#include \"manifest.h\"".to_vec());
    rc.push(Vec::new());
    rc.push(format!("CREATEPROCESS_MANIFEST_RESOURCE_ID RT_MANIFEST \"{manifest_name}\"").into_bytes());
    rc.push(Vec::new());
    rc.push(b"1 VERSIONINFO".to_vec());
    if !v.file_version.is_empty() {
        rc.push([b"FILEVERSION     ".as_slice(), &v.file_version].concat());
    }
    if !v.product_version.is_empty() {
        rc.push([b"PRODUCTVERSION  ".as_slice(), &v.product_version].concat());
    }
    for line in [
        "BEGIN",
        "    BLOCK \"StringFileInfo\"",
        "    BEGIN",
        "        BLOCK \"040904E4\"",
        "        BEGIN",
    ] {
        rc.push(line.as_bytes().to_vec());
    }
    for (key, value) in qb64rust_ir::VersionInfo::STRING_KEYS.iter().zip(&v.strings) {
        let head = format!("            VALUE \"{key}\",\"");
        rc.push([head.as_bytes(), value, b"\\0\""].concat());
    }
    for line in [
        "        END",
        "    END",
        "    BLOCK \"VarFileInfo\"",
        "    BEGIN",
        "            VALUE \"Translation\", 0x409, 0x04E4",
        "    END",
        "END",
    ] {
        rc.push(line.as_bytes().to_vec());
    }
    let rc: Vec<&[u8]> = rc.iter().map(Vec::as_slice).collect();

    let s = |i: usize| v.strings[i].as_slice();
    use qb64rust_ir::VersionInfo as V;
    let identity = [s(V::COMPANY_NAME), b".", s(V::PRODUCT_NAME), b".", s(V::PRODUCT_NAME)].concat();
    let name_line = [b"    name=\"".as_slice(), &identity, b"\""].concat();
    let description = [b"<description>".as_slice(), s(V::FILE_DESCRIPTION), b"</description>"].concat();
    let manifest: [&[u8]; 22] = [
        b"<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>",
        b"<assembly xmlns=\"urn:schemas-microsoft-com:asm.v1\" manifestVersion=\"1.0\">",
        b"<assemblyIdentity",
        b"    version=\"1.0.0.0\"",
        b"    processorArchitecture=\"*\"",
        &name_line,
        b"    type=\"win32\"",
        b"/>",
        &description,
        b"<dependency>",
        b"    <dependentAssembly>",
        b"        <assemblyIdentity",
        b"            type=\"win32\"",
        b"            name=\"Microsoft.Windows.Common-Controls\"",
        b"            version=\"6.0.0.0\"",
        b"            processorArchitecture=\"*\"",
        b"            publicKeyToken=\"6595b64144ccf1df\"",
        b"            language=\"*\"",
        b"        />",
        b"    </dependentAssembly>",
        b"</dependency>",
        b"</assembly>",
    ];
    let header: [&[u8]; 11] = [
        b"#ifndef RESOURCE_H",
        b"#define   RESOURCE_H",
        b"#ifdef    __cplusplus",
        b"extern \"C\" {",
        b"#endif",
        b"#ifdef    __cplusplus",
        b"}",
        b"#endif",
        b"#endif    /* RESOURCE_H */",
        b"#define CREATEPROCESS_MANIFEST_RESOURCE_ID 1 /*Defined manifest file*/",
        b"#define RT_MANIFEST                       24",
    ];
    vec![
        (manifest_name, lines(&manifest)),
        ("manifest.h".to_string(), lines(&header)),
        ("icon.rc".to_string(), lines(&rc)),
    ]
}

/// The files of [`write_resources`] in `<build>/temp` that the build reads: the icon, the resource script, the
/// header and the manifest (named after the executable).
fn is_resource_file(name: &str) -> bool {
    matches!(name, "icon.ico" | "icon.rc" | "manifest.h") || name.ends_with(".manifest")
}

/// The make flag that links the resource script of `$EXEICON` and `$VERSIONINFO`.
const ICON_RC_FLAG: &str = "DEP_ICON_RC=y";

/// The make flag that compiles and links `<build>/temp/embedded.cpp` ([`write_embedded`]).
const EMBED_FLAG: &str = "DEP_EMBED=y";

/// The file of [`write_embedded`] in `<build>/temp`.
const EMBEDDED_CPP: &str = "embedded.cpp";

/// The files `$EMBED` builds into the executable (design D3 and D4 of `m3-network-embed`; `qb64pe.bas`
/// 13650–13690, 28096–28180): `<build>/temp/embedded.cpp` holds each used file (`files`: its handle and its bytes)
/// as an array of its bytes, stored as they are, and `func__embedded`, which `qbx.cpp` declares: a new string of the
/// bytes of the file whose handle equals its argument, or an empty one, as the old compiler's function ends.
/// Without a used file the file an earlier build left in a kept folder is removed, and nothing is written.
pub fn write_embedded(build: &Path, files: &[(String, Vec<u8>)]) -> Result<(), String> {
    let temp = build.join("temp");
    let path = temp.join(EMBEDDED_CPP);
    let writing = |e: std::io::Error| format!("writing {}: {e}", path.display());
    if files.is_empty() {
        return match std::fs::remove_file(&path) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(writing(e)),
            _ => Ok(()),
        };
    }
    std::fs::create_dir_all(&temp).map_err(writing)?;
    std::fs::write(&path, embedded_cpp(files)).map_err(writing)
}

/// The text of `embedded.cpp` ([`write_embedded`]). A handle is letters and digits (`sema` checked it), so it names
/// a C++ array; two handles that differ in letter case are two arrays.
pub fn embedded_cpp(files: &[(String, Vec<u8>)]) -> String {
    use std::fmt::Write as _;
    let mut out = String::from("#include <stdint.h>\n#include <string.h>\n#include \"common.h\"\n\n");
    for (handle, bytes) in files.iter().filter(|(_, b)| !b.is_empty()) {
        writeln!(out, "static const uint8_t embed_{handle}[] = {{").unwrap();
        for line in bytes.chunks(16) {
            let hex: Vec<String> = line.iter().map(|b| format!("0x{b:02X}")).collect();
            writeln!(out, "    {},", hex.join(",")).unwrap();
        }
        out.push_str("};\n\n");
    }
    out.push_str("qbs *func__embedded(qbs *handle)\n{\n");
    for (handle, bytes) in files {
        let len = bytes.len();
        let copy = if len == 0 {
            String::new()
        } else {
            format!("memcpy(data->chr, embed_{handle}, {len}); ")
        };
        writeln!(
            out,
            "    if (qbs_equal(handle, qbs_new_txt(\"{handle}\"))) {{qbs *data = qbs_new({len}, 1); {copy}return data;}}"
        )
        .unwrap();
    }
    out.push_str("    return qbs_new_txt(\"\");\n}\n");
    out
}

fn slash(p: &Path) -> String {
    p.to_string_lossy().replace('\\', "/")
}

/// The make flags a program's settings ask for: the old compiler's, in its order (`qb64pe.bas` 13706–13721;
/// compared with its builds of four programs, design D3 of `m2-console-screenhide`). A program without a window
/// links the libqb without one; a console links with `-mconsole`; the icon part is a libqb variant of its own, as
/// is the audio part, and so are the image codec, FreeType and the screen image (compared with six builds, design
/// D2 of `m3-images-fonts-mouse`); `DEP_ICON_RC=y` links the resources of `$EXEICON` and `$VERSIONINFO`
/// ([`write_resources`]).
/// The `Makefile` names each variant's object by the flags, so the variants stand side by side.
pub fn make_flags(s: &qb64rust_ir::Settings) -> Vec<&'static str> {
    let mut flags = Vec::new();
    if s.runtime_parts.contains(&qb64rust_ir::RuntimePart::Gl) {
        flags.push("DEP_GL=y");
    }
    if s.runtime_parts.contains(&qb64rust_ir::RuntimePart::ImageCodec) {
        flags.push("DEP_IMAGE_CODEC=y");
    }
    if !s.window {
        flags.push("DEP_CONSOLE_ONLY=y");
    }
    if s.runtime_parts.contains(&qb64rust_ir::RuntimePart::Sockets) {
        flags.extend(["DEP_SOCKETS=y", "DEP_HTTP=y"]);
    }
    if s.runtime_parts.contains(&qb64rust_ir::RuntimePart::Printer) {
        flags.push("DEP_PRINTER=y");
    }
    if s.runtime_parts.contains(&qb64rust_ir::RuntimePart::Icon) {
        flags.push("DEP_ICON=y");
    }
    if s.runtime_parts.contains(&qb64rust_ir::RuntimePart::ScreenImage) {
        flags.push("DEP_SCREENIMAGE=y");
    }
    if s.runtime_parts.contains(&qb64rust_ir::RuntimePart::Font) {
        flags.push("DEP_FONT=y");
    }
    if s.runtime_parts.contains(&qb64rust_ir::RuntimePart::DeviceInput) {
        flags.push("DEP_DEVICEINPUT=y");
    }
    if s.runtime_parts.contains(&qb64rust_ir::RuntimePart::DataProcessing) {
        flags.push("DEP_ZLIB=y");
    }
    if s.runtime_parts.contains(&qb64rust_ir::RuntimePart::Embed) {
        flags.push(EMBED_FLAG);
    }
    if s.console {
        flags.push("DEP_CONSOLE=y");
    }
    if s.exe_icon || s.version_info.is_some() {
        flags.push(ICON_RC_FLAG);
    }
    if s.runtime_parts.contains(&qb64rust_ir::RuntimePart::Audio) {
        flags.push("DEP_AUDIO_MINIAUDIO=y");
    }
    // Ours, after the old compiler's: the parts it links into every program.
    for (part, flag) in OWN_PARTS {
        if s.runtime_parts.contains(&part) {
            flags.push(flag);
        }
    }
    flags
}

/// The parts of libqb that the old compiler links into every program and a build here links only into a program
/// that uses them, each with its make flag, in the order the flags are passed. `libqb\internal\c\libqb\build.mk`
/// links each part's object only with its flag, so that a change to it leaves the other programs' pass keys as they
/// were.
pub const OWN_PARTS: [(qb64rust_ir::RuntimePart, &str); 14] = {
    use qb64rust_ir::RuntimePart as P;
    [
        (P::PrintUsing, "DEP_PRINT_USING=y"),
        (P::CallAbsolute, "DEP_CALL_ABSOLUTE=y"),
        (P::Draw, "DEP_DRAW=y"),
        (P::GraphicsGetPut, "DEP_GRAPHICS_GET_PUT=y"),
        (P::PutImage, "DEP_PUTIMAGE=y"),
        (P::Colors, "DEP_COLORS=y"),
        (P::Graphics, "DEP_GRAPHICS=y"),
        (P::ArrayCopy, "DEP_ARRAY_COPY=y"),
        (P::NumberBytes, "DEP_MK_CV=y"),
        (P::HexOctBin, "DEP_HEX_OCT_BIN=y"),
        (P::ToStr, "DEP_TOSTR=y"),
        (P::Environ, "DEP_ENVIRON=y"),
        (P::Shell, "DEP_SHELL=y"),
        (P::Input, "DEP_INPUT=y"),
    ]
};

/// What the `-f:` settings and the program ask of a build.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Settings {
    /// The make flags of the program's settings ([`make_flags`]).
    pub flags: Vec<&'static str>,
    /// `OptimizeCppProgram`: adds `-O2` as `qb64pe` does (`-fwrapv` stays, so overflow still wraps).
    pub optimize: bool,
    /// `--debug`: the program's own objects with `-g` and never `-O2`, the executable unstripped (design D1 of
    /// `m5-debug-build-symbols`).
    pub debug: bool,
    /// `--sanitize address`: the program's own objects and the link with AddressSanitizer, with `-g` and unstripped
    /// so that a report names lines ([`sanitize_makefile`]). libqb's objects are not built again.
    pub sanitize: bool,
    /// `StripDebugSymbols=false`: the executable unstripped (`STRIP_SYMBOLS=n`), as `qb64pe` passes it, nothing more.
    pub keep_symbols: bool,
    /// `ExtraLinkerFlags`: added to the end of the link command (`CXXLIBS_EXTRA`), as `qb64pe` does. The test
    /// runner gives the screen-state file this way (`tools/screen`).
    pub extra_link: String,
    /// `GenerateLicenseFile`: the `Makefile` writes the licences of the parts it links, which go beside the
    /// executable as `<exe>.license.txt`, as `qb64pe` does (design D6 of `m3-asserts-debug-zlib`).
    pub license: bool,
    /// The library files the program's `DECLARE LIBRARY` blocks found (`library.rs`): on the link command after
    /// the extra link flags, as `qb64pe` adds them (`qb64pe.bas` 13726, 13741), and in the build's key.
    pub libraries: Vec<PathBuf>,
    /// Linux: the options of the libraries found (`-Wl,-rpath <folder>`), on the link command after every library
    /// file, as `qb64pe` adds them (`mylibopt$`, `qb64pe.bas` 13741), and in the build's key.
    pub link_options: Vec<String>,
    /// The headers they found: in the build's key (the fragments name them by path only). The files a header
    /// itself includes are not (design D4 of `m3-declare-library`).
    pub headers: Vec<PathBuf>,
    /// The program calls `_COMPILEDATE$` or `_COMPILETIME$`: its executable holds the time it was built, which is
    /// in no fragment, so the build neither reuses nor fills the cache ([`CACHE_ENV`]).
    pub uncached: bool,
    /// The program's fixes (spec `compiler/fixes`): in the build's key, also where no fragment differs (design D4 of
    /// `fixes-switch`).
    pub fixes: qb64rust_base::fixes::Fixes,
    /// The `[extensions]` default of the program's settings file (spec `compiler/extensions`, "Extensions and the
    /// build cache"). A file's own `$EXTENSIONS` lines are in its bytes, which the key already holds.
    pub extensions: qb64rust_base::extensions::Extensions,
    /// What the program's strings hold, from its `$STRINGS` line or its settings file (spec
    /// `language/unicode-strings`, "The string encoding in the editor and the build cache").
    pub strings: qb64rust_base::StringEncoding,
    /// A window program of the wasm target: the files its page ships ([`wasm_data`]), each with its path from the
    /// program's folder (OpenSpec change `wasm-window`, design D11). Written after the link, so not in the key.
    pub wasm_files: Vec<(String, PathBuf)>,
    /// A window program of the wasm target built without `-o`: its page is `index.html` of a web folder, with the
    /// headers file and the service worker beside it (OpenSpec change `wasm-publish`, design D1 and D2).
    pub web: bool,
}

/// The first line of a page's data file ([`wasm_data`]).
const WASM_DATA_MAGIC: &[u8] = b"QB64RUST-DATA 1\n";

/// The data file `<name>.data` of a window program's page (OpenSpec change `wasm-window`, design D11): the line
/// [`WASM_DATA_MAGIC`], a line of JSON listing each file's `path` (from the program's folder, `/` between folders),
/// `size` and `hash` (FNV-1a of 64 bits, as 16 hex digits), then the files' bytes one after the other in that
/// order. The page writes them into the program's folder; the hash tells it whether a file the program kept in the
/// browser's storage came from this same file.
pub fn wasm_data(files: &[(String, PathBuf)]) -> Result<Vec<u8>, String> {
    let mut list = Vec::new();
    let mut bytes = Vec::new();
    for (path, file) in files {
        let data = std::fs::read(file).map_err(|e| format!("reading {} for the page: {e}", file.display()))?;
        let hash = data.iter().fold(0xcbf2_9ce4_8422_2325_u64, |h, &b| {
            (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
        });
        list.push(serde_json::json!({ "path": path, "size": data.len(), "hash": format!("{hash:016x}") }));
        bytes.extend_from_slice(&data);
    }
    let mut out = WASM_DATA_MAGIC.to_vec();
    out.extend_from_slice(serde_json::Value::Array(list).to_string().as_bytes());
    out.push(b'\n');
    out.extend_from_slice(&bytes);
    Ok(out)
}

/// The link command's extra part: the extra link flags, then each library file, in quotes if its path has a space.
fn libs_extra(folder: &Path, settings: &Settings) -> String {
    let mut parts = vec![extra_link_args(folder, &settings.extra_link)];
    for lib in &settings.libraries {
        let p = slash(lib);
        parts.push(if p.contains(' ') { format!("\"{p}\"") } else { p });
    }
    parts.extend(settings.link_options.iter().cloned());
    parts.retain(|p| !p.is_empty());
    parts.join(" ")
}

/// The licence file of an executable: `<exe>.license.txt`, the name the `Makefile` gives it.
pub fn license_path(exe: &Path) -> PathBuf {
    let mut name = exe.as_os_str().to_owned();
    name.push(".license.txt");
    PathBuf::from(name)
}

/// The debug symbol file of an executable: `<exe>.debug.json` (spec `compiler/debug-info`).
pub fn debug_path(exe: &Path) -> PathBuf {
    let mut name = exe.as_os_str().to_owned();
    name.push(".debug.json");
    PathBuf::from(name)
}

/// Builds the executable. The executable is linked inside the build folder ([`take_build_dir`]) and then moved to
/// `exe`. On failure the build folder is kept and the make output is returned.
pub fn build(roots: &Roots, build: &Path, exe: &Path, quiet: bool, settings: &Settings) -> Result<(), BuildError> {
    // A wasm build writes two files, and an entry of the cache is one: it neither reuses nor fills the cache. Nor
    // does a debug build on macOS, whose debug information is a `.dSYM` folder beside the executable.
    let macos = roots.platform() == Platform::MacOs;
    let cache = std::env::var_os(CACHE_ENV)
        .filter(|_| !settings.uncached && roots.emsdk.is_none() && !(macos && settings.debug))
        .map(PathBuf::from);
    // An earlier debug build's `.dSYM` would describe another executable, so every build on macOS removes it.
    let dsym = dsym_path(exe);
    if macos {
        let _ = std::fs::remove_dir_all(&dsym);
    }
    if settings.debug && settings.optimize && !quiet {
        println!("--debug: OptimizeCppProgram is left out, the program is built without optimisation");
    }
    // A build that writes a licence file first removes the one at the output path, so it is never an earlier
    // build's; a build that writes none leaves it, as `qb64pe` does (measured 2026-10-16).
    let license = license_path(exe);
    if settings.license {
        let _ = std::fs::remove_file(&license);
    }
    if let Some(dir) = &cache {
        let hit = dir.join(format!("{}.exe", build_key(roots, build, settings)));
        // With a licence file, an entry without its file is a miss.
        let hit_license = license_path(&hit);
        if hit.is_file()
            && (!settings.license || hit_license.is_file())
            && std::fs::copy(&hit, exe).is_ok()
            && (!settings.license || std::fs::copy(&hit_license, &license).is_ok())
        {
            touch(&hit);
            if !quiet {
                println!("building {} (the same build is in {CACHE_ENV})", exe.display());
            }
            return Ok(());
        }
    }
    build_with_make(roots, build, exe, quiet, settings)?;
    // On macOS the linker leaves the DWARF in the object files and writes only a map of them into the executable;
    // `dsymutil` gathers it beside the executable, where `lldb` finds it once the build folder is gone (design D5 of
    // `m8-macos`).
    if macos && settings.debug {
        let tool = roots.toolchain.tool(Tool::Dsymutil);
        let out = Command::new(&tool)
            .arg(exe)
            .arg("-o")
            .arg(&dsym)
            .output()
            .map_err(|e| format!("running {}: {e}", tool.display()))?;
        if !out.status.success() {
            #[expect(
                clippy::disallowed_methods,
                reason = "the C++ toolchain's messages, shown as they are"
            )]
            let stderr = String::from_utf8_lossy(&out.stderr);
            return Err(BuildError::Other(format!(
                "{} could not gather the debug information of {}: {stderr}",
                tool.display(),
                exe.display()
            )));
        }
    }
    if let Some(dir) = &cache {
        // Keyed again after the build: `make` may have built missing libqb objects. Written under a name of its own
        // and renamed, so a parallel run never copies half a file; a failure only loses the cache entry.
        let key = build_key(roots, build, settings);
        let entry = dir.join(format!("{key}.exe"));
        // The licence file first, so an entry with the setting is whole once its executable is there.
        let mut kept = std::fs::create_dir_all(dir).is_ok();
        if kept && settings.license {
            let part = dir.join(format!("{key}.{}.license.part", std::process::id()));
            kept = std::fs::copy(&license, &part).is_ok() && std::fs::rename(&part, license_path(&entry)).is_ok();
            let _ = std::fs::remove_file(&part);
        }
        let part = dir.join(format!("{key}.{}.part", std::process::id()));
        if kept && std::fs::copy(exe, &part).is_ok() && std::fs::rename(&part, &entry).is_err() {
            let _ = std::fs::remove_file(&part);
        }
    }
    Ok(())
}

/// Where `lldb` looks for an executable's debug information on macOS: `<exe>.dSYM` beside it (`hello.dSYM`).
pub fn dsym_path(exe: &Path) -> PathBuf {
    let mut name = exe.as_os_str().to_owned();
    name.push(".dSYM");
    PathBuf::from(name)
}

/// Sets a cache entry's modification time to now, so that it shows when the entry was last used: the test runner
/// removes the entries used longest ago when the folder grows past its limit (`--build-cache-limit`,
/// `tools\legacy_tests`). A failure (another run copying the entry) only makes the entry look older.
fn touch(entry: &Path) {
    if let Ok(f) = std::fs::File::options().write(true).open(entry) {
        let _ = f.set_modified(std::time::SystemTime::now());
    }
}

/// The environment variable naming a folder of built executables to reuse (tier 2 runs, `tools\legacy_tests`): a
/// build whose inputs ([`build_key`]) equal an earlier one's copies that executable instead of running `make`.
/// Unset (the default, and in CI) every build runs `make`. Nothing here removes an entry: the test runner keeps the
/// folder under a limit.
pub const CACHE_ENV: &str = "QB64RUST_BUILD_CACHE";

/// The key of a build: a 128-bit FNV-1a hash of everything `make` reads that can change between builds — the
/// fragments in `<build>/temp`, the copy's `qbx.cpp` and `Makefile`, the settings (with the contents of each word
/// of the extra link flags that names a file of the clone, and of each library file and header), and the size and
/// modification time of every file under the copy's `internal/c` that no build writes (libqb's sources and headers,
/// [`written_by_builds`]) and of the clone's toolchain executables. A changed source or header of the copy gives a
/// new key; a libqb object rebuilt from them does not (`studies\archive\34` §2.2): an object is made from the sources
/// and the make flags, both in the key. Nothing a `qb64pe.exe` compile writes in the clone is read (design D4 of
/// `libqb-copy`: it never builds the copy's objects, so its compiler settings are not in the key either). The
/// toolchain's executables are those of its `bin` ([`toolchain_stamps`]).
fn build_key(roots: &Roots, build: &Path, settings: &Settings) -> String {
    let mut h = program_inputs(roots, build, settings);
    // A coverage build reads the same sources as an ordinary one, so without this the two would share a key (design
    // D2 of `libqb-coverage`). Ordinary keys are as they were.
    if roots.libqb_coverage {
        h.write(b"libqb coverage\0");
    }
    h.file(&roots.libqb.join("internal/c/qbx.cpp"), "qbx.cpp");
    h.file(&roots.libqb.join("Makefile"), "Makefile");
    let c = roots.libqb.join("internal/c");
    let mut stamps = Vec::new();
    stamp_tree(&c, &c, &mut stamps);
    stamps.extend(toolchain_stamps(&roots.toolchain));
    stamps.sort();
    for s in &stamps {
        h.write(s.as_bytes());
        h.write(b"\0");
    }
    format!("{:032x}", h.0)
}

/// The program's half of [`build_key`]: what `make` reads that the program decides (the fragments, the settings,
/// the resource, embedded and library files), without libqb and the toolchain. The test runner keys its pass cache
/// on it, with the libqb half [`libqb_inputs_key`] and the toolchain's stamp (`--print-build-inputs`, design D1 of
/// `testing-reset`, D6 of `own-libqb`).
pub fn program_inputs_key(roots: &Roots, build: &Path, settings: &Settings) -> String {
    format!("{:032x}", program_inputs(roots, build, settings).0)
}

/// The goal `make` runs for [`libqb_inputs_key`]: it builds the libqb objects and archives a build with these
/// flags links, as the build would, then prints their names and the makefiles read, and writes the libqb headers
/// that the program's `qbx.cpp` includes to `<build>/qbx.d` (the compiler's `-MM`). The objects' own `.d` files are
/// left out of the makefiles: `make` reads them only once the objects are built, so the key would differ between the
/// first build and the next.
fn libqb_inputs_makefile(libqb: &Path, deps: &Path) -> String {
    format!(
        "# Written by qb64rust: what a build with these flags takes from libqb (design D6 of own-libqb).\n\
         qb64rust-libqb-inputs: $(QBLIB) $(EXE_LIBS)\n\
         \t$(info qb64rust-libqb-objects: $(QBLIB) $(EXE_LIBS))\n\
         \t$(info qb64rust-libqb-makefiles: $(filter-out %.d,$(MAKEFILE_LIST)))\n\
         \t$(CXX) $(CXXFLAGS) \"-I{}/internal/c\" -MM $(QB_QBX_SRC) -MF \"{}\"\n",
        slash(libqb),
        make_path(libqb, deps)
    )
}

/// The libqb half of a program's pass key (design D6 of `own-libqb`): the bytes of the libqb objects and archives
/// its link takes for its make flags, of `qbx.cpp` and the libqb headers it includes for them, and of the
/// makefiles. The objects are built first when missing, under the objects' lock, as the program's build would.
/// A comment or a move in libqb that leaves every object the same leaves the key the same; the toolchain is in the
/// objects, and the test runner adds its stamp too.
pub fn libqb_inputs_key(roots: &Roots, build: &Path, settings: &Settings) -> Result<String, BuildError> {
    let c = build.join("c");
    std::fs::create_dir_all(&c).map_err(|e| e.to_string())?;
    std::fs::copy(roots.libqb.join("internal/c/qbx.cpp"), c.join("qbx.cpp"))
        .map_err(|e| format!("copying qbx.cpp: {e}"))?;
    let platform = roots.platform();
    let linked = build.join("program").with_extension(platform.exe_extension());
    let folder = objects_folder(roots);
    let mut cmd = make_command(roots, build, &linked, settings, &folder);
    let memo_key = libqb_memo_key(roots, build, &cmd, &folder.stamp);
    if let Some(key) = libqb_memo_get(&roots.libqb, &memo_key) {
        return Ok(key);
    }
    let key = libqb_inputs_key_made(roots, build, &mut cmd, &folder)?;
    libqb_memo_put(&roots.libqb, &memo_key, &key);
    Ok(key)
}

/// The file in the copy's [`BUILD_FOLDER`] that remembers [`libqb_inputs_key`]'s last keys: one line
/// `<memo key> <libqb key>` each, newest last, at most [`LIBQB_MEMO_LINES`].
pub const LIBQB_MEMO: &str = "inputs.memo";
const LIBQB_MEMO_LINES: usize = 64;

/// What [`libqb_inputs_key`] remembers its key by: the size and time of every file of the copy (as the old build key
/// stamped them, [`sources`]), how its objects are built ([`objects_stamp`]), and the `make` arguments that are not
/// one program's own files, and the files the program's generated C++ includes from elsewhere
/// ([`foreign_includes`]), since the headers `-MM` lists follow them. While none changes, the objects, makefiles and
/// headers are those of the last time, so the key is too; any change computes it again from the objects.
fn libqb_memo_key(roots: &Roots, build: &Path, cmd: &Command, objects: &str) -> String {
    let mut h = Fnv128::new();
    h.write(b"qb64rust libqb memo 2\0");
    h.write(objects.as_bytes());
    for name in foreign_includes(&build.join("temp")) {
        h.write(b"include\0");
        h.write(name.as_bytes());
        h.write(b"\0");
    }
    for arg in cmd.get_args() {
        let arg = arg.to_string_lossy();
        if !["EXE=", "QB_QBX_SRC=", "PATH_INTERNAL_TEMP=", "CXXLIBS_EXTRA="]
            .iter()
            .any(|p| arg.starts_with(p))
        {
            h.write(arg.as_bytes());
            h.write(b"\0");
        }
    }
    let mut stamps = Vec::new();
    source_stamps(&roots.libqb, &roots.libqb, &mut stamps);
    stamps.sort();
    for s in &stamps {
        h.write(s.as_bytes());
        h.write(b"\0");
    }
    format!("{:032x}", h.0)
}

/// The names in the `#include "..."` lines of the generated files in `temp` (`*.txt`) that name no file of `temp`
/// itself (an absolute name never does), sorted and once each: a libqb header such as `qb64rust-utf8.h`, or a `DECLARE LIBRARY` header. Which of
/// them a program includes differs from program to program with the same make flags.
fn foreign_includes(temp: &Path) -> Vec<String> {
    let mut names = Vec::new();
    let Ok(d) = std::fs::read_dir(temp) else {
        return names;
    };
    for e in d.flatten() {
        let p = e.path();
        if p.extension().is_none_or(|x| x != "txt") {
            continue;
        }
        let Ok(bytes) = std::fs::read(&p) else {
            continue;
        };
        for line in bytes.split(|&b| b == b'\n') {
            let Some(rest) = line.trim_ascii_start().strip_prefix(b"#include \"") else {
                continue;
            };
            let Some(end) = rest.iter().position(|&b| b == b'"') else {
                continue;
            };
            #[expect(
                clippy::disallowed_methods,
                reason = "a file name in the generated C++, compared as text"
            )]
            let name = String::from_utf8_lossy(&rest[..end]).into_owned();
            // An absolute name (a `DECLARE LIBRARY` header) is never one of `temp`'s files, even when it exists.
            if !(Path::new(&name).is_relative() && temp.join(&name).is_file()) {
                names.push(name);
            }
        }
    }
    names.sort();
    names.dedup();
    names
}

/// `<path> <size> <modified>` of each file [`sources`] lists, from the directory listing's own metadata, which on
/// Windows needs no call per file.
fn source_stamps(base: &Path, dir: &Path, out: &mut Vec<String>) {
    let Ok(d) = std::fs::read_dir(dir) else {
        return;
    };
    let c = base.join("internal").join("c");
    for e in d.flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        let Ok(m) = e.metadata() else {
            continue;
        };
        if m.is_dir() {
            if !(dir == base && name == BUILD_FOLDER) {
                source_stamps(base, &e.path(), out);
            }
        } else if !(dir == base && (name == OBJECTS_LOCK || name == OBJECTS_STAMP || name.starts_with(LIBQB_MEMO)))
            && !written_by_builds(dir == c, &name)
        {
            let modified = m
                .modified()
                .ok()
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map_or(0, |d| d.as_nanos());
            let p = e.path();
            let rel = p.strip_prefix(base).unwrap_or(&p).to_string_lossy().replace('\\', "/");
            out.push(format!("{rel} {} {modified}", m.len()));
        }
    }
}

/// The key remembered under `memo_key`, if any.
fn libqb_memo_get(libqb: &Path, memo_key: &str) -> Option<String> {
    #[expect(
        clippy::disallowed_methods,
        reason = "the memo is ASCII the driver writes; another file is a miss"
    )]
    let text = std::fs::read_to_string(libqb.join(BUILD_FOLDER).join(LIBQB_MEMO)).ok()?;
    text.lines()
        .rev()
        .find_map(|l| l.strip_prefix(memo_key)?.strip_prefix(' '))
        .map(str::to_string)
}

/// Remembers `key` under `memo_key`, written under a name of its own and renamed so that a reader never sees half a
/// file. A failure (another build renaming at the same time) only loses the entry.
fn libqb_memo_put(libqb: &Path, memo_key: &str, key: &str) {
    let path = libqb.join(BUILD_FOLDER).join(LIBQB_MEMO);
    #[expect(
        clippy::disallowed_methods,
        reason = "the memo is ASCII the driver writes; another file starts it again"
    )]
    let old = std::fs::read_to_string(&path).unwrap_or_default();
    let mut lines: Vec<&str> = old.lines().filter(|l| !l.starts_with(memo_key)).collect();
    let new = format!("{memo_key} {key}");
    lines.push(&new);
    let start = lines.len().saturating_sub(LIBQB_MEMO_LINES);
    let part = libqb
        .join(BUILD_FOLDER)
        .join(format!("{LIBQB_MEMO}.{}.tmp", std::process::id()));
    if std::fs::write(&part, lines[start..].join("\n") + "\n").is_ok() && std::fs::rename(&part, &path).is_err() {
        let _ = std::fs::remove_file(&part);
    }
}

/// [`libqb_inputs_key`] computed from the objects: built first when missing, under the objects' lock.
fn libqb_inputs_key_made(
    roots: &Roots,
    build: &Path,
    cmd: &mut Command,
    folder: &ObjectsFolder,
) -> Result<String, BuildError> {
    let _objects = lock_objects(cmd, build, &roots.libqb, folder)?;
    let deps = build.join("qbx.d");
    let _ = std::fs::remove_file(&deps);
    let mk = build.join("libqb-inputs.mk");
    std::fs::write(&mk, libqb_inputs_makefile(&roots.libqb, &deps))
        .map_err(|e| format!("writing {}: {e}", mk.display()))?;
    cmd.args(["-f", "Makefile", "-f"])
        .arg(make_path(&roots.libqb, &mk))
        .arg("qb64rust-libqb-inputs");
    let out = cmd
        .output()
        .map_err(|e| format!("running {}: {e}", cmd.get_program().to_string_lossy()))?;
    #[expect(clippy::disallowed_methods, reason = "make's own output, names of files")]
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    if !out.status.success() || !deps.is_file() {
        #[expect(
            clippy::disallowed_methods,
            reason = "the C++ toolchain's messages, shown as they are"
        )]
        let stderr = String::from_utf8_lossy(&out.stderr);
        return Err(BuildError::Toolchain {
            status: out.status.code(),
            folder: build.to_path_buf(),
            output: format!("{stdout}{stderr}"),
        });
    }
    let listed = |prefix: &str| -> Vec<String> {
        stdout
            .lines()
            .find_map(|l| l.strip_prefix(prefix))
            .map(|rest| rest.split_whitespace().map(str::to_string).collect())
            .unwrap_or_default()
    };
    #[expect(
        clippy::disallowed_methods,
        reason = "the compiler's list of file names, read as text"
    )]
    let deps_text = std::fs::read_to_string(&deps).map_err(|e| format!("reading {}: {e}", deps.display()))?;
    let mut h = Fnv128::new();
    h.write(b"qb64rust libqb inputs 1\0");
    // libqb's `qbx.cpp`: the `-MM` list names the build folder's copy of it, which `libqb_file` leaves out.
    h.file(&roots.libqb.join("internal/c/qbx.cpp"), "internal/c/qbx.cpp");
    for (what, names) in [
        ("objects", listed("qb64rust-libqb-objects:")),
        ("makefiles", listed("qb64rust-libqb-makefiles:")),
        ("headers", dependency_list(&deps_text)),
    ] {
        h.write(what.as_bytes());
        h.write(b"\0");
        let mut files: Vec<(String, PathBuf)> = names
            .iter()
            .filter_map(|n| libqb_file(&roots.libqb, &folder.path, n))
            .collect();
        files.sort();
        files.dedup();
        for (name, path) in &files {
            h.file(path, name);
        }
    }
    Ok(format!("{:032x}", h.0))
}

/// The files of a `-MM` dependency list (`target: a b \` and more lines), without the target. A space in a name is
/// written `\ `.
fn dependency_list(text: &str) -> Vec<String> {
    let joined = text.replace("\\\r\n", " ").replace("\\\n", " ").replace("\\ ", "\u{1}");
    joined
        .split_whitespace()
        .filter(|w| !w.ends_with(':'))
        .map(|w| w.replace('\u{1}', " "))
        .collect()
}

/// A name `make` or the compiler gave, as the libqb file it names: its path relative to `libqb` with `/`, and its
/// full path; `None` for a file outside `libqb`, one that is not there, or one of the program's own, in its build
/// folder ([`build_dir`], or [`program_dir`] inside `libqb`).
/// An object or archive of the folder of objects `objects` is named `objects/<its path in the folder>`, so that the
/// name does not depend on the folder's key (design D5 of `libqb-build-folder`).
fn libqb_file(libqb: &Path, objects: &Path, name: &str) -> Option<(String, PathBuf)> {
    let path = if Path::new(name).is_absolute() {
        PathBuf::from(name)
    } else {
        libqb.join(name)
    };
    let full = path.canonicalize().ok()?;
    if let Some(rel) = objects
        .canonicalize()
        .ok()
        .and_then(|o| full.strip_prefix(o).ok().map(slash))
    {
        return Some((format!("objects/{rel}"), full));
    }
    let root = libqb.canonicalize().ok()?;
    let rel = full.strip_prefix(&root).ok()?;
    if rel.starts_with(Path::new(BUILD_FOLDER).join(PROGRAMS_FOLDER)) {
        return None;
    }
    Some((slash(rel), full))
}

fn program_inputs(roots: &Roots, build: &Path, settings: &Settings) -> Fnv128 {
    let mut h = Fnv128::new();
    // The version stands for `build_with_make`'s fixed arguments: change it when they change.
    // 8: the deterministic build (`program_makefile`). 9: libqb's objects in a folder of their own (OpenSpec change
    // `libqb-build-folder`). 10: the copy's `internal/c` quoted, for a path with a space (`program_makefile`).
    // 11: the build folder's paths relative to the copy when it is inside it (OpenSpec change `build-path-spaces`).
    h.write(b"qb64rust build cache 11\0");
    // A Linux build's key has its platform as a line, so a cache shared by both never gives one the other's
    // executable (design D2 of `m7-linux`); a Windows key is as before.
    if roots.platform() != Platform::Windows {
        h.write(roots.platform().name().as_bytes());
        h.write(b"\0");
    }
    h.write(&settings.fixes.bits().to_le_bytes());
    // Only when some is on, so that the key of a program with none is as before.
    if settings.extensions != qb64rust_base::extensions::Extensions::OFF {
        h.write(b"extensions\0");
        h.write(&settings.extensions.bits().to_le_bytes());
    }
    // Only for UTF-8 strings, so that the key of a code page 437 program is as before.
    if settings.strings == qb64rust_base::StringEncoding::Utf8 {
        h.write(b"strings utf-8\0");
    }
    // The program's make flags are in no fragment: `console=1` is the same text with and without a window.
    for flag in &settings.flags {
        h.write(flag.as_bytes());
        h.write(b"\0");
    }
    h.write(b"\0");
    h.write(&[u8::from(settings.optimize)]);
    h.write(&[u8::from(settings.debug)]);
    h.write(&[u8::from(settings.keep_symbols)]);
    // Only when on, so that every other build's key is as it was.
    if settings.sanitize {
        h.write(b"sanitize address\0");
    }
    h.write(&[u8::from(settings.license)]);
    h.write(settings.extra_link.as_bytes());
    h.write(b"\0");
    for word in settings.extra_link.split_whitespace() {
        // A relative name is the old compiler's folder's file, as it links there ([`extra_link_args`]).
        let p = roots.old_compiler().join(word);
        if p.is_file() {
            h.file(&p, word);
        }
    }
    // The libraries and headers of `DECLARE LIBRARY`, by path and contents (nothing for a program without them, so
    // its key is unchanged).
    for p in settings.libraries.iter().chain(&settings.headers) {
        h.write(b"library\0");
        h.file(p, &p.to_string_lossy());
    }
    for option in &settings.link_options {
        h.write(b"link option\0");
        h.write(option.as_bytes());
    }
    let mut fragments: Vec<PathBuf> = std::fs::read_dir(build.join("temp"))
        .map(|d| d.flatten().map(|e| e.path()).collect())
        .unwrap_or_default();
    fragments.retain(|p| p.extension().is_some_and(|e| e == "txt"));
    fragments.sort();
    for p in &fragments {
        h.file(
            p,
            &p.file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default(),
        );
    }
    // The resource files of the executable, for a program that has them ([`write_resources`], which removes those
    // an earlier build left first). Only then does `make` read them: a kept build folder of a program without them
    // may hold an earlier build's. A value of the version resource is in `icon.rc` or the manifest, so a changed
    // one changes the key.
    if settings.flags.contains(&ICON_RC_FLAG) {
        let mut names: Vec<String> = std::fs::read_dir(build.join("temp"))
            .map(|d| {
                d.flatten()
                    .map(|e| e.file_name().to_string_lossy().into_owned())
                    .filter(|n| is_resource_file(n))
                    .collect()
            })
            .unwrap_or_default();
        names.sort();
        for name in &names {
            let p = build.join("temp").join(name);
            if p.is_file() {
                h.file(&p, name);
            }
        }
    }
    // The embedded files ([`write_embedded`]), which `make` reads only with the flag; a changed file changes it.
    if settings.flags.contains(&EMBED_FLAG) {
        let p = build.join("temp").join(EMBEDDED_CPP);
        if p.is_file() {
            h.file(&p, EMBEDDED_CPP);
        }
    }
    h
}

/// The stamps of the files under `dir`, without the toolchain (`c_compiler`, stamped by its executables), the
/// `temp` folders (`qb64pe.exe`'s scratch space) and the files a build writes ([`written_by_builds`]).
fn stamp_tree(base: &Path, dir: &Path, out: &mut Vec<String>) {
    let Ok(d) = std::fs::read_dir(dir) else {
        return;
    };
    for e in d.flatten() {
        let p = e.path();
        let name = e.file_name();
        if p.is_dir() {
            if name != "c_compiler" && name != "temp" {
                stamp_tree(base, &p, out);
            }
        } else if !written_by_builds(dir == base, &name.to_string_lossy()) {
            stamp(base, &p, out);
        }
    }
}

/// True for a file of an `internal/c` outside `c_compiler` and `temp` that a build of either compiler writes: the
/// libqb objects and archives (`.o`, `.a`), make's `.tmp` files, and in `internal/c` itself the `qbx<N>.cpp` and
/// `qbx*.o` of the program `qb64pe.exe` builds (only in the clone, never in the copy). `top`: the file is in
/// `internal/c` itself. The same files as `written_by_builds` of `tools\legacy_tests\run_legacy_tests.py`, which
/// stamps the clone for its copies of `qb64pe`.
fn written_by_builds(top: bool, name: &str) -> bool {
    if name.ends_with(".o") || name.ends_with(".a") || name.ends_with(".tmp") {
        return true;
    }
    top && name.starts_with("qbx") && name != "qbx.cpp"
}

/// `<path relative to base> <size> <modified, ns since 1970>` of a file.
fn stamp(base: &Path, p: &Path, out: &mut Vec<String>) {
    let Ok(m) = std::fs::metadata(p) else {
        return;
    };
    let modified = m
        .modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_nanos());
    let rel = p.strip_prefix(base).unwrap_or(p).to_string_lossy().replace('\\', "/");
    out.push(format!("{rel} {} {modified}", m.len()));
}

/// FNV-1a with 128 bits (deterministic across Rust versions, unlike `DefaultHasher`).
struct Fnv128(u128);

impl Fnv128 {
    const OFFSET: u128 = 0x6c62_272e_07bb_0142_62b8_2175_6295_c58d;
    const PRIME: u128 = 0x0000_0000_0100_0000_0000_0000_0000_013b;

    fn new() -> Self {
        Fnv128(Self::OFFSET)
    }

    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 ^= u128::from(b);
            self.0 = self.0.wrapping_mul(Self::PRIME);
        }
    }

    /// A file's name, length and contents (a missing file as "missing").
    fn file(&mut self, p: &Path, name: &str) {
        self.write(name.as_bytes());
        self.write(b"\0");
        match std::fs::read(p) {
            Ok(bytes) => {
                self.write(&(bytes.len() as u64).to_le_bytes());
                self.write(&bytes);
            }
            Err(_) => self.write(b"missing"),
        }
    }
}

/// Names a lock file for the libqb objects of the copy of libqb, which every build of a program writes when one it
/// links is missing or older than its source, and reads otherwise. Set by the test runner and the CLI tests
/// (`tools\legacy_tests\clone_lock.py`), so that their builds can run side by side; without it the copy's own
/// [`OBJECTS_LOCK`] is taken.
pub const OBJECTS_LOCK_ENV: &str = "QB64RUST_OBJECTS_LOCK";

/// The lock file in a folder of objects ([`ObjectsFolder`]), taken when [`OBJECTS_LOCK_ENV`] is not set, so that two
/// builds started at once (a downloaded compiler run by a build script) do not build its objects together.
pub const OBJECTS_LOCK: &str = "objects.lock";

/// Opens the lock file at `path` for [`std::fs::File::lock`] or [`std::fs::File::lock_shared`]: created when
/// missing, its contents never touched.
pub(crate) fn open_lock_file(path: &Path) -> std::io::Result<std::fs::File> {
    std::fs::File::options()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)
}

/// The goal of the makefile [`lock_objects`] adds: everything `exe` takes from the copy (`QBLIB` and `EXE_LIBS`,
/// the `Makefile`'s own names) and nothing of the program's own (`qbx.o`, the icon's object, the executable).
const OBJECTS_MAKEFILE: &str = "# Written by qb64rust: what a build with these flags takes from the copy of libqb.\n\
                                qb64rust-objects: $(QBLIB) $(EXE_LIBS) $(QBX_PCH_GCH)\n";

/// The make flags (`Settings::flags`, by their names) that make the `Makefile` add a macro to the flags of `qbx.cpp`,
/// and so may change what the headers of `qb64rust-qbx.h` say. Each set of them gets a precompiled header of its own
/// ([`qbx_pch_key`]). `pch_flags_are_the_ones_that_add_macros` checks the `Makefile` and every `build.mk` for others.
const QBX_PCH_FLAGS: [&str; 12] = [
    "DEP_AUDIO_MINIAUDIO",
    "DEP_CONSOLE_ONLY",
    "DEP_DEVICEINPUT",
    "DEP_GL",
    "DEP_HTTP",
    "DEP_ICON",
    "DEP_ICON_RC",
    "DEP_IMAGE_CODEC",
    "DEP_PRINTER",
    "DEP_SCREENIMAGE",
    "DEP_SHELL",
    "DEP_SOCKETS",
];

/// Changed when the way the precompiled header is made changes, so that every build makes it again.
const QBX_PCH_VERSION: &str = "qbx-pch 1";

/// The header a precompiled header is made from, in its own folder ([`qbx_pch_header`]): the `Makefile` makes
/// `<it>.gch` beside it, and compiles `qbx.cpp` with `-include <it>`.
const QBX_PCH_HEADER: &str = "qbx-pch.h";

/// What [`QBX_PCH_HEADER`] holds.
const QBX_PCH_TEXT: &str = "// Written by qb64rust: the header its precompiled header is made from.\n\
                            #include \"qb64rust-qbx.h\"\n";

/// 16 hex digits that name a precompiled header of `qbx.cpp`'s headers (OpenSpec change `qbx-precompiled-header`):
/// a hash of [`QBX_PCH_VERSION`], the program's makefile (`mk`, which holds `-O2` or `-g` and the other flags of
/// `qbx.cpp`), and the flags among `flags` that add a macro ([`QBX_PCH_FLAGS`]), in order of name. The folder of
/// objects it goes in already stands for the toolchain and libqb's own flags ([`objects_folder`]).
fn qbx_pch_key(mk: &str, flags: &[&str]) -> String {
    let mut chosen: Vec<&str> = flags
        .iter()
        .copied()
        .filter(|f| QBX_PCH_FLAGS.contains(&f.split('=').next().unwrap_or(f)))
        .collect();
    chosen.sort_unstable();
    let mut h = Fnv128::new();
    h.write(QBX_PCH_VERSION.as_bytes());
    h.write(b"\0");
    h.write(mk.as_bytes());
    for f in chosen {
        h.write(b"\0");
        h.write(f.as_bytes());
    }
    format!("{:016x}", (h.0 >> 64) as u64)
}

/// The [`QBX_PCH_HEADER`] of a build whose makefile is `mk`: `<OBJ_C>/qbx-pch/<key>/qbx-pch.h` ([`qbx_pch_key`]).
fn qbx_pch_header(folder: &ObjectsFolder, mk: &str, flags: &[&str]) -> PathBuf {
    folder
        .obj_c()
        .join("qbx-pch")
        .join(qbx_pch_key(mk, flags))
        .join(QBX_PCH_HEADER)
}

/// Writes `header` ([`QBX_PCH_TEXT`]) unless it is there, through a file beside it, so that a build at the same time
/// never reads half of it. Called holding the objects' lock: a missing header makes `make -q` say the objects are
/// out of date, so the lock is then held alone ([`lock_objects`]).
fn write_qbx_pch_header(libqb: &Path, header: &Path) -> Result<(), String> {
    if header.is_file() {
        return Ok(());
    }
    let dir = header.parent().expect("the header is in a folder");
    std::fs::create_dir_all(dir).map_err(|e| cannot_write(libqb, &e))?;
    let part = header.with_extension("h.part");
    std::fs::write(&part, QBX_PCH_TEXT).map_err(|e| cannot_write(libqb, &e))?;
    std::fs::rename(&part, header).map_err(|e| cannot_write(libqb, &e))
}

/// The file in a folder of objects ([`ObjectsFolder`]) that says how they were built ([`objects_stamp`]). Its time
/// says when a build last used the folder ([`remove_unused_folders`]). Before OpenSpec change `libqb-build-folder` it
/// stood at the top of the copy.
pub const OBJECTS_STAMP: &str = "objects.stamp";

/// The git-ignored folder of a copy of libqb that holds everything its builds write: a folder of objects for each way
/// of building them ([`ObjectsFolder`]), the memo of pass keys ([`LIBQB_MEMO`]) and [`PROGRAMS_FOLDER`]. Nothing a build writes goes under
/// the copy's `internal` folder (design D1 of `libqb-build-folder`).
pub const BUILD_FOLDER: &str = "build";

/// The folder of [`BUILD_FOLDER`] that holds the build folders of programs whose own folder `make` does not take
/// ([`program_dir`]). It has no lock and no stamp.
const PROGRAMS_FOLDER: &str = "programs";

/// How long a folder of objects no build has used is kept (design D3 of `libqb-build-folder`), and a program's
/// build folder in [`PROGRAMS_FOLDER`].
const UNUSED_FOLDER_DAYS: u64 = 30;

/// A folder of libqb objects and archives, `<copy>/build/<key>/` (design D1 of `libqb-build-folder`): its layout
/// mirrors the copy's `internal/c`, and `<key>` is the platform's name, `-coverage` for a coverage build, and 16 hex
/// digits of a hash of [`objects_stamp`], so that another toolchain or other flags of the driver build into another
/// folder and leave this one as it is.
pub struct ObjectsFolder {
    /// The folder.
    pub path: PathBuf,
    /// How its objects are built ([`objects_stamp`]), written into it as [`OBJECTS_STAMP`].
    pub stamp: String,
}

impl ObjectsFolder {
    /// The folder `make` writes the objects of the copy's `internal/c` into (the `Makefile`'s `OBJ_C`).
    fn obj_c(&self) -> PathBuf {
        self.path.join("internal").join("c")
    }
}

/// The folder of objects of a build ([`ObjectsFolder`]).
pub fn objects_folder(roots: &Roots) -> ObjectsFolder {
    let stamp = objects_stamp_of(roots);
    let mut h = Fnv128::new();
    h.write(stamp.as_bytes());
    let kind = if roots.libqb_coverage { "-coverage" } else { "" };
    let name = format!(
        "{}{kind}-{:016x}",
        roots.platform().name().to_lowercase(),
        (h.0 >> 64) as u64
    );
    ObjectsFolder {
        path: roots.libqb.join(BUILD_FOLDER).join(name),
        stamp,
    }
}

/// The stamps of the toolchain's executables: the files of its `bin`, by their names relative to the toolchain; of a
/// system toolchain, whose folder is `/usr/bin` and too big to stamp whole, the programs a build runs, by their own
/// paths (design D2 of `m7-linux`).
fn toolchain_stamps(toolchain: &Found) -> Vec<String> {
    let mut stamps = Vec::new();
    if toolchain.source == Source::System {
        for tool in Tool::BUILD {
            let p = toolchain.tool(tool);
            stamp(Path::new(""), &p, &mut stamps);
        }
    } else if let Ok(d) = std::fs::read_dir(toolchain.folder.join("bin")) {
        for e in d.flatten() {
            stamp(&toolchain.folder, &e.path(), &mut stamps);
        }
    }
    stamps.sort();
    stamps
}

/// The flags of every C and C++ object on macOS (design D7 of `m8-macos`): no fused multiply-add.
pub const MACOS_FP_FLAGS: &str = "-ffp-contract=off";

/// The flags of every C and C++ object on Windows (design D6 of `own-libqb`): no time stamp in the object's COFF
/// header, which llvm-mingw's clang otherwise fills with the time of the compile. The same code then gives the same
/// bytes, so the pass cache can key on libqb's objects. The stamp serves only the incremental mode of Microsoft's
/// `link.exe`, which no build uses; the linked executable keeps its own time stamp.
pub const WINDOWS_REPRO_FLAGS: &str = "-mno-incremental-linker-compatible";

/// What the copy's libqb objects are built with: no flags of the driver (design D1 of `libqb-object-flags`, as
/// `qb64pe.exe` builds them without `-f:` settings), but [`MACOS_FP_FLAGS`] on macOS and [`WINDOWS_REPRO_FLAGS`] on
/// Windows, with [`LIBQB_COVERAGE_FLAGS`] after them for a coverage build (`coverage`), and the toolchain, by the
/// size and time of each of its executables. Change the first line when what libqb's objects are built with changes.
/// Its number is 3 since each function and variable is in a section of its own (`-ffunction-sections` and
/// `-fdata-sections` in the `Makefile`), which lets the linker leave out what a program does not reach.
fn objects_stamp(toolchain: &Found, coverage: bool) -> String {
    let mut text = match toolchain.platform {
        Platform::MacOs => format!("qb64rust libqb objects 3: {MACOS_FP_FLAGS}"),
        Platform::Windows => format!("qb64rust libqb objects 3: {WINDOWS_REPRO_FLAGS}"),
        _ => String::from("qb64rust libqb objects 3: no extra flags"),
    };
    if coverage {
        text.push_str(&format!(" {LIBQB_COVERAGE_FLAGS}"));
    }
    text.push('\n');
    for s in &toolchain_stamps(toolchain) {
        text.push_str(s);
        text.push('\n');
    }
    text
}

/// [`objects_stamp`] of the build, or of a wasm build.
fn objects_stamp_of(roots: &Roots) -> String {
    match roots.platform() {
        Platform::Wasm => wasm_objects_stamp(),
        Platform::Windows | Platform::Linux | Platform::MacOs => objects_stamp(&roots.toolchain, roots.libqb_coverage),
    }
}

/// The linked `.js` of a wasm build with the folder cut from each file its include comments name, or `None` when
/// no comment names a folder. Emscripten names each `--pre-js` file, as it was given, in the comments
/// `// include: <file>` and `// end include: <file>` (`getIncludeFile` in the SDK's `src/jsifier.mjs`). The folder
/// is not always this build's: the SDK keeps generated script in its cache (`compile_javascript_cached` in its
/// `tools/emscripten.py`), so the comment may name the folder of the build that filled the cache.
pub fn bare_include_names(js: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(js.len());
    let mut changed = false;
    for line in js.split_inclusive(|&b| b == b'\n') {
        let prefix = [&b"// include: "[..], &b"// end include: "[..]]
            .into_iter()
            .find(|p| line.starts_with(p));
        let folder_end = prefix.and_then(|p| {
            line[p.len()..]
                .iter()
                .rposition(|&b| b == b'/' || b == b'\\')
                .map(|i| p.len() + i)
        });
        match (prefix, folder_end) {
            (Some(p), Some(end)) => {
                out.extend_from_slice(p);
                out.extend_from_slice(&line[end + 1..]);
                changed = true;
            }
            _ => out.extend_from_slice(line),
        }
    }
    changed.then_some(out)
}

/// The `--pre-js` file of a wasm build (design D4 of `wasm-console`; measured, its "Measured"): the program's current
/// folder is the folder of its `.js` file, and the `.wasm` file is the one beside the `.js` with its name, so the two
/// may be moved and renamed together. Only Node's main thread changes the folder: Node refuses `process.chdir` in a
/// worker, and the folder is the process's. In a browser the `.js` file is the page's script, or a thread's worker
/// script, which is the same file (OpenSpec change `wasm-window`).
const WASM_PRE_JS: &str = "// Written by qb64rust for the wasm target.\n\
if (typeof process === 'object' && require('worker_threads').isMainThread) {\n\
    process.chdir(__dirname);\n\
}\n\
var qb64rustScript = typeof __filename === 'string' ? __filename\n\
    : typeof document === 'object' && document.currentScript ? document.currentScript.src : self.location.href;\n\
Module['locateFile'] = (path, prefix) =>\n\
    path.endsWith('.wasm') ? qb64rustScript.replace(/\\.js$/, '.wasm') : prefix + path;\n";

/// The page of a window program on the wasm target (OpenSpec change `wasm-window`): a canvas the program draws in,
/// with the id `canvas` that libqb's full screen names, and a status line while the page loads. A `Module` set
/// before the page's own script, as the browser test launcher sets one, is kept: the page only adds what it lacks.
/// The canvas's CSS limits scale it down to a smaller browser window, keeping its shape, since a canvas sized by
/// its own width and height keeps its ratio under `max-width` and `max-height`. The mouse stays right: Emscripten
/// scales a position by the canvas's width over its width on the page (`Browser.calculateMouseCoords`).
const WASM_PAGE: &str = r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title}</title>
<style>
html, body { margin: 0; height: 100%; background: #000; }
body { display: flex; align-items: center; justify-content: center; }
canvas { display: block; outline: none; max-width: 100vw; max-height: 100vh; }
#qb64rust-status { position: fixed; left: 0; right: 0; bottom: 0; padding: 4px; color: #ccc; font: 14px sans-serif; text-align: center; }
</style>
</head>
<body>
<canvas id="canvas" tabindex="0" oncontextmenu="event.preventDefault()"></canvas>
<div id="qb64rust-status">Loading...</div>
<script>
var Module = window.Module || {};
Module.canvas = Module.canvas || document.getElementById("canvas");
Module.print = Module.print || ((text) => console.log(text));
Module.printErr = Module.printErr || ((text) => console.error(text));
Module.setStatus = Module.setStatus || ((text) => {
    const status = document.getElementById("qb64rust-status");
    status.textContent = text;
    status.style.display = text ? "" : "none";
});
Module.monitorRunDependencies = Module.monitorRunDependencies || ((left) => Module.setStatus(left ? "Loading..." : ""));
Module.canvas.addEventListener("click", () => Module.canvas.focus());
window.addEventListener("load", () => Module.canvas.focus());

// A browser starts sound only after the player acts on the page. miniaudio resumes its audio at a click or a touch.
// A key press counts too, so a game played with keys alone gets its sound at its first key. miniaudio's own
// listeners stay, and each key tries again while the audio waits: Escape does not count as acting on the page.
document.addEventListener("keydown", () => {
    const audio = window.miniaudio;
    if (!audio || !audio.devices) return;
    for (const device of audio.devices) {
        if (device && device.webaudio && device.webaudio.state === "suspended" && device.state === audio.device_state.started) {
            device.webaudio.resume().catch(() => {});
        }
    }
}, true);

// Keys a browser may act on as well as the program (find, caret browsing, help, scrolling) go to the program only.
// A key that types a character is left alone, since the program reads it from the key press that blocking would
// stop. So are F5, F11 and F12, and a key with Ctrl, Alt or Meta, which the player needs for the browser.
const qb64rustProgramKeys = new Set(["F1", "F2", "F3", "F4", "F6", "F7", "F8", "F9", "F10", "ArrowUp", "ArrowDown",
    "ArrowLeft", "ArrowRight", "PageUp", "PageDown", "Home", "End"]);
window.addEventListener("keydown", (event) => {
    if (qb64rustProgramKeys.has(event.key) && !event.ctrlKey && !event.altKey && !event.metaKey) event.preventDefault();
});

// The program's folder, before the program starts: what it kept in the browser's storage (IndexedDB) on an
// earlier visit, then the files the page ships ({data}). A file it kept stays, unless the page now ships another
// version of it than when it was kept. What it writes is saved every second and when the page is hidden. A test
// sets Module.qb64rustKeep to false: nothing is kept.
Module.preRun = [() => {
    const FS = Module.FS;
    const folder = "/" + {folder};
    const keep = Module.qb64rustKeep !== false && typeof indexedDB === "object";
    FS.mkdirTree(folder);
    if (keep) FS.mount(Module.IDBFS, {}, folder);
    FS.chdir(folder);
    Module.addRunDependency("qb64rust-files");
    const restored = keep ? new Promise((done) => FS.syncfs(true, () => done())) : Promise.resolve();
    restored
        .then(() => fetch({data}).then((r) => (r.ok ? r.arrayBuffer() : null)).catch(() => null))
        .then((buffer) => buffer && qb64rustUnpack(new Uint8Array(buffer), keep))
        .finally(() => {
            if (keep) qb64rustSave();
            Module.removeRunDependency("qb64rust-files");
        });
}].concat(Module.preRun || []);

// The page's data file: a first line, a line of JSON (path, size, hash of each file), then the files' bytes.
function qb64rustUnpack(bytes, keep) {
    const FS = Module.FS;
    const magic = "QB64RUST-DATA 1\n";
    if (new TextDecoder().decode(bytes.subarray(0, magic.length)) !== magic) return;
    const end = bytes.indexOf(10, magic.length);
    const list = JSON.parse(new TextDecoder().decode(bytes.subarray(magic.length, end)));
    // A web folder's page is the same page at its folder's address and at index.html.
    const key = "qb64rust-files:" + location.pathname.replace(/index\.html$/, "");
    let shipped = {};
    try {
        shipped = JSON.parse(localStorage.getItem(key) || "{}");
    } catch (e) {}
    const now = {};
    let at = end + 1;
    for (const file of list) {
        const data = bytes.subarray(at, at + file.size);
        at += file.size;
        now[file.path] = file.hash;
        if (keep && shipped[file.path] === file.hash && FS.analyzePath(file.path).exists) continue;
        const slash = file.path.lastIndexOf("/");
        if (slash > 0) FS.mkdirTree(file.path.slice(0, slash));
        FS.writeFile(file.path, data);
    }
    try {
        localStorage.setItem(key, JSON.stringify(now));
    } catch (e) {}
}

// Saves the program's folder to the browser's storage, one save at a time.
function qb64rustSave() {
    let busy = false;
    let again = false;
    const save = () => {
        if (busy) {
            again = true;
            return;
        }
        busy = true;
        Module.FS.syncfs(false, () => {
            busy = false;
            if (again) {
                again = false;
                save();
            }
        });
    };
    setInterval(save, 1000);
    document.addEventListener("visibilitychange", () => document.visibilityState === "hidden" && save());
    window.addEventListener("pagehide", save);
    const exited = Module.onExit;
    Module.onExit = (code) => {
        save();
        if (exited) exited(code);
    };
    save();
}
</script>
{start}
</body>
</html>
"#;

/// How a page built with `-o` starts its program: at once, since what runs it sends the two headers of threads.
const WASM_START: &str = r#"<script src="{script}"></script>"#;

/// How the page of a web folder starts its program (OpenSpec change `wasm-publish`, design D2). A page that is
/// cross-origin isolated loads the program. Any other page registers [`WASM_WORKER`], which adds the two headers,
/// and reloads once; the flag in `sessionStorage` stops a second reload. A page that still cannot start says why
/// in place of "Loading...".
const WASM_START_WEB: &str = r#"<script>
(() => {
    const flag = "qb64rust-isolating";
    const stop = (text) => {
        sessionStorage.removeItem(flag);
        document.getElementById("qb64rust-status").textContent = text;
    };
    const needs = "This game cannot start here. Its web server must send the headers " +
        "Cross-Origin-Opener-Policy: same-origin and Cross-Origin-Embedder-Policy: require-corp.";
    if (window.crossOriginIsolated) {
        sessionStorage.removeItem(flag);
        const program = document.createElement("script");
        program.src = {script_js};
        document.body.appendChild(program);
    } else if (location.protocol === "file:") {
        stop("Open this game through a web server, not as a file. On your own machine: qb64rust serve");
    } else if (!("serviceWorker" in navigator) || !window.isSecureContext || sessionStorage.getItem(flag)) {
        stop(needs);
    } else {
        navigator.serviceWorker
            .register("qb64rust-sw.js")
            .then(() => navigator.serviceWorker.ready)
            .then(() => {
                sessionStorage.setItem(flag, "1");
                location.reload();
            })
            .catch(() => stop(needs));
    }
})();
</script>"#;

/// The name of [`WASM_WORKER`] in a web folder.
pub const WASM_WORKER_NAME: &str = "qb64rust-sw.js";

/// The service worker of a web folder (OpenSpec change `wasm-publish`, design D2), for a host that cannot send the
/// two headers of threads, such as GitHub Pages: it answers each request of its folder with the network's response
/// and the headers added. Written here; the method is that of `coi-serviceworker`, none of whose code is copied.
pub const WASM_WORKER: &str = r#"// Written by qb64rust. A web host that cannot send the two headers a threaded
// page needs gets them from this service worker: the page registers it and reloads once.
self.addEventListener("install", () => self.skipWaiting());
self.addEventListener("activate", (event) => event.waitUntil(self.clients.claim()));
self.addEventListener("fetch", (event) => {
    const request = event.request;
    // A request the browser may answer only from its cache cannot be fetched again here.
    if (request.cache === "only-if-cached" && request.mode !== "same-origin") return;
    event.respondWith(
        fetch(request).then((response) => {
            // An opaque response has no headers to change.
            if (response.status === 0) return response;
            const headers = new Headers(response.headers);
            headers.set("Cross-Origin-Opener-Policy", "same-origin");
            headers.set("Cross-Origin-Embedder-Policy", "require-corp");
            headers.set("Cross-Origin-Resource-Policy", "cross-origin");
            return new Response(response.body, {
                status: response.status,
                statusText: response.statusText,
                headers,
            });
        })
    );
});
"#;

/// The name of [`WASM_HEADERS`] in a web folder.
pub const WASM_HEADERS_NAME: &str = "_headers";

/// The headers file of a web folder (OpenSpec change `wasm-publish`, design D2): Netlify and Cloudflare Pages read
/// it and send the two headers of threads for every path.
pub const WASM_HEADERS: &str =
    "/*\n  Cross-Origin-Opener-Policy: same-origin\n  Cross-Origin-Embedder-Policy: require-corp\n";

/// The name of the page in a web folder.
pub const WASM_INDEX: &str = "index.html";

/// The web folder of a build without `-o` whose script would be `script` (`<output>/<name>.js`): `web` beside it
/// (OpenSpec change `wasm-publish`, design D1).
pub fn web_folder(script: &Path) -> PathBuf {
    script.parent().map_or_else(|| PathBuf::from("web"), |d| d.join("web"))
}

/// [`WASM_PAGE`] for the program whose script is `script` (`<name>.js`), with its name as the title. The program's
/// folder in the page is `/<name>`, with each character other than a letter, a digit, `-` and `_` as `_`; its data
/// file is `<name>.data` (design D11 of `wasm-window`). With `web` it is the page of a web folder
/// ([`WASM_START_WEB`]).
pub fn wasm_page(script: &str, web: bool) -> String {
    let escape = |s: &str| {
        s.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
    };
    // A string of the page's script: JSON's quoting, and no `<` that could end the script.
    let js = |s: &str| serde_json::Value::from(s).to_string().replace('<', "\\u003c");
    let name = script.strip_suffix(".js").unwrap_or(script);
    let folder: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    WASM_PAGE
        .replace("{start}", if web { WASM_START_WEB } else { WASM_START })
        .replace("{title}", &escape(name))
        .replace("{script}", &escape(script))
        .replace("{script_js}", &js(script))
        .replace("{folder}", &js(&folder))
        .replace("{data}", &js(&format!("{name}.data")))
}

/// What a wasm build's libqb objects are built with: the Emscripten release, which [`crate::toolchain::find_emsdk`]
/// holds to one (design D3 of `wasm-console`), and WebAssembly's exceptions and `setjmp` (`libqb\Makefile`).
fn wasm_objects_stamp() -> String {
    format!(
        "qb64rust libqb objects 4 for wasm: Emscripten {}, C++ exceptions, wasm setjmp\n",
        crate::toolchain::EMSDK_RELEASE
    )
}

/// Whether the folder's objects were built as its stamp says. A folder whose stamp differs (two stamps with one
/// hash) is emptied and built again by [`refresh_objects`].
fn objects_current(folder: &ObjectsFolder) -> bool {
    std::fs::read(folder.path.join(OBJECTS_STAMP)).is_ok_and(|s| s == folder.stamp.as_bytes())
}

/// The message when the copy cannot be written to (a download unpacked under `Program Files`; design D3 of
/// `m6-compiler-download`).
fn cannot_write(libqb: &Path, e: &std::io::Error) -> String {
    format!(
        "cannot write into the copy of libqb at {} (libqb's objects are built there): {e}; unpack qb64rust where \
         you can write, or give a copy in such a folder with --libqb-root <dir>",
        libqb.display()
    )
}

/// Makes `folder` ready for its first build (design D1, D3 and D6 of `libqb-build-folder`): unless its stamp says
/// so already, empties it but for its lock, removes what an earlier version of the compiler wrote among the copy's
/// sources ([`remove_legacy_objects`]), writes the stamp, and removes the folders no build has used for
/// [`UNUSED_FOLDER_DAYS`] days. Called holding the objects' lock alone, when there is one.
fn refresh_objects(libqb: &Path, folder: &ObjectsFolder) -> Result<(), String> {
    if objects_current(folder) {
        return Ok(());
    }
    std::fs::create_dir_all(&folder.path).map_err(|e| cannot_write(libqb, &e))?;
    empty_but_lock(&folder.path)?;
    remove_legacy_objects(libqb)?;
    std::fs::write(folder.path.join(OBJECTS_STAMP), &folder.stamp).map_err(|e| cannot_write(libqb, &e))?;
    remove_unused_folders(&libqb.join(BUILD_FOLDER), &folder.path, std::time::SystemTime::now());
    Ok(())
}

/// Removes everything in `dir` but its [`OBJECTS_LOCK`], which the caller may hold.
fn empty_but_lock(dir: &Path) -> Result<(), String> {
    let Ok(d) = std::fs::read_dir(dir) else {
        return Ok(());
    };
    for e in d.flatten() {
        let p = e.path();
        let gone = if e.file_name() == OBJECTS_LOCK {
            Ok(())
        } else if p.is_dir() {
            std::fs::remove_dir_all(&p)
        } else {
            std::fs::remove_file(&p)
        };
        gone.map_err(|e| format!("removing {}: {e}", p.display()))?;
    }
    Ok(())
}

/// Removes what a build wrote in the copy before OpenSpec change `libqb-build-folder` (its design D6): the objects,
/// archives and `.tmp` files under `internal/c` ([`written_by_builds`]), and the stamp and memo at the copy's top.
/// The old lock at the top goes when no one holds it.
fn remove_legacy_objects(libqb: &Path) -> Result<(), String> {
    let c = libqb.join("internal/c");
    remove_built(&c, &c)?;
    let Ok(d) = std::fs::read_dir(libqb) else {
        return Ok(());
    };
    for e in d.flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        if name == OBJECTS_STAMP || name.starts_with(LIBQB_MEMO) {
            remove_if_there(&e.path())?;
        } else if name == OBJECTS_LOCK {
            let _ = std::fs::remove_file(e.path());
        }
    }
    Ok(())
}

/// Removes the file `p`; one already gone counts as removed. Two builds that each make a new folder of objects
/// remove the leftovers of an earlier version at the same time, each under its own folder's lock, so one may find a
/// file the other has just removed.
fn remove_if_there(p: &Path) -> Result<(), String> {
    match std::fs::remove_file(p) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(format!("removing {}: {e}", p.display())),
        _ => Ok(()),
    }
}

/// Removes each folder of `build` but `keep` whose stamp no build has touched for [`UNUSED_FOLDER_DAYS`] days at
/// `now` and whose lock no build holds (design D3 of `libqb-build-folder`). Best effort: a folder that cannot be
/// removed stays for the next time. The programs' folders go by their own rule ([`remove_unused_programs`]).
fn remove_unused_folders(build: &Path, keep: &Path, now: std::time::SystemTime) {
    let Ok(d) = std::fs::read_dir(build) else {
        return;
    };
    remove_unused_programs(build, now);
    for e in d.flatten() {
        let p = e.path();
        if p == keep || !p.is_dir() || e.file_name() == PROGRAMS_FOLDER {
            continue;
        }
        let used = std::fs::metadata(p.join(OBJECTS_STAMP)).or_else(|_| std::fs::metadata(&p));
        if !long_unused(used, now) {
            continue;
        }
        let Ok(lock) = open_lock_file(&p.join(OBJECTS_LOCK)) else {
            continue;
        };
        if lock.try_lock().is_err() {
            continue;
        }
        // The lock file is open here, which Windows does not let a removal of it pass: the rest first.
        let emptied = empty_but_lock(&p);
        drop(lock);
        if emptied.is_ok() {
            let _ = std::fs::remove_dir_all(&p);
        }
    }
}

/// Removes each program's build folder in `<build>/programs` ([`program_dir`]) that no build has used for
/// [`UNUSED_FOLDER_DAYS`] days at `now`, by the folder's own time ([`touch_folder`]; design D7 of
/// `build-path-spaces`). Best effort.
fn remove_unused_programs(build: &Path, now: std::time::SystemTime) {
    let Ok(d) = std::fs::read_dir(build.join(PROGRAMS_FOLDER)) else {
        return;
    };
    for e in d.flatten() {
        let p = e.path();
        if p.is_dir() && long_unused(std::fs::metadata(&p), now) {
            let _ = std::fs::remove_dir_all(&p);
        }
    }
}

/// Whether the file or folder of `metadata` was last changed more than [`UNUSED_FOLDER_DAYS`] days before `now`.
fn long_unused(metadata: std::io::Result<std::fs::Metadata>, now: std::time::SystemTime) -> bool {
    let limit = std::time::Duration::from_secs(UNUSED_FOLDER_DAYS * 24 * 3600);
    metadata
        .and_then(|m| m.modified())
        .is_ok_and(|t| now.duration_since(t).is_ok_and(|age| age > limit))
}

/// Opens a folder so that its time can be set, which Windows allows only with these two values.
fn open_folder(dir: &Path) -> std::io::Result<std::fs::File> {
    let mut options = std::fs::File::options();
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt as _;
        const FILE_WRITE_ATTRIBUTES: u32 = 0x100;
        const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;
        options
            .access_mode(FILE_WRITE_ATTRIBUTES)
            .custom_flags(FILE_FLAG_BACKUP_SEMANTICS);
    }
    #[cfg(not(windows))]
    options.read(true);
    options.open(dir)
}

/// Sets the folder's time to now, so that it counts as used ([`remove_unused_programs`]). Best effort.
fn touch_folder(dir: &Path) {
    if let Ok(f) = open_folder(dir) {
        let _ = f.set_modified(std::time::SystemTime::now());
    }
}

/// Touches the folder's stamp, so that its time says a build used it ([`remove_unused_folders`]). Best effort.
fn touch_stamp(folder: &ObjectsFolder) {
    if let Ok(f) = std::fs::File::options()
        .write(true)
        .open(folder.path.join(OBJECTS_STAMP))
    {
        let _ = f.set_modified(std::time::SystemTime::now());
    }
}

/// Creates the folders of `folder` that mirror the copy's `internal/c` (design D2 of `libqb-build-folder`): `make`
/// writes an object into the folder that mirrors its source's and does not create it.
fn create_object_folders(libqb: &Path, folder: &ObjectsFolder) -> Result<(), String> {
    fn walk(from: &Path, to: &Path) -> std::io::Result<()> {
        std::fs::create_dir_all(to)?;
        for e in std::fs::read_dir(from)?.flatten() {
            let name = e.file_name();
            if e.file_type().is_ok_and(|t| t.is_dir()) && name != "c_compiler" && name != "temp" {
                walk(&e.path(), &to.join(&name))?;
            }
        }
        Ok(())
    }
    walk(&libqb.join("internal/c"), &folder.obj_c()).map_err(|e| cannot_write(libqb, &e))
}

/// `-p` (spec `compiler/cli`): removes the copy's [`BUILD_FOLDER`], with every folder of objects in it, and what an
/// earlier version of the compiler wrote among its sources ([`remove_legacy_objects`]), so that the next build
/// makes them again, as `qb64pe -p` runs libqb's `make clean`. Holds [`OBJECTS_LOCK_ENV`] alone meanwhile when it is
/// set, and each folder's own lock alone while it removes that folder, so a build at the same time never links
/// half of them. The stamp goes first: a purge cut short leaves a folder that the next build empties and rebuilds.
/// A QB64pe folder (one with `source/qb64pe.bas`, such as the reference clone) is refused: it is not a copy, and
/// the clone is read-only.
pub fn purge_objects(libqb: &Path) -> Result<(), String> {
    if libqb.join("source/qb64pe.bas").is_file() {
        return Err(format!(
            "{} is a QB64pe folder, not a copy of libqb: -p purges only a copy; give it with --libqb-root <dir>",
            libqb.display()
        ));
    }
    let lock_err = |path: &Path, e: std::io::Error| format!("locking the libqb objects ({}): {e}", path.display());
    let _all = match std::env::var_os(OBJECTS_LOCK_ENV) {
        Some(path) => {
            let path = PathBuf::from(path);
            let lock = open_lock_file(&path).map_err(|e| lock_err(&path, e))?;
            lock.lock().map_err(|e| lock_err(&path, e))?;
            Some(lock)
        }
        None => None,
    };
    let build = libqb.join(BUILD_FOLDER);
    if let Ok(d) = std::fs::read_dir(&build) {
        for e in d.flatten() {
            let p = e.path();
            if !p.is_dir() {
                std::fs::remove_file(&p).map_err(|e| format!("removing {}: {e}", p.display()))?;
                continue;
            }
            if e.file_name() == PROGRAMS_FOLDER {
                std::fs::remove_dir_all(&p).map_err(|e| format!("removing {}: {e}", p.display()))?;
                continue;
            }
            let path = p.join(OBJECTS_LOCK);
            let lock = open_lock_file(&path).map_err(|e| lock_err(&path, e))?;
            lock.lock().map_err(|e| lock_err(&path, e))?;
            let stamp = p.join(OBJECTS_STAMP);
            match std::fs::remove_file(&stamp) {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                    return Err(format!("removing {}: {e}", stamp.display()));
                }
                _ => {}
            }
            empty_but_lock(&p)?;
            drop(lock);
            std::fs::remove_dir_all(&p).map_err(|e| format!("removing {}: {e}", p.display()))?;
        }
        std::fs::remove_dir(&build).map_err(|e| format!("removing {}: {e}", build.display()))?;
    }
    remove_legacy_objects(libqb)
}

/// Removes the files under `dir` that builds write ([`written_by_builds`]), outside `c_compiler` and `temp`.
fn remove_built(base: &Path, dir: &Path) -> Result<(), String> {
    let Ok(d) = std::fs::read_dir(dir) else {
        return Ok(());
    };
    for e in d.flatten() {
        let p = e.path();
        let name = e.file_name();
        if p.is_dir() {
            if name != "c_compiler" && name != "temp" {
                remove_built(base, &p)?;
            }
        } else if written_by_builds(dir == base, &name.to_string_lossy()) {
            remove_if_there(&p)?;
        }
    }
    Ok(())
}

/// The flags of every object and of the link of a `--libqb-coverage` build: clang's source-based coverage, which
/// writes the counts of each region of code that ran when the program exits (design D1 of `libqb-coverage`).
pub const LIBQB_COVERAGE_FLAGS: &str = "-fprofile-instr-generate -fcoverage-mapping";

/// The makefile read after the copy's `Makefile` that gives the driver's flags to the program's own objects only
/// (design D1 of `libqb-object-flags`): `-fwrapv` (LONG and `_INTEGER64` overflow wraps, `DIVERGENCES-QB64PE.md` D-001,
/// D-002), `-O2` for `OptimizeCppProgram`, `-g` instead for a debug build (design D1 of `m5-debug-build-symbols`),
/// and the copy's `internal/c` for the headers `qbx.cpp` and `embedded.cpp` include from the build folder. `private`
/// keeps the variable from the prerequisites `make` builds for these two targets, so libqb's objects take none of
/// the flags, whatever the targets come to depend on.
///
/// The build is deterministic (`DECISIONS.md` 2026-10-27): `-mno-incremental-linker-compatible` writes no time into
/// the program's objects, and `--no-insert-timestamp` none into the executable, so the same program built again is the
/// same bytes, and a test's cache of passes, which keys on them, holds across a rebuild. On Linux neither flag
/// exists (they are PE's), and `g++` writes no time into an ELF object or executable.
///
/// A debug build for macOS also takes `-fno-global-isel`: the instruction selector `clang` uses there without
/// optimization gives some instructions line 0, and a pause at one showed no BASIC line (measured, 2026-12-29).
///
/// `host` is where `make` runs: on macOS it is Apple's GNU make 3.81, which has no `private` and reads it as a
/// prerequisite, for a native build and for the wasm target alike ([`private_word`]).
fn program_makefile(platform: Platform, host: Platform, libqb: &Path, optimize: bool, debug: bool) -> String {
    let level = if debug && platform == Platform::MacOs {
        "-g -fno-global-isel "
    } else if debug {
        "-g "
    } else if optimize {
        "-O2 "
    } else {
        ""
    };
    let private = private_word(host);
    match platform {
        Platform::Windows => format!(
            "# Written by qb64rust: the program's own flags, for the program's own objects only.\n\
             $(QB_QBX_OBJ) $(QBX_PCH_GCH) $(PATH_INTERNAL_TEMP)/embedded.o: private CXXFLAGS += {level}-fwrapv \
             -mno-incremental-linker-compatible \"-I{}/internal/c\"\n\
             CXXLIBS += -Wl,--no-insert-timestamp\n",
            slash(libqb)
        ),
        Platform::Linux | Platform::Wasm | Platform::MacOs => format!(
            "# Written by qb64rust: the program's own flags, for the program's own objects only.\n\
             $(QB_QBX_OBJ) $(QBX_PCH_GCH) $(PATH_INTERNAL_TEMP)/embedded.o: {private}CXXFLAGS += {level}-fwrapv \"-I{}/internal/c\"\n",
            slash(libqb)
        ),
    }
}

/// What `--sanitize address` adds to the program's makefile ([`program_makefile`]): AddressSanitizer for the
/// program's own objects, with `-g` and frame pointers so that a report names lines, and for the link, which brings
/// the sanitizer's runtime. libqb's objects are the ones every build shares; the runtime still sees each `malloc`
/// and `free` of theirs.
fn sanitize_makefile(host: Platform) -> String {
    format!(
        "$(QB_QBX_OBJ) $(QBX_PCH_GCH) $(PATH_INTERNAL_TEMP)/embedded.o: {}CXXFLAGS += -fsanitize=address \
         -fno-omit-frame-pointer -g\nCXXLIBS += -fsanitize=address\n",
        private_word(host)
    )
}

/// `private ` before a target-specific variable, or nothing where `make` runs on macOS: Apple's `make` is GNU make
/// 3.81, which has no `private` and reads it as a prerequisite ("No rule to make target `private'", the wasm target
/// on the `macos-15` runner, task 8.4 of `m8-macos`). Without it the flags also reach the two targets'
/// prerequisites, which are sources (`qbx.cpp`, `embedded.cpp`, the `temp` text files), not libqb's objects.
fn private_word(host: Platform) -> &'static str {
    if host == Platform::MacOs { "" } else { "private " }
}

/// Takes the objects' lock ([`OBJECTS_LOCK_ENV`], else the folder's own [`OBJECTS_LOCK`]) and makes the folder of
/// objects ready ([`refresh_objects`], alone). Then holds it shared when `make -q` says the folder's objects for
/// these flags are up to date, so the build only reads them, and otherwise alone, so that one build at a time writes
/// them. The returned file holds the lock until it is dropped. `make` is `cmd` before its goal.
fn lock_objects(
    make: &Command,
    build: &Path,
    libqb: &Path,
    folder: &ObjectsFolder,
) -> Result<Option<std::fs::File>, String> {
    match std::env::var_os(OBJECTS_LOCK_ENV) {
        Some(path) => lock_objects_at(make, build, libqb, folder, &PathBuf::from(path), false),
        None => lock_objects_at(make, build, libqb, folder, &folder.path.join(OBJECTS_LOCK), true),
    }
}

/// [`lock_objects`] with the lock file `path`; `own` when it is the folder's own. The folder's own lock that cannot
/// be opened (a copy in a folder that cannot be written to) is done without, as before it existed: objects already
/// built are used as they are, and building them fails with [`refresh_objects`]'s message.
fn lock_objects_at(
    make: &Command,
    build: &Path,
    libqb: &Path,
    folder: &ObjectsFolder,
    path: &Path,
    own: bool,
) -> Result<Option<std::fs::File>, String> {
    let err = |e: std::io::Error| format!("locking the libqb objects ({}): {e}", path.display());
    // The folder first, since its own lock is in it.
    let made = std::fs::create_dir_all(&folder.path);
    let file = match made.and_then(|()| open_lock_file(path)) {
        Ok(file) => file,
        Err(_) if own => {
            refresh_objects(libqb, folder)?;
            create_object_folders(libqb, folder)?;
            return Ok(None);
        }
        Err(e) if !folder.path.is_dir() => return Err(cannot_write(libqb, &e)),
        Err(e) => return Err(err(e)),
    };
    file.lock_shared().map_err(err)?;
    if !objects_current(folder) {
        // Alone, and checked again: another build may have made it ready meanwhile. The objects are then built by
        // this build, still alone.
        file.unlock().map_err(err)?;
        file.lock().map_err(err)?;
        refresh_objects(libqb, folder)?;
        create_object_folders(libqb, folder)?;
        return Ok(Some(file));
    }
    touch_stamp(folder);
    create_object_folders(libqb, folder)?;
    let makefile = build.join("objects.mk");
    std::fs::write(&makefile, OBJECTS_MAKEFILE).map_err(|e| format!("writing {}: {e}", makefile.display()))?;
    let mut check = Command::new(make.get_program());
    check
        .args(make.get_args())
        .args(["-q", "-f", "Makefile", "-f"])
        .arg(make_path(libqb, &makefile))
        .arg("qb64rust-objects");
    // 0: up to date. 1 (to be built) or 2 (make could not tell): built alone, by the build itself.
    let fresh = check.output().is_ok_and(|o| o.status.success());
    if !fresh {
        file.unlock().map_err(err)?;
        file.lock().map_err(err)?;
    }
    Ok(Some(file))
}

/// The extra link flags as `make -C <copy>` must see them: a word that names a file of the old compiler's folder
/// ([`Roots::old_compiler`]) by a relative name is given its full name there (in quotes if it has a space, as
/// [`libs_extra`] gives a library), as the old compiler links in its own folder; every other word as it is.
fn extra_link_args(folder: &Path, extra: &str) -> String {
    extra
        .split_whitespace()
        .map(|word| {
            let p = folder.join(word);
            if !word.starts_with('-') && Path::new(word).is_relative() && p.is_file() {
                let full = slash(&p);
                if full.contains(' ') {
                    format!("\"{full}\"")
                } else {
                    full
                }
            } else {
                word.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// The `make` arguments that name the platform and its toolchain, for a build that is not the wasm target's: the
/// toolchain in the names the `Makefile` gives it (design D2 of `libqb-copy`, D2 of `m7-linux`); a variable given to
/// `make` overrides the `Makefile`'s `:=`. On Windows with backslashes, as the `Makefile` writes them for `cmd`; on
/// Linux with `/` and no `windres`. On macOS Apple's tools as `xcrun` named them, and no `OBJCOPY`, since the
/// `Makefile` strips with the linker's `-s` there (design D3 of `m8-macos`); and no fused multiply-add, in libqb as in
/// the program, so that `a * b + c` rounds twice as it does on x86-64 (design D7 of `m8-macos`).
fn toolchain_make_args(toolchain: &Found, coverage: bool) -> Vec<String> {
    let (os, tools): (&str, &[(&str, Tool)]) = match toolchain.platform {
        Platform::Windows => (
            "OS=win",
            &[
                ("AR", Tool::Ar),
                ("CC", Tool::Cc),
                ("CXX", Tool::Cxx),
                ("OBJCOPY", Tool::Objcopy),
                ("WINDRES", Tool::Windres),
            ],
        ),
        Platform::Linux => (
            "OS=lnx",
            &[
                ("AR", Tool::Ar),
                ("CC", Tool::Cc),
                ("CXX", Tool::Cxx),
                ("OBJCOPY", Tool::Objcopy),
            ],
        ),
        Platform::MacOs => ("OS=osx", &[("AR", Tool::Ar), ("CC", Tool::Cc), ("CXX", Tool::Cxx)]),
        Platform::Wasm => unreachable!("a toolchain is the host's (`Platform::toolchain`)"),
    };
    let mut args = vec![os.to_string(), "BITS=64".to_string()];
    for (name, tool) in tools {
        let path = toolchain.tool(*tool);
        let shown = if toolchain.platform == Platform::Windows {
            path.display().to_string().replace('/', "\\")
        } else {
            slash(&path)
        };
        args.push(format!("{name}={shown}"));
    }
    if toolchain.platform == Platform::MacOs {
        args.push(format!("CXXFLAGS_EXTRA={MACOS_FP_FLAGS}"));
        args.push(format!("CFLAGS_EXTRA={MACOS_FP_FLAGS}"));
    }
    if toolchain.platform == Platform::Windows {
        // A coverage build counts in libqb, the program and the link alike (design D1 of `libqb-coverage`).
        let flags = if coverage {
            format!("{WINDOWS_REPRO_FLAGS} {LIBQB_COVERAGE_FLAGS}")
        } else {
            WINDOWS_REPRO_FLAGS.to_string()
        };
        args.push(format!("CXXFLAGS_EXTRA={flags}"));
        args.push(format!("CFLAGS_EXTRA={flags}"));
    }
    args
}

/// The `make` command of a build, before its makefiles and goal: `make -C <copy>` with the platform, its toolchain,
/// the program's make flags, where the program's files are, its libraries, and whether to strip. `linked` is the
/// executable `make` links.
fn make_command(roots: &Roots, build: &Path, linked: &Path, settings: &Settings, folder: &ObjectsFolder) -> Command {
    let platform = roots.platform();
    let c = build.join("c");
    let make = roots.toolchain.tool(Tool::Make);
    let mut cmd = Command::new(&make);
    cmd.arg("-C").arg(&roots.libqb).arg("-j3");
    match platform {
        Platform::Windows | Platform::Linux | Platform::MacOs => {
            cmd.args(toolchain_make_args(&roots.toolchain, roots.libqb_coverage));
            // The SDK, which `clang++` started by its own path does not find by itself; a `SDKROOT` the user set
            // stays.
            if platform == Platform::MacOs
                && std::env::var_os("SDKROOT").is_none()
                && let Some(sdk) = crate::toolchain::macos_sdk()
            {
                cmd.env("SDKROOT", sdk);
            }
        }
        // The host's `OS`, which decides how the `Makefile` writes commands and paths, and `WASM=y`, under which
        // its edits take Emscripten's flags and a Unix system's sources (design D4 of `wasm-console`). Nothing is
        // stripped: the `Makefile` would run `objcopy` on the `.js`.
        Platform::Wasm => {
            let sdk = roots.emsdk.as_ref().expect("a wasm build has its SDK");
            let host = roots.toolchain.platform;
            cmd.args([
                if host == Platform::Windows { "OS=win" } else { "OS=lnx" },
                "BITS=32",
                "WASM=y",
                "STRIP_SYMBOLS=n",
            ]);
            for (name, tool) in [("AR", &sdk.emar), ("CC", &sdk.emcc), ("CXX", &sdk.empp)] {
                let shown = match host {
                    Platform::Windows => tool.display().to_string().replace('/', "\\"),
                    Platform::Linux | Platform::MacOs | Platform::Wasm => slash(tool),
                };
                cmd.arg(format!("{name}={shown}"));
            }
            cmd.env("EM_CONFIG", &sdk.config);
            // The SDK's own Python, so that a machine without one on `PATH` builds (`Emsdk::python`).
            if let Some(python) = &sdk.python {
                cmd.env("EMSDK_PYTHON", python);
            }
        }
    }
    // The icon and version resources are Windows' executable's; on the wasm target as on Linux there are none.
    let flags = settings
        .flags
        .iter()
        .filter(|f| platform != Platform::Wasm || **f != ICON_RC_FLAG);
    cmd.args(flags)
        .arg(format!("EXE={}", make_path(&roots.libqb, linked)))
        .arg(format!("QB_QBX_SRC={}/qbx.cpp", make_path(&roots.libqb, &c)))
        .arg(format!(
            "PATH_INTERNAL_TEMP={}",
            make_path(&roots.libqb, &build.join("temp"))
        ))
        // Relative to the copy, which `make -C` makes the current folder: `make` splits a path at its spaces, and the
        // copy's own path may have one (the extension's storage under a user's folder); the folder's own name has none.
        .arg(format!("OBJ_C={}", make_path(&roots.libqb, &folder.obj_c())));
    let libs = libs_extra(roots.old_compiler(), settings);
    if !libs.is_empty() {
        cmd.arg(format!("CXXLIBS_EXTRA={libs}"));
    }
    cmd
}

/// As `qb64pe` passes it for `StripDebugSymbols=false` (`qb64pe.bas` 13767), and for `--debug`: the `Makefile`
/// neither strips nor writes the `.sym` file. A wasm build is never stripped ([`make_command`] passes it there).
fn strip_arg(platform: Platform, settings: &Settings) -> Option<&'static str> {
    ((settings.debug || settings.keep_symbols || settings.sanitize) && platform != Platform::Wasm)
        .then_some("STRIP_SYMBOLS=n")
}

fn build_with_make(
    roots: &Roots,
    build: &Path,
    exe: &Path,
    quiet: bool,
    settings: &Settings,
) -> Result<(), BuildError> {
    let c = build.join("c");
    std::fs::create_dir_all(&c).map_err(|e| e.to_string())?;
    std::fs::copy(roots.libqb.join("internal/c/qbx.cpp"), c.join("qbx.cpp"))
        .map_err(|e| format!("copying qbx.cpp: {e}"))?;
    let _ = std::fs::remove_file(c.join("qbx.o"));
    let _ = std::fs::remove_file(exe);
    let platform = roots.platform();
    let linked = build.join("program").with_extension(platform.exe_extension());
    let _ = std::fs::remove_file(&linked);
    let make = roots.toolchain.tool(Tool::Make);
    let folder = objects_folder(roots);
    let mut cmd = make_command(roots, build, &linked, settings, &folder);
    // After the dependencies, as `qb64pe` adds it (`qb64pe.bas` 13772); the `Makefile` names the file after `EXE`.
    let linked_license = license_path(&linked);
    if settings.license {
        let _ = std::fs::remove_file(&linked_license);
        cmd.arg("GENERATE_LICENSE=y");
    }
    if let Some(arg) = strip_arg(platform, settings) {
        cmd.arg(arg);
    }
    if !quiet {
        println!("building {}", exe.display());
    }
    let mut mk = program_makefile(
        platform,
        Platform::host(),
        &roots.libqb,
        settings.optimize,
        settings.debug,
    );
    // Before the precompiled header is named: its key takes the makefile, so a sanitizer build gets a header of its
    // own, which clang needs (it refuses a header made without the sanitizer).
    if settings.sanitize {
        mk.push_str(&sanitize_makefile(Platform::host()));
    }
    // The precompiled header of `qbx.cpp`'s headers, in the folder of objects (OpenSpec change
    // `qbx-precompiled-header`). Relative to the copy, as `OBJ_C` is. Not on the wasm target, whose `qbx.cpp` is
    // compiled as before.
    let pch = (platform != Platform::Wasm).then(|| qbx_pch_header(&folder, &mk, &settings.flags));
    if let Some(pch) = &pch {
        cmd.arg(format!("QBX_PCH={}", make_path(&roots.libqb, pch)));
    }
    // Held until `make` has ended: shared while the folder's objects are only read, alone while they are built.
    let _objects = lock_objects(&cmd, build, &roots.libqb, &folder)?;
    if let Some(pch) = &pch {
        write_qbx_pch_header(&roots.libqb, pch)?;
    }
    let program_mk = build.join("program.mk");
    if platform == Platform::Wasm {
        let pre_js = build.join("wasm-pre.js");
        std::fs::write(&pre_js, WASM_PRE_JS).map_err(|e| format!("writing {}: {e}", pre_js.display()))?;
        mk.push_str(&format!("CXXLIBS += --pre-js {}\n", make_path(&roots.libqb, &pre_js)));
        // `_FLOAT` is a `long double`, IEEE quad in wasm32. Emscripten's printf prints one as a 64-bit double
        // unless the program is linked with this (the SDK's `src/settings.js`), so `_TOSTR$(1 / 3)` lost its
        // last digits (task 5.2 of `wasm-console`, `verification\v20_c_string_edges`).
        mk.push_str("CXXLIBS += -sPRINTF_LONG_DOUBLE\n");
        // A growing heap stops at 2 GB unless this raises it to wasm32's 4 GB (the SDK's `src/settings.js`), so a
        // string of 2,147,483,647 bytes could not be made (`verification\v21_c_fixed_len_2147483647`).
        mk.push_str("CXXLIBS += -sMAXIMUM_MEMORY=4GB\n");
        // A web folder is uploaded as it is, so it must not name the folder it was built in (`DECISIONS.md`
        // 2026-11-28). The program's `qbx.cpp` is compiled there, and its `__FILE__` went into the `.wasm`.
        mk.push_str(&format!(
            "$(QB_QBX_OBJ) $(PATH_INTERNAL_TEMP)/embedded.o: {}CXXFLAGS += -ffile-prefix-map={}=.\n",
            private_word(Platform::host()),
            make_path(&roots.libqb, build)
        ));
    }
    std::fs::write(&program_mk, mk).map_err(|e| format!("writing {}: {e}", program_mk.display()))?;
    cmd.args(["-f", "Makefile", "-f"])
        .arg(make_path(&roots.libqb, &program_mk))
        .arg("exe");
    let out = cmd.output().map_err(|e| format!("running {}: {e}", make.display()))?;
    if out.status.success() && linked.is_file() && (!settings.license || linked_license.is_file()) {
        if settings.license {
            let to = license_path(exe);
            move_file(&linked_license, &to).map_err(|e| format!("moving the licence file to {}: {e}", to.display()))?;
        }
        // The wasm target's `.wasm` file goes beside the `.js` with its name ([`WASM_PRE_JS`] finds it so).
        if platform == Platform::Wasm {
            let js = std::fs::read(&linked).map_err(|e| format!("reading {}: {e}", linked.display()))?;
            if let Some(out) = bare_include_names(&js) {
                std::fs::write(&linked, out).map_err(|e| format!("writing {}: {e}", linked.display()))?;
            }
            let to = exe.with_extension("wasm");
            move_file(&linked.with_extension("wasm"), &to)
                .map_err(|e| format!("moving the .wasm file to {}: {e}", to.display()))?;
            // A window program runs in a page, a `$CONSOLE:ONLY` one under Node (OpenSpec change `wasm-window`);
            // a page left from an earlier build as a window program goes.
            let page = if settings.web {
                exe.with_file_name(WASM_INDEX)
            } else {
                exe.with_extension("html")
            };
            let data = exe.with_extension("data");
            if settings.flags.contains(&"DEP_CONSOLE_ONLY=y") {
                let _ = std::fs::remove_file(&page);
                let _ = std::fs::remove_file(&data);
            } else {
                // The files the page ships, or none: a data file of an earlier build goes.
                if settings.wasm_files.is_empty() {
                    let _ = std::fs::remove_file(&data);
                } else {
                    std::fs::write(&data, wasm_data(&settings.wasm_files)?)
                        .map_err(|e| format!("writing the page's files {}: {e}", data.display()))?;
                }
                let script = exe
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default();
                std::fs::write(&page, wasm_page(&script, settings.web))
                    .map_err(|e| format!("writing the page {}: {e}", page.display()))?;
                if settings.web {
                    for (name, text) in [(WASM_HEADERS_NAME, WASM_HEADERS), (WASM_WORKER_NAME, WASM_WORKER)] {
                        let file = exe.with_file_name(name);
                        std::fs::write(&file, text).map_err(|e| format!("writing {}: {e}", file.display()))?;
                    }
                }
            }
        }
        move_file(&linked, exe).map_err(|e| {
            let _ = std::fs::remove_file(license_path(exe));
            BuildError::Other(format!("moving the executable to {}: {e}", exe.display()))
        })
    } else {
        let _ = std::fs::remove_file(exe);
        #[expect(
            clippy::disallowed_methods,
            reason = "the C++ toolchain's messages, shown as they are"
        )]
        let (stdout, stderr) = (
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr),
        );
        Err(BuildError::Toolchain {
            status: out.status.code(),
            folder: build.to_path_buf(),
            output: format!("{stdout}{stderr}"),
        })
    }
}

/// Why a build failed (design D2 of `cpp-failure-errors`): `make` ran and failed, with what the toolchain printed,
/// which may name errors of the program (`cpp_errors`); or anything else.
#[derive(Debug)]
pub enum BuildError {
    Toolchain {
        status: Option<i32>,
        folder: PathBuf,
        output: String,
    },
    Other(String),
}

impl From<String> for BuildError {
    fn from(msg: String) -> BuildError {
        BuildError::Other(msg)
    }
}

impl std::fmt::Display for BuildError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BuildError::Toolchain { status, folder, output } => write!(
                f,
                "C++ build failed (make exit status {status:?}); build folder kept: {}\n{output}",
                folder.display()
            ),
            BuildError::Other(msg) => f.write_str(msg),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The make line's platform and toolchain (design D3 and D7 of `m8-macos`): on macOS `OS=osx`, Apple's tools from
    /// the folders `xcrun` named, no `OBJCOPY`, and no fused multiply-add; on Windows objects without a time stamp
    /// (design D6 of `own-libqb`); Linux as before.
    #[test]
    fn make_line_of_each_platform() {
        let windows = Found::in_folder(PathBuf::from("C:/tc"), Source::Option, Platform::Windows);
        assert_eq!(
            toolchain_make_args(&windows, false),
            [
                "OS=win",
                "BITS=64",
                "AR=C:\\tc\\bin\\ar.exe",
                "CC=C:\\tc\\bin\\gcc.exe",
                "CXX=C:\\tc\\bin\\c++.exe",
                "OBJCOPY=C:\\tc\\bin\\objcopy.exe",
                "WINDRES=C:\\tc\\bin\\windres.exe",
                "CXXFLAGS_EXTRA=-mno-incremental-linker-compatible",
                "CFLAGS_EXTRA=-mno-incremental-linker-compatible",
            ]
        );
        // A coverage build: the coverage flags after the platform's (design D1 of `libqb-coverage`).
        let counted = toolchain_make_args(&windows, true);
        assert_eq!(
            counted[counted.len() - 2..],
            [
                "CXXFLAGS_EXTRA=-mno-incremental-linker-compatible -fprofile-instr-generate -fcoverage-mapping",
                "CFLAGS_EXTRA=-mno-incremental-linker-compatible -fprofile-instr-generate -fcoverage-mapping",
            ]
        );
        let linux = Found::in_folder(PathBuf::from("/opt/tc"), Source::Option, Platform::Linux);
        assert_eq!(
            toolchain_make_args(&linux, false),
            [
                "OS=lnx",
                "BITS=64",
                "AR=/opt/tc/bin/ar",
                "CC=/opt/tc/bin/gcc",
                "CXX=/opt/tc/bin/g++",
                "OBJCOPY=/opt/tc/bin/objcopy",
            ]
        );
        let d = tempfile::tempdir().unwrap();
        let xcode = d.path().join("toolchain");
        std::fs::create_dir_all(&xcode).unwrap();
        for name in ["ar", "clang", "clang++"] {
            std::fs::write(xcode.join(name), "").unwrap();
        }
        let macos = Found {
            folder: xcode.clone(),
            source: Source::System,
            platform: Platform::MacOs,
            path: vec![xcode.clone()],
        };
        let at = |name: &str| slash(&xcode.join(name));
        assert_eq!(
            toolchain_make_args(&macos, false),
            [
                "OS=osx".to_string(),
                "BITS=64".to_string(),
                format!("AR={}", at("ar")),
                format!("CC={}", at("clang")),
                format!("CXX={}", at("clang++")),
                "CXXFLAGS_EXTRA=-ffp-contract=off".to_string(),
                "CFLAGS_EXTRA=-ffp-contract=off".to_string(),
            ]
        );
    }

    #[test]
    fn include_comments_lose_their_folder() {
        let js = b"// include: shell.js\n// include: C:/other/build/wasm-pre.js\nvar a = \"// include: x/y\";\n\
// end include: C:\\other\\build\\wasm-pre.js\r\n// end include: shell.js\n";
        let out = bare_include_names(js).unwrap();
        assert_eq!(
            out,
            b"// include: shell.js\n// include: wasm-pre.js\nvar a = \"// include: x/y\";\n\
// end include: wasm-pre.js\r\n// end include: shell.js\n"
        );
        assert_eq!(bare_include_names(b"// include: shell.js\nvar a = 1;\n"), None);
    }

    #[test]
    fn build_folder_names_are_safe_for_make() {
        let dir = build_dir(Path::new("out/single'quote'test-dollar$sign - output.exe"));
        assert_eq!(
            dir,
            Path::new("out/single_quote_test-dollar_sign_-_output.exe.qb64rust")
        );
    }

    /// An executable's absolute path in the folder `folder`, which need not exist.
    fn exe_in(folder: &str) -> PathBuf {
        let root = if cfg!(windows) { "C:/games" } else { "/games" };
        Path::new(root).join(folder).join("p.exe")
    }

    /// Spec `compiler/pipeline`, "Where the build folder is" (OpenSpec change `build-path-spaces`, design D1 and D2):
    /// beside the executable for a path of safe characters, else in `build/programs` of the copy, one folder for each
    /// executable.
    #[test]
    fn a_folder_make_does_not_take_is_replaced() {
        let d = tempfile::tempdir().unwrap();
        let libqb = d.path();
        for safe in ["plain", "a.b_c-d~e+f@g", "JANEDO~1"] {
            let exe = exe_in(safe);
            assert_eq!(take_build_dir(libqb, &exe).unwrap(), build_dir(&exe), "{safe}");
        }
        assert!(
            !libqb.join(BUILD_FOLDER).exists(),
            "an ordinary program writes nothing there"
        );
        let programs = libqb.join(BUILD_FOLDER).join(PROGRAMS_FOLDER);
        let mut seen = std::collections::HashSet::new();
        for c in " $'&;%#(),=!^[]{}`*?\"<>|\u{e9}\u{65e5}".chars() {
            let exe = exe_in(&format!("a{c}b"));
            let dir = take_build_dir(libqb, &exe).unwrap();
            assert_eq!(dir.parent(), Some(programs.as_path()), "{c}");
            assert!(dir.is_dir(), "{c}");
            assert_eq!(dir, program_dir(libqb, &exe), "the same program finds its folder again");
            assert!(seen.insert(dir), "{c} shares a folder");
        }
        // Two programs of one folder.
        let other = exe_in("a b").with_file_name("q.exe");
        assert_ne!(program_dir(libqb, &exe_in("a b")), program_dir(libqb, &other));
        // `:` ends a target of `make`, and a backslash is part of a name, where neither is Windows' own.
        assert_eq!(make_takes(Path::new("/games/a:b")), cfg!(windows));
        assert_eq!(make_takes(Path::new("/games/a\\b")), cfg!(windows));
    }

    /// Scenario "A libqb that cannot be written to": a file where the `build` folder goes stands for it. The message
    /// names the folder, the program and the reason.
    #[test]
    fn a_program_folder_that_cannot_be_made_says_why() {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join(BUILD_FOLDER), "a file").unwrap();
        let exe = exe_in("my game");
        let e = take_build_dir(d.path(), &exe).unwrap_err();
        for part in [
            program_dir(d.path(), &exe).display().to_string(),
            exe.display().to_string(),
            "has a space or another character".to_string(),
            "--libqb-root".to_string(),
        ] {
            assert!(e.contains(&part), "no `{part}` in {e}");
        }
        assert!(take_build_dir(d.path(), &exe_in("plain")).is_ok());
    }

    /// Design D4 of `build-path-spaces`: no argument of `make` holds the folder of a program built inside the copy,
    /// and those of a program in an ordinary folder are its full paths, as before.
    #[test]
    fn make_is_given_no_part_of_an_odd_folder() {
        let d = tempfile::tempdir().unwrap();
        let roots = two_roots(d.path());
        let folder = objects_folder(&roots);
        let args = |exe: &Path| -> Vec<String> {
            let build = take_build_dir(&roots.libqb, exe).unwrap();
            make_command(
                &roots,
                &build,
                &build.join("program.exe"),
                &Settings::default(),
                &folder,
            )
            .get_args()
            .map(|a| a.to_string_lossy().into_owned())
            .collect()
        };
        let odd = exe_in("my game");
        let key = program_dir(&roots.libqb, &odd);
        let key = key.file_name().unwrap().to_string_lossy().into_owned();
        let given = args(&odd);
        assert!(!given.iter().any(|a| a.contains("my game")), "{given:?}");
        let ordinary = args(&exe_in("plain"));
        let beside = slash(&build_dir(&exe_in("plain")));
        for (given, base) in [(given, format!("build/programs/{key}")), (ordinary, beside)] {
            for want in [
                format!("EXE={base}/program.exe"),
                format!("QB_QBX_SRC={base}/c/qbx.cpp"),
                format!("PATH_INTERNAL_TEMP={base}/temp"),
            ] {
                assert!(given.contains(&want), "no {want} in {given:?}");
            }
        }
        let inputs = libqb_inputs_makefile(&roots.libqb, &program_dir(&roots.libqb, &odd).join("qbx.d"));
        assert!(
            inputs.contains(&format!("-MF \"build/programs/{key}/qbx.d\"")),
            "{inputs}"
        );
    }

    /// Design D5 of `build-path-spaces`: the finished file replaces the one at the target and leaves the build folder,
    /// and a move that fails leaves nothing at the target.
    #[test]
    fn a_finished_file_is_moved() {
        let d = tempfile::tempdir().unwrap();
        let (from, to) = (d.path().join("program.exe"), d.path().join("p.exe"));
        std::fs::write(&from, "program").unwrap();
        std::fs::write(&to, "an older one").unwrap();
        move_file(&from, &to).unwrap();
        assert_eq!(std::fs::read(&to).unwrap(), b"program");
        assert!(!from.exists());
        assert!(move_file(&from, &to).is_err());
        assert!(!to.exists());
    }

    /// Requirement "A build folder that is kept" (design D7 of `build-path-spaces`): the build folders of programs
    /// inside the copy go after 30 days without use, when another such program is built and when a folder of
    /// objects is made; one used again stays; no lock or stamp is written among them; `-p` removes them all.
    #[test]
    fn unused_program_folders_are_removed() {
        let d = tempfile::tempdir().unwrap();
        let libqb = d.path();
        let build = libqb.join(BUILD_FOLDER);
        let programs = build.join(PROGRAMS_FOLDER);
        let now = std::time::SystemTime::now();
        let days = |n: u64| std::time::Duration::from_secs(n * 24 * 3600);
        let made = |name: &str, age: u64| {
            let p = take_build_dir(libqb, &exe_in(name)).unwrap();
            std::fs::create_dir_all(p.join("temp")).unwrap();
            std::fs::write(p.join("temp/main.txt"), "1").unwrap();
            open_folder(&p).unwrap().set_modified(now - days(age)).unwrap();
            p
        };
        let (recent, old, again) = (made("re cent", 29), made("o ld", 31), made("ag ain", 31));
        // Built in again: its time is now, and the build that takes a folder removes the old one.
        assert_eq!(take_build_dir(libqb, &exe_in("ag ain")).unwrap(), again);
        assert!(!old.exists());
        assert!(recent.join("temp/main.txt").is_file() && again.join("temp/main.txt").is_file());
        // A new folder of objects does the same, and does not take `programs` for one of its kind.
        let old = made("o ld", 31);
        remove_unused_folders(&build, &build.join("windows-0123"), now);
        assert!(!old.exists() && recent.exists() && again.exists());
        remove_unused_folders(&build, &build.join("windows-0123"), now + days(40));
        assert!(!recent.exists() && !again.exists());
        assert_eq!(std::fs::read_dir(&programs).unwrap().count(), 0, "a lock or a stamp");
        made("re cent", 0);
        purge_objects(libqb).unwrap();
        assert!(!build.exists());
    }

    /// The key follows the extra link flags and the contents of a file they name (spec `compiler/cli`, scenario
    /// "The extra file changes").
    #[test]
    fn build_key_follows_the_extra_link_file() {
        let d = tempfile::tempdir().unwrap();
        let roots = two_roots(d.path());
        let file = roots.include.join("extra.cpp");
        std::fs::write(&file, "int a;").unwrap();
        let key = |extra: &str| {
            let settings = Settings {
                extra_link: extra.to_string(),
                ..Settings::default()
            };
            build_key(&roots, d.path(), &settings)
        };
        let name = slash(&file);
        let (none, first) = (key(""), key(&name));
        assert_ne!(none, first);
        assert_eq!(first, key(&name));
        std::fs::write(&file, "int b;").unwrap();
        assert_ne!(first, key(&name));
        // A relative name is the old compiler's folder's file, as it links in its own folder.
        let relative = key("extra.cpp");
        std::fs::write(&file, "int c;").unwrap();
        assert_ne!(relative, key("extra.cpp"));
        assert_ne!(key("-lm"), key("-lz"));
    }

    /// The fixes are in the key, also where the fragments are the same (design D4 of `fixes-switch`).
    #[test]
    fn build_key_follows_the_fixes() {
        use qb64rust_base::fixes::{Fix, Fixes};
        let d = tempfile::tempdir().unwrap();
        let roots = two_roots(d.path());
        let key = |fixes| {
            let settings = Settings {
                fixes,
                ..Settings::default()
            };
            build_key(&roots, d.path(), &settings)
        };
        let off = key(Fixes::OFF);
        assert_eq!(off, key(Fixes::OFF));
        assert_ne!(off, key(Fixes::ALL));
        assert_ne!(off, key(Fixes::OFF.with(Fix::CheckingOnService, true)));
        assert_ne!(key(Fixes::ALL), key(Fixes::ALL.with(Fix::ResumeAfterBlock, false)));
    }

    /// A coverage build and an ordinary one of the same program never share a key, though they read the same
    /// sources; an ordinary key is the one it was before (design D2 of `libqb-coverage`).
    #[test]
    fn build_key_follows_libqb_coverage() {
        let d = tempfile::tempdir().unwrap();
        let ordinary = two_roots(d.path());
        let coverage = Roots {
            libqb_coverage: true,
            ..two_roots(d.path())
        };
        let plain = Settings::default();
        let key = build_key(&ordinary, d.path(), &plain);
        assert_eq!(key, build_key(&ordinary, d.path(), &plain));
        assert_ne!(key, build_key(&coverage, d.path(), &plain));
        // The ordinary key is the one before the coverage build: no marker when the build does not count.
        let mut h = program_inputs(&ordinary, d.path(), &plain);
        h.file(&ordinary.libqb.join("internal/c/qbx.cpp"), "qbx.cpp");
        h.file(&ordinary.libqb.join("Makefile"), "Makefile");
        let c = ordinary.libqb.join("internal/c");
        let mut stamps = Vec::new();
        stamp_tree(&c, &c, &mut stamps);
        stamps.extend(toolchain_stamps(&ordinary.toolchain));
        stamps.sort();
        for s in &stamps {
            h.write(s.as_bytes());
            h.write(b"\0");
        }
        assert_eq!(key, format!("{:032x}", h.0));
    }

    /// A coverage build's objects have a stamp of their own, naming the coverage flags, so objects built without
    /// them are never taken for its own (design D2 of `libqb-coverage`).
    #[test]
    fn objects_stamp_of_the_coverage_tree() {
        let windows = Found::in_folder(PathBuf::from("C:/tc"), Source::Option, Platform::Windows);
        let ordinary = objects_stamp(&windows, false);
        let coverage = objects_stamp(&windows, true);
        assert!(ordinary.starts_with("qb64rust libqb objects 3: -mno-incremental-linker-compatible\n"));
        assert!(coverage.starts_with(&format!(
            "qb64rust libqb objects 3: -mno-incremental-linker-compatible {LIBQB_COVERAGE_FLAGS}\n"
        )));
        assert_ne!(ordinary, coverage);
    }

    /// The `[extensions]` default is in the key (spec `compiler/extensions`, "Extensions and the build cache").
    #[test]
    fn build_key_follows_the_extensions() {
        use qb64rust_base::extensions::{Extensions, Feature, Spelling};
        let d = tempfile::tempdir().unwrap();
        let roots = two_roots(d.path());
        let key = |extensions| {
            let settings = Settings {
                extensions,
                ..Settings::default()
            };
            build_key(&roots, d.path(), &settings)
        };
        let off = key(Extensions::OFF);
        let plain = key(Extensions::OFF.with(Feature::Enum, Some(Spelling::Plain)));
        assert_eq!(off, key(Extensions::OFF));
        assert_ne!(off, plain);
        assert_ne!(
            plain,
            key(Extensions::OFF.with(Feature::Enum, Some(Spelling::Underscore)))
        );
    }

    /// What the program's strings hold is in the key (spec `language/unicode-strings`, "The key changed").
    #[test]
    fn build_key_follows_the_strings() {
        use qb64rust_base::StringEncoding;
        let d = tempfile::tempdir().unwrap();
        let roots = two_roots(d.path());
        let key = |strings| {
            let settings = Settings {
                strings,
                ..Settings::default()
            };
            build_key(&roots, d.path(), &settings)
        };
        assert_eq!(
            key(StringEncoding::Cp437),
            build_key(&roots, d.path(), &Settings::default())
        );
        assert_ne!(key(StringEncoding::Cp437), key(StringEncoding::Utf8));
    }

    /// `--libqb-root` counts only with `internal\c\qbx.cpp`, and the error names the option and the variable (spec
    /// `compiler/cli`, "Locating the reference runtime"). The variable and the default are not set here: the tests
    /// of a process share its environment.
    #[test]
    fn find_libqb_takes_the_option() {
        let d = tempfile::tempdir().unwrap();
        let err = find_libqb(Some(d.path())).unwrap_err();
        assert!(err.contains("--libqb-root") && err.contains(LIBQB_ENV), "{err}");
        std::fs::create_dir_all(d.path().join("internal/c")).unwrap();
        std::fs::write(d.path().join("internal/c/qbx.cpp"), "").unwrap();
        assert_eq!(
            find_libqb(Some(d.path())).unwrap(),
            std::path::absolute(d.path()).unwrap()
        );
        // The default is the repo's own copy.
        assert!(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../libqb/internal/c/qbx.cpp")
                .is_file()
        );
    }

    /// Makes `dir` a copy of libqb as the lookup sees one: `internal\c\qbx.cpp`.
    fn fake_libqb(dir: &Path) -> PathBuf {
        std::fs::create_dir_all(dir.join("internal/c")).unwrap();
        std::fs::write(dir.join("internal/c/qbx.cpp"), "").unwrap();
        std::path::absolute(dir).unwrap()
    }

    /// The order of the lookup (design D3 of `m6-compiler-download`): the option, the variable, `libqb` beside the
    /// executable, the repository's; a folder without `qbx.cpp` beside the executable is passed over, and an empty
    /// variable counts as unset.
    #[test]
    fn find_libqb_in_order() {
        let d = tempfile::tempdir().unwrap();
        let (opt, env, exe, repo) = (
            fake_libqb(&d.path().join("opt")),
            fake_libqb(&d.path().join("env")),
            d.path().join("exe"),
            fake_libqb(&d.path().join("repo")),
        );
        let beside = fake_libqb(&exe.join("libqb"));
        let find = |o: Option<&Path>, e: Option<&Path>| find_libqb_in(o, e, Some(&exe), &repo).unwrap();
        assert_eq!(find(Some(&opt), Some(&env)), opt);
        assert_eq!(find(Some(&opt), None), opt);
        assert_eq!(find(None, Some(&env)), env);
        assert_eq!(find(None, None), beside);
        assert_eq!(find(None, Some(Path::new(""))), beside);
        // Beside the executable, a folder without `qbx.cpp` is passed over.
        std::fs::remove_file(beside.join("internal/c/qbx.cpp")).unwrap();
        assert_eq!(find(None, None), repo);
        assert_eq!(find_libqb_in(None, None, None, &repo).unwrap(), repo);
    }

    /// None found: the error names every place looked in, the option and the variable; a folder given by the option
    /// that is not a copy is an error, not passed over.
    #[test]
    fn find_libqb_in_none_found() {
        let d = tempfile::tempdir().unwrap();
        let (exe, repo) = (d.path().join("exe"), d.path().join("repo"));
        let err = find_libqb_in(None, None, Some(&exe), &repo).unwrap_err();
        for part in [
            exe.join("libqb").display().to_string(),
            repo.display().to_string(),
            "--libqb-root".to_string(),
            LIBQB_ENV.to_string(),
        ] {
            assert!(err.contains(&part), "{part} in {err}");
        }
        fake_libqb(&repo);
        let wrong = d.path().join("wrong");
        let err = find_libqb_in(Some(&wrong), None, Some(&exe), &repo).unwrap_err();
        assert!(err.contains(&wrong.display().to_string()), "{err}");
    }

    /// A copy whose folder cannot be written to (here the build folder is a file, so the folder of objects cannot be
    /// made): the error names the copy and `--libqb-root` (spec `compiler/cli`, "A copy that cannot be written to").
    #[test]
    fn unwritable_copy_says_what_to_do() {
        let d = tempfile::tempdir().unwrap();
        let libqb = d.path().join("libqb");
        std::fs::create_dir_all(&libqb).unwrap();
        std::fs::write(libqb.join(BUILD_FOLDER), "a file").unwrap();
        let folder = ObjectsFolder {
            path: libqb.join(BUILD_FOLDER).join("windows-0"),
            stamp: "stamp".into(),
        };
        let err = refresh_objects(&libqb, &folder).unwrap_err();
        assert!(
            err.contains(&libqb.display().to_string())
                && err.contains("libqb's objects are built there")
                && err.contains("--libqb-root"),
            "{err}"
        );
    }

    /// Without `QB64RUST_OBJECTS_LOCK`, a build takes its folder's own `objects.lock` while it makes the folder ready;
    /// a folder where that file cannot be opened is done without a lock, as before (design D3 of
    /// `m6-compiler-download`, the review's finding 1). `make` is never run: the folder is new here.
    #[test]
    fn the_folders_own_objects_lock() {
        let d = tempfile::tempdir().unwrap();
        let folder_of = |libqb: &Path| ObjectsFolder {
            path: libqb.join(BUILD_FOLDER).join("windows-0"),
            stamp: "stamp".into(),
        };
        let libqb = d.path().join("libqb");
        std::fs::create_dir_all(libqb.join("internal/c/libqb")).unwrap();
        let folder = folder_of(&libqb);
        let make = Command::new("no-such-make");
        let own = folder.path.join(OBJECTS_LOCK);
        let held = lock_objects_at(&make, d.path(), &libqb, &folder, &own, true).unwrap();
        assert!(held.is_some() && own.is_file());
        assert!(objects_current(&folder) && folder.obj_c().join("libqb").is_dir());
        drop(held);
        // The lock file cannot be opened (here it is a folder): no lock, and the folder made ready all the same.
        let other = d.path().join("other");
        std::fs::create_dir_all(other.join("internal/c")).unwrap();
        let folder = folder_of(&other);
        let lock = folder.path.join(OBJECTS_LOCK);
        std::fs::create_dir_all(&lock).unwrap();
        assert!(
            lock_objects_at(&make, d.path(), &other, &folder, &lock, true)
                .unwrap()
                .is_none()
        );
        assert!(objects_current(&folder));
        // The runner's lock that cannot be opened is an error, as before.
        assert!(lock_objects_at(&make, d.path(), &other, &folder, &lock, false).is_err());
    }

    /// One folder as every root, for the tests of what the key takes from the build itself.
    fn one_root(p: &Path) -> Roots {
        Roots {
            toolchain: Found::in_folder(p.to_path_buf(), Source::Option, Platform::Windows),
            qb64pe: None,
            include: p.to_path_buf(),
            emsdk: None,
            libqb: p.to_path_buf(),
            libqb_coverage: false,
        }
    }

    /// A toolchain, a folder of the old compiler (the include root, there being no QB64pe folder) and a copy of
    /// libqb side by side under `base`, as `Roots`.
    fn two_roots(base: &Path) -> Roots {
        let roots = Roots {
            toolchain: Found::in_folder(base.join("toolchain"), Source::Option, Platform::Windows),
            qb64pe: None,
            include: base.join("include"),
            emsdk: None,
            libqb: base.join("libqb"),
            libqb_coverage: false,
        };
        for d in [&roots.toolchain.folder, &roots.include, &roots.libqb] {
            std::fs::create_dir_all(d).unwrap();
        }
        roots
    }

    /// `--debug` and `StripDebugSymbols=false` keep the executable's symbols on every desktop platform; a plain
    /// build is stripped, and a wasm build has `STRIP_SYMBOLS=n` from [`make_command`] already.
    #[test]
    fn debug_and_keep_symbols_are_not_stripped() {
        let debug = Settings {
            debug: true,
            ..Settings::default()
        };
        let keep = Settings {
            keep_symbols: true,
            ..Settings::default()
        };
        for platform in [Platform::Windows, Platform::Linux, Platform::MacOs] {
            assert_eq!(strip_arg(platform, &debug), Some("STRIP_SYMBOLS=n"));
            assert_eq!(strip_arg(platform, &keep), Some("STRIP_SYMBOLS=n"));
            assert_eq!(strip_arg(platform, &Settings::default()), None);
        }
        assert_eq!(strip_arg(Platform::Wasm, &debug), None);
    }

    /// `--sanitize address` (spec `compiler/cli`, "Sanitizer build"): the program's own objects and the link get
    /// AddressSanitizer, the executable keeps its symbols, and the build has a key and a precompiled header of its
    /// own. libqb's objects get nothing: the flags are on the program's targets alone.
    #[test]
    fn a_sanitizer_build_instruments_the_program_alone() {
        let mk = sanitize_makefile(Platform::Windows);
        assert_eq!(
            mk,
            "$(QB_QBX_OBJ) $(QBX_PCH_GCH) $(PATH_INTERNAL_TEMP)/embedded.o: private CXXFLAGS += -fsanitize=address \
             -fno-omit-frame-pointer -g\nCXXLIBS += -fsanitize=address\n"
        );
        // Apple's make has no `private` (`private_word`).
        assert!(sanitize_makefile(Platform::MacOs).contains("embedded.o: CXXFLAGS += -fsanitize=address"));
        let sanitize = Settings {
            sanitize: true,
            ..Settings::default()
        };
        for platform in [Platform::Windows, Platform::Linux, Platform::MacOs] {
            assert_eq!(strip_arg(platform, &sanitize), Some("STRIP_SYMBOLS=n"));
        }
        let plain = program_makefile(Platform::Windows, Platform::Windows, Path::new("x/libqb"), false, false);
        assert_ne!(qbx_pch_key(&plain, &[]), qbx_pch_key(&format!("{plain}{mk}"), &[]));
        let d = tempfile::tempdir().unwrap();
        let roots = two_roots(d.path());
        assert_ne!(
            build_key(&roots, d.path(), &Settings::default()),
            build_key(&roots, d.path(), &sanitize)
        );
    }

    /// The generated files' includes of files outside `temp` are in the libqb memo's key, and so is an absolute
    /// name of a file that exists; `temp`'s own files by their relative names and the non-`.txt` files are not.
    #[test]
    fn foreign_includes_are_the_ones_outside_temp() {
        let d = tempfile::tempdir().unwrap();
        let temp = d.path();
        let absolute = slash(&temp.join("main0.txt"));
        std::fs::write(
            temp.join("main.txt"),
            format!("#include \"main0.txt\"\n  #include \"qb64rust-utf8.h\"\n#include \"{absolute}\"\n"),
        )
        .unwrap();
        std::fs::write(
            temp.join("main0.txt"),
            "#include \"qb64rust-utf8.h\"\n#include \"lib/x.h\"\nint a;\n",
        )
        .unwrap();
        std::fs::write(temp.join("other.cpp"), "#include \"not-read.h\"\n").unwrap();
        assert_eq!(
            foreign_includes(temp),
            [absolute.as_str(), "lib/x.h", "qb64rust-utf8.h"]
        );
    }

    /// A `-MM` list: the target goes, the continued lines join, and a name with a space keeps it.
    #[test]
    fn dependency_list_reads_the_compilers_make_rule() {
        let text = "qbx.o: \\\r\n  b/c/qbx.cpp \\\n  l/internal/c/common.h internal/c/a\\ b.h\n";
        assert_eq!(
            dependency_list(text),
            ["b/c/qbx.cpp", "l/internal/c/common.h", "internal/c/a b.h"]
        );
    }

    /// The QB64pe folder, when there is one, is the old compiler's folder; else the include root.
    #[test]
    fn the_old_compilers_folder() {
        let mut roots = one_root(Path::new("inc"));
        assert_eq!(roots.old_compiler(), Path::new("inc"));
        roots.qb64pe = Some(PathBuf::from("q"));
        assert_eq!(roots.old_compiler(), Path::new("q"));
    }

    /// A relative word of the extra link flags that names a file of the old compiler's folder gets its full name
    /// there, since `make` runs in the copy (design D2 of `libqb-copy`); options, full names and names of no file
    /// stay as they are.
    #[test]
    fn extra_link_names_of_the_clone_are_made_full() {
        let d = tempfile::tempdir().unwrap();
        let roots = two_roots(d.path());
        let folder = roots.old_compiler();
        std::fs::create_dir_all(folder.join("lib")).unwrap();
        std::fs::write(folder.join("lib/x.o"), "").unwrap();
        let full = slash(&folder.join("lib/x.o"));
        assert_eq!(
            extra_link_args(folder, "-lm  lib/x.o nowhere.o"),
            format!("-lm {full} nowhere.o")
        );
        assert_eq!(extra_link_args(folder, &full), full);
        assert_eq!(extra_link_args(folder, ""), "");
        // A folder whose path has a space: the full name goes in quotes, as a library's does.
        let spaced = d.path().join("my clone");
        std::fs::create_dir_all(&spaced).unwrap();
        std::fs::write(spaced.join("x.o"), "").unwrap();
        assert_eq!(
            extra_link_args(&spaced, "x.o"),
            format!("\"{}\"", slash(&spaced.join("x.o")))
        );
    }

    /// Another toolchain or the coverage flags give another folder of objects, named for the platform and kind, under
    /// the copy's build folder; the same ones give the same folder (design D1 of `libqb-build-folder`).
    #[test]
    fn each_way_of_building_has_its_folder() {
        let d = tempfile::tempdir().unwrap();
        let mut roots = two_roots(d.path());
        let bin = roots.toolchain.folder.join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        std::fs::write(bin.join("gcc.exe"), "1").unwrap();
        let first = objects_folder(&roots);
        assert!(first.stamp.contains("\nbin/gcc.exe 1 "), "{}", first.stamp);
        assert_eq!(first.path.parent(), Some(roots.libqb.join(BUILD_FOLDER).as_path()));
        let name = first.path.file_name().unwrap().to_string_lossy().into_owned();
        assert!(
            name.starts_with("windows-") && name.len() == "windows-".len() + 16,
            "{name}"
        );
        assert_eq!(objects_folder(&roots).path, first.path);
        assert_eq!(first.obj_c(), first.path.join("internal").join("c"));
        roots.libqb_coverage = true;
        let coverage = objects_folder(&roots);
        assert!(
            coverage
                .path
                .file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("windows-coverage-")
        );
        roots.libqb_coverage = false;
        std::fs::write(bin.join("gcc.exe"), "22").unwrap();
        let other = objects_folder(&roots);
        assert_ne!(other.path, first.path);
        assert_ne!(other.stamp, first.stamp);
    }

    /// A new folder of objects: the objects an earlier version left among the copy's sources and its stamp and memo
    /// at the top go, the sources stay, the stamp is written, and a second refresh leaves the folder's objects as
    /// they are (design D6 of `libqb-build-folder`). Another toolchain's folder is not touched.
    #[test]
    fn a_new_folder_removes_the_objects_among_the_sources() {
        let d = tempfile::tempdir().unwrap();
        let roots = two_roots(d.path());
        let c = roots.libqb.join("internal/c");
        let legacy = [
            c.join("libqb_make_000.o"),
            c.join("libqb/src/qbs.o"),
            c.join("parts/a/b.a"),
            roots.libqb.join(OBJECTS_STAMP),
            roots.libqb.join(LIBQB_MEMO),
        ];
        let sources = [
            c.join("qbx.cpp"),
            c.join("libqb/src/qbs.cpp"),
            roots.libqb.join("Makefile"),
        ];
        let write_all = |files: &[PathBuf]| {
            for p in files {
                std::fs::create_dir_all(p.parent().unwrap()).unwrap();
                std::fs::write(p, "1").unwrap();
            }
        };
        write_all(&legacy);
        write_all(&sources);
        let other = roots.libqb.join(BUILD_FOLDER).join("windows-other");
        write_all(&[other.join(OBJECTS_STAMP), other.join("internal/c/libqb/src/qbs.o")]);
        let folder = objects_folder(&roots);
        refresh_objects(&roots.libqb, &folder).unwrap();
        assert!(legacy.iter().all(|p| !p.exists()));
        assert!(sources.iter().all(|p| p.is_file()));
        assert!(objects_current(&folder));
        assert!(other.join("internal/c/libqb/src/qbs.o").is_file());
        create_object_folders(&roots.libqb, &folder).unwrap();
        assert!(folder.obj_c().join("libqb/src").is_dir() && folder.obj_c().join("parts/a").is_dir());
        let object = folder.obj_c().join("libqb/src/qbs.o");
        std::fs::write(&object, "1").unwrap();
        refresh_objects(&roots.libqb, &folder).unwrap();
        assert!(object.is_file());
        // A folder whose stamp is another's (two stamps with one hash): emptied, and the stamp written.
        std::fs::write(folder.path.join(OBJECTS_STAMP), "another").unwrap();
        refresh_objects(&roots.libqb, &folder).unwrap();
        assert!(!object.exists() && objects_current(&folder));
    }

    /// A leftover another build has just removed is no error, so two builds making new folders at once both go on;
    /// a file that cannot be removed still is (design D6 of `libqb-build-folder`).
    #[test]
    fn a_leftover_already_gone_is_no_error() {
        let d = tempfile::tempdir().unwrap();
        let file = d.path().join("libqb_make_000.o");
        std::fs::write(&file, "1").unwrap();
        remove_if_there(&file).unwrap();
        assert!(!file.exists());
        remove_if_there(&file).unwrap();
        // A folder by that name: `remove_file` fails, and not because it is gone.
        std::fs::create_dir_all(&file).unwrap();
        assert!(remove_if_there(&file).is_err());
    }

    /// A folder of objects no build has used for 30 days goes when a new folder is made, unless a build holds its
    /// lock; a recent one stays (design D3 of `libqb-build-folder`).
    #[test]
    fn unused_folders_are_removed() {
        let d = tempfile::tempdir().unwrap();
        let build = d.path().join(BUILD_FOLDER);
        let make = |name: &str| {
            let p = build.join(name);
            std::fs::create_dir_all(p.join("internal/c")).unwrap();
            std::fs::write(p.join("internal/c/x.o"), "1").unwrap();
            std::fs::write(p.join(OBJECTS_STAMP), "s").unwrap();
            p
        };
        let (keep, old, held, recent) = (make("keep"), make("old"), make("held"), make("recent"));
        let lock = open_lock_file(&held.join(OBJECTS_LOCK)).unwrap();
        lock.lock().unwrap();
        // 31 days from now, the stamps just written are 31 days old; `keep` is the new folder.
        let later = std::time::SystemTime::now() + std::time::Duration::from_secs(31 * 24 * 3600);
        std::fs::File::options()
            .write(true)
            .open(recent.join(OBJECTS_STAMP))
            .unwrap()
            .set_modified(later)
            .unwrap();
        remove_unused_folders(&build, &keep, later);
        assert!(!old.exists());
        assert!(keep.join("internal/c/x.o").is_file());
        assert!(held.join("internal/c/x.o").is_file());
        assert!(recent.join("internal/c/x.o").is_file());
    }

    /// The pass key names an object of the folder by its path in the folder, so the name does not hold the folder's
    /// key, and a source of the copy by its path in the copy (design D5 of `libqb-build-folder`).
    #[test]
    fn the_pass_key_names_an_object_by_its_path_in_the_folder() {
        let d = tempfile::tempdir().unwrap();
        let libqb = d.path().join("libqb");
        let folder = libqb.join(BUILD_FOLDER).join("windows-0123");
        let object = folder.join("internal/c/libqb/src/qbs.o");
        let header = libqb.join("internal/c/libqb/include/qbs.h");
        for p in [&object, &header] {
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, "1").unwrap();
        }
        let name = |n: &str| libqb_file(&libqb, &folder, n).map(|(name, _)| name);
        assert_eq!(
            name("build/windows-0123/internal/c/libqb/src/qbs.o").as_deref(),
            Some("objects/internal/c/libqb/src/qbs.o")
        );
        assert_eq!(
            name(&slash(&object)).as_deref(),
            Some("objects/internal/c/libqb/src/qbs.o")
        );
        assert_eq!(
            name("internal/c/libqb/include/qbs.h").as_deref(),
            Some("internal/c/libqb/include/qbs.h")
        );
        assert_eq!(name(&slash(&d.path().join("elsewhere.o"))), None);
        // A program's own file, in its build folder inside the copy (OpenSpec change `build-path-spaces`).
        let own = libqb.join("build/programs/0123/c/qbx.cpp");
        std::fs::create_dir_all(own.parent().unwrap()).unwrap();
        std::fs::write(&own, "1").unwrap();
        assert_eq!(name("build/programs/0123/c/qbx.cpp"), None);
    }

    #[test]
    fn the_programs_flags_go_to_its_own_objects() {
        let mk = program_makefile(Platform::Windows, Platform::Windows, Path::new("x/libqb"), false, false);
        assert!(
            mk.ends_with(
                "$(QB_QBX_OBJ) $(QBX_PCH_GCH) $(PATH_INTERNAL_TEMP)/embedded.o: private CXXFLAGS += -fwrapv \
                 -mno-incremental-linker-compatible \"-Ix/libqb/internal/c\"\nCXXLIBS += -Wl,--no-insert-timestamp\n"
            ),
            "{mk}"
        );
        assert!(
            program_makefile(Platform::Windows, Platform::Windows, Path::new("x/libqb"), true, false)
                .contains("private CXXFLAGS += -O2 -fwrapv ")
        );
        let unix = "$(QB_QBX_OBJ) $(QBX_PCH_GCH) $(PATH_INTERNAL_TEMP)/embedded.o: private CXXFLAGS += -fwrapv \"-Ix/libqb/internal/c\"\n";
        let apple = "$(QB_QBX_OBJ) $(QBX_PCH_GCH) $(PATH_INTERNAL_TEMP)/embedded.o: CXXFLAGS += -fwrapv \"-Ix/libqb/internal/c\"\n";
        let mk = |platform, host| program_makefile(platform, host, Path::new("x/libqb"), false, false);
        assert!(mk(Platform::Linux, Platform::Linux).ends_with(unix));
        assert!(mk(Platform::Wasm, Platform::Linux).ends_with(unix));
        // Apple's GNU make 3.81 has no `private`, for the wasm target too (task 8.4 of `m8-macos`).
        assert!(mk(Platform::MacOs, Platform::MacOs).ends_with(apple));
        assert!(mk(Platform::Wasm, Platform::MacOs).ends_with(apple));
    }

    /// A copy of libqb whose path has a space, as under `%LOCALAPPDATA%\Programs\QB64Rust IDE` or a user folder
    /// named `John Smith`, reaches the compiler as one argument: unquoted, clang took `IDE/…/internal/c` as a source
    /// file and every build failed (found by the IDE's installer trial, 2026-12-21).
    #[test]
    fn a_libqb_path_with_a_space_is_quoted() {
        let libqb = Path::new("C:/Users/John Smith/qb64rust/libqb");
        for platform in [Platform::Windows, Platform::Linux, Platform::MacOs] {
            let mk = program_makefile(platform, platform, libqb, false, false);
            assert!(
                mk.contains("\"-IC:/Users/John Smith/qb64rust/libqb/internal/c\""),
                "{mk}"
            );
        }
        let inputs = libqb_inputs_makefile(libqb, Path::new("C:/Users/John Smith/out/qbx.d"));
        assert!(
            inputs.contains("\"-IC:/Users/John Smith/qb64rust/libqb/internal/c\""),
            "{inputs}"
        );
        assert!(inputs.contains("-MF \"C:/Users/John Smith/out/qbx.d\""), "{inputs}");
    }

    /// The precompiled header's key: the same for the same makefile and macro flags in any order, whatever the
    /// other flags; another for another makefile or another macro flag (OpenSpec change `qbx-precompiled-header`).
    #[test]
    fn qbx_pch_key_follows_the_makefile_and_the_macro_flags() {
        let mk = program_makefile(Platform::Windows, Platform::Windows, Path::new("x/libqb"), false, false);
        let o2 = program_makefile(Platform::Windows, Platform::Windows, Path::new("x/libqb"), true, false);
        let key = qbx_pch_key(&mk, &["DEP_GL=y", "DEP_DRAW=y", "DEP_SOCKETS=y"]);
        assert_eq!(key.len(), 16);
        assert_eq!(key, qbx_pch_key(&mk, &["DEP_SOCKETS=y", "DEP_GL=y"]));
        assert_eq!(key, qbx_pch_key(&mk, &["DEP_SOCKETS=y", "DEP_TOSTR=y", "DEP_GL=y"]));
        assert_ne!(key, qbx_pch_key(&o2, &["DEP_GL=y", "DEP_SOCKETS=y"]));
        assert_ne!(key, qbx_pch_key(&mk, &["DEP_GL=y"]));
        for flag in QBX_PCH_FLAGS {
            assert_ne!(
                qbx_pch_key(&mk, &[]),
                qbx_pch_key(&mk, &[&format!("{flag}=y")]),
                "{flag}"
            );
        }
        let folder = ObjectsFolder {
            path: PathBuf::from("copy/build/windows-0"),
            stamp: String::new(),
        };
        let header = qbx_pch_header(&folder, &mk, &["DEP_GL=y"]);
        assert_eq!(
            slash(&header),
            format!(
                "copy/build/windows-0/internal/c/qbx-pch/{}/qbx-pch.h",
                qbx_pch_key(&mk, &["DEP_GL=y"])
            )
        );
    }

    /// The variables a line of a makefile assigns to whose names hold `FLAGS` (`CXXFLAGS += …`, `$(X): private
    /// QBX_CXXFLAGS += …`), and the make flags (`DEP_*`) named on the line or in the conditionals around it.
    fn flags_assignments(text: &str) -> Vec<(usize, String, Vec<String>)> {
        /// The `DEP_*` names in `line`.
        fn deps(line: &str) -> Vec<String> {
            line.match_indices("DEP_")
                .map(|(i, _)| {
                    line[i..]
                        .chars()
                        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                        .collect()
                })
                .collect()
        }
        let mut open: Vec<Vec<String>> = Vec::new();
        let mut out = Vec::new();
        for (n, raw) in text.lines().enumerate() {
            let line = raw.split('#').next().unwrap_or("").trim();
            let word = line.split_whitespace().next().unwrap_or("");
            match word {
                "ifeq" | "ifneq" | "ifdef" | "ifndef" => open.push(deps(line)),
                // `else ifneq …` shares the first condition's `endif`, so it takes its place.
                "else" => {
                    if let Some(top) = open.last_mut() {
                        top.extend(deps(line));
                    }
                }
                "endif" => {
                    open.pop();
                }
                _ => {}
            }
            let Some(eq) = line.find('=') else { continue };
            let left = line[..eq].trim_end_matches(['+', ':', '?']).trim_end();
            let name = left.rsplit([' ', '\t', ':']).next().unwrap_or("").trim();
            if name.contains("FLAGS") && !word.starts_with("if") {
                let mut named: Vec<String> = open.iter().flatten().cloned().collect();
                named.extend(deps(line));
                out.push((n + 1, name.to_string(), named));
            }
        }
        out
    }

    /// The make flags whose macros reach `qbx.cpp` are [`QBX_PCH_FLAGS`]: in the `Makefile` and every `build.mk`, a
    /// variable of flags is changed under no other `DEP_*` flag. Another such flag would need a precompiled header
    /// of its own, and without it in the key a build would use one made with the wrong macros, which clang does
    /// without a word.
    #[test]
    fn pch_flags_are_the_ones_that_add_macros() {
        let sample = "ifneq ($(filter y,$(DEP_GL)),)\n\tCXXFLAGS += -DDEPENDENCY_GL\nendif\n\
                      ifneq ($(filter y,$(DEP_NEW)),)\n\tEXE_LIBS += x\n\tCXXFLAGS += -DNEW\nendif\n";
        let found = flags_assignments(sample);
        assert_eq!(found.len(), 2, "{found:?}");
        assert_eq!(found[1], (6, "CXXFLAGS".to_string(), vec!["DEP_NEW".to_string()]));
        let libqb = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../libqb");
        let mut files = vec![libqb.join("Makefile")];
        fn walk(dir: &Path, files: &mut Vec<PathBuf>) {
            for e in std::fs::read_dir(dir).expect("libqb's folder").flatten() {
                let p = e.path();
                if p.is_dir() {
                    walk(&p, files);
                } else if e.file_name() == "build.mk" {
                    files.push(p);
                }
            }
        }
        walk(&libqb.join("internal/c"), &mut files);
        assert!(files.len() > 5, "{files:?}");
        let mut wrong = Vec::new();
        let mut seen = std::collections::BTreeSet::new();
        for file in &files {
            #[expect(clippy::disallowed_methods, reason = "libqb's makefiles, not BASIC source")]
            let text = std::fs::read_to_string(file).expect("a makefile");
            for (line, name, named) in flags_assignments(&text) {
                seen.extend(named.iter().cloned());
                for dep in named.iter().filter(|d| !QBX_PCH_FLAGS.contains(&d.as_str())) {
                    wrong.push(format!("{}:{line}: {name} under {dep}", file.display()));
                }
            }
        }
        assert!(wrong.is_empty(), "add these flags to QBX_PCH_FLAGS: {wrong:#?}");
        // The walk found the flags it guards: each of the list's adds a macro somewhere.
        let listed: std::collections::BTreeSet<String> = QBX_PCH_FLAGS.iter().map(|f| f.to_string()).collect();
        assert_eq!(seen, listed);
    }

    /// libqb includes no C++ stream or locale header (spec `compiler/pipeline`, "A program links no C++ stream or
    /// locale code"; OpenSpec change `libqb-without-streams`, design D6): each would bring the C++ library's locale
    /// code into programs again. Two files may: `qb64rust-qbx.h`, for the C++ of a program's `DECLARE LIBRARY`, and
    /// `qb64rust-file.h`, on Linux alone.
    #[test]
    fn libqb_includes_no_stream_header() {
        const BANNED: [&str; 9] = [
            "iostream", "fstream", "sstream", "iomanip", "locale", "codecvt", "istream", "ostream", "ios",
        ];
        fn walk(dir: &Path, files: &mut Vec<PathBuf>) {
            for e in std::fs::read_dir(dir).expect("libqb's folder").flatten() {
                let p = e.path();
                if p.is_dir() {
                    walk(&p, files);
                } else if matches!(p.extension().and_then(|x| x.to_str()), Some("cpp" | "h" | "hpp" | "mm")) {
                    files.push(p);
                }
            }
        }
        // The header of a line such as `#    include <locale>`.
        fn included(line: &str) -> Option<&str> {
            let rest = line
                .trim_start()
                .strip_prefix('#')?
                .trim_start()
                .strip_prefix("include")?;
            rest.trim_start().strip_prefix('<')?.split('>').next()
        }
        assert_eq!(included("  #    include  <locale> // x"), Some("locale"));
        assert_eq!(included("#include \"qbs.h\""), None);
        let mut files = Vec::new();
        walk(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../libqb/internal/c"),
            &mut files,
        );
        assert!(files.len() > 100, "{} files", files.len());
        let mut wrong = Vec::new();
        let may = ["libqb/include/qb64rust-qbx.h", "libqb/include/qb64rust-file.h"];
        for file in files.iter().filter(|f| !may.iter().any(|m| f.ends_with(m))) {
            let bytes = std::fs::read(file).expect("a file of libqb");
            #[expect(clippy::disallowed_methods, reason = "libqb's C++, not BASIC source")]
            let text = String::from_utf8_lossy(&bytes);
            for (i, line) in text.lines().enumerate() {
                if let Some(header) = included(line).filter(|h| BANNED.contains(h)) {
                    wrong.push(format!("{}:{}: <{header}>", file.display(), i + 1));
                }
            }
        }
        assert!(
            wrong.is_empty(),
            "use the C library or qb64rust-file.h in place of these: {wrong:#?}"
        );
    }

    /// A debug build: `-g`, and never `-O2`, even with `OptimizeCppProgram` (design D1 of `m5-debug-build-symbols`).
    #[test]
    fn a_debug_build_has_g_and_no_optimisation() {
        for optimize in [false, true] {
            let mk = program_makefile(
                Platform::Windows,
                Platform::Windows,
                Path::new("x/libqb"),
                optimize,
                true,
            );
            assert!(mk.contains("private CXXFLAGS += -g -fwrapv "), "{mk}");
            assert!(!mk.contains("-O2"), "{mk}");
        }
        let mk = |platform, debug| program_makefile(platform, platform, Path::new("x/libqb"), false, debug);
        assert!(mk(Platform::MacOs, true).contains("CXXFLAGS += -g -fno-global-isel -fwrapv "));
        assert!(!mk(Platform::MacOs, false).contains("isel"));
        assert!(!mk(Platform::Linux, true).contains("isel"));
    }

    /// A cache entry that is used again gets a new modification time, so the runner's limit keeps it.
    #[test]
    fn touch_marks_an_entry_as_used() {
        let d = tempfile::tempdir().unwrap();
        let entry = d.path().join("k.exe");
        std::fs::write(&entry, b"x").unwrap();
        let old = std::time::SystemTime::now() - std::time::Duration::from_secs(86_400);
        std::fs::File::options()
            .write(true)
            .open(&entry)
            .unwrap()
            .set_modified(old)
            .unwrap();
        touch(&entry);
        let now = std::fs::metadata(&entry).unwrap().modified().unwrap();
        assert!(now > old + std::time::Duration::from_secs(3_600));
        assert_eq!(std::fs::read(&entry).unwrap(), b"x");
    }

    #[test]
    fn dsym_beside_the_executable() {
        assert_eq!(dsym_path(Path::new("out/hello")), PathBuf::from("out/hello.dSYM"));
        assert_eq!(
            dsym_path(Path::new("a.b/hello.bin")),
            PathBuf::from("a.b/hello.bin.dSYM")
        );
    }

    /// A debug build and an unstripped one each have keys of their own.
    #[test]
    fn build_key_follows_debug_and_strip() {
        let d = tempfile::tempdir().unwrap();
        let key = |settings: &Settings| build_key(&one_root(d.path()), d.path(), settings);
        let plain = key(&Settings::default());
        let debug = key(&Settings {
            debug: true,
            ..Settings::default()
        });
        let kept = key(&Settings {
            keep_symbols: true,
            ..Settings::default()
        });
        assert_ne!(plain, debug);
        assert_ne!(plain, kept);
        assert_ne!(debug, kept);
    }

    /// The key follows libqb's sources and headers in the copy, and not what a build writes there: a libqb object or
    /// archive (`studies\archive\34` §2.2), nor the `qbx.o` and `qbx<N>.cpp` a `qb64pe.exe` compile would write.
    /// Rewritten with another length, so the stamp changes whatever the clock's resolution.
    #[test]
    fn build_key_leaves_out_what_builds_write() {
        let d = tempfile::tempdir().unwrap();
        let roots = two_roots(d.path());
        let c = roots.libqb.join("internal/c");
        let libqb = c.join("libqb/src");
        std::fs::create_dir_all(&libqb).unwrap();
        let written = [
            c.join("qbx.o"),
            c.join("qbx2.cpp"),
            libqb.join("qbs.o"),
            c.join("libqb_make_000.o"),
            c.join("parts/video/font/temp/a.a"),
        ];
        let sources = [c.join("qbx.cpp"), libqb.join("qbs.cpp"), c.join("libqb.h")];
        for p in written.iter().chain(&sources) {
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, "1").unwrap();
        }
        let key = || build_key(&roots, d.path(), &Settings::default());
        let first = key();
        for p in &written {
            std::fs::write(p, "22").unwrap();
            assert_eq!(first, key(), "{}", p.display());
        }
        std::fs::remove_file(&written[0]).unwrap();
        assert_eq!(first, key());
        for p in &sources {
            let before = key();
            std::fs::write(p, "333").unwrap();
            assert_ne!(before, key(), "{}", p.display());
        }
        // A new source file is a new input too.
        let before = key();
        std::fs::write(libqb.join("new.cpp"), "1").unwrap();
        assert_ne!(before, key());
    }

    /// Of a QB64pe folder, the key follows the toolchain's executables only: not libqb's sources there, its objects,
    /// its `qbx.cpp` nor the settings `qb64pe.exe` rewrites, none of which a build reads (design D4 of `libqb-copy`).
    #[test]
    fn build_key_reads_only_the_clones_toolchain() {
        let d = tempfile::tempdir().unwrap();
        let clone = d.path().join("clone");
        let clone_c = clone.join("internal/c");
        let roots = Roots {
            toolchain: Found::in_folder(clone_c.join("c_compiler"), Source::Clone, Platform::Windows),
            qb64pe: Some(clone.clone()),
            ..two_roots(d.path())
        };
        let gcc = clone_c.join("c_compiler/bin/gcc.exe");
        let others = [
            clone_c.join("qbx.cpp"),
            clone_c.join("libqb/src/qbs.cpp"),
            clone_c.join("libqb_make_000.o"),
            clone.join("Makefile"),
            clone.join("settings/config.ini"),
        ];
        for p in others.iter().chain([&gcc]) {
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, "1").unwrap();
        }
        let key = || build_key(&roots, d.path(), &Settings::default());
        let first = key();
        for p in &others {
            std::fs::write(p, "22").unwrap();
            assert_eq!(first, key(), "{}", p.display());
        }
        std::fs::write(&gcc, "22").unwrap();
        assert_ne!(first, key());
    }

    /// The same rule as the runner's `written_by_builds` (`tools\legacy_tests\test_run_legacy_tests.py`,
    /// `test_what_a_copy_of_the_clone_leaves_out`), less the folders `stamp_tree` does not enter.
    #[test]
    fn written_by_builds_is_the_runners() {
        assert!(written_by_builds(false, "qbs.o"));
        assert!(written_by_builds(true, "qbx2.cpp"));
        assert!(written_by_builds(true, "qbx.o"));
        assert!(written_by_builds(false, "libqb.a"));
        assert!(!written_by_builds(true, "qbx.cpp"));
        assert!(!written_by_builds(true, "libqb.cpp"));
        assert!(!written_by_builds(false, "qbx2.cpp"));
    }

    /// `-p` removes the copy's build folder with its folders of objects and its memo, and what an earlier version
    /// wrote under `internal/c` and at the top, and keeps the sources, the toolchain's folder and the rest (spec
    /// `compiler/cli`, "qb64pe's -p").
    #[test]
    fn purge_objects_removes_what_builds_wrote() {
        let d = tempfile::tempdir().unwrap();
        let libqb = d.path();
        let c = libqb.join("internal/c");
        let parts = c.join("parts/core");
        let compiler = c.join("c_compiler/lib");
        for dir in [&parts, &compiler] {
            std::fs::create_dir_all(dir).unwrap();
        }
        let built = [c.join("libqb_make_000.o"), parts.join("core.a"), parts.join("x.o.tmp")];
        let kept = [
            c.join("qbx.cpp"),
            c.join("libqb.cpp"),
            parts.join("core.cpp"),
            compiler.join("crt.o"),
            libqb.join("Makefile"),
        ];
        for f in built.iter().chain(&kept) {
            std::fs::write(f, b"x").unwrap();
        }
        std::fs::write(libqb.join(OBJECTS_STAMP), b"stamp").unwrap();
        std::fs::write(libqb.join(LIBQB_MEMO), b"memo").unwrap();
        let build = libqb.join(BUILD_FOLDER);
        for key in ["windows-1", "wasm-2"] {
            let obj = build.join(key).join("internal/c/libqb/src");
            std::fs::create_dir_all(&obj).unwrap();
            std::fs::write(obj.join("qbs.o"), b"x").unwrap();
            std::fs::write(build.join(key).join(OBJECTS_STAMP), b"stamp").unwrap();
        }
        std::fs::write(build.join(LIBQB_MEMO), b"memo").unwrap();
        purge_objects(libqb).unwrap();
        assert!(!build.exists());
        assert!(!libqb.join(OBJECTS_STAMP).exists() && !libqb.join(LIBQB_MEMO).exists());
        for f in &built {
            assert!(!f.exists(), "{}", f.display());
        }
        for f in &kept {
            assert!(f.exists(), "{}", f.display());
        }
        // Nothing to remove the second time.
        purge_objects(libqb).unwrap();
    }

    /// `-p` refuses a QB64pe folder, such as the reference clone, and removes nothing there.
    #[test]
    fn purge_objects_refuses_a_qb64pe_folder() {
        let d = tempfile::tempdir().unwrap();
        let root = d.path();
        let c = root.join("internal/c");
        std::fs::create_dir_all(&c).unwrap();
        std::fs::create_dir_all(root.join("source")).unwrap();
        std::fs::write(root.join("source/qb64pe.bas"), b"x").unwrap();
        let object = c.join("libqb_make_000.o");
        std::fs::write(&object, b"x").unwrap();
        std::fs::write(root.join(OBJECTS_STAMP), b"stamp").unwrap();
        let e = purge_objects(root).unwrap_err();
        assert!(e.contains("is a QB64pe folder"), "{e}");
        assert!(object.exists() && root.join(OBJECTS_STAMP).exists());
    }

    fn program_settings(console: bool, window: bool, icon: bool) -> qb64rust_ir::Settings {
        qb64rust_ir::Settings {
            console,
            window,
            window_hidden: false,
            asserts: false,
            resize: qb64rust_ir::Resize::Off,
            runtime_parts: icon.then_some(qb64rust_ir::RuntimePart::Icon).into_iter().collect(),
            compile_stamp: false,
            exe_icon: false,
            version_info: None,
            error_location: false,
            errors_end: false,
            source_order: false,
            fixes: qb64rust_base::fixes::Fixes::OFF,
        }
    }

    /// The flags of the four programs whose old-compiler builds were read (design D3 of `m2-console-screenhide`,
    /// its table): `$CONSOLE:ONLY`, alone or with `$CONSOLE` (one set of settings); `$CONSOLE`; `$CONSOLE` with
    /// `_ICON`.
    #[test]
    fn make_flags_are_the_old_compilers() {
        assert_eq!(
            make_flags(&program_settings(true, false, false)),
            ["DEP_CONSOLE_ONLY=y", "DEP_CONSOLE=y"]
        );
        assert_eq!(make_flags(&program_settings(true, true, false)), ["DEP_CONSOLE=y"]);
        assert_eq!(
            make_flags(&program_settings(true, true, true)),
            ["DEP_ICON=y", "DEP_CONSOLE=y"]
        );
    }

    /// A program with neither `$CONSOLE` nor `$CONSOLE:ONLY`, with or without `$SCREENHIDE`: no flag, so the
    /// clone's `Makefile` links the libqb with the window and `-mwindows` (design D1 of `m3-window-output`, its
    /// two rows; `$SCREENHIDE` is a global of the program, not a flag).
    #[test]
    fn a_program_without_a_console_has_no_make_flag() {
        let shown = program_settings(false, true, false);
        let hidden = qb64rust_ir::Settings {
            window_hidden: true,
            ..program_settings(false, true, false)
        };
        assert!(make_flags(&shown).is_empty());
        assert!(make_flags(&hidden).is_empty());
    }

    /// Two builds that differ only in the program's flags do not share an executable (spec `compiler/pipeline`,
    /// "The build follows the program"): the fragments of a program with and without a window can be equal.
    #[test]
    fn build_key_follows_the_program_flags() {
        let d = tempfile::tempdir().unwrap();
        let key = |s: &qb64rust_ir::Settings| {
            let settings = Settings {
                flags: make_flags(s),
                ..Settings::default()
            };
            build_key(&one_root(d.path()), d.path(), &settings)
        };
        let only = key(&program_settings(true, false, false));
        let window = key(&program_settings(true, true, false));
        let icon = key(&program_settings(true, true, true));
        assert_ne!(only, window);
        assert_ne!(window, icon);
        assert_eq!(window, key(&program_settings(true, true, false)));
        // A program with sound is built against another libqb than the same program without.
        assert_ne!(only, key(&with_audio(program_settings(true, false, false))));
    }

    /// The icon files of a kept build folder: those of an earlier build are in no key of a program without
    /// `$EXEICON`; a read-only icon is copied without that attribute, so the next build replaces the copy.
    #[test]
    fn icon_files_of_a_kept_build_folder() {
        let d = tempfile::tempdir().unwrap();
        let build = d.path().join("build");
        let key = |flags: Vec<&'static str>| {
            let settings = Settings {
                flags,
                ..Settings::default()
            };
            build_key(&one_root(d.path()), &build, &settings)
        };
        let (plain, with_icon) = (key(vec![]), key(vec![ICON_RC_FLAG]));
        let icon = d.path().join("game.ico");
        std::fs::write(&icon, "first").unwrap();
        let mut read_only = std::fs::metadata(&icon).unwrap().permissions();
        read_only.set_readonly(true);
        std::fs::set_permissions(&icon, read_only).unwrap();
        write_resources(&build, Some(&icon), None, "game.exe").unwrap();
        write_resources(&build, Some(&icon), None, "game.exe").unwrap();
        assert_eq!(std::fs::read(build.join("temp/icon.ico")).unwrap(), b"first");
        assert_eq!(plain, key(vec![]));
        assert_ne!(with_icon, key(vec![ICON_RC_FLAG]));
        // So that the folder can be removed.
        let mut writable = std::fs::metadata(&icon).unwrap().permissions();
        #[expect(clippy::permissions_set_readonly_false, reason = "a scratch file of the test")]
        writable.set_readonly(false);
        std::fs::set_permissions(&icon, writable).unwrap();
    }

    /// `$EXEICON`: the flag of the icon resource follows the console's and comes before the audio part's
    /// (`qb64pe.bas` 13717–13721; design D5 of `m3-sound`). The statement the line becomes is `_ICON`, so the icon
    /// part of the runtime is there too.
    #[test]
    fn make_flags_of_a_program_with_an_exe_icon() {
        let icon = |mut s: qb64rust_ir::Settings| {
            s.exe_icon = true;
            s
        };
        assert_eq!(
            make_flags(&icon(program_settings(true, false, true))),
            ["DEP_CONSOLE_ONLY=y", "DEP_ICON=y", "DEP_CONSOLE=y", "DEP_ICON_RC=y"]
        );
        assert_eq!(
            make_flags(&icon(with_audio(program_settings(false, true, true)))),
            ["DEP_ICON=y", "DEP_ICON_RC=y", "DEP_AUDIO_MINIAUDIO=y"]
        );
    }

    /// The icon's bytes are part of the key: a changed icon is another executable (spec `compiler/pipeline`, "A
    /// changed icon"). That a build without an icon has the key it had before there were icons is
    /// `icon_files_of_a_kept_build_folder`'s to check.
    #[test]
    fn build_key_follows_the_icon() {
        let d = tempfile::tempdir().unwrap();
        let icon = d.path().join("game.ico");
        let with_icon = Settings {
            flags: vec![ICON_RC_FLAG],
            ..Settings::default()
        };
        let key = || build_key(&one_root(d.path()), d.path(), &with_icon);
        let none = key();
        std::fs::write(&icon, [0, 0, 1, 0, 1]).unwrap();
        write_resources(d.path(), Some(&icon), None, "game.exe").unwrap();
        let first = key();
        assert_ne!(none, first);
        assert_eq!(first, key());
        std::fs::write(&icon, [0, 0, 1, 0, 2]).unwrap();
        write_resources(d.path(), Some(&icon), None, "game.exe").unwrap();
        assert_ne!(first, key());
        assert_eq!(
            std::fs::read(d.path().join("temp/icon.rc")).unwrap(),
            b"0 ICON \"icon.ico\"\n"
        );
    }

    /// The bytes of a library file and of a header are part of the key (spec `compiler/pipeline`, "A changed
    /// header"); a program without them keeps its key.
    #[test]
    fn build_key_follows_the_libraries_and_headers() {
        let d = tempfile::tempdir().unwrap();
        let (lib, header) = (d.path().join("v.a"), d.path().join("v.h"));
        std::fs::write(&lib, "a").unwrap();
        std::fs::write(&header, "int f(void);").unwrap();
        let none = build_key(&one_root(d.path()), d.path(), &Settings::default());
        let with = Settings {
            libraries: vec![lib.clone()],
            headers: vec![header.clone()],
            ..Settings::default()
        };
        let key = || build_key(&one_root(d.path()), d.path(), &with);
        let first = key();
        assert_ne!(none, first);
        assert_eq!(first, key());
        std::fs::write(&header, "int f(int);").unwrap();
        let second = key();
        assert_ne!(first, second);
        std::fs::write(&lib, "b").unwrap();
        assert_ne!(second, key());
    }

    /// The program's half of the key (`--print-build-inputs`, design D1 of `testing-reset`): the same for the same
    /// build, another for a changed fragment, make flag, resource or library, and untouched by libqb's copy, which
    /// the test runner hashes by content itself.
    #[test]
    fn program_inputs_key_follows_the_program_not_libqb() {
        let d = tempfile::tempdir().unwrap();
        let build = d.path().join("build");
        let libqb = d.path().join("libqb");
        std::fs::create_dir_all(build.join("temp")).unwrap();
        std::fs::create_dir_all(libqb.join("internal/c")).unwrap();
        std::fs::write(build.join("temp/main.txt"), "int main;").unwrap();
        std::fs::write(libqb.join("internal/c/qbx.cpp"), "one").unwrap();
        let roots = Roots {
            emsdk: None,
            libqb: libqb.clone(),
            ..one_root(d.path())
        };
        let key = |s: &Settings| program_inputs_key(&roots, &build, s);
        let plain = Settings::default();
        let first = key(&plain);
        assert_eq!(first, key(&plain));
        let whole = build_key(&roots, &build, &plain);
        std::fs::write(libqb.join("internal/c/qbx.cpp"), "two").unwrap();
        assert_eq!(first, key(&plain));
        assert_ne!(whole, build_key(&roots, &build, &plain));
        std::fs::write(build.join("temp/main.txt"), "int main2;").unwrap();
        let fragment = key(&plain);
        assert_ne!(first, fragment);
        let console = Settings {
            flags: vec!["DEP_CONSOLE_ONLY=y"],
            ..Settings::default()
        };
        assert_ne!(fragment, key(&console));
        let icon = d.path().join("game.ico");
        std::fs::write(&icon, [0, 0, 1, 0, 1]).unwrap();
        write_resources(&build, Some(&icon), None, "game.exe").unwrap();
        let with_icon = Settings {
            flags: vec![ICON_RC_FLAG],
            ..Settings::default()
        };
        let icon_key = key(&with_icon);
        std::fs::write(&icon, [0, 0, 1, 0, 2]).unwrap();
        write_resources(&build, Some(&icon), None, "game.exe").unwrap();
        assert_ne!(icon_key, key(&with_icon));
        let lib = d.path().join("v.a");
        std::fs::write(&lib, "a").unwrap();
        let with_lib = Settings {
            libraries: vec![lib.clone()],
            ..Settings::default()
        };
        let lib_key = key(&with_lib);
        assert_ne!(fragment, lib_key);
        std::fs::write(&lib, "b").unwrap();
        assert_ne!(lib_key, key(&with_lib));
    }

    /// The libraries come after the extra link flags, as `qb64pe` adds them; a path with a space is quoted.
    #[test]
    fn libraries_on_the_link_command() {
        let s = Settings {
            extra_link: "screen_state.o".to_string(),
            libraries: vec![PathBuf::from("libs\\v.a"), PathBuf::from("my libs\\w.o")],
            ..Settings::default()
        };
        assert_eq!(
            libs_extra(Path::new("no-such-clone"), &s),
            "screen_state.o libs/v.a \"my libs/w.o\""
        );
        assert_eq!(libs_extra(Path::new("no-such-clone"), &Settings::default()), "");
    }

    fn with_audio(mut s: qb64rust_ir::Settings) -> qb64rust_ir::Settings {
        s.runtime_parts.insert(qb64rust_ir::RuntimePart::Audio);
        s
    }

    /// `SUB _GL` needs the OpenGL part; its flag is the old compiler's first (`qb64pe.bas` 13706; design D4 of
    /// `m4-sub-gl`).
    #[test]
    fn the_opengl_flag_is_first() {
        let mut s = program_settings(true, false, false);
        s.runtime_parts
            .extend([qb64rust_ir::RuntimePart::Gl, qb64rust_ir::RuntimePart::ImageCodec]);
        assert_eq!(
            make_flags(&s),
            ["DEP_GL=y", "DEP_IMAGE_CODEC=y", "DEP_CONSOLE_ONLY=y", "DEP_CONSOLE=y"]
        );
    }

    /// `LPRINT` needs the printer part; its flag stands after `DEP_CONSOLE_ONLY=y` and before `DEP_ICON=y`, as
    /// the old compiler orders them (`qb64pe.bas` 13707–13711; design D8 of `m3-console-files`).
    #[test]
    fn the_printer_flag() {
        let mut s = program_settings(true, false, true);
        s.runtime_parts.insert(qb64rust_ir::RuntimePart::Printer);
        assert_eq!(
            make_flags(&s),
            ["DEP_CONSOLE_ONLY=y", "DEP_PRINTER=y", "DEP_ICON=y", "DEP_CONSOLE=y"]
        );
    }

    /// `SOUND` and `PLAY` need libqb's audio part; its flag is the old compiler's last (`qb64pe.bas` 13721; design
    /// D3 of `m3-sound`). A program with only `BEEP` has no runtime part and so the flags of any program.
    #[test]
    fn make_flags_of_a_program_with_sound() {
        assert_eq!(
            make_flags(&with_audio(program_settings(false, true, false))),
            ["DEP_AUDIO_MINIAUDIO=y"]
        );
        assert_eq!(
            make_flags(&with_audio(program_settings(true, false, false))),
            ["DEP_CONSOLE_ONLY=y", "DEP_CONSOLE=y", "DEP_AUDIO_MINIAUDIO=y"]
        );
        assert_eq!(
            make_flags(&with_audio(program_settings(true, true, true))),
            ["DEP_ICON=y", "DEP_CONSOLE=y", "DEP_AUDIO_MINIAUDIO=y"]
        );
        assert!(make_flags(&program_settings(false, true, false)).is_empty());
    }

    /// The image codec, FreeType and the screen image, in the old compiler's order (`qb64pe.bas` 13707–13713),
    /// as the six builds of task 1.2 of `m3-images-fonts-mouse` gave them: `_LOADIMAGE`, `_LOADFONT`,
    /// `_SCREENIMAGE` (which names only its own part: the `Makefile` adds the codec), and all three with
    /// `$CONSOLE:ONLY`.
    #[test]
    fn make_flags_of_images_and_fonts() {
        use qb64rust_ir::RuntimePart::{Font, ImageCodec, ScreenImage};
        let with = |console: bool, window: bool, parts: &[qb64rust_ir::RuntimePart]| {
            let mut s = program_settings(console, window, false);
            s.runtime_parts.extend(parts.iter().copied());
            make_flags(&s)
        };
        assert_eq!(with(false, true, &[ImageCodec]), ["DEP_IMAGE_CODEC=y"]);
        assert_eq!(with(false, true, &[Font]), ["DEP_FONT=y"]);
        assert_eq!(with(false, true, &[ScreenImage]), ["DEP_SCREENIMAGE=y"]);
        assert_eq!(
            with(true, false, &[Font, ScreenImage, ImageCodec]),
            [
                "DEP_IMAGE_CODEC=y",
                "DEP_CONSOLE_ONLY=y",
                "DEP_SCREENIMAGE=y",
                "DEP_FONT=y",
                "DEP_CONSOLE=y"
            ]
        );
        // Beside the printer and the icon.
        let mut s = program_settings(true, true, true);
        s.runtime_parts
            .extend([ImageCodec, Font, qb64rust_ir::RuntimePart::Printer]);
        assert_eq!(
            make_flags(&s),
            [
                "DEP_IMAGE_CODEC=y",
                "DEP_PRINTER=y",
                "DEP_ICON=y",
                "DEP_FONT=y",
                "DEP_CONSOLE=y"
            ]
        );
    }

    /// A value of the version resource is part of the key: a changed one is another executable (spec
    /// `compiler/pipeline`, "A changed value"); `$VERSIONINFO` alone sets the flag of the resource script.
    #[test]
    fn build_key_follows_the_version_info() {
        let d = tempfile::tempdir().unwrap();
        let mut s = program_settings(true, false, false);
        s.version_info = Some(qb64rust_ir::VersionInfo::default());
        assert_eq!(make_flags(&s), ["DEP_CONSOLE_ONLY=y", "DEP_CONSOLE=y", "DEP_ICON_RC=y"]);
        let settings = Settings {
            flags: make_flags(&s),
            ..Settings::default()
        };
        let key = |product: &[u8]| {
            let mut v = qb64rust_ir::VersionInfo::default();
            v.strings[qb64rust_ir::VersionInfo::PRODUCT_NAME] = product.to_vec();
            write_resources(d.path(), None, Some(&v), "game.exe").unwrap();
            build_key(&one_root(d.path()), d.path(), &settings)
        };
        let first = key(b"first");
        assert_eq!(first, key(b"first"));
        assert_ne!(first, key(b"second"));
        // An icon alone into the same kept folder: the earlier build's header and manifest are gone, so the key is
        // that of a fresh folder.
        let icon = d.path().join("game.ico");
        std::fs::write(&icon, [0, 0, 1, 0, 1]).unwrap();
        let icon_only = |build: &Path| {
            write_resources(build, Some(&icon), None, "game.exe").unwrap();
            build_key(&one_root(d.path()), build, &settings)
        };
        let kept = icon_only(d.path());
        assert!(!d.path().join("temp/manifest.h").exists());
        assert!(!d.path().join("temp/game.exe.manifest").exists());
        let fresh = d.path().join("fresh");
        assert_eq!(kept, icon_only(&fresh));
    }

    /// The data-processing part stands after `DEP_FONT=y` and before `DEP_CONSOLE=y`, `DEP_ICON_RC=y` and the
    /// audio, as the old compiler orders them (`qb64pe.bas` 13706–13721; design D4 of `m3-asserts-debug-zlib`).
    #[test]
    fn make_flags_of_the_data_processing_part() {
        use qb64rust_ir::RuntimePart::{Audio, DataProcessing, Font};
        let mut s = program_settings(true, false, false);
        s.runtime_parts.insert(DataProcessing);
        assert_eq!(make_flags(&s), ["DEP_CONSOLE_ONLY=y", "DEP_ZLIB=y", "DEP_CONSOLE=y"]);
        let mut s = program_settings(true, true, true);
        s.exe_icon = true;
        s.runtime_parts.extend([DataProcessing, Font, Audio]);
        assert_eq!(
            make_flags(&s),
            [
                "DEP_ICON=y",
                "DEP_FONT=y",
                "DEP_ZLIB=y",
                "DEP_CONSOLE=y",
                "DEP_ICON_RC=y",
                "DEP_AUDIO_MINIAUDIO=y"
            ]
        );
        let mut s = program_settings(false, true, false);
        s.runtime_parts.insert(DataProcessing);
        assert_eq!(make_flags(&s), ["DEP_ZLIB=y"]);
    }

    /// The device-input part stands after `DEP_FONT=y` and before `DEP_ZLIB=y`, as the old compiler orders them
    /// (`qb64pe.bas` 13714; design D4 of `m4-devices-continue-paths`). Its build of `console_only/devices` links
    /// `game_controller.a`.
    #[test]
    fn make_flags_of_the_device_input_part() {
        use qb64rust_ir::RuntimePart::{DataProcessing, DeviceInput, Font};
        let mut s = program_settings(true, false, false);
        s.runtime_parts.insert(DeviceInput);
        assert_eq!(
            make_flags(&s),
            ["DEP_CONSOLE_ONLY=y", "DEP_DEVICEINPUT=y", "DEP_CONSOLE=y"]
        );
        let mut s = program_settings(false, true, false);
        s.runtime_parts.extend([DeviceInput, Font, DataProcessing]);
        assert_eq!(make_flags(&s), ["DEP_FONT=y", "DEP_DEVICEINPUT=y", "DEP_ZLIB=y"]);
    }

    /// The parts of [`OWN_PARTS`] (`PRINT USING`, the x86 emulator, `DRAW`, ...) are ours to leave out, so their
    /// flags stand after all of the old compiler's, in that table's order; a program without them asks for none.
    #[test]
    fn make_flags_of_print_using_and_call_absolute() {
        use qb64rust_ir::RuntimePart::{Audio, CallAbsolute, Colors, Draw, GraphicsGetPut, PrintUsing, PutImage};
        let mut s = program_settings(false, true, false);
        s.runtime_parts.extend([PutImage, GraphicsGetPut]);
        assert_eq!(make_flags(&s), ["DEP_GRAPHICS_GET_PUT=y", "DEP_PUTIMAGE=y"]);
        let mut s = program_settings(false, true, false);
        s.runtime_parts.extend([Colors, PutImage]);
        assert_eq!(make_flags(&s), ["DEP_PUTIMAGE=y", "DEP_COLORS=y"]);
        let mut s = program_settings(false, true, false);
        s.runtime_parts.extend([Draw, Audio]);
        assert_eq!(make_flags(&s), ["DEP_AUDIO_MINIAUDIO=y", "DEP_DRAW=y"]);
        let mut s = program_settings(false, true, false);
        s.runtime_parts.extend([GraphicsGetPut, Draw]);
        assert_eq!(make_flags(&s), ["DEP_DRAW=y", "DEP_GRAPHICS_GET_PUT=y"]);
        use qb64rust_ir::RuntimePart::{ArrayCopy, Environ, Graphics, HexOctBin, NumberBytes, ToStr};
        let mut s = program_settings(false, true, false);
        s.runtime_parts
            .extend([Environ, ToStr, HexOctBin, NumberBytes, ArrayCopy, Graphics, Colors]);
        assert_eq!(
            make_flags(&s),
            [
                "DEP_COLORS=y",
                "DEP_GRAPHICS=y",
                "DEP_ARRAY_COPY=y",
                "DEP_MK_CV=y",
                "DEP_HEX_OCT_BIN=y",
                "DEP_TOSTR=y",
                "DEP_ENVIRON=y"
            ]
        );
        let mut s = program_settings(true, false, false);
        s.runtime_parts.insert(PrintUsing);
        assert_eq!(
            make_flags(&s),
            ["DEP_CONSOLE_ONLY=y", "DEP_CONSOLE=y", "DEP_PRINT_USING=y"]
        );
        let mut s = program_settings(false, true, false);
        s.runtime_parts.extend([CallAbsolute, PrintUsing, Audio]);
        assert_eq!(
            make_flags(&s),
            ["DEP_AUDIO_MINIAUDIO=y", "DEP_PRINT_USING=y", "DEP_CALL_ABSOLUTE=y"]
        );
    }

    /// The embed part stands after `DEP_ZLIB=y` and before `DEP_CONSOLE=y`, as the old compiler orders them
    /// (`qb64pe.bas` 13715–13717; design D3 of `m3-network-embed`).
    #[test]
    fn make_flags_of_the_embed_part() {
        use qb64rust_ir::RuntimePart::{DataProcessing, Embed};
        let mut s = program_settings(true, false, false);
        s.runtime_parts.insert(Embed);
        assert_eq!(make_flags(&s), ["DEP_CONSOLE_ONLY=y", "DEP_EMBED=y", "DEP_CONSOLE=y"]);
        s.runtime_parts.insert(DataProcessing);
        assert_eq!(
            make_flags(&s),
            ["DEP_CONSOLE_ONLY=y", "DEP_ZLIB=y", "DEP_EMBED=y", "DEP_CONSOLE=y"]
        );
    }

    /// `embedded.cpp` holds each used file's bytes as they are: an empty file has no array and gives an empty
    /// string, every byte value is written, a file of 33 bytes ends with a short line; a program without a used file
    /// gets no `embedded.cpp`, and one an earlier build left is removed (design D3 and D4 of `m3-network-embed`).
    #[test]
    fn embedded_files_in_the_build() {
        let all: Vec<u8> = (0..=255).collect();
        let odd: Vec<u8> = (b'A'..=b'Z').chain(b'a'..=b'g').collect();
        let files = [
            ("Empty".to_string(), Vec::new()),
            ("all256".to_string(), all),
            ("odd".to_string(), odd.clone()),
        ];
        let text = embedded_cpp(&files);
        assert!(text.starts_with("#include <stdint.h>\n#include <string.h>\n#include \"common.h\"\n"));
        assert!(!text.contains("embed_Empty"));
        assert!(
            text.contains("if (qbs_equal(handle, qbs_new_txt(\"Empty\"))) {qbs *data = qbs_new(0, 1); return data;}")
        );
        assert!(text.contains("static const uint8_t embed_all256[] = {\n    0x00,0x01,"));
        assert!(text.contains("0xFE,0xFF,\n};"));
        assert!(text.contains("memcpy(data->chr, embed_all256, 256); return data;}"));
        // 33 bytes: two lines of 16 and one of 1.
        assert!(text.contains("    0x67,\n};"));
        assert!(text.contains("memcpy(data->chr, embed_odd, 33);"));
        assert!(text.ends_with("    return qbs_new_txt(\"\");\n}\n"));
        assert_eq!(odd.len(), 33);

        let d = tempfile::tempdir().unwrap();
        write_embedded(d.path(), &files).unwrap();
        let path = d.path().join("temp/embedded.cpp");
        assert_eq!(std::fs::read(&path).unwrap(), text.as_bytes());
        write_embedded(d.path(), &[]).unwrap();
        assert!(!path.exists());
        write_embedded(d.path(), &[]).unwrap();
    }

    /// The sockets part is two flags after `DEP_CONSOLE_ONLY=y` and before `DEP_PRINTER=y`, as the old compiler
    /// orders them (`qb64pe.bas` 13709; design D5 of `m3-network-embed`).
    #[test]
    fn make_flags_of_the_sockets_part() {
        use qb64rust_ir::RuntimePart::{DataProcessing, ImageCodec, Printer, Sockets};
        let mut s = program_settings(true, false, false);
        s.runtime_parts.insert(Sockets);
        assert_eq!(
            make_flags(&s),
            ["DEP_CONSOLE_ONLY=y", "DEP_SOCKETS=y", "DEP_HTTP=y", "DEP_CONSOLE=y"]
        );
        let mut s = program_settings(false, true, false);
        s.runtime_parts.extend([Sockets, ImageCodec, Printer, DataProcessing]);
        assert_eq!(
            make_flags(&s),
            [
                "DEP_IMAGE_CODEC=y",
                "DEP_SOCKETS=y",
                "DEP_HTTP=y",
                "DEP_PRINTER=y",
                "DEP_ZLIB=y"
            ]
        );
    }

    /// The page of a window program (OpenSpec change `wasm-window`): its script, its name as the title, both
    /// escaped, and the canvas libqb's full screen names.
    #[test]
    fn wasm_page_names_its_script() {
        let page = wasm_page("game.js", false);
        assert!(page.contains("<title>game</title>"), "{page}");
        assert!(page.contains("<script src=\"game.js\"></script>"), "{page}");
        assert!(page.contains("<canvas id=\"canvas\""), "{page}");
        // The canvas fits the browser window, keeping its shape (spec `compiler/wasm-target`, "The canvas fits the
        // browser window").
        assert!(page.contains("max-width: 100vw; max-height: 100vh;"), "{page}");
        assert!(page.contains("var Module = window.Module || {};"), "{page}");
        // A page built with `-o` has no step for a host without the headers (spec `compiler/wasm-target`, "A page
        // on a host without the headers").
        assert!(!page.contains("serviceWorker"), "{page}");
        let odd = wasm_page("a&b<c>.js", false);
        assert!(odd.contains("<title>a&amp;b&lt;c&gt;</title>"), "{odd}");
        assert!(odd.contains("src=\"a&amp;b&lt;c&gt;.js\""), "{odd}");
        // The program's folder and its data file (design D11), as strings of the script with no `<`.
        assert!(page.contains("const folder = \"/\" + \"game\";"), "{page}");
        assert!(page.contains("fetch(\"game.data\")"), "{page}");
        assert!(odd.contains("\"/\" + \"a_b_c_\""), "{odd}");
        assert!(odd.contains("fetch(\"a&b\\u003cc>.data\")"), "{odd}");
    }

    /// The page of a web folder (OpenSpec change `wasm-publish`, design D2): it loads the program only when it is
    /// cross-origin isolated, else registers the worker and reloads once, and says why when it cannot start.
    #[test]
    fn wasm_page_of_a_web_folder() {
        let page = wasm_page("game.js", true);
        assert!(!page.contains("<script src="), "{page}");
        for part in [
            "if (window.crossOriginIsolated) {",
            "program.src = \"game.js\";",
            ".register(\"qb64rust-sw.js\")",
            "location.reload();",
            "sessionStorage.getItem(flag)",
            "Cross-Origin-Opener-Policy: same-origin and Cross-Origin-Embedder-Policy: require-corp",
            "not as a file. On your own machine: qb64rust serve",
        ] {
            assert!(page.contains(part), "{part}: {page}");
        }
        // No placeholder is left, in either page.
        for page in [&page, &wasm_page("game.js", false)] {
            for left in ["{start}", "{script}", "{script_js}", "{title}", "{folder}", "{data}"] {
                assert!(!page.contains(left), "{left}");
            }
        }
        let odd = wasm_page("a&b<c>.js", true);
        assert!(odd.contains("program.src = \"a&b\\u003cc>.js\";"), "{odd}");
    }

    /// The headers file and the worker of a web folder (spec `compiler/wasm-target`, "The headers file" and "A page
    /// on a host without the headers").
    #[test]
    fn wasm_web_folder_files() {
        assert_eq!(
            WASM_HEADERS.lines().collect::<Vec<_>>(),
            [
                "/*",
                "  Cross-Origin-Opener-Policy: same-origin",
                "  Cross-Origin-Embedder-Policy: require-corp"
            ]
        );
        for header in [
            "\"Cross-Origin-Opener-Policy\", \"same-origin\"",
            "\"Cross-Origin-Embedder-Policy\", \"require-corp\"",
        ] {
            assert!(WASM_WORKER.contains(header), "{header}");
        }
        assert_eq!(web_folder(Path::new("out/build/game.js")), Path::new("out/build/web"));
    }

    /// The page's data file (design D11 of `wasm-window`): the first line, the JSON line, then the bytes in order.
    #[test]
    fn wasm_data_lists_then_holds_the_files() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("a.txt"), b"abc").unwrap();
        std::fs::write(dir.path().join("b.bin"), b"").unwrap();
        let files = vec![
            ("a.txt".to_string(), dir.path().join("a.txt")),
            ("data/b.bin".to_string(), dir.path().join("b.bin")),
        ];
        let data = wasm_data(&files).unwrap();
        assert!(data.starts_with(WASM_DATA_MAGIC));
        let rest = &data[WASM_DATA_MAGIC.len()..];
        let end = rest.iter().position(|&b| b == b'\n').unwrap();
        let list: serde_json::Value = serde_json::from_slice(&rest[..end]).unwrap();
        assert_eq!(list[0]["path"], "a.txt");
        assert_eq!(list[0]["size"], 3);
        // FNV-1a of 64 bits of "abc".
        assert_eq!(list[0]["hash"], "e71fa2190541574b");
        assert_eq!(list[1]["path"], "data/b.bin");
        assert_eq!(list[1]["hash"], "cbf29ce484222325");
        assert_eq!(&rest[end + 1..], b"abc");
        assert!(wasm_data(&[("x".to_string(), dir.path().join("missing"))]).is_err());
    }
}
