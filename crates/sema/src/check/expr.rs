//! Expressions, and the conversions for storing a value.

use super::builtins::supported_builtin;
use super::ops::{Op, TypeError, Typed, Typing, fold_binary, fold_unary, left_operand, op_typing, wrap};
use super::{Checker, Failed, R};
use crate::literal::{self, LitError, NumLit};
use crate::{AddressWord, BinOp, ConvKind, Expr, ExprKind, Place, ProcId, ProcKind, Ty, UnOp};
use qb64rust_base::fixes::Fix;
use qb64rust_base::{Span, show_bytes};
use qb64rust_builtins::Written;
use qb64rust_syntax::SyntaxKind::{self, Minus, Number, Plus};
use qb64rust_syntax::ast;
use qb64rust_syntax::tree::Tok;

/// How the value being checked is used, for the node itself and no node inside it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Use {
    /// A value: a whole user-type place is an error.
    Value,
    /// A place whose size or address is taken (`LEN`, `VARPTR`, a `_MEM` argument, a statement's place): a whole
    /// user-type place is the place.
    Place,
    /// The value stored into a `_MEM` place, or into a user-type place from `_MEMGET`: a built-in that gives a
    /// block may stand.
    Stored,
    /// A value where an enum's value may stand (design D7 of `extensions-switch-enum`): as [`Use::Value`], but an
    /// enum's value is no error. The caller checks it ([`Checker::enum_value`]).
    Enum,
    /// A value where an enum's value or a reference to a shared record may stand (OpenSpec change `ref-type`): as
    /// [`Use::Enum`], but a reference and `NOTHING` are no error either. The caller checks them
    /// ([`Checker::ref_value`]).
    Any,
}

impl Checker<'_> {
    // ---- expressions ----

    pub(super) fn expr(&mut self, node: ast::Expr) -> R<Expr> {
        self.expr_as(node, Use::Value)
    }

    /// [`Self::expr`] for a node used as `use_` says; every node inside it is a value. A value of an enum is refused
    /// as a [`Use::Value`] (spec `language/enums`, "A value of another type is refused"), and a reference as any
    /// but a [`Use::Any`].
    pub(super) fn expr_as(&mut self, node: ast::Expr, use_: Use) -> R<Expr> {
        let mut e = self.expr_of(node, use_)?;
        if self.next_numbers(e.span) {
            e = self.one_type(e);
        }
        if use_ != Use::Any && matches!(e.ty, crate::ref_types!()) {
            return Err(self.ref_refused(&e));
        }
        if use_ == Use::Value && matches!(e.qb, Ty::Enum(_)) {
            return Err(self.enum_refused(&e));
        }
        Ok(e)
    }

    /// [`Self::expr_as`] before its check of an enum's value.
    fn expr_of(&mut self, node: ast::Expr, use_: Use) -> R<Expr> {
        let span = node.node().span();
        match node {
            ast::Expr::Literal(lit) => {
                let t = self.need(lit.token(), span)?;
                if t.kind == SyntaxKind::StringLit {
                    let text = self.literal_text(super::string_inside(self.text(t.span), t.span))?;
                    Ok(Expr {
                        span,
                        ty: Ty::Str,
                        qb: Ty::Str,
                        kind: ExprKind::Str(text),
                    })
                } else {
                    self.number(t, false)
                }
            }
            ast::Expr::NameRef(name) => {
                let t = self.need(name.name(), span)?;
                if let Some(v) = self.fixed_param_ref(t) {
                    return self.load(Place::Var(v), span, use_);
                }
                if let Some(member) = self.enum_member_use(t) {
                    return member;
                }
                let (name, suffix) = self.split_var_name(t)?;
                if let Some(Ty::FixedStr(_)) = suffix
                    && self.proc_fixed_name(t).is_none()
                {
                    // `x$n`: a fixed-length string variable (design D6).
                    let id = self.variable(t, name, suffix)?;
                    return self.load(Place::Var(id), span, use_);
                }
                self.gl_routine_named(&name, suffix, false, t)?;
                // A list's or a map's operation, before a FUNCTION of the dotted name (design D6 of
                // `lists-and-maps`).
                if let Some(named) = self.coll_op_named(t, &name, suffix)? {
                    return self.coll_op_value(named, None, span);
                }
                if self.local_record_head(&name)
                    && let Some(place) = self.dotted(t, &name, suffix)?
                {
                    return self.load(place, span, use_);
                }
                if let Some(p) = self.proc_in_expr(&name, suffix) {
                    return self.call_function(p, t, suffix, None, span);
                }
                self.auto_const_use(&name, t.span)?;
                self.gl_constant_named(&name);
                if let Some(c) = self.visible_const(&name) {
                    return self.const_use(c, t, suffix, span);
                }
                // A built-in that needs no argument is called by its bare name (`ERR`, `ERL`, `_PI`); one that needs
                // an argument is an error there (measured, `verification\v22_x180`–`x185`: "Incorrect number of
                // arguments").
                if let Some(s) = supported_builtin(&name, suffix) {
                    return self.builtin(s, None, span, use_);
                }
                if is_builtin_function(&name, suffix) {
                    let shown = show_bytes(self.text(t.span));
                    return Err(self.unsupported(t.span, format!("`{shown}`")));
                }
                if let Some(place) = self.dotted(t, &name, suffix)? {
                    return self.load(place, span, use_);
                }
                // A `CONST` of a `$IF` branch only the old compiler's first pass compiles (design D9 of
                // `m4-statements-metacommands`; measured, `verification\v26_x34`, `v57_g06`).
                if self.pp_ghosts.contains(&name) {
                    let shown = show_bytes(self.text(t.span));
                    let msg =
                        format!("`{shown}` is a `CONST` of a `$IF` branch only the first pass of QB64pe compiles");
                    return Err(self.error(t.span, msg));
                }
                let id = self.variable(t, name, suffix)?;
                self.load(Place::Var(id), span, use_)
            }
            ast::Expr::Paren(paren) => {
                let inner = self.need(paren.inner(), span)?;
                // An enum's value or a reference in parentheses is one where the parentheses may hold one.
                let inner_use = match use_ {
                    Use::Enum | Use::Any => use_,
                    Use::Value | Use::Place | Use::Stored => Use::Value,
                };
                let mut e = self.expr_as(inner, inner_use)?;
                self.mark_parens(e.span, span);
                e.span = span;
                Ok(e)
            }
            ast::Expr::Prefix(prefix) => self.prefix(prefix),
            ast::Expr::Bin(bin) => self.binary(bin),
            ast::Expr::Call(call) => self.call(call, use_),
            ast::Expr::Field(field) => {
                if let Some((p, suffix, t)) = self.spelled_function(field)? {
                    return self.call_function(p, t, suffix, field.arg_list(), span);
                }
                match self.field_or_op(field)? {
                    // `grid[0].Count`, `rows(1).Find(5)` (design D6 of `lists-and-maps`).
                    super::places::FieldUse::Op(named) => self.coll_op_value(named, field.arg_list(), span),
                    super::places::FieldUse::Place(place) => self.load(place, span, use_),
                }
            }
            ast::Expr::Item(item) => {
                let place = self.item_place(item)?;
                self.load(place, span, use_)
            }
            // A literal's type comes from where it stands (design D16 of `lists-and-maps`): the places that know a
            // list type check it with [`Self::list_literal`], before they get here.
            ast::Expr::List(l) => {
                let at = l.open().map_or(span, |t| t.span);
                Err(self.error(
                    at,
                    "a list literal needs a list to be stored in: assign it to a list variable first",
                ))
            }
            ast::Expr::Interp(s) => self.interp_string(s, span),
            ast::Expr::New(n) => self.new_record(n, span),
            // Typed by the place that takes it ([`Self::ref_value`], [`Self::ref_compare`]).
            ast::Expr::Nothing(_) => Ok(Expr {
                span,
                ty: Ty::Nothing,
                qb: Ty::Nothing,
                kind: ExprKind::Nothing,
            }),
        }
    }

    /// A member of an element (`a(1).b`) where only constants may stand: not supported yet.
    pub(super) fn field(&mut self, node: ast::FieldExpr) -> Failed {
        let span = node.node().span();
        self.unsupported(span, "a `TYPE` member here")
    }

    /// The arguments of a call, in order; none without an argument list. An omitted argument (`f(a, , b)`) is not
    /// supported yet.
    pub(super) fn present_args<'t>(&mut self, list: Option<ast::ArgList<'t>>) -> R<Vec<ast::Expr<'t>>> {
        let Some(list) = list else {
            return Ok(Vec::new());
        };
        if let Some(t) = list.type_arg() {
            return Err(self.unsupported(t.span(), "a type name as an argument"));
        }
        let mut out = Vec::new();
        for a in list.args() {
            match a {
                Some(e) => out.push(e),
                None => return Err(self.unsupported(list.node().span(), "omitted arguments")),
            }
        }
        Ok(out)
    }

    pub(super) fn number(&mut self, t: Tok, negative: bool) -> R<Expr> {
        let span = t.span;
        if self.next_numbers(span) {
            return self.next_number(span, negative);
        }
        match literal::number(self.text(span), negative) {
            // Held as C++ types its text, believed the suffix's type (design D7).
            Ok(NumLit::Int { value, ty, qb }) => Ok(Expr {
                span,
                ty,
                qb,
                kind: ExprKind::Int(value),
            }),
            Ok(NumLit::Float { text, ty }) => {
                // SINGLE literals are C `double` constants in the old compiler (`studies\02` §1.4).
                let held = if ty == Ty::F32 { Ty::F64 } else { ty };
                Ok(Expr {
                    span,
                    ty: held,
                    qb: ty,
                    kind: ExprKind::Float(text),
                })
            }
            Err(e) => Err(self.literal_error(e, span)),
        }
    }

    /// The diagnostic of a number that is no value.
    pub(super) fn literal_error(&mut self, e: LitError, span: Span) -> Failed {
        match e {
            LitError::Overflow => self.error(span, "overflow"),
            LitError::Error(msg) => self.error(span, msg),
            LitError::Unsupported(what) => self.unsupported(span, what),
            LitError::TooLarge(v, ty) => self.does_not_fit(span, v, ty),
        }
    }

    fn prefix(&mut self, node: ast::PrefixExpr) -> R<Expr> {
        let span = node.node().span();
        let op_tok = self.need(node.op(), span)?;
        let operand = self.need(node.operand(), span)?;
        if op_tok.kind == Plus {
            // Only the edition `next` parses it. It has no effect.
            let mut e = self.expr(operand)?;
            if !e.ty.is_numeric() {
                return Err(self.error(op_tok.span, "unary `+` needs a number"));
            }
            self.mark_parens(e.span, span);
            e.span = span;
            return Ok(e);
        }
        let op = if op_tok.kind == Minus {
            UnOp::Neg
        } else {
            match self.word(op_tok).as_str() {
                "NOT" => UnOp::Not,
                "_NEGATE" => UnOp::Negate,
                other => return Err(self.unsupported(op_tok.span, format!("operator `{other}`"))),
            }
        };
        // A minus directly before a decimal literal is part of the literal (step C).
        if op == UnOp::Neg
            && let Some(e) = self.negated_literal(operand, span)?
        {
            return Ok(e);
        }
        let e = self.expr(operand)?;
        if self.next_numbers(span) && e.ty.is_numeric() {
            return Ok(self.next_prefix(op, span, e));
        }
        let Ok(Typed::Num(typing)) = op_typing(Op::Un(op), (e.ty, e.qb), None) else {
            let shown = if op == UnOp::Neg {
                "unary `-`".to_string()
            } else {
                format!("`{}`", self.word(op_tok))
            };
            return Err(self.error(span, format!("{shown} needs a number")));
        };
        let e = self.operand(e, &typing, typing.operands);
        if let (ExprKind::Int(v), true) = (&e.kind, self.settings.fold) {
            return Ok(Expr {
                span,
                ty: typing.ty,
                qb: typing.qb,
                kind: ExprKind::Int(fold_unary(op, *v, typing.ty)),
            });
        }
        Ok(Expr {
            span,
            ty: typing.ty,
            qb: typing.qb,
            kind: ExprKind::Unary {
                op,
                operand: Box::new(e),
            },
        })
    }

    /// `operand` with the minus before it, as the one value at `span`, when it is a decimal literal that takes the minus
    /// into it.
    pub(super) fn negated_literal(&mut self, operand: ast::Expr, span: Span) -> R<Option<Expr>> {
        let ast::Expr::Literal(lit) = operand else {
            return Ok(None);
        };
        let t = self.need(lit.token(), span)?;
        // In the edition `next` a number of an unsigned type is no part of its minus: `-5~&` is -5.
        let unsigned = self.next_numbers(span) && self.text(t.span).contains(&b'~');
        if t.kind != Number || self.text(t.span)[0] == b'&' || unsigned {
            return Ok(None);
        }
        let mut e = self.number(t, true)?;
        self.mark_parens(e.span, span);
        e.span = span;
        Ok(Some(e))
    }

    /// In the edition `next`, the error of the signs between an operator and the string `rhs` of `node`, which the
    /// parser drops before a number (spec `language/numeric-semantics`, "Signs before a value in the edition next").
    pub(super) fn signs_before_string(&mut self, node: ast::BinExpr, rhs: &Expr) -> R<()> {
        let sign = node
            .node()
            .child_tokens()
            .skip(1)
            .find(|t| matches!(t.kind, Plus | Minus));
        match sign {
            Some(t) if rhs.ty == Ty::Str && self.next_numbers(t.span) => {
                let shown = show_bytes(self.text(t.span));
                Err(self.error(
                    t.span,
                    format!("`{shown}` before a value needs a number, not a string (the edition `next`)"),
                ))
            }
            _ => Ok(()),
        }
    }

    fn binary(&mut self, node: ast::BinExpr) -> R<Expr> {
        let span = node.node().span();
        let l = self.need(node.lhs(), span)?;
        let op_tok = self.need(node.op(), span)?;
        let r = self.need(node.rhs(), span)?;
        let Some(op) = self.bin_op(op_tok) else {
            let shown = self.word(op_tok);
            return Err(self.unsupported(op_tok.span, format!("operator `{shown}`")));
        };
        let (lhs, rhs) = if op.is_comparison() {
            // Two values of one enum compare by the members' values (spec `language/enums`, "What may be done with
            // an enum value"); any other pairing with an enum's value is refused.
            let hint = super::collections::CollHint::Compare;
            let lhs = self.with_coll_hint(l.node().span(), hint, |c| c.expr_or_ref(l))?;
            let rhs = self.with_coll_hint(r.node().span(), hint, |c| c.expr_or_ref(r))?;
            if let (crate::ref_types!(), _) | (_, crate::ref_types!()) = (lhs.ty, rhs.ty) {
                return self.ref_compare(op, (span, op_tok.span), lhs, rhs);
            }
            match (lhs.qb, rhs.qb) {
                (Ty::Enum(id), _) => {
                    let rhs = self.enum_value(rhs, id)?;
                    (Expr { qb: Ty::I32, ..lhs }, rhs)
                }
                (_, Ty::Enum(id)) => {
                    let lhs = self.enum_value(lhs, id)?;
                    (lhs, Expr { qb: Ty::I32, ..rhs })
                }
                _ => (lhs, rhs),
            }
        } else {
            (self.expr(l)?, self.expr(r)?)
        };
        self.signs_before_string(node, &rhs)?;
        self.binary_of(op, (span, op_tok.span), lhs, rhs)
    }

    /// The operation `op` on two checked operands, `span` the whole expression's and `op_at` the operator's: the
    /// part of [`Self::binary`] after its operands, which a compound assignment shares (design 2 of
    /// `compound-assign`).
    pub(super) fn binary_of(&mut self, op: BinOp, (span, op_at): (Span, Span), lhs: Expr, rhs: Expr) -> R<Expr> {
        if self.next_numbers(span) && lhs.ty.is_numeric() && rhs.ty.is_numeric() {
            return self.next_binary(op, span, lhs, rhs);
        }
        let typing = match op_typing(Op::Bin(op), (lhs.ty, lhs.qb), Some((rhs.ty, rhs.qb))) {
            Ok(Typed::Num(t)) => t,
            Ok(Typed::Concat) => {
                return Ok(Expr {
                    span,
                    ty: Ty::Str,
                    qb: Ty::Str,
                    kind: ExprKind::Concat(Box::new(lhs), Box::new(rhs)),
                });
            }
            Ok(Typed::StrCompare) => {
                return Ok(Expr {
                    span,
                    ty: Ty::I32,
                    qb: Ty::I32,
                    kind: ExprKind::StrCompare {
                        op,
                        lhs: Box::new(lhs),
                        rhs: Box::new(rhs),
                    },
                });
            }
            Err(TypeError::OnStrings) => {
                return Err(self.error(op_at, "this operator cannot be used on strings"));
            }
            Err(TypeError::Mixed) => return Err(self.error(span, "cannot mix strings and numbers")),
            // Measured: "Operator '^' cannot be used with an _OFFSET" (`verification\v21_x28_offset_power`).
            Err(TypeError::OffsetPow) => return Err(self.error(span, "`^` cannot be used with an `_OFFSET`")),
        };
        let left = left_operand(op, &typing, lhs.ty);
        let lhs = self.operand(lhs, &typing, left);
        let rhs = self.operand(rhs, &typing, typing.operands);
        if let (ExprKind::Int(a), ExprKind::Int(b), true) = (&lhs.kind, &rhs.kind, self.settings.fold)
            && let Some(v) = fold_binary(op, (*a, left), (*b, typing.operands), typing.ty)
        {
            return Ok(Expr {
                span,
                ty: typing.ty,
                qb: typing.qb,
                kind: ExprKind::Int(v),
            });
        }
        let e = Expr {
            span,
            ty: typing.ty,
            qb: typing.qb,
            kind: ExprKind::Binary {
                op,
                checked: false,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
            },
        };
        if typing.round_result {
            // `qbr(…)` around the `long double` result of an `_OFFSET` `*` or `/`, still believed `_OFFSET`.
            let mut e = conv(e, Ty::I64, ConvKind::RoundEven);
            e.qb = typing.qb;
            return Ok(e);
        }
        Ok(e)
    }

    /// The binary operator a token stands for; `None` for a token that is not one.
    pub(super) fn bin_op(&self, t: Tok) -> Option<BinOp> {
        #[expect(
            clippy::wildcard_enum_match_arm,
            reason = "token kinds: every other token is not a binary operator"
        )]
        Some(match t.kind {
            SyntaxKind::Plus => BinOp::Add,
            SyntaxKind::Minus => BinOp::Sub,
            SyntaxKind::Star => BinOp::Mul,
            SyntaxKind::Slash => BinOp::Div,
            SyntaxKind::Backslash => BinOp::IDiv,
            SyntaxKind::Caret => BinOp::Pow,
            SyntaxKind::Eq => BinOp::Eq,
            SyntaxKind::Ne => BinOp::Ne,
            SyntaxKind::Lt => BinOp::Lt,
            SyntaxKind::Gt => BinOp::Gt,
            SyntaxKind::Le => BinOp::Le,
            SyntaxKind::Ge => BinOp::Ge,
            SyntaxKind::Ident => match self.word(t).as_str() {
                "MOD" => BinOp::Mod,
                "AND" => BinOp::And,
                "OR" => BinOp::Or,
                "XOR" => BinOp::Xor,
                "EQV" => BinOp::Eqv,
                "IMP" => BinOp::Imp,
                "_ANDALSO" => BinOp::AndAlso,
                "_ORELSE" => BinOp::OrElse,
                _ => return None,
            },
            _ => return None,
        })
    }

    /// Prepares an operand as `typing` says: a float rounded half to even to `_INTEGER64` first where the operator
    /// takes integers, then converted exactly to the computation type.
    pub(super) fn operand(&self, e: Expr, typing: &Typing, to: Ty) -> Expr {
        let e = if typing.round && e.ty.is_float() {
            conv(e, Ty::I64, ConvKind::RoundEven)
        } else {
            e
        };
        self.convert_exact(e, to)
    }

    /// The procedure a name in an expression calls. A SUB named like a built-in function (`SUB loc`, allowed,
    /// `verification\v19_proc_names.txt`) leaves the name to the built-in there.
    fn proc_in_expr(&self, name: &str, suffix: Option<Ty>) -> Option<ProcId> {
        let p = self.proc_as(name, false)?;
        let sub = matches!(self.prog.proc(p).kind, ProcKind::Sub);
        (!(sub && is_builtin_function(name, suffix))).then_some(p)
    }

    /// The procedure `name` names as a statement (`statement`) or as a value: of a library procedure and a
    /// program procedure of one name, a SUB and a FUNCTION, the SUB as a statement and the FUNCTION as a value
    /// (design D11 of `m4-statements-metacommands`; measured, `verification\v57_l01`–`l04`).
    pub(super) fn proc_as(&self, name: &str, statement: bool) -> Option<ProcId> {
        let &p = self.procs_by_name.get(name)?;
        // A module's procedure with a built-in's name, called by the name alone: the built-in.
        if self.builtin_named.contains(&p) && !name.contains('.') {
            return None;
        }
        match self.proc_twins.get(name) {
            Some(&twin) if matches!(self.prog.proc(p).kind, ProcKind::Sub) != statement => Some(twin),
            _ => Some(p),
        }
    }

    pub(super) fn call(&mut self, node: ast::CallExpr, use_: Use) -> R<Expr> {
        let span = node.node().span();
        let name_tok = self.need(node.name(), span)?;
        let (proc_name, suffix) = match self.proc_fixed_name(name_tok) {
            Some((name, ty)) => (name, Some(ty)),
            None => self.split_name(name_tok)?,
        };
        self.gl_routine_named(&proc_name, suffix, true, name_tok)?;
        if let Some(named) = self.coll_op_named(name_tok, &proc_name, suffix)? {
            return self.coll_op_value(named, node.arg_list(), span);
        }
        // `Words.Tidy(1)` with a local record `Words`: an element of its member array, in the order `v83_c4` measured
        // for the name without parentheses (this form is not measured).
        if self.local_record_head(&proc_name)
            && let Some(place) = self.dotted_call(node, name_tok, &proc_name, suffix)?
        {
            return self.load(place, span, use_);
        }
        if let Some(p) = self.proc_in_expr(&proc_name, suffix) {
            let args = self.need(node.arg_list(), span)?;
            return self.call_function(p, name_tok, suffix, Some(args), span);
        }
        match (proc_name.as_str(), suffix) {
            ("LBOUND", None) => return self.bound_fn(node, false, span),
            ("UBOUND", None) => return self.bound_fn(node, true, span),
            ("VARPTR", None) => return self.var_address(node, AddressWord::VarPtr, span),
            ("VARSEG", None) => return self.var_address(node, AddressWord::VarSeg, span),
            ("SADD", None) => return self.var_address(node, AddressWord::Sadd, span),
            ("VARPTR", Some(Ty::Str)) => return self.var_address(node, AddressWord::VarPtrStr, span),
            ("_MEM", None) => return self.mem_fn(node, false, span, use_),
            ("_MEMELEMENT", None) => return self.mem_fn(node, true, span, use_),
            ("_OFFSET", None) => return self.offset_fn(node, span),
            ("_MEMGET", None) => return self.mem_get_fn(node, span, use_),
            _ => {}
        }
        if let Some(e) = self.enum_call(node, name_tok, &proc_name, suffix, span) {
            return e;
        }
        if let Some(s) = supported_builtin(&proc_name, suffix) {
            return self.builtin(s, node.arg_list(), span, use_);
        }
        // The old compiler's stub functions: "Command not implemented" (design D4 of `m4-statements-metacommands`;
        // measured, `tests\corpus\runtime_comparison\218_fre`, `verification\v57_s06`–`s10`).
        if matches!(
            (proc_name.as_str(), suffix),
            ("FRE" | "SETMEM" | "FILEATTR", None) | ("IOCTL", Some(Ty::Str))
        ) {
            let shown = show_bytes(self.text(name_tok.span));
            return Err(self.error(name_tok.span, format!("`{shown}` is not implemented in QB64pe")));
        }
        if is_builtin_function(&proc_name, suffix) {
            let shown = show_bytes(self.text(name_tok.span));
            return Err(self.unsupported(name_tok.span, format!("`{shown}`")));
        }
        // `t.v(2)`: an element of a member array.
        if let Some(place) = self.dotted_call(node, name_tok, &proc_name, suffix)? {
            return self.load(place, span, use_);
        }
        let array = match self.find_array(&proc_name, suffix) {
            Some(a) => a,
            None => {
                let dims = node.arg_list().map_or(0, |l| l.args().len());
                self.implicit_array(name_tok, &proc_name, suffix, dims, node.node())?
            }
        };
        // With the fix `whole-array-value`, a whole array `a()` is no value, as in QuickBASIC 4.5
        // (`verification\qb45\q45_whole_array_value`; `studies\39` row 6). The variable of a statement (`READ a()`) and
        // `LEN(a())` are taken elsewhere.
        if self.settings.fixes.is_on(Fix::WholeArrayValue) && node.arg_list().is_none_or(|l| l.args().is_empty()) {
            let shown = show_bytes(self.text(name_tok.span));
            let msg = format!(
                "a whole array is not a value; name an element, as in `{shown}(0)` (the fix `whole-array-value`)"
            );
            return Err(self.error(span, msg));
        }
        let place = self.element(node, array, name_tok)?;
        self.load(place, span, use_)
    }

    /// Converts a value for storing into a variable or argument of type `to` (spec: storing into an integer). A
    /// `_BIT * n` target takes the value in its storage type; the emitter masks or sign-extends the store (design D5).
    /// A `STRING * n` target takes any string: libqb's `qbs_set` cuts or pads it (design D6).
    pub(super) fn store(&mut self, e: Expr, to: Ty) -> R<Expr> {
        self.store_at(e, to, None)
    }

    /// [`Self::store`] into the place written at `target`.
    pub(super) fn store_at(&mut self, e: Expr, to: Ty, target: Option<Span>) -> R<Expr> {
        match (e.ty == Ty::Str, to.is_string()) {
            (true, true) => return Ok(e),
            (false, false) => {}
            (true, false) => return Err(self.error(e.span, "cannot store a string in a number variable")),
            (false, true) => return Err(self.error(e.span, "cannot store a number in a string variable")),
        }
        if self.next_numbers(e.span) && e.ty.is_numeric() && to.is_numeric() {
            return Ok(self.next_store(e, to, target));
        }
        let to = to.held_value();
        if e.ty.is_float() && to.is_int() {
            // Targets of 16 bits or fewer round the SINGLE value ("**32 rounding fix", `studies\02` §1.5); every wider
            // one, and every `_BIT * n`, `qbr` from `_FLOAT` (measured, `v21_b_float_stores`, `v21_b_bit_stores`).
            let e = if to.int_bits().is_some_and(|b| b <= 16) {
                let single = self.convert_exact(e, Ty::F32);
                conv(single, Ty::I32, ConvKind::RoundEven)
            } else {
                conv(e, Ty::I64, ConvKind::RoundEven)
            };
            return Ok(self.convert_exact(e, to));
        }
        Ok(self.convert_exact(e, to))
    }

    /// Converts between numeric types without rounding to an integer: integer widths, integer to float, float widths.
    /// Integer constants are folded.
    pub(super) fn convert_exact(&self, e: Expr, to: Ty) -> Expr {
        if e.ty == to {
            return e;
        }
        debug_assert!(e.ty.is_numeric() && to.is_numeric() && !(e.ty.is_float() && to.is_int()));
        if let (ExprKind::Int(v), true, true) = (&e.kind, to.is_int(), self.settings.fold) {
            let v = wrap(*v, to);
            return Expr {
                span: e.span,
                ty: to,
                qb: to,
                kind: ExprKind::Int(v),
            };
        }
        let how = crate::conversion(e.ty, to);
        conv(e, to, how)
    }
}

/// Whether `name` with `suffix` names a built-in function as it must be written: `LEN` bare, `LEFT$` with its `$`
/// (a bare `left` is free, design D3); one that may have its `$` (`_CONNECTIONADDRESS`) either way.
pub(super) fn is_builtin_function(name: &str, suffix: Option<Ty>) -> bool {
    let written = match suffix {
        None => Written::Bare,
        Some(Ty::Str) => Written::Dollar,
        Some(_) => Written::Other,
    };
    qb64rust_builtins::calls_function(name.as_bytes(), written)
}

pub(super) fn conv(e: Expr, to: Ty, how: ConvKind) -> Expr {
    Expr {
        span: e.span,
        ty: to,
        qb: to,
        kind: ExprKind::Convert { how, from: Box::new(e) },
    }
}
