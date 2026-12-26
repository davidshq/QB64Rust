//! `textDocument/selectionRange`: what to select around a position, each range inside the next one. From the word they go
//! out over the expressions to the statement, then to the lines inside its block, the whole block, and so on to the
//! file.

use crate::analysis::Analysis;
use crate::walk::{content_span, first_token, last_token, line};
use lsp_types::{Position, Range, SelectionRange};
use qb64rust_base::{FileId, Span};
use qb64rust_syntax::SyntaxKind;
use qb64rust_syntax::tree::{Element, Node};

/// The ranges around each position of the program's file `file`: one answer for each position, as the protocol asks. A
/// position in no statement, such as an empty line, gets the ranges of what is around it.
pub fn selection_ranges_in(a: &Analysis, file: FileId, positions: &[Position]) -> Vec<SelectionRange> {
    positions
        .iter()
        .map(|position| {
            let ranges = around(a, file, *position);
            let mut found: Option<SelectionRange> = None;
            for range in ranges {
                found = Some(SelectionRange {
                    range,
                    parent: found.map(Box::new),
                });
            }
            // A position outside the parse still needs an answer.
            found.unwrap_or(SelectionRange {
                range: Range::new(*position, *position),
                parent: None,
            })
        })
        .collect()
}

/// The ranges around a position, the widest first.
fn around(a: &Analysis, file: FileId, position: Position) -> Vec<Range> {
    let source = a.map.file(file);
    let Some(tree) = a.tree(file) else {
        return Vec::new();
    };
    let at = a.info(file).columns.offset(source, position);
    let mut spans = vec![Span::new(file, 0, qb64rust_base::to_u32(source.bytes.len()))];
    inside(a, tree.root(), at, &mut spans);
    let mut ranges: Vec<Range> = Vec::new();
    for span in spans {
        let range = a.range(span);
        // Each range holds the next one, and none comes twice.
        let last = ranges.last();
        if last.is_none_or(|l| *l != range && l.start <= range.start && range.end <= l.end) {
            ranges.push(range);
        }
    }
    ranges
}

/// Whether the offset `at` is in `span` or just after it, as a cursor behind a word is.
fn touches(span: Span, at: u32) -> bool {
    span.start <= at && at <= span.end
}

/// Adds what of `node` holds the offset: the lines inside it when it is a block, then the child that holds it.
fn inside(a: &Analysis, node: Node, at: u32, spans: &mut Vec<Span>) {
    // Between two things that touch, such as `a` and `(`, the first word counts.
    let mut chosen: Option<Element> = None;
    for child in node.children() {
        let (span, word) = match child {
            Element::Node(n) => (content_span(n), false),
            Element::Token(t) => (t.span, matches!(t.kind, SyntaxKind::Ident | SyntaxKind::Number)),
        };
        if !touches(span, at)
            || matches!(child, Element::Token(t) if t.kind.is_trivia() && t.kind != SyntaxKind::Comment)
        {
            continue;
        }
        let is_newline = matches!(child, Element::Token(t) if t.kind == SyntaxKind::Newline);
        if !is_newline && (chosen.is_none() || (word && span.start == at)) {
            chosen = Some(child);
        }
    }
    if let Some(body) = body(a, node).filter(|body| touches(*body, at)) {
        spans.push(body);
    }
    match chosen {
        Some(Element::Node(n)) => {
            spans.push(content_span(n));
            inside(a, n, at, spans);
        }
        Some(Element::Token(t)) => spans.push(t.span),
        None => {}
    }
}

/// The statements inside a block: from the first one below the line of its header to the last one before its closer.
/// `None` for a node that is no block of several lines.
fn body(a: &Analysis, node: Node) -> Option<Span> {
    let closer = |n: &Node| {
        matches!(
            n.kind(),
            SyntaxKind::BlockEnd | SyntaxKind::ProcEnd | SyntaxKind::NextStmt | SyntaxKind::LoopStmt
        )
    };
    if node.kind() == SyntaxKind::SourceFile {
        return None;
    }
    let header = line(&a.map, first_token(node)?.span);
    let mut inside = node
        .child_nodes()
        .filter(|n| !closer(n))
        .filter_map(|n| Some((first_token(n)?.span, last_token(n)?.span)))
        .filter(|(first, _)| line(&a.map, *first) > header);
    let first = inside.next()?;
    let last = inside.last().unwrap_or(first);
    Some(first.0.cover(last.1))
}
