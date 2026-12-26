//! Files, byte positions and diagnostics shared by every compiler stage.
//!
//! Source text is bytes (design D2): nothing here assumes UTF-8. A position is a file and a byte offset; columns
//! are 1-based byte columns, which equal character columns under CP437.

use std::fmt;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

pub mod cp437;
pub mod edition;
pub mod extensions;
pub mod fixes;
pub mod layout;
mod old_wording;
pub mod platform;
pub use old_wording::old_wording;
/// For `qb64rust --old-wording-keys`, which gives the table's script its keys and forms.
pub use old_wording::{CODES as OLD_WORDING_CODES, forms as old_wording_forms, key_with as old_wording_key};
pub use platform::{Platform, host_path};

/// The largest source file, in bytes: offsets are `u32`. A caller that reads a file checks this before handing
/// the bytes to any stage; every count derived from one file (lines, tokens, names) then fits a `u32`.
pub const MAX_SOURCE_LEN: usize = u32::MAX as usize;

/// Stack size of the threads the compiler and the language server run on. Every stage walks the tree recursively;
/// the parser's limits (blocks nested 200 deep, expressions 1,000 levels) keep that bounded, and this leaves room
/// for both at once in a debug build (a debug build needs about 4 KiB per expression level; the main thread has
/// 1 MiB on Windows).
pub const STACK_SIZE: usize = 64 * 1024 * 1024;

/// A length, offset or index that fits a `u32` because it is bounded by [`MAX_SOURCE_LEN`] (or by a table of
/// fewer entries). Panics otherwise: that is a compiler bug, not an error in the program.
pub fn to_u32(n: usize) -> u32 {
    u32::try_from(n).expect("count bounded by MAX_SOURCE_LEN")
}

/// Index of a file in a [`SourceMap`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FileId(pub u32);

/// A byte range `start..end` in one file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Span {
    pub file: FileId,
    pub start: u32,
    pub end: u32,
}

impl Span {
    pub fn new(file: FileId, start: u32, end: u32) -> Span {
        debug_assert!(start <= end);
        Span { file, start, end }
    }

    pub fn len(&self) -> u32 {
        self.end - self.start
    }

    pub fn is_empty(&self) -> bool {
        self.start == self.end
    }

    /// The smallest span covering both (same file).
    pub fn cover(self, other: Span) -> Span {
        debug_assert_eq!(self.file, other.file);
        Span::new(self.file, self.start.min(other.start), self.end.max(other.end))
    }
}

/// One source file: its name as given (used in diagnostics and `#line`), its bytes and its line starts. The bytes
/// are shared, so the parser can hold one file's bytes while a loader adds another file to the [`SourceMap`].
pub struct SourceFile {
    pub name: String,
    pub bytes: Arc<[u8]>,
    line_starts: Vec<u32>,
    /// The encoding the program's settings file gives this file, when the file is in its folder or below it
    /// (OpenSpec change `utf8-source`, design D2). The file's own `'$ENCODING` line goes over it.
    pub project_encoding: Option<SourceEncoding>,
    /// The language extensions the program's settings file turns on for this file, when the file is in its folder
    /// or below it (OpenSpec change `extensions-switch-enum`, design D2). The file's own `$EXTENSIONS` lines go
    /// over it.
    pub project_extensions: extensions::Extensions,
}

/// How the text of a source file's strings is read (OpenSpec change `utf8-source`): as code page 437 bytes, as
/// they are, or as UTF-8 characters, each stored as its code page 437 byte ([`cp437::text_of`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SourceEncoding {
    Cp437,
    Utf8,
}

/// What a program's strings hold, chosen once for the whole program (OpenSpec change `utf8-strings`, design D2):
/// code page 437 text, the default and what QB64pe's strings hold, or UTF-8 text.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum StringEncoding {
    #[default]
    Cp437,
    Utf8,
}

impl SourceFile {
    /// Panics if `bytes` is longer than [`MAX_SOURCE_LEN`].
    pub fn new(name: impl Into<String>, bytes: Vec<u8>) -> SourceFile {
        assert!(bytes.len() <= MAX_SOURCE_LEN, "source file larger than MAX_SOURCE_LEN");
        let line_starts = line_starts(&bytes);
        SourceFile {
            name: name.into(),
            bytes: bytes.into(),
            line_starts,
            project_encoding: None,
            project_extensions: extensions::Extensions::OFF,
        }
    }

    /// 1-based line and 1-based byte column of an offset. An offset at the end of the file is on the last line
    /// (or on a new, empty line after a final line end).
    pub fn line_col(&self, offset: u32) -> (u32, u32) {
        let line = match self.line_starts.binary_search(&offset) {
            Ok(i) => i,
            Err(i) => i - 1,
        };
        (to_u32(line) + 1, offset - self.line_starts[line] + 1)
    }

    pub fn line_count(&self) -> u32 {
        to_u32(self.line_starts.len())
    }

    /// The bytes of a 0-based line without its line end, as an offset range; `None` past the last line.
    pub fn line_content(&self, line: u32) -> Option<(u32, u32)> {
        let start = *self.line_starts.get(line as usize)?;
        let mut end = self
            .line_starts
            .get(line as usize + 1)
            .copied()
            .unwrap_or(to_u32(self.bytes.len()));
        if end > start && self.bytes[end as usize - 1] == b'\n' {
            end -= 1;
        }
        if end > start && self.bytes[end as usize - 1] == b'\r' {
            end -= 1;
        }
        Some((start, end))
    }
}

/// Offsets of line starts. CR LF, LF and a lone CR each end a line (as `lineformat$` in the old compiler).
fn line_starts(bytes: &[u8]) -> Vec<u32> {
    let mut starts = vec![0];
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'\r' if bytes.get(i + 1) == Some(&b'\n') => {
                i += 2;
                starts.push(to_u32(i));
            }
            b'\r' | b'\n' => {
                i += 1;
                starts.push(to_u32(i));
            }
            _ => i += 1,
        }
    }
    starts
}

/// All files of one compilation.
#[derive(Default)]
pub struct SourceMap {
    files: Vec<SourceFile>,
    /// What the program's strings hold, set before the parse (OpenSpec change `utf8-strings`, design D2).
    strings: StringEncoding,
}

impl SourceMap {
    pub fn new() -> SourceMap {
        SourceMap::default()
    }

    /// What the program's strings hold; code page 437 until [`SourceMap::set_strings`] says otherwise.
    pub fn strings(&self) -> StringEncoding {
        self.strings
    }

    /// Sets [`SourceMap::strings`].
    pub fn set_strings(&mut self, strings: StringEncoding) {
        self.strings = strings;
    }

    pub fn add(&mut self, name: impl Into<String>, bytes: Vec<u8>) -> FileId {
        self.files.push(SourceFile::new(name, bytes));
        FileId(to_u32(self.files.len() - 1))
    }

    pub fn file(&self, id: FileId) -> &SourceFile {
        &self.files[id.0 as usize]
    }

    /// [`SourceFile::project_encoding`] of `id`; `None` too for a file the map does not hold.
    pub fn project_encoding(&self, id: FileId) -> Option<SourceEncoding> {
        self.files.get(id.0 as usize)?.project_encoding
    }

    /// Sets [`SourceFile::project_encoding`].
    pub fn set_project_encoding(&mut self, id: FileId, encoding: Option<SourceEncoding>) {
        self.files[id.0 as usize].project_encoding = encoding;
    }

    /// [`SourceFile::project_extensions`] of `id`; none on for a file the map does not hold.
    pub fn project_extensions(&self, id: FileId) -> extensions::Extensions {
        self.files
            .get(id.0 as usize)
            .map_or(extensions::Extensions::OFF, |f| f.project_extensions)
    }

    /// Sets [`SourceFile::project_extensions`].
    pub fn set_project_extensions(&mut self, id: FileId, extensions: extensions::Extensions) {
        self.files[id.0 as usize].project_extensions = extensions;
    }

    /// Every file, with its id, in the order they were added.
    pub fn files(&self) -> impl Iterator<Item = (FileId, &SourceFile)> {
        self.files.iter().enumerate().map(|(i, f)| (FileId(to_u32(i)), f))
    }

    /// The bytes a span covers.
    pub fn text(&self, span: Span) -> &[u8] {
        &self.file(span.file).bytes[span.start as usize..span.end as usize]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
}

impl fmt::Display for Severity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Severity::Error => "error",
            Severity::Warning => "warning",
        })
    }
}

/// A message about a span of source. Messages are plain ASCII; any source bytes quoted in them are shown as
/// written when printable ASCII and as `\xNN` otherwise (see [`show_bytes`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic {
    pub severity: Severity,
    pub span: Span,
    pub message: String,
    /// The program may well be correct: it uses a construct this compiler does not handle yet (spec
    /// `compiler/pipeline`). The message names the construct without saying "not supported yet"; the renderer
    /// adds that.
    pub unsupported: bool,
    /// The lint's name for a lint warning (spec `compiler/lints`, "Codes"); `None` for every other diagnostic.
    /// The CLI does not print it; the language server passes it to the editor.
    pub code: Option<&'static str>,
}

/// QB64pe's warning at `$DEBUG`, given with `-w`. The language server publishes a hint of its own in its place, since
/// the editor's debugger needs no `$DEBUG`.
pub const DEBUG_ONLY_IN_IDE: &str = "$DEBUG features only work from the IDE";

impl Diagnostic {
    /// Whether this is the warning at `$DEBUG` ([`DEBUG_ONLY_IN_IDE`]).
    pub fn is_debug_warning(&self) -> bool {
        self.severity == Severity::Warning && self.message == DEBUG_ONLY_IN_IDE
    }

    pub fn error(span: Span, message: impl Into<String>) -> Diagnostic {
        Diagnostic {
            severity: Severity::Error,
            span,
            message: message.into(),
            unsupported: false,
            code: None,
        }
    }

    /// A lint warning with its code (spec `compiler/lints`).
    pub fn lint(span: Span, code: &'static str, message: impl Into<String>) -> Diagnostic {
        Diagnostic {
            code: Some(code),
            ..Diagnostic::warning(span, message)
        }
    }

    /// An error marked "not supported yet".
    pub fn unsupported(span: Span, message: impl Into<String>) -> Diagnostic {
        Diagnostic {
            unsupported: true,
            ..Diagnostic::error(span, message)
        }
    }

    /// A warning: shown only on request, never counted, never stops a build (spec `compiler/cli`).
    pub fn warning(span: Span, message: impl Into<String>) -> Diagnostic {
        Diagnostic {
            severity: Severity::Warning,
            ..Diagnostic::error(span, message)
        }
    }

    /// An error in the program, not a construct the compiler does not handle yet.
    pub fn is_real_error(&self) -> bool {
        self.severity == Severity::Error && !self.unsupported
    }

    /// `<file>:<line>:<column>: error: <message>`, or `...: error: not supported yet: <message>` when marked
    /// (spec `compiler/cli`). A real error whose wording the old compiler's differs from has a second line,
    /// `<file>:<line>:<column>: note: QB64pe: <its wording>` ([`old_wording`]).
    pub fn render(&self, map: &SourceMap) -> String {
        let file = map.file(self.span.file);
        let (line, col) = file.line_col(self.span.start);
        let mark = if self.unsupported { "not supported yet: " } else { "" };
        let mut out = format!(
            "{}:{}:{}: {}: {mark}{}",
            file.name, line, col, self.severity, self.message
        );
        if let Some(old) = self.old_wording() {
            out.push_str(&format!("\n{}:{}:{}: note: QB64pe: {old}", file.name, line, col));
        }
        out
    }

    /// The old compiler's wording of this error, for a real error the table of recorded output holds
    /// (`m3-old-wording-notes`).
    pub fn old_wording(&self) -> Option<String> {
        if self.is_real_error() {
            old_wording(&self.message)
        } else {
            None
        }
    }
}

/// Maximum number of errors reported per run (design D4).
pub const MAX_ERRORS: usize = 100;

/// The cap in force: [`MAX_ERRORS`] unless [`lift_error_cap`] was called.
static ERROR_CAP: AtomicUsize = AtomicUsize::new(MAX_ERRORS);

/// Removes the error cap for the rest of the process. Only for `qb64rust --report`, which counts every error of
/// every program (a compile run and the language server keep the cap); never called in a test process, whose
/// other tests rely on the cap.
pub fn lift_error_cap() {
    ERROR_CAP.store(usize::MAX, Ordering::Relaxed);
}

/// Collects diagnostics, stopping at [`MAX_ERRORS`] errors with a final "too many errors".
#[derive(Clone, Default, Debug)]
pub struct Diagnostics {
    list: Vec<Diagnostic>,
    errors: usize,
    unsupported: usize,
    capped: bool,
}

impl Diagnostics {
    pub fn new() -> Diagnostics {
        Diagnostics::default()
    }

    pub fn push(&mut self, d: Diagnostic) {
        if self.capped {
            return;
        }
        if d.severity == Severity::Error {
            if self.errors == ERROR_CAP.load(Ordering::Relaxed) {
                self.capped = true;
                self.list.push(Diagnostic::error(d.span, "too many errors; stopping"));
                return;
            }
            self.errors += 1;
            if d.unsupported {
                self.unsupported += 1;
            }
        }
        self.list.push(d);
    }

    pub fn error(&mut self, span: Span, message: impl Into<String>) {
        self.push(Diagnostic::error(span, message));
    }

    /// An error marked "not supported yet"; `message` names the construct.
    pub fn unsupported(&mut self, span: Span, message: impl Into<String>) {
        self.push(Diagnostic::unsupported(span, message));
    }

    pub fn warning(&mut self, span: Span, message: impl Into<String>) {
        self.push(Diagnostic::warning(span, message));
    }

    /// The errors, without the warnings.
    pub fn errors(&self) -> impl Iterator<Item = &Diagnostic> {
        self.list.iter().filter(|d| d.severity == Severity::Error)
    }

    pub fn has_errors(&self) -> bool {
        self.errors > 0
    }

    pub fn error_count(&self) -> usize {
        self.errors
    }

    /// How many of the errors are marked "not supported yet".
    pub fn unsupported_count(&self) -> usize {
        self.unsupported
    }

    /// Whether any error is an error in the program, not a construct not handled yet.
    pub fn has_real_errors(&self) -> bool {
        self.errors > self.unsupported
    }

    /// The summary line: `1 error`, `3 errors`, `3 errors (2 not supported yet)` (spec `compiler/cli`).
    pub fn summary(&self) -> String {
        let n = self.errors;
        let s = if n == 1 { "" } else { "s" };
        match self.unsupported {
            0 => format!("{n} error{s}"),
            m => format!("{n} error{s} ({m} not supported yet)"),
        }
    }

    pub fn is_capped(&self) -> bool {
        self.capped
    }

    pub fn list(&self) -> &[Diagnostic] {
        &self.list
    }

    pub fn extend(&mut self, other: Diagnostics) {
        for d in other.list {
            self.push(d);
        }
    }

    /// Drops each lint warning whose code `off` names (spec `compiler/lints`, "Lints table of the settings file").
    /// Only lint warnings carry a code, so the counts of errors stay as they are.
    pub fn drop_lints(&mut self, off: impl Fn(&str) -> bool) {
        self.list.retain(|d| d.code.is_none_or(|c| !off(c)));
    }
}

/// Source bytes for a message: printable ASCII as is, anything else as `\xNN`.
pub fn show_bytes(bytes: &[u8]) -> String {
    let mut s = String::new();
    for &b in bytes {
        if (0x20..0x7f).contains(&b) {
            s.push(b as char);
        } else {
            s.push_str(&format!("\\x{b:02X}"));
        }
    }
    s
}

/// A procedure's name as a call stack shows it, the same in a runtime error's message and in the debugger:
/// `SUB show` or `FUNCTION twice&`, the name as its header line `line` declares it. When the line does not start
/// with the keyword, or is not known, the name is `name` (the compiler's: upper case, no suffix). A module's
/// procedure has more parts in `name` than in its header (`Words.TIDY` for `FUNCTION Tidy$`): the parts in front
/// are taken from `name`, which spells the module as its `MODULE` line does (`FUNCTION Words.Tidy$`; OpenSpec
/// change `modules`, design D4).
pub fn declared_procedure_name(function: bool, name: &str, line: Option<&str>) -> String {
    let keyword = if function { "FUNCTION" } else { "SUB" };
    let declared = line.and_then(|text| {
        let rest = text.trim_start();
        let word = rest.get(..keyword.len())?;
        if !word.eq_ignore_ascii_case(keyword) {
            return None;
        }
        let name: String = rest[keyword.len()..]
            .trim_start()
            .chars()
            .take_while(|c| !c.is_whitespace() && *c != '(' && *c != '\'')
            .collect();
        (!name.is_empty()).then_some(name)
    });
    let shown = match declared {
        Some(d) => {
            let extra = name.split('.').count().saturating_sub(d.split('.').count());
            match name.match_indices('.').nth(extra.wrapping_sub(1)) {
                Some((dot, _)) if extra > 0 => format!("{}{d}", &name[..=dot]),
                _ => d,
            }
        }
        None => name.to_string(),
    };
    format!("{keyword} {shown}")
}

/// A JSON string: `s` quoted, with `"`, `\` and the control characters escaped (the debug symbol file, the JSON
/// lines of `qb64rust test`).
pub fn json_string(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if u32::from(c) < 0x20 => out.push_str(&format!("\\u{:04x}", u32::from(c))),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn procedure_names_as_declared() {
        let name = declared_procedure_name;
        assert_eq!(name(false, "TWICE", Some("  sub Twice (n AS LONG)")), "SUB Twice");
        assert_eq!(name(false, "FLAG_X", Some("SUB flag_x 'the flag")), "SUB flag_x");
        assert_eq!(name(false, "TWICE", None), "SUB TWICE");
        assert_eq!(name(false, "TWICE", Some("DECLARE SUB twice")), "SUB TWICE");
        assert_eq!(name(true, "TWICE", Some("FUNCTION twice& (n&)")), "FUNCTION twice&");
        // A module's procedure: its module's name as the `MODULE` line spells it, then the header's.
        assert_eq!(
            name(true, "Words.TIDY", Some("FUNCTION Tidy$ (s$)")),
            "FUNCTION Words.Tidy$"
        );
        assert_eq!(name(false, "Words.A.B", Some("SUB a.b")), "SUB Words.a.b");
        assert_eq!(name(false, "A.B", Some("SUB a.b")), "SUB a.b");
    }

    /// Only the lint warnings `off` names go; a warning without a code and the errors stay, with their count.
    #[test]
    fn drop_lints_keeps_the_rest() {
        let at = Span::new(FileId(0), 0, 0);
        let mut d = Diagnostics::new();
        d.push(Diagnostic::lint(at, "unused-label", "label"));
        d.push(Diagnostic::lint(at, "used-once", "once"));
        d.warning(at, "no code");
        d.error(at, "an error");
        d.drop_lints(|code| code == "unused-label");
        let left: Vec<_> = d.list().iter().map(|x| x.message.as_str()).collect();
        assert_eq!(left, ["once", "no code", "an error"]);
        assert_eq!(d.error_count(), 1);
    }

    #[test]
    fn json_string_escapes() {
        assert_eq!(json_string("a\"b\\c\n\u{1}é"), "\"a\\\"b\\\\c\\u000a\\u0001é\"");
    }

    fn lc(text: &[u8], offset: u32) -> (u32, u32) {
        SourceFile::new("t.bas", text.to_vec()).line_col(offset)
    }

    #[test]
    fn line_ends_lf() {
        let t = b"ab\ncd\n";
        assert_eq!(lc(t, 0), (1, 1));
        assert_eq!(lc(t, 2), (1, 3));
        assert_eq!(lc(t, 3), (2, 1));
        assert_eq!(lc(t, 4), (2, 2));
        assert_eq!(lc(t, 6), (3, 1)); // end of file after a final line end
    }

    #[test]
    fn line_ends_crlf() {
        let t = b"ab\r\ncd";
        assert_eq!(lc(t, 2), (1, 3)); // the CR
        assert_eq!(lc(t, 3), (1, 4)); // the LF belongs to line 1
        assert_eq!(lc(t, 4), (2, 1));
        assert_eq!(lc(t, 6), (2, 3)); // end of file without a final line end
    }

    #[test]
    fn line_ends_lone_cr() {
        let t = b"a\rb\r\rc";
        assert_eq!(lc(t, 2), (2, 1));
        assert_eq!(lc(t, 4), (3, 1));
        assert_eq!(lc(t, 5), (4, 1));
        assert_eq!(lc(t, 6), (4, 2));
    }

    #[test]
    fn mixed_line_ends_and_empty_file() {
        let f = SourceFile::new("t.bas", b"a\r\nb\nc\rd".to_vec());
        assert_eq!(f.line_count(), 4);
        assert_eq!(f.line_col(7), (4, 1));
        assert_eq!(f.line_col(8), (4, 2));
        assert_eq!(lc(b"", 0), (1, 1));
    }

    #[test]
    fn line_content_without_line_end() {
        let f = SourceFile::new("t.bas", b"ab\r\ncd\nx\r\r".to_vec());
        assert_eq!(f.line_content(0), Some((0, 2)));
        assert_eq!(f.line_content(1), Some((4, 6)));
        assert_eq!(f.line_content(2), Some((7, 8)));
        assert_eq!(f.line_content(3), Some((9, 9)));
        assert_eq!(f.line_content(4), Some((10, 10)));
        assert_eq!(f.line_content(5), None);
        assert_eq!(SourceFile::new("t.bas", Vec::new()).line_content(0), Some((0, 0)));
    }

    #[test]
    fn byte_columns_not_characters() {
        // 0xC9 0xCD are one CP437 character each and one byte each; a UTF-8 reading would differ.
        assert_eq!(lc(b"\xC9\xCD x", 3), (1, 4));
    }

    #[test]
    fn render_and_cap() {
        let mut map = SourceMap::new();
        let f = map.add("p.bas", b"x\nFOR i\n".to_vec());
        let d = Diagnostic::error(Span::new(f, 2, 5), "expected `=`");
        assert_eq!(d.render(&map), "p.bas:2:1: error: expected `=`");

        let mut ds = Diagnostics::new();
        for _ in 0..105 {
            ds.error(Span::new(f, 0, 1), "e");
        }
        assert_eq!(ds.error_count(), MAX_ERRORS);
        assert_eq!(ds.list().len(), MAX_ERRORS + 1);
        assert!(ds.list().last().unwrap().message.starts_with("too many errors"));
    }

    #[test]
    fn unsupported_marker() {
        let mut map = SourceMap::new();
        let f = map.add("p.bas", b"x\nFOR i\n".to_vec());
        let d = Diagnostic::unsupported(Span::new(f, 2, 5), "statement `FOR`");
        assert_eq!(d.render(&map), "p.bas:2:1: error: not supported yet: statement `FOR`");
        assert!(!d.is_real_error());
        assert!(Diagnostic::error(Span::new(f, 0, 1), "e").is_real_error());

        let mut ds = Diagnostics::new();
        ds.error(Span::new(f, 0, 1), "e");
        assert_eq!(ds.summary(), "1 error");
        assert!(ds.has_real_errors());
        ds.unsupported(Span::new(f, 2, 5), "statement `FOR`");
        ds.unsupported(Span::new(f, 2, 5), "statement `FOR`");
        assert_eq!(ds.error_count(), 3);
        assert_eq!(ds.unsupported_count(), 2);
        assert_eq!(ds.summary(), "3 errors (2 not supported yet)");

        let mut only = Diagnostics::new();
        only.unsupported(Span::new(f, 2, 5), "statement `FOR`");
        assert!(only.has_errors());
        assert!(!only.has_real_errors());
        assert_eq!(only.summary(), "1 error (1 not supported yet)");
    }

    #[test]
    fn show_bytes_escapes() {
        assert_eq!(show_bytes(b"A\xC9"), "A\\xC9");
    }
}
