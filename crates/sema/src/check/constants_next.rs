//! Constant expressions of the edition `next` (OpenSpec change `next-numbers`, design D8; spec `language/constants`): the
//! value of a `CONST`, the first value of a `STATIC` and a member array's bound.
//!
//! The operators are checked by the functions that check a statement's ([`Checker::binary_of`],
//! [`Checker::next_prefix`]), and the tree they give is computed here as the program would compute it. So an operator
//! gives in a constant what it gives in a statement, and what raises an error there is a compile error here. The
//! functions are those of [`crate::consteval`].

use super::numbers::{Taker, decode, encode, float_of, fold_exact, int_of, literal_text, whole, within};
use super::{Checker, R};
use crate::certify;
use crate::consteval::{self, Problem, Value};
use crate::f80::{F80, Integral};
use crate::{BinOp, ConvKind, Expr, ExprKind, Ty, UnOp};
use qb64rust_base::Span;
use qb64rust_syntax::SyntaxKind::{Minus, Plus};
use qb64rust_syntax::ast;
use std::cmp::Ordering;

/// The value of a constant expression.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Known {
    Whole(i128),
    Fraction(F80),
    Text(Vec<u8>),
}

/// A constant expression that is computed.
pub(super) struct Constant {
    span: Span,
    pub(super) value: Known,
    /// The digits of a number written as a fraction, which takes the type it is stored in (design D3).
    written: Option<String>,
}

/// Why an expression has no value, and where.
type Computed = Result<Known, (Span, String)>;

/// The value `v` as the float type `ty` holds it.
#[expect(clippy::cast_possible_truncation, reason = "the nearest SINGLE")]
fn rounded(v: F80, ty: Ty) -> F80 {
    if ty == Ty::F32 {
        F80::from_f64(f64::from(v.to_f64() as f32))
    } else if ty == Ty::F64 {
        F80::from_f64(v.to_f64())
    } else {
        consteval::held(v)
    }
}

/// The number that the digits `text` give in the float type `ty`, as C++ reads them: a SINGLE through a `double`.
fn read(text: &str, ty: Ty) -> F80 {
    match text.parse::<f64>() {
        Ok(v) if ty != Ty::F80 => rounded(F80::from_f64(v), ty),
        _ => consteval::decimal(text),
    }
}

/// The whole number `v` as a `_FLOAT`, which holds every one of 64 bits.
fn whole_f80(v: i128) -> F80 {
    match i64::try_from(v) {
        Ok(v) => F80::from_i64(v),
        Err(_) => F80::from_u64(u64::try_from(v).unwrap_or(u64::MAX)),
    }
}

/// The whole number that `v` is, if it is one.
fn as_whole(v: F80) -> Option<i128> {
    (v.is_finite() && v == v.round_integral(Integral::Trunc)).then(|| v.to_i128())?
}

/// `a op b` for a fraction, in the type `ty` that the operator computes in.
#[expect(clippy::cast_possible_truncation, reason = "both are SINGLEs")]
fn arithmetic(op: BinOp, a: F80, b: F80, ty: Ty) -> Option<F80> {
    let of = |single: fn(f32, f32) -> f32, double: fn(f64, f64) -> f64, extended: fn(F80, F80) -> F80| {
        if ty == Ty::F32 {
            F80::from_f64(f64::from(single(a.to_f64() as f32, b.to_f64() as f32)))
        } else if ty == Ty::F64 {
            F80::from_f64(double(a.to_f64(), b.to_f64()))
        } else {
            extended(a, b)
        }
    };
    #[expect(clippy::wildcard_enum_match_arm, reason = "the four operators on fractions")]
    Some(match op {
        BinOp::Add => of(|a, b| a + b, |a, b| a + b, consteval::add),
        BinOp::Sub => of(|a, b| a - b, |a, b| a - b, consteval::sub),
        BinOp::Mul => of(|a, b| a * b, |a, b| a * b, consteval::mul),
        BinOp::Div => of(|a, b| a / b, |a, b| a / b, consteval::div),
        _ => return None,
    })
}

/// -1 for true and 0 for false.
fn truth(c: bool) -> Known {
    Known::Whole(if c { -1 } else { 0 })
}

/// Whether a value is not 0.
fn is_true(v: &Known) -> bool {
    match v {
        Known::Whole(v) => *v != 0,
        Known::Fraction(v) => !v.is_zero(),
        Known::Text(_) => unreachable!("a condition is a number"),
    }
}

/// What a function of the evaluator gives in a statement, by its name in capitals.
fn result_type(name: &str, args: &[Expr]) -> Ty {
    match name {
        "SGN" | "ASC" => Ty::I32,
        "_RGB" | "_RGBA" | "_RGB32" | "_RGBA32" => Ty::U32,
        _ if name.starts_with("_RED") || name.starts_with("_GREEN") => Ty::I32,
        _ if name.starts_with("_BLUE") || name.starts_with("_ALPHA") => Ty::I32,
        _ if args.iter().any(|a| a.qb == Ty::F80) => Ty::F80,
        _ if !args.is_empty() && args.iter().all(|a| a.qb == Ty::F32) => Ty::F32,
        _ => Ty::F64,
    }
}

/// Whether a number that is an argument of the function `name` has to be whole.
fn takes_whole(name: &str) -> bool {
    matches!(name, "CHR$" | "ASC") || name.starts_with('_') && result_type(name, &[]).is_int()
}

/// What a function that changes the unit of an angle multiplies by: the factors of libqb's `extended_math.h`. Those of the
/// evaluator are QB64pe's, which are shorter, and exchanged for `_R2G` and `_G2R`.
fn angle_factor(name: &str) -> Option<f64> {
    Some(match name {
        "_D2R" => 0.017_453_292_519_943_295,
        "_R2D" => 57.295_779_513_082_32,
        "_D2G" => 1.111_111_111_111_111,
        "_G2D" => 0.9,
        "_R2G" => 63.661_977_236_758_16,
        "_G2R" => 0.015_707_963_267_948_96,
        _ => return None,
    })
}

impl Checker<'_> {
    /// The value of the constant expression `node`.
    pub(super) fn next_constant(&mut self, node: ast::Expr) -> R<Constant> {
        let outer = std::mem::replace(&mut self.in_next_const, true);
        let e = self.constant_tree(node);
        self.in_next_const = outer;
        let e = e?;
        let value = self.known(&e)?;
        // The values of the math functions are correctly rounded here, and none is compared with QB64pe's.
        consteval::take_fallback();
        let written = if self.is_written(&e) {
            literal_text(&e).map(str::to_string)
        } else {
            None
        };
        Ok(Constant {
            span: node.node().span(),
            value,
            written,
        })
    }

    /// The type and the value of a constant that is stored in the type `to`, or in its own for `None`, as
    /// [`consteval::settle`] gives them. `name` is where the constant's or the variable's name stands.
    pub(super) fn next_settle(&mut self, c: Constant, to: Option<Ty>, name: Span) -> R<(Ty, Value)> {
        let f = match (c.value, to) {
            (Known::Text(s), None | Some(Ty::Str)) => return Ok((Ty::Str, Value::Str(s))),
            (Known::Text(_), Some(_)) | (_, Some(Ty::Str)) => return Err(self.error(name, "type mismatch")),
            (Known::Whole(v), None) => return Ok(whole_value(v)),
            (Known::Whole(v), Some(t)) if t.is_int() => {
                if !within((v, v), self.range().of_type(t)) {
                    return Err(self.does_not_fit(c.span, v, t));
                }
                return Ok((t, Value::Int(encode(v))));
            }
            (Known::Whole(v), Some(_)) => whole_f80(v),
            (Known::Fraction(f), Some(t)) if t.is_int() => {
                let Some(v) = as_whole(f) else {
                    return Err(self.constant_fraction(c.span, name));
                };
                if !within((v, v), self.range().of_type(t)) {
                    return Err(self.does_not_fit(c.span, v, t));
                }
                return Ok((t, Value::Int(encode(v))));
            }
            (Known::Fraction(f), None) => {
                let whole = as_whole(f).filter(|&v| within((v, v), (i64::MIN.into(), u64::MAX.into())));
                if let Some(v) = whole {
                    return Ok(whole_value(v));
                }
                f
            }
            (Known::Fraction(f), Some(_)) => f,
        };
        // A constant without a type is a `DOUBLE`. One that is a written number keeps its digits for a `_FLOAT`.
        let ty = to.unwrap_or(Ty::F64);
        let digits = c.written.as_deref();
        let v = digits.map_or_else(|| rounded(f, ty), |text| read(text, ty));
        if !v.is_finite() {
            return Err(self.too_large_for(c.span, ty));
        }
        let kept = match digits {
            Some(text) if to.is_none() => consteval::decimal(text),
            _ => v,
        };
        Ok((ty, Value::float(kept, consteval::fty_of(ty))))
    }

    /// The error of a fraction where a constant of a whole-number type gets its value.
    fn constant_fraction(&mut self, span: Span, name: Span) -> super::Failed {
        let shown = qb64rust_base::show_bytes(self.text(name));
        self.error(
            span,
            format!(
                "`{shown}` holds whole numbers and this is a fraction: declare it `AS DOUBLE`, divide with `\\`, or \
                 write `_ROUND(…)`, `INT(…)` or `FIX(…)` (the edition `next`)"
            ),
        )
    }

    /// The error of a value that the float type `ty` does not hold.
    fn too_large_for(&mut self, span: Span, ty: Ty) -> super::Failed {
        let msg = too_large(&self.prog.a_type_name(ty));
        self.error(span, msg)
    }

    /// A whole number, for a bound: any other value is an error.
    pub(super) fn next_const_integer(&mut self, node: ast::Expr) -> R<i64> {
        let c = self.next_constant(node)?;
        let v = match &c.value {
            Known::Text(_) => return Err(self.error(c.span, "a whole number is needed here, not a string")),
            Known::Whole(v) => Some(*v),
            Known::Fraction(f) => as_whole(*f),
        };
        let Some(v) = v else {
            let msg = "a whole number is needed here and this is a fraction: divide with `\\`, or write `_ROUND(…)`, \
                       `INT(…)` or `FIX(…)` (the edition `next`)";
            return Err(self.error(c.span, msg));
        };
        i64::try_from(v).map_err(|_| self.does_not_fit(c.span, v, Ty::I64))
    }

    /// The use of a constant with a suffix of another whole-number type, `c%`, whose type must hold the value.
    pub(super) fn constant_as(&mut self, c: &crate::Const, to: Ty, span: Span) -> R<()> {
        let v = match &c.value {
            Value::Int(v) => decode(*v, c.ty.storage()),
            Value::UInt(v) => i128::from(*v),
            Value::Float(r, _) => match as_whole(r.mid) {
                Some(v) => v,
                None => return Err(self.constant_fraction(span, span)),
            },
            Value::Str(_) => return Ok(()),
        };
        if within((v, v), self.range().of_type(to)) {
            Ok(())
        } else {
            Err(self.does_not_fit(span, v, to))
        }
    }

    /// The tree of a constant expression, checked as a statement's.
    fn constant_tree(&mut self, node: ast::Expr) -> R<Expr> {
        let span = node.node().span();
        match node {
            // A literal is read as in a statement.
            ast::Expr::Literal(_) => self.expr(node),
            ast::Expr::NameRef(n) => {
                let t = self.need(n.name(), span)?;
                match self.const_name(t)? {
                    Some(id) => {
                        let (_, suffix) = self.split_name(t)?;
                        let e = self.const_use(id, t, suffix, span)?;
                        Ok(self.one_type(e))
                    }
                    None => Ok(fraction_literal(span, rounded(consteval::pi(), Ty::F64), Ty::F64)),
                }
            }
            ast::Expr::Call(call) => self.constant_call(call, span),
            ast::Expr::Paren(p) => {
                let inner = self.need(p.inner(), span)?;
                let mut e = self.constant_tree(inner)?;
                self.mark_parens(e.span, span);
                e.span = span;
                Ok(e)
            }
            ast::Expr::Prefix(prefix) => self.constant_prefix(prefix, span),
            ast::Expr::Bin(bin) => self.constant_binary(bin, span),
            ast::Expr::Field(_)
            | ast::Expr::Item(_)
            | ast::Expr::List(_)
            | ast::Expr::Interp(_)
            | ast::Expr::New(_)
            | ast::Expr::Nothing(_) => Err(self.not_constant(node)),
        }
    }

    fn constant_prefix(&mut self, prefix: ast::PrefixExpr, span: Span) -> R<Expr> {
        let op_tok = self.need(prefix.op(), span)?;
        let operand = self.need(prefix.operand(), span)?;
        let op = if matches!(op_tok.kind, Plus | Minus) {
            None
        } else if self.word(op_tok) == "_NEGATE" {
            Some(UnOp::Negate)
        } else {
            Some(self.const_unary_op(op_tok)?)
        };
        // The parser takes a run of signs into one node. Two minus signs after a sign have no effect, as in a
        // statement; the two that start an expression are two negations.
        let minuses = match op {
            Some(_) => 0,
            None => match (op_tok.kind, minus_signs(prefix.node())) {
                (Minus, n) if n % 2 == 0 => 2,
                (_, n) => n % 2,
            },
        };
        let mut left = minuses;
        let mut e = None;
        if left > 0 {
            e = self.negated_literal(operand, span)?;
            if e.is_some() {
                left -= 1;
            }
        }
        let mut e = match e {
            Some(e) => e,
            None => self.constant_tree(operand)?,
        };
        if !e.ty.is_numeric() {
            let shown = match op {
                None => format!("unary `{}`", if op_tok.kind == Plus { '+' } else { '-' }),
                Some(_) => format!("`{}`", self.word(op_tok)),
            };
            return Err(self.error(op_tok.span, format!("{shown} needs a number")));
        }
        for _ in 0..left {
            e = self.next_prefix(UnOp::Neg, span, e);
        }
        if let Some(op) = op {
            return Ok(self.next_prefix(op, span, e));
        }
        self.mark_parens(e.span, span);
        e.span = span;
        Ok(e)
    }

    fn constant_binary(&mut self, bin: ast::BinExpr, span: Span) -> R<Expr> {
        let op_tok = self.need(bin.op(), span)?;
        let (l, r) = (self.need(bin.lhs(), span)?, self.need(bin.rhs(), span)?);
        let lhs = self.constant_tree(l)?;
        // A minus among the signs after a `+` or a `-` belongs to the right operand.
        let is_sign = matches!(op_tok.kind, Plus | Minus);
        let first = usize::from(op_tok.kind == Minus);
        let negated = is_sign && (minus_signs(bin.node()) - first) % 2 == 1;
        let r_span = r.node().span();
        let literal = if negated {
            self.negated_literal(r, r_span)?
        } else {
            None
        };
        let rhs = match literal {
            Some(e) => e,
            None => {
                let e = self.constant_tree(r)?;
                self.signs_before_string(bin, &e)?;
                if negated {
                    self.next_prefix(UnOp::Neg, r_span, e)
                } else {
                    e
                }
            }
        };
        if let Some(op) = self.bin_op(op_tok) {
            return self.binary_of(op, (span, op_tok.span), lhs, rhs);
        }
        let shown = self.word(op_tok);
        if shown != "ROOT" {
            return Err(self.unsupported(op_tok.span, format!("operator `{shown}`")));
        }
        let ty = result_type(&shown, &[lhs.clone(), rhs.clone()]);
        let ty = if ty == Ty::F80 { ty } else { Ty::F64 };
        let args = [
            self.function_argument(&shown, lhs)?,
            self.function_argument(&shown, rhs)?,
        ];
        let v = self.next_problem(consteval::root(&args[0], &args[1]), span)?;
        self.function_result(v, ty, span)
    }

    /// A call of a function that a `CONST` takes.
    fn constant_call(&mut self, call: ast::CallExpr, span: Span) -> R<Expr> {
        let (word, nodes) = self.const_call(call, span)?;
        let mut args = Vec::with_capacity(nodes.len());
        for node in nodes {
            args.push(self.constant_tree(node)?);
        }
        if let [arg] = &args[..]
            && arg.ty.is_numeric()
        {
            if matches!(word.as_str(), "INT" | "FIX" | "_CEIL" | "_ROUND") {
                let mut args: Vec<Option<Expr>> = args.into_iter().map(Some).collect();
                let e = self.next_call(&word, &mut args, span);
                return Ok(e.expect("a function that converts its argument"));
            }
            if word == "ABS" {
                // In the type of its argument, as in a statement.
                return match self.known(arg)? {
                    Known::Whole(v) => {
                        let (ty, v) = (whole(arg.qb), v.abs());
                        if within((v, v), self.range().of_type(ty)) {
                            Ok(int_of(span, v, ty))
                        } else {
                            Err(self.error(span, too_large(&self.prog.a_type_name(ty))))
                        }
                    }
                    Known::Fraction(v) => Ok(fraction_literal(span, v.abs(), arg.ty)),
                    Known::Text(_) => unreachable!("a number"),
                };
            }
        }
        let ty = result_type(&word, &args);
        if let (Some(factor), [arg]) = (angle_factor(&word), &args[..])
            && arg.ty.is_numeric()
        {
            let v = match self.known(arg)? {
                Known::Whole(v) => whole_f80(v),
                Known::Fraction(v) => v,
                Known::Text(_) => unreachable!("a number"),
            };
            let v = Value::float(F80::from_f64(v.to_f64() * factor), consteval::FloatTy::Double);
            return self.function_result(v, ty, span);
        }
        let values = args
            .into_iter()
            .map(|a| self.function_argument(&word, a))
            .collect::<R<Vec<Value>>>()?;
        let v = self.next_problem(consteval::function(&word, &values), span)?;
        self.function_result(v, ty, span)
    }

    /// What the evaluator gave. The error of a value out of range names the call, not the old compiler.
    fn next_problem(&mut self, r: Result<Value, Problem>, span: Span) -> R<Value> {
        if let Err(Problem::OldRunTime(_)) = r {
            let shown = qb64rust_base::show_bytes(self.text(span));
            let msg =
                format!("`{shown}` has no value: its argument or its result is out of range (the edition `next`)");
            return Err(self.error(span, msg));
        }
        self.problem(r, span)
    }

    /// The value of an argument of the function `name`, as the evaluator takes it.
    fn function_argument(&mut self, name: &str, e: Expr) -> R<Value> {
        let e = if takes_whole(name) {
            self.next_whole(e, Taker::Slot)
        } else {
            self.used(e)
        };
        let value = self.known(&e)?;
        // They are `LONG`s in a statement. The functions that take a color apart, such as `_RED32`, take any whole number.
        if let (Known::Whole(v), true) = (&value, matches!(name, "CHR$" | "ASC") || name.starts_with("_RGB"))
            && !within((*v, *v), self.range().of_type(Ty::I32))
        {
            return Err(self.does_not_fit(e.span, *v, Ty::I32));
        }
        Ok(match value {
            Known::Text(s) => Value::Str(s),
            Known::Fraction(v) => Value::float(v, consteval::fty_of(e.ty)),
            Known::Whole(v) => match i64::try_from(v) {
                Ok(v) => Value::Int(v),
                // A function that computes in fractions reads the signed bits of the unsigned lane.
                Err(_) if result_type(name, &[]).is_float() => Value::float(whole_f80(v), consteval::FloatTy::Float),
                Err(_) => Value::UInt(u64::try_from(v).expect("a whole number of 64 bits")),
            },
        })
    }

    /// What a function of the evaluator gave, as a literal of the type `ty` that the function has in a statement.
    fn function_result(&mut self, v: Value, ty: Ty, span: Span) -> R<Expr> {
        let v = match v {
            Value::Str(s) => {
                return Ok(Expr {
                    span,
                    ty: Ty::Str,
                    qb: Ty::Str,
                    kind: ExprKind::Str(s),
                });
            }
            Value::Int(v) if ty.is_int() => return Ok(int_of(span, v.into(), ty)),
            Value::UInt(v) if ty.is_int() => return Ok(int_of(span, v.into(), ty)),
            Value::Int(v) => F80::from_i64(v),
            Value::UInt(v) => F80::from_u64(v),
            Value::Float(r, _) => r.mid,
        };
        let v = rounded(v, ty);
        if v.is_finite() {
            Ok(fraction_literal(span, v, ty))
        } else {
            Err(self.too_large_for(span, ty))
        }
    }

    /// The value of a tree of literals and operators, or the error it raises.
    fn known(&mut self, e: &Expr) -> R<Known> {
        self.compute(e).map_err(|(span, msg)| self.error(span, msg))
    }

    /// The value of `e`, as the program computes it.
    fn compute(&self, e: &Expr) -> Computed {
        let too_large = |ty: Ty| (e.span, too_large(&self.prog.a_type_name(ty)));
        #[expect(clippy::wildcard_enum_match_arm, reason = "a constant's tree has no other node")]
        Ok(match &e.kind {
            ExprKind::Int(v) => Known::Whole(decode(*v, e.ty)),
            ExprKind::Float(text) => Known::Fraction(read(text, e.ty)),
            ExprKind::Str(s) => Known::Text(s.clone()),
            ExprKind::Concat(a, b) => match (self.compute(a)?, self.compute(b)?) {
                (Known::Text(a), Known::Text(b)) => Known::Text([a, b].concat()),
                _ => unreachable!("two strings are joined"),
            },
            ExprKind::StrCompare { .. } => {
                return Err((e.span, "strings cannot be compared in a `CONST`".to_string()));
            }
            ExprKind::Convert { how, from } => match self.compute(from)? {
                Known::Whole(v) if e.ty.is_int() => {
                    if within((v, v), self.range().of_type(e.qb)) {
                        Known::Whole(v)
                    } else if how.may_raise() {
                        return Err(too_large(e.qb));
                    } else {
                        Known::Whole(decode(super::ops::wrap(encode(v), e.ty), e.ty))
                    }
                }
                Known::Whole(v) => Known::Fraction(rounded(whole_f80(v), e.ty)),
                Known::Fraction(v) if e.ty.is_float() => {
                    let v = rounded(v, e.ty);
                    if *how == ConvKind::Finite && !v.is_finite() {
                        return Err(too_large(e.ty));
                    }
                    Known::Fraction(v)
                }
                Known::Fraction(v) => {
                    let to = match how {
                        ConvKind::FloorFit => Integral::Floor,
                        ConvKind::CeilFit => Integral::Ceil,
                        ConvKind::ChopFit | ConvKind::Cast => Integral::Trunc,
                        ConvKind::RoundEven
                        | ConvKind::RoundFit
                        | ConvKind::Widen
                        | ConvKind::Truncate
                        | ConvKind::Nearest
                        | ConvKind::Copy
                        | ConvKind::Fit
                        | ConvKind::FitColor
                        | ConvKind::Finite => Integral::NearestEven,
                    };
                    match v.is_finite().then(|| v.round_integral(to).to_i128()).flatten() {
                        Some(v) if within((v, v), self.range().of_type(e.qb)) => Known::Whole(v),
                        _ => return Err(too_large(e.qb)),
                    }
                }
                Known::Text(s) => Known::Text(s),
            },
            ExprKind::Unary { op, operand } => match (op, self.compute(operand)?) {
                (UnOp::Neg, Known::Whole(v)) => Known::Whole(-v),
                (UnOp::Neg, Known::Fraction(v)) => Known::Fraction(-v),
                (UnOp::Not, Known::Whole(v)) => Known::Whole(!v),
                (UnOp::Negate, v) => truth(!is_true(&v)),
                (UnOp::Not, Known::Fraction(_)) | (_, Known::Text(_)) => {
                    unreachable!("`NOT` has a whole number, and each operator a number")
                }
            },
            // As in a statement, the right operand is left out where the left one decides.
            ExprKind::Binary {
                op: op @ (BinOp::AndAlso | BinOp::OrElse),
                lhs,
                rhs,
                ..
            } => {
                let left = is_true(&self.compute(lhs)?);
                let decided = left == (*op == BinOp::OrElse);
                truth(if decided { left } else { is_true(&self.compute(rhs)?) })
            }
            ExprKind::Binary { op, lhs, rhs, .. } => {
                let (a, b) = (self.compute(lhs)?, self.compute(rhs)?);
                match (op, a, b) {
                    (_, Known::Whole(a), Known::Whole(b)) => {
                        let Some(v) = fold_exact(*op, (encode(a), lhs.ty), (encode(b), rhs.ty), e.qb) else {
                            return Err(if b == 0 && matches!(op, BinOp::IDiv | BinOp::Mod) {
                                (e.span, "division by zero".to_string())
                            } else {
                                too_large(e.qb)
                            });
                        };
                        Known::Whole(decode(v, e.ty))
                    }
                    (_, Known::Fraction(a), Known::Fraction(b)) => self.compute_fraction(*op, a, b, e)?,
                    _ => unreachable!("an operator's operands have one kind of type"),
                }
            }
            other => unreachable!("no part of a constant: {other:?}"),
        })
    }

    /// `a op b` on two fractions, the value of `e`.
    #[expect(clippy::unused_self, reason = "beside `compute`")]
    fn compute_fraction(&self, op: BinOp, a: F80, b: F80, e: &Expr) -> Computed {
        let order = a.partial_cmp(b);
        #[expect(clippy::wildcard_enum_match_arm, reason = "the operators on bits take whole numbers")]
        Ok(match op {
            BinOp::Eq => truth(order == Some(Ordering::Equal)),
            BinOp::Ne => truth(order != Some(Ordering::Equal)),
            BinOp::Lt => truth(order == Some(Ordering::Less)),
            BinOp::Gt => truth(order == Some(Ordering::Greater)),
            BinOp::Le => truth(order.is_some_and(Ordering::is_le)),
            BinOp::Ge => truth(order.is_some_and(Ordering::is_ge)),
            BinOp::Div if b.is_zero() => return Err((e.span, "division by zero".to_string())),
            BinOp::Pow if a.is_zero() && b.is_neg() && !b.is_zero() => {
                return Err((e.span, "division by zero".to_string()));
            }
            BinOp::Pow => {
                let power = certify::pow2(consteval::Range::exact(a), consteval::Range::exact(b));
                match power {
                    Ok(r) => Known::Fraction(r.mid),
                    Err(Problem::Error(_) | Problem::OldRunTime(_)) => {
                        let msg = "a negative number has no power with a fraction in it".to_string();
                        return Err((e.span, msg));
                    }
                    Err(Problem::Unsupported(what)) => return Err((e.span, what)),
                }
            }
            _ => Known::Fraction(arithmetic(op, a, b, e.ty).expect("an operator on fractions")),
        })
    }
}

/// The error of a value beyond the type that `name` names, as in "a `LONG`".
fn too_large(name: &str) -> String {
    format!("the value is too large for {name}, or too small (the edition `next`)")
}

/// The type and the value of a constant that is a whole number and has no type of its own.
fn whole_value(v: i128) -> (Ty, Value) {
    let ty = if i64::try_from(v).is_ok() { Ty::I64 } else { Ty::U64 };
    (ty, Value::Int(encode(v)))
}

/// A literal of the finite fraction `v`, of the float type `ty`.
fn fraction_literal(span: Span, v: F80, ty: Ty) -> Expr {
    let text = if ty == Ty::F80 {
        consteval::c_text(v)
    } else {
        consteval::shortest_text(v.to_f64())
    };
    float_of(span, text, ty)
}

/// How many `-` stand at the operator of a prefix or binary expression, with the signs the parser takes with it.
fn minus_signs(node: qb64rust_syntax::tree::Node<'_>) -> usize {
    node.child_tokens()
        .take_while(|t| matches!(t.kind, Plus | Minus))
        .filter(|t| t.kind == Minus)
        .count()
}
