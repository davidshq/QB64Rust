//! `textDocument/completion` (design D6, D7 of `m5b-language-features`): the names the program sees at the cursor,
//! from the semantic index (the last one when none is ready for the current text), the built-ins as the table
//! spells them, and the reserved words; after `x.` for a variable of a user type, that type's members alone.

use crate::hover::{builtin_text, form, keyword_text, name_end};
use crate::index::{EntryKind, Indexed};
use lsp_types::{CompletionItem, CompletionItemKind, Documentation, MarkupContent, MarkupKind};
use qb64rust_base::FileId;
use qb64rust_builtins::{BUILTINS, Kind};
use std::collections::HashSet;

/// The items at `offset` (a file of the program and an offset in it, in the index's text), where `before` is the
/// current text of the cursor's line up to the cursor.
pub fn items(ix: Option<&Indexed>, offset: Option<(FileId, u32)>, before: &str) -> Vec<CompletionItem> {
    if let (Some(ix), Some((file, _))) = (ix, offset) {
        if let Some(found) = import_items(ix, file, before) {
            return found;
        }
        if let Some(own) = export_items(ix, file, before) {
            return own;
        }
    }
    if let Some(base) = dotted_base(before) {
        return ix.map_or_else(Vec::new, |ix| members(ix, offset, base, dotted_owner(before)));
    }
    // A field's name inside `NEW City(` (design D11 of `ref-type`).
    if let Some((ix, name)) = ix.zip(new_type(before))
        && let Some(t) = ix.index.entries.iter().position(|e| {
            e.kind == EntryKind::Type && e.detail.starts_with("```qb64\nREF TYPE ") && e.name.eq_ignore_ascii_case(name)
        })
    {
        return (ix.index.entries.iter().enumerate())
            .filter(|(_, e)| e.kind == EntryKind::Member && e.user_type == Some(t))
            .map(|(i, _)| entry_item(ix, i))
            .collect();
    }
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    if let Some(ix) = ix {
        // Where a value of one enum is expected, its members first (design D9 of `extensions-switch-enum`).
        if let Some(e) = expected_enum(ix, offset, before) {
            out.extend(enum_members(ix, e, true));
        }
        // `BYREF` first, for an argument whose parameter has it, in a file that can write it (OpenSpec change
        // `parameter-passing`, design 6).
        let params_on = offset.is_some_and(|(file, _)| {
            ix.analysis
                .parsed
                .trees
                .iter()
                .any(|t| t.file == file && t.extensions.is_on(qb64rust_base::extensions::Feature::Params))
        });
        if params_on && crate::signature::byref_param_at(&ix.analysis, before) {
            seen.insert("BYREF".to_string());
            out.push(CompletionItem {
                label: "BYREF".to_string(),
                kind: Some(CompletionItemKind::KEYWORD),
                sort_text: Some("!BYREF".to_string()),
                ..CompletionItem::default()
            });
        }
        let body = offset.and_then(|(file, o)| ix.index.body_at(file, o));
        for (i, e) in ix.index.entries.iter().enumerate() {
            // A member only after its variable's dot; a label only in its own body.
            let shown = match e.kind {
                EntryKind::Member | EntryKind::EnumMember | EntryKind::Operation => false,
                EntryKind::Label => e.scope == body,
                _ => ix.index.visible_in(i, body, offset),
            };
            let shown = shown && offset.is_none_or(|(file, _)| seen_in_file(ix, i, file));
            if shown && seen.insert(e.name.to_ascii_uppercase()) {
                out.push(entry_item(ix, i));
            }
        }
    }
    for b in BUILTINS {
        let name = format!("{}{}", b.name, b.musthave.unwrap_or(""));
        if seen.insert(name.to_ascii_uppercase()) {
            let kind = match b.kind {
                Kind::Function => CompletionItemKind::FUNCTION,
                Kind::Sub => CompletionItemKind::KEYWORD,
            };
            out.push(CompletionItem {
                label: name,
                kind: Some(kind),
                detail: Some(form(b)),
                documentation: builtin_text(b.name.as_bytes()).map(markdown),
                ..CompletionItem::default()
            });
        }
    }
    for k in qb64rust_syntax::keywords() {
        if seen.insert((*k).to_string()) {
            out.push(CompletionItem {
                label: (*k).to_string(),
                kind: Some(CompletionItemKind::KEYWORD),
                documentation: keyword_text(k.as_bytes()).map(markdown),
                ..CompletionItem::default()
            });
        }
    }
    // The extensions' words, in the document's spelling, where it has the feature on (spec `editor/language-server`,
    // "Enums in completion" and "Modules in completion").
    use qb64rust_base::extensions::{Feature, Spelling};
    let words: [(Feature, &[(&str, CompletionItemKind)]); 5] = [
        (
            Feature::Enum,
            &[
                ("ENUM", CompletionItemKind::KEYWORD),
                ("ENUMNAME$", CompletionItemKind::FUNCTION),
                ("ENUMVALID", CompletionItemKind::FUNCTION),
            ],
        ),
        (
            Feature::Modules,
            &[
                ("MODULE", CompletionItemKind::KEYWORD),
                ("EXPORT", CompletionItemKind::KEYWORD),
                ("IMPORT", CompletionItemKind::KEYWORD),
                ("FROM", CompletionItemKind::KEYWORD),
            ],
        ),
        // The type words, for after `AS` ("Collections in completion"); the feature has one spelling.
        (
            Feature::Collections,
            &[
                ("LIST OF", CompletionItemKind::KEYWORD),
                ("MAP OF", CompletionItemKind::KEYWORD),
            ],
        ),
        (
            Feature::RefTypes,
            &[
                ("REF TYPE", CompletionItemKind::KEYWORD),
                ("NEW", CompletionItemKind::KEYWORD),
                ("NOTHING", CompletionItemKind::KEYWORD),
            ],
        ),
        (
            Feature::TryCatch,
            &[
                ("TRY", CompletionItemKind::KEYWORD),
                ("CATCH", CompletionItemKind::KEYWORD),
                ("FINALLY", CompletionItemKind::KEYWORD),
            ],
        ),
    ];
    for (feature, list) in words {
        let spelling = ix.zip(offset).and_then(|(ix, (file, _))| {
            let tree = ix.analysis.parsed.trees.iter().find(|t| t.file == file)?;
            tree.extensions.spelling(feature)
        });
        let Some(spelling) = spelling else {
            continue;
        };
        let under = if spelling == Spelling::Underscore { "_" } else { "" };
        for &(word, kind) in list {
            let label = format!("{under}{word}");
            if seen.insert(label.clone()) {
                out.push(CompletionItem {
                    label,
                    kind: Some(kind),
                    ..CompletionItem::default()
                });
            }
        }
    }
    out
}

/// `file` when it is a module's file; `None` for the files of the program (OpenSpec change `modules`).
fn module_file(ix: &Indexed, file: FileId) -> Option<FileId> {
    ix.index.modules.iter().any(|m| m.file == file).then_some(file)
}

/// Whether entry `i` is seen in `file` across modules (spec `language/modules`): a name of the file's own module or
/// program; a module's name or alias where an `IMPORT` line names it; another module's export where it is imported
/// bare (a use not after a dot).
fn seen_in_file(ix: &Indexed, i: usize, file: FileId) -> bool {
    let e = &ix.index.entries[i];
    if e.kind == EntryKind::Module {
        return e.uses().any(|s| s.file == file);
    }
    if module_file(ix, e.def.file) == module_file(ix, file) {
        return true;
    }
    let after_dot = |s: qb64rust_base::Span| {
        let before = &ix.analysis.map.file(s.file).bytes[..s.start as usize];
        before.iter().rev().find(|b| !b.is_ascii_whitespace()) == Some(&b'.')
    };
    e.uses().any(|s| s.file == file && !after_dot(s))
}

/// Whether entry `e` is a name a module may export: a procedure, a type, an enum, or a variable or constant of the
/// top level.
fn exportable(e: &crate::index::Entry) -> bool {
    match e.kind {
        EntryKind::Procedure | EntryKind::Type | EntryKind::Enum => true,
        EntryKind::Variable | EntryKind::Constant => e.scope.is_none(),
        _ => false,
    }
}

/// In an `EXPORT` line, the module's own names, without their suffixes, as the line writes them.
fn export_items(ix: &Indexed, file: FileId, before: &str) -> Option<Vec<CompletionItem>> {
    let upper = before.trim_start().to_ascii_uppercase();
    if !(upper.starts_with("EXPORT ") || upper.starts_with("_EXPORT ")) {
        return None;
    }
    let mut seen = HashSet::new();
    let items = ix
        .index
        .entries
        .iter()
        .enumerate()
        .filter(|(_, e)| e.def.file == file && exportable(e))
        .filter_map(|(i, e)| {
            let bare = &e.name[..name_end(e.name.as_bytes())];
            seen.insert(bare.to_ascii_uppercase()).then(|| CompletionItem {
                label: bare.to_string(),
                ..entry_item(ix, i)
            })
        })
        .collect();
    Some(items)
}

/// After `IMPORT` and after `FROM` in an `IMPORT` line, the modules found where the import would look: the `.bas`
/// files of the document's folder and of the settings file's folder whose first statement is a `MODULE` line, by
/// that line's name. `None` elsewhere in the line.
fn import_items(ix: &Indexed, file: FileId, before: &str) -> Option<Vec<CompletionItem>> {
    let upper = before.trim_start().to_ascii_uppercase();
    let rest = upper
        .strip_prefix("IMPORT ")
        .or_else(|| upper.strip_prefix("_IMPORT "))?;
    let words: Vec<&str> = rest.split_whitespace().collect();
    let typed = words.len() - usize::from(!rest.ends_with(' ') && !words.is_empty());
    if typed != 0 && !matches!(words[typed - 1], "FROM" | "_FROM") {
        return None;
    }
    let path = crate::uri::to_path(&ix.analysis.info(file).uri)?;
    let mut folders: Vec<std::path::PathBuf> = path.parent().map(std::path::Path::to_path_buf).into_iter().collect();
    folders.extend(ix.analysis.project_folder.clone());
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for dir in folders {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        let mut found: Vec<std::path::PathBuf> = entries
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("bas")) && *p != path)
            .collect();
        found.sort();
        for p in found {
            let Some(name) = std::fs::read(&p).ok().and_then(|b| module_name(&b)) else {
                continue;
            };
            if seen.insert(name.to_ascii_uppercase()) {
                out.push(CompletionItem {
                    label: name,
                    kind: Some(CompletionItemKind::MODULE),
                    detail: p.file_name().map(|f| f.to_string_lossy().into_owned()),
                    ..CompletionItem::default()
                });
            }
        }
    }
    Some(out)
}

/// The name of a file's `MODULE` line when it is the file's first statement (blank lines, comments and
/// metacommands may stand before it).
pub(crate) fn module_name(bytes: &[u8]) -> Option<String> {
    for line in bytes.split(|&b| b == b'\n') {
        let t = line.trim_ascii();
        if t.is_empty() || t[0] == b'\'' || t[0] == b'$' {
            continue;
        }
        let word_end = |s: &[u8]| {
            s.iter()
                .position(|b| !(b.is_ascii_alphanumeric() || *b == b'_'))
                .unwrap_or(s.len())
        };
        let first = &t[..word_end(t)];
        if !(first.eq_ignore_ascii_case(b"MODULE") || first.eq_ignore_ascii_case(b"_MODULE")) {
            return None;
        }
        let rest = t[first.len()..].trim_ascii_start();
        let name = &rest[..word_end(rest)];
        return (!name.is_empty()).then(|| qb64rust_base::show_bytes(name));
    }
    None
}

/// The enum whose value is expected at the cursor, as its entry: after `x =` for a variable of the enum, in a
/// `CASE` of a `SELECT CASE` over it, and as the first index of an array it declares (`cash(`).
fn expected_enum(ix: &Indexed, offset: Option<(FileId, u32)>, before: &str) -> Option<usize> {
    let trimmed = before.trim_start();
    let upper = trimmed.to_ascii_uppercase();
    let entry_named = |name: &str, kind: EntryKind| {
        let name = name.trim().to_ascii_uppercase();
        ix.index
            .entries
            .iter()
            .position(|e| e.kind == kind && e.name[..name_end(e.name.as_bytes())].eq_ignore_ascii_case(&name))
    };
    let is_enum = |i: usize| ix.index.entries[i].kind == EntryKind::Enum;
    if upper.starts_with("CASE ") || upper == "CASE" {
        let (file, at) = offset?;
        return ix
            .index
            .enum_selects
            .iter()
            .filter(|(s, _)| s.file == file && s.start <= at && at <= s.end)
            .min_by_key(|(s, _)| s.end - s.start)
            .map(|&(_, e)| e);
    }
    if let Some((lhs, rhs)) = trimmed.split_once('=')
        && rhs.trim().bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
        && let Some(v) = entry_named(lhs, EntryKind::Variable)
    {
        return ix.index.entries[v].user_type.filter(|&e| is_enum(e));
    }
    let open = trimmed.rfind('(')?;
    let rest = &trimmed[open + 1..];
    if !rest
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'.')
    {
        return None;
    }
    let head = &trimmed[..open];
    let name_start = head
        .rfind(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '.'))
        .map_or(0, |i| i + 1);
    let array = entry_named(&head[name_start..], EntryKind::Variable)?;
    ix.index.enum_arrays.iter().find(|&&(a, _)| a == array).map(|&(_, e)| e)
}

/// The members of the enum entry `e` as items: `Red` after `Hue.`, or `Hue.Red` (`qualified`) where a value of it is
/// expected, then first in the list.
fn enum_members(ix: &Indexed, e: usize, qualified: bool) -> Vec<CompletionItem> {
    let owner = &ix.index.entries[e].name;
    ix.index
        .entries
        .iter()
        .enumerate()
        .filter(|(_, m)| m.kind == EntryKind::EnumMember && m.user_type == Some(e))
        .map(|(i, m)| {
            let mut item = entry_item(ix, i);
            if qualified {
                item.label = format!("{owner}.{}", m.name);
                item.sort_text = Some(format!("!{}", item.label));
            }
            item
        })
        .collect()
}

/// The name before a dot that ends `before` with a partial name after it (`p.` or `p.x`), if any.
fn dotted_base(before: &str) -> Option<&str> {
    let b = before.as_bytes();
    let is_name = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    let mut i = b.len();
    while i > 0 && is_name(b[i - 1]) {
        i -= 1;
    }
    if i == 0 || b[i - 1] != b'.' {
        return None;
    }
    let dot = i - 1;
    let mut start = dot;
    while start > 0 && is_name(b[start - 1]) {
        start -= 1;
    }
    (start < dot && b[start].is_ascii_alphabetic()).then(|| &before[start..dot])
}

/// The type named by a `NEW` whose parentheses are open at the end of `before`, where a field's name is expected:
/// `City` of `NEW City(` and of `NEW World.City(n = 1, ar`. `None` after a field's `=`.
fn new_type(before: &str) -> Option<&str> {
    // Where each open parenthesis or bracket stands, and the last comma or `=` inside it.
    let mut open: Vec<(usize, u8)> = Vec::new();
    let mut quoted = false;
    for (i, c) in before.bytes().enumerate() {
        match c {
            b'"' => quoted = !quoted,
            _ if quoted => {}
            b'(' | b'[' => open.push((i, c)),
            b')' | b']' => {
                open.pop();
            }
            b',' | b'=' => {
                if let Some(last) = open.last_mut() {
                    last.1 = c;
                }
            }
            _ => {}
        }
    }
    let &(at, mark) = open.last()?;
    if quoted || before.as_bytes()[at] != b'(' || mark == b'=' {
        return None;
    }
    let mut words = before[..at].split_ascii_whitespace().rev();
    let name = words.next()?;
    let word = words
        .next()?
        .rsplit(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .next()?;
    (word.eq_ignore_ascii_case("NEW") || word.eq_ignore_ascii_case("_NEW"))
        .then(|| name.rsplit('.').next().unwrap_or(name))
}

/// What stands before [`dotted_base`] and its dot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Owner<'a> {
    /// Nothing: the base is the first name, as `names` in `names.Ad`.
    None,
    /// A plain name, as `t` in `t.members.Ad`.
    Name(&'a str),
    /// Something else, as `ts(1)` in `ts(1).members.Ad`, which is not followed.
    Other,
}

/// What stands before [`dotted_base`] and its dot.
fn dotted_owner(before: &str) -> Owner<'_> {
    let is_name = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    let partial = before.bytes().rev().take_while(|&c| is_name(c)).count();
    let Some(dot) = before.len().checked_sub(partial + 1) else {
        return Owner::None;
    };
    let head = &before[..dot];
    if let Some(name) = dotted_base(head) {
        return Owner::Name(name);
    }
    let base = head.bytes().rev().take_while(|&c| is_name(c)).count();
    if head[..head.len() - base].ends_with('.') {
        Owner::Other
    } else {
        Owner::None
    }
}

/// The members of the user type of the variable `base` seen at `offset` (design D7); none when `base` is no such
/// variable. `owner` is what stands before `base` and its dot ([`dotted_owner`]).
fn members(ix: &Indexed, offset: Option<(FileId, u32)>, base: &str, owner: Owner) -> Vec<CompletionItem> {
    let body = offset.and_then(|(file, o)| ix.index.body_at(file, o));
    let bare = |name: &str| name[..name_end(name.as_bytes())].to_ascii_uppercase();
    let base = base.to_ascii_uppercase();
    // After an imported module's name or alias, its exports only (spec `editor/language-server`, "After the module's
    // name").
    if let Some((file, _)) = offset
        && let Some(m) = ix.index.modules.iter().find(|m| {
            let e = &ix.index.entries[m.entry];
            bare(&e.name) == base && e.uses().any(|s| s.file == file)
        })
    {
        return m.exports.iter().map(|&i| entry_item(ix, i)).collect();
    }
    // After an enum's name, its members (spec `editor/language-server`, "After the enum's name and a dot").
    if let Some(e) = ix
        .index
        .entries
        .iter()
        .position(|e| e.kind == EntryKind::Enum && bare(&e.name) == base)
    {
        return enum_members(ix, e, false);
    }
    // After a list or map variable or member, its type's operations (spec `editor/language-server`, "Collections in
    // completion"). The entry's type is as the program writes it: `LIST OF STRING`, `MAP OF STRING TO LONG`. A
    // member counts only after a variable or member of the type it belongs to (`t.members.`), since another type
    // may have a member of the same name that is no list. After an element or an item (`ts(1).members.`) any
    // member of the name counts.
    let owner_name = match owner {
        Owner::Name(name) => Some(name.to_ascii_uppercase()),
        Owner::None | Owner::Other => None,
    };
    let owner_types: Vec<usize> = owner_name.as_ref().map_or_else(Vec::new, |owner| {
        let type_named = |ty: &str| {
            ix.index
                .entries
                .iter()
                .position(|t| t.kind == EntryKind::Type && t.name.eq_ignore_ascii_case(ty))
        };
        ix.index
            .entries
            .iter()
            .enumerate()
            .filter(|&(_, e)| bare(&e.name) == *owner)
            .filter_map(|(i, e)| match e.kind {
                EntryKind::Variable if ix.index.visible_in(i, body, offset) => e.user_type,
                EntryKind::Member => type_named(&e.ty),
                _ => None,
            })
            .collect()
    });
    // A variable stands first, or after a module's name (`Words.seen.`).
    let variable_here = match &owner_name {
        None => owner == Owner::None,
        Some(o) => ix
            .index
            .modules
            .iter()
            .any(|m| bare(&ix.index.entries[m.entry].name) == *o),
    };
    let coll = ix.index.entries.iter().enumerate().find_map(|(i, e)| {
        let seen = match e.kind {
            EntryKind::Variable => variable_here && ix.index.visible_in(i, body, offset),
            EntryKind::Member => match owner {
                Owner::Name(_) => e.user_type.is_some_and(|t| owner_types.contains(&t)),
                Owner::Other => true,
                Owner::None => false,
            },
            _ => false,
        };
        let ty = e.ty.to_ascii_uppercase();
        let kind = if ty.ends_with("()") {
            None
        } else if ty.starts_with("LIST OF ") {
            Some(qb64rust_builtins::collections::Owner::List)
        } else if ty.starts_with("MAP OF ") {
            Some(qb64rust_builtins::collections::Owner::Map)
        } else {
            None
        };
        kind.filter(|_| seen && bare(&e.name) == base)
    });
    if let Some(kind) = coll {
        return qb64rust_builtins::collections::ops_of(kind)
            .map(|r| CompletionItem {
                label: r.name.to_string(),
                kind: Some(CompletionItemKind::METHOD),
                detail: Some(r.form.to_string()),
                documentation: Some(markdown(r.doc.to_string())),
                ..CompletionItem::default()
            })
            .collect();
    }
    let found = ix.index.entries.iter().enumerate().find(|&(i, e)| {
        e.kind == EntryKind::Variable
            && e.user_type.is_some()
            && bare(&e.name) == base
            && ix.index.visible_in(i, body, offset)
    });
    let Some((_, var)) = found else {
        return Vec::new();
    };
    let ty = var.user_type;
    ix.index
        .entries
        .iter()
        .enumerate()
        .filter(|(_, e)| e.kind == EntryKind::Member && e.user_type == ty)
        .map(|(i, _)| entry_item(ix, i))
        .collect()
}

/// The item of a symbol: its name as defined, its kind, its type, and its hover text.
fn entry_item(ix: &Indexed, i: usize) -> CompletionItem {
    let e = &ix.index.entries[i];
    let kind = match e.kind {
        EntryKind::Variable => CompletionItemKind::VARIABLE,
        EntryKind::Constant => CompletionItemKind::CONSTANT,
        EntryKind::Procedure => CompletionItemKind::FUNCTION,
        EntryKind::Label => CompletionItemKind::REFERENCE,
        EntryKind::Type => CompletionItemKind::STRUCT,
        EntryKind::Member => CompletionItemKind::FIELD,
        EntryKind::Enum => CompletionItemKind::ENUM,
        EntryKind::EnumMember => CompletionItemKind::ENUM_MEMBER,
        EntryKind::Module => CompletionItemKind::MODULE,
        EntryKind::Operation => CompletionItemKind::METHOD,
    };
    CompletionItem {
        label: e.name.clone(),
        kind: Some(kind),
        detail: (!e.ty.is_empty()).then(|| e.ty.clone()),
        documentation: Some(markdown(e.detail.clone())),
        ..CompletionItem::default()
    }
}

fn markdown(value: String) -> Documentation {
    Documentation::MarkupContent(MarkupContent {
        kind: MarkupKind::Markdown,
        value,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_name_before_a_dot() {
        assert_eq!(dotted_base("    p."), Some("p"));
        assert_eq!(dotted_base("x = pt.y"), Some("pt"));
        assert_eq!(dotted_base("x = 1."), None);
        assert_eq!(dotted_base("PRINT a"), None);
        assert_eq!(dotted_base("."), None);
    }

    #[test]
    fn the_type_of_an_open_new() {
        assert_eq!(new_type("DIM c AS City = NEW City("), Some("City"));
        assert_eq!(new_type("c = _new World.City(a = f(1, 2), ar"), Some("City"));
        assert_eq!(new_type("cities.Add(NEW City (a = 1, b = \"(=\", "), Some("City"));
        assert_eq!(new_type("c = NEW City(a = "), None, "a value is expected");
        assert_eq!(new_type("c = NEW City(a = f("), None);
        assert_eq!(new_type("c = NEW City(a = 1)"), None);
        assert_eq!(new_type("DIM renew City("), None);
        assert_eq!(new_type("PRINT \"NEW City("), None);
    }

    #[test]
    fn the_name_before_the_base() {
        assert_eq!(dotted_owner("    t.members.Ad"), Owner::Name("t"));
        assert_eq!(dotted_owner("c.t.members."), Owner::Name("t"));
        assert_eq!(dotted_owner("x = names."), Owner::None);
        assert_eq!(dotted_owner("p."), Owner::None);
        assert_eq!(dotted_owner("ts(1).members.Ad"), Owner::Other);
        assert_eq!(dotted_owner("grid[0].members."), Owner::Other);
    }

    #[test]
    fn the_name_of_a_module_line() {
        assert_eq!(
            module_name(b"$EXTENSIONS:MODULES\r\n' words\r\n\r\nMODULE Words\r\n"),
            Some("Words".into())
        );
        assert_eq!(module_name(b"_module lists 'x\n"), Some("lists".into()));
        assert_eq!(module_name(b"PRINT 1\nMODULE Words\n"), None);
        assert_eq!(module_name(b"MODULE\n"), None);
        assert_eq!(module_name(b""), None);
    }

    #[test]
    fn built_ins_and_keywords_without_an_index() {
        let items = items(None, None, "x = _rg");
        let rgb = items.iter().find(|i| i.label == "_RGB32").expect("_RGB32");
        assert_eq!(rgb.kind, Some(CompletionItemKind::FUNCTION));
        assert!(items.iter().any(|i| i.label == "Left$"));
        assert!(
            items
                .iter()
                .any(|i| i.label == "FOR" && i.kind == Some(CompletionItemKind::KEYWORD))
        );
        let names: Vec<String> = items.iter().map(|i| i.label.to_ascii_uppercase()).collect();
        let unique: HashSet<&String> = names.iter().collect();
        assert_eq!(names.len(), unique.len(), "each name once");
    }
}
