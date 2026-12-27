//! `textDocument/onTypeFormatting` after Enter: the closing line of the block that the line above has just opened
//! (`NEXT`, `END SUB`), and the snippets that an editor without a list of its own asks for. Both are for the IDE
//! (its OpenSpec change `typing-aids`); an editor that knows the protocol's own request can use the first too.
//!
//! The parser decides, not a list of rules here: the closing line is added when the document has fewer errors with
//! it than without. The document is parsed by itself, without its include files, so that the answer comes at once.

use crate::walk::first_token;
use lsp_types::{FormattingOptions, Position, Range, TextEdit};
use qb64rust_base::extensions::Extensions;
use qb64rust_base::{Platform, SourceMap};
use qb64rust_syntax::ast::{
    DeclareLibraryBlock, DefFnBlock, DoBlock, EnumBlock, ForBlock, IfBlock, MetaStmt, ProcDef, SelectBlock, TryBlock,
    TypeBlock, WhileBlock,
};
use qb64rust_syntax::pp::{Directive, directive};
use qb64rust_syntax::tree::Node;
use qb64rust_syntax::{NoLoader, ParsedProgram, SyntaxKind, parse_settled_on};
use serde_json::{Value, json};

/// The extension's snippets (`vscode\snippets`), so that there is one list of them.
const SNIPPETS: &str = include_str!("../../../vscode/snippets/qb64rust.code-snippets");

/// The answer to `qb64rust/snippets`: `[{ name, prefix, description, body }]` in the order of their prefixes. The
/// body is one text in the protocol's snippet syntax, its lines ending in a line feed.
pub(crate) fn snippets() -> Value {
    let all: serde_json::Map<String, Value> =
        serde_json::from_str(SNIPPETS).expect("the extension's snippets are JSON");
    let mut list: Vec<Value> = all
        .iter()
        .map(|(name, s)| {
            let body: Vec<&str> = s["body"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .collect();
            json!({
                "name": name,
                "prefix": s["prefix"],
                "description": s["description"],
                "body": body.join("\n"),
            })
        })
        .collect();
    list.sort_by(|a, b| a["prefix"].as_str().cmp(&b["prefix"].as_str()));
    list.into()
}

/// How the block `node` is closed, in capitals; `None` for a node that is not a block. A `TRY` block with
/// neither `CATCH` nor `FINALLY` gets a `CATCH` line too, since it needs one of them.
fn closing_words(map: &SourceMap, node: Node) -> Option<&'static str> {
    if let Some(p) = ProcDef::cast(node) {
        let first = first_token(p.node())?;
        let function = map.text(first.span).eq_ignore_ascii_case(b"FUNCTION");
        return Some(if function { "END FUNCTION" } else { "END SUB" });
    }
    if let Some(m) = MetaStmt::cast(node) {
        let text = map.text(m.token()?.span);
        return matches!(directive(text), Directive::If(_)).then_some("$END IF");
    }
    if let Some(b) = TryBlock::cast(node) {
        let under = map.text(first_token(node)?.span).starts_with(b"_");
        return Some(match (b.catch_part().is_some() || b.finally_part().is_some(), under) {
            (true, false) => "END TRY",
            (true, true) => "END _TRY",
            (false, false) => "CATCH\nEND TRY",
            (false, true) => "_CATCH\nEND _TRY",
        });
    }
    let is = |cast: bool, words| cast.then_some(words);
    is(IfBlock::cast(node).is_some(), "END IF")
        .or_else(|| is(ForBlock::cast(node).is_some(), "NEXT"))
        .or_else(|| is(DoBlock::cast(node).is_some(), "LOOP"))
        .or_else(|| is(WhileBlock::cast(node).is_some(), "WEND"))
        .or_else(|| is(SelectBlock::cast(node).is_some(), "END SELECT"))
        .or_else(|| is(TypeBlock::cast(node).is_some(), "END TYPE"))
        .or_else(|| is(EnumBlock::cast(node).is_some(), "END ENUM"))
        .or_else(|| is(DeclareLibraryBlock::cast(node).is_some(), "END DECLARE"))
        .or_else(|| is(DefFnBlock::cast(node).is_some(), "END DEF"))
}

/// The last block whose first word is between the bytes `from` and `to`: its closing words and its first word.
fn last_block(map: &SourceMap, node: Node, from: u32, to: u32) -> Option<(&'static str, String)> {
    let mut found = None;
    for n in node.child_nodes() {
        if n.span().end <= from || n.span().start >= to {
            continue;
        }
        let here = first_token(n).filter(|t| (from..to).contains(&t.span.start));
        if let Some(first) = here
            && let Some(words) = closing_words(map, n)
        {
            found = Some((words, qb64rust_base::show_bytes(map.text(first.span))));
        }
        found = last_block(map, n, from, to).or(found);
    }
    found
}

/// Parses a text by itself: no include file is read.
fn parse(text: &[u8], extensions: Extensions) -> (SourceMap, ParsedProgram) {
    let mut map = SourceMap::new();
    let id = map.add("typed.bas".to_string(), text.to_vec());
    map.set_project_extensions(id, extensions);
    let parsed = parse_settled_on(Platform::host(), &mut map, id, &mut NoLoader);
    (map, parsed)
}

/// How many errors the parser reports.
fn errors(parsed: &ParsedProgram) -> usize {
    let list = parsed.trees.iter().flat_map(|t| t.diagnostics.list());
    list.filter(|d| d.severity == qb64rust_base::Severity::Error).count()
}

/// `words` in the letter case the block was opened with: `for` is closed by `next`, `For` by `Next`.
fn in_case_of(first: &str, words: &str) -> String {
    // A `$IF` is one token with its condition.
    let word = first.split_whitespace().next().unwrap_or(first);
    let letters = || word.chars().filter(|c| c.is_ascii_alphabetic());
    if letters().all(|c| c.is_ascii_uppercase()) {
        return words.to_string();
    }
    let lower = words.to_ascii_lowercase();
    if letters().all(|c| c.is_ascii_lowercase()) {
        return lower;
    }
    let mut out = String::with_capacity(lower.len());
    let mut start = true;
    for c in lower.chars() {
        out.push(if start { c.to_ascii_uppercase() } else { c });
        // `$end if` starts its first word after the `$`.
        start = !c.is_ascii_alphabetic();
    }
    out
}

/// The edits after Enter was pressed and the cursor stands in the blank line `line` (from 0) of `text`: the closing
/// line below the cursor, and the cursor's line one level deeper than the block. Empty when the line above opens no
/// block, or one that is closed already.
///
/// `encode` gives the bytes the parser reads for a text; `extensions` are those the settings file gives the document.
pub(crate) fn after_enter(
    text: &str,
    line: u32,
    options: &FormattingOptions,
    extensions: Extensions,
    encode: impl Fn(&str) -> Vec<u8>,
) -> Vec<TextEdit> {
    closing_line(text, line, options, extensions, encode).unwrap_or_default()
}

fn closing_line(
    text: &str,
    line: u32,
    options: &FormattingOptions,
    extensions: Extensions,
    encode: impl Fn(&str) -> Vec<u8>,
) -> Option<Vec<TextEdit>> {
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let at = line as usize;
    let above = at.checked_sub(1)?;
    let opener = lines.get(above)?;
    // The last line may be missing here: nothing follows the text's last line end.
    let cursor_line = lines.get(at).copied().unwrap_or("");
    if opener.trim().is_empty() || !cursor_line.trim().is_empty() {
        return None;
    }

    let bytes = encode(text);
    let (map, parsed) = parse(&bytes, extensions);
    let main = parsed.main();
    let file = map.file(main.file);
    // A statement cut by `_` starts above the line it ends in.
    let continued: Vec<u32> = main
        .root()
        .tokens()
        .iter()
        .filter(|t| t.kind == SyntaxKind::LineContinuation)
        .map(|t| file.line_col(t.span.start).0 - 1)
        .collect();
    let mut first = above;
    while first > 0 && continued.contains(&qb64rust_base::to_u32(first - 1)) {
        first -= 1;
    }
    let start = |line: usize| file.line_content(qb64rust_base::to_u32(line)).map(|(start, _)| start);
    let to = start(at).unwrap_or(qb64rust_base::to_u32(bytes.len()));
    let (words, opened) = last_block(&map, main.root(), start(first)?, to)?;

    let indent: &str = {
        let opener = lines[first];
        &opener[..opener.len() - opener.trim_start_matches([' ', '\t']).len()]
    };
    let newline = if opener.ends_with("\r\n") { "\r\n" } else { "\n" };
    let closing = in_case_of(&opened, words)
        .split('\n')
        .map(|l| format!("{indent}{l}"))
        .collect::<Vec<_>>()
        .join(newline);
    let (position, new_text) = if cursor_line.ends_with('\n') {
        (Position::new(line + 1, 0), format!("{closing}{newline}"))
    } else {
        // The blanks of the cursor's line, each one UTF-16 unit.
        let end = qb64rust_base::to_u32(cursor_line.len());
        (Position::new(line, end), format!("{newline}{closing}"))
    };

    let before: usize = lines.iter().take(at + 1).map(|l| l.len()).sum();
    let closed = format!("{}{new_text}{}", &text[..before], &text[before..]);
    if errors(&parse(&encode(&closed), extensions).1) >= errors(&parsed) {
        return None;
    }

    let mut edits = Vec::new();
    let blanks = cursor_line.trim_end_matches(['\r', '\n']);
    if blanks.len() <= indent.len() {
        let level = if options.insert_spaces && !indent.contains('\t') {
            " ".repeat(options.tab_size as usize)
        } else {
            "\t".to_string()
        };
        let end = Position::new(line, qb64rust_base::to_u32(blanks.len()));
        edits.push(TextEdit::new(
            Range::new(Position::new(line, 0), end),
            format!("{indent}{level}"),
        ));
    }
    edits.push(TextEdit::new(Range::new(position, position), new_text));
    Some(edits)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The text after Enter at the `|` of `text`, with the cursor's place marked again; `None` when nothing is added.
    fn entered(text: &str) -> Option<String> {
        let at = text.find('|').expect("a cursor");
        let line = qb64rust_base::to_u32(text[..at].matches('\n').count());
        let text = text.replacen('|', "", 1);
        let options = FormattingOptions {
            tab_size: 4,
            insert_spaces: true,
            ..FormattingOptions::default()
        };
        let edits = after_enter(&text, line, &options, Extensions::OFF, |t| t.as_bytes().to_vec());
        if edits.is_empty() {
            return None;
        }
        let mut lines: Vec<String> = text.split('\n').map(str::to_string).collect();
        // The last edit first, so that the places of the others stay.
        for edit in edits.iter().rev() {
            let (from, to) = (edit.range.start, edit.range.end);
            let row = &mut lines[from.line as usize];
            row.replace_range(from.character as usize..to.character as usize, &edit.new_text);
        }
        Some(lines.join("\n"))
    }

    #[test]
    fn each_block_gets_its_closing_line() {
        for (opener, closing) in [
            ("FOR i = 1 TO 3", "NEXT"),
            ("DO", "LOOP"),
            ("DO WHILE x", "LOOP"),
            ("WHILE x", "WEND"),
            ("IF x THEN", "END IF"),
            ("IF x THEN ' why", "END IF"),
            ("SELECT CASE x", "END SELECT"),
            ("SUB a (b)", "END SUB"),
            ("FUNCTION a (b)", "END FUNCTION"),
            ("TYPE a", "END TYPE"),
            ("DECLARE LIBRARY", "END DECLARE"),
            ("$IF WIN THEN", "$END IF"),
            ("for i = 1 to 3", "next"),
            ("If x Then", "End If"),
            ("FOR i = 1 TO 3: FOR j = 1 TO 3: PRINT j: NEXT", "NEXT"),
        ] {
            let after = entered(&format!("{opener}\n|\nPRINT 1\n"));
            assert_eq!(
                after.as_deref(),
                Some(&*format!("{opener}\n    \n{closing}\nPRINT 1\n")),
                "{opener}"
            );
        }
    }

    /// A `TRY` block needs a `CATCH` or a `FINALLY`, so an empty one gets `CATCH` too; the file's own spelling and
    /// letter case are kept.
    #[test]
    fn a_try_block_gets_its_catch_and_its_end() {
        for (line, opener, closing) in [
            ("TRYCATCH", "TRY", "CATCH\nEND TRY"),
            ("TRYCATCH", "Try", "Catch\nEnd Try"),
            ("_TRYCATCH", "_try", "_catch\nend _try"),
        ] {
            let after = entered(&format!("$EXTENSIONS:{line}\n{opener}\n|\nPRINT 1\n"));
            assert_eq!(
                after.as_deref(),
                Some(&*format!("$EXTENSIONS:{line}\n{opener}\n    \n{closing}\nPRINT 1\n"))
            );
        }
        let after = entered("$EXTENSIONS:TRYCATCH\n  TRY\n|\n");
        assert_eq!(
            after.as_deref(),
            Some("$EXTENSIONS:TRYCATCH\n  TRY\n      \n  CATCH\n  END TRY\n")
        );
        assert_eq!(entered("$EXTENSIONS:TRYCATCH\nTRY\n|\nCATCH\nPRINT 1\nEND TRY\n"), None);
        assert_eq!(
            entered("$EXTENSIONS:TRYCATCH\nTRY\n|\nFINALLY\nPRINT 1\nEND TRY\n"),
            None
        );
    }

    #[test]
    fn what_opens_no_block_gets_none() {
        for line in [
            "IF x THEN PRINT 1",
            "PRINT 1",
            "FOR i = 1 TO 3: PRINT i: NEXT",
            "EXIT FOR",
            "END",
            "' FOR i = 1 TO 3",
            "PRINT \"FOR i = 1 TO 3\"",
            "NEXT",
            "IF x AND _",
        ] {
            assert_eq!(entered(&format!("{line}\n|\nPRINT 1\n")), None, "{line}");
        }
    }

    #[test]
    fn a_block_that_is_closed_gets_none() {
        assert_eq!(entered("FOR i = 1 TO 3\n|\nPRINT i\nNEXT\n"), None);
        assert_eq!(entered("SUB a\n|\nEND SUB\n"), None);
        assert_eq!(entered("IF x THEN\n|\nELSE\nPRINT 1\nEND IF\n"), None);
    }

    /// The closing line below belongs to the block around it.
    #[test]
    fn a_block_in_a_block_of_its_kind_gets_its_own() {
        assert_eq!(
            entered("FOR i = 1 TO 3\nFOR j = 1 TO 3\n|\nNEXT\n").as_deref(),
            Some("FOR i = 1 TO 3\nFOR j = 1 TO 3\n    \nNEXT\nNEXT\n")
        );
        assert_eq!(
            entered("SUB a\n|\nSUB b\nEND SUB\n").as_deref(),
            Some("SUB a\n    \nEND SUB\nSUB b\nEND SUB\n")
        );
        assert_eq!(
            entered("SUB a\n    IF x THEN\n    |\nEND SUB\n").as_deref(),
            Some("SUB a\n    IF x THEN\n        \n    END IF\nEND SUB\n")
        );
    }

    #[test]
    fn the_last_line_of_the_text_works() {
        assert_eq!(entered("DO\n|").as_deref(), Some("DO\n    \nLOOP"));
    }

    #[test]
    fn a_header_cut_by_an_underscore_is_one_line() {
        assert_eq!(
            entered("  IF x AND _\n     y THEN\n|\n").as_deref(),
            Some("  IF x AND _\n     y THEN\n      \n  END IF\n")
        );
    }

    #[test]
    fn a_missing_include_file_and_other_errors_do_not_matter() {
        assert_eq!(
            entered("'$INCLUDE:'none.bi'\nPRINT (\nDO\n|\n").as_deref(),
            Some("'$INCLUDE:'none.bi'\nPRINT (\nDO\n    \nLOOP\n")
        );
    }

    #[test]
    fn the_snippets_are_read() {
        let all = snippets();
        let sub = all.as_array().unwrap().iter().find(|s| s["prefix"] == "sub").unwrap();
        assert_eq!(sub["body"], "SUB ${1:MySub} (${2})\n\t$0\nEND SUB");
    }
}
