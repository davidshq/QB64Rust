//! `textDocument/hover` (design D3 of `m5b-language-features`): a symbol's text from the semantic index, else a
//! built-in's form from the built-in table, else nothing. After a built-in's form, and alone for a keyword, the
//! first sentence of its page of the project's own language reference (`help_table.rs`) and a link to that page on
//! the project's website. No QB64pe wiki text: the wiki has no license. A procedure's header is followed by the
//! comment lines just above it.

use crate::analysis::Analysis;
use crate::help_table::{PAGES, WORDS};
use crate::index::{EntryKind, Indexed};
use lsp_types::{Hover, HoverContents, MarkupContent, MarkupKind};
use qb64rust_base::{FileId, Span};
use qb64rust_builtins::{Builtin, Kind};
use qb64rust_syntax::SyntaxKind;
use std::fmt::Write as _;

/// Where the pages of the language reference are on the project's website (`..\qb64rust-website`): a page is this
/// address, its name and a `/` (`docs\reference\entries\_clamp.md` is `…/reference/_clamp/`).
pub const REFERENCE_SITE: &str = "https://davidshq.github.io/qb64rust-website/docs/reference/";

/// The address of a page of the language reference on the website.
pub fn page_url(page: &str) -> String {
    format!("{REFERENCE_SITE}{page}/")
}

/// The hover at `offset` of the program's file `file`.
pub fn hover(ix: &Indexed, file: FileId, offset: u32) -> Option<Hover> {
    let (text, span) = match ix.index.entry_near(file, offset) {
        Some((id, span)) => {
            let e = &ix.index.entries[id];
            let mut text = e.detail.clone();
            if e.kind == EntryKind::Procedure
                && let Some(doc) = comments_above(&ix.analysis, e.def)
            {
                write!(text, "\n\n{doc}").unwrap();
            }
            (text, span)
        }
        None => {
            let (span, word) =
                word_at(&ix.analysis, file, offset).or_else(|| metacommand_at(&ix.analysis, file, offset))?;
            (builtin_text(&word).or_else(|| keyword_text(&word))?, span)
        }
    };
    Some(Hover {
        contents: HoverContents::Markup(MarkupContent {
            kind: MarkupKind::Markdown,
            value: text,
        }),
        range: Some(ix.analysis.range(span)),
    })
}

/// The comment lines just above the line of `name` (a procedure's name in its header), as Markdown: the run of
/// lines that are only a comment (`'` or `REM`), up to a blank line, a line of code or a metacommand (`'$…`). Each
/// line's text is shown as written, Markdown's characters escaped, one line per line; a line of only signs
/// (`'-----`) is left out. `None` when there is no such line.
fn comments_above(a: &Analysis, name: Span) -> Option<String> {
    let file = a.map.file(name.file);
    let (line, _) = file.line_col(name.start);
    let open = a.info(name.file).open;
    let utf8 = open == Some(crate::encoding::Encoding::Utf8)
        || a.tree(name.file)
            .is_some_and(|t| qb64rust_syntax::encoding::file_encoding(&a.map, name.file, t.encoding).is_utf8());
    let encoding = open.unwrap_or(crate::encoding::Encoding::DEFAULT);
    let mut lines = Vec::new();
    // `line` is 1-based: the line above the header is 0-based `line - 2`.
    for above in (0..line.saturating_sub(1)).rev() {
        let Some((start, end)) = file.line_content(above) else {
            break;
        };
        let Some(text) = comment_text(&file.bytes[start as usize..end as usize]) else {
            break;
        };
        lines.push(decode_comment(text, utf8, encoding));
    }
    lines.reverse();
    let shown: Vec<String> = lines
        .iter()
        .filter(|l| l.chars().any(char::is_alphanumeric))
        .map(|l| escape_markdown(l))
        .collect();
    (!shown.is_empty()).then(|| shown.join("  \n"))
}

/// The text of a line that is only a comment, after its `'` or `REM` and one blank; `None` for any other line and
/// for a metacommand in a comment.
fn comment_text(line: &[u8]) -> Option<&[u8]> {
    let line = line.trim_ascii();
    let rest = if let Some(rest) = line.strip_prefix(b"'") {
        rest
    } else if line.len() >= 3
        && line[..3].eq_ignore_ascii_case(b"REM")
        && line.get(3).is_none_or(|b| b.is_ascii_whitespace())
    {
        &line[3..]
    } else {
        return None;
    };
    if rest.trim_ascii_start().starts_with(b"$") {
        return None;
    }
    Some(rest.strip_prefix(b" ").unwrap_or(rest).trim_ascii_end())
}

/// A comment's bytes as text: UTF-8 in a file declared UTF-8 or open in the editor as UTF-8, else the characters of
/// the document's single-byte encoding (code page 437 for a file read from disk), as the editor shows them.
#[expect(
    clippy::disallowed_methods,
    reason = "a comment of a file declared UTF-8, shown in the hover"
)]
fn decode_comment(bytes: &[u8], utf8: bool, encoding: crate::encoding::Encoding) -> String {
    if utf8 {
        return String::from_utf8_lossy(bytes).into_owned();
    }
    encoding
        .decode(bytes)
        .unwrap_or_else(|| String::from_utf8_lossy(bytes).into_owned())
}

/// `text` with every character that Markdown may read as markup escaped by a backslash.
fn escape_markdown(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if "\\`*_{}[]<>()#+-.!|~".contains(c) {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

/// The word at `offset` (or just before it) of the file `file`: a name with its suffix, as the lexer reads one.
pub(crate) fn word_at(a: &Analysis, file: FileId, offset: u32) -> Option<(Span, Vec<u8>)> {
    let main = a.tree(file)?;
    let bytes = &a.map.file(main.file).bytes;
    let covers = |s: Span, at: u32| s.start <= at && at < s.end;
    let tokens = main.root().tokens();
    let tok = tokens
        .iter()
        .find(|t| covers(t.span, offset))
        .filter(|t| is_word(&bytes[t.span.start as usize..t.span.end as usize]))
        .or_else(|| {
            let before = offset.checked_sub(1)?;
            tokens.iter().find(|t| covers(t.span, before))
        })?;
    let text = &bytes[tok.span.start as usize..tok.span.end as usize];
    is_word(text).then(|| (tok.span, text.to_vec()))
}

/// The metacommand at `offset` (or just before it) of the file `file`, such as `$CONSOLE` anywhere in `$CONSOLE:ONLY`,
/// also one in a comment (`'$INCLUDE:'a.bi'`).
pub(crate) fn metacommand_at(a: &Analysis, file: FileId, offset: u32) -> Option<(Span, Vec<u8>)> {
    let tokens = a.tree(file)?.root().tokens();
    let tok = tokens
        .iter()
        .filter(|t| matches!(t.kind, SyntaxKind::Metacommand | SyntaxKind::MetaComment))
        .find(|t| t.span.start <= offset && offset <= t.span.end)?;
    let text = a.map.text(tok.span);
    let name = &text[text.iter().position(|b| *b == b'$')?..];
    let end = 1 + name_end(&name[1..]);
    Some((tok.span, name[..end].to_vec()))
}

/// A name, possibly with a type suffix: a letter or `_` first, then letters, digits, `_` and `.`, then suffix
/// characters.
fn is_word(text: &[u8]) -> bool {
    let end = name_end(text);
    end > 0
        && (text[0].is_ascii_alphabetic() || text[0] == b'_')
        && text[end..].iter().all(|b| b"$%&!#~`0123456789".contains(b))
}

/// The length of a name without its suffix.
pub(crate) fn name_end(text: &[u8]) -> usize {
    text.iter()
        .position(|b| !(b.is_ascii_alphanumeric() || *b == b'_' || *b == b'.'))
        .unwrap_or(text.len())
}

/// The forms of the built-in named `word` (suffix ignored), one per entry of the table, as Markdown; `None` when the
/// table has none.
pub fn builtin_text(word: &[u8]) -> Option<String> {
    let name = &word[..name_end(word)];
    let forms: Vec<String> = qb64rust_builtins::find_any(name).map(form).collect();
    if forms.is_empty() {
        return None;
    }
    let mut out = String::from("```qb64\n");
    for f in &forms {
        writeln!(out, "{f}").unwrap();
    }
    out.push_str("```\nBuilt-in.");
    if let Some(page) = help_page(word) {
        if page.about {
            write!(out, "\n\n{}", page.sentence).unwrap();
        }
        write!(out, "\n\nFrom {}. {}", page.origin.name(), page_link(page)).unwrap();
    }
    Some(out)
}

/// The hover of a keyword that is not a built-in (`FOR`, `CASE`): the first sentence of its page and the link to
/// it, when the sentence is about the word; `None` for a word covered beside another (`TO` on the page of `FOR`) or
/// with no page.
pub(crate) fn keyword_text(word: &[u8]) -> Option<String> {
    help_page(word)
        .filter(|p| p.about)
        .map(|p| format!("{}\n\nFrom {}. {}", p.sentence, p.origin.name(), page_link(p)))
}

/// The Markdown link to a page of the language reference on the website.
fn page_link(page: HelpPage) -> String {
    format!("[Language reference]({})", page_url(page.name))
}

/// The BASIC a word comes from (`[origin]` in `tools\reference\words.toml`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Origin {
    /// QuickBASIC 4.5 has it.
    QuickBasic,
    /// QB64 or QB64pe added it.
    Qb64pe,
    /// This project added it.
    Qb64rust,
}

impl Origin {
    /// Its name, as the hover and the completion list show it.
    pub fn name(self) -> &'static str {
        match self {
            Origin::QuickBasic => "QuickBASIC 4.5",
            Origin::Qb64pe => "QB64pe",
            Origin::Qb64rust => "QB64Rust",
        }
    }
}

/// A word's page of the language reference (`help_table.rs`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct HelpPage {
    /// The page's name, its file name without `.md`: `_clamp`, `select-case`.
    pub name: &'static str,
    /// The first sentence of its summary, as Markdown.
    pub sentence: &'static str,
    /// Whether the sentence is about the word, not only beside it.
    pub about: bool,
    /// Where the word comes from.
    pub origin: Origin,
}

/// The page of `word`, in any case and with its suffix (`left$`, `_Clamp`, `CASE`).
pub(crate) fn help_page(word: &[u8]) -> Option<HelpPage> {
    let upper = word.to_ascii_uppercase();
    let i = WORDS.binary_search_by(|(w, ..)| w.as_bytes().cmp(&upper)).ok()?;
    let (_, page, about, origin) = WORDS[i];
    let (name, sentence) = PAGES[usize::from(page)];
    Some(HelpPage {
        name,
        sentence,
        about,
        origin,
    })
}

/// One built-in's form: `Left$(STRING, LONG) AS STRING`, `Cls [LONG][,[_UNSIGNED LONG][,LONG]]`. With a
/// `specialformat`, each `?` is the next argument's type and each `{word}` a word written as it is; without one,
/// the arguments in order, an optional one in brackets.
pub fn form(b: &Builtin) -> String {
    form_parts(b).0
}

/// [`form`] and where each argument stands in it, as byte ranges (the form is ASCII): one per argument slot, an
/// optional one with its brackets. For a `specialformat` that is a plain list, each slot's type; for any other, no
/// ranges, since commas do not count its arguments (`LINE (?,?)-(?,?)`).
pub(crate) fn form_parts(b: &Builtin) -> (String, Vec<(usize, usize)>) {
    let name = format!("{}{}", b.name, b.musthave.unwrap_or(""));
    let mut ranges = Vec::new();
    let args = match b.specialformat {
        Some(f) => {
            // A format of slots, commas and brackets only (`[?],?,?` of `INSTR`) is a plain list: commas count
            // its arguments, so each slot is marked.
            let list = f.chars().all(|c| "?,[]".contains(c));
            let mut types = b.arg_types.iter();
            let mut out = String::new();
            for c in f.chars() {
                match c {
                    '?' => {
                        let start = out.len();
                        out.push_str(types.next().copied().unwrap_or("?"));
                        if list {
                            ranges.push((start, out.len()));
                        }
                    }
                    '{' | '}' => {}
                    ',' => out.push_str(", "),
                    _ => out.push(c),
                }
            }
            out
        }
        None => {
            let optional = b.optional.unwrap_or(&[]);
            let mut out = String::new();
            for (i, t) in b.arg_types.iter().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                let start = out.len();
                if optional.get(i) == Some(&true) {
                    write!(out, "[{t}]").unwrap();
                } else {
                    out.push_str(t);
                }
                ranges.push((start, out.len()));
            }
            out
        }
    };
    let (text, args_at) = match (b.kind, b.ret) {
        (Kind::Function, Some(ret)) if args.is_empty() => (format!("{name} AS {ret}"), 0),
        (Kind::Function, Some(ret)) => (format!("{name}({args}) AS {ret}"), name.len() + 1),
        _ if args.is_empty() => (name, 0),
        _ => (format!("{name} {args}"), name.len() + 1),
    };
    let ranges = ranges.into_iter().map(|(s, e)| (s + args_at, e + args_at)).collect();
    (text, ranges)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forms_of_built_ins() {
        let text = |w: &str| builtin_text(w.as_bytes());
        assert!(
            text("left$")
                .unwrap()
                .starts_with("```qb64\nLeft$(STRING, LONG) AS STRING\n```\nBuilt-in.\n\n`LEFT$")
        );
        assert!(
            text("_RGB32")
                .unwrap()
                .contains("_RGB32(LONG, LONG, LONG, LONG) AS _UNSIGNED LONG")
        );
        assert!(text("instr").unwrap().contains("InStr([LONG], STRING, STRING) AS LONG"));
        assert!(text("CLS").unwrap().contains("Cls [LONG][, [_UNSIGNED LONG][, LONG]]"));
        assert_eq!(text("FOR"), None);
        assert_eq!(text("notabuiltin"), None);
    }

    /// A built-in with a page gains its first sentence; a keyword gives its page's sentence; a word covered beside
    /// another, or with no page, gives none.
    #[test]
    fn sentences_of_the_reference() {
        let clamp = builtin_text(b"_CLAMP").unwrap();
        assert!(
            clamp.contains("_CLAMP(") && clamp.contains("holds a value between two bounds"),
            "{clamp}"
        );
        let max = builtin_text(b"_max").unwrap();
        assert!(max.contains("`_MAX` the greater"), "{max}");
        assert!(
            max.ends_with("[Language reference](https://davidshq.github.io/qb64rust-website/docs/reference/_min/)"),
            "{max}"
        );
        let for_ = keyword_text(b"FOR").unwrap();
        assert!(for_.starts_with("`FOR` repeats statements"), "{for_}");
        assert!(
            for_.ends_with("(https://davidshq.github.io/qb64rust-website/docs/reference/for/)"),
            "{for_}"
        );
        assert!(keyword_text(b"case").unwrap().starts_with("`SELECT CASE`"));
        assert_eq!(keyword_text(b"TO"), None);
        assert!(for_.contains("\n\nFrom QuickBASIC 4.5. ["), "{for_}");
        assert!(clamp.contains("\n\nFrom QB64pe. ["), "{clamp}");
        assert!(keyword_text(b"TRY").unwrap().contains("\n\nFrom QB64Rust. ["));
        assert_eq!(keyword_text(b"notakeyword"), None);
        assert_eq!(help_page(b"TO").map(|p| p.name), Some("for"));
    }

    /// The table is in order of word, for the binary search, and every page index is in range.
    #[test]
    fn the_table_is_sorted() {
        assert!(WORDS.windows(2).all(|w| w[0].0 < w[1].0));
        assert!(WORDS.iter().all(|(_, p, ..)| usize::from(*p) < PAGES.len()));
        assert!(PAGES.windows(2).all(|w| w[0].0 < w[1].0));
    }

    /// A comment line's text, and the lines that end the run above a header.
    #[test]
    fn comment_lines() {
        assert_eq!(comment_text(b"  ' Moves the player."), Some(&b"Moves the player."[..]));
        assert_eq!(comment_text(b"REM  two blanks"), Some(&b" two blanks"[..]));
        assert_eq!(comment_text(b"rem"), Some(&b""[..]));
        assert_eq!(comment_text(b"'$DYNAMIC"), None, "a metacommand");
        assert_eq!(comment_text(b"REM $INCLUDE: 'a.bi'"), None, "a metacommand");
        assert_eq!(comment_text(b"REMARK = 1"), None, "a variable");
        assert_eq!(comment_text(b"x = 1 ' set x"), None, "code");
        assert_eq!(comment_text(b""), None, "blank");
        assert_eq!(escape_markdown("a*b_c [x]"), "a\\*b\\_c \\[x\\]");
    }

    #[test]
    fn words() {
        assert!(is_word(b"count%"));
        assert!(is_word(b"a.b"));
        assert!(is_word(b"x`8"));
        assert!(!is_word(b"'comment"));
        assert!(!is_word(b"12"));
        assert!(!is_word(b"REM a comment"));
    }
}
