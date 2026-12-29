//! `workspace/willRenameFiles`: the `$INCLUDE` lines that name a file or a folder that is about to be renamed or moved,
//! with the new name in each (OpenSpec change `window-and-files` of the IDE's repository, design D19 to D22 and D25;
//! spec `editor/language-server`, "Include lines of a renamed file").
//!
//! Each BASIC file is read by itself and no program is parsed, so the lines of programs that are not open count, and so
//! does a line in a `$IF` branch that is off. An open document counts with its text.

use crate::analysis::OpenFile;
use crate::encoding::Encoding;
use crate::owner::{is_bas, is_basic};
use crate::uri::{from_path, normal, path_key, to_path};
use lsp_types::{MessageType, Range, TextEdit, Uri};
use qb64rust_base::{MAX_SOURCE_LEN, SourceEncoding, SourceFile, StringEncoding, to_u32};
use qb64rust_syntax::SyntaxKind;
use qb64rust_syntax::lexer::tokenize;
use qb64rust_syntax::meta::comment_directives;
use qb64rust_syntax::program::{include_candidates, include_name};
use std::collections::{BTreeMap, HashMap};
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;

/// How many BASIC files one request reads at most.
pub const MAX_FILES: usize = 2000;

/// What a request reads besides the disk.
pub struct Ask {
    /// Each old path with its new one. A folder stands for everything in it.
    pub moves: Vec<(PathBuf, PathBuf)>,
    /// The folder to look in: the client's `searchIn`, else [`search_folder`].
    pub folder: PathBuf,
    /// The open documents, by key.
    pub open: Arc<HashMap<String, OpenFile>>,
    /// The compiler root.
    pub root: PathBuf,
    /// The encoding of files read from disk that declare none.
    pub default: Encoding,
    /// [`MAX_FILES`], but for the tests.
    pub limit: usize,
    pub project: crate::ProjectDefaults,
    pub excluded: crate::Excluded,
    pub main_of: crate::MainOf,
}

/// The edits, each file's under its old place, and what the client is to show.
#[derive(Debug, Default)]
pub struct Answer {
    pub edits: Vec<(Uri, Vec<TextEdit>)>,
    pub messages: Vec<(MessageType, String)>,
}

/// The folder a request without `searchIn` looks in: the innermost workspace folder that holds the file `path`, else the
/// file's own folder.
pub fn search_folder(path: &Path, folders: &[PathBuf]) -> PathBuf {
    let key = path_key(path);
    folders
        .iter()
        .filter(|f| is_within(&key, &path_key(f)))
        .max_by_key(|f| path_key(f).len())
        .cloned()
        .unwrap_or_else(|| path.parent().unwrap_or(path).to_path_buf())
}

/// Whether the file or folder of key `key` is the folder of key `folder` or lies in it.
fn is_within(key: &str, folder: &str) -> bool {
    key == folder
        || key
            .strip_prefix(folder.trim_end_matches('/'))
            .is_some_and(|rest| rest.starts_with('/'))
}

/// Finds the lines and what cannot be mended.
pub fn find(ask: &Ask) -> Answer {
    let mut answer = Answer::default();
    let (files, all) = basic_files(ask);
    if !all {
        let message = format!(
            "Only the first {} BASIC files of the folder were read. Other lines may still include the old name.",
            ask.limit
        );
        answer.messages.push((MessageType::WARNING, message));
    }
    let mut unwritable = false;
    let mut modules = Vec::new();
    for path in files.values() {
        let (bytes, open) = match ask.open.get(&path_key(path)) {
            Some(f) => (f.bytes.to_vec(), Some(f)),
            None => match std::fs::read(path) {
                Ok(b) if b.len() <= MAX_SOURCE_LEN => (b, None),
                _ => continue,
            },
        };
        let moved = ask.moved(path);
        if moved.as_ref().is_some_and(|new| path_key(new) != path_key(path))
            && is_bas(path)
            && let Some(name) = crate::completion::module_name(&bytes)
        {
            modules.push(name);
        }
        let from = Includer {
            path,
            new_dir: moved.as_deref().unwrap_or(path).parent().unwrap_or(path).to_path_buf(),
            bytes: &bytes,
        };
        let edits = ask.edits_of(&from, open.map(|f| f.encoding), &mut unwritable);
        if !edits.is_empty() && !(ask.excluded)(path) {
            let uri = open.map_or_else(|| from_path(path), |f| f.uri.clone());
            answer.edits.push((uri, edits));
        }
    }
    if unwritable {
        let message = "The new name has a `'`, which no `$INCLUDE` line can hold: the lines were not changed.";
        answer.messages.push((MessageType::WARNING, message.into()));
    }
    answer.messages.extend(module_message(&modules));
    answer.messages.extend(ask.main_message());
    answer
}

/// What still names the moved modules: `IMPORT` finds a module by the name and the folder of its file (design D25).
fn module_message(modules: &[String]) -> Option<(MessageType, String)> {
    let names: Vec<String> = modules.iter().take(3).map(|m| format!("`{m}`")).collect();
    let more = if modules.len() > names.len() { " and others" } else { "" };
    let message = format!(
        "`IMPORT` finds a module by the name of its file. Check the lines that import {}{more}.",
        names.join(", ")
    );
    (!modules.is_empty()).then_some((MessageType::WARNING, message))
}

/// The BASIC files to read, by key: those in the folder, the moved ones, and the open documents. The second is false
/// when the limit cut them off.
fn basic_files(ask: &Ask) -> (BTreeMap<String, PathBuf>, bool) {
    let mut out: BTreeMap<String, PathBuf> = ask
        .open
        .iter()
        .filter_map(|(k, f)| Some((k.clone(), to_path(&f.uri)?)))
        .collect();
    let folder = path_key(&ask.folder);
    // A moved file or folder outside the folder: its own lines count too.
    let mut waiting: Vec<PathBuf> = Vec::new();
    for (old, _) in &ask.moves {
        if !is_within(&path_key(old), &folder) {
            waiting.push(old.clone());
        }
    }
    waiting.push(ask.folder.clone());
    let mut read = 0;
    while let Some(place) = waiting.pop() {
        if place.is_file() {
            if is_basic(&place) {
                out.insert(path_key(&place), place);
            }
            continue;
        }
        let Ok(entries) = std::fs::read_dir(&place) else {
            continue;
        };
        let mut folders = Vec::new();
        for entry in entries.filter_map(Result::ok) {
            if entry.file_name().to_string_lossy().starts_with('.') {
                continue;
            }
            // The entry's own type: a link to a folder is not followed, so no folder is read twice.
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            let path = entry.path();
            if kind.is_dir() {
                folders.push(path);
            } else if is_basic(&path) {
                if read == ask.limit {
                    return (out, false);
                }
                read += 1;
                out.insert(path_key(&path), path);
            }
        }
        waiting.extend(folders);
    }
    (out, true)
}

/// A file that may include others.
struct Includer<'a> {
    path: &'a Path,
    /// The folder it will be in.
    new_dir: PathBuf,
    bytes: &'a [u8],
}

impl Ask {
    /// The new place of `path`, when it is moved or lies in a folder that is.
    fn moved(&self, path: &Path) -> Option<PathBuf> {
        let key = path_key(path);
        self.moves.iter().find_map(|(old, new)| {
            is_within(&key, &path_key(old)).then(|| {
                let inside = normal(path)
                    .components()
                    .skip(normal(old).components().count())
                    .collect::<PathBuf>();
                if inside.as_os_str().is_empty() {
                    new.clone()
                } else {
                    new.join(inside)
                }
            })
        })
    }

    /// The edits of one file's `$INCLUDE` lines.
    fn edits_of(&self, from: &Includer, open: Option<Encoding>, unwritable: &mut bool) -> Vec<TextEdit> {
        let has_include = |w: &[u8]| w.eq_ignore_ascii_case(b"$INCLUDE");
        if !from.bytes.windows(8).any(has_include) {
            return Vec::new();
        }
        let mut found = Vec::new();
        let mut line = None;
        let mut at = 0;
        for token in tokenize(from.bytes) {
            let start = at;
            at += token.len as usize;
            if token.kind != SyntaxKind::MetaComment {
                continue;
            }
            let text = &from.bytes[start..at];
            line = line.or_else(|| encoding_line(text));
            let Some(name) = comment_directives(text).ok().and_then(|d| d.include) else {
                continue;
            };
            let Some(new) = self.new_name(&name, from) else {
                continue;
            };
            if new.contains('\'') {
                *unwritable = true;
                continue;
            }
            // The last `$INCLUDE` of a comment is the one that counts, so the name is found from the end.
            let quoted = [&b"'"[..], &name, b"'"].concat();
            if let Some(i) = text.windows(quoted.len()).rposition(|w| w == quoted.as_slice()) {
                found.push((start + i + 1, name.len(), new));
            }
        }
        if found.is_empty() {
            return Vec::new();
        }
        let encoding = open.unwrap_or_else(|| self.encoding_on_disk(from.path, line));
        let file = SourceFile::new(from.path.to_string_lossy().into_owned(), from.bytes.to_vec());
        let columns = encoding.columns(&file);
        found
            .into_iter()
            .map(|(start, len, new)| {
                let range = Range::new(
                    columns.position(&file, to_u32(start)),
                    columns.position(&file, to_u32(start + len)),
                );
                // The compiler takes the name's bytes as UTF-8, whatever encoding the editor shows the file in.
                TextEdit::new(range, encoding.decode(new.as_bytes()).unwrap_or(new))
            })
            .collect()
    }

    /// The encoding an editor reads the closed file `path` in: what its `'$ENCODING` line says (`line`), else its
    /// settings file, else the default.
    fn encoding_on_disk(&self, path: &Path, line: Option<SourceEncoding>) -> Encoding {
        let project = || {
            let defaults = (self.project)(path)?;
            let by_strings = (defaults.strings == Some(StringEncoding::Utf8)).then_some(SourceEncoding::Utf8);
            defaults.encoding.or(by_strings)
        };
        match line.or_else(project) {
            Some(SourceEncoding::Utf8) => Encoding::Utf8,
            Some(SourceEncoding::Cp437) => Encoding::DEFAULT,
            None => self.default,
        }
    }

    /// The name that an `$INCLUDE` line that says `written` needs after the move, in the line's style (design D21);
    /// `None` when the line still finds its file, or finds none now.
    fn new_name(&self, written: &[u8], from: &Includer) -> Option<String> {
        let dir = from.path.parent()?;
        let places = include_candidates(written, Some((dir, dir)), &self.root);
        let name = include_name(written).to_string_lossy().into_owned();
        let rooted = qb64rust_base::host_path(&name).is_absolute();
        // The last place is the compiler's folder, unless the name is absolute. A file found there, or in a
        // dependency, is left alone.
        let last = places.len() - 1;
        let own = if rooted { last + 1 } else { last };
        let (at, target) = places
            .into_iter()
            .take(own)
            .map(|(real, _)| real)
            .enumerate()
            .find(|(_, p)| self.moved(p).is_some() || self.open.contains_key(&path_key(p)) || p.is_file())?;
        // Off Windows `/a/lib.bi` is absolute, and yet the including file's folder is looked in first.
        let absolute = rooted && at == last;
        let new_target = self.moved(&target).unwrap_or_else(|| normal(&target));
        let finds = |dir: &Path| {
            let places = include_candidates(written, Some((dir, dir)), &self.root);
            path_key(&places[0].0) == path_key(&new_target)
        };
        if finds(&from.new_dir) || (absolute && path_key(&target) == path_key(&new_target)) {
            return None;
        }
        #[expect(clippy::disallowed_methods, reason = "a file name, not BASIC source")]
        let written = String::from_utf8_lossy(written).into_owned();
        let backslash = written
            .find(['/', '\\'])
            .is_some_and(|i| written.as_bytes()[i] == b'\\');
        let separator = if backslash { "\\" } else { "/" };
        let relative = if absolute {
            None
        } else {
            relative(&from.new_dir, &new_target)
        };
        let Some(parts) = relative else {
            // An absolute name stays one. So does a file on another drive, which no relative name reaches.
            let whole = new_target.to_string_lossy().into_owned();
            return Some(whole.replace(['/', '\\'], separator));
        };
        // `./` or a leading slash stays: both are the including file's folder.
        let lead = [".\\", "./", "\\", "/"]
            .into_iter()
            .find(|l| written.starts_with(l))
            .unwrap_or("");
        Some(format!("{lead}{}", parts.join(separator)))
    }

    /// What `qb64rust.toml` still names after the move, when it is its `main` (design D25).
    fn main_message(&self) -> Option<(MessageType, String)> {
        self.moves.iter().find_map(|(old, new)| {
            // The settings file at or above the moved one's folder: one inside a moved folder goes along with it.
            let main = path_key(&(self.main_of)(old)?);
            let names_it = is_within(&main, &path_key(old)) && path_key(old) != path_key(new);
            let file = main.rsplit('/').next().unwrap_or(&main).to_string();
            names_it.then(|| {
                let message =
                    format!("`qb64rust.toml` still names `{file}` at its old place as `main`. Change it there.");
                (MessageType::WARNING, message)
            })
        })
    }
}

/// The encoding a metacommand comment declares, when it is an `'$ENCODING` line.
fn encoding_line(comment: &[u8]) -> Option<SourceEncoding> {
    const LEAD: &[u8] = b"'$ENCODING:";
    let lead = comment.get(..LEAD.len())?;
    let value = comment[LEAD.len()..].trim_ascii();
    if !lead.eq_ignore_ascii_case(LEAD) {
        None
    } else if value.eq_ignore_ascii_case(b"UTF8") {
        Some(SourceEncoding::Utf8)
    } else if value.eq_ignore_ascii_case(b"CP437") {
        Some(SourceEncoding::Cp437)
    } else {
        None
    }
}

/// The parts of the relative path from the folder `dir` to the file `to`; `None` when they are on different drives.
fn relative(dir: &Path, to: &Path) -> Option<Vec<String>> {
    let text = |c: Component| c.as_os_str().to_string_lossy().into_owned();
    let (dir, to) = (normal(dir), normal(to));
    let dir: Vec<String> = dir.components().map(text).collect();
    let to: Vec<String> = to.components().map(text).collect();
    let same = |a: &str, b: &str| {
        if cfg!(windows) {
            a.to_lowercase() == b.to_lowercase()
        } else {
            a == b
        }
    };
    let common = dir.iter().zip(&to).take_while(|(a, b)| same(a, b)).count();
    if common == 0 {
        return None;
    }
    let up = std::iter::repeat_n("..".to_string(), dir.len() - common);
    Some(up.chain(to[common..].iter().cloned()).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The request to move `old` to `new`, both in `dir`, looking in all of `dir`.
    fn ask(dir: &Path, old: &str, new: &str) -> Ask {
        Ask {
            moves: vec![(dir.join(old), dir.join(new))],
            folder: dir.to_path_buf(),
            open: Arc::default(),
            root: dir.join("no-compiler-here"),
            default: Encoding::DEFAULT,
            limit: MAX_FILES,
            project: crate::no_project_defaults,
            excluded: |_| false,
            main_of: |_| None,
        }
    }

    /// A folder with these files.
    fn folder(files: &[(&str, &[u8])]) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        for (name, bytes) in files {
            let path = dir.path().join(name);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, bytes).unwrap();
        }
        dir
    }

    /// The edits as (file, line from 1, first column, last column, new text), by file.
    fn edits(dir: &Path, answer: &Answer) -> Vec<(String, u32, u32, u32, String)> {
        let root = path_key(dir);
        let mut out = Vec::new();
        for (uri, list) in &answer.edits {
            let name = crate::uri::uri_key(uri)[root.len() + 1..].to_string();
            for e in list {
                let (a, b) = (e.range.start, e.range.end);
                out.push((name.clone(), a.line + 1, a.character, b.character, e.new_text.clone()));
            }
        }
        out.sort();
        out
    }

    /// The new texts alone of moving `old` to `new` among `files`.
    fn texts(files: &[(&str, &[u8])], old: &str, new: &str) -> Vec<(String, String)> {
        let dir = folder(files);
        edits(dir.path(), &find(&ask(dir.path(), old, new)))
            .into_iter()
            .map(|e| (e.0, e.4))
            .collect()
    }

    fn pair(file: &str, text: &str) -> (String, String) {
        (file.to_string(), text.to_string())
    }

    #[test]
    fn a_renamed_file_in_two_programs() {
        let dir = folder(&[
            ("rules/army.bm", b""),
            ("cws.bas", b"PRINT 1\r\n'$INCLUDE: 'rules/army.bm'\r\n"),
            ("tests/rules_test.bas", b"REM $include:'..\\rules\\army.bm'\r\n"),
            (".git/old.bas", b"'$INCLUDE: '../rules/army.bm'\n"),
            ("notes.txt", b"'$INCLUDE: 'rules/army.bm'\n"),
        ]);
        let answer = find(&ask(dir.path(), "rules/army.bm", "rules/army_rules.bm"));
        assert_eq!(
            edits(dir.path(), &answer),
            [
                ("cws.bas".into(), 2, 12, 25, "rules/army_rules.bm".into()),
                (
                    "tests/rules_test.bas".into(),
                    1,
                    14,
                    30,
                    "..\\rules\\army_rules.bm".into()
                ),
            ]
        );
        assert!(answer.messages.is_empty());
    }

    #[test]
    fn the_style_of_the_line_is_kept() {
        let files: &[(&str, &[u8])] = &[
            ("a/lib.bi", b""),
            ("dot.bas", b"'$INCLUDE: './a/lib.bi'\n"),
            ("slash.bas", b"'$INCLUDE: '\\a\\lib.bi'\n"),
        ];
        assert_eq!(
            texts(files, "a/lib.bi", "b/lib.bi"),
            [pair("dot.bas", "./b/lib.bi"), pair("slash.bas", "\\b\\lib.bi")]
        );
    }

    #[test]
    fn an_absolute_name_stays_absolute() {
        let dir = folder(&[("a/lib.bi", b"")]);
        let name = |folder: &str| {
            dir.path()
                .join(folder)
                .join("lib.bi")
                .to_string_lossy()
                .replace('\\', "/")
        };
        std::fs::write(dir.path().join("m.bas"), format!("'$INCLUDE: '{}'\n", name("a"))).unwrap();
        let found = edits(dir.path(), &find(&ask(dir.path(), "a/lib.bi", "b/lib.bi")));
        assert_eq!(found.len(), 1);
        assert_eq!((found[0].0.as_str(), &found[0].4), ("m.bas", &name("b")));
    }

    #[cfg(windows)]
    #[test]
    fn letter_case_does_not_matter_on_windows() {
        let files: &[(&str, &[u8])] = &[("rules/ARMY.BM", b""), ("m.bas", b"'$INCLUDE: 'Rules/army.bm'\n")];
        assert_eq!(
            texts(files, "rules/ARMY.BM", "rules/x.bm"),
            [pair("m.bas", "rules/x.bm")]
        );
        // Only the case changes: the line still finds the file.
        assert_eq!(texts(files, "rules/ARMY.BM", "rules/army.bm"), []);
    }

    #[test]
    fn only_the_last_include_of_a_comment_counts() {
        let files: &[(&str, &[u8])] = &[
            ("a.bi", b""),
            ("b.bi", b""),
            ("m.bas", b"'$INCLUDE: 'a.bi' $INCLUDE: 'b.bi'\n"),
        ];
        assert_eq!(texts(files, "a.bi", "x.bi"), []);
        assert_eq!(texts(files, "b.bi", "x.bi"), [pair("m.bas", "x.bi")]);
    }

    #[test]
    fn a_branch_that_is_off_counts_and_a_string_does_not() {
        let files: &[(&str, &[u8])] = &[
            ("a.bi", b""),
            (
                "m.bas",
                b"$IF 0 THEN\n'$INCLUDE: 'a.bi'\n$END IF\nPRINT \"'$INCLUDE: 'a.bi'\"\n",
            ),
        ];
        assert_eq!(texts(files, "a.bi", "x.bi"), [pair("m.bas", "x.bi")]);
    }

    #[test]
    fn code_page_437_and_utf8_give_the_editors_columns() {
        // Two bytes above 127 before the name: two columns in code page 437, one in UTF-8.
        let cp437 = b"PRINT \"\xC3\xA9\" '$INCLUDE: 'a.bi'\n";
        let utf8 = b"'$ENCODING:UTF8\nPRINT \"\xC3\xA9\" '$INCLUDE: 'a.bi'\n";
        let dir = folder(&[("a.bi", b""), ("c.bas", cp437), ("u.bas", utf8)]);
        assert_eq!(
            edits(dir.path(), &find(&ask(dir.path(), "a.bi", "\u{e9}.bi"))),
            [
                // The bytes of the name are UTF-8 for the compiler; the editor shows them in code page 437.
                ("c.bas".into(), 1, 23, 27, "\u{251c}\u{2310}.bi".into()),
                ("u.bas".into(), 2, 22, 26, "\u{e9}.bi".into()),
            ]
        );
    }

    #[test]
    fn a_file_of_the_compilers_folder_is_left_alone() {
        let dir = folder(&[("qb/std.bi", b""), ("src/m.bas", b"'$INCLUDE: 'std.bi'\n")]);
        let mut a = ask(dir.path(), "src/m.bas", "m.bas");
        a.root = dir.path().join("qb");
        assert_eq!(edits(dir.path(), &find(&a)), []);
    }

    #[test]
    fn a_moved_files_own_lines() {
        let files: &[(&str, &[u8])] = &[
            ("rules/army.bm", b"'$INCLUDE: 'leaders.bm'\n"),
            ("rules/leaders.bm", b""),
            ("cws.bas", b"'$INCLUDE: 'rules/army.bm'\n"),
        ];
        assert_eq!(
            texts(files, "rules/army.bm", "army.bm"),
            [pair("cws.bas", "army.bm"), pair("rules/army.bm", "rules/leaders.bm")]
        );
    }

    #[test]
    fn a_folder_moved_whole_keeps_the_lines_inside() {
        let files: &[(&str, &[u8])] = &[
            ("cws.bi", b""),
            ("rules/army.bm", b"'$INCLUDE: 'leaders.bm'\n'$INCLUDE: '../cws.bi'\n"),
            ("rules/leaders.bm", b""),
            ("cws.bas", b"'$INCLUDE: 'rules/army.bm'\n"),
        ];
        assert_eq!(texts(files, "rules", "law"), [pair("cws.bas", "law/army.bm")]);
        assert_eq!(
            texts(files, "rules", "game/law"),
            [
                pair("cws.bas", "game/law/army.bm"),
                pair("rules/army.bm", "../../cws.bi")
            ]
        );
    }

    #[test]
    fn a_name_with_a_quote_cannot_be_written() {
        let dir = folder(&[("a.bi", b""), ("m.bas", b"'$INCLUDE: 'a.bi'\n")]);
        let answer = find(&ask(dir.path(), "a.bi", "it's.bi"));
        assert!(answer.edits.is_empty());
        assert_eq!(answer.messages.len(), 1);
    }

    #[test]
    fn the_limit_is_said() {
        let dir = folder(&[("a.bi", b""), ("b.bas", b""), ("c.bas", b"")]);
        let mut a = ask(dir.path(), "a.bi", "x.bi");
        a.limit = 3;
        assert!(find(&a).messages.is_empty());
        a.limit = 2;
        let messages = find(&a).messages;
        assert!(messages[0].1.contains("first 2 BASIC files"), "{messages:?}");
    }

    #[test]
    fn an_excluded_file_is_left_alone() {
        let dir = folder(&[("a.bi", b""), ("web.bas", b"'$INCLUDE: 'a.bi'\n")]);
        let mut a = ask(dir.path(), "a.bi", "x.bi");
        a.excluded = |p| p.ends_with("web.bas");
        assert!(find(&a).edits.is_empty());
    }

    #[test]
    fn the_folder_without_the_clients_word() {
        let base = std::env::temp_dir();
        let folders = [base.clone(), base.join("game")];
        assert_eq!(search_folder(&base.join("game/a.bas"), &folders), base.join("game"));
        assert_eq!(search_folder(&base.join("games/a.bas"), &folders), base);
        assert_eq!(search_folder(&base.join("x/a.bas"), &[]), base.join("x"));
    }
}
