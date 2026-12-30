//! Typed accessors over the syntax tree (design D11 of `m2-procedures-and-errors`). One thin wrapper per node kind:
//! `cast` checks the kind, and every accessor returns an `Option` or an iterator, because a node from a statement
//! with a parse error may lack children. Callers never read children by position.

use crate::SyntaxKind::{self, *};
use crate::tree::{Element, Node, Tok};
use qb64rust_base::Span;

macro_rules! node_wrapper {
    ($($(#[$doc:meta])* $name:ident),* $(,)?) => {$(
        $(#[$doc])*
        #[derive(Clone, Copy, Debug)]
        pub struct $name<'a>(Node<'a>);

        impl<'a> $name<'a> {
            pub fn cast(node: Node<'a>) -> Option<$name<'a>> {
                (node.kind() == SyntaxKind::$name).then_some($name(node))
            }

            pub fn node(self) -> Node<'a> {
                self.0
            }
        }
    )*};
}

node_wrapper!(
    /// The whole file: a sequence of statements.
    SourceFile,
    /// `$CONSOLE:ONLY` and other metacommands.
    MetaStmt,
    /// A `$IF` branch that is not taken (tokens only).
    InactiveCode,
    /// A metacommand comment (`'$INCLUDE:'x.bi'`, `REM $DYNAMIC`).
    MetaCommentStmt,
    PrintStmt,
    LprintStmt,
    FileNumber,
    UsingClause,
    WriteStmt,
    InputStmt,
    LineInputStmt,
    CloseStmt,
    FieldStmt,
    LsetStmt,
    SwapStmt,
    MemStmt,
    ArrayCopyStmt,
    BuiltinStmt,
    FormWord,
    FormArg,
    DimStmt,
    DimItem,
    DimValue,
    AsClause,
    CollType,
    CollPart,
    AssignStmt,
    MultiAssignStmt,
    OpStmt,
    EndStmt,
    SystemStmt,
    ProcDef,
    ProcHeader,
    ParamList,
    Param,
    ResultList,
    ProcEnd,
    CallStmt,
    ExitStmt,
    ContinueStmt,
    DeclareStmt,
    SharedStmt,
    StaticStmt,
    LabelDef,
    OnErrorStmt,
    ResumeStmt,
    ErrorStmt,
    LineNumber,
    GotoStmt,
    GosubStmt,
    ReturnStmt,
    ProcReturnStmt,
    DataStmt,
    ReadStmt,
    RestoreStmt,
    ConstStmt,
    ConstItem,
    OptionStmt,
    OnJumpStmt,
    OnEventStmt,
    KeyStmt,
    StopStmt,
    RunStmt,
    PaletteUsingStmt,
    RedimStmt,
    CommonStmt,
    EraseStmt,
    DefTypeStmt,
    LetterRange,
    /// `END IF`/`ENDIF`, `END SELECT`, `WEND`, `END TYPE`, `END DECLARE`, `END DEF`, `END TRY`.
    BlockEnd,
    /// A closer or branch of a block opened in another file.
    CrossCloser,
    IfBlock,
    /// `IF cond THEN`, `ELSEIF cond THEN`, or `IF cond` before `GOTO` in a single-line `IF`.
    IfHeader,
    IfBranch,
    ElseIfBranch,
    ElseBranch,
    /// A single-line `IF`.
    IfStmt,
    LineBranch,
    ImplicitGoto,
    ForBlock,
    ForHeader,
    NextStmt,
    DoBlock,
    DoHeader,
    LoopStmt,
    WhileBlock,
    WhileHeader,
    SelectBlock,
    SelectHeader,
    CaseClause,
    CaseHeader,
    CaseItem,
    TryBlock,
    TryPart,
    CatchPart,
    FinallyPart,
    TypeBlock,
    TypeHeader,
    TypeField,
    FieldName,
    FieldMarker,
    ArrayBounds,
    ModuleStmt,
    ExportStmt,
    ImportStmt,
    ImportItem,
    ImportAlias,
    ImportFrom,
    EnumBlock,
    EnumHeader,
    EnumMember,
    ForEachHeader,
    DeclareLibraryBlock,
    DeclareLibraryHeader,
    DefFnBlock,
    DefFnHeader,
    DefFnStmt,
    Literal,
    NameRef,
    CallExpr,
    ArgList,
    FieldExpr,
    ItemExpr,
    ListLit,
    /// `$"…{expr}…"` (extension `INTERPOLATION`).
    InterpString,
    /// `{ expr }` of an `InterpString`.
    InterpHole,
    /// `NEW name [( field = expr, ... )]` (extension `REFTYPES`).
    NewExpr,
    /// `field = expr` in a `NewExpr`.
    NamedArg,
    /// `NOTHING` (extension `REFTYPES`).
    NothingExpr,
    ParenExpr,
    PrefixExpr,
    BinExpr,
    TypeArg,
    /// `BYREF <expr>` in an argument list (extension `PARAMS`).
    ByRefArg,
);

/// The first child node that casts to `T`.
fn child<'a, T>(node: Node<'a>, cast: fn(Node<'a>) -> Option<T>) -> Option<T> {
    node.child_nodes().find_map(cast)
}

/// A declared name written with blanks around its dots (a `SpacedName` child of `node`), as one `Ident` token over
/// it: its text holds the blanks, which the reader of the name drops (design D7 of `m4-names-implicit-arrays`).
fn spaced_name(node: Node) -> Option<Tok> {
    node.child_nodes()
        .find(|n| n.kind() == SyntaxKind::SpacedName)
        .map(|n| Tok {
            kind: Ident,
            span: n.span(),
        })
}

impl<'a> SourceFile<'a> {
    /// The statement nodes, `Error` nodes included (a statement the parser could not handle).
    pub fn statements(self) -> impl Iterator<Item = Node<'a>> + 'a {
        self.0.child_nodes()
    }
}

impl MetaStmt<'_> {
    /// The `Metacommand` token: `$` and the rest of the line.
    pub fn token(self) -> Option<Tok> {
        self.0.child_tokens().find(|t| t.kind == Metacommand)
    }

    /// The parser evaluated it (`$IF`, `$ELSEIF`, `$ELSE`, `$END IF`, `$LET`, `$ERROR`); nothing is left to do.
    pub fn is_preprocessor(self, text: &[u8]) -> bool {
        !matches!(crate::pp::directive(text), crate::pp::Directive::Other)
    }

    /// The precompiler flag (`_CONSOLE_`, ...) a `$IF`/`$ELSEIF` line names, which the parser could not evaluate
    /// (`crate::pp::precompiler_flag`).
    pub fn precompiler_flag(self, text: &[u8]) -> Option<&'static str> {
        match crate::pp::directive(text) {
            crate::pp::Directive::If(c) | crate::pp::Directive::ElseIf(c) => crate::pp::precompiler_flag(&c),
            _ => None,
        }
    }
}

impl MetaCommentStmt<'_> {
    /// The `MetaComment` token: `'` or `REM` and the rest of the line.
    pub fn token(self) -> Option<Tok> {
        self.0.child_tokens().find(|t| t.kind == MetaComment)
    }
}

/// One part of a `PRINT` list, in source order.
#[derive(Clone, Copy, Debug)]
pub enum PrintPart<'a> {
    Expr(Expr<'a>),
    Semicolon(Tok),
    Comma(Tok),
}

impl PrintPart<'_> {
    /// Where the part starts in its file.
    pub fn start(self) -> u32 {
        match self {
            PrintPart::Expr(e) => e.node().span().start,
            PrintPart::Semicolon(t) | PrintPart::Comma(t) => t.span.start,
        }
    }
}

/// The items and separators of a `PRINT` or `LPRINT` statement, in source order: those before a `USING` clause
/// and those after it (the clause's own format and separator are inside its node).
fn print_parts<'a>(node: Node<'a>) -> impl Iterator<Item = PrintPart<'a>> + 'a {
    node.children().filter_map(|e| match e {
        Element::Token(t) if t.kind == Semicolon => Some(PrintPart::Semicolon(t)),
        Element::Token(t) if t.kind == Comma => Some(PrintPart::Comma(t)),
        Element::Node(n) => Expr::cast(n).map(PrintPart::Expr),
        Element::Token(_) => None,
    })
}

impl<'a> PrintStmt<'a> {
    /// The items and separators after the `PRINT` or `?` keyword.
    pub fn parts(self) -> impl Iterator<Item = PrintPart<'a>> + 'a {
        print_parts(self.0)
    }

    /// `#n,` of `PRINT #n, …`.
    pub fn file(self) -> Option<FileNumber<'a>> {
        child(self.0, FileNumber::cast)
    }

    /// `USING format;`: the first one of the statement.
    pub fn using(self) -> Option<UsingClause<'a>> {
        child(self.0, UsingClause::cast)
    }

    /// Every `USING` clause of the statement (a second one is an error).
    pub fn usings(self) -> impl Iterator<Item = UsingClause<'a>> + 'a {
        self.0.child_nodes().filter_map(UsingClause::cast)
    }
}

impl<'a> LprintStmt<'a> {
    /// The items and separators after the `LPRINT` keyword.
    pub fn parts(self) -> impl Iterator<Item = PrintPart<'a>> + 'a {
        print_parts(self.0)
    }

    /// Every `USING` clause of the statement (a second one is an error).
    pub fn usings(self) -> impl Iterator<Item = UsingClause<'a>> + 'a {
        self.0.child_nodes().filter_map(UsingClause::cast)
    }
}

impl<'a> UsingClause<'a> {
    /// The format's expression.
    pub fn format(self) -> Option<Expr<'a>> {
        child(self.0, Expr::cast)
    }

    /// The `;` (or the `,`, an error) after the format.
    pub fn separator(self) -> Option<Tok> {
        self.0.child_tokens().find(|t| matches!(t.kind, Semicolon | Comma))
    }
}

impl<'a> FileNumber<'a> {
    /// The number's expression (`n` of `#n,`).
    pub fn number(self) -> Option<Expr<'a>> {
        child(self.0, Expr::cast)
    }
}

/// The expressions and commas of a list statement (`WRITE`, `INPUT`, `LINE INPUT`), in source order.
fn list_parts<'a>(node: Node<'a>) -> impl Iterator<Item = PrintPart<'a>> + 'a {
    node.children().filter_map(|e| match e {
        Element::Token(t) if t.kind == Comma => Some(PrintPart::Comma(t)),
        Element::Node(n) => Expr::cast(n).map(PrintPart::Expr),
        Element::Token(_) => None,
    })
}

impl<'a> WriteStmt<'a> {
    /// `#n,` of `WRITE #n, …`.
    pub fn file(self) -> Option<FileNumber<'a>> {
        child(self.0, FileNumber::cast)
    }

    /// The items and the commas between them (never a semicolon: the parser rejects one).
    pub fn parts(self) -> impl Iterator<Item = PrintPart<'a>> + 'a {
        list_parts(self.0)
    }
}

/// The prompt of a console `INPUT` or `LINE INPUT`.
#[derive(Clone, Copy, Debug)]
pub struct Prompt {
    /// The `;` before the prompt (the cursor stays on the line after the input).
    pub stay: Option<Tok>,
    /// The string literal.
    pub text: Option<Tok>,
    /// The `;` or `,` after the literal.
    pub separator: Option<Tok>,
}

/// The tokens of a console input statement before its first target.
fn prompt_of(node: Node<'_>) -> Prompt {
    let first_target = node
        .child_nodes()
        .find(|n| Expr::cast(*n).is_some())
        .map_or(u32::MAX, |n| n.offset);
    let before: Vec<Tok> = node.child_tokens().filter(|t| t.span.start < first_target).collect();
    let text = before.iter().copied().find(|t| t.kind == SyntaxKind::StringLit);
    let stay = before
        .iter()
        .copied()
        .find(|t| t.kind == Semicolon && text.is_none_or(|p| t.span.start < p.span.start));
    let separator = text.and_then(|p| {
        before
            .iter()
            .copied()
            .find(|t| matches!(t.kind, Semicolon | Comma) && t.span.start > p.span.start)
    });
    Prompt { stay, text, separator }
}

impl<'a> InputStmt<'a> {
    /// `#n,` of `INPUT #n, …`.
    pub fn file(self) -> Option<FileNumber<'a>> {
        child(self.0, FileNumber::cast)
    }

    /// The prompt part of a console `INPUT` (every field `None` for a file's).
    pub fn prompt(self) -> Prompt {
        prompt_of(self.0)
    }

    /// The targets and the commas between them.
    pub fn parts(self) -> impl Iterator<Item = PrintPart<'a>> + 'a {
        let after = self.prompt().separator.map_or(0, |t| t.span.end);
        list_parts(self.0).filter(move |p| match p {
            PrintPart::Comma(t) | PrintPart::Semicolon(t) => t.span.start >= after,
            PrintPart::Expr(_) => true,
        })
    }
}

impl<'a> LineInputStmt<'a> {
    /// `#n,` of `LINE INPUT #n, …`.
    pub fn file(self) -> Option<FileNumber<'a>> {
        child(self.0, FileNumber::cast)
    }

    /// The prompt part of a console `LINE INPUT`.
    pub fn prompt(self) -> Prompt {
        prompt_of(self.0)
    }

    /// The targets and the commas between them (one target is valid).
    pub fn parts(self) -> impl Iterator<Item = PrintPart<'a>> + 'a {
        let after = self.prompt().separator.map_or(0, |t| t.span.end);
        list_parts(self.0).filter(move |p| match p {
            PrintPart::Comma(t) | PrintPart::Semicolon(t) => t.span.start >= after,
            PrintPart::Expr(_) => true,
        })
    }
}

impl<'a> CloseStmt<'a> {
    /// The file numbers, in order (each may be written with `#`).
    pub fn numbers(self) -> impl Iterator<Item = Expr<'a>> + 'a {
        self.0.child_nodes().filter_map(Expr::cast)
    }
}

impl<'a> SwapStmt<'a> {
    /// The two operands, in order.
    pub fn operands(self) -> impl Iterator<Item = Expr<'a>> + 'a {
        self.0.child_nodes().filter_map(Expr::cast)
    }
}

impl<'a> MemStmt<'a> {
    /// The statement's word, `_MEMPUT` or `_MEMFILL`.
    pub fn word(self) -> Option<Tok> {
        self.0.first_token()
    }

    /// The arguments, in order (the type after `AS` is not one).
    pub fn args(self) -> impl Iterator<Item = Expr<'a>> + 'a {
        self.0.child_nodes().filter_map(Expr::cast)
    }

    /// `AS type` after the last argument.
    pub fn as_clause(self) -> Option<AsClause<'a>> {
        child(self.0, AsClause::cast)
    }
}

impl<'a> FieldStmt<'a> {
    /// `#n,` of `FIELD #n, …`; `None` when the file number is written without `#`.
    pub fn file(self) -> Option<FileNumber<'a>> {
        child(self.0, FileNumber::cast)
    }

    /// The statement's other expressions, in order: the file number when it is written without `#`, then for
    /// each part its width and its target (`FIELD 1, 3 AS a$, 5 AS b$`).
    pub fn exprs(self) -> impl Iterator<Item = Expr<'a>> + 'a {
        self.0.child_nodes().filter_map(Expr::cast)
    }
}

impl<'a> LsetStmt<'a> {
    /// The statement's word: `LSET` or `RSET`.
    pub fn keyword(self) -> Option<Tok> {
        self.0.child_tokens().find(|t| t.kind == Ident)
    }

    /// The target and the value, in order.
    pub fn operands(self) -> impl Iterator<Item = Expr<'a>> + 'a {
        self.0.child_nodes().filter_map(Expr::cast)
    }
}

/// One part of a built-in statement read by its template, after its name, in source order.
#[derive(Clone, Copy, Debug)]
pub enum FormPart<'a> {
    /// A word of the template (`FOR`, `OUTPUT`, `AS`, `_HIDE`).
    Word(FormWord<'a>),
    /// A punctuation character of the template: `,`, `(`, `)`, `-`, `=` or `#`.
    Punct(Tok),
    /// An argument (`?` in the template).
    Arg(FormArg<'a>),
}

impl<'a> BuiltinStmt<'a> {
    /// The statement's name, as written (`OPEN`, `TIME$`): the node's one word, or its second after `CALL` (the
    /// template's words and arguments are nodes of their own).
    pub fn name(self) -> Option<Tok> {
        let mut words = self.0.child_tokens().filter(|t| t.kind == Ident);
        let first = words.next();
        words.next().or(first)
    }

    /// The statement stands after `CALL`, its template's part between parentheses (`CALL LINE((1, 2)-(3, 4))`).
    pub fn after_call(self) -> bool {
        self.0.child_tokens().filter(|t| t.kind == Ident).count() == 2
    }

    /// The words, punctuation and arguments after the name, in source order; after `CALL`, those between the
    /// parentheses that enclose them.
    pub fn parts(self) -> impl Iterator<Item = FormPart<'a>> + 'a {
        let name_end = self.name().map_or(0, |t| t.span.end);
        let mut parts: Vec<FormPart<'a>> = self
            .0
            .children()
            .filter_map(move |e| match e {
                Element::Node(n) => FormWord::cast(n)
                    .map(FormPart::Word)
                    .or_else(|| FormArg::cast(n).map(FormPart::Arg)),
                Element::Token(t)
                    if t.span.start >= name_end && matches!(t.kind, Comma | LParen | RParen | Minus | Eq | Hash) =>
                {
                    Some(FormPart::Punct(t))
                }
                Element::Token(_) => None,
            })
            .collect();
        if self.after_call()
            && let [FormPart::Punct(open), .., FormPart::Punct(close)] = parts[..]
            && (open.kind, close.kind) == (LParen, RParen)
        {
            parts.pop();
            parts.remove(0);
        }
        parts.into_iter()
    }

    /// The arguments, in source order.
    pub fn args(self) -> impl Iterator<Item = FormArg<'a>> + 'a {
        self.0.child_nodes().filter_map(FormArg::cast)
    }

    /// The template words, in source order.
    pub fn words(self) -> impl Iterator<Item = FormWord<'a>> + 'a {
        self.0.child_nodes().filter_map(FormWord::cast)
    }
}

impl FormWord<'_> {
    /// The word's token.
    pub fn token(self) -> Option<Tok> {
        self.0.child_tokens().find(|t| t.kind == Ident)
    }
}

impl<'a> FormArg<'a> {
    /// The argument's expression.
    pub fn expr(self) -> Option<Expr<'a>> {
        child(self.0, Expr::cast)
    }
}

impl<'a> DimStmt<'a> {
    /// The `SHARED` word of `DIM SHARED`.
    pub fn shared(self) -> Option<Tok> {
        self.0.child_tokens().nth(1).filter(|t| t.kind == Ident)
    }

    pub fn items(self) -> impl Iterator<Item = DimItem<'a>> + 'a {
        self.0.child_nodes().filter_map(DimItem::cast)
    }

    /// The type of `DIM AS type name, ...`, before the names (then no item has its own).
    pub fn as_clause(self) -> Option<AsClause<'a>> {
        child(self.0, AsClause::cast)
    }
}

impl<'a> ArrayCopyStmt<'a> {
    /// The source, then the destination (`_ARRAYCOPY source TO destination`).
    pub fn sides(self) -> impl Iterator<Item = DimItem<'a>> + 'a {
        self.0.child_nodes().filter_map(DimItem::cast)
    }
}

impl<'a> RedimStmt<'a> {
    pub fn items(self) -> impl Iterator<Item = DimItem<'a>> + 'a {
        self.0.child_nodes().filter_map(DimItem::cast)
    }

    /// The words between `REDIM` and the names, in order: `_PRESERVE`, `SHARED` (two at most).
    pub fn words(self) -> impl Iterator<Item = Tok> + 'a {
        self.0.child_tokens().skip(1).filter(|t| t.kind == Ident)
    }

    /// The type of `REDIM AS type name(…), ...`, before the names.
    pub fn as_clause(self) -> Option<AsClause<'a>> {
        child(self.0, AsClause::cast)
    }
}

impl<'a> CommonStmt<'a> {
    pub fn items(self) -> impl Iterator<Item = DimItem<'a>> + 'a {
        self.0.child_nodes().filter_map(DimItem::cast)
    }

    /// The `SHARED` word of `COMMON SHARED`.
    pub fn shared(self) -> Option<Tok> {
        self.0.child_tokens().nth(1).filter(|t| t.kind == Ident)
    }

    /// The first `/` of a block name (`COMMON /name/ …`).
    pub fn block(self) -> Option<Tok> {
        self.0.child_tokens().find(|t| t.kind == SyntaxKind::Slash)
    }

    /// The type of `COMMON AS type name, ...`, before the names.
    pub fn as_clause(self) -> Option<AsClause<'a>> {
        child(self.0, AsClause::cast)
    }
}

impl<'a> EraseStmt<'a> {
    pub fn names(self) -> impl Iterator<Item = NameRef<'a>> + 'a {
        self.0.child_nodes().filter_map(NameRef::cast)
    }

    /// What is erased, in order: a name (`parens`: written `name()`), or another expression (an element `a(1)`, a
    /// member array `a(0).b`).
    pub fn targets(self) -> Vec<EraseTarget<'a>> {
        let mut out = Vec::new();
        for e in self.0.children() {
            match e {
                Element::Node(n) => {
                    if let Some(name) = NameRef::cast(n) {
                        out.push(EraseTarget::Name { name, parens: false });
                    } else if let Some(x) = Expr::cast(n) {
                        out.push(EraseTarget::Other(x));
                    }
                }
                Element::Token(t) if t.kind == SyntaxKind::LParen => {
                    if let Some(EraseTarget::Name { parens, .. }) = out.last_mut() {
                        *parens = true;
                    }
                }
                Element::Token(_) => {}
            }
        }
        out
    }
}

/// One target of an `ERASE` ([`EraseStmt::targets`]).
#[derive(Clone, Copy)]
pub enum EraseTarget<'a> {
    Name { name: NameRef<'a>, parens: bool },
    Other(Expr<'a>),
}

impl<'a> DefTypeStmt<'a> {
    /// `DEFINT`, `DEFLNG`, `DEFSNG`, `DEFDBL`, `DEFSTR` or `_DEFINE`.
    pub fn keyword(self) -> Option<Tok> {
        self.0.child_tokens().next()
    }

    pub fn ranges(self) -> impl Iterator<Item = LetterRange<'a>> + 'a {
        self.0.child_nodes().filter_map(LetterRange::cast)
    }

    /// The type of `_DEFINE … AS type`.
    pub fn as_clause(self) -> Option<AsClause<'a>> {
        child(self.0, AsClause::cast)
    }
}

impl LetterRange<'_> {
    /// The first and the last letter (the same for a single letter).
    pub fn letters(self) -> Option<(Tok, Tok)> {
        let mut words = self.0.child_tokens().filter(|t| t.kind == Ident);
        let first = words.next()?;
        Some((first, words.next().unwrap_or(first)))
    }
}

impl<'a> SharedStmt<'a> {
    pub fn items(self) -> impl Iterator<Item = DimItem<'a>> + 'a {
        self.0.child_nodes().filter_map(DimItem::cast)
    }

    /// The type of `SHARED AS type name, ...`, before the names.
    pub fn as_clause(self) -> Option<AsClause<'a>> {
        child(self.0, AsClause::cast)
    }
}

impl<'a> StaticStmt<'a> {
    pub fn items(self) -> impl Iterator<Item = DimItem<'a>> + 'a {
        self.0.child_nodes().filter_map(DimItem::cast)
    }

    /// The type of `STATIC AS type name, ...`, before the names.
    pub fn as_clause(self) -> Option<AsClause<'a>> {
        child(self.0, AsClause::cast)
    }
}

impl<'a> ProcDef<'a> {
    pub fn header(self) -> Option<ProcHeader<'a>> {
        child(self.0, ProcHeader::cast)
    }

    /// The body's statement nodes, `Error` nodes included; not the header or the `END SUB`.
    pub fn body(self) -> impl Iterator<Item = Node<'a>> + 'a {
        self.0
            .child_nodes()
            .filter(|n| !matches!(n.kind(), SyntaxKind::ProcHeader | SyntaxKind::ProcEnd))
    }

    /// The closing `END SUB`/`END FUNCTION`; `None` when it is missing.
    pub fn end(self) -> Option<ProcEnd<'a>> {
        child(self.0, ProcEnd::cast)
    }
}

impl<'a> ProcHeader<'a> {
    /// The `SUB` or `FUNCTION` word.
    pub fn keyword(self) -> Option<Tok> {
        self.0.child_tokens().next()
    }

    /// The procedure's name, with its suffix; one written with blanks around its dots as one token over it.
    pub fn name(self) -> Option<Tok> {
        spaced_name(self.0).or_else(|| self.0.child_tokens().nth(1).filter(|t| t.kind == Ident))
    }

    /// How many of the header's own tokens the keyword and the name are: a name with blanks around its dots is
    /// a node of its own.
    fn head_tokens(self) -> usize {
        if spaced_name(self.0).is_some() { 1 } else { 2 }
    }

    pub fn param_list(self) -> Option<ParamList<'a>> {
        child(self.0, ParamList::cast)
    }

    /// The parameters; none without a parameter list.
    pub fn params(self) -> impl Iterator<Item = Param<'a>> + 'a {
        self.param_list().into_iter().flat_map(|l| l.params())
    }

    /// The C name after `ALIAS` (a string or a name; only inside `DECLARE LIBRARY`).
    pub fn alias(self) -> Option<Tok> {
        let mut tokens = self.0.child_tokens().skip(self.head_tokens());
        tokens.next().filter(|t| t.kind == Ident)?;
        tokens.next()
    }

    /// `AS type` after a FUNCTION's parameters: in a file with the extension `ENUM` on, an enum's name (design D5 of
    /// `extensions-switch-enum`), and in a `DECLARE FUNCTION` outside a library, which QB64pe skips.
    pub fn result_as(self) -> Option<AsClause<'a>> {
        child(self.0, AsClause::cast)
    }

    /// `RETURNS type` or `RETURNS (name AS type, ...)` after a FUNCTION's parameters, in a file with
    /// `COLLECTIONS` or `RETURNVALUE` on (design 6 of `return-value`).
    pub fn result_list(self) -> Option<ResultList<'a>> {
        child(self.0, ResultList::cast)
    }

    /// The clause that gives a FUNCTION's one result its type: `RETURNS type`, or the `AS type` that `sema`
    /// refuses where `RETURNS` is the form.
    pub fn result_type(self) -> Option<AsClause<'a>> {
        self.result_as().or_else(|| self.result_list()?.single())
    }

    /// The `STATIC` word after the header (`SUB s (x) STATIC`: every local is static).
    pub fn static_word(self) -> Option<Tok> {
        let last = self.0.child_tokens().filter(|t| t.kind != Newline).last()?;
        let after_name = self.0.child_tokens().count() > self.head_tokens();
        (after_name && last.kind == Ident && self.alias() != Some(last)).then_some(last)
    }
}

impl<'a> ResultList<'a> {
    /// The word `RETURNS`.
    pub fn keyword(self) -> Option<Tok> {
        self.0
            .child_tokens()
            .next()
            .or_else(|| self.single()?.node().child_tokens().next())
    }

    /// The type of one result: an `AsClause` whose first word is `RETURNS`. `None` for a list in parentheses.
    pub fn single(self) -> Option<AsClause<'a>> {
        child(self.0, AsClause::cast)
    }

    /// The results of a list in parentheses, each a name and its `AS` clause; none for one result.
    pub fn results(self) -> impl Iterator<Item = Param<'a>> + 'a {
        self.0.child_nodes().filter_map(Param::cast)
    }
}

impl<'a> ParamList<'a> {
    pub fn params(self) -> impl Iterator<Item = Param<'a>> + 'a {
        self.0.child_nodes().filter_map(Param::cast)
    }
}

impl<'a> Param<'a> {
    /// The parameter's name, with its suffix.
    pub fn name(self) -> Option<Tok> {
        self.words().last()
    }

    /// The `BYVAL` word (only inside `DECLARE LIBRARY`, or in a `DECLARE` line outside one, which nothing reads).
    pub fn byval(self) -> Option<Tok> {
        let mut words = self.words();
        let first = words.next();
        words.next().and(first)
    }

    /// The `BYREF` word of a parameter of a SUB or FUNCTION in a file with `PARAMS` on (design 4 of
    /// `parameter-passing`). The word before the name is read as `BYREF` only there, and as `BYVAL` only in a
    /// `DECLARE LIBRARY` block or a `DECLARE` line, so this is [`Self::byval`]'s word under the other name.
    pub fn byref(self) -> Option<Tok> {
        self.byval()
    }

    /// The `REDIM` word of `BYREF REDIM name()` (OpenSpec change `next-declarations`).
    pub fn redim(self) -> Option<Tok> {
        let mut words = self.words().skip(1);
        let word = words.next();
        words.next().and(word)
    }

    /// The words before an array parameter's `(`: what stands between its parentheses is skipped, words included
    /// (`a(n)`).
    fn words(self) -> impl Iterator<Item = Tok> + 'a {
        let before_parens = self.0.child_tokens().take_while(|t| t.kind != LParen);
        before_parens.filter(|t| t.kind == Ident)
    }

    pub fn as_clause(self) -> Option<AsClause<'a>> {
        child(self.0, AsClause::cast)
    }

    /// The `(` of an array parameter (`a()`, `a(,)`).
    pub fn array_parens(self) -> Option<Tok> {
        self.0.child_tokens().find(|t| t.kind == LParen)
    }
}

impl ProcEnd<'_> {
    /// The `SUB` or `FUNCTION` word after `END`.
    pub fn keyword(self) -> Option<Tok> {
        self.0.child_tokens().nth(1)
    }
}

impl<'a> CallStmt<'a> {
    /// The `CALL` word, when written.
    pub fn call_keyword(self) -> Option<Tok> {
        self.0
            .children()
            .take_while(|e| e.as_node().is_none())
            .filter_map(|e| e.as_token())
            .find(|t| t.kind == Ident)
    }

    /// The called name, with its suffix.
    pub fn name(self) -> Option<Tok> {
        child(self.0, NameRef::cast).and_then(|n| n.name())
    }

    /// The arguments, with or without parentheses; `None` when there are none.
    pub fn arg_list(self) -> Option<ArgList<'a>> {
        child(self.0, ArgList::cast)
    }

    /// Whether the argument list has parentheses of its own: after `CALL`, and without it in the form
    /// `Show(3, 4)` of the extension `CALLPARENS`. In `Bump (n)` of the old form the parentheses are the argument's.
    pub fn paren_args(self) -> bool {
        self.arg_list().is_some_and(ArgList::has_parens)
    }

    /// Arguments the parser did not read as expressions: those without `CALL` that do not parse, and those of a
    /// built-in statement with a template after `CALL` (no diagnostic was reported).
    pub fn unparsed_args(self) -> Option<Node<'a>> {
        self.arg_list()?
            .node()
            .child_nodes()
            .find(|n| n.kind() == SyntaxKind::Error)
    }
}

impl ExitStmt<'_> {
    /// The `SUB` or `FUNCTION` word after `EXIT`.
    pub fn keyword(self) -> Option<Tok> {
        self.0.child_tokens().nth(1)
    }
}

impl<'a> DeclareStmt<'a> {
    pub fn header(self) -> Option<ProcHeader<'a>> {
        child(self.0, ProcHeader::cast)
    }
}

impl LabelDef<'_> {
    /// The label's name (without the `:`).
    pub fn name(self) -> Option<Tok> {
        self.0.child_tokens().find(|t| t.kind == Ident)
    }
}

impl OnErrorStmt<'_> {
    /// The label after `GOTO` (and after `_NEWHANDLER`), or the `Number` token (`0`).
    pub fn target(self) -> Option<Tok> {
        let mut words = self.0.child_tokens().filter(|t| matches!(t.kind, Ident | Number));
        words.nth(3).map(|third| words.next().unwrap_or(third))
    }

    /// `_NEWHANDLER` or `_LASTHANDLER` before the label (QB64's handler chain).
    pub fn handler_word(self) -> Option<Tok> {
        let mut words = self.0.child_tokens().filter(|t| matches!(t.kind, Ident | Number));
        let word = words.nth(3)?;
        words.next().map(|_| word)
    }
}

impl ResumeStmt<'_> {
    /// The word or number after `RESUME` (`NEXT`, `0`, a label); `None` for a bare `RESUME`.
    pub fn target(self) -> Option<Tok> {
        self.0
            .child_tokens()
            .filter(|t| matches!(t.kind, Ident | Number))
            .nth(1)
    }
}

impl<'a> ErrorStmt<'a> {
    /// The error number's expression.
    pub fn value(self) -> Option<Expr<'a>> {
        child(self.0, Expr::cast)
    }

    /// The message after the comma.
    pub fn message(self) -> Option<Expr<'a>> {
        self.0.child_nodes().filter_map(Expr::cast).nth(1)
    }
}

impl LineNumber<'_> {
    /// The `Number` token.
    pub fn number(self) -> Option<Tok> {
        self.0.child_tokens().find(|t| t.kind == Number)
    }
}

/// The label or line number after the statement's word; `None` when missing (or for a bare `RETURN`).
fn jump_target(node: Node<'_>) -> Option<Tok> {
    node.child_tokens().filter(|t| matches!(t.kind, Ident | Number)).nth(1)
}

impl GotoStmt<'_> {
    pub fn target(self) -> Option<Tok> {
        jump_target(self.0)
    }
}

impl GosubStmt<'_> {
    pub fn target(self) -> Option<Tok> {
        jump_target(self.0)
    }
}

impl<'a> OnJumpStmt<'a> {
    /// The value `n` of `ON n GOTO …`.
    pub fn value(self) -> Option<Expr<'a>> {
        child(self.0, Expr::cast)
    }

    /// `GOTO` or `GOSUB`.
    pub fn keyword(self) -> Option<Tok> {
        words(self.0).nth(1)
    }

    /// The targets after the keyword, in order, each a label name or a line number; `None` where one is left out
    /// (`ON n GOTO a, , b` gives three, the second `None`).
    pub fn targets(self) -> Vec<Option<Tok>> {
        let Some(kw) = self.keyword() else {
            return Vec::new();
        };
        let mut out = Vec::new();
        let mut cur = None;
        let mut any = false;
        for t in self.0.child_tokens().filter(|t| t.span.start > kw.span.start) {
            match t.kind {
                Ident | Number => {
                    cur = Some(t);
                    any = true;
                }
                Comma => {
                    out.push(cur.take());
                    any = true;
                }
                _ => {}
            }
        }
        if any {
            out.push(cur);
        }
        out
    }
}

impl ReturnStmt<'_> {
    pub fn target(self) -> Option<Tok> {
        jump_target(self.0)
    }
}

impl<'a> ProcReturnStmt<'a> {
    /// The word `RETURN`.
    pub fn keyword(self) -> Option<Tok> {
        self.0.child_tokens().next()
    }

    /// The values after `RETURN`, in order; none for a bare `RETURN`.
    pub fn values(self) -> impl Iterator<Item = Expr<'a>> + 'a {
        self.0.child_nodes().filter_map(Expr::cast)
    }
}

impl<'a> OnEventStmt<'a> {
    /// The event's word (`TIMER`, `KEY`, …).
    pub fn event(self) -> Option<Tok> {
        words(self.0).nth(1)
    }

    /// The parentheses after the event.
    pub fn args(self) -> Option<ArgList<'a>> {
        child(self.0, ArgList::cast)
    }

    /// The names and numbers after the event and its parentheses: `GOSUB` and the label or line number, or the
    /// SUB's name (its argument is a node, not among them).
    pub fn handler_words(self) -> Vec<Tok> {
        let Some(event) = self.event() else {
            return Vec::new();
        };
        self.0
            .child_tokens()
            .filter(|t| t.span.start > event.span.start && matches!(t.kind, Ident | Number))
            .collect()
    }

    /// The SUB's argument (`ON TIMER(1) handler 5`).
    pub fn argument(self) -> Option<Expr<'a>> {
        self.0.child_nodes().filter_map(Expr::cast).next()
    }
}

impl<'a> KeyStmt<'a> {
    /// `ON`, `OFF` or `LIST`; `None` for `KEY n, text$`.
    pub fn word(self) -> Option<Tok> {
        words(self.0).nth(1)
    }

    /// `n` and `text$` of `KEY n, text$`.
    pub fn exprs(self) -> impl Iterator<Item = Expr<'a>> + 'a {
        self.0.child_nodes().filter_map(Expr::cast)
    }
}

/// One item of a `DATA` statement: its text without the blanks around it (`span`), quotes included when
/// `quoted`. An empty item (`DATA a,,b`, a trailing `,`) has an empty span.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DataItem {
    pub span: Span,
    pub quoted: bool,
}

impl DataStmt<'_> {
    /// The `DataText` token; `None` for `DATA` with nothing after it.
    pub fn text(self) -> Option<Tok> {
        self.0.child_tokens().find(|t| t.kind == DataText)
    }

    /// The items, split from `bytes` (the file's bytes) by the old compiler's rule (`crate::data`); `n` commas
    /// give `n + 1` items (measured M2). `DATA` with nothing after it is one empty item (measured,
    /// `verification\v22_c_order`), at the end of the statement.
    pub fn items(self, bytes: &[u8]) -> Vec<DataItem> {
        let Some(t) = self.text() else {
            let end = self.0.span().end;
            return vec![DataItem {
                span: Span::new(self.0.span().file, end, end),
                quoted: false,
            }];
        };
        let span = |s: usize, e: usize| Span::new(t.span.file, qb64rust_base::to_u32(s), qb64rust_base::to_u32(e));
        crate::data::scan(bytes, t.span.start as usize)
            .items
            .into_iter()
            .map(|it| DataItem {
                span: span(it.start, it.end),
                quoted: it.quoted,
            })
            .collect()
    }
}

impl<'a> ReadStmt<'a> {
    /// The targets, in order (parsed as expressions; `sema` checks that each is a variable).
    pub fn targets(self) -> impl Iterator<Item = Expr<'a>> + 'a {
        self.0.child_nodes().filter_map(Expr::cast)
    }
}

impl RestoreStmt<'_> {
    /// The label or line number after `RESTORE`; `None` for a bare `RESTORE`.
    pub fn target(self) -> Option<Tok> {
        jump_target(self.0)
    }
}

impl<'a> ConstStmt<'a> {
    pub fn items(self) -> impl Iterator<Item = ConstItem<'a>> + 'a {
        self.0.child_nodes().filter_map(ConstItem::cast)
    }
}

impl<'a> ConstItem<'a> {
    /// The constant's name, with its suffix.
    pub fn name(self) -> Option<Tok> {
        self.0.child_tokens().find(|t| t.kind == Ident)
    }

    /// The expression after `=`.
    pub fn value(self) -> Option<Expr<'a>> {
        child(self.0, Expr::cast)
    }

    /// `AS type` after the name, where `DIMINIT` is on.
    pub fn as_clause(self) -> Option<AsClause<'a>> {
        child(self.0, AsClause::cast)
    }
}

impl OptionStmt<'_> {
    /// The word after `OPTION` (`BASE`, `_EXPLICIT`, `_EXPLICITARRAY`, or a spelling without `_`).
    pub fn word(self) -> Option<Tok> {
        words(self.0).nth(1)
    }

    /// The `Number` token after `OPTION BASE`.
    pub fn base(self) -> Option<Tok> {
        self.0.child_tokens().find(|t| t.kind == Number)
    }
}

/// The child nodes of a block or branch that are statements: all but the given header and closer kinds.
fn body_of<'a>(node: Node<'a>, skip: &'static [SyntaxKind]) -> impl Iterator<Item = Node<'a>> + 'a {
    node.child_nodes().filter(move |n| !skip.contains(&n.kind()))
}

/// The child `Ident` tokens of a node (its words: `FOR`, `TO`, `STEP`...), in order.
fn words(node: Node<'_>) -> impl Iterator<Item = Tok> + '_ {
    node.child_tokens().filter(|t| t.kind == Ident)
}

impl<'a> PaletteUsingStmt<'a> {
    /// The array after `USING`, with its index (`a(0)`), with empty parentheses (`a()`) or alone (`a`).
    pub fn target(self) -> Option<Expr<'a>> {
        child(self.0, Expr::cast)
    }
}

impl<'a> RunStmt<'a> {
    /// The expression after `RUN`: a label or line number alone, a file name, any other value.
    pub fn operand(self) -> Option<Expr<'a>> {
        child(self.0, Expr::cast)
    }
}

impl<'a> CrossCloser<'a> {
    /// The closer or branch node it holds.
    pub fn inner(self) -> Option<Node<'a>> {
        self.0.child_nodes().next()
    }
}

impl BlockEnd<'_> {
    /// The closer's words (`END` `IF`, or `ENDIF`, `WEND`).
    pub fn keywords(self) -> impl Iterator<Item = Tok> {
        words(self.0)
    }
}

impl<'a> IfBlock<'a> {
    /// The first branch (`IF cond THEN` and its statements).
    pub fn if_branch(self) -> Option<IfBranch<'a>> {
        child(self.0, IfBranch::cast)
    }

    pub fn else_if_branches(self) -> impl Iterator<Item = ElseIfBranch<'a>> + 'a {
        self.0.child_nodes().filter_map(ElseIfBranch::cast)
    }

    pub fn else_branch(self) -> Option<ElseBranch<'a>> {
        child(self.0, ElseBranch::cast)
    }

    /// The `END IF`; `None` when it is missing.
    pub fn end(self) -> Option<BlockEnd<'a>> {
        child(self.0, BlockEnd::cast)
    }
}

impl<'a> IfHeader<'a> {
    /// The `IF` or `ELSEIF` word.
    pub fn keyword(self) -> Option<Tok> {
        words(self.0).next()
    }

    pub fn condition(self) -> Option<Expr<'a>> {
        child(self.0, Expr::cast)
    }
}

impl<'a> IfBranch<'a> {
    pub fn header(self) -> Option<IfHeader<'a>> {
        child(self.0, IfHeader::cast)
    }

    pub fn body(self) -> impl Iterator<Item = Node<'a>> + 'a {
        body_of(self.0, &[SyntaxKind::IfHeader])
    }
}

impl<'a> ElseIfBranch<'a> {
    pub fn header(self) -> Option<IfHeader<'a>> {
        child(self.0, IfHeader::cast)
    }

    pub fn body(self) -> impl Iterator<Item = Node<'a>> + 'a {
        body_of(self.0, &[SyntaxKind::IfHeader])
    }
}

impl<'a> ElseBranch<'a> {
    /// The `ELSE` word.
    pub fn keyword(self) -> Option<Tok> {
        words(self.0).next()
    }

    pub fn body(self) -> impl Iterator<Item = Node<'a>> + 'a {
        body_of(self.0, &[])
    }
}

impl<'a> IfStmt<'a> {
    pub fn header(self) -> Option<IfHeader<'a>> {
        child(self.0, IfHeader::cast)
    }

    /// The statements after `THEN` (or the `GotoStmt` of `IF c GOTO x`).
    pub fn then_branch(self) -> Option<LineBranch<'a>> {
        child(self.0, LineBranch::cast)
    }

    /// The statements after `ELSE`; `None` without `ELSE`.
    pub fn else_branch(self) -> Option<LineBranch<'a>> {
        self.0.child_nodes().filter_map(LineBranch::cast).nth(1)
    }
}

impl<'a> LineBranch<'a> {
    /// The statement nodes (an `ImplicitGoto` for `THEN 10`).
    pub fn statements(self) -> impl Iterator<Item = Node<'a>> + 'a {
        body_of(self.0, &[])
    }
}

impl ImplicitGoto<'_> {
    /// The line number jumped to.
    pub fn number(self) -> Option<Tok> {
        self.0.child_tokens().find(|t| t.kind == Number)
    }
}

impl<'a> ForBlock<'a> {
    pub fn header(self) -> Option<ForHeader<'a>> {
        child(self.0, ForHeader::cast)
    }

    /// The header of a `FOR EACH` loop (spec `language/enums`), which stands in place of [`Self::header`].
    pub fn each_header(self) -> Option<ForEachHeader<'a>> {
        child(self.0, ForEachHeader::cast)
    }

    pub fn body(self) -> impl Iterator<Item = Node<'a>> + 'a {
        body_of(
            self.0,
            &[SyntaxKind::ForHeader, SyntaxKind::ForEachHeader, SyntaxKind::NextStmt],
        )
    }

    /// The `NEXT` that closes this loop: its own, or, when an inner `NEXT j, i` closed it, that one (an inner
    /// `FOR` nested `d` deep closes this one when its `NEXT` names more than `d` variables). `None` when missing.
    pub fn next(self) -> Option<NextStmt<'a>> {
        self.closer().map(|(n, _)| n)
    }

    /// The variable the closing `NEXT` names for this loop: the first of its own `NEXT`, or the one at this loop's
    /// depth in an inner `NEXT j, i`. `None` for a plain `NEXT` (or when the `NEXT` is missing).
    pub fn next_var(self) -> Option<NameRef<'a>> {
        let (n, depth) = self.closer()?;
        n.vars().nth(depth)
    }

    /// [`Self::next`] with this loop's place among the variables it names: 0 for its own `NEXT`, the depth of this
    /// loop above the inner one for an inner `NEXT j, i`.
    pub fn closer(self) -> Option<(NextStmt<'a>, usize)> {
        if let Some(n) = child(self.0, NextStmt::cast) {
            return Some((n, 0));
        }
        let mut depth = 1;
        let mut inner = self.body().last().and_then(ForBlock::cast);
        while let Some(f) = inner {
            if let Some(n) = child(f.0, NextStmt::cast) {
                return (n.vars().count() > depth).then_some((n, depth));
            }
            depth += 1;
            inner = f.body().last().and_then(ForBlock::cast);
        }
        None
    }
}

impl<'a> ForHeader<'a> {
    /// The loop variable.
    pub fn var(self) -> Option<NameRef<'a>> {
        child(self.0, NameRef::cast)
    }

    /// The indexes after the loop variable's name (`FOR r.m(i) = …`); `None` without them.
    pub fn var_args(self) -> Option<ArgList<'a>> {
        child(self.0, ArgList::cast)
    }

    /// The counter's type, where the line declares it (`FOR i AS INTEGER = …`, extension `DIMINIT`); `None`
    /// without it.
    pub fn as_clause(self) -> Option<AsClause<'a>> {
        child(self.0, AsClause::cast)
    }

    pub fn start(self) -> Option<Expr<'a>> {
        let eq = self.0.child_tokens().find(|t| t.kind == Eq)?;
        expr_after(self.0, eq.span.end)
    }

    /// The expression after `TO`.
    pub fn end(self) -> Option<Expr<'a>> {
        expr_after(self.0, words(self.0).nth(1)?.span.end)
    }

    /// The expression after `STEP`; `None` without `STEP`.
    pub fn step(self) -> Option<Expr<'a>> {
        expr_after(self.0, words(self.0).nth(2)?.span.end)
    }
}

impl<'a> NextStmt<'a> {
    /// The variables named after `NEXT`; none for `NEXT` alone.
    pub fn vars(self) -> impl Iterator<Item = NameRef<'a>> + 'a {
        self.0.child_nodes().filter_map(NameRef::cast)
    }
}

impl<'a> DoBlock<'a> {
    pub fn header(self) -> Option<DoHeader<'a>> {
        child(self.0, DoHeader::cast)
    }

    pub fn body(self) -> impl Iterator<Item = Node<'a>> + 'a {
        body_of(self.0, &[SyntaxKind::DoHeader, SyntaxKind::LoopStmt])
    }

    /// The `LOOP`; `None` when it is missing.
    pub fn end(self) -> Option<LoopStmt<'a>> {
        child(self.0, LoopStmt::cast)
    }
}

impl<'a> DoHeader<'a> {
    /// `WHILE` or `UNTIL`; `None` when the condition is at `LOOP` or nowhere.
    pub fn cond_word(self) -> Option<Tok> {
        words(self.0).nth(1)
    }

    pub fn condition(self) -> Option<Expr<'a>> {
        child(self.0, Expr::cast)
    }
}

impl<'a> LoopStmt<'a> {
    /// `WHILE` or `UNTIL`; `None` without a condition.
    pub fn cond_word(self) -> Option<Tok> {
        words(self.0).nth(1)
    }

    pub fn condition(self) -> Option<Expr<'a>> {
        child(self.0, Expr::cast)
    }
}

impl<'a> WhileBlock<'a> {
    pub fn header(self) -> Option<WhileHeader<'a>> {
        child(self.0, WhileHeader::cast)
    }

    pub fn body(self) -> impl Iterator<Item = Node<'a>> + 'a {
        body_of(self.0, &[SyntaxKind::WhileHeader, SyntaxKind::BlockEnd])
    }

    /// The `WEND`; `None` when it is missing.
    pub fn end(self) -> Option<BlockEnd<'a>> {
        child(self.0, BlockEnd::cast)
    }
}

impl<'a> WhileHeader<'a> {
    pub fn condition(self) -> Option<Expr<'a>> {
        child(self.0, Expr::cast)
    }
}

impl<'a> SelectBlock<'a> {
    pub fn header(self) -> Option<SelectHeader<'a>> {
        child(self.0, SelectHeader::cast)
    }

    /// Statements before the first `CASE` (each one an error; kept for recovery).
    pub fn before_cases(self) -> impl Iterator<Item = Node<'a>> + 'a {
        body_of(
            self.0,
            &[SyntaxKind::SelectHeader, SyntaxKind::CaseClause, SyntaxKind::BlockEnd],
        )
    }

    pub fn cases(self) -> impl Iterator<Item = CaseClause<'a>> + 'a {
        self.0.child_nodes().filter_map(CaseClause::cast)
    }

    /// The `END SELECT`; `None` when it is missing.
    pub fn end(self) -> Option<BlockEnd<'a>> {
        child(self.0, BlockEnd::cast)
    }
}

impl<'a> SelectHeader<'a> {
    /// `CASE` or `EVERYCASE`.
    pub fn kind_word(self) -> Option<Tok> {
        words(self.0).nth(1)
    }

    /// The expression the cases are compared with.
    pub fn selector(self) -> Option<Expr<'a>> {
        child(self.0, Expr::cast)
    }
}

impl<'a> CaseClause<'a> {
    pub fn header(self) -> Option<CaseHeader<'a>> {
        child(self.0, CaseHeader::cast)
    }

    pub fn body(self) -> impl Iterator<Item = Node<'a>> + 'a {
        body_of(self.0, &[SyntaxKind::CaseHeader])
    }
}

impl<'a> TryBlock<'a> {
    pub fn try_part(self) -> Option<TryPart<'a>> {
        child(self.0, TryPart::cast)
    }

    /// The `CATCH` part; the first one of a block with two (a parse error).
    pub fn catch_part(self) -> Option<CatchPart<'a>> {
        child(self.0, CatchPart::cast)
    }

    /// The `FINALLY` part; the first one of a block with two (a parse error).
    pub fn finally_part(self) -> Option<FinallyPart<'a>> {
        child(self.0, FinallyPart::cast)
    }

    /// The `END TRY`; `None` when it is missing.
    pub fn end(self) -> Option<BlockEnd<'a>> {
        child(self.0, BlockEnd::cast)
    }
}

impl<'a> TryPart<'a> {
    pub fn body(self) -> impl Iterator<Item = Node<'a>> + 'a {
        body_of(self.0, &[])
    }
}

impl<'a> CatchPart<'a> {
    pub fn body(self) -> impl Iterator<Item = Node<'a>> + 'a {
        body_of(self.0, &[])
    }
}

impl<'a> FinallyPart<'a> {
    pub fn body(self) -> impl Iterator<Item = Node<'a>> + 'a {
        body_of(self.0, &[])
    }
}

impl<'a> CaseHeader<'a> {
    /// The `ELSE` of `CASE ELSE`.
    pub fn else_word(self) -> Option<Tok> {
        words(self.0).nth(1)
    }

    pub fn items(self) -> impl Iterator<Item = CaseItem<'a>> + 'a {
        self.0.child_nodes().filter_map(CaseItem::cast)
    }
}

impl<'a> CaseItem<'a> {
    /// The comparison operator of `IS <op> expr`; `None` for the other forms.
    pub fn is_op(self) -> Option<Tok> {
        self.0
            .child_tokens()
            .find(|t| matches!(t.kind, Eq | Ne | Lt | Gt | Le | Ge))
    }

    /// The expression; for `a TO b`, `a`.
    pub fn value(self) -> Option<Expr<'a>> {
        child(self.0, Expr::cast)
    }

    /// `b` of `a TO b`; `None` for the other forms.
    pub fn upper(self) -> Option<Expr<'a>> {
        let first_end = self.value()?.node().span().end;
        let to = words(self.0).find(|t| t.span.start >= first_end)?;
        expr_after(self.0, to.span.end)
    }
}

impl<'a> TypeBlock<'a> {
    pub fn header(self) -> Option<TypeHeader<'a>> {
        child(self.0, TypeHeader::cast)
    }

    pub fn fields(self) -> impl Iterator<Item = TypeField<'a>> + 'a {
        self.0.child_nodes().filter_map(TypeField::cast)
    }

    /// The `END TYPE`; `None` when it is missing.
    pub fn end(self) -> Option<BlockEnd<'a>> {
        child(self.0, BlockEnd::cast)
    }
}

impl TypeHeader<'_> {
    /// The type's name.
    pub fn name(self) -> Option<Tok> {
        words(self.0).nth(1)
    }

    /// Whether the header is `REF TYPE` (or `_REF TYPE`): a shared record type, in a file with `REFTYPES` on (design
    /// D4 of `ref-type`). The word `REF` is in a `RefMarker` child, so [`Self::name`] reads past it.
    pub fn is_ref(self) -> bool {
        self.ref_word().is_some()
    }

    /// The word `REF` of a `REF TYPE` header.
    pub fn ref_word(self) -> Option<Tok> {
        self.0
            .child_nodes()
            .find(|n| n.kind() == SyntaxKind::RefMarker)
            .and_then(|n| words(n).next())
    }
}

impl ModuleStmt<'_> {
    /// The module's name, after `MODULE`.
    pub fn name(self) -> Option<Tok> {
        words(self.0).nth(1)
    }
}

impl<'a> ExportStmt<'a> {
    /// The exported names, after `EXPORT`.
    pub fn names(self) -> impl Iterator<Item = Tok> + 'a {
        words(self.0).skip(1)
    }
}

impl<'a> ImportStmt<'a> {
    /// The names before `AS` or `FROM`: the module's name in `IMPORT Words`, the names brought in bare in
    /// `IMPORT a, b FROM Words`.
    pub fn items(self) -> impl Iterator<Item = Tok> + 'a {
        self.0
            .child_nodes()
            .filter_map(ImportItem::cast)
            .filter_map(|i| words(i.0).next())
    }

    /// The token after the first `FROM`, if any.
    fn after_from(self) -> Option<Tok> {
        let from = child(self.0, ImportFrom::cast)?;
        from.0.child_tokens().filter(|t| !t.kind.is_trivia()).nth(1)
    }

    /// The module the line names: the name after `FROM` in `IMPORT a, b FROM Words`, else the line's one item.
    pub fn module(self) -> Option<Tok> {
        match self.after_from() {
            Some(t) if t.kind == Ident => Some(t),
            _ => self.items().next(),
        }
    }

    /// Whether the line brings names in bare (`IMPORT a, b FROM Words`).
    pub fn is_bare(self) -> bool {
        self.after_from().is_some_and(|t| t.kind == Ident)
    }

    /// The alias after `AS`, if any.
    pub fn alias(self) -> Option<Tok> {
        let alias = child(self.0, ImportAlias::cast)?;
        words(alias.0).nth(1)
    }

    /// The module's file after `FROM`, a string token with its quotes, if any.
    pub fn path(self) -> Option<Tok> {
        self.after_from().filter(|t| t.kind == StringLit)
    }
}

impl<'a> EnumBlock<'a> {
    pub fn header(self) -> Option<EnumHeader<'a>> {
        child(self.0, EnumHeader::cast)
    }

    pub fn members(self) -> impl Iterator<Item = EnumMember<'a>> + 'a {
        self.0.child_nodes().filter_map(EnumMember::cast)
    }

    /// The `END ENUM`; `None` when it is missing.
    pub fn end(self) -> Option<BlockEnd<'a>> {
        child(self.0, BlockEnd::cast)
    }
}

impl EnumHeader<'_> {
    /// The enum's name.
    pub fn name(self) -> Option<Tok> {
        words(self.0).nth(1)
    }
}

impl<'a> EnumMember<'a> {
    /// The member's name.
    pub fn name(self) -> Option<Tok> {
        words(self.0).next()
    }

    /// The expression after `=`; `None` without `=`.
    pub fn value(self) -> Option<Expr<'a>> {
        let eq = self.0.child_tokens().find(|t| t.kind == Eq)?;
        expr_after(self.0, eq.span.end)
    }
}

impl<'a> ForEachHeader<'a> {
    /// The loop variable, after `EACH`.
    pub fn var(self) -> Option<NameRef<'a>> {
        self.0.child_nodes().filter_map(NameRef::cast).next()
    }

    /// The variable's type, where the line declares it (`FOR EACH n AS LONG IN names`, extension `DIMINIT`); `None`
    /// without it.
    pub fn as_clause(self) -> Option<AsClause<'a>> {
        child(self.0, AsClause::cast)
    }

    /// The enum's name, after `IN`.
    pub fn enum_name(self) -> Option<NameRef<'a>> {
        self.0.child_nodes().filter_map(NameRef::cast).nth(1)
    }

    /// What the loop goes over, after `IN`: an enum's name, or with `COLLECTIONS` on any expression (design D9 of
    /// `lists-and-maps`).
    pub fn source(self) -> Option<Expr<'a>> {
        self.0.child_nodes().filter_map(Expr::cast).nth(1)
    }
}

impl<'a> TypeField<'a> {
    /// The field names (one for `name AS type`, several for `AS type a, b`).
    pub fn names(self) -> impl Iterator<Item = FieldName<'a>> + 'a {
        self.0.child_nodes().filter_map(FieldName::cast)
    }

    pub fn as_clause(self) -> Option<AsClause<'a>> {
        child(self.0, AsClause::cast)
    }

    /// The markers outside every [`FieldName`]: before the name (`_DYNAMIC v(1 TO 3) AS LONG`) and after the type
    /// (`v(1) AS LONG _DYNAMIC`), in source order. They belong to every name of the field.
    pub fn markers(self) -> impl Iterator<Item = Tok> + 'a {
        markers(self.0)
    }
}

impl<'a> FieldName<'a> {
    pub fn name(self) -> Option<Tok> {
        words(self.0).next()
    }

    /// The element bounds of an array field.
    pub fn bounds(self) -> Option<ArrayBounds<'a>> {
        child(self.0, ArrayBounds::cast)
    }

    /// This name's own markers (`_DYNAMIC` or `_STATIC`), in source order.
    pub fn markers(self) -> impl Iterator<Item = Tok> + 'a {
        markers(self.0)
    }
}

/// The token of each [`FieldMarker`] child of a node.
fn markers<'a>(node: Node<'a>) -> impl Iterator<Item = Tok> + 'a {
    node.child_nodes()
        .filter_map(FieldMarker::cast)
        .filter_map(|m| m.0.child_tokens().find(|t| t.kind == Ident))
}

impl<'a> ArrayBounds<'a> {
    /// One `(lower, upper)` per dimension: `(None, Some(u))` for `u`, `(Some(l), Some(u))` for `l TO u`.
    pub fn ranges(self) -> Vec<(Option<Expr<'a>>, Option<Expr<'a>>)> {
        let mut out = Vec::new();
        let mut cur: (Option<Expr>, Option<Expr>) = (None, None);
        let mut after_to = false;
        for e in self.0.children() {
            match e {
                Element::Node(n) => {
                    if let Some(x) = Expr::cast(n) {
                        if after_to {
                            cur.1 = Some(x);
                        } else {
                            cur = (None, Some(x));
                        }
                    }
                }
                Element::Token(t) if t.kind == Ident => {
                    // `TO`: the expression before it is the lower bound.
                    cur = (cur.1, None);
                    after_to = true;
                }
                Element::Token(t) if t.kind == Comma => {
                    out.push(std::mem::take(&mut cur));
                    after_to = false;
                }
                Element::Token(_) => {}
            }
        }
        if cur.0.is_some() || cur.1.is_some() {
            out.push(cur);
        }
        out
    }
}

impl<'a> DeclareLibraryBlock<'a> {
    pub fn header(self) -> Option<DeclareLibraryHeader<'a>> {
        child(self.0, DeclareLibraryHeader::cast)
    }

    /// The declared procedures.
    pub fn procs(self) -> impl Iterator<Item = ProcHeader<'a>> + 'a {
        self.0.child_nodes().filter_map(ProcHeader::cast)
    }

    /// The `END DECLARE`; `None` when it is missing.
    pub fn end(self) -> Option<BlockEnd<'a>> {
        child(self.0, BlockEnd::cast)
    }
}

impl DeclareLibraryHeader<'_> {
    /// The `CUSTOMTYPE`, `DYNAMIC` or `STATIC` word, if any.
    pub fn kind_word(self) -> Option<Tok> {
        let w: Vec<Tok> = words(self.0).collect();
        (w.len() == 3).then(|| w[1])
    }

    /// The library names (string literals).
    pub fn names(self) -> impl Iterator<Item = Tok> {
        self.0.child_tokens().filter(|t| t.kind == SyntaxKind::StringLit)
    }
}

impl<'a> DefFnBlock<'a> {
    pub fn header(self) -> Option<DefFnHeader<'a>> {
        child(self.0, DefFnHeader::cast)
    }

    pub fn body(self) -> impl Iterator<Item = Node<'a>> + 'a {
        body_of(self.0, &[SyntaxKind::DefFnHeader, SyntaxKind::BlockEnd])
    }

    /// The `END DEF`; `None` when it is missing.
    pub fn end(self) -> Option<BlockEnd<'a>> {
        child(self.0, BlockEnd::cast)
    }
}

impl<'a> DefFnHeader<'a> {
    /// The function's name (`FNname`).
    pub fn name(self) -> Option<Tok> {
        words(self.0).nth(1)
    }

    pub fn param_list(self) -> Option<ParamList<'a>> {
        child(self.0, ParamList::cast)
    }
}

impl<'a> DefFnStmt<'a> {
    pub fn header(self) -> Option<DefFnHeader<'a>> {
        child(self.0, DefFnHeader::cast)
    }

    /// The expression after `=`.
    pub fn value(self) -> Option<Expr<'a>> {
        child(self.0, Expr::cast)
    }
}

impl<'a> DimItem<'a> {
    /// The declared name, with its suffix; one written with blanks around its dots as one token over it.
    pub fn name(self) -> Option<Tok> {
        spaced_name(self.0).or_else(|| self.0.child_tokens().find(|t| t.kind == Ident))
    }

    pub fn as_clause(self) -> Option<AsClause<'a>> {
        child(self.0, AsClause::cast)
    }

    /// The bounds of an array (`(5)`, `(1 TO 3, 2)`, `()`); `None` for a scalar.
    pub fn bounds(self) -> Option<ArrayBounds<'a>> {
        child(self.0, ArrayBounds::cast)
    }

    /// The `= value` at the item's end, where the extension `DIMINIT` is on; `None` without it.
    pub fn value(self) -> Option<DimValue<'a>> {
        child(self.0, DimValue::cast)
    }

    /// Whether the item names a member array (`REDIM a(1).m(5)`): its name is followed by `.member` parts.
    pub fn is_member_path(self) -> bool {
        self.0.child_tokens().any(|t| t.kind == SyntaxKind::Dot)
    }

    /// The parts of the item's name, each with the parentheses that follow it: one part for a plain item, more
    /// for a member array (`a(1).m(5)` gives `a` with `(1)` and `m` with `(5)`).
    pub fn path(self) -> Vec<(Tok, Option<ArrayBounds<'a>>)> {
        let mut out: Vec<(Tok, Option<ArrayBounds<'a>>)> = Vec::new();
        for e in self.0.children() {
            match e {
                Element::Token(t) if t.kind == Ident => out.push((t, None)),
                Element::Node(n) => {
                    if let (Some(bounds), Some(last)) = (ArrayBounds::cast(n), out.last_mut()) {
                        last.1 = Some(bounds);
                    }
                }
                Element::Token(_) => {}
            }
        }
        out
    }
}

impl<'a> DimValue<'a> {
    /// The expression after `=`; `None` when it did not parse.
    pub fn expr(self) -> Option<Expr<'a>> {
        child(self.0, Expr::cast)
    }
}

impl<'a> AsClause<'a> {
    /// The type words after `AS` (`LONG`, or `_UNSIGNED` `LONG`).
    pub fn type_words(self) -> impl Iterator<Item = Tok> + 'a {
        self.0
            .child_tokens()
            .take_while(|t| t.kind != Star)
            .filter(|t| t.kind == Ident)
            .skip(1)
    }

    /// The size after `*` (`8` in `AS STRING * 8`; only in a `TYPE` field).
    pub fn size(self) -> Option<Tok> {
        self.0.child_tokens().skip_while(|t| t.kind != Star).nth(1)
    }

    /// The list or map type after `AS`, in a file with `COLLECTIONS` on (`AS LIST OF STRING`).
    pub fn coll_type(self) -> Option<CollType<'a>> {
        child(self.0, CollType::cast)
    }
}

impl<'a> CollType<'a> {
    /// Whether the type is a map (`MAP OF … TO …`): it has a key and an item. Else it is a list. A `MAP OF x` with
    /// no `TO` has one part and a parse error, and reads as a list here.
    pub fn is_map(self) -> bool {
        self.0.child_nodes().filter_map(CollPart::cast).count() == 2
    }

    /// The key's type of a map: its first part. `None` for a list.
    pub fn key(self) -> Option<CollPart<'a>> {
        if !self.is_map() {
            return None;
        }
        self.0.child_nodes().find_map(CollPart::cast)
    }

    /// The items' type: a list's only part, a map's second.
    pub fn item(self) -> Option<CollPart<'a>> {
        let skip = usize::from(self.is_map());
        self.0.child_nodes().filter_map(CollPart::cast).nth(skip)
    }
}

impl<'a> CollPart<'a> {
    /// A nested list or map type (`LIST OF LIST OF LONG`).
    pub fn coll_type(self) -> Option<CollType<'a>> {
        child(self.0, CollType::cast)
    }

    /// The type words, when the part is no nested type (`STRING`, or `_UNSIGNED` `LONG`).
    pub fn type_words(self) -> impl Iterator<Item = Tok> + 'a {
        self.0
            .child_tokens()
            .take_while(|t| t.kind != Star)
            .filter(|t| t.kind == Ident)
    }

    /// The size after `*` (`4` in `LIST OF STRING * 4`, which `sema` refuses).
    pub fn size(self) -> Option<Tok> {
        self.0.child_tokens().skip_while(|t| t.kind != Star).nth(1)
    }
}

impl<'a> AssignStmt<'a> {
    /// What is assigned (after an optional `LET`): a `NameRef`, or a `CallExpr` or `FieldExpr` for an index or
    /// member access.
    pub fn target(self) -> Option<Expr<'a>> {
        let eq_start = self
            .0
            .child_tokens()
            .find(|t| t.kind == Eq)
            .map_or(u32::MAX, |t| t.span.start);
        self.0
            .child_nodes()
            .filter(|n| n.offset < eq_start)
            .find_map(Expr::cast)
    }

    /// The expression after `=`.
    pub fn value(self) -> Option<Expr<'a>> {
        let eq_end = self.0.child_tokens().find(|t| t.kind == Eq)?.span.end;
        expr_after(self.0, eq_end)
    }

    /// The operator of a compound assignment (`+`, `-` or `*` of `n += 1`, extension `OPASSIGN`); `None` for a
    /// plain assignment.
    pub fn op(self) -> Option<Tok> {
        self.0
            .child_tokens()
            .take_while(|t| t.kind != Eq)
            .find(|t| matches!(t.kind, Plus | Minus | Star))
    }
}

impl<'a> MultiAssignStmt<'a> {
    /// The targets before `=`, in order.
    pub fn targets(self) -> impl Iterator<Item = Expr<'a>> + 'a {
        let eq_start = self
            .0
            .child_tokens()
            .find(|t| t.kind == Eq)
            .map_or(u32::MAX, |t| t.span.start);
        self.0
            .child_nodes()
            .filter(move |n| n.offset < eq_start)
            .filter_map(Expr::cast)
    }

    /// The expression after `=`: the call that gives the results.
    pub fn value(self) -> Option<Expr<'a>> {
        let eq_end = self.0.child_tokens().find(|t| t.kind == Eq)?.span.end;
        expr_after(self.0, eq_end)
    }
}

impl<'a> OpStmt<'a> {
    /// The place and the operation, a `FieldExpr` (`grid[0].Add`).
    pub fn target(self) -> Option<FieldExpr<'a>> {
        child(self.0, FieldExpr::cast)
    }

    /// The arguments after the operation's name; `None` when there are none.
    pub fn arg_list(self) -> Option<ArgList<'a>> {
        child(self.0, ArgList::cast)
    }
}

/// An expression node of any kind.
#[derive(Clone, Copy, Debug)]
pub enum Expr<'a> {
    Literal(Literal<'a>),
    NameRef(NameRef<'a>),
    Call(CallExpr<'a>),
    Field(FieldExpr<'a>),
    Item(ItemExpr<'a>),
    List(ListLit<'a>),
    Interp(InterpString<'a>),
    New(NewExpr<'a>),
    Nothing(NothingExpr<'a>),
    Paren(ParenExpr<'a>),
    Prefix(PrefixExpr<'a>),
    Bin(BinExpr<'a>),
}

impl<'a> Expr<'a> {
    pub fn cast(node: Node<'a>) -> Option<Expr<'a>> {
        Some(match node.kind() {
            SyntaxKind::Literal => Expr::Literal(Literal(node)),
            SyntaxKind::NameRef => Expr::NameRef(NameRef(node)),
            SyntaxKind::CallExpr => Expr::Call(CallExpr(node)),
            SyntaxKind::FieldExpr => Expr::Field(FieldExpr(node)),
            SyntaxKind::ItemExpr => Expr::Item(ItemExpr(node)),
            SyntaxKind::ListLit => Expr::List(ListLit(node)),
            SyntaxKind::InterpString => Expr::Interp(InterpString(node)),
            SyntaxKind::NewExpr => Expr::New(NewExpr(node)),
            SyntaxKind::NothingExpr => Expr::Nothing(NothingExpr(node)),
            SyntaxKind::ParenExpr => Expr::Paren(ParenExpr(node)),
            SyntaxKind::PrefixExpr => Expr::Prefix(PrefixExpr(node)),
            SyntaxKind::BinExpr => Expr::Bin(BinExpr(node)),
            _ => return None,
        })
    }

    pub fn node(self) -> Node<'a> {
        match self {
            Expr::Literal(x) => x.0,
            Expr::NameRef(x) => x.0,
            Expr::Call(x) => x.0,
            Expr::Field(x) => x.0,
            Expr::Item(x) => x.0,
            Expr::List(x) => x.0,
            Expr::Interp(x) => x.0,
            Expr::New(x) => x.0,
            Expr::Nothing(x) => x.0,
            Expr::Paren(x) => x.0,
            Expr::Prefix(x) => x.0,
            Expr::Bin(x) => x.0,
        }
    }
}

impl<'a> NewExpr<'a> {
    /// The word `NEW` (or `_NEW`).
    pub fn word(self) -> Option<Tok> {
        words(self.0).next()
    }

    /// The type's name, after `NEW`.
    pub fn type_name(self) -> Option<Tok> {
        words(self.0).nth(1)
    }

    /// The fields given, in order.
    pub fn args(self) -> impl Iterator<Item = NamedArg<'a>> + 'a {
        self.0.child_nodes().filter_map(NamedArg::cast)
    }
}

impl<'a> NamedArg<'a> {
    /// The field's name.
    pub fn name(self) -> Option<Tok> {
        words(self.0).next()
    }

    /// The value after `=`.
    pub fn value(self) -> Option<Expr<'a>> {
        child(self.0, Expr::cast)
    }
}

impl NothingExpr<'_> {
    /// The word `NOTHING` (or `_NOTHING`).
    pub fn word(self) -> Option<Tok> {
        words(self.0).next()
    }
}

impl Literal<'_> {
    /// The `Number` or `StringLit` token.
    pub fn token(self) -> Option<Tok> {
        self.0
            .child_tokens()
            .find(|t| matches!(t.kind, Number | SyntaxKind::StringLit))
    }
}

impl NameRef<'_> {
    /// The name, with its suffix; the name of a call statement written with blanks around its dots (`a . b 3`) as
    /// one token over it.
    pub fn name(self) -> Option<Tok> {
        spaced_name(self.0).or_else(|| self.0.child_tokens().find(|t| t.kind == Ident))
    }
}

impl<'a> CallExpr<'a> {
    /// The called name, with its suffix.
    pub fn name(self) -> Option<Tok> {
        child(self.0, NameRef::cast).and_then(|n| n.name())
    }

    pub fn arg_list(self) -> Option<ArgList<'a>> {
        child(self.0, ArgList::cast)
    }
}

impl<'a> ArgList<'a> {
    /// Whether the list has parentheses of its own (`f(a, b)`, `CALL s(a)`), which a statement's arguments
    /// written after its name do not have (`s (a), b`: the parentheses are the first argument's).
    pub fn has_parens(self) -> bool {
        let first = self
            .0
            .children()
            .find(|e| e.as_token().is_none_or(|t| !t.kind.is_trivia()));
        first
            .and_then(|e| e.as_token())
            .is_some_and(|t| t.kind == SyntaxKind::LParen)
    }

    /// One entry per argument position, `None` where the argument is left out (`f(a, , b)` gives three, the
    /// second `None`); `()` gives none. An argument marked `BYREF` is its expression ([`Self::byref_args`]).
    pub fn args(self) -> Vec<Option<Expr<'a>>> {
        let mut out = Vec::new();
        let mut cur = None;
        let mut any = false;
        for e in self.0.children() {
            match e {
                Element::Node(n) => {
                    if let Some(x) = Expr::cast(n).or_else(|| ByRefArg::cast(n).and_then(ByRefArg::expr)) {
                        cur = Some(x);
                        any = true;
                    }
                }
                Element::Token(t) if t.kind == Comma => {
                    out.push(cur.take());
                    any = true;
                }
                Element::Token(_) => {}
            }
        }
        if any {
            out.push(cur);
        }
        out
    }

    /// The first type name given as an argument (`_UNSIGNED _INTEGER64` in `VAL(s, _UNSIGNED _INTEGER64)`); its
    /// position reads as a left-out argument in [`Self::args`].
    pub fn type_arg(self) -> Option<Node<'a>> {
        self.0.child_nodes().find(|n| n.kind() == SyntaxKind::TypeArg)
    }

    /// The arguments marked `BYREF` (extension `PARAMS`).
    pub fn byref_args(self) -> impl Iterator<Item = ByRefArg<'a>> + 'a {
        self.0.child_nodes().filter_map(ByRefArg::cast)
    }
}

impl<'a> ByRefArg<'a> {
    /// The word `BYREF`.
    pub fn keyword(self) -> Option<Tok> {
        self.0.child_tokens().find(|t| t.kind == Ident)
    }

    /// The argument's expression.
    pub fn expr(self) -> Option<Expr<'a>> {
        child(self.0, Expr::cast)
    }
}

impl<'a> FieldExpr<'a> {
    /// The expression whose member is taken (`a(1)` in `a(1).b`).
    pub fn base(self) -> Option<Expr<'a>> {
        child(self.0, Expr::cast)
    }

    /// The member name, with its suffix.
    pub fn member(self) -> Option<Tok> {
        self.0.child_tokens().find(|t| t.kind == Ident)
    }

    /// The `.` token.
    pub fn dot(self) -> Option<Tok> {
        self.0.child_tokens().find(|t| t.kind == Dot)
    }

    /// The index of an array member (`(2)` in `a(1).b(2)`).
    pub fn arg_list(self) -> Option<ArgList<'a>> {
        child(self.0, ArgList::cast)
    }
}

impl<'a> ItemExpr<'a> {
    /// The expression whose item is taken (`grid[0]` in `grid[0][1]`).
    pub fn base(self) -> Option<Expr<'a>> {
        child(self.0, Expr::cast)
    }

    /// The index or key between the brackets.
    pub fn key(self) -> Option<Expr<'a>> {
        self.0.child_nodes().filter_map(Expr::cast).nth(1)
    }

    /// The `[` token.
    pub fn open(self) -> Option<Tok> {
        self.0.child_tokens().find(|t| t.kind == LBracket)
    }
}

/// One piece of an interpolated string, in order: a run of its text or the braces of an expression.
#[derive(Clone, Copy, Debug)]
pub enum InterpPart<'a> {
    /// An `InterpText` token, as written: `{{`, `}}` and `""` not yet made single ([`interp_text_value`]).
    Text(Tok),
    /// `{ expr }`.
    Hole(InterpHole<'a>),
}

impl<'a> InterpString<'a> {
    /// The text pieces and the braces, in order (design 7 of `string-interpolation`).
    pub fn parts(self) -> impl Iterator<Item = InterpPart<'a>> {
        self.0.children().filter_map(|e| match e {
            Element::Token(t) if t.kind == InterpText => Some(InterpPart::Text(t)),
            Element::Node(n) => InterpHole::cast(n).map(InterpPart::Hole),
            Element::Token(_) => None,
        })
    }
}

impl<'a> InterpHole<'a> {
    /// The expression between the braces.
    pub fn expr(self) -> Option<Expr<'a>> {
        child(self.0, Expr::cast)
    }

    /// The `{`.
    pub fn open(self) -> Option<Tok> {
        self.0.child_tokens().find(|t| t.kind == LBrace)
    }
}

/// The text an `InterpText` token stands for: its bytes with `{{`, `}}` and `""` made single.
pub fn interp_text_value(raw: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(raw.len());
    let mut i = 0;
    while i < raw.len() {
        out.push(raw[i]);
        let doubled = matches!(raw[i], b'{' | b'}' | b'"') && raw.get(i + 1) == Some(&raw[i]);
        i += if doubled { 2 } else { 1 };
    }
    out
}

impl<'a> ListLit<'a> {
    /// The values between the brackets, in order.
    pub fn items(self) -> impl Iterator<Item = Expr<'a>> {
        self.0.child_nodes().filter_map(Expr::cast)
    }

    /// The `[` token.
    pub fn open(self) -> Option<Tok> {
        self.0.child_tokens().find(|t| t.kind == LBracket)
    }
}

impl<'a> ParenExpr<'a> {
    pub fn inner(self) -> Option<Expr<'a>> {
        child(self.0, Expr::cast)
    }
}

impl<'a> PrefixExpr<'a> {
    /// The operator token (`-`, `NOT`, `_NEGATE`).
    pub fn op(self) -> Option<Tok> {
        self.0.child_tokens().next()
    }

    pub fn operand(self) -> Option<Expr<'a>> {
        child(self.0, Expr::cast)
    }
}

impl<'a> BinExpr<'a> {
    pub fn lhs(self) -> Option<Expr<'a>> {
        child(self.0, Expr::cast)
    }

    /// The operator token, between the operands.
    pub fn op(self) -> Option<Tok> {
        self.0.child_tokens().next()
    }

    pub fn rhs(self) -> Option<Expr<'a>> {
        // The right operand is the expression that starts after the operator.
        let op_end = self.op()?.span.end;
        expr_after(self.0, op_end)
    }
}

/// The one sign that the run of `+` and `-` tokens at the operator of a prefix or binary expression of a `CONST`
/// amounts to: true for `-` (an odd number of `-`), false for `+`; `None` when the operator is no sign. Only a
/// `CONST` has such runs (the parser's `sign_run`).
pub fn signs_negative(node: Node<'_>) -> Option<bool> {
    let mut signs = node
        .child_tokens()
        .take_while(|t| matches!(t.kind, SyntaxKind::Plus | SyntaxKind::Minus))
        .peekable();
    signs.peek()?;
    Some(signs.filter(|t| t.kind == SyntaxKind::Minus).count() % 2 == 1)
}

/// The first child expression that starts at or after `offset`.
fn expr_after(node: Node<'_>, offset: u32) -> Option<Expr<'_>> {
    node.child_nodes().filter(|n| n.offset >= offset).find_map(Expr::cast)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tree::TreeId;
    use qb64rust_base::FileId;

    fn target_name(assign: AssignStmt) -> Option<Tok> {
        match assign.target() {
            Some(Expr::NameRef(n)) => n.name(),
            _ => None,
        }
    }

    fn first_stmt<'a>(green: &'a crate::tree::GreenNode) -> Node<'a> {
        let root = SourceFile::cast(Node::root(green, TreeId(0), FileId(0))).unwrap();
        root.statements().next().unwrap()
    }

    #[test]
    fn binary_operands_and_operator() {
        let p = crate::parser::parse_tree(TreeId(0), FileId(0), b"x = a + -b\n");
        let assign = AssignStmt::cast(first_stmt(&p.green)).unwrap();
        assert_eq!(target_name(assign).map(|t| t.span.start), Some(0));
        let Some(Expr::Bin(bin)) = assign.value() else {
            panic!("not a BinExpr")
        };
        assert!(matches!(bin.lhs(), Some(Expr::NameRef(_))));
        assert_eq!(bin.op().map(|t| t.kind), Some(Plus));
        assert!(matches!(bin.rhs(), Some(Expr::Prefix(_))));
    }

    #[test]
    fn assignment_of_a_name() {
        let p = crate::parser::parse_tree(TreeId(0), FileId(0), b"LET d# = s!\n");
        let assign = AssignStmt::cast(first_stmt(&p.green)).unwrap();
        assert_eq!(target_name(assign).map(|t| t.span.start), Some(4));
        let Some(Expr::NameRef(value)) = assign.value() else {
            panic!("not a NameRef")
        };
        assert_eq!(value.name().map(|t| t.span.start), Some(9));
    }

    #[test]
    fn missing_children_give_none() {
        // `x = ` has no value; `a +` has no right operand.
        let p = crate::parser::parse_tree(TreeId(0), FileId(0), b"x =\n");
        let assign = AssignStmt::cast(first_stmt(&p.green)).unwrap();
        assert!(assign.target().is_some());
        assert!(assign.value().is_none());

        let p = crate::parser::parse_tree(TreeId(0), FileId(0), b"x = a +\n");
        let assign = AssignStmt::cast(first_stmt(&p.green)).unwrap();
        let Some(Expr::Bin(bin)) = assign.value() else {
            panic!("not a BinExpr")
        };
        assert!(bin.lhs().is_some());
        assert!(bin.rhs().is_none());
    }

    #[test]
    fn dim_items_and_type_words() {
        let p = crate::parser::parse_tree(TreeId(0), FileId(0), b"DIM a AS LONG, b%\n");
        let dim = DimStmt::cast(first_stmt(&p.green)).unwrap();
        let items: Vec<_> = dim.items().collect();
        assert_eq!(items.len(), 2);
        let words: Vec<u32> = items[0]
            .as_clause()
            .unwrap()
            .type_words()
            .map(|t| t.span.start)
            .collect();
        assert_eq!(words, vec![9]);
        assert!(items[1].as_clause().is_none());
        assert_eq!(items[1].name().map(|t| t.span.start), Some(15));
    }

    fn procs(green: &crate::tree::GreenNode) -> Vec<ProcDef<'_>> {
        let root = SourceFile::cast(Node::root(green, TreeId(0), FileId(0))).unwrap();
        root.statements().filter_map(ProcDef::cast).collect()
    }

    #[test]
    fn procedure_parts() {
        let src = b"FUNCTION f& (a AS LONG, b$)\nf& = a\nEND FUNCTION\n";
        let p = crate::parser::parse_tree(TreeId(0), FileId(0), src);
        let [f] = procs(&p.green)[..] else {
            panic!("one ProcDef")
        };
        let h = f.header().unwrap();
        assert_eq!(h.keyword().map(|t| t.span.start), Some(0));
        assert_eq!(h.name().map(|t| (t.span.start, t.span.end)), Some((9, 11)));
        let params: Vec<_> = h.params().collect();
        assert_eq!(params.len(), 2);
        assert!(params[0].as_clause().is_some());
        assert_eq!(params[1].name().map(|t| t.span.start), Some(24));
        assert!(params[1].as_clause().is_none());
        assert_eq!(f.body().count(), 1);
        assert!(AssignStmt::cast(f.body().next().unwrap()).is_some());
        assert_eq!(f.end().and_then(|e| e.keyword()).map(|t| t.span.start), Some(39));
    }

    #[test]
    fn missing_end_gives_none() {
        let p = crate::parser::parse_tree(TreeId(0), FileId(0), b"SUB a\nPRINT 1\n");
        let [a] = procs(&p.green)[..] else {
            panic!("one ProcDef")
        };
        assert!(a.end().is_none());
        assert_eq!(a.body().count(), 1);
    }

    #[test]
    fn nested_header_ends_the_outer_block() {
        let p = crate::parser::parse_tree(TreeId(0), FileId(0), b"SUB a\nPRINT 1\nSUB b\nEND SUB\n");
        let [a, b] = procs(&p.green)[..] else {
            panic!("two ProcDefs")
        };
        assert!(a.end().is_none());
        assert!(b.end().is_some());
    }

    #[test]
    fn wrong_end_kind_still_closes() {
        let p = crate::parser::parse_tree(TreeId(0), FileId(0), b"SUB a\nEND FUNCTION\n");
        let [a] = procs(&p.green)[..] else {
            panic!("one ProcDef")
        };
        assert_eq!(a.end().and_then(|e| e.keyword()).map(|t| t.span.start), Some(10));
    }

    #[test]
    fn header_without_a_name() {
        let p = crate::parser::parse_tree(TreeId(0), FileId(0), b"SUB\nEND SUB\n");
        let [a] = procs(&p.green)[..] else {
            panic!("one ProcDef")
        };
        let h = a.header().unwrap();
        assert!(h.keyword().is_some());
        assert!(h.name().is_none());
        assert_eq!(h.params().count(), 0);
    }

    #[test]
    fn call_statement_parts() {
        let p = crate::parser::parse_tree(TreeId(0), FileId(0), b"CALL s(n)\n");
        let c = CallStmt::cast(first_stmt(&p.green)).unwrap();
        assert!(c.call_keyword().is_some());
        assert_eq!(c.name().map(|t| t.span.start), Some(5));
        assert!(matches!(
            c.arg_list().unwrap().args().first(),
            Some(Some(Expr::NameRef(_)))
        ));
        assert!(c.unparsed_args().is_none());

        // Without CALL the parentheses make a ParenExpr argument (by value).
        let p = crate::parser::parse_tree(TreeId(0), FileId(0), b"s (n)\n");
        let c = CallStmt::cast(first_stmt(&p.green)).unwrap();
        assert!(c.call_keyword().is_none());
        assert!(matches!(
            c.arg_list().unwrap().args().first(),
            Some(Some(Expr::Paren(_)))
        ));

        let p = crate::parser::parse_tree(TreeId(0), FileId(0), b"t\n");
        let c = CallStmt::cast(first_stmt(&p.green)).unwrap();
        assert!(c.arg_list().is_none());
        assert!(c.unparsed_args().is_none());

        // A name without a template (a SUB, or a built-in statement without one): arguments it cannot read are
        // kept without a diagnostic (`LOCATE , 5` has a template since task 7.5 and parses as a `BuiltinStmt`).
        let p = crate::parser::parse_tree(TreeId(0), FileId(0), b"s , 5\n");
        assert!(p.diagnostics.list().is_empty());
        let c = CallStmt::cast(first_stmt(&p.green)).unwrap();
        assert!(c.unparsed_args().is_some());
        let p = crate::parser::parse_tree(TreeId(0), FileId(0), b"LOCATE , 5\n");
        assert!(p.diagnostics.list().is_empty());
        assert!(BuiltinStmt::cast(first_stmt(&p.green)).is_some());
    }

    #[test]
    fn declare_exit_shared() {
        let p = crate::parser::parse_tree(
            TreeId(0),
            FileId(0),
            b"DECLARE SUB s (a)\nDIM SHARED g\nDIM h\nEXIT SUB\n",
        );
        let root = SourceFile::cast(Node::root(&p.green, TreeId(0), FileId(0))).unwrap();
        let s: Vec<_> = root.statements().collect();
        let d = DeclareStmt::cast(s[0]).unwrap();
        // The old compiler skips what follows the name, so the parser does not read it as parameters.
        assert_eq!(d.header().unwrap().params().count(), 0);
        assert_eq!(d.header().unwrap().name().map(|t| t.span), Some(t(12, 13)));
        assert!(DimStmt::cast(s[1]).unwrap().shared().is_some());
        assert!(DimStmt::cast(s[2]).unwrap().shared().is_none());
        // `EXIT` starts at 37, `SUB` at 42.
        assert_eq!(ExitStmt::cast(s[3]).unwrap().keyword().map(|t| t.span.start), Some(42));
    }

    #[test]
    fn labels_and_error_statements() {
        let src = b"h: ON ERROR GOTO h\nON ERROR GOTO 0\nRESUME\nRESUME NEXT\nERROR 5\nON ERROR GOTO\n";
        let p = crate::parser::parse_tree(TreeId(0), FileId(0), src);
        let root = SourceFile::cast(Node::root(&p.green, TreeId(0), FileId(0))).unwrap();
        let s: Vec<_> = root.statements().collect();
        assert_eq!(LabelDef::cast(s[0]).unwrap().name().map(|t| t.span), Some(t(0, 1)));
        let on = OnErrorStmt::cast(s[1]).unwrap();
        assert_eq!(on.target().map(|t| (t.kind, t.span)), Some((Ident, t(17, 18))));
        let on0 = OnErrorStmt::cast(s[2]).unwrap();
        assert_eq!(on0.target().map(|t| t.kind), Some(Number));
        assert!(ResumeStmt::cast(s[3]).unwrap().target().is_none());
        assert_eq!(
            ResumeStmt::cast(s[4]).unwrap().target().map(|t| t.span),
            Some(t(49, 53))
        );
        assert!(matches!(ErrorStmt::cast(s[5]).unwrap().value(), Some(Expr::Literal(_))));
        // `ON ERROR GOTO` without a target: the node is there, the target is not.
        assert!(OnErrorStmt::cast(s[6]).unwrap().target().is_none());
        assert_eq!(p.diagnostics.list().len(), 1);
    }

    fn t(start: u32, end: u32) -> qb64rust_base::Span {
        qb64rust_base::Span::new(FileId(0), start, end)
    }

    #[test]
    fn member_access_and_omitted_arguments() {
        // `a(1).b.c(2)`: FieldExpr(FieldExpr(CallExpr a(1), b), c, (2)).
        let p = crate::parser::parse_tree(TreeId(0), FileId(0), b"PRINT a(1).b.c(2); x(2) .y; z(3). w\n");
        assert!(p.diagnostics.list().is_empty());
        let print = PrintStmt::cast(first_stmt(&p.green)).unwrap();
        let exprs: Vec<_> = print
            .parts()
            .filter_map(|part| match part {
                PrintPart::Expr(e) => Some(e),
                PrintPart::Semicolon(_) | PrintPart::Comma(_) => None,
            })
            .collect();
        assert_eq!(exprs.len(), 3);
        let Expr::Field(outer) = exprs[0] else {
            panic!("not a FieldExpr")
        };
        assert_eq!(outer.member().map(|t| t.span), Some(t(13, 14)));
        assert_eq!(outer.arg_list().unwrap().args().len(), 1);
        let Some(Expr::Field(inner)) = outer.base() else {
            panic!("not a FieldExpr")
        };
        assert_eq!(inner.member().map(|t| t.span), Some(t(11, 12)));
        assert!(inner.arg_list().is_none());
        assert!(matches!(inner.base(), Some(Expr::Call(_))));
        assert!(matches!(exprs[1], Expr::Field(_)));
        assert!(matches!(exprs[2], Expr::Field(_)));

        // A dotted name without an index stays one name.
        let p = crate::parser::parse_tree(TreeId(0), FileId(0), b"PRINT a.b\n");
        let print = PrintStmt::cast(first_stmt(&p.green)).unwrap();
        assert!(matches!(print.parts().next(), Some(PrintPart::Expr(Expr::NameRef(_)))));

        // Assignment to a member.
        let p = crate::parser::parse_tree(TreeId(0), FileId(0), b"a(1).b(2).c = 5\n");
        assert!(p.diagnostics.list().is_empty());
        let assign = AssignStmt::cast(first_stmt(&p.green)).unwrap();
        assert!(matches!(assign.target(), Some(Expr::Field(_))));
        assert!(matches!(assign.value(), Some(Expr::Literal(_))));

        let p = crate::parser::parse_tree(TreeId(0), FileId(0), b"x = f(a, , b) + g(, ) + h()\n");
        assert!(p.diagnostics.list().is_empty());
        let assign = AssignStmt::cast(first_stmt(&p.green)).unwrap();
        let mut calls = Vec::new();
        let mut e = assign.value();
        while let Some(Expr::Bin(b)) = e {
            let Some(Expr::Call(c)) = b.rhs() else {
                panic!("not a call")
            };
            calls.push(c);
            e = b.lhs();
        }
        let Some(Expr::Call(f)) = e else { panic!("not a call") };
        calls.push(f);
        let shape = |c: CallExpr| -> Vec<bool> { c.arg_list().unwrap().args().iter().map(Option::is_some).collect() };
        assert_eq!(shape(calls[2]), vec![true, false, true]);
        assert_eq!(shape(calls[1]), vec![false, false]);
        assert_eq!(shape(calls[0]), Vec::<bool>::new());
    }

    fn stmts(green: &crate::tree::GreenNode) -> Vec<Node<'_>> {
        SourceFile::cast(Node::root(green, TreeId(0), FileId(0)))
            .unwrap()
            .statements()
            .collect()
    }

    #[test]
    fn if_block_and_single_line_if_parts() {
        let src = b"IF a THEN\nx = 1\nELSEIF b THEN y = 2\nELSE\nEND IF\nIF c THEN p ELSE q: r\n";
        let p = crate::parser::parse_tree(TreeId(0), FileId(0), src);
        assert!(p.diagnostics.list().is_empty());
        let s = stmts(&p.green);
        let b = IfBlock::cast(s[0]).unwrap();
        let first = b.if_branch().unwrap();
        assert!(matches!(first.header().unwrap().condition(), Some(Expr::NameRef(_))));
        assert_eq!(first.body().count(), 1);
        let elseif: Vec<_> = b.else_if_branches().collect();
        assert_eq!(elseif.len(), 1);
        assert_eq!(elseif[0].header().unwrap().keyword().map(|t| t.span.start), Some(16));
        assert_eq!(elseif[0].body().count(), 1);
        assert_eq!(b.else_branch().unwrap().body().count(), 0);
        assert!(b.end().is_some());
        let line = IfStmt::cast(s[1]).unwrap();
        assert_eq!(line.then_branch().unwrap().statements().count(), 1);
        assert_eq!(line.else_branch().unwrap().statements().count(), 2);
    }

    #[test]
    fn loop_parts_and_next_of_two_blocks() {
        let src = b"FOR i = 1 TO 9 STEP 2\nFOR j = 0 TO i\nNEXT j, i\nFOR k = 1 TO 2\nNEXT\nDO\nLOOP UNTIL x\n";
        let p = crate::parser::parse_tree(TreeId(0), FileId(0), src);
        assert!(p.diagnostics.list().is_empty());
        let s = stmts(&p.green);
        let outer = ForBlock::cast(s[0]).unwrap();
        let h = outer.header().unwrap();
        assert_eq!(h.var().and_then(|v| v.name()).map(|t| t.span.start), Some(4));
        assert_eq!(h.start().map(|e| e.node().span().start), Some(8));
        assert_eq!(h.end().map(|e| e.node().span().start), Some(13));
        assert_eq!(h.step().map(|e| e.node().span().start), Some(20));
        // The outer FOR has no NEXT of its own: the inner one's `NEXT j, i` closes it.
        let inner = ForBlock::cast(outer.body().next().unwrap()).unwrap();
        assert!(inner.header().unwrap().step().is_none());
        let next = outer.next().unwrap();
        assert_eq!(next.node().span(), inner.next().unwrap().node().span());
        assert_eq!(next.vars().count(), 2);
        let k = ForBlock::cast(s[1]).unwrap();
        assert_eq!(k.next().unwrap().vars().count(), 0);
        let d = DoBlock::cast(s[2]).unwrap();
        assert!(d.header().unwrap().cond_word().is_none());
        let l = d.end().unwrap();
        assert!(l.cond_word().is_some() && l.condition().is_some());
    }

    #[test]
    fn missing_next_is_none() {
        // The inner `NEXT` names one variable, so it does not close the outer block.
        let p = crate::parser::parse_tree(TreeId(0), FileId(0), b"FOR i = 1 TO 2\nFOR j = 1 TO 2\nNEXT j\n");
        let outer = ForBlock::cast(stmts(&p.green)[0]).unwrap();
        assert!(outer.next().is_none());
    }

    #[test]
    fn select_type_library_parts() {
        let src = b"SELECT CASE x\nCASE IS > 1, 2 TO 3\nCASE ELSE\nEND SELECT\nTYPE t\nAS LONG a, b(1 TO 2, 5)\nEND TYPE\nDECLARE LIBRARY\nSUB s ALIAS \"c\" (BYVAL v AS LONG, w)\nEND DECLARE\n";
        let p = crate::parser::parse_tree(TreeId(0), FileId(0), src);
        assert!(p.diagnostics.list().is_empty());
        let s = stmts(&p.green);
        let sel = SelectBlock::cast(s[0]).unwrap();
        assert!(sel.header().unwrap().selector().is_some());
        let cases: Vec<_> = sel.cases().collect();
        let items: Vec<_> = cases[0].header().unwrap().items().collect();
        assert_eq!(items[0].is_op().map(|t| t.kind), Some(Gt));
        assert!(items[0].upper().is_none());
        assert!(items[1].is_op().is_none() && items[1].upper().is_some());
        assert!(cases[1].header().unwrap().else_word().is_some());
        let ty = TypeBlock::cast(s[1]).unwrap();
        let field = ty.fields().next().unwrap();
        let names: Vec<_> = field.names().collect();
        assert_eq!(names.len(), 2);
        let ranges = names[1].bounds().unwrap().ranges();
        assert_eq!(ranges.len(), 2);
        assert!(ranges[0].0.is_some() && ranges[0].1.is_some());
        assert!(ranges[1].0.is_none() && ranges[1].1.is_some());
        let lib = DeclareLibraryBlock::cast(s[2]).unwrap();
        let h = lib.procs().next().unwrap();
        assert_eq!(h.alias().map(|t| t.kind), Some(SyntaxKind::StringLit));
        let params: Vec<_> = h.params().collect();
        assert!(params[0].byval().is_some());
        assert_eq!(params[0].name().map(|t| t.span.start), Some(134));
        assert!(params[1].byval().is_none() && params[1].name().is_some());
    }

    #[test]
    fn cast_checks_the_kind() {
        let p = crate::parser::parse_tree(TreeId(0), FileId(0), b"PRINT 1; 2\n");
        let stmt = first_stmt(&p.green);
        assert!(DimStmt::cast(stmt).is_none());
        let print = PrintStmt::cast(stmt).unwrap();
        let kinds: Vec<&str> = print
            .parts()
            .map(|part| match part {
                PrintPart::Expr(_) => "expr",
                PrintPart::Semicolon(_) => ";",
                PrintPart::Comma(_) => ",",
            })
            .collect();
        assert_eq!(kinds, vec!["expr", ";", "expr"]);
    }

    /// How many expressions and commas the parts hold.
    fn counts<'a>(parts: impl Iterator<Item = PrintPart<'a>>) -> (usize, usize) {
        parts.fold((0, 0), |(e, c), p| match p {
            PrintPart::Expr(_) => (e + 1, c),
            PrintPart::Comma(_) | PrintPart::Semicolon(_) => (e, c + 1),
        })
    }

    #[test]
    fn io_statement_parts() {
        let parse = |src: &'static [u8]| crate::parser::parse_tree(TreeId(0), FileId(0), src);
        let p = parse(b"WRITE #1, a, \"b\", 2.5\n");
        assert!(p.diagnostics.list().is_empty());
        let w = WriteStmt::cast(first_stmt(&p.green)).unwrap();
        assert!(w.file().and_then(|f| f.number()).is_some());
        assert_eq!(counts(w.parts()), (3, 2));
        // A trailing comma (accepted by the old compiler, `verification\v22_x59`) and no items.
        let p = parse(b"WRITE 1,\n");
        assert!(p.diagnostics.list().is_empty(), "{:?}", p.diagnostics.list());
        let w = WriteStmt::cast(first_stmt(&p.green)).unwrap();
        assert!(w.file().is_none());
        assert_eq!(counts(w.parts()), (1, 1));
        let p = parse(b"WRITE\n");
        assert_eq!(counts(WriteStmt::cast(first_stmt(&p.green)).unwrap().parts()), (0, 0));

        let p = parse(b"INPUT #n, a, b$\n");
        let i = InputStmt::cast(first_stmt(&p.green)).unwrap();
        assert!(i.file().is_some() && i.prompt().text.is_none());
        assert_eq!(counts(i.parts()), (2, 1));
        let p = parse(b"INPUT ; \"name\", a$, b\n");
        let i = InputStmt::cast(first_stmt(&p.green)).unwrap();
        let prompt = i.prompt();
        assert!(i.file().is_none() && prompt.stay.is_some());
        assert_eq!(prompt.text.map(|t| t.span.start), Some(8));
        assert_eq!(prompt.separator.map(|t| t.kind), Some(Comma));
        assert_eq!(counts(i.parts()), (2, 1));
        let p = parse(b"INPUT \"n\"; a\n");
        let i = InputStmt::cast(first_stmt(&p.green)).unwrap();
        assert!(i.prompt().stay.is_none());
        assert_eq!(i.prompt().separator.map(|t| t.kind), Some(Semicolon));
        let p = parse(b"INPUT a\n");
        let i = InputStmt::cast(first_stmt(&p.green)).unwrap();
        assert!(i.prompt().text.is_none() && i.prompt().stay.is_none() && i.prompt().separator.is_none());

        let p = parse(b"LINE INPUT #1, s$\nLINE INPUT \"p\"; s$\n");
        let root = SourceFile::cast(Node::root(&p.green, TreeId(0), FileId(0))).unwrap();
        let lines: Vec<_> = root.statements().filter_map(LineInputStmt::cast).collect();
        assert!(lines[0].file().is_some() && lines[0].prompt().text.is_none());
        assert_eq!(counts(lines[0].parts()), (1, 0));
        assert!(lines[1].file().is_none() && lines[1].prompt().text.is_some());
        assert_eq!(counts(lines[1].parts()), (1, 0));

        let p = parse(b"CLOSE #1, n, #3\n");
        assert_eq!(CloseStmt::cast(first_stmt(&p.green)).unwrap().numbers().count(), 3);
        let p = parse(b"CLOSE\n");
        assert_eq!(CloseStmt::cast(first_stmt(&p.green)).unwrap().numbers().count(), 0);
        let p = parse(b"SWAP a(1), b.c\n");
        assert_eq!(SwapStmt::cast(first_stmt(&p.green)).unwrap().operands().count(), 2);
    }

    /// The name and parts of the built-in statement `src` is: words in upper case, punctuation as written, `?` for
    /// an argument.
    fn form(src: &[u8]) -> (String, Vec<String>, usize, usize) {
        let p = crate::parser::parse_tree(TreeId(0), FileId(0), src);
        assert!(p.diagnostics.list().is_empty(), "{:?}", p.diagnostics.list());
        let stmt = BuiltinStmt::cast(first_stmt(&p.green)).expect("a BuiltinStmt");
        let text = |t: Tok| {
            let bytes = &src[t.span.start as usize..t.span.end as usize];
            bytes
                .iter()
                .map(|b| char::from(b.to_ascii_uppercase()))
                .collect::<String>()
        };
        let parts = stmt
            .parts()
            .map(|part| match part {
                FormPart::Word(w) => text(w.token().unwrap()),
                FormPart::Punct(t) => text(t),
                FormPart::Arg(a) => {
                    assert!(a.expr().is_some());
                    "?".to_string()
                }
            })
            .collect();
        (
            text(stmt.name().unwrap()),
            parts,
            stmt.args().count(),
            stmt.words().count(),
        )
    }

    #[test]
    fn builtin_statement_parts() {
        let (name, parts, args, words) = form(b"OPEN f$ FOR OUTPUT AS #1\n");
        assert_eq!(name, "OPEN");
        assert_eq!(parts, ["?", "FOR", "OUTPUT", "AS", "#", "?"]);
        assert_eq!((args, words), (2, 3));

        let (name, parts, ..) = form(b"shell _hide c$\n");
        assert_eq!(name, "SHELL");
        assert_eq!(parts, ["_HIDE", "?"]);

        let (name, parts, ..) = form(b"NAME a$ AS b$\n");
        assert_eq!(name, "NAME");
        assert_eq!(parts, ["?", "AS", "?"]);

        // An optional argument left out: `SHELL` alone, `RANDOMIZE` without a seed, `LINE` without a colour.
        let (name, parts, args, _) = form(b"SHELL\n");
        assert_eq!((name.as_str(), parts.len(), args), ("SHELL", 0, 0));
        let (_, parts, ..) = form(b"LINE -(1, 2), , B\n");
        assert_eq!(parts, ["-", "(", "?", ",", "?", ")", ",", ",", "B"]);
        let (name, parts, ..) = form(b"TIME$ = t$\n");
        assert_eq!(name, "TIME$");
        assert_eq!(parts, ["=", "?"]);
    }
}
