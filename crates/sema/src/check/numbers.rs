//! The numbers of the edition `next` (OpenSpec change `next-numbers`; spec `language/numeric-semantics`, the requirements
//! whose names end in "in the edition next"): the type every operator computes in, written numbers, which take the type of
//! what they stand beside, and the store of a whole number, which is exact or raises error 6.
//!
//! A value has one type here: its held type is the storage of its believed one ([`Checker::one_type`]). The rules of
//! QB64pe are in [`super::ops`].

use super::expr::conv;
use super::ops::{Op, TypeError};
use super::{Checker, Failed, R};
use crate::literal::{self, LitError, NumLit};
use crate::{BinOp, ConvKind, Expr, ExprKind, Ty, UnOp};
use qb64rust_base::{Span, show_bytes};
use qb64rust_builtins::BuiltinId;

/// What is known of a value from how it is written, beside its type ([`Checker::marks`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Mark {
    /// A written number: one with no type of its own, or a constant without a type (design D3).
    Written,
    /// A color constant of QB64pe's color file.
    Color,
}

/// What needs a whole number, for the error of a fraction there (design D5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Taker {
    /// The target of an assignment, written there.
    Target(Span),
    /// The first value or the step of a `FOR`.
    For,
    /// An operand of an operator that works on bits.
    Bits,
    /// Anything else: an argument, an index, a bound, an operand.
    Slot,
}

/// How the edition `next` computes an operator (design D2): the types its operands are converted to, and its result's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Numbers {
    pub(super) left: Ty,
    pub(super) right: Ty,
    pub(super) ty: Ty,
}

/// Whether an integer type has values that `_INTEGER64` does not hold.
fn wide(t: Ty) -> bool {
    literal::range(t).1 > i64::MAX.into()
}

/// The type a number of type `t` is a whole number in: a fraction is rounded first.
pub(super) fn whole(t: Ty) -> Ty {
    if t.is_int() && wide(t) { Ty::U64 } else { Ty::I64 }
}

/// The number of bits an integer type holds.
fn bits(t: Ty) -> u32 {
    if let Ty::Bit { width, .. } = t {
        u32::from(width)
    } else {
        t.int_bits().unwrap_or_else(|| unreachable!("{t:?} is no integer type"))
    }
}

/// The type in which values of two types compute: a `_FLOAT` with one of them, a `SINGLE` for two, a `DOUBLE` with any
/// other fraction; two whole numbers in `_INTEGER64`, or in `_UNSIGNED _INTEGER64` when one is.
fn common(l: Ty, r: Ty) -> Ty {
    match (l, r) {
        (Ty::F80, _) | (_, Ty::F80) => Ty::F80,
        (Ty::F32, Ty::F32) => Ty::F32,
        _ if l.is_float() || r.is_float() => Ty::F64,
        _ if whole(l) == Ty::U64 || whole(r) == Ty::U64 => Ty::U64,
        _ => Ty::I64,
    }
}

/// The table of the operators of the edition `next`, from the operands' types; for a unary operator `r` is `None`. The
/// operands are numbers. An operand of a 64-bit operation may stay signed beside an unsigned one: the operation works on
/// the true values.
pub(super) fn next_typing(op: Op, l: Ty, r: Option<Ty>) -> Result<Numbers, TypeError> {
    let same = |t: Ty| Numbers {
        left: t,
        right: t,
        ty: t,
    };
    let bin = match op {
        Op::Un(UnOp::Neg) if l.is_float() => return Ok(same(l)),
        Op::Un(UnOp::Neg) => {
            return Ok(Numbers {
                ty: Ty::I64,
                ..same(whole(l))
            });
        }
        Op::Un(UnOp::Not) if l.is_unsigned() => return Ok(same(l)),
        Op::Un(UnOp::Not) => return Ok(same(Ty::I64)),
        Op::Un(UnOp::Negate) => return Ok(Numbers { ty: Ty::I32, ..same(l) }),
        Op::Bin(b) => b,
    };
    let r = r.expect("a binary operator has a right operand");
    let both = common(l, r);
    Ok(match bin {
        BinOp::Add | BinOp::Sub | BinOp::Mul if both.is_float() => same(both),
        BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::IDiv | BinOp::Mod => {
            let (left, right) = (whole(l), whole(r));
            Numbers {
                left,
                right,
                ty: common(left, right),
            }
        }
        BinOp::Pow if matches!(l, Ty::Off | Ty::UOff) || matches!(r, Ty::Off | Ty::UOff) => {
            return Err(TypeError::OffsetPow);
        }
        BinOp::Div | BinOp::Pow => same(if both.is_float() { both } else { Ty::F64 }),
        BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Gt | BinOp::Le | BinOp::Ge => {
            let (left, right) = if both.is_float() {
                (both, both)
            } else if l == r {
                (l, r)
            } else {
                (whole(l), whole(r))
            };
            Numbers {
                left,
                right,
                ty: Ty::I32,
            }
        }
        BinOp::And | BinOp::Or | BinOp::Xor | BinOp::Eqv | BinOp::Imp => same(if l.is_unsigned() && r.is_unsigned() {
            if bits(r) > bits(l) { r } else { l }
        } else {
            common(whole(l), whole(r))
        }),
        BinOp::AndAlso | BinOp::OrElse => Numbers {
            left: l,
            right: r,
            ty: Ty::I32,
        },
    })
}

/// The value of an integer literal node of type `ty`, whose 64 bits are `v`.
pub(super) fn decode(v: i64, ty: Ty) -> i128 {
    if ty.is_unsigned() && bits(ty.storage()) == 64 {
        v.cast_unsigned().into()
    } else {
        v.into()
    }
}

/// The 64 bits of a value that its type holds, as an integer literal node keeps them.
#[expect(clippy::cast_possible_truncation, reason = "the low 64 bits are what is wanted")]
pub(super) fn encode(v: i128) -> i64 {
    v as i64
}

/// Whether an operator works on the bits of whole numbers.
fn on_bits(op: BinOp) -> bool {
    matches!(op, BinOp::And | BinOp::Or | BinOp::Xor | BinOp::Eqv | BinOp::Imp)
}

/// Whether the values `inner` all lie in `outer`.
pub(super) fn within(inner: (i128, i128), outer: (i128, i128)) -> bool {
    outer.0 <= inner.0 && inner.1 <= outer.1
}

/// The values `a op b` may have, for operands of these values; `None` for an operator other than `+`, `-` and `*`.
fn arithmetic_range(op: BinOp, a: (i128, i128), b: (i128, i128)) -> Option<(i128, i128)> {
    let of = |all: &[i128]| {
        let low = all.iter().copied().min().expect("some values");
        (low, all.iter().copied().max().expect("some values"))
    };
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "the three operators whose result may not fit"
    )]
    match op {
        BinOp::Add => Some((a.0.saturating_add(b.0), a.1.saturating_add(b.1))),
        BinOp::Sub => Some((a.0.saturating_sub(b.1), a.1.saturating_sub(b.0))),
        BinOp::Mul => Some(of(&[
            a.0.saturating_mul(b.0),
            a.0.saturating_mul(b.1),
            a.1.saturating_mul(b.0),
            a.1.saturating_mul(b.1),
        ])),
        _ => None,
    }
}

/// The exact value of `a op b` on two integer literals, each its bits and its type, as the bits of a literal of type `ty`;
/// `None` where the operator is left to run time, which raises the error: a result that `ty` does not hold, a division
/// by 0. So a program does the same with and without folding.
pub(super) fn fold_exact(op: BinOp, (a, lt): (i64, Ty), (b, rt): (i64, Ty), ty: Ty) -> Option<i64> {
    let (a, b) = (decode(a, lt), decode(b, rt));
    let truth = |c: bool| if c { -1 } else { 0 };
    let v = match op {
        BinOp::Add => a.checked_add(b)?,
        BinOp::Sub => a.checked_sub(b)?,
        BinOp::Mul => a.checked_mul(b)?,
        BinOp::IDiv => a.checked_div(b)?,
        BinOp::Mod => a.checked_rem(b)?,
        BinOp::Eq => truth(a == b),
        BinOp::Ne => truth(a != b),
        BinOp::Lt => truth(a < b),
        BinOp::Gt => truth(a > b),
        BinOp::Le => truth(a <= b),
        BinOp::Ge => truth(a >= b),
        // The operands are of the result's type, so these stay in it.
        BinOp::And => a & b,
        BinOp::Or => a | b,
        BinOp::Xor => a ^ b,
        BinOp::AndAlso => truth(a != 0 && b != 0),
        BinOp::OrElse => truth(a != 0 || b != 0),
        // `EQV` and `IMP` are written as `NOT` and `XOR` or `OR` ([`Checker::next_binary`]).
        BinOp::Eqv | BinOp::Imp | BinOp::Div | BinOp::Pow => return None,
    };
    within((v, v), literal::range(ty)).then(|| encode(v))
}

/// The bits of the literal `v` of type `from`, converted by the [`ConvKind::Fit`] node `to`; `None` when it does not fit.
pub(super) fn constant_fit(v: i64, from: Ty, to: &Expr) -> Option<i64> {
    let v = decode(v, from);
    within((v, v), literal::range(to.qb)).then(|| encode(v))
}

/// How deep [`Range::of`] looks into an expression.
const RANGE_DEPTH: u32 = 16;

/// What values an integer expression may have, by which a check is left out (design D4).
#[derive(Clone, Copy)]
pub(super) struct Range {
    pointer_bytes: u32,
}

impl Range {
    /// The values of an integer type; an `_OFFSET`'s are those of a pointer.
    pub(super) fn of_type(self, t: Ty) -> (i128, i128) {
        literal::range(if self.pointer_bytes != 4 {
            t
        } else if t == Ty::Off {
            Ty::I32
        } else if t == Ty::UOff {
            Ty::U32
        } else {
            t
        })
    }

    /// The values `e` may have. A check that fails gives 0, so 0 is among those of a checked part.
    fn of(self, e: &Expr) -> (i128, i128) {
        self.at(e, RANGE_DEPTH)
    }

    fn at(self, e: &Expr, depth: u32) -> (i128, i128) {
        let own = self.of_type(if e.qb.is_int() { e.qb } else { e.ty });
        if depth == 0 {
            return own;
        }
        let with_zero = |(low, high): (i128, i128)| {
            let (low, high) = (low.max(own.0), high.min(own.1));
            if low <= high { (low.min(0), high.max(0)) } else { own }
        };
        let or_own = |r: (i128, i128)| if within(r, own) { r } else { own };
        #[expect(
            clippy::wildcard_enum_match_arm,
            reason = "every other value may be any that its type holds"
        )]
        match &e.kind {
            ExprKind::Int(v) => {
                let v = decode(*v, e.ty);
                (v, v)
            }
            ExprKind::Convert { how, from } if from.ty.is_int() => match how {
                ConvKind::Widen | ConvKind::Truncate => or_own(self.at(from, depth - 1)),
                ConvKind::Fit => with_zero(self.at(from, depth - 1)),
                ConvKind::RoundEven
                | ConvKind::Nearest
                | ConvKind::Cast
                | ConvKind::Copy
                | ConvKind::FitColor
                | ConvKind::RoundFit
                | ConvKind::FloorFit
                | ConvKind::CeilFit
                | ConvKind::ChopFit
                | ConvKind::Finite => own,
            },
            ExprKind::Unary { op, operand } if operand.ty.is_int() => match op {
                UnOp::Neg => {
                    let (low, high) = self.at(operand, depth - 1);
                    or_own((-high, -low))
                }
                UnOp::Not => {
                    let (low, high) = self.at(operand, depth - 1);
                    or_own((-high - 1, -low - 1))
                }
                UnOp::Negate => (-1, 0),
            },
            ExprKind::Binary { op, checked, lhs, rhs } if lhs.ty.is_int() && rhs.ty.is_int() => {
                if op.is_comparison() || matches!(op, BinOp::AndAlso | BinOp::OrElse) {
                    return (-1, 0);
                }
                let (a, b) = (self.at(lhs, depth - 1), self.at(rhs, depth - 1));
                if let Some(r) = arithmetic_range(*op, a, b) {
                    return if *checked { with_zero(r) } else { or_own(r) };
                }
                let size = |r: (i128, i128)| r.0.abs().max(r.1.abs());
                match op {
                    // The bits of a number that is not negative are a limit.
                    BinOp::And => match (a.0 >= 0, b.0 >= 0) {
                        (true, true) => (0, a.1.min(b.1)),
                        (true, false) => (0, a.1),
                        (false, true) => (0, b.1),
                        (false, false) => own,
                    },
                    // As far from 0 as the divisor and the dividend allow, with the dividend's sign.
                    BinOp::Mod => {
                        let most = size(a).min((size(b) - 1).max(0));
                        with_zero((if a.0 < 0 { -most } else { 0 }, if a.1 > 0 { most } else { 0 }))
                    }
                    BinOp::IDiv if a.0 >= 0 && b.0 >= 0 => with_zero((0, a.1)),
                    BinOp::IDiv => with_zero((-size(a), size(a))),
                    _ => own,
                }
            }
            ExprKind::Choice { then, else_, .. } if then.ty.is_int() && else_.ty.is_int() => {
                let (a, b) = (self.at(then, depth - 1), self.at(else_, depth - 1));
                or_own((a.0.min(b.0), a.1.max(b.1)))
            }
            _ => own,
        }
    }

    /// Whether `lhs op rhs`, a value of type `ty`, needs its check: the result may not fit, the divisor may be 0, or the
    /// operands are not of the type that C++ would compute in.
    fn needs_check(self, op: BinOp, lhs: &Expr, rhs: &Expr, ty: Ty) -> bool {
        if op == BinOp::Div {
            return self.may_be_zero(rhs);
        }
        if !ty.is_int() || !matches!(op, BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::IDiv | BinOp::Mod) {
            return false;
        }
        if lhs.ty != ty || rhs.ty != ty {
            return true;
        }
        let (a, b) = (self.of(lhs), self.of(rhs));
        match arithmetic_range(op, a, b) {
            Some(r) => !within(r, self.of_type(ty)),
            None => (b.0 <= 0 && b.1 >= 0) || (b.0 < 0 && a.0 == i64::MIN.into()),
        }
    }

    /// Whether a fraction may be 0.
    fn may_be_zero(self, e: &Expr) -> bool {
        if let Some(text) = literal_text(e) {
            return text.parse::<f64>().is_ok_and(|v| v == 0.0);
        }
        match whole_inside(e) {
            Some(from) => {
                let (low, high) = self.of(from);
                low <= 0 && high >= 0
            }
            None => true,
        }
    }

    /// A limit of the size of a fraction: the least known `p` for which it is always below 2^p, infinite for one
    /// that may be infinite. A variable never is, since every store is checked.
    fn size(self, e: &Expr) -> f64 {
        self.size_at(e, RANGE_DEPTH)
    }

    fn size_at(self, e: &Expr, depth: u32) -> f64 {
        if depth == 0 {
            return f64::INFINITY;
        }
        let own = float_size(e.ty);
        let all = |of: &mut dyn Iterator<Item = &Expr>| of.map(|a| self.size_at(a, depth - 1)).fold(0.0, f64::max);
        #[expect(clippy::wildcard_enum_match_arm, reason = "every other value is one that was stored")]
        let size = match &e.kind {
            ExprKind::Float(text) => {
                text.parse::<f64>().map_or(
                    f64::INFINITY,
                    |v| {
                        if v == 0.0 { 0.0 } else { v.abs().log2().floor() + 1.0 }
                    },
                )
            }
            ExprKind::Convert { from, .. } if from.ty.is_int() => {
                let (low, high) = self.of(from);
                // One more, since the conversion may round up to the power of two.
                f64::from(i128::BITS + 1 - low.abs().max(high.abs()).leading_zeros())
            }
            ExprKind::Convert {
                how: ConvKind::Finite, ..
            } => own,
            ExprKind::Convert { from, .. } => self.size_at(from, depth - 1),
            ExprKind::Unary { operand, .. } => self.size_at(operand, depth - 1),
            ExprKind::Binary { op, lhs, rhs, .. } => match op {
                BinOp::Add | BinOp::Sub => all(&mut [&**lhs, &**rhs].into_iter()) + 1.0,
                BinOp::Mul => self.size_at(lhs, depth - 1) + self.size_at(rhs, depth - 1),
                BinOp::Div => match least_size(rhs) {
                    Some(least) => self.size_at(lhs, depth - 1) - least,
                    None => f64::INFINITY,
                },
                _ => f64::INFINITY,
            },
            ExprKind::Choice { then, else_, .. } => all(&mut [&**then, &**else_].into_iter()),
            ExprKind::Call { builtin, args } => match builtin.get().name.to_ascii_uppercase().as_str() {
                "RND" | "SIN" | "COS" | "ATN" => 1.0,
                "TIMER" => 17.0,
                "ABS" | "SQR" | "_MIN" | "_MAX" | "_CLAMP" => all(&mut args.iter().flatten()).max(1.0),
                _ => f64::INFINITY,
            },
            _ => own,
        };
        if size > own { f64::INFINITY } else { size }
    }
}

/// The power of two that every value of a float type is below.
fn float_size(t: Ty) -> f64 {
    if t == Ty::F32 {
        128.0
    } else if t == Ty::F64 {
        1024.0
    } else {
        16384.0
    }
}

/// The whole number that `e` is the conversion of.
fn whole_inside(e: &Expr) -> Option<&Expr> {
    if let ExprKind::Convert { from, .. } = &e.kind {
        if from.ty.is_int() {
            Some(from)
        } else {
            whole_inside(from)
        }
    } else {
        None
    }
}

/// A `p` for which 2^p is not above the size of a divisor: known of a literal, and of a whole number, which is at
/// least 1 once it is not 0.
fn least_size(e: &Expr) -> Option<f64> {
    if let Some(text) = literal_text(e) {
        let v = text.parse::<f64>().ok()?;
        return (v != 0.0).then(|| v.abs().log2().floor());
    }
    whole_inside(e).map(|_| 0.0)
}

/// Whether `e` is a `/`, or a sum, a difference or a product with one in it.
fn divides(e: &Expr) -> bool {
    if let ExprKind::Binary { op, lhs, rhs, .. } = &e.kind {
        *op == BinOp::Div || matches!(op, BinOp::Add | BinOp::Sub | BinOp::Mul) && (divides(lhs) || divides(rhs))
    } else if let ExprKind::Convert { from, .. } | ExprKind::Unary { operand: from, .. } = &e.kind {
        divides(from)
    } else {
        false
    }
}

/// The digits of a number written as a fraction, or of a constant that is one; a `SINGLE` is held as a conversion.
pub(super) fn literal_text(e: &Expr) -> Option<&str> {
    if let ExprKind::Float(text) = &e.kind {
        return Some(text);
    }
    if let ExprKind::Convert {
        how: ConvKind::Nearest,
        from,
    } = &e.kind
        && let ExprKind::Float(text) = &from.kind
    {
        return Some(text);
    }
    None
}

/// The whole number that a decimal text in C form (`-1.5E+3`, [`NumLit::Float`]) says, or the farthest `i128` for one far
/// beyond 64 bits; `None` for a fraction.
fn whole_of(text: &str) -> Option<i128> {
    let (minus, text) = match text.strip_prefix('-') {
        Some(t) => (true, t),
        None => (false, text),
    };
    let (digits, exponent) = text.split_once(['E', 'e']).unwrap_or((text, "0"));
    let (int, frac) = digits.split_once('.').unwrap_or((digits, ""));
    let all = format!("{int}{frac}");
    let kept = all.trim_end_matches('0');
    let kept_digits = kept.trim_start_matches('0');
    if kept_digits.is_empty() {
        return Some(0);
    }
    let far = if minus { i128::MIN } else { i128::MAX };
    let Ok(exponent) = exponent.parse::<i64>() else {
        // An exponent beyond `i64`: far beyond every type, or a fraction next to 0.
        return (!exponent.starts_with('-')).then_some(far);
    };
    let count = |s: &str| i64::try_from(s.len()).expect("a text's length");
    let shift = exponent - count(frac) + count(&all) - count(kept);
    let zeros = u32::try_from(shift).ok();
    if shift < 0 {
        return None;
    }
    let size = zeros
        .and_then(|z| 10i128.checked_pow(z))
        .and_then(|p| kept_digits.parse::<i128>().ok()?.checked_mul(p));
    Some(match size {
        Some(n) if minus => -n,
        Some(n) => n,
        None => far,
    })
}

/// Whether a `SINGLE` beside the written number `v` keeps it a `SINGLE`: a whole one that it holds exactly, a fraction in its
/// range.
#[expect(clippy::cast_possible_truncation, reason = "the SINGLE it would become")]
fn fits_single(text: &str) -> bool {
    let Ok(v) = text.parse::<f64>() else { return false };
    let single = v as f32;
    single.is_finite()
        && match whole_of(text) {
            // Up to 2^53 every whole number is exact in `f64`, and above it a SINGLE's are.
            Some(n) => f64::from(single) == v && exact_f64(n, v),
            None => single != 0.0,
        }
}

/// Whether `v` is exactly `n`.
#[expect(clippy::cast_possible_truncation, reason = "a whole number, compared after it")]
fn exact_f64(n: i128, v: f64) -> bool {
    v.abs() < 1e38 && v as i128 == n
}

impl Checker<'_> {
    /// Whether the numbers at `span` follow the edition `next`: in every file of its program but QB64pe's own.
    pub(super) fn next_numbers(&self, span: Span) -> bool {
        self.settings.next_forms && !self.own_file(span)
    }

    fn mark(&self, e: &Expr) -> Option<Mark> {
        matches!(e.kind, ExprKind::Int(_) | ExprKind::Float(_))
            .then(|| self.marks.get(&e.span).copied())
            .flatten()
    }

    /// Whether `e` is a written number ([`Mark::Written`]). What an operator gives is none, folded or not.
    pub(super) fn is_written(&self, e: &Expr) -> bool {
        self.mark(e) == Some(Mark::Written)
    }

    /// The parentheses at `span` around `inner` keep what is known of it.
    pub(super) fn mark_parens(&mut self, inner: Span, span: Span) {
        if let Some(&m) = self.marks.get(&inner) {
            self.marks.insert(span, m);
        }
    }

    pub(super) fn range(&self) -> Range {
        Range {
            pointer_bytes: self.prog.pointer_bytes(),
        }
    }

    /// A number as a program of `next` writes it (design D3).
    pub(super) fn next_number(&mut self, span: Span, negative: bool) -> R<Expr> {
        let lit = match literal::number_next(self.text(span), negative) {
            Ok(lit) => lit,
            Err(e) => return Err(self.literal_error(e, span)),
        };
        if lit.written {
            self.marks.insert(span, Mark::Written);
        }
        Ok(match lit.value {
            NumLit::Int { value, ty, qb } => Expr {
                span,
                ty,
                qb,
                kind: ExprKind::Int(value),
            },
            NumLit::Float { text, ty } => float_of(span, text, ty),
        })
    }

    /// The number an `&H`, `&O` or `&B` number writes in the edition `next`, where it is no expression: an enum
    /// member's value, a string's length. `None` for a decimal number and in the edition `qb64pe`.
    pub(super) fn next_in_base(&self, span: Span) -> Option<Result<i128, LitError>> {
        let text = self.text(span);
        if text.first() != Some(&b'&') || !self.next_numbers(span) {
            return None;
        }
        Some(literal::number_next(text, false).map(|lit| match lit.value {
            NumLit::Int { value, qb, .. } if qb.is_unsigned() => value.cast_unsigned().into(),
            NumLit::Int { value, .. } => value.into(),
            NumLit::Float { .. } => unreachable!("a number in another base is whole"),
        }))
    }

    /// `value` with one type: the storage of the type it is believed to have. A whole number that C++ holds in another type
    /// than QB64pe believes has the type C++ holds it in.
    pub(super) fn one_type(&self, e: Expr) -> Expr {
        if !(e.ty.is_numeric() && e.qb.is_numeric()) || e.qb.storage() == e.ty {
            return e;
        }
        match (e.kind, e.ty.is_int()) {
            // A constant with a type.
            (ExprKind::Int(v), _) => Expr {
                span: e.span,
                ty: e.qb.storage(),
                qb: e.qb,
                kind: ExprKind::Int(super::ops::wrap(v, e.qb.storage())),
            },
            (ExprKind::Float(text), _) => {
                let ty = if self.marks.contains_key(&e.span) {
                    Ty::F64
                } else {
                    e.qb
                };
                float_of(e.span, text, ty)
            }
            (kind, true) => Expr {
                span: e.span,
                ty: e.ty,
                qb: e.ty,
                kind,
            },
            (kind, false) => {
                let value = Expr {
                    span: e.span,
                    ty: e.ty,
                    qb: e.ty,
                    kind,
                };
                self.convert_exact(value, e.qb)
            }
        }
    }

    /// The result of a call of a built-in, whose arguments are `args`, with the type the language gives it (spec
    /// `language/builtin-functions`, "Functions that give a fraction in the edition next", "Shifts in the edition next" and
    /// "Setting a bit in the edition next").
    /// `signed`: the first argument has a signed type or is a written number.
    pub(super) fn next_result(&self, id: BuiltinId, e: Expr, signed: bool) -> Expr {
        let ExprKind::Call { args, .. } = &e.kind else {
            return self.one_type(e);
        };
        let callname = id.get().callname;
        if matches!(
            callname,
            "func__shl" | "func__shr" | "func__setbit" | "func__resetbit" | "func__togglebit"
        ) {
            return if signed {
                conv(e, Ty::I64, ConvKind::Truncate)
            } else {
                e
            };
        }
        let point = callname == "func_point" && args.get(1).is_some_and(Option::is_some);
        if point || matches!(callname, "func__mousex" | "func__mousey") || id.get().name.eq_ignore_ascii_case("ERL") {
            // libqb gives a whole number in a `double`.
            return conv(e, Ty::I64, ConvKind::RoundEven);
        }
        if e.ty == Ty::Str || !(e.ty.is_float() && e.qb.is_float()) {
            return self.one_type(e);
        }
        let to = match id.get().name.to_ascii_uppercase().as_str() {
            "TIMER" => Ty::F64,
            // `RND`, `_MOUSEX` and their kin have one type already.
            _ if e.ty == e.qb && e.ty != Ty::F80 => return e,
            _ => {
                let mut all = args.iter().flatten().map(|a| a.qb);
                if all.clone().any(|t| t == Ty::F80) {
                    Ty::F80
                } else if !args.is_empty() && args.iter().any(Option::is_some) && all.all(|t| t == Ty::F32) {
                    Ty::F32
                } else {
                    Ty::F64
                }
            }
        };
        let e = Expr { qb: e.ty, ..e };
        self.convert_exact(e, to)
    }

    /// A call of a built-in that converts its argument (spec `language/builtin-functions`, "Functions that give a whole
    /// number in the edition next" and "Conversions round once in the edition next"), as that conversion; `None` for any
    /// other. `ABS` of a whole number stays a call.
    pub(super) fn next_call(&mut self, name: &str, args: &mut [Option<Expr>], span: Span) -> Option<Expr> {
        let (to, how) = match name {
            "INT" => (Ty::I64, ConvKind::FloorFit),
            "FIX" => (Ty::I64, ConvKind::ChopFit),
            "_CEIL" => (Ty::I64, ConvKind::CeilFit),
            "_ROUND" => (Ty::I64, ConvKind::RoundFit),
            "CINT" => (Ty::I16, ConvKind::RoundFit),
            "CLNG" => (Ty::I32, ConvKind::RoundFit),
            "CSNG" => (Ty::F32, ConvKind::Finite),
            "CDBL" => (Ty::F64, ConvKind::Finite),
            "ABS" => {
                let arg = args.first_mut()?;
                *arg = arg.take().map(|a| if a.ty.is_int() { self.abs_argument(a) } else { a });
                return None;
            }
            _ => return None,
        };
        let e = args.first_mut()?.take()?;
        let e = if to.is_float() {
            self.finite(e, to)
        } else if e.ty.is_int() {
            self.fit(e, to)
        } else {
            // One test of the value is enough.
            let e = if let ExprKind::Convert {
                how: ConvKind::Finite,
                from,
            } = &e.kind
                && from.ty == e.ty
            {
                (**from).clone()
            } else {
                e
            };
            conv(e, to, how)
        };
        Some(Expr { span, ..e })
    }

    /// The argument of `ABS` of a whole number, in the type of the result. The least `_INTEGER64` has no positive
    /// counterpart: `ABS` takes the negated value where that may be it, and the check of the negation raises error 6.
    fn abs_argument(&mut self, e: Expr) -> Expr {
        let to = whole(e.qb);
        if to == Ty::I64 && self.range().of(&e).0 == i64::MIN.into() {
            return self.next_prefix(UnOp::Neg, e.span, e);
        }
        self.fit(e, to)
    }

    /// The type `e` counts as beside a value of type `other`, or alone (design D3): its own, and for a written number the
    /// other's. A `SINGLE` turns into a `DOUBLE` for a number it does not hold.
    fn type_beside(&self, e: &Expr, other: Option<Ty>, bit_op: bool) -> Ty {
        if !self.is_written(e) {
            return e.qb;
        }
        let whole_value = self.whole_value(e);
        if let Some(t) = other.filter(|t| t.is_float()) {
            let single = if let ExprKind::Float(text) = &e.kind {
                fits_single(text)
            } else {
                whole_value.is_some_and(|v| fits_single(&v.to_string()))
            };
            return if t == Ty::F32 && !single { Ty::F64 } else { t };
        }
        match (whole_value, other) {
            (Some(v), Some(t)) if bit_op && t.is_unsigned() && within((v, v), literal::range(t)) => t,
            // A number written as a fraction stands alone as one: `1E3 / 7`, `PRINT 2.0`.
            (Some(_), None) if e.ty.is_float() => Ty::F64,
            (Some(v), _) if within((v, v), literal::range(Ty::I64)) => Ty::I64,
            (Some(v), _) if within((v, v), literal::range(Ty::U64)) => Ty::U64,
            _ => Ty::F64,
        }
    }

    /// The types two operands count as ([`Self::type_beside`]).
    pub(super) fn types_of(&self, op: BinOp, l: &Expr, r: &Expr) -> (Ty, Ty) {
        let bit_op = on_bits(op);
        let beside = |e: &Expr| (!self.is_written(e)).then_some(e.qb);
        (
            self.type_beside(l, beside(r), bit_op),
            self.type_beside(r, beside(l), bit_op),
        )
    }

    /// The type in which the values of `_IIF`, `_MIN`, `_MAX` and `_CLAMP` are compared and given: the one an operator gives.
    pub(super) fn common_type(&self, values: &[&Expr]) -> Ty {
        let typed = values
            .iter()
            .filter(|e| !self.is_written(e))
            .map(|e| e.qb)
            .reduce(common);
        // One value that is no written number keeps its fraction's type.
        values
            .iter()
            .map(|e| self.type_beside(e, typed, false))
            .reduce(common)
            .map(|t| if t.is_int() { whole(t) } else { t })
            .expect("at least one value")
    }

    /// `e` as a value of the type [`Self::common_type`] gives.
    pub(super) fn as_common(&self, e: Expr, to: Ty) -> Expr {
        if to.is_int() && e.ty.is_int() {
            self.fit(e, to)
        } else {
            self.as_operand(e, to)
        }
    }

    /// The whole number that an integer literal, or a fraction written as `1E3`, says.
    fn whole_value(&self, e: &Expr) -> Option<i128> {
        if let ExprKind::Int(v) = e.kind {
            Some(decode(v, e.ty))
        } else if let ExprKind::Float(text) = &e.kind
            && self.is_written(e)
        {
            whole_of(text)
        } else {
            None
        }
    }

    /// The whole number that a fraction written in the program is, or a constant that is one: `1E3`, `CDBL(5)`. One with a
    /// type is the value that the type has for it: 16777216 for `16777217!`.
    #[expect(clippy::cast_possible_truncation, reason = "the SINGLE it is, and a whole number")]
    #[expect(clippy::cast_precision_loss, reason = "the nearest value of the type")]
    fn whole_literal(&self, e: &Expr) -> Option<i128> {
        let single = e.ty == Ty::F32;
        let v = if let Some(text) = literal_text(e) {
            if self.is_written(e) || e.ty == Ty::F80 {
                return whole_of(text);
            }
            let v = text.parse::<f64>().ok()?;
            if single { f64::from(v as f32) } else { v }
        } else if let ExprKind::Convert { from, .. } = &e.kind
            && let ExprKind::Int(v) = from.kind
            && e.ty.is_float()
        {
            let v = decode(v, from.ty);
            if e.ty == Ty::F80 {
                return Some(v);
            }
            if single { f64::from(v as f32) } else { v as f64 }
        } else {
            return None;
        };
        (v.fract() == 0.0).then_some(v as i128)
    }

    /// `e` as a value of type `to`, for an operator: a written number as one of that type; any other converted, a whole
    /// number to its low bits, which are its value wherever [`next_typing`] asks for it but in the operators on bits.
    pub(super) fn as_operand(&self, e: Expr, to: Ty) -> Expr {
        if self.is_written(&e) {
            match (&e.kind, to.is_float()) {
                (ExprKind::Float(text), true) => return float_of(e.span, text.clone(), to),
                (_, false) => {
                    let any = (literal::range(Ty::I64).0, literal::range(Ty::U64).1);
                    if let Some(v) = self.whole_value(&e).filter(|&v| within((v, v), any)) {
                        return int_of(e.span, v, to);
                    }
                }
                _ => {}
            }
        }
        let held = to.storage();
        let e = if e.ty.is_float() && to.is_int() {
            conv(e, Ty::I64, ConvKind::RoundEven)
        } else {
            e
        };
        Expr {
            qb: to,
            ..self.convert_exact(e, held)
        }
    }

    /// An operand of an arithmetic operator: as [`Self::as_operand`], and a signed whole number that cannot be negative
    /// as an unsigned one beside another, so that no check is needed for the two signs.
    fn as_whole(&self, e: Expr, to: Ty, result: Ty) -> Expr {
        let positive = result == Ty::U64 && to == Ty::I64 && e.ty.is_int() && self.range().of(&e).0 >= 0;
        self.as_operand(e, if positive { Ty::U64 } else { to })
    }

    /// `lhs op rhs`, whose operands are converted: folded when both are literals and the result fits, else with the check
    /// that it needs.
    fn next_op(&self, op: BinOp, span: Span, lhs: Expr, rhs: Expr, ty: Ty) -> Expr {
        let held = ty.storage();
        if let (ExprKind::Int(a), ExprKind::Int(b), true) = (&lhs.kind, &rhs.kind, self.settings.fold)
            && let Some(v) = fold_exact(op, (*a, lhs.ty), (*b, rhs.ty), ty)
        {
            return Expr {
                span,
                ty: held,
                qb: ty,
                kind: ExprKind::Int(v),
            };
        }
        let checked = self.range().needs_check(op, &lhs, &rhs, ty);
        Expr {
            span,
            ty: held,
            qb: ty,
            kind: ExprKind::Binary {
                op,
                checked,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
            },
        }
    }

    /// `NOT e`, of a value of type `ty`: the bits of an unsigned type and no others, or all 64.
    fn complement(&self, span: Span, e: Expr, ty: Ty) -> Expr {
        if ty.is_unsigned() {
            let all = int_of(span, literal::range(ty).1, ty);
            return self.next_op(BinOp::Xor, span, e, all, ty);
        }
        let kind = if let (ExprKind::Int(v), true) = (&e.kind, self.settings.fold) {
            ExprKind::Int(!v)
        } else {
            ExprKind::Unary {
                op: UnOp::Not,
                operand: Box::new(e),
            }
        };
        Expr { span, ty, qb: ty, kind }
    }

    /// The operation `op` on two numbers, as [`Checker::binary_of`] is for the edition `qb64pe`.
    pub(super) fn next_binary(&mut self, op: BinOp, span: Span, lhs: Expr, rhs: Expr) -> R<Expr> {
        let (lhs, rhs) = if on_bits(op) {
            (self.next_whole(lhs, Taker::Bits), self.next_whole(rhs, Taker::Bits))
        } else {
            (lhs, rhs)
        };
        let (l, r) = self.types_of(op, &lhs, &rhs);
        let Ok(t) = next_typing(Op::Bin(op), l, Some(r)) else {
            return Err(self.error(span, "`^` cannot be used with an `_OFFSET`"));
        };
        if t.ty.is_int() && matches!(op, BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::IDiv | BinOp::Mod) {
            let lhs = self.next_whole(lhs, Taker::Slot);
            let rhs = self.next_whole(rhs, Taker::Slot);
            let lhs = self.as_whole(lhs, t.left, t.ty);
            let rhs = self.as_whole(rhs, t.right, t.ty);
            return Ok(self.next_op(op, span, lhs, rhs, t.ty));
        }
        let (mut lhs, mut rhs) = (self.as_operand(lhs, t.left), self.as_operand(rhs, t.right));
        if op.is_comparison() || matches!(op, BinOp::AndAlso | BinOp::OrElse) {
            (lhs, rhs) = (self.used(lhs), self.used(rhs));
        }
        #[expect(clippy::wildcard_enum_match_arm, reason = "every other operator is written as it is")]
        Ok(match op {
            BinOp::Eqv | BinOp::Imp => {
                let not = self.complement(lhs.span, lhs, t.ty);
                let op = if op == BinOp::Eqv { BinOp::Xor } else { BinOp::Or };
                self.next_op(op, span, not, rhs, t.ty)
            }
            // `pow2` computes in `long double`.
            BinOp::Pow => {
                let power = self.next_op(op, span, lhs, rhs, Ty::F80);
                self.convert_exact(power, t.ty)
            }
            _ => self.next_op(op, span, lhs, rhs, t.ty),
        })
    }

    /// The operation `op` on a number, as [`Checker::prefix`] is for the edition `qb64pe`.
    pub(super) fn next_prefix(&mut self, op: UnOp, span: Span, e: Expr) -> Expr {
        if op == UnOp::Neg && self.is_written(&e) {
            // The minus is part of the number.
            let negated = if let ExprKind::Float(text) = &e.kind {
                let text = match text.strip_prefix('-') {
                    Some(t) => t.to_string(),
                    None => format!("-{text}"),
                };
                Some(float_of(span, text, Ty::F64))
            } else {
                self.whole_value(&e)
                    .map(|v| -v)
                    .filter(|&v| within((v, v), literal::range(Ty::I64)))
                    .map(|v| int_of(span, v, literal::whole_type(v)))
            };
            if let Some(e) = negated {
                self.marks.insert(span, Mark::Written);
                return e;
            }
        }
        let e = if op == UnOp::Not {
            self.next_whole(e, Taker::Bits)
        } else {
            e
        };
        let own = self.type_beside(&e, None, false);
        let t = next_typing(Op::Un(op), own, None).unwrap_or_else(|e| unreachable!("a unary operator: {e:?}"));
        let mut e = self.as_operand(e, t.left);
        if op == UnOp::Negate {
            e = self.used(e);
        }
        match op {
            UnOp::Neg if t.ty.is_int() => {
                let least = within(self.range().of(&e), (i128::from(i64::MIN) + 1, i64::MAX.into()));
                if least && !matches!(e.kind, ExprKind::Int(_)) {
                    let e = self.as_operand(e, Ty::I64);
                    return Expr {
                        span,
                        ty: Ty::I64,
                        qb: Ty::I64,
                        kind: ExprKind::Unary {
                            op,
                            operand: Box::new(e),
                        },
                    };
                }
                let zero = int_of(span, 0, Ty::I64);
                self.next_op(BinOp::Sub, span, zero, e, Ty::I64)
            }
            UnOp::Not => self.complement(span, e, t.ty),
            UnOp::Neg | UnOp::Negate => {
                let folds = self.settings.fold && op == UnOp::Negate;
                let kind = if let (ExprKind::Int(v), true) = (&e.kind, folds) {
                    ExprKind::Int(if *v == 0 { -1 } else { 0 })
                } else {
                    ExprKind::Unary {
                        op,
                        operand: Box::new(e),
                    }
                };
                Expr {
                    span,
                    ty: t.ty,
                    qb: t.ty,
                    kind,
                }
            }
        }
    }

    /// `e` stored in a place of the number type `to`, written at `target` when it is an assignment's (design D3 to D5):
    /// exact, or error 6 when the program runs. A written number that does not fit, and a color in a signed type, are
    /// compile errors; the check goes on as if they fitted.
    pub(super) fn next_store(&mut self, e: Expr, to: Ty, target: Option<Span>) -> Expr {
        // An item of a list literal is given as its own target.
        let target = target.filter(|&t| t != e.span);
        if to.is_float() {
            self.too_large(&e, to);
            return self.finite(e, to);
        }
        let known = if self.is_written(&e) {
            self.whole_value(&e)
        } else {
            self.whole_literal(&e)
        };
        if let Some(v) = known {
            if !within((v, v), self.range().of_type(to)) {
                self.does_not_fit(e.span, v, to);
            }
            return int_of(e.span, v, to);
        }
        if to.is_signed() && bits(to) <= 32 && self.is_color(&e) {
            let shown = show_bytes(self.text(e.span));
            let place = match target {
                Some(t) => format!("declare `{}`", show_bytes(self.text(t))),
                None => "declare what takes it".to_string(),
            };
            let holds = self.prog.a_type_name(to);
            let _ = self.error(
                e.span,
                format!("`{shown}` is a 32-bit color, which {holds} does not hold: {place} `AS _UNSIGNED LONG` (the edition `next`)"),
            );
        }
        let e = self.next_whole(e, target.map_or(Taker::Slot, Taker::Target));
        self.fit(e, to)
    }

    /// `e` where a whole number is needed: an error for a value that may be a fraction (design D5), whatever it is when
    /// the program runs. The check goes on as if it were rounded.
    pub(super) fn next_whole(&mut self, e: Expr, taker: Taker) -> Expr {
        if !e.ty.is_float() {
            return e;
        }
        if let Some(v) = self.whole_literal(&e) {
            let ty = literal::whole_type(v);
            if !within((v, v), literal::range(ty)) {
                self.does_not_fit(e.span, v, Ty::I64);
            }
            return int_of(e.span, v, ty);
        }
        self.fraction(&e, taker);
        conv(e, Ty::I64, ConvKind::RoundEven)
    }

    /// The error of the value `e`, which may be a fraction, where `taker` needs a whole number.
    fn fraction(&mut self, e: &Expr, taker: Taker) -> Failed {
        let mut value = e;
        while let ExprKind::Convert { from, .. } = &value.kind {
            value = from;
        }
        let is = if literal_text(e).is_some() { "is" } else { "may be" };
        // `CLNG` cannot stand in a `CONST`.
        let round = if self.in_next_const { "_ROUND" } else { "CLNG" };
        let convert = format!("`{round}(…)`, `INT(…)` or `FIX(…)`");
        if taker == Taker::Bits {
            let how = self.bits_hint(value, &convert);
            let msg = format!("this operator works on the bits of whole numbers and this {is} a fraction: {how}");
            return self.error(e.span, format!("{msg} (the edition `next`)"));
        }
        let (what, else_) = match taker {
            Taker::Target(t) => (
                format!(
                    "`{}` holds whole numbers and this {is} a fraction",
                    show_bytes(self.text(t))
                ),
                "declare it `AS DOUBLE`, ",
            ),
            Taker::For => (
                format!(
                    "a `FOR` with a whole-number counter starts at and steps by whole numbers, and this {is} a fraction"
                ),
                "count in a `DOUBLE`, ",
            ),
            Taker::Slot | Taker::Bits => (format!("a whole number is needed here and this {is} a fraction"), ""),
        };
        let divided = divides(value);
        let how = if let ExprKind::Call { builtin, args } = &value.kind
            && builtin.get().name.eq_ignore_ascii_case("VAL")
            && let Some(Some(text)) = args.first()
        {
            let text = show_bytes(self.text(text.span));
            format!("write `CLNG(…)`, which rounds, or `VAL({text}, LONG)`, which drops the fraction")
        } else if divided || taker == Taker::For {
            format!("divide with `\\`, or write {convert}")
        } else {
            format!("or write {convert}")
        };
        // `or` needs a choice before it.
        let how = if else_.is_empty() {
            how.strip_prefix("or ").unwrap_or(&how)
        } else {
            &how
        };
        self.error(e.span, format!("{what}: {else_}{how} (the edition `next`)"))
    }

    /// What to write in place of the fraction `value` as an operand of an operator on bits: the bit itself for a power
    /// of 2, and a comparison for any other.
    fn bits_hint(&self, value: &Expr, convert: &str) -> String {
        if let ExprKind::Binary {
            op: BinOp::Pow,
            lhs,
            rhs,
            ..
        } = &value.kind
            && let (Some(base), Some(bit)) = (whole_inside(lhs), whole_inside(rhs))
        {
            return if let ExprKind::Int(2) = base.kind {
                format!("write `_SHL(1, {})`", show_bytes(self.text(bit.span)))
            } else {
                format!("write {convert}; a power of 2 is `_SHL(1, n)`")
            };
        }
        let shown = show_bytes(self.text(value.span));
        format!("compare it, as in `{shown} <> 0`, or write {convert}")
    }

    /// The error of a number written in the program that is beyond the float type `to` it is stored in.
    #[expect(clippy::cast_possible_truncation, reason = "the SINGLE it would become")]
    fn too_large(&mut self, e: &Expr, to: Ty) {
        let Some(v) = literal_text(e).and_then(|t| t.parse::<f64>().ok()) else {
            return;
        };
        let most = if to == Ty::F32 && (v as f32).is_infinite() {
            "3.402823E+38"
        } else if to == Ty::F64 && v.is_infinite() {
            "1.797693134862315D+308"
        } else {
            return;
        };
        let (shown, holds) = (show_bytes(self.text(e.span)), self.prog.a_type_name(to));
        let msg = format!("`{shown}` does not fit {holds}, which holds up to {most} (the edition `next`)");
        let _ = self.error(e.span, msg);
    }

    /// `e` as a value of the float type `to` that is used: with a check when it may be infinite there (spec
    /// `language/numeric-semantics`, "No infinite result in the edition next").
    pub(super) fn finite(&self, e: Expr, to: Ty) -> Expr {
        let e = if self.is_written(&e) || e.ty.is_int() {
            self.as_operand(e, to)
        } else {
            e
        };
        // Rounding to a narrower type may reach the next power of two.
        let most = float_size(to) - if e.ty == to { 0.0 } else { 1.0 };
        if self.range().size(&e) > most {
            conv(e, to, ConvKind::Finite)
        } else {
            self.convert_exact(e, to)
        }
    }

    /// A value that is printed, compared or passed in its own type: [`Self::finite`] for a fraction of the edition `next`,
    /// any other as it is.
    pub(super) fn used(&self, e: Expr) -> Expr {
        let ty = e.ty;
        if ty.is_float() && self.next_numbers(e.span) {
            self.finite(e, ty)
        } else {
            e
        }
    }

    /// -1 when `e` is not 0, as `IF` takes a condition, and 0 when it is.
    pub(super) fn is_true(&mut self, e: Expr) -> Expr {
        let not = self.next_prefix(UnOp::Negate, e.span, e);
        self.next_prefix(UnOp::Negate, not.span, not)
    }

    /// The first value of a `FOR`, stored in the counter's type `to`, or its step.
    pub(super) fn for_value(&mut self, e: Expr, to: Ty) -> Expr {
        let e = if to.is_int() { self.next_whole(e, Taker::For) } else { e };
        self.next_store(e, to, None)
    }

    /// The limit of a `FOR` that counts in `temp`. That of an integer counter keeps its value and its type, a fraction
    /// too: the loop compares by value (design D7).
    pub(super) fn for_limit(&mut self, e: Expr, temp: Ty) -> Expr {
        if temp.is_float() {
            return self.next_store(e, temp, None);
        }
        let known = self.whole_value(&e).or_else(|| self.whole_literal(&e));
        if let Some(v) = known {
            let ty = if within((v, v), self.range().of_type(temp)) {
                temp
            } else {
                literal::whole_type(v)
            };
            if within((v, v), literal::range(ty)) {
                return int_of(e.span, v, ty);
            }
        }
        self.used(e)
    }

    /// `e`, a whole number, as one of type `to`, with a check when its value may not fit.
    pub(super) fn fit(&self, e: Expr, to: Ty) -> Expr {
        let held = to.storage();
        if within(self.range().of(&e), self.range().of_type(to)) {
            return Expr {
                qb: to,
                ..self.convert_exact(e, held)
            };
        }
        Expr {
            qb: to,
            ..conv(e, held, ConvKind::Fit)
        }
    }

    /// An argument for a slot of a built-in that takes a color, of the type `to` of 32 bits: any value that a `LONG` or an
    /// `_UNSIGNED LONG` holds.
    pub(super) fn color_argument(&mut self, e: Expr, to: Ty) -> Expr {
        let e = self.next_whole(e, Taker::Slot);
        let colors = (literal::range(Ty::I32).0, literal::range(Ty::U32).1);
        if within(self.range().of(&e), colors) {
            self.convert_exact(e, to)
        } else {
            conv(e, to, ConvKind::FitColor)
        }
    }

    /// Whether `e` is a color of 32 bits: what `_RGB32` and its kin give, or a constant of the color file.
    fn is_color(&self, e: &Expr) -> bool {
        if let ExprKind::Call { builtin, .. } = &e.kind {
            return ["_RGB32", "_RGBA32", "_HSB32", "_HSBA32"]
                .iter()
                .any(|n| builtin.get().name.eq_ignore_ascii_case(n));
        }
        self.mark(e) == Some(Mark::Color)
    }

    /// The error of the written number `v` at `span`, which the type `to` does not hold.
    pub(super) fn does_not_fit(&mut self, span: Span, v: i128, to: Ty) -> Failed {
        let shown = show_bytes(self.text(span));
        let (low, high) = self.range().of_type(to);
        let holds = self.prog.a_type_name(to);
        let unsigned = if to.is_signed() {
            super::places::unsigned_of(to).filter(|&u| within((v, v), self.range().of_type(u)))
        } else {
            None
        };
        let hint = match unsigned {
            Some(u) => format!("; `AS {}` holds it", self.prog.type_name(u)),
            None => String::new(),
        };
        self.error(
            span,
            format!("`{shown}` does not fit {holds}, which holds {low} to {high}{hint} (the edition `next`)"),
        )
    }
}

/// A literal of the number `text` says, of the float type `ty`.
pub(super) fn float_of(span: Span, text: String, ty: Ty) -> Expr {
    let held = if ty == Ty::F32 { Ty::F64 } else { ty };
    let e = Expr {
        span,
        ty: held,
        qb: held,
        kind: ExprKind::Float(text),
    };
    // C++ writes a SINGLE literal as a `double`.
    if ty == Ty::F32 {
        conv(e, ty, ConvKind::Nearest)
    } else {
        e
    }
}

/// A literal of the whole number `v`, of the integer type `ty`: its low bits when `ty` does not hold it.
pub(super) fn int_of(span: Span, v: i128, ty: Ty) -> Expr {
    let held = ty.storage();
    Expr {
        span,
        ty: held,
        qb: ty,
        kind: ExprKind::Int(super::ops::wrap(encode(v), held)),
    }
}

#[cfg(test)]
mod tests {
    //! The table of the operators for every pair of types, exact folding, and what a written number says.

    use super::*;

    const INTS: [Ty; 12] = [
        Ty::I8,
        Ty::U8,
        Ty::I16,
        Ty::U16,
        Ty::I32,
        Ty::U32,
        Ty::I64,
        Ty::U64,
        Ty::Off,
        Ty::UOff,
        Ty::Bit { width: 3, signed: true },
        Ty::Bit {
            width: 40,
            signed: false,
        },
    ];
    const FLOATS: [Ty; 3] = [Ty::F32, Ty::F64, Ty::F80];

    /// The result type of `l op r`.
    fn ty(op: BinOp, l: Ty, r: Ty) -> Ty {
        next_typing(Op::Bin(op), l, Some(r)).unwrap().ty
    }

    /// Whether every value of `t` is one of `_INTEGER64`.
    fn fits_64(t: Ty) -> bool {
        !matches!(t, Ty::U64 | Ty::UOff)
    }

    #[test]
    fn whole_numbers_compute_in_64_bits() {
        for l in INTS {
            for r in INTS {
                let want = if fits_64(l) && fits_64(r) { Ty::I64 } else { Ty::U64 };
                for op in [BinOp::Add, BinOp::Sub, BinOp::Mul, BinOp::IDiv, BinOp::Mod] {
                    let t = next_typing(Op::Bin(op), l, Some(r)).unwrap();
                    assert_eq!(t.ty, want, "{l:?} {op:?} {r:?}");
                    // An operand keeps its sign, so that its value is the true one.
                    assert_eq!(t.left, if fits_64(l) { Ty::I64 } else { Ty::U64 }, "{l:?} {op:?} {r:?}");
                    assert_eq!(
                        t.right,
                        if fits_64(r) { Ty::I64 } else { Ty::U64 },
                        "{l:?} {op:?} {r:?}"
                    );
                }
                assert_eq!(ty(BinOp::Div, l, r), Ty::F64, "{l:?} / {r:?}");
            }
        }
    }

    #[test]
    fn a_fraction_gives_the_type_of_the_rule() {
        for l in INTS.into_iter().chain(FLOATS) {
            for r in INTS.into_iter().chain(FLOATS) {
                if l.is_int() && r.is_int() {
                    continue;
                }
                let want = if l == Ty::F80 || r == Ty::F80 {
                    Ty::F80
                } else if l == Ty::F32 && r == Ty::F32 {
                    Ty::F32
                } else {
                    Ty::F64
                };
                for op in [BinOp::Add, BinOp::Sub, BinOp::Mul, BinOp::Div] {
                    let t = next_typing(Op::Bin(op), l, Some(r)).unwrap();
                    assert_eq!((t.left, t.right, t.ty), (want, want, want), "{l:?} {op:?} {r:?}");
                }
                let t = next_typing(Op::Bin(BinOp::Lt), l, Some(r)).unwrap();
                assert_eq!((t.left, t.right, t.ty), (want, want, Ty::I32), "{l:?} < {r:?}");
                let offset = |t: Ty| matches!(t, Ty::Off | Ty::UOff);
                if !offset(l) && !offset(r) {
                    assert_eq!(ty(BinOp::Pow, l, r), want, "{l:?} ^ {r:?}");
                }
            }
        }
    }

    #[test]
    fn a_power_is_a_double_and_takes_no_offset() {
        for l in INTS {
            for r in INTS {
                let got = next_typing(Op::Bin(BinOp::Pow), l, Some(r));
                if matches!(l, Ty::Off | Ty::UOff) || matches!(r, Ty::Off | Ty::UOff) {
                    assert_eq!(got, Err(TypeError::OffsetPow), "{l:?} ^ {r:?}");
                } else {
                    assert_eq!(got.unwrap().ty, Ty::F64, "{l:?} ^ {r:?}");
                }
            }
        }
    }

    #[test]
    fn whole_numbers_compare_by_value() {
        for l in INTS {
            for r in INTS {
                let t = next_typing(Op::Bin(BinOp::Eq), l, Some(r)).unwrap();
                assert_eq!(t.ty, Ty::I32);
                // Each operand's type holds all its values.
                for (own, taken) in [(l, t.left), (r, t.right)] {
                    assert!(within(literal::range(own), literal::range(taken)), "{l:?} = {r:?}");
                }
            }
        }
    }

    #[test]
    fn bits_keep_an_unsigned_type() {
        for l in INTS {
            for r in INTS {
                let want = if l.is_unsigned() && r.is_unsigned() {
                    if bits(r) > bits(l) { r } else { l }
                } else if fits_64(l) && fits_64(r) {
                    Ty::I64
                } else {
                    Ty::U64
                };
                for op in [BinOp::And, BinOp::Or, BinOp::Xor, BinOp::Eqv, BinOp::Imp] {
                    let t = next_typing(Op::Bin(op), l, Some(r)).unwrap();
                    assert_eq!((t.left, t.right, t.ty), (want, want, want), "{l:?} {op:?} {r:?}");
                }
            }
        }
    }

    #[test]
    fn unary_operators() {
        let un = |op, t| next_typing(Op::Un(op), t, None).unwrap().ty;
        for t in INTS {
            assert_eq!(un(UnOp::Neg, t), Ty::I64, "-{t:?}");
            assert_eq!(un(UnOp::Not, t), if t.is_unsigned() { t } else { Ty::I64 }, "NOT {t:?}");
            assert_eq!(un(UnOp::Negate, t), Ty::I32, "_NEGATE {t:?}");
        }
        for t in FLOATS {
            assert_eq!(un(UnOp::Neg, t), t, "-{t:?}");
        }
    }

    #[test]
    fn folding_gives_the_true_value_or_none() {
        let i = |v: i64| (v, Ty::I64);
        let u = |v: u64| (v.cast_signed(), Ty::U64);
        assert_eq!(fold_exact(BinOp::Mul, i(300), i(300), Ty::I64), Some(90000));
        assert_eq!(fold_exact(BinOp::Add, i(i64::MAX), i(1), Ty::I64), None);
        assert_eq!(fold_exact(BinOp::IDiv, i(i64::MIN), i(-1), Ty::I64), None);
        assert_eq!(fold_exact(BinOp::Mod, i(i64::MIN), i(-1), Ty::I64), Some(0));
        assert_eq!(fold_exact(BinOp::Mod, i(1), i(0), Ty::I64), None);
        assert_eq!(fold_exact(BinOp::Sub, u(5), i(3), Ty::U64), Some(2));
        assert_eq!(fold_exact(BinOp::Sub, u(5), i(6), Ty::U64), None);
        assert_eq!(fold_exact(BinOp::Lt, i(-2), u(u64::MAX), Ty::I32), Some(-1));
        assert_eq!(fold_exact(BinOp::Add, u(u64::MAX - 1), i(1), Ty::U64), Some(-1));
    }

    #[test]
    fn whole_numbers_in_decimal_text() {
        assert_eq!(whole_of("1.0E+3"), Some(1000));
        assert_eq!(whole_of("-1.5E+1"), Some(-15));
        assert_eq!(whole_of("2.5E+0"), None);
        assert_eq!(whole_of("1.0E-2"), None);
        assert_eq!(whole_of("100.0E-2"), Some(1));
        assert_eq!(whole_of("0.0E+0"), Some(0));
        assert_eq!(whole_of("9007199254740993.0E+0"), Some(9_007_199_254_740_993));
        assert_eq!(whole_of("1.0E+300"), Some(i128::MAX));
        assert_eq!(whole_of("-1.0E+99999999999999999999"), Some(i128::MIN));
        assert_eq!(whole_of("1.0E-99999999999999999999"), None);
    }

    #[test]
    fn what_a_single_keeps() {
        assert!(fits_single("2.1E+0"));
        assert!(fits_single("16777216"));
        assert!(!fits_single("16777217"));
        assert!(!fits_single("1.0E+300"));
        assert!(!fits_single("1.5E-300"));
        assert!(fits_single("0.0E+0"));
        assert!(!fits_single("9007199254740993"));
    }
}
