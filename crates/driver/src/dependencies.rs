//! Dependencies per project (spec `compiler/dependencies`; OpenSpec change `project-dependencies`): the
//! `[dependencies]` table of `qb64rust.toml` ([`table`], design D1), the lock file `qb64rust.lock` ([`read_lock`],
//! [`write_lock`], design D2), the per-user cache of checkouts ([`cache_home`], [`checkout_dir`], design D4), what a
//! build finds without fetching ([`resolve`], design D5), and `qb64rust fetch` ([`fetch`], design D3), which runs the
//! system's `git` with the options of `tools\community\community.py`.

use qb64rust_base::SourceEncoding;
use qb64rust_base::extensions::Extensions;
use qb64rust_syntax::Dependency;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use toml::de::DeTable;

/// The lock file's name, beside `qb64rust.toml`.
pub const LOCK_FILE: &str = "qb64rust.lock";

/// The variable that names another cache folder (design D4); the tests set it.
pub const CACHE_ENV: &str = "QB64RUST_DEPENDENCIES_HOME";

/// The variable that lets a git URL name a local folder (`1`), for the tests' local repositories (design D1).
pub const ALLOW_FILE_ENV: &str = "QB64RUST_FETCH_ALLOW_FILE";

/// The file written last into a checkout: a folder without it did not finish and is made again (design D3).
const MARKER: &str = ".qb64rust-ok";

/// The oldest git the fetch runs: the first release with the fix for CVE-2024-32002, as `community.py`'s `MIN_GIT`.
pub const MIN_GIT: (u32, u32, u32) = (2, 45, 1);

/// The keys an entry of the table may hold, in the order an error lists them.
pub const ENTRY_KEYS: &[&str] = &["git", "rev", "tag", "branch", "path"];

/// What a git dependency is pinned to, as written (design D1). `Head` is the remote's default branch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Pin {
    Head,
    Rev(String),
    Tag(String),
    Branch(String),
}

impl Pin {
    /// The key and value as written in the table and the lock file; `None` for `Head`.
    fn key_value(&self) -> Option<(&'static str, &str)> {
        match self {
            Pin::Head => None,
            Pin::Rev(v) => Some(("rev", v)),
            Pin::Tag(v) => Some(("tag", v)),
            Pin::Branch(v) => Some(("branch", v)),
        }
    }

    /// The pin as a message shows it: `tag = "v1"`, or "the default branch".
    fn shown(&self) -> String {
        self.key_value()
            .map_or_else(|| "the default branch".to_string(), |(k, v)| format!("{k} = \"{v}\""))
    }

    /// The name `git rev-parse` resolves in a bare clone, where the remote's branches are local branches.
    fn revision(&self) -> String {
        match self {
            Pin::Head => "HEAD".to_string(),
            Pin::Rev(v) => v.clone(),
            Pin::Tag(v) => format!("refs/tags/{v}"),
            Pin::Branch(v) => format!("refs/heads/{v}"),
        }
    }
}

/// Where a dependency comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Source {
    Git {
        url: String,
        pin: Pin,
    },
    /// A folder, as written (`/` between folders), relative to the settings file's folder.
    Path(String),
}

/// One entry of the `[dependencies]` table, with its line in the settings file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Declared {
    pub name: String,
    pub source: Source,
    pub line: u32,
}

/// The `[dependencies]` table (spec `compiler/dependencies`, "The dependencies table" and "A bad dependencies
/// table"; design D1): each key a name of letters, digits, `-` and `_`, no two alike but for letter case; each value
/// an inline table with `git` and at most one of `rev`, `tag` and `branch`, or `path` alone. An error is its line
/// and message.
pub fn table(table: &DeTable<'_>, line: &dyn Fn(usize) -> u32) -> Result<Vec<Declared>, (u32, String)> {
    let mut out: Vec<Declared> = Vec::new();
    // In the order written, which is the order `$USELIBRARY` searches (the parsed table is sorted by key).
    let mut written: Vec<_> = table.iter().collect();
    written.sort_by_key(|(key, _)| key.span().start);
    for (key, value) in written {
        let name: &str = key.get_ref();
        let at = line(key.span().start);
        if name.is_empty()
            || !name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        {
            return Err((
                at,
                format!("the dependency name `{name}` may hold only letters, digits, `-` and `_`"),
            ));
        }
        if let Some(other) = out.iter().find(|d| d.name.eq_ignore_ascii_case(name)) {
            return Err((
                at,
                format!(
                    "the dependency `{name}` differs from `{}` on line {} only in letter case, which `$INCLUDE` \
                     ignores on Windows",
                    other.name, other.line
                ),
            ));
        }
        let form = format!(
            "the value of `{name}` must be an inline table, as `{name} = {{ git = \"<url>\", tag = \"<tag>\" }}` \
             or `{name} = {{ path = \"<folder>\" }}`"
        );
        let entry = value
            .get_ref()
            .as_table()
            .ok_or_else(|| (line(value.span().start), form))?;
        let mut keys: Vec<(&str, String, u32)> = Vec::new();
        let mut entry_keys: Vec<_> = entry.iter().collect();
        entry_keys.sort_by_key(|(k, _)| k.span().start);
        for (k, v) in entry_keys {
            let k_name: &str = k.get_ref();
            let k_at = line(k.span().start);
            if !ENTRY_KEYS.contains(&k_name) {
                return Err((
                    k_at,
                    format!(
                        "unknown key `{k_name}` in the dependency `{name}`; an entry may hold `{}`",
                        ENTRY_KEYS.join("`, `")
                    ),
                ));
            }
            let text = v
                .get_ref()
                .as_str()
                .ok_or_else(|| (k_at, format!("the value of `{k_name}` must be a string")))?;
            if text.is_empty() {
                return Err((k_at, format!("the value of `{k_name}` must not be empty")));
            }
            // git would read such a value as one of its options.
            if k_name != "path" && text.starts_with('-') {
                return Err((k_at, format!("the value of `{k_name}` must not start with `-`")));
            }
            let key = ENTRY_KEYS.iter().copied().find(|e| *e == k_name).unwrap_or("git");
            keys.push((key, text.to_string(), k_at));
        }
        let get = |k: &str| keys.iter().find(|(key, _, _)| *key == k);
        let pins: Vec<_> = keys
            .iter()
            .filter(|(k, _, _)| matches!(*k, "rev" | "tag" | "branch"))
            .collect();
        let source = match (get("git"), get("path")) {
            (Some(_), Some(_)) => {
                return Err((
                    at,
                    format!("the dependency `{name}` has `git` and `path`: an entry has `git` or `path`, not both"),
                ));
            }
            (None, None) => return Err((at, format!("the dependency `{name}` needs `git` or `path`"))),
            (None, Some((_, path, p_at))) => {
                if let Some((k, _, k_at)) = pins.first() {
                    return Err((*k_at, format!("`{k}` goes with `git`, not with `path`")));
                }
                if path.contains('\\') {
                    return Err((*p_at, format!("`path` uses `/` between folders, not `\\`: \"{path}\"")));
                }
                Source::Path(path.clone())
            }
            (Some((_, url, _)), None) => {
                let pin = match pins.as_slice() {
                    [] => Pin::Head,
                    [(k, v, _)] => match *k {
                        "rev" => Pin::Rev(v.clone()),
                        "tag" => Pin::Tag(v.clone()),
                        _ => Pin::Branch(v.clone()),
                    },
                    [(a, _, _), (b, _, b_at), ..] => {
                        return Err((
                            *b_at,
                            format!(
                                "the dependency `{name}` has `{a}` and `{b}`: an entry has at most one of `rev`, \
                                 `tag` and `branch`"
                            ),
                        ));
                    }
                };
                Source::Git { url: url.clone(), pin }
            }
        };
        out.push(Declared {
            name: name.to_string(),
            source,
            line: at,
        });
    }
    Ok(out)
}

/// One entry of the lock file: a git dependency's name, URL and pin as the table wrote them when it was resolved,
/// and the full commit (design D2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Locked {
    pub name: String,
    pub url: String,
    pub pin: Pin,
    pub commit: String,
}

/// Why a lock file cannot be used.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LockError {
    /// It is not the lock file's form, as after a bad merge: `qb64rust fetch --update` writes it again.
    Damaged(String),
    /// It cannot be read, or a newer qb64rust wrote it: no command replaces it.
    Unusable(String),
}

impl std::fmt::Display for LockError {
    /// The reason; for a damaged file also what to do about it.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LockError::Damaged(why) => write!(
                f,
                "{why}; repair the file, or run `qb64rust fetch --update` to resolve every pin again and write it anew"
            ),
            LockError::Unusable(why) => f.write_str(why),
        }
    }
}

/// The lock file's entries; none when there is no file. A file of a newer `version`, or one that is not the lock
/// file's form, is an error.
pub fn read_lock(path: &Path) -> Result<Vec<Locked>, LockError> {
    let bytes = match std::fs::read(path) {
        Ok(b) => b,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(LockError::Unusable(format!("{} cannot be read: {e}", path.display()))),
    };
    parse_lock(&bytes).map_err(|e| match e {
        LockError::Damaged(why) => LockError::Damaged(format!("{}: {why}", path.display())),
        LockError::Unusable(why) => LockError::Unusable(format!("{}: {why}", path.display())),
    })
}

/// The entries of a lock file's bytes.
fn parse_lock(bytes: &[u8]) -> Result<Vec<Locked>, LockError> {
    let damaged = |why: &str| LockError::Damaged(why.to_string());
    #[expect(
        clippy::disallowed_methods,
        reason = "a lock file is TOML, which is UTF-8 by its specification"
    )]
    let text = std::str::from_utf8(bytes).map_err(|_| damaged("the file is not UTF-8 text"))?;
    let doc = DeTable::parse(text).map_err(|e| damaged(&format!("not valid TOML: {}", e.message().trim_end())))?;
    let doc = doc.get_ref();
    let version = doc
        .get("version")
        .and_then(|v| v.get_ref().as_integer().map(|i| i.as_str().to_string()))
        .and_then(|v| v.parse::<u64>().ok())
        .ok_or_else(|| damaged("the file has no `version`"))?;
    if version != 1 {
        return Err(LockError::Unusable(format!(
            "the file is of version {version}, and this qb64rust reads version 1; use a newer qb64rust"
        )));
    }
    let Some(list) = doc.get("dependency") else {
        return Ok(Vec::new());
    };
    let bad = "each `[[dependency]]` holds the strings `name`, `git` and `commit`, and at most one of `rev`, `tag` \
               and `branch`";
    let items = list.get_ref().as_array().ok_or_else(|| damaged(bad))?;
    let mut out = Vec::new();
    for item in items {
        let entry = item.get_ref().as_table().ok_or_else(|| damaged(bad))?;
        let get = |k: &str| entry.get(k).and_then(|v| v.get_ref().as_str()).map(str::to_string);
        let pin = match (get("rev"), get("tag"), get("branch")) {
            (None, None, None) => Pin::Head,
            (Some(v), None, None) => Pin::Rev(v),
            (None, Some(v), None) => Pin::Tag(v),
            (None, None, Some(v)) => Pin::Branch(v),
            _ => return Err(damaged(bad)),
        };
        // A full commit, since it becomes a folder name in the cache: SHA-1's 40 digits, or SHA-256's 64.
        let commit = get("commit")
            .filter(|c| matches!(c.len(), 40 | 64) && c.bytes().all(|b| b.is_ascii_hexdigit()))
            .ok_or_else(|| damaged(&format!("{bad}; `commit` is 40 or 64 hex digits")))?;
        out.push(Locked {
            name: get("name").ok_or_else(|| damaged(bad))?,
            url: get("git").ok_or_else(|| damaged(bad))?,
            pin,
            commit,
        });
    }
    Ok(out)
}

/// The text of a lock file of `entries`, sorted by name so that a diff of it stays small.
fn lock_text(entries: &[Locked]) -> String {
    let mut sorted: Vec<&Locked> = entries.iter().collect();
    sorted.sort_by(|a, b| a.name.cmp(&b.name));
    let mut out = String::from("# Written by `qb64rust fetch`. Commit it with the project.\nversion = 1\n");
    for l in sorted {
        out.push_str("\n[[dependency]]\n");
        out.push_str(&format!("name = {}\n", toml_string(&l.name)));
        out.push_str(&format!("git = {}\n", toml_string(&l.url)));
        if let Some((k, v)) = l.pin.key_value() {
            out.push_str(&format!("{k} = {}\n", toml_string(v)));
        }
        out.push_str(&format!("commit = {}\n", toml_string(&l.commit)));
    }
    out
}

/// Writes the lock file of `entries`. A file that already holds that text is left alone, unless `touch`: an editor
/// watches the file, and a checkout made now changes what a build finds although the text is the same.
pub fn write_lock(path: &Path, entries: &[Locked], touch: bool) -> Result<(), String> {
    let text = lock_text(entries);
    if !touch && std::fs::read(path).is_ok_and(|old| old == text.as_bytes()) {
        return Ok(());
    }
    std::fs::write(path, text).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

/// `s` as a TOML basic string, with its escapes.
fn toml_string(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 || c as u32 == 0x7f => out.push_str(&format!("\\u{:04X}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// A variable's value, with an empty one as unset.
fn var(name: &str) -> Option<PathBuf> {
    std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from)
}

/// The cache folder (design D4): `QB64RUST_DEPENDENCIES_HOME`, else `%LOCALAPPDATA%\qb64rust\dependencies` on
/// Windows, `~/Library/Caches/qb64rust/dependencies` on macOS, and `$XDG_CACHE_HOME/qb64rust/dependencies` or
/// `~/.cache/qb64rust/dependencies` elsewhere. `None` when the system names no such folder.
pub fn cache_home() -> Option<PathBuf> {
    let tail = |d: PathBuf| d.join("qb64rust").join("dependencies");
    if let Some(home) = var(CACHE_ENV) {
        return Some(home);
    }
    if cfg!(windows) {
        var("LOCALAPPDATA").map(tail)
    } else if cfg!(target_os = "macos") {
        var("HOME").map(|h| tail(h.join("Library").join("Caches")))
    } else {
        var("XDG_CACHE_HOME")
            .or_else(|| var("HOME").map(|h| h.join(".cache")))
            .map(tail)
    }
}

/// The folder name of a repository in the cache: its dependency's name, and 16 hex digits of the SHA-256 of its
/// URL, which keep two URLs of one name apart.
fn repo_key(name: &str, url: &str) -> String {
    use sha2::Digest as _;
    let digest = sha2::Sha256::digest(url.as_bytes());
    let hex: String = digest.iter().take(8).map(|b| format!("{b:02x}")).collect();
    format!("{name}-{hex}")
}

/// The bare clone of a URL in the cache: `db\<name>-<hash>.git`.
pub fn db_dir(home: &Path, name: &str, url: &str) -> PathBuf {
    home.join("db").join(format!("{}.git", repo_key(name, url)))
}

/// The checkout of a commit in the cache: `checkouts\<name>-<hash>\<first 12 hex digits of the commit>`.
pub fn checkout_dir(home: &Path, name: &str, url: &str, commit: &str) -> PathBuf {
    let short: String = commit.chars().take(12).collect();
    home.join("checkouts").join(repo_key(name, url)).join(short)
}

/// Whether a checkout finished: it holds the marker written last.
fn is_complete(dir: &Path) -> bool {
    dir.join(MARKER).is_file()
}

/// The project's dependencies as a build finds them, reading the lock file beside the settings file in
/// `settings_dir` and the cache, never the network (design D5).
pub fn resolve(settings_dir: &Path, declared: &[Declared]) -> Vec<Dependency> {
    if declared.is_empty() {
        return Vec::new();
    }
    let has_git = declared.iter().any(|d| matches!(d.source, Source::Git { .. }));
    let lock = if has_git {
        read_lock(&settings_dir.join(LOCK_FILE)).map_err(|e| e.to_string())
    } else {
        Ok(Vec::new())
    };
    resolve_with(settings_dir, declared, lock.as_deref(), cache_home().as_deref())
}

/// [`resolve`] with the lock file's entries (or why it cannot be used) and the cache folder given. A git
/// dependency is available when the lock file has an entry of its name, URL and pin and its checkout is complete; a
/// path dependency when its folder exists. Each available one also gets the encoding and extensions of the
/// `qb64rust.toml` at the top of its folder (design D8).
pub fn resolve_with(
    settings_dir: &Path,
    declared: &[Declared],
    lock: Result<&[Locked], &String>,
    home: Option<&Path>,
) -> Vec<Dependency> {
    let not_fetched = |name: &str| format!("the dependency `{name}` is not fetched: run `qb64rust fetch`");
    declared
        .iter()
        .map(|d| {
            let folder = match &d.source {
                Source::Path(path) => {
                    let joined = settings_dir.join(qb64rust_base::host_path(path));
                    match qb64rust_syntax::program::canonical(&joined).filter(|f| f.is_dir()) {
                        Some(f) => Ok(f),
                        None => Err(format!(
                            "the folder `{}` of the dependency `{}` does not exist",
                            joined.display(),
                            d.name
                        )),
                    }
                }
                Source::Git { url, pin } => match lock {
                    Err(why) => Err(format!("the dependency `{}` cannot be used: {why}", d.name)),
                    Ok(lock) => lock
                        .iter()
                        .find(|l| l.name == d.name && &l.url == url && &l.pin == pin)
                        .zip(home)
                        .map(|(l, home)| checkout_dir(home, &d.name, url, &l.commit))
                        .filter(|dir| is_complete(dir))
                        .and_then(|dir| qb64rust_syntax::program::canonical(&dir))
                        .ok_or_else(|| not_fetched(&d.name)),
                },
            };
            let (folder, encoding, extensions) = match folder {
                Ok(f) => match own_settings(&f) {
                    Ok((encoding, extensions)) => (Ok(f), encoding, extensions),
                    Err(why) => (
                        Err(format!(
                            "the settings file of the dependency `{}` cannot be used: {why}",
                            d.name
                        )),
                        None,
                        Extensions::OFF,
                    ),
                },
                Err(why) => (Err(why), None, Extensions::OFF),
            };
            Dependency {
                name: d.name.clone(),
                folder,
                encoding,
                extensions,
            }
        })
        .collect()
}

/// The `[project]` `encoding` and the `[extensions]` of the `qb64rust.toml` at the top of a dependency's folder,
/// its edition's defaults included; the edition `qb64pe`'s (none) when it has no such file (design D8).
fn own_settings(folder: &Path) -> Result<(Option<SourceEncoding>, Extensions), String> {
    let file = folder.join(crate::settings::SETTINGS_FILE);
    if !file.is_file() {
        return Ok((None, Extensions::OFF));
    }
    crate::settings::encoding_and_extensions(&file).map_err(|e| e.to_string())
}

/// Which pins `qb64rust fetch` resolves again (spec `compiler/dependencies`, "Updating dependencies").
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Update {
    /// None: an entry whose URL and pin are unchanged keeps the lock file's commit.
    Kept,
    /// `--update`: every one.
    All,
    /// `--update a b`: those named.
    Named(Vec<String>),
}

/// The `qb64rust.toml` in the folder `folder` or the nearest folder above it.
pub fn settings_near(folder: &Path) -> Option<PathBuf> {
    let folder = std::path::absolute(folder).ok()?;
    folder
        .ancestors()
        .map(|dir| dir.join(crate::settings::SETTINGS_FILE))
        .find(|f| f.is_file())
}

/// `qb64rust fetch` (design D3) for the settings file `settings_file`: each git dependency resolved to a commit,
/// keeping the lock file's while its entry is unchanged and not named by `update`, and checked out into the cache;
/// one line per git dependency written to `out`. The lock file is written only when every one resolved.
pub fn fetch(settings_file: &Path, update: &Update, out: &mut dyn std::io::Write) -> Result<(), String> {
    let declared = crate::settings::declared_dependencies(settings_file).map_err(|e| e.to_string())?;
    if let Update::Named(names) = update {
        for name in names {
            if !declared.iter().any(|d| d.name.eq_ignore_ascii_case(name)) {
                let known: Vec<String> = declared.iter().map(|d| format!("`{}`", d.name)).collect();
                let list = if known.is_empty() {
                    "the project has none".to_string()
                } else {
                    format!("the project's dependencies are {}", known.join(", "))
                };
                return Err(format!("no dependency is named `{name}`; {list}"));
            }
        }
    }
    let mut git_deps: Vec<(&str, &str, &Pin)> = declared
        .iter()
        .filter_map(|d| match &d.source {
            Source::Git { url, pin } => Some((d.name.as_str(), url.as_str(), pin)),
            Source::Path(_) => None,
        })
        .collect();
    git_deps.sort_by(|a, b| a.0.cmp(b.0));
    let folder = settings_file.parent().unwrap_or(Path::new("."));
    let lock_path = folder.join(LOCK_FILE);
    let lock = match read_lock(&lock_path) {
        // Every pin is resolved again, so nothing of a damaged file is needed.
        Err(LockError::Damaged(_)) if *update == Update::All => Vec::new(),
        lock => lock.map_err(|e| e.to_string())?,
    };
    if git_deps.is_empty() {
        if lock_path.is_file() {
            write_lock(&lock_path, &[], false)?;
        }
        return Ok(());
    }
    let allow_file = std::env::var_os(ALLOW_FILE_ENV).is_some_and(|v| v == "1");
    for (name, url, _) in &git_deps {
        if !allow_file && is_local_url(url) {
            return Err(format!(
                "the dependency `{name}` names a folder on disk as its git URL (\"{url}\"): use \
                 `{name} = {{ path = \"<folder>\" }}` for a folder"
            ));
        }
    }
    let home = cache_home().ok_or_else(|| {
        format!(
            "no folder for the dependency cache: set {CACHE_ENV} to a folder, or the system's own (LOCALAPPDATA, HOME)"
        )
    })?;
    let git = Git::find(Path::new("git"), home.join("hooks"), allow_file)?;
    let mut entries = Vec::new();
    let mut lines = Vec::new();
    let mut any_made = false;
    for (name, url, pin) in git_deps {
        let updating = match update {
            Update::Kept => false,
            Update::All => true,
            Update::Named(names) => names.iter().any(|n| n.eq_ignore_ascii_case(name)),
        };
        let before = lock.iter().find(|l| l.name == name);
        let kept = before.filter(|l| !updating && l.url == url && &l.pin == pin);
        let db = db_dir(&home, name, url);
        let commit = match kept {
            Some(l) => l.commit.clone(),
            None => resolve_pin(&git, &db, name, url, pin)?,
        };
        let dir = checkout_dir(&home, name, url, &commit);
        let made = if is_complete(&dir) {
            false
        } else {
            make_checkout(&git, &db, &dir, name, url, pin, &commit)?;
            true
        };
        any_made |= made;
        let status = if before.is_some_and(|l| l.commit != commit) {
            "updated"
        } else if made {
            "fetched"
        } else {
            "cached"
        };
        lines.push(format!("{name} {} {status}", &commit[..commit.len().min(8)]));
        entries.push(Locked {
            name: name.to_string(),
            url: url.to_string(),
            pin: pin.clone(),
            commit,
        });
    }
    write_lock(&lock_path, &entries, any_made)?;
    for line in lines {
        writeln!(out, "{line}").map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Whether a git URL names a local folder: a `file:` URL, or neither a URL with `://` nor git's `host:path` form
/// (design D1). A drive (`C:\…`) is a folder.
fn is_local_url(url: &str) -> bool {
    if url.to_ascii_lowercase().starts_with("file:") {
        return true;
    }
    if url.contains("://") {
        return false;
    }
    match (url.find(':'), url.find(['/', '\\'])) {
        // `git@host:path`: a colon before any slash, and more than a drive letter before it.
        (Some(colon), slash) => colon < 2 || slash.is_some_and(|s| s < colon),
        (None, _) => true,
    }
}

/// Where a fetch puts the commit of the remote's `HEAD`: the bare clone's own `HEAD` keeps naming the branch that was
/// the default when it was cloned.
const REMOTE_HEAD: &str = "refs/qb64rust/head";

/// The commit a pin names (design D3): the bare clone made when it is missing, else fetched again, so that a moved
/// branch, a new tag or another default branch is seen; a `rev` the clone already holds needs no fetch.
fn resolve_pin(git: &Git, db: &Path, name: &str, url: &str, pin: &Pin) -> Result<String, String> {
    let mut revision = format!("{}^{{commit}}", pin.revision());
    if !db.join("HEAD").is_file() {
        clone_bare(git, db, url)?;
    } else if !(matches!(pin, Pin::Rev(_)) && git.rev_parse(db, &revision).is_some()) {
        fetch_db(git, db, pin)?;
        if *pin == Pin::Head {
            revision = format!("{REMOTE_HEAD}^{{commit}}");
        }
    }
    git.rev_parse(db, &revision)
        .ok_or_else(|| format!("the dependency `{name}`: {} names nothing in {url}", pin.shown()))
}

/// Makes the bare clone of `url` at `db`; a folder left by a clone that did not finish is removed first.
fn clone_bare(git: &Git, db: &Path, url: &str) -> Result<(), String> {
    if db.exists() {
        std::fs::remove_dir_all(db).map_err(|e| format!("cannot remove {}: {e}", db.display()))?;
    }
    if let Some(parent) = db.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("cannot make {}: {e}", parent.display()))?;
    }
    git.run(
        true,
        None,
        [
            OsStr::new("clone"),
            "--bare".as_ref(),
            "--quiet".as_ref(),
            "--".as_ref(),
            url.as_ref(),
            db.as_os_str(),
        ],
    )
    .map(drop)
}

/// Fetches every branch and tag of the bare clone's remote into it, as its own branches and tags; with no pin also
/// the remote's `HEAD`, as [`REMOTE_HEAD`]. Only then, since a remote whose `HEAD` names no commit fails it.
fn fetch_db(git: &Git, db: &Path, pin: &Pin) -> Result<(), String> {
    let head = format!("+HEAD:{REMOTE_HEAD}");
    let mut args = vec![
        "fetch",
        "--quiet",
        "--force",
        "--prune",
        "--update-head-ok",
        "origin",
        "+refs/heads/*:refs/heads/*",
        "+refs/tags/*:refs/tags/*",
    ];
    if *pin == Pin::Head {
        args.push(&head);
    }
    git.run(true, Some(db), args).map(drop)
}

/// Checks `commit` out into `dir` (design D3): a plain local clone of the bare clone `db` (no `--shared`, so that
/// it stands without `db`), then a detached checkout of the commit, then the marker. A folder without the marker is
/// removed first. When the bare clone lacks the commit (a checkout made on another machine's lock file), it is made
/// or fetched first.
fn make_checkout(
    git: &Git,
    db: &Path,
    dir: &Path,
    name: &str,
    url: &str,
    pin: &Pin,
    commit: &str,
) -> Result<(), String> {
    let revision = format!("{commit}^{{commit}}");
    if !db.join("HEAD").is_file() {
        clone_bare(git, db, url)?;
    }
    if git.rev_parse(db, &revision).is_none() {
        fetch_db(git, db, pin)?;
        if git.rev_parse(db, &revision).is_none() {
            return Err(format!(
                "the dependency `{name}`: the commit {commit} of the lock file ({}) is not in {url}; run \
                 `qb64rust fetch --update {name}`",
                pin.shown()
            ));
        }
    }
    if dir.exists() {
        std::fs::remove_dir_all(dir).map_err(|e| format!("cannot remove {}: {e}", dir.display()))?;
    }
    if let Some(parent) = dir.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("cannot make {}: {e}", parent.display()))?;
    }
    // The source is a folder the fetch made, so the `file` protocol is allowed for this one command.
    git.run(
        false,
        None,
        [
            OsStr::new("clone"),
            "--no-checkout".as_ref(),
            "--quiet".as_ref(),
            "--".as_ref(),
            db.as_os_str(),
            dir.as_os_str(),
        ],
    )?;
    // This file goes over the repository's own `.gitattributes`: with these off, no line ending, keyword, encoding or
    // filter changes the commit's bytes.
    let info = dir.join(".git").join("info");
    std::fs::create_dir_all(&info)
        .and_then(|()| {
            std::fs::write(
                info.join("attributes"),
                "* -text -eol -ident -filter -working-tree-encoding\n",
            )
        })
        .map_err(|e| format!("cannot write in {}: {e}", info.display()))?;
    git.run(false, Some(dir), ["checkout", "--quiet", "--detach", commit])?;
    std::fs::write(dir.join(MARKER), "").map_err(|e| format!("cannot write in {}: {e}", dir.display()))
}

/// The variables that tie git to one repository, which git sets while it runs a hook: with them, a command for the
/// cache would change that repository instead. They are those `git rev-parse --local-env-vars` lists, and
/// `GIT_NAMESPACE`; but not the `GIT_CONFIG_COUNT` and `GIT_CONFIG_PARAMETERS` it also lists, by which a CI job may
/// give git its credentials. `community.py`'s `REPOSITORY_VARIABLES` is the same list.
const REPOSITORY_VARIABLES: &[&str] = &[
    "GIT_ALTERNATE_OBJECT_DIRECTORIES",
    "GIT_COMMON_DIR",
    "GIT_CONFIG",
    "GIT_DIR",
    "GIT_GRAFT_FILE",
    "GIT_IMPLICIT_WORK_TREE",
    "GIT_INDEX_FILE",
    "GIT_NAMESPACE",
    "GIT_NO_REPLACE_OBJECTS",
    "GIT_OBJECT_DIRECTORY",
    "GIT_PREFIX",
    "GIT_REPLACE_REF_BASE",
    "GIT_SHALLOW_FILE",
    "GIT_WORK_TREE",
];

/// Every git command of the fetch, with the options of `community.py`'s `Git` (design D3): no symlinks, no `file`
/// remotes, objects checked, an empty hooks folder, no submodules, long paths on Windows, and no prompts or LFS.
pub struct Git {
    program: PathBuf,
    hooks: PathBuf,
    allow_file: bool,
}

impl Git {
    /// The git `program`, after the check that it is [`MIN_GIT`] or newer; `hooks` is made as an empty folder.
    /// `allow_file` lets a remote be a local folder (the tests).
    pub fn find(program: &Path, hooks: PathBuf, allow_file: bool) -> Result<Git, String> {
        let need = format!(
            "git {}.{}.{} or newer is needed to fetch dependencies",
            MIN_GIT.0, MIN_GIT.1, MIN_GIT.2
        );
        let output = Command::new(program)
            .arg("--version")
            .stdin(Stdio::null())
            .output()
            .map_err(|e| match e.kind() {
                std::io::ErrorKind::NotFound => format!("{need}, and no `git` was found on the path"),
                _ => format!("{need}, and `git --version` could not run: {e}"),
            })?;
        let text = text_of(&output.stdout);
        let version =
            git_version(&text).ok_or_else(|| format!("{need}; cannot read git's version from \"{}\"", text.trim()))?;
        if version < MIN_GIT {
            return Err(format!(
                "{need} (CVE-2024-32002); found {}.{}.{}",
                version.0, version.1, version.2
            ));
        }
        std::fs::create_dir_all(&hooks).map_err(|e| format!("cannot make {}: {e}", hooks.display()))?;
        Ok(Git {
            program: program.to_path_buf(),
            hooks,
            allow_file,
        })
    }

    /// The command with the options; `remote` for one that reaches the dependency's remote, where the `file`
    /// protocol is refused unless `allow_file`.
    fn command(&self, remote: bool, dir: Option<&Path>) -> Command {
        let file = if !remote || self.allow_file { "always" } else { "never" };
        let hooks = self.hooks.to_string_lossy().replace('\\', "/");
        let mut c = Command::new(&self.program);
        for option in [
            "core.symlinks=false".to_string(),
            format!("protocol.file.allow={file}"),
            "transfer.fsckObjects=true".to_string(),
            format!("core.hooksPath={hooks}"),
            "submodule.recurse=false".to_string(),
            "core.longpaths=true".to_string(),
            // A checkout holds the commit's bytes on every machine, whatever the user's own settings say
            // (`make_checkout` turns the repository's own attributes off).
            "core.autocrlf=false".to_string(),
            "advice.detachedHead=false".to_string(),
        ] {
            c.arg("-c").arg(option);
        }
        if let Some(dir) = dir {
            c.arg("-C").arg(dir);
        }
        for name in REPOSITORY_VARIABLES {
            c.env_remove(name);
        }
        c.env("GIT_TERMINAL_PROMPT", "0")
            .env("GIT_LFS_SKIP_SMUDGE", "1")
            .stdin(Stdio::null());
        c
    }

    /// The output of a git command; its error ([`error_line`]) when it fails.
    fn run<I, S>(&self, remote: bool, dir: Option<&Path>, args: I) -> Result<String, String>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        let args: Vec<std::ffi::OsString> = args.into_iter().map(|a| a.as_ref().to_os_string()).collect();
        let what = args
            .first()
            .map_or_else(String::new, |a| a.to_string_lossy().into_owned());
        let output = self
            .command(remote, dir)
            .args(&args)
            .output()
            .map_err(|e| format!("git {what} could not run: {e}"))?;
        if !output.status.success() {
            return Err(format!("git {what} failed: {}", error_line(&text_of(&output.stderr))));
        }
        Ok(text_of(&output.stdout))
    }

    /// The full commit `revision` names in the repository `dir`, if it names one.
    fn rev_parse(&self, dir: &Path, revision: &str) -> Option<String> {
        let out = self
            .run(false, Some(dir), ["rev-parse", "--verify", "--quiet", revision])
            .ok()?;
        let commit = out.trim();
        (commit.len() >= 40 && commit.bytes().all(|b| b.is_ascii_hexdigit())).then(|| commit.to_string())
    }
}

/// The line of git's errors that says what went wrong: the first `fatal:` line, since advice may follow it ("and the
/// repository exists."); else the last line.
fn error_line(err: &str) -> &str {
    let mut lines = err.lines().map(str::trim).filter(|l| !l.is_empty());
    lines
        .clone()
        .find(|l| l.starts_with("fatal:"))
        .or_else(|| lines.next_back())
        .unwrap_or("no message")
}

/// Git's output as text, lines kept.
fn text_of(bytes: &[u8]) -> String {
    #[expect(clippy::disallowed_methods, reason = "git's own output, not BASIC source")]
    String::from_utf8_lossy(bytes).into_owned()
}

/// The version in `git --version`'s output, such as `git version 2.46.0.windows.1`.
pub fn git_version(text: &str) -> Option<(u32, u32, u32)> {
    let word = text
        .split_whitespace()
        .find(|w| w.starts_with(|c: char| c.is_ascii_digit()))?;
    let mut parts = word.split('.').map(|p| p.parse::<u32>());
    match (parts.next(), parts.next(), parts.next()) {
        (Some(Ok(a)), Some(Ok(b)), Some(Ok(c))) => Some((a, b, c)),
        (Some(Ok(a)), Some(Ok(b)), None) => Some((a, b, 0)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The table of a settings file's text, through the settings file's parser.
    fn declared(text: &str) -> Result<Vec<Declared>, (u32, String)> {
        let doc = DeTable::parse(text).unwrap();
        let line = |at: usize| qb64rust_base::to_u32(text.as_bytes()[..at].iter().filter(|&&b| b == b'\n').count() + 1);
        let t = doc.get_ref().get("dependencies").unwrap().get_ref().as_table().unwrap();
        table(t, &line)
    }

    /// Spec `compiler/dependencies`, "A git dependency and a path dependency".
    #[test]
    fn a_git_and_a_path_dependency() {
        let deps = declared(
            "[dependencies]\ntoolbox64 = { git = \"https://github.com/a740g/Toolbox64\", rev = \"32f2b70\" }\n\
             mylib = { path = \"../shared/mylib\" }\npack = { git = \"https://x/p\", tag = \"v1.5.0\" }\n\
             gj = { git = \"https://x/g\", branch = \"main\" }\nhead = { git = \"https://x/h\" }\n",
        )
        .unwrap();
        let sources: Vec<_> = deps
            .iter()
            .map(|d| (d.name.as_str(), d.source.clone(), d.line))
            .collect();
        let git = |url: &str, pin: Pin| Source::Git { url: url.into(), pin };
        assert_eq!(
            sources,
            [
                (
                    "toolbox64",
                    git("https://github.com/a740g/Toolbox64", Pin::Rev("32f2b70".into())),
                    2
                ),
                ("mylib", Source::Path("../shared/mylib".into()), 3),
                ("pack", git("https://x/p", Pin::Tag("v1.5.0".into())), 4),
                ("gj", git("https://x/g", Pin::Branch("main".into())), 5),
                ("head", git("https://x/h", Pin::Head), 6),
            ]
        );
    }

    /// Spec `compiler/dependencies`, "A bad dependencies table": each error at its line, saying what an entry may
    /// hold.
    #[test]
    fn a_bad_dependencies_table() {
        let err = |text: &str| declared(&format!("[dependencies]\n{text}")).unwrap_err();
        let (line, msg) = err("a = { git = \"https://x\", path = \"b\" }\n");
        assert_eq!(line, 2);
        assert!(msg.contains("an entry has `git` or `path`, not both"), "{msg}");
        let (line, msg) = err("\na = { git = \"https://x\", rev = \"1\", tag = \"v\" }\n");
        assert_eq!(line, 3);
        assert!(msg.contains("at most one of `rev`, `tag` and `branch`"), "{msg}");
        let (line, msg) = err("a = { git = \"https://x\", version = \"1.0\" }\n");
        assert_eq!(line, 2);
        assert!(
            msg.contains("`version`") && msg.contains("`git`, `rev`, `tag`, `branch`, `path`"),
            "{msg}"
        );
        let (line, msg) = err("\"my lib\" = { path = \"a\" }\n");
        assert_eq!(line, 2);
        assert!(msg.contains("letters, digits"), "{msg}");
        let (line, msg) = err("Lib = { path = \"a\" }\nlib = { path = \"b\" }\n");
        assert_eq!(line, 3);
        assert!(msg.contains("only in letter case"), "{msg}");
        let (_, msg) = err("a = { path = '..\\shared' }\n");
        assert!(msg.contains("`path` uses `/` between folders"), "{msg}");
        let (_, msg) = err("a = \"https://x\"\n");
        assert!(msg.contains("must be an inline table"), "{msg}");
        let (_, msg) = err("a = { tag = \"v\" }\n");
        assert!(msg.contains("needs `git` or `path`"), "{msg}");
        let (_, msg) = err("a = { path = \"p\", tag = \"v\" }\n");
        assert!(msg.contains("goes with `git`"), "{msg}");
        let (_, msg) = err("a = { git = 1 }\n");
        assert!(msg.contains("must be a string"), "{msg}");
        // A value git would read as an option, in the URL or a pin; a folder may start with `-`.
        let (line, msg) = err("\na = { git = \"-uhost:x\" }\n");
        assert_eq!(line, 3);
        assert!(msg.contains("the value of `git` must not start with `-`"), "{msg}");
        let (_, msg) = err("a = { git = \"https://x\", rev = \"--output=y\" }\n");
        assert!(msg.contains("the value of `rev` must not start with `-`"), "{msg}");
        assert!(declared("[dependencies]\na = { path = \"-lib\" }\n").is_ok());
    }

    /// The lock file written and read back, with `"` and `\` in its strings and an entry with no pin (design D2).
    #[test]
    fn the_lock_file_reads_back() {
        let entries = vec![
            Locked {
                name: "zed".into(),
                url: "https://h/x\"y\\z".into(),
                pin: Pin::Tag("v\"1\\".into()),
                commit: "a".repeat(40),
            },
            Locked {
                name: "alpha".into(),
                url: "git@h:a/b".into(),
                pin: Pin::Head,
                commit: "b".repeat(40),
            },
        ];
        let text = lock_text(&entries);
        assert!(text.starts_with("# Written by `qb64rust fetch`. Commit it with the project.\nversion = 1\n"));
        // Sorted by name.
        assert!(text.find("alpha").unwrap() < text.find("zed").unwrap());
        let mut read = parse_lock(text.as_bytes()).unwrap();
        read.sort_by(|a, b| b.name.cmp(&a.name));
        assert_eq!(read, entries);
        assert_eq!(parse_lock(b"version = 1\n"), Ok(vec![]));
    }

    /// A lock file of a newer version is refused with a message.
    #[test]
    fn a_newer_lock_file_is_refused() {
        let msg = parse_lock(b"version = 2\n").unwrap_err();
        assert!(matches!(msg, LockError::Unusable(_)), "{msg}");
        let msg = msg.to_string();
        assert!(msg.contains("version 2") && msg.contains("newer qb64rust"), "{msg}");
        assert!(!msg.contains("--update"), "{msg}");
        let msg = parse_lock(b"[[dependency]]\nname = \"a\"\n").unwrap_err().to_string();
        assert!(msg.contains("no `version`") && msg.contains("fetch --update"), "{msg}");
    }

    /// A lock file's `commit` is 40 or 64 hex digits: anything else, which would become a folder name in the cache, is
    /// refused.
    #[test]
    fn a_lock_commit_is_a_full_commit() {
        let entry = |commit: &str| {
            format!("version = 1\n[[dependency]]\nname = \"a\"\ngit = \"https://h/a\"\ncommit = \"{commit}\"\n")
        };
        assert!(parse_lock(entry(&"0a".repeat(20)).as_bytes()).is_ok());
        assert!(parse_lock(entry(&"0a".repeat(32)).as_bytes()).is_ok());
        for bad in [
            "../../../x",
            "32f2b70",
            "HEAD",
            "é".repeat(20).as_str(),
            "g".repeat(40).as_str(),
        ] {
            let msg = parse_lock(entry(bad).as_bytes()).unwrap_err().to_string();
            assert!(msg.contains("`commit` is 40 or 64 hex digits"), "{bad}: {msg}");
        }
    }

    /// The cache's folders (design D4): two URLs of one name apart, the commit's 12 digits.
    #[test]
    fn cache_folders() {
        let home = Path::new("cache");
        let commit = "0123456789abcdef0123456789abcdef01234567";
        let a = checkout_dir(home, "tb", "https://a/tb", commit);
        let b = checkout_dir(home, "tb", "https://b/tb", commit);
        assert_ne!(a, b);
        assert_eq!(a.file_name().unwrap(), "0123456789ab");
        let repo = a.parent().unwrap().file_name().unwrap().to_string_lossy().into_owned();
        assert!(repo.starts_with("tb-") && repo.len() == "tb-".len() + 16, "{repo}");
        assert_eq!(a.parent().unwrap().parent().unwrap(), home.join("checkouts"));
        assert_eq!(
            db_dir(home, "tb", "https://a/tb"),
            home.join("db").join(format!("{repo}.git"))
        );
    }

    /// `QB64RUST_DEPENDENCIES_HOME` names the cache. Read only: the tests never set the variable in this process.
    #[test]
    fn cache_home_from_the_variable() {
        if let Some(v) = std::env::var_os(CACHE_ENV).filter(|v| !v.is_empty()) {
            assert_eq!(cache_home(), Some(PathBuf::from(v)));
        } else {
            assert!(cache_home().is_none_or(|h| h.ends_with(Path::new("qb64rust").join("dependencies"))));
        }
    }

    /// A temporary folder of a test, removed when it ends.
    struct Temp(PathBuf);

    impl Temp {
        /// A new empty folder named after `name`.
        fn new(name: &str) -> Temp {
            let dir = std::env::temp_dir().join(format!("qb64rust-deps-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            Temp(dir)
        }
    }

    impl Drop for Temp {
        /// Removes the folder.
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// What a build finds (design D5): a current entry with its checkout, a changed pin, a missing entry, a checkout
    /// without its marker, a path dependency, and a dependency's own settings file (design D8).
    #[test]
    fn resolve_finds_what_a_build_uses() {
        let t = Temp::new("resolve");
        let home = t.0.join("cache");
        let commit = "c".repeat(40);
        let url = "https://h/tb";
        let done = checkout_dir(&home, "tb", url, &commit);
        std::fs::create_dir_all(&done).unwrap();
        std::fs::write(done.join(MARKER), "").unwrap();
        std::fs::write(done.join("qb64rust.toml"), "[project]\nedition = \"next\"\n").unwrap();
        let half = checkout_dir(&home, "half", url, &commit);
        std::fs::create_dir_all(&half).unwrap();
        std::fs::create_dir_all(t.0.join("libs/mine")).unwrap();
        let git = |name: &str, pin: Pin, line: u32| Declared {
            name: name.into(),
            source: Source::Git { url: url.into(), pin },
            line,
        };
        let declared = vec![
            git("tb", Pin::Tag("v1".into()), 1),
            git("moved", Pin::Tag("v2".into()), 2),
            git("missing", Pin::Head, 3),
            git("half", Pin::Head, 4),
            Declared {
                name: "mine".into(),
                source: Source::Path("libs/mine".into()),
                line: 5,
            },
            Declared {
                name: "gone".into(),
                source: Source::Path("libs/gone".into()),
                line: 6,
            },
        ];
        let locked = |name: &str, pin: Pin| Locked {
            name: name.into(),
            url: url.into(),
            pin,
            commit: commit.clone(),
        };
        let lock = vec![
            locked("tb", Pin::Tag("v1".into())),
            locked("moved", Pin::Tag("v1".into())),
            locked("half", Pin::Head),
        ];
        let deps = resolve_with(&t.0, &declared, Ok(&lock), Some(&home));
        let tb = &deps[0];
        assert_eq!(
            tb.folder.as_ref().ok(),
            qb64rust_syntax::program::canonical(&done).as_ref()
        );
        let next = qb64rust_base::edition::Edition::from_name("next").unwrap().defaults();
        assert_eq!((tb.encoding, tb.extensions), (next.encoding, next.extensions));
        let not_fetched = |n: &str| Err(format!("the dependency `{n}` is not fetched: run `qb64rust fetch`"));
        assert_eq!(deps[1].folder, not_fetched("moved"));
        assert_eq!(deps[2].folder, not_fetched("missing"));
        assert_eq!(deps[3].folder, not_fetched("half"));
        assert!(
            deps[4]
                .folder
                .as_ref()
                .is_ok_and(|f| f.ends_with(Path::new("libs").join("mine")))
        );
        assert_eq!((deps[4].encoding, deps[4].extensions), (None, Extensions::OFF));
        let gone = deps[5].folder.as_ref().unwrap_err();
        assert!(gone.contains("of the dependency `gone` does not exist"), "{gone}");
        // A lock file that cannot be used says so for each git dependency.
        let why = "bad lock".to_string();
        let deps = resolve_with(&t.0, &declared[..1], Err(&why), Some(&home));
        assert_eq!(
            deps[0].folder,
            Err("the dependency `tb` cannot be used: bad lock".into())
        );
    }

    /// The version in `git --version`'s output, and the check of the oldest git.
    #[test]
    fn git_versions() {
        assert_eq!(git_version("git version 2.46.0.windows.1\n"), Some((2, 46, 0)));
        assert_eq!(git_version("git version 2.39.5"), Some((2, 39, 5)));
        assert_eq!(git_version("git version 2.50"), Some((2, 50, 0)));
        assert_eq!(git_version("nothing"), None);
        assert!(git_version("git version 2.39.5").unwrap() < MIN_GIT);
        assert!(git_version("git version 2.45.1").unwrap() >= MIN_GIT);
    }

    /// The line of git's errors that a message shows.
    #[test]
    fn the_line_that_says_what_went_wrong() {
        let err = "Cloning into bare repository 'x'...\nfatal: '/no' does not appear to be a git repository\n\
                   fatal: Could not read from remote repository.\n\nPlease make sure you have the correct access rights\n\
                   and the repository exists.\n";
        assert_eq!(error_line(err), "fatal: '/no' does not appear to be a git repository");
        assert_eq!(error_line("error: one\nerror: two\n\n"), "error: two");
        assert_eq!(error_line("\n"), "no message");
    }

    /// No git: the spec's message (spec `compiler/dependencies`, "No git").
    #[test]
    fn no_git_gives_the_message() {
        let t = Temp::new("nogit");
        let Err(msg) = Git::find(&t.0.join("no-such-git"), t.0.join("hooks"), false) else {
            panic!("found a git");
        };
        assert!(
            msg.starts_with("git 2.45.1 or newer is needed to fetch dependencies"),
            "{msg}"
        );
    }

    /// A git URL that names a folder on disk (design D1).
    #[test]
    fn local_urls() {
        for local in ["file:///c/repo", "C:\\repo", "C:/repo", "../repo", "/srv/repo", "repo"] {
            assert!(is_local_url(local), "{local}");
        }
        for remote in [
            "https://github.com/a/b",
            "ssh://git@h/a",
            "git@github.com:a/b.git",
            "host:a/b",
        ] {
            assert!(!is_local_url(remote), "{remote}");
        }
    }
}
