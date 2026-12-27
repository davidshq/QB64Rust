//! `textDocument/semanticTokens/full`: what each word of a file is, for its color. The kinds come from the parse alone,
//! so a program with errors has colors too. The lines of an `$IF` branch that is not compiled get no tokens.

use crate::analysis::Analysis;
use crate::hover::name_end;
use lsp_types::{SemanticToken, SemanticTokenType, SemanticTokens, SemanticTokensLegend};
use qb64rust_base::FileId;
use qb64rust_syntax::ast::ProcHeader;
use qb64rust_syntax::tree::{Element, Node, Tok};
use qb64rust_syntax::{SyntaxKind, is_keyword};
use std::collections::HashSet;

/// The kinds of token, in the order of the [`legend`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenKind {
    /// A word of the language in a statement, `AND` and `_LONG` among them.
    Keyword,
    /// A function of the language, or a SUB or FUNCTION of the program.
    Function,
    /// The name of a `TYPE` or an enum.
    Type,
    String,
    Number,
    Comment,
    /// A metacommand, such as `$CONSOLE:ONLY` or `'$INCLUDE:'x.bi'`.
    Macro,
}

/// The names of the kinds, all of them the protocol's own.
pub fn legend() -> SemanticTokensLegend {
    SemanticTokensLegend {
        token_types: vec![
            SemanticTokenType::KEYWORD,
            SemanticTokenType::FUNCTION,
            SemanticTokenType::TYPE,
            SemanticTokenType::STRING,
            SemanticTokenType::NUMBER,
            SemanticTokenType::COMMENT,
            SemanticTokenType::MACRO,
        ],
        token_modifiers: Vec::new(),
    }
}

/// The tokens of the program's file `file` (an included file's at its first inclusion), in the protocol's form.
pub fn semantic_tokens_in(a: &Analysis, file: FileId) -> SemanticTokens {
    let mut data = Vec::new();
    let mut last = (0, 0);
    for (tok, kind) in kinds_in(a, file) {
        let range = a.range(tok.span);
        let (line, start) = (range.start.line, range.start.character);
        if range.end.line != line || range.end.character <= start {
            continue;
        }
        data.push(SemanticToken {
            delta_line: line - last.0,
            delta_start: if line == last.0 { start - last.1 } else { start },
            length: range.end.character - start,
            token_type: kind as u32,
            token_modifiers_bitset: 0,
        });
        last = (line, start);
    }
    SemanticTokens { result_id: None, data }
}

/// Each token of the file that has a kind, in order.
pub fn kinds_in(a: &Analysis, file: FileId) -> Vec<(Tok, TokenKind)> {
    let Some(tree) = a.tree(file) else {
        return Vec::new();
    };
    let mut walk = Walk {
        a,
        procedures: HashSet::new(),
        out: Vec::new(),
    };
    for tree in &a.parsed.trees {
        walk.find_procedures(tree.root());
    }
    walk.node(tree.root());
    walk.out
}

struct Walk<'a> {
    a: &'a Analysis,
    /// The names of the program's SUBs and FUNCTIONs, in capitals without a suffix.
    procedures: HashSet<Vec<u8>>,
    out: Vec<(Tok, TokenKind)>,
}

impl Walk<'_> {
    fn text(&self, tok: Tok) -> &[u8] {
        self.a.map.text(tok.span)
    }

    fn find_procedures(&mut self, node: Node) {
        if let Some(name) = ProcHeader::cast(node).and_then(|h| h.name()) {
            let text = self.text(name);
            let name = text[..name_end(text)].to_ascii_uppercase();
            self.procedures.insert(name);
        }
        // A header stands under a procedure, a `DECLARE` or a library; none of them is inside an expression.
        for child in node.child_nodes().filter(|n| !crate::walk::is_expr(*n)) {
            self.find_procedures(child);
        }
    }

    fn node(&mut self, node: Node) {
        if node.kind() == SyntaxKind::InactiveCode {
            return;
        }
        // Whether a word of this node came already: the first one names the statement.
        let mut first = true;
        for child in node.children() {
            match child {
                Element::Node(n) => {
                    if n.kind() == SyntaxKind::NameRef && node.kind() == SyntaxKind::CallStmt {
                        self.called(n);
                    } else {
                        self.node(n);
                    }
                }
                Element::Token(tok) => {
                    if let Some(kind) = self.kind(node, tok, first) {
                        self.out.push((tok, kind));
                    }
                    first &= tok.kind != SyntaxKind::Ident;
                }
            }
        }
    }

    /// The name in a `CALL`, or in a statement that is only a name and its arguments: a procedure of the program, else
    /// a statement of the language that has no form of its own in the parser.
    fn called(&mut self, name: Node) {
        for tok in name.child_tokens().filter(|t| t.kind == SyntaxKind::Ident) {
            let text = self.text(tok);
            let text = &text[..name_end(text)];
            let own = self.procedures.contains(&text.to_ascii_uppercase());
            let kind = if !own && qb64rust_builtins::find_any(text).next().is_some() {
                TokenKind::Keyword
            } else {
                TokenKind::Function
            };
            self.out.push((tok, kind));
        }
    }

    /// The kind of a token that stands directly in the node `parent`.
    fn kind(&self, parent: Node, tok: Tok, first: bool) -> Option<TokenKind> {
        Some(match tok.kind {
            SyntaxKind::Comment => TokenKind::Comment,
            SyntaxKind::Metacommand | SyntaxKind::MetaComment => TokenKind::Macro,
            SyntaxKind::Number => TokenKind::Number,
            SyntaxKind::StringLit
            | SyntaxKind::DataText
            | SyntaxKind::InterpStart
            | SyntaxKind::InterpText
            | SyntaxKind::InterpEnd => TokenKind::String,
            // `?` is short for `PRINT`.
            SyntaxKind::Question => TokenKind::Keyword,
            SyntaxKind::Ident => return self.word(parent, tok, first),
            _ => return None,
        })
    }

    /// The kind of a word that stands directly in the node `parent`; `None` for a name that has no color of its own,
    /// such as a variable's.
    fn word(&self, parent: Node, tok: Tok, first: bool) -> Option<TokenKind> {
        let text = self.text(tok);
        let name = &text[..name_end(text)];
        // No name can be a reserved word, and none of the program's starts with `_`.
        let reserved = is_keyword(text) || text.starts_with(b"_");
        match parent.kind() {
            SyntaxKind::NameRef => {
                let function = self.procedures.contains(&name.to_ascii_uppercase())
                    || qb64rust_builtins::find_function_form(name, text.ends_with(b"$")).is_some();
                function.then_some(TokenKind::Function)
            }
            // A member can have the name of a reserved word.
            SyntaxKind::FieldExpr => None,
            SyntaxKind::ConstItem
            | SyntaxKind::DimItem
            | SyntaxKind::Param
            | SyntaxKind::FieldName
            | SyntaxKind::LabelDef
            | SyntaxKind::SpacedName
            | SyntaxKind::EnumMember
            | SyntaxKind::NamedArg
            | SyntaxKind::ImportItem => is_keyword(text).then_some(TokenKind::Keyword),
            SyntaxKind::ProcHeader if !first && !reserved => Some(TokenKind::Function),
            SyntaxKind::TypeHeader | SyntaxKind::EnumHeader | SyntaxKind::NewExpr if !first && !reserved => {
                Some(TokenKind::Type)
            }
            SyntaxKind::AsClause if !first && !reserved => Some(TokenKind::Type),
            SyntaxKind::CollPart | SyntaxKind::TypeArg if !reserved => Some(TokenKind::Type),
            SyntaxKind::FormWord | SyntaxKind::BuiltinStmt | SyntaxKind::CollType => Some(TokenKind::Keyword),
            _ => (first || reserved || text.eq_ignore_ascii_case(b"OFF")).then_some(TokenKind::Keyword),
        }
    }
}
