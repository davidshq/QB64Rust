//! Token and node kinds of the lossless tree.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SyntaxKind {
    // ---- tokens: trivia ----
    /// Spaces and tabs.
    Whitespace,
    /// `_` at the end of a line (optionally followed by spaces) and the line end after it.
    LineContinuation,
    /// `'` or `REM` and the rest of the line, without the line end.
    Comment,
    /// The bytes 0xEF 0xBB 0xBF at the start of a file (OpenSpec change `utf8-source`, design D6). Only a UTF-8
    /// file may hold them; the parser reports them in any other (`crate::encoding`).
    ByteOrderMark,
    /// The whole of a file saved in an old BASIC editor's binary form (`crate::binary`): its only token. The parser
    /// reports the file and reads no statement from it.
    BinaryFile,

    // ---- tokens ----
    /// A comment whose text after `'` or `REM` starts with `$` (`'$INCLUDE:'x.bi'`), without the line end. Not
    /// trivia: it ends the statement before it and is a statement of its own (`MetaCommentStmt`; `crate::meta`).
    MetaComment,
    /// CR LF, LF or a lone CR.
    Newline,
    /// `$` at the start of a statement and the rest of the line (`$CONSOLE:ONLY`).
    Metacommand,
    /// A name with its type suffix, if any. Keywords and word operators (`PRINT`, `MOD`) are identifiers too; the
    /// parser recognises them by text.
    Ident,
    /// A numeric literal in any form (`12`, `1.5E-3`, `5&&`, `&HFF`); typed later by `sema`.
    Number,
    /// `"…"`, closed by the next `"` or, unterminated, by the end of the line.
    StringLit,
    Plus,
    Minus,
    Star,
    Slash,
    Backslash,
    Caret,
    Eq,
    Lt,
    Gt,
    /// `<=` or `=<`
    Le,
    /// `>=` or `=>`
    Ge,
    /// `<>` or `><`
    Ne,
    LParen,
    RParen,
    /// `[` and `]`: an item of a list or a map (`names[0]`), in every file; the parser refuses them where
    /// `COLLECTIONS` is off (design D5 of `lists-and-maps`).
    LBracket,
    RBracket,
    Comma,
    Semicolon,
    Colon,
    /// `?`, short for `PRINT`.
    Question,
    Hash,
    /// `.` of member access (`a(1).b`): after `)`, `]` or a member name, followed (blanks allowed) by a name. Elsewhere
    /// a dot is part of a name (`a.b`) or a number.
    Dot,
    /// The items of a `DATA` statement, raw: everything after `DATA` and its blanks up to the line end or a `:`
    /// outside quotes (measured M2: `'` and `REM` are data there). The parser splits it into items.
    DataText,
    /// `$"`: the start of an interpolated string (spec `language/string-interpolation`, design 5 of
    /// `string-interpolation`). Made in every file; the parser refuses it where `INTERPOLATION` is off.
    InterpStart,
    /// A run of an interpolated string's text, with any `{{`, `}}` and `""` in it.
    InterpText,
    /// `{` that opens an expression in an interpolated string.
    LBrace,
    /// `}` that closes an expression in an interpolated string, or a lone `}` in its text (an error).
    RBrace,
    /// The `"` that closes an interpolated string. A string cut by the end of the line has none.
    InterpEnd,
    /// A byte that starts no token (e.g. `@`, or 0x80–0xFF outside strings and comments).
    Unknown,

    // ---- nodes ----
    SourceFile,
    /// Tokens of a statement the parser could not handle, kept for the round trip.
    Error,
    /// A metacommand line: `$CONSOLE:ONLY`, and the preprocessor's `$IF`, `$ELSEIF`, `$ELSE`, `$END IF`, `$LET`
    /// and `$ERROR` (evaluated by the parser, `crate::pp`).
    MetaStmt,
    /// The lines of a `$IF` branch that is not taken, lexed but not parsed (nested `$IF`s inside are counted to
    /// find its end); a sibling of the statements around it.
    InactiveCode,
    /// A `MetaComment` token as a statement.
    MetaCommentStmt,
    PrintStmt,
    /// `LPRINT [USING format;] items` (items as in `PrintStmt`).
    LprintStmt,
    /// `#n,` of an I/O statement: the `#`, the number and the `,`.
    FileNumber,
    /// `USING format;` of `PRINT`/`LPRINT`.
    UsingClause,
    /// `WRITE [#n,] item, ...`
    WriteStmt,
    /// `INPUT [;] ["prompt" {;|,}] target, ...` or `INPUT #n, target, ...`
    InputStmt,
    /// `LINE INPUT [;] ["prompt" {;|,}] target` or `LINE INPUT #n, target`
    LineInputStmt,
    /// `CLOSE [[#]n, ...]`
    CloseStmt,
    /// `FIELD [#]n, width AS target, ...`
    FieldStmt,
    /// `LSET target = value` or `RSET target = value`
    LsetStmt,
    /// `SWAP a, b`
    SwapStmt,
    /// `_MEMPUT mem, offset, value [AS type]` or `_MEMFILL mem, offset, bytes, value [AS type]`
    MemStmt,
    /// `_ARRAYCOPY source TO target` (each side a `DimItem`: an array, a slice or a member array)
    ArrayCopyStmt,
    /// A built-in statement read by its template (design D6): the name, then `FormWord` nodes, punctuation tokens
    /// and `FormArg` nodes in the order of the template (`LINE (0, 0)-(9, 9), , BF`).
    BuiltinStmt,
    /// A word of a template (`STEP`, `BF`, `FOR INPUT`'s words one by one, `AS`).
    FormWord,
    /// An argument of a template (`?`): one expression.
    FormArg,
    DimStmt,
    DimItem,
    /// `= value` at the end of a `DimItem`, in a file with the extension `DIMINIT` on (spec
    /// `language/arrays-and-types`, "A DIM item with a value"; design 6 of `declare-with-value`).
    DimValue,
    /// A declared name written with blanks around its dots (`DIM a . b`, `SUB a . b`): `Ident (Dot Ident)+`, which
    /// the old compiler reads as the name `a.b` (design D7 of `m4-names-implicit-arrays`).
    SpacedName,
    /// `AS <type words>`; in a `TypeField` also `* <size>` (`AS STRING * 8`). With `COLLECTIONS` on, `AS` and a
    /// `CollType`.
    AsClause,
    /// `LIST OF part` or `MAP OF part TO part`, in a file with the extension `COLLECTIONS` on (spec
    /// `language/collections`, design D2 of `lists-and-maps`): a `CollPart` for the item, and for a map one for
    /// the key before it.
    CollType,
    /// A key's or an item's type in a `CollType`: a nested `CollType`, or type words and `* size`.
    CollPart,
    AssignStmt,
    /// `target, target, ... = expression`, in a file with `RETURNVALUE` on (design 6 of `return-value`): the
    /// targets, each a `NameRef`, `CallExpr`, `FieldExpr` or `ItemExpr`, then `=` and the value.
    MultiAssignStmt,
    /// `target.Operation [args]` where the target holds an index or an item (`grid[0].Add 5`, `rows(1).Add 5`),
    /// in a file with `COLLECTIONS` on (design D6 of `lists-and-maps`): the target, a `FieldExpr`, and an
    /// `ArgList` of the arguments when there are any.
    OpStmt,
    EndStmt,
    /// `SYSTEM [code]` (`EndStmt` likewise: `END [code]`).
    SystemStmt,
    /// `SUB`/`FUNCTION` block: a `ProcHeader`, the body statements and, unless missing, a `ProcEnd`.
    ProcDef,
    /// `SUB name [(params)]` or `FUNCTION name[suffix] [(params)]`; also inside a `DeclareStmt`.
    ProcHeader,
    /// `(param, ...)` of a procedure header.
    ParamList,
    /// `name[suffix] [AS type]`
    Param,
    /// `RETURNS type` or `RETURNS (name AS type, ...)` after a FUNCTION's parameters, in a file with `COLLECTIONS`
    /// or `RETURNVALUE` on (design 6 of `return-value`): for one result an `AsClause` whose first word is
    /// `RETURNS`; for several, `RETURNS`, `(`, a `Param` per result and `)`.
    ResultList,
    /// `END SUB` / `END FUNCTION` closing a `ProcDef`.
    ProcEnd,
    /// `CALL name[(args)]` or `name [args]`. Without `CALL`, arguments the parser cannot read are kept in an
    /// `Error` node without a diagnostic; `sema` reports them, because only it knows built-in statement names.
    CallStmt,
    /// `ON expr GOTO|GOSUB target, ...`
    OnJumpStmt,
    /// `ON TIMER|KEY|STRIG|PEN|COM|UEVENT[(args)] GOSUB label` or `… name [argument]` (a SUB).
    OnEventStmt,
    /// `KEY ON`, `KEY OFF`, `KEY LIST` or `KEY n, text$`: the forms of `KEY` outside its template.
    KeyStmt,
    /// `STOP [code]`
    StopStmt,
    /// `RUN [line number|label|file name]`
    RunStmt,
    /// `PALETTE USING array[(index)]`: the expression after `USING`, if any.
    PaletteUsingStmt,
    /// `EXIT SUB|FUNCTION|FOR|DO|WHILE|SELECT|CASE|DEF`
    ExitStmt,
    /// `_CONTINUE` alone on its statement: the next pass of the innermost open loop.
    ContinueStmt,
    /// `DECLARE SUB|FUNCTION <header>`
    DeclareStmt,
    /// `SHARED name [AS type], ...` inside a procedure; items are `DimItem`s.
    SharedStmt,
    /// `STATIC name [AS type], ...` inside a procedure; items are `DimItem`s.
    StaticStmt,
    /// `name:` at the start of a statement: a label (the statement after it, if any, is a sibling node).
    LabelDef,
    /// `ON ERROR GOTO label` / `ON ERROR GOTO 0`
    OnErrorStmt,
    /// `RESUME`, `RESUME 0`, `RESUME NEXT`, `RESUME label`
    ResumeStmt,
    /// `ERROR n`
    ErrorStmt,
    /// A `Number` at the start of a line: a line number (the statement after it, if any, is a sibling node).
    LineNumber,
    /// `GOTO label|number`
    GotoStmt,
    /// `GOSUB label|number`
    GosubStmt,
    /// `RETURN [label|number]`
    ReturnStmt,
    /// `RETURN [value, ...]` in a SUB or FUNCTION of a file with `RETURNVALUE` on (design 6 of `return-value`):
    /// the values, expressions separated by commas.
    ProcReturnStmt,
    /// `DATA` and a `DataText` token (none for `DATA` alone).
    DataStmt,
    /// `READ target, ...`
    ReadStmt,
    /// `RESTORE`, `RESTORE label`, `RESTORE 100`
    RestoreStmt,
    /// `CONST item, ...`
    ConstStmt,
    /// `name[suffix] = expr` of a `CONST`.
    ConstItem,
    /// `OPTION BASE n`, `OPTION _EXPLICIT`, `OPTION _EXPLICITARRAY` (and the spellings without `_`).
    OptionStmt,
    /// `REDIM [_PRESERVE] [SHARED] [AS type] item, ...`; items are `DimItem`s.
    RedimStmt,
    /// `COMMON [SHARED] [/name/] [AS type] item, ...`; items are `DimItem`s.
    CommonStmt,
    /// `ERASE name[()], ...`; each name a `NameRef`.
    EraseStmt,
    /// `DEFINT`/`DEFLNG`/`DEFSNG`/`DEFDBL`/`DEFSTR` `range, ...`, or `_DEFINE range, ... AS type`.
    DefTypeStmt,
    /// `a` or `a-z` in a `DefTypeStmt`.
    LetterRange,

    // ---- blocks (design D4): a header node, the body statements and, unless missing, the closer ----
    /// `END IF`/`ENDIF`, `END SELECT`, `WEND`, `END TYPE`, `END DECLARE`, `END DEF` or `END TRY` closing a block.
    BlockEnd,
    /// A closer or a branch of a block opened in another file (design D8 of `m4-statements-metacommands`), as a
    /// statement: one `NextStmt`, `LoopStmt`, `BlockEnd` or `ProcEnd`, or an `ElseIfBranch`, `ElseBranch`,
    /// `CaseClause`, `CatchPart` or `FinallyPart` that holds only its header (its statements follow as statements).
    CrossCloser,
    /// Multi-line `IF`: an `IfBranch`, any `ElseIfBranch`es, an optional `ElseBranch`, and a `BlockEnd`.
    IfBlock,
    /// `IF cond THEN` or `ELSEIF cond THEN` (in a single-line `IF` also `IF cond` before `GOTO`).
    IfHeader,
    /// An `IfHeader` (`IF`) and the statements up to the next branch or the closer.
    IfBranch,
    /// An `IfHeader` (`ELSEIF`) and its statements; a statement may follow `THEN` on the same line.
    ElseIfBranch,
    /// `ELSE` and its statements; a statement may follow `ELSE` on the same line.
    ElseBranch,
    /// Single-line `IF`: an `IfHeader`, a `LineBranch`, and optionally `ELSE` and a second `LineBranch`. Each
    /// `ELSE` belongs to the innermost `IF` (measured M4).
    IfStmt,
    /// The statements of one branch of a single-line `IF`, separated by `:`; for `IF c GOTO x` the `GotoStmt`.
    LineBranch,
    /// A line number alone after `THEN` or `ELSE` (`IF c THEN 10 ELSE 20`): a jump.
    ImplicitGoto,
    /// `FOR` loop: a `ForHeader`, the body, and a `NextStmt` (none when an inner `NEXT j, i` closed it too).
    ForBlock,
    /// `FOR var = start TO end [STEP step]`
    ForHeader,
    /// `NEXT [var, ...]`; each variable closes one `FOR` block.
    NextStmt,
    /// `DO` loop: a `DoHeader`, the body and a `LoopStmt`.
    DoBlock,
    /// `DO [WHILE|UNTIL cond]`
    DoHeader,
    /// `LOOP [WHILE|UNTIL cond]`
    LoopStmt,
    /// `WHILE` loop: a `WhileHeader`, the body and a `BlockEnd` (`WEND`).
    WhileBlock,
    /// `WHILE cond`
    WhileHeader,
    /// `SELECT CASE`: a `SelectHeader`, statements before the first `CASE` (an error, kept for recovery),
    /// `CaseClause`s and a `BlockEnd`.
    SelectBlock,
    /// `SELECT CASE expr` or `SELECT EVERYCASE expr`
    SelectHeader,
    /// A `CaseHeader` and the statements up to the next `CASE` or `END SELECT`.
    CaseClause,
    /// `CASE ELSE` or `CASE item, ...`
    CaseHeader,
    /// `IS <op> expr`, `expr TO expr` or `expr`
    CaseItem,
    /// `TRY` block of the extension `TRYCATCH`: a `TryPart`, a `CatchPart`, a `FinallyPart` or both, and a
    /// `BlockEnd` (`END TRY`).
    TryBlock,
    /// `TRY` and its statements.
    TryPart,
    /// `CATCH` and its statements.
    CatchPart,
    /// `FINALLY` and its statements.
    FinallyPart,
    /// `TYPE` block: a `TypeHeader`, `TypeField`s and a `BlockEnd`.
    TypeBlock,
    /// `TYPE name`
    TypeHeader,
    /// `name [bounds] AS type` (one `FieldName`, then the `AsClause`) or `AS type name, ...` (the `AsClause`,
    /// then `FieldName`s).
    TypeField,
    /// A field's name, its element bounds (`ArrayBounds`) and the `FieldMarker`s around them, if any.
    FieldName,
    /// One `_DYNAMIC` or `_STATIC` of a field: in a `TypeField` before the name or after the type, in a
    /// `FieldName` before the name of an `AS type` list, after the name or after the bounds.
    FieldMarker,
    /// `(range, ...)` of an array declaration; a range is `expr [TO expr]`.
    ArrayBounds,
    /// `ENUM` block, in a file with the extension `ENUM` on (spec `language/enums`): an `EnumHeader`,
    /// `EnumMember`s and a `BlockEnd`.
    EnumBlock,
    /// `ENUM name` (or `_ENUM name` with the underscore spelling)
    EnumHeader,
    /// `name [= expr]`, one member of an `ENUM` block.
    EnumMember,
    /// `FOR EACH var IN name`, the header of a `ForBlock` over an enum's members, in place of its `ForHeader`.
    ForEachHeader,
    /// `DECLARE [CUSTOMTYPE|DYNAMIC|STATIC] LIBRARY` block: a `DeclareLibraryHeader`, `ProcHeader`s (with `ALIAS`
    /// and `BYVAL`) and a `BlockEnd`.
    DeclareLibraryBlock,
    /// `DECLARE [CUSTOMTYPE|DYNAMIC|STATIC] LIBRARY ["name", ...]`
    DeclareLibraryHeader,
    /// Multi-line `DEF FNname[(params)]` … `END DEF`: a `DefFnHeader`, the body and a `BlockEnd`.
    DefFnBlock,
    /// `DEF FNname [(params)]`
    DefFnHeader,
    /// Single-line `DEF FNname[(params)] = expr`: a `DefFnHeader`, `=` and the expression.
    DefFnStmt,
    /// `MODULE name`, in a file with the extension `MODULES` on (spec `language/modules`).
    ModuleStmt,
    /// `EXPORT name, ...`
    ExportStmt,
    /// `IMPORT name [AS alias] [FROM "path"]` or `IMPORT item, ... FROM name`: its `ImportItem`s, then an
    /// `ImportAlias` and an `ImportFrom` where the line has them.
    ImportStmt,
    /// One name before `FROM` in `IMPORT a, b FROM name`, or the module's name in the other form.
    ImportItem,
    /// `AS alias` in an `IMPORT` line.
    ImportAlias,
    /// `FROM "path"` or `FROM name` in an `IMPORT` line.
    ImportFrom,
    Literal,
    NameRef,
    CallExpr,
    /// `(` arguments `)`; an argument may be left out (`f(a, , b)`).
    ArgList,
    /// A type name as an argument of a built-in: `[_UNSIGNED] type` (`VAL(s, _UNSIGNED _INTEGER64)`).
    TypeArg,
    /// `BYREF <expr>`: an argument marked to share the caller's variable, in an argument list of a file with
    /// `PARAMS` on (design 4 of `parameter-passing`). It holds the word and the argument's expression.
    ByRefArg,
    /// Member access after an index, call or other member: `<expr> . name [(args)]` (`a(1).b`, `a(1).b(2).c`).
    FieldExpr,
    /// An item of a list or a map: `<expr> [ index or key ]` (`names[0]`, `grid[0][1]`, `rows(1)[0]`), in a file
    /// with `COLLECTIONS` on (design D5 of `lists-and-maps`).
    ItemExpr,
    /// A list literal: `[ value, value ... ]` or `[]`, in a file with `COLLECTIONS` on (design D16 of
    /// `lists-and-maps`).
    ListLit,
    /// `$"…{expr}…"`, in a file with `INTERPOLATION` on: `InterpStart`, then `InterpText` tokens and `InterpHole`
    /// nodes in order, then `InterpEnd` unless the line cut it.
    InterpString,
    /// `{ expr }` of an `InterpString`; the `RBrace` is missing when the string ended first.
    InterpHole,
    /// `NEW name [( field = expr, ... )]`, in a file with `REFTYPES` on (design D4 of `ref-type`): the word, the
    /// type's name, and a `NamedArg` for each field given.
    NewExpr,
    /// `field = expr` inside a `NewExpr`'s parentheses.
    NamedArg,
    /// `NOTHING`, in a file with `REFTYPES` on: the reference to no record.
    NothingExpr,
    /// The word `REF` before `TYPE` in a `TypeHeader`, in a file with `REFTYPES` on: the block declares a shared
    /// record type.
    RefMarker,
    ParenExpr,
    PrefixExpr,
    BinExpr,
}

impl SyntaxKind {
    pub fn is_trivia(self) -> bool {
        matches!(
            self,
            SyntaxKind::Whitespace
                | SyntaxKind::LineContinuation
                | SyntaxKind::Comment
                | SyntaxKind::ByteOrderMark
                | SyntaxKind::BinaryFile
        )
    }

    pub fn is_token(self) -> bool {
        (self as u16) < (SyntaxKind::SourceFile as u16)
    }
}
