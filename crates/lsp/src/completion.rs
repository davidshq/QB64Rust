//! `textDocument/completion` (design D6, D7 of `m5b-language-features`): the names the program sees at the cursor,
//! from the semantic index (the last one when none is ready for the current text), the built-ins as the table
//! spells them, and the reserved words; after `x.` for a variable of a user type, that type's members alone.

use crate::hover::{builtin_text, form, name_end};
use crate::index::{EntryKind, Indexed};
use lsp_types::{CompletionItem, CompletionItemKind, Documentation, MarkupContent, MarkupKind};
use qb64rust_base::FileId;
use qb64rust_builtins::{BUILTINS, Kind};
use std::collections::HashSet;

/// The items at `offset` (a file of the program and an offset in it, in the index's text), where `before` is the
/// current text of the cursor's line up to the cursor.
pub fn items(ix: Option<&Indexed>, offset: Option<(FileId, u32)>, before: &str) -> Vec<CompletionItem> {
    if let Some(base) = dotted_base(before) {
        return ix.map_or_else(Vec::new, |ix| members(ix, offset, base));
    }
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    if let Some(ix) = ix {
        // Where a value of one enum is expected, its members first (design D9 of `extensions-switch-enum`).
        if let Some(e) = expected_enum(ix, offset, before) {
            out.extend(enum_members(ix, e, true));
        }
        let body = offset.and_then(|(file, o)| ix.index.body_at(file, o));
        for (i, e) in ix.index.entries.iter().enumerate() {
            // A member only after its variable's dot; a label only in its own body.
            let shown = match e.kind {
                EntryKind::Member | EntryKind::EnumMember => false,
                EntryKind::Label => e.scope == body,
                _ => ix.index.visible_in(i, body),
            };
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
                ..CompletionItem::default()
            });
        }
    }
    // The extension's words, in the document's spelling, where it has `ENUM` on (spec `editor/language-server`,
    // "Enums in completion").
    let extensions = ix.zip(offset).and_then(|(ix, (file, _))| {
        let tree = ix.analysis.parsed.trees.iter().find(|t| t.file == file)?;
        tree.extensions.spelling(qb64rust_base::extensions::Feature::Enum)
    });
    if let Some(spelling) = extensions {
        let under = if spelling == qb64rust_base::extensions::Spelling::Underscore {
            "_"
        } else {
            ""
        };
        for (word, kind) in [
            ("ENUM", CompletionItemKind::KEYWORD),
            ("ENUMNAME$", CompletionItemKind::FUNCTION),
            ("ENUMVALID", CompletionItemKind::FUNCTION),
        ] {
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

/// The members of the user type of the variable `base` seen at `offset` (design D7); none when `base` is no such
/// variable.
fn members(ix: &Indexed, offset: Option<(FileId, u32)>, base: &str) -> Vec<CompletionItem> {
    let body = offset.and_then(|(file, o)| ix.index.body_at(file, o));
    let bare = |name: &str| name[..name_end(name.as_bytes())].to_ascii_uppercase();
    let base = base.to_ascii_uppercase();
    // After an enum's name, its members (spec `editor/language-server`, "After the enum's name and a dot").
    if let Some(e) = ix
        .index
        .entries
        .iter()
        .position(|e| e.kind == EntryKind::Enum && bare(&e.name) == base)
    {
        return enum_members(ix, e, false);
    }
    let found = ix.index.entries.iter().enumerate().find(|&(i, e)| {
        e.kind == EntryKind::Variable && e.user_type.is_some() && bare(&e.name) == base && ix.index.visible_in(i, body)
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
