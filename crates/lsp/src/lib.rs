//! The language server, `qb64rust lsp` (OpenSpec change `m2-language-server`, spec `editor/language-server`): syntax
//! errors as the user types, the outline, folding ranges and go to definition for procedures and labels, from the
//! parser alone; the request `qb64rust/check`, which runs the whole front end (`extension-diagnostics`); and
//! formatting of a document or a range as `qb64rust -y` lays it out (`m5b-formatter`); hover, references, rename,
//! completion and the definition of any name from the semantic index, built once per text (`m5b-language-features`).
//! The front end after the parse, the formatter and the index are given by the driver as [`Hooks`], so this crate
//! depends on `syntax`, `base` and the built-in table only and never on `sema` (design D1 of `m2-language-server`,
//! D2 of `extension-diagnostics`, D5 of `m5b-formatter`, D1 of `m5b-language-features`).

pub mod analysis;
mod closing;
mod completion;
pub mod definition;
pub mod encoding;
mod encoding_tables;
pub mod folding;
// Written by `tools\reference\reference.py render`, which owns its layout.
#[rustfmt::skip]
mod help_table;
mod hover;
pub mod index;
pub mod links;
pub mod moved_files;
pub mod owner;
pub mod rename;
pub mod selection;
mod server;
pub mod signature;
pub mod symbols;
pub mod tokens;
pub mod uri;
mod walk;

pub use server::{CHECK, DEBOUNCE, DOCUMENT_ENCODING, HELP_PAGE, capabilities, format_settings, serve};

use lsp_server::Connection;
use qb64rust_base::layout::{Rewritable, Settings};
use qb64rust_base::{Diagnostics, FileId, SourceMap};
use qb64rust_syntax::ParsedProgram;
use std::path::{Path, PathBuf};

/// The front end after the parse, for a check: every diagnostic the CLI reports for the program parsed into the
/// map, the parse's included (`qb64rust_driver::check_for_server`). The path is the main file's on disk, for the
/// checks that read the disk; none for a document that is not a file. The last is the compiler root, under which
/// those checks look for a relative `$EXEICON` or `$EMBED` name too.
pub type Check = fn(&SourceMap, &ParsedProgram, Option<&Path>, &Path) -> Diagnostics;

/// The formatter, for a formatting request (OpenSpec change `m5b-formatter`, design D5): the file named by the
/// [`FileId`] (the document's, which may be an included file of the program: design D4 of `include-file-program`)
/// of the program parsed into the map laid out as `qb64rust -y` lays it out with the settings, or the diagnostics
/// of the front end when the parser reports an error (`qb64rust_driver::format_for_server`). The paths as for
/// [`Check`]. The `bool` is true for a code action's edit: the two rewrite settings given then win over the settings
/// file's (design D8 of `format-statement-lines`).
pub type Format =
    fn(&SourceMap, &ParsedProgram, Option<&Path>, &Path, &Settings, bool, FileId) -> Result<Formatted, Diagnostics>;

/// What the formatter gives a formatting request.
#[derive(Clone, Debug, Default)]
pub struct Formatted {
    /// For each line of the file, its output lines without their line ends: one, unless a rewrite setting cuts it
    /// (OpenSpec change `format-statement-lines`, design D8).
    pub lines: Vec<Vec<Vec<u8>>>,
    /// The settings the file was laid out with: the client's, under the `[format]` table of the settings file.
    pub settings: Settings,
    /// The diagnostics of the check. With an error the program is incomplete and the rewrites do nothing (design D7).
    pub diagnostics: Diagnostics,
}

/// What the rewrites can do to each line of a file of the program parsed into the map, from the parse alone (OpenSpec
/// change `format-statement-lines`, design D8; `qb64rust_format::rewritable`): for the code actions.
pub type Rewritables = fn(&SourceMap, &ParsedProgram, FileId) -> Vec<Rewritable>;

/// The semantic index, for hover, references, rename, completion and the wider definition (OpenSpec change
/// `m5b-language-features`, design D1): every symbol the front end resolved in the program parsed into the map, with
/// its hover text and scope, and the first error (`qb64rust_driver::index_for_server`). The paths as for [`Check`].
pub type Index = fn(&SourceMap, &ParsedProgram, Option<&Path>, &Path) -> index::SymbolIndex;

/// The main program the settings file names for a document on disk (OpenSpec change `include-file-program`, design
/// D7): the `[project]` table's `main` of the nearest `qb64rust.toml`, when that file exists
/// (`qb64rust_driver::fixes::main_of`).
pub type MainOf = fn(&Path) -> Option<PathBuf>;

/// Whether the editor leaves a document on disk alone: a pattern of the settings file's `[project]` `exclude`
/// matches it, for files in another dialect (`qb64rust_driver::settings::excluded`). Such a document gets no
/// diagnostics, no formatting edits and no code actions, and a rename that would change it is refused.
pub type Excluded = fn(&Path) -> bool;

/// What a settings file gives the files in its folder and below it, after its edition (OpenSpec change
/// `edition-next`, design D4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Defaults {
    /// The settings file's folder.
    pub folder: PathBuf,
    /// `[project]` `encoding` (OpenSpec change `utf8-source`, design D2).
    pub encoding: Option<qb64rust_base::SourceEncoding>,
    /// `[extensions]` (OpenSpec change `extensions-switch-enum`, design D2).
    pub extensions: qb64rust_base::extensions::Extensions,
    /// Declared variables (the program is checked as if it began with `OPTION _EXPLICIT`), and whether an unused label is
    /// an error.
    pub strict: qb64rust_base::edition::Strict,
    /// `[project]` `strings`, what the program's strings hold (OpenSpec change `utf8-strings`, design D2).
    pub strings: Option<qb64rust_base::StringEncoding>,
    /// The `[dependencies]` table as a build finds them, never fetched (OpenSpec change `project-dependencies`,
    /// design D5 and D6).
    pub dependencies: Vec<qb64rust_syntax::Dependency>,
}

/// The [`Defaults`] of the settings file nearest a main file on disk (`qb64rust_driver::settings::
/// project_defaults`). `None` when there is no usable settings file.
pub type ProjectDefaults = fn(&Path) -> Option<Defaults>;

/// [`ProjectDefaults`]'s stand-in for a server without a settings file.
pub fn no_project_defaults(_: &Path) -> Option<Defaults> {
    None
}

/// The front end the driver hands the server: the check, the formatter, the index, the settings file's main
/// program, whether a document is excluded, and what the rewrites can do, so that this crate needs no `sema`.
#[derive(Clone, Copy)]
pub struct Hooks {
    pub check: Check,
    pub format: Format,
    pub index: Index,
    pub main_of: MainOf,
    pub excluded: Excluded,
    pub rewritable: Rewritables,
    pub project_defaults: ProjectDefaults,
}

/// Runs the server over stdin and stdout until `exit`. Call it on a thread with [`qb64rust_base::STACK_SIZE`] of
/// stack: the walks over the trees recurse.
pub fn run_stdio(default_root: PathBuf, hooks: Hooks) -> Result<(), String> {
    let (conn, io) = Connection::stdio();
    serve(conn, default_root, hooks)?;
    io.join().map_err(|e| e.to_string())
}
