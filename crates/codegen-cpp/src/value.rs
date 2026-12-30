//! Values: expressions and the arguments of procedure calls.

use crate::Emitter;
use crate::decl::{dim_slot, is_qbs, lock_slot};
use crate::names::{bare, c_string, c_type, int_const, proc_name};
use qb64rust_ir::{Arg, ArrayRef, BinOp, Conv, Expr, ExprKind, MemberId, Place, ProcId, Storage, Ty, UnOp, VarId};

/// `_CAST` from a float to an integer type, as x86-64's conversions give it for a variable (`verification\v62_h1`), in
/// C++ whose result is defined for every value: the 32-bit conversion (`cvttsd2si`) with -2147483648 out of range and
/// for NaN, the narrow types its low bits; `_UNSIGNED LONG` the low bits of the 64-bit one, whose "integer indefinite"
/// is -2^63; `_UNSIGNED _INTEGER64` the 64-bit conversion `a` of the value OR, where `a` is negative, that `b` of the
/// value less 2^63. Written into `global.txt` by a program that has such a `_CAST` (D-047).
const CAST_HELPERS: &str = "static inline int32 qbr_cast_f_i32(long double x){\n\
return (x>-2147483649.0L&&x<2147483648.0L)?(int32)x:(int32)(-2147483647-1);\n}\n\
static inline int64 qbr_cast_f_i64(long double x){\n\
return (x>=-9223372036854775808.0L&&x<9223372036854775808.0L)?(int64)x:(int64)(-9223372036854775807ll-1);\n}\n\
static inline uint64 qbr_cast_f_u64(long double x){\n\
int64 a=qbr_cast_f_i64(x);\nint64 b=qbr_cast_f_i64(x-9223372036854775808.0L);\n\
return (uint64)a|((uint64)b&(a<0?~0ull:0ull));\n}\n";

/// Written into a program that passes an element of a resizable array `BYREF` (OpenSpec change `next-declarations`,
/// design D6).
pub(crate) const LENT_RUNTIME: &str = include_str!("lent_rt.h");

/// Written into a program of the edition `next` that has a whole number which may not fit (OpenSpec change
/// `next-numbers`, design D4).
pub(crate) const NUM_RUNTIME: &str = include_str!("num_rt.h");

/// C++'s comparison operator for `op`.
fn comparison(op: BinOp) -> &'static str {
    #[expect(clippy::wildcard_enum_match_arm, reason = "the callers have a comparison")]
    match op {
        BinOp::Eq => "==",
        BinOp::Ne => "!=",
        BinOp::Lt => "<",
        BinOp::Gt => ">",
        BinOp::Le => "<=",
        BinOp::Ge => ">=",
        _ => unreachable!("{op:?} is no comparison"),
    }
}

/// The helper of `num_rt.h` for a checked operator.
fn checked_helper(op: BinOp) -> &'static str {
    match op {
        BinOp::Add => "num_add",
        BinOp::Sub => "num_sub",
        BinOp::Mul => "num_mul",
        BinOp::IDiv => "num_idiv",
        BinOp::Mod => "num_mod",
        BinOp::Div => "num_div",
        BinOp::Pow
        | BinOp::Eq
        | BinOp::Ne
        | BinOp::Lt
        | BinOp::Gt
        | BinOp::Le
        | BinOp::Ge
        | BinOp::And
        | BinOp::Or
        | BinOp::Xor
        | BinOp::Eqv
        | BinOp::Imp
        | BinOp::AndAlso
        | BinOp::OrElse => unreachable!("{op:?} is never checked"),
    }
}

impl Emitter<'_> {
    /// Each place that a call of `proc` lends, with the array that may be resized it is an element of, or lies in one of: an
    /// argument passed by reference that the procedure does not copy on entry.
    fn lent<'a>(&self, proc: ProcId, args: &'a [Arg]) -> Vec<(&'a Place, VarId)> {
        let q = self.p.proc(proc);
        if !self.p.lends || q.external.is_some() {
            return Vec::new();
        }
        let shared = args.iter().zip(&q.params).filter(|(_, v)| !q.copied.contains(v));
        shared
            .filter_map(|(a, _)| {
                let array = a.element_of().filter(|&v| {
                    let var = self.p.var(v);
                    var.sizing.lends(matches!(var.storage, Storage::Param(_)))
                })?;
                match a {
                    Arg::Ref(place) => Some((place, array)),
                    Arg::Array(ArrayRef::Member { base, .. }) => Some((&**base, array)),
                    Arg::Item(_) | Arg::Temp(..) | Arg::Value(_) | Arg::Array(ArrayRef::Var(_)) | Arg::Null => None,
                }
            })
            .collect()
    }

    /// Notes what a call lends, before its arguments are written: [`Self::lending`] writes each loan once, where the
    /// place is found, so that a later argument cannot resize the array either.
    pub(crate) fn note_lent(&mut self, proc: ProcId, args: &[Arg]) {
        for (place, array) in self.lent(proc, args) {
            self.lent_places.insert(std::ptr::from_ref(place), array);
        }
    }

    /// `text`, a C expression that finds `place`, with the loan of its array before it when the call lends it.
    pub(crate) fn lending(&mut self, place: &Place, text: String) -> String {
        match self.lent_places.remove(&std::ptr::from_ref(place)) {
            Some(array) => format!("(qbr_lend({}),{text})", self.name(array)),
            None => text,
        }
    }

    /// Arguments of a call of `proc`: a place's own pointer (cast to the parameter's type when the place has the same
    /// width and the other signedness, as the old compiler passes it), a string temporary as it is, a numeric copy
    /// in a new `passN`, or a whole array's descriptor. With them, what stores the items passed back after the call
    /// (design D8 of `lists-and-maps`), to run after it in order.
    /// Not for a library procedure: its calls are `library_call`'s.
    pub(crate) fn args(&mut self, proc: ProcId, args: &[Arg]) -> (String, Vec<String>) {
        let params = self.p.proc(proc).params.clone();
        let outer = std::mem::take(&mut self.item_backs);
        let parts: Vec<String> = args.iter().zip(params).map(|(a, param)| self.arg(a, param)).collect();
        let mut backs = std::mem::replace(&mut self.item_backs, outer);
        let lent = self.lent(proc, args).len();
        if lent > 0 {
            backs.insert(0, format!("qbr_lent_end({lent})"));
        }
        (parts.join(","), backs)
    }

    /// One argument of a call, to parameter `param`.
    pub(crate) fn arg(&mut self, a: &Arg, param: VarId) -> String {
        let text = self.arg_text(a, param);
        match a {
            Arg::Ref(place) => self.lending(place, text),
            Arg::Array(ArrayRef::Member { base, .. }) => self.lending(base, text),
            Arg::Item(_) | Arg::Temp(..) | Arg::Value(_) | Arg::Array(ArrayRef::Var(_)) | Arg::Null => text,
        }
    }

    /// [`Self::arg`] without the loan of its array.
    fn arg_text(&mut self, a: &Arg, param: VarId) -> String {
        if let Some(held) = self.held_arg(a) {
            return self.copied_arg(param, held);
        }
        match a {
            // A list or map: its own pointer, or a copy made for the call (design D8 of `lists-and-maps`).
            Arg::Ref(place) if matches!(self.p.place_ty(place), qb64rust_ir::collection_types!()) => {
                self.keeping(place.in_record(), |e| e.coll_ptr(place))
            }
            Arg::Temp(v, _) if matches!(v.ty, qb64rust_ir::collection_types!()) => self.coll_temp(v),
            // A copy of a reference: the parameter's own place, which holds a count until the call is over (design
            // D7 of `ref-type`).
            Arg::Temp(v, _) if crate::refs::is_ref(v.ty) => {
                self.pass += 1;
                let n = format!("pass{}", self.pass);
                self.pass_decls.push(format!("qbr_ref *{n}=NULL;\n"));
                self.item_backs.push(format!("qbr_ref_set(&{n},NULL)"));
                format!("(qbr_ref_set(&{n},{}),&{n})", self.value(v))
            }
            Arg::Item(place) => self.item_arg(place, param, true),
            // A record item in parentheses: a copy that is not stored back.
            Arg::Temp(v, _) if matches!(v.ty, Ty::User(_)) => {
                let ExprKind::Load(place) = &v.kind else {
                    unreachable!("a record argument in parentheses is an item")
                };
                self.item_arg(place, param, false)
            }
            Arg::Ref(place) => {
                let (from, to) = (self.p.place_ty(place), self.p.var(param).ty);
                let r = self.place_ref(place);
                if from == to || is_qbs(to) {
                    r
                } else {
                    format!("({}*)({r})", c_type(to))
                }
            }
            // One in an item is copied: the procedure may remove the item, or change its parameter.
            Arg::Temp(v, _) if is_qbs(v.ty) && crate::refs::in_item(v) => self.value_kept(v),
            Arg::Temp(v, _) if is_qbs(v.ty) => self.value(v),
            // To a parameter in conventional memory: a slot there, as the old compiler's `passN` (design D2 of
            // `qbasic-testcases`; its C++ of `verification\v61_p4`).
            Arg::Temp(v, made) if self.p.var(param).conventional => {
                let n = self.cmem_slot(v.ty, *made);
                format!("&(*{n}={})", self.value(v))
            }
            Arg::Temp(v, _) => {
                self.pass += 1;
                let n = format!("pass{}", self.pass);
                self.pass_decls.push(format!("{} {n};\n", c_type(v.ty)));
                format!("&({n}={})", self.value(v))
            }
            Arg::Array(ArrayRef::Var(a)) => self.name(*a),
            // One in an item is copied in and back: the procedure may add to the list and so move its items, or
            // remove the item.
            Arg::Array(ArrayRef::Member { base, member }) if base.has_item() => self.item_array_arg(base, *member),
            // A dynamic member array is passed as its descriptor: a `REDIM` or `ERASE` in the procedure
            // changes the member (design D4 of `m3-typefields`).
            Arg::Array(ArrayRef::Member { base, member }) if self.dynamic_member(base, *member).is_some() => {
                let (id, m) = self.dynamic_member(base, *member).expect("a dynamic member array");
                let slot = self.keeping(base.in_record(), |e| e.dyn_slot(base, *member));
                format!("{}({slot})", crate::owner::dyn_fn(id, m, "desc"))
            }
            Arg::Array(ArrayRef::Member { base, member }) => self.member_array_arg(base, *member),
            // To a `BYVAL` parameter of a library procedure: the converted value with no cast, or `NULL`
            // (design D3 of `m3-declare-library`).
            Arg::Value(v) => self.value(crate::library::byval_value(v)),
            Arg::Null => "NULL".to_string(),
        }
    }

    /// A whole member array as an array argument (design D8 of `m2-defxxx-common-arrays`; measured,
    /// `verification\v24_x315`): a descriptor made for the call, of a static array that is allocated, with the
    /// member's bounds, over the bytes of the member array. It is a `passN` of the body that makes the call,
    /// its bounds written where it is declared; the argument sets its block, which finds the place the array is
    /// part of once. In the procedure an `ERASE` of it clears and a `REDIM` raises error 10, as for any static
    /// array passed.
    pub(crate) fn member_array_arg(&mut self, base: &Place, member: MemberId) -> String {
        let first = self.keeping(base.in_record(), |e| e.member_array_at(base, member));
        self.member_array_desc(base, member, &first)
    }

    /// The descriptor of [`Self::member_array_arg`] over the block `first`, a C expression.
    pub(crate) fn member_array_desc(&mut self, base: &Place, member: MemberId, first: &str) -> String {
        let dims = self.member_dims(base, member);
        let n = dims.len();
        // The block, an unused slot, the flags (allocated, static), an unused slot; four slots per dimension;
        // the slot of the `_MEM` lock, which nothing reads of a static array.
        let mut slots = vec!["0".to_string(); lock_slot(n) + 1];
        slots[2] = "1+2".to_string();
        for (k, (lower, count, multiplier)) in dims.into_iter().enumerate() {
            let s = dim_slot(n, k);
            slots[s] = int_const(lower, Ty::I64);
            slots[s + 1] = count.to_string();
            slots[s + 2] = multiplier.to_string();
        }
        self.pass += 1;
        let name = format!("pass{}", self.pass);
        self.pass_decls
            .push(format!("ptrszint {name}[{}]={{{}}};\n", slots.len(), slots.join(",")));
        format!("({name}[0]=(ptrszint)({first}),{name})")
    }

    /// `LBOUND` or `UBOUND` of a member array: its member's bound, a constant; the place it is part of is not
    /// found (measured, `verification\v24_x311`). A dimension outside 1 to the number of dimensions raises
    /// error 9 and gives 0, as libqb's `func_lbound` does.
    fn member_bound(&mut self, upper: bool, base: &Place, member: MemberId, dim: Option<&Expr>) -> String {
        let bounds: Vec<String> = self
            .p
            .member_of(base, member)
            .bounds
            .iter()
            .map(|&(lower, high)| int_const(if upper { high } else { lower }, Ty::I64))
            .collect();
        let outside = "(error(9),(int64)0)".to_string();
        let nth = |d: i64| {
            let bound = usize::try_from(d)
                .ok()
                .and_then(|d| d.checked_sub(1))
                .and_then(|k| bounds.get(k));
            bound.map_or(outside.clone(), |b| format!("((int64){b})"))
        };
        match dim.map(|d| (&d.kind, d)) {
            None => nth(1),
            Some((ExprKind::Int(d), _)) => nth(*d),
            // The dimension is evaluated once, into a `passN`.
            Some((_, d)) => {
                let value = self.value(d);
                self.pass += 1;
                let name = format!("pass{}", self.pass);
                self.pass_decls.push(format!("int32 {name};\n"));
                let mut text = format!("(({name}=({value})),");
                for (k, b) in bounds.iter().enumerate() {
                    text.push_str(&format!("{name}=={}?(int64){b}:", k + 1));
                }
                text.push_str(&outside);
                text.push(')');
                text
            }
        }
    }

    /// A value's text for a place the old compiler puts between parentheses or commas itself, where the two
    /// texts are compared token by token (a part of a choice, an argument of a call written with a template
    /// argument): without the parentheses this emitter writes around an operation or a conversion ([`bare`]). A
    /// choice keeps its own, which the old compiler writes too.
    pub(crate) fn inner(&mut self, v: &Expr) -> String {
        let text = self.value(v);
        // A choice keeps its parentheses, and so does a node with holds, whose comma expression would otherwise
        // become two arguments (`order.rs`).
        if matches!(v.kind, ExprKind::Choice { .. }) || text.starts_with("(seq") {
            return text;
        }
        bare(&text).to_string()
    }

    /// A value as C++: its temporary when the group it is a part of holds it, else the node with the holds of its
    /// own group (OpenSpec change `eval-order-left-to-right`, `order.rs`).
    pub(crate) fn value(&mut self, v: &Expr) -> String {
        if let Some(held) = self.held_expr(v) {
            return held;
        }
        if let ExprKind::CallProc { proc, args } = &v.kind {
            self.note_lent(*proc, args);
        }
        // A call that does something is not made while an error is pending, in a file with `TRYCATCH` on (design D6 of
        // `try-catch`): its result is then the empty value, which the statement drops.
        if self.abandons() && !matches!(v.ty, Ty::User(_)) && crate::order::acts(self.p, v) {
            let parts = crate::order::expr_parts(self.order_ctx(), v);
            let holds = self.hold_parts(&parts, true);
            let call = self.node(v);
            self.release_holds(&parts);
            let none = if crate::decl::is_qbs(v.ty) {
                "qbs_new(0,1)".to_string()
            } else {
                format!("({})0", c_type(v.ty))
            };
            return crate::order::sequenced(&holds, format!("(is_error_pending()?{none}:{call})"));
        }
        let parts = crate::order::expr_group(self.order_ctx(), v);
        self.with_holds(&parts, |e| e.node(v))
    }

    /// [`Self::value`] of the node itself.
    fn node(&mut self, v: &Expr) -> String {
        match &v.kind {
            ExprKind::Int(i) => int_const(*i, v.ty),
            ExprKind::Float(t) => {
                let suffix = if v.ty == Ty::F80 { "L" } else { "" };
                if t.starts_with('-') {
                    format!("({t}{suffix})")
                } else {
                    format!("{t}{suffix}")
                }
            }
            ExprKind::Str(s) => format!("qbs_new_txt_len({},{})", c_string(s), s.len()),
            ExprKind::Load(place) => self.load_place(place),
            // libqb's functions take the descriptor, the dimension and the number of dimensions.
            ExprKind::Bound {
                upper,
                array: ArrayRef::Var(array),
                dim,
            } => {
                let f = if *upper { "func_ubound" } else { "func_lbound" };
                let d = dim.as_deref().map_or("1".to_string(), |d| self.value(d));
                let n = crate::decl::dim_count(self.p.var(*array));
                format!("((int64){f}({},{d},{n}))", self.name(*array))
            }
            // Of a dynamic member array: the place it is part of is found, and its descriptor gives the bounds
            // (design D4 of `m3-typefields`; measured, `verification\v35_x59`).
            ExprKind::Bound {
                upper,
                array: ArrayRef::Member { base, member },
                dim,
            } if self.dynamic_member(base, *member).is_some() => {
                let (id, m) = self.dynamic_member(base, *member).expect("a dynamic member array");
                let slot = self.dyn_slot(base, *member);
                let d = dim.as_deref().map_or("1".to_string(), |d| self.value(d));
                format!(
                    "({}(*(ptrszint**){slot},{},{d}))",
                    crate::owner::dyn_fn(id, m, "bound"),
                    u8::from(*upper)
                )
            }
            ExprKind::Bound {
                upper,
                array: ArrayRef::Member { base, member },
                dim,
            } => self.member_bound(*upper, base, *member, dim.as_deref()),
            ExprKind::Address { word, of } => self.cmem_address(*word, of),
            // The array of `_UCHARPOS`, as a graphics `GET` passes its array.
            ExprKind::Block { array, index } => self.block(*array, index),
            // Blocks and addresses of references (design D3 and D6 of `m3-mem`, `mem.rs`).
            ExprKind::MemOf {
                of,
                element,
                lock_slot0,
            } => {
                let block = self.mem_of(of, *element);
                if *lock_slot0 {
                    // The old compiler reads the lock from slot 0 here (`DIVERGENCES-QB64PE.md` D-016).
                    format!("(qbr_diverged(16),{block})")
                } else {
                    block
                }
            }
            ExprKind::MemRead { block, offset, of } => self.mem_read(block, offset, *of),
            ExprKind::AddressOf(of) => self.address_of(of),
            ExprKind::ArrayBytes(array) => self.len_whole(*array),
            // The descriptor's flags: bit 1 is set while the array is allocated.
            ExprKind::Allocated(array) => format!("((int32)((({})[2]&1)?-1:0))", self.name(*array)),
            ExprKind::MemAt { offset, size } => {
                format!("func__mem_at_offset({},{})", self.value(offset), self.value(size))
            }
            ExprKind::Convert { how, from } => {
                let x = self.value(from);
                // A temporary string of its own, its text copied now (`qbs_set` into a new temporary).
                if *how == Conv::Copy {
                    return format!("qbs_set(qbs_new(0,1),{x})");
                }
                // `_CAST` from a float to an integer type: what x86-64 gives a variable (`studies\39` row 16,
                // `DIVERGENCES-QB64PE.md` D-047), where the old compiler's C++ cast is undefined out of range and g++
                // folds a constant to another value (`verification\v62_h2`, `v49_x18`).
                let cast = match v.ty {
                    Ty::I8 | Ty::U8 | Ty::I16 | Ty::U16 | Ty::I32 | Ty::Enum(_) => Some("qbr_cast_f_i32"),
                    Ty::U32 | Ty::I64 | Ty::Off => Some("qbr_cast_f_i64"),
                    Ty::U64 | Ty::UOff => Some("qbr_cast_f_u64"),
                    Ty::F32
                    | Ty::F64
                    | Ty::F80
                    | Ty::Bit { .. }
                    | Ty::Str
                    | Ty::FixedStr(_)
                    | Ty::User(_)
                    | qb64rust_ir::collection_types!()
                    | qb64rust_ir::ref_types!() => None,
                };
                let float = matches!(from.ty, Ty::F32 | Ty::F64 | Ty::F80);
                match (how, v.ty, cast) {
                    (Conv::Fit, ty, _) => {
                        self.nums = true;
                        if let Ty::Bit { .. } = v.qb {
                            let (low, high) = qb64rust_ir::int_range(v.qb);
                            #[expect(clippy::cast_possible_truncation, reason = "kept as its 64 bits")]
                            let bound = |n: i128| int_const(n as i64, ty);
                            format!("num_fit_in<{}>({x},{},{})", c_type(ty), bound(low), bound(high))
                        } else {
                            format!("num_fit<{}>({x})", c_type(ty))
                        }
                    }
                    (Conv::FitColor, ty, _) => {
                        self.nums = true;
                        format!("num_fit_color<{}>({x})", c_type(ty))
                    }
                    (Conv::RoundFit | Conv::FloorFit | Conv::CeilFit | Conv::ChopFit, ty, _) => {
                        self.nums = true;
                        let rounded = if *how == Conv::RoundFit {
                            "std::nearbyint"
                        } else if *how == Conv::FloorFit {
                            "std::floor"
                        } else if *how == Conv::CeilFit {
                            "std::ceil"
                        } else {
                            "std::trunc"
                        };
                        format!("num_whole<{}>({rounded}({x}))", c_type(ty))
                    }
                    (Conv::Finite, ty, _) => {
                        self.nums = true;
                        format!("num_finite<{}>({x})", c_type(ty))
                    }
                    (Conv::RoundEven, Ty::I32, _) => format!("qbr_float_to_long({x})"),
                    (Conv::RoundEven, _, _) => format!("qbr({x})"),
                    (Conv::Cast, _, Some(helper)) if float => {
                        if !self.func_decls.iter().any(|d| d == CAST_HELPERS) {
                            self.func_decls.push(CAST_HELPERS.to_string());
                        }
                        format!("(({})({helper}({x})))", c_type(v.ty))
                    }
                    _ => format!("(({})({x}))", c_type(v.ty)),
                }
            }
            ExprKind::Binary {
                op,
                checked: true,
                lhs,
                rhs,
            } => {
                self.nums = true;
                let (a, b) = (self.value(lhs), self.value(rhs));
                format!("{}<{}>({a},{b})", checked_helper(*op), c_type(v.ty))
            }
            // A signed and an unsigned whole number, which C++ would compare as two unsigned ones.
            ExprKind::Binary { op, lhs, rhs, .. }
                if op.is_comparison()
                    && lhs.ty.is_int()
                    && rhs.ty.is_int()
                    && lhs.ty.is_unsigned() != rhs.ty.is_unsigned()
                    && lhs.ty != rhs.ty =>
            {
                self.nums = true;
                let (a, b) = (self.value(lhs), self.value(rhs));
                format!("(-(num_cmp({a},{b}){}0))", comparison(*op))
            }
            ExprKind::Binary { op, lhs, rhs, .. } => {
                let (a, b) = (self.value(lhs), self.value(rhs));
                // As the old compiler writes them (`studies\02` §1.4); comparisons turn C's 1 into -1. `/` is followed
                // by a space: `*a/*b` would open a comment.
                match op {
                    BinOp::Add => format!("({a}+{b})"),
                    BinOp::Sub => format!("({a}-{b})"),
                    BinOp::Mul => format!("({a}*{b})"),
                    BinOp::Div => format!("({a}/ {b})"),
                    BinOp::Eq => format!("(-({a}=={b}))"),
                    BinOp::Ne => format!("(-({a}!={b}))"),
                    BinOp::Lt => format!("(-({a}<{b}))"),
                    BinOp::Gt => format!("(-({a}>{b}))"),
                    BinOp::Le => format!("(-({a}<={b}))"),
                    BinOp::Ge => format!("(-({a}>={b}))"),
                    BinOp::And => format!("({a}&{b})"),
                    BinOp::Or => format!("({a}|{b})"),
                    BinOp::Xor => format!("({a}^{b})"),
                    // `~a^b`: the left operand is complemented in its own type (`sema`'s `left_operand`).
                    BinOp::Eqv => format!("((~({a}))^{b})"),
                    BinOp::Imp => format!("((~({a}))|{b})"),
                    BinOp::AndAlso => format!("(-({a}&&{b}))"),
                    BinOp::OrElse => format!("(-({a}||{b}))"),
                    BinOp::IDiv => format!("qb_safe_idiv({a},{b})"),
                    BinOp::Mod => format!("qb_safe_mod({a},{b})"),
                    BinOp::Pow => format!("{}({a},{b})", self.quickbasic_call("pow2")),
                }
            }
            ExprKind::EnumLookup { id, op, arg } => self.enum_lookup(*id, *op, arg),
            ExprKind::Text { op, text, at } => self.text_op(*op, text, at.as_deref()),
            ExprKind::CollOp { place, op, args } => self.coll_op_value(v.ty, place, *op, args),
            ExprKind::ListLit { .. } => self.coll_value(v),
            ExprKind::Nothing => "((qbr_ref*)NULL)".to_string(),
            ExprKind::New { id, fields } => self.new_ref(*id, fields),
            // Whether the two refer to the same record; C's 1 turned into -1.
            ExprKind::RefCompare { op, lhs, rhs } => {
                let c = if *op == BinOp::Eq { "==" } else { "!=" };
                format!("(-({}{c}{}))", self.value(lhs), self.value(rhs))
            }
            ExprKind::Record(from) => format!("qbr_ref_some({})", self.value(from)),
            ExprKind::Unary { op, operand } => {
                let x = self.value(operand);
                match op {
                    UnOp::Neg => format!("(-({x}))"),
                    UnOp::Not => format!("(~({x}))"),
                    UnOp::Negate => format!("(-(!({x})))"),
                }
            }
            ExprKind::Concat(a, b) => format!("qbs_add({},{})", self.value(a), self.value(b)),
            ExprKind::StrCompare { op, lhs, rhs } => {
                let f = match op {
                    BinOp::Eq => "qbs_equal",
                    BinOp::Ne => "qbs_notequal",
                    BinOp::Lt => "qbs_lessthan",
                    BinOp::Gt => "qbs_greaterthan",
                    BinOp::Le => "qbs_lessorequal",
                    BinOp::Ge => "qbs_greaterorequal",
                    BinOp::Add
                    | BinOp::Sub
                    | BinOp::Mul
                    | BinOp::Div
                    | BinOp::And
                    | BinOp::Or
                    | BinOp::Xor
                    | BinOp::Eqv
                    | BinOp::Imp
                    | BinOp::AndAlso
                    | BinOp::OrElse
                    | BinOp::IDiv
                    | BinOp::Mod
                    | BinOp::Pow => unreachable!("a string comparison with {op:?}"),
                };
                format!("{f}({},{})", self.value(lhs), self.value(rhs))
            }
            // `_IIF`, as the old compiler writes it (`qb64pe.bas` 20737): C++ evaluates the condition and then one
            // part, and converts it to the common type of the two.
            ExprKind::Choice { condition, then, else_ } => {
                let (c, a, b) = (self.inner(condition), self.inner(then), self.inner(else_));
                format!("(({c})?({a}):({b}))")
            }
            ExprKind::Call { builtin: id, args } => {
                let call = self.call(*id, args, v.ty, v.qb);
                self.trace_filled(args, v.ty, call)
            }
            ExprKind::CallProc { proc, args } if self.p.proc(*proc).external.is_some() => {
                if self.trace.is_some() {
                    let what = crate::trace::library_what(self.p, *proc);
                    self.trace_untraced_after(&what, None);
                }
                self.library_call(*proc, args)
            }
            ExprKind::CallProc { proc, args } => {
                let (a, backs) = self.args(*proc, args);
                self.trace_call(*proc, args);
                if let Some(c) = &mut self.call_trace {
                    c.called = true;
                }
                let mut call = format!("{}({a})", proc_name(self.p.proc(*proc)));
                if let Ty::Ref { nothing, .. } = v.ty {
                    // The record's count is the statement's. Error 91 for a FUNCTION that gave no record (spec
                    // `language/shared-records`, "A failed read of a reference").
                    call = self.ref_temp(&call);
                    if !nothing {
                        call = format!("qbr_ref_some({call})");
                    }
                }
                if backs.is_empty() {
                    call
                } else {
                    // An item passed: the result is held while the items are stored back.
                    self.pass += 1;
                    let r = format!("pass{}", self.pass);
                    // A record result is the block the FUNCTION made (`store_result` in `stmt.rs`).
                    let ty = if matches!(v.ty, Ty::User(_)) {
                        "void*".to_string()
                    } else {
                        c_type(v.ty).to_string()
                    };
                    self.pass_decls.push(format!("{ty} {r};\n"));
                    format!("({r}={call},{},{r})", backs.join(","))
                }
            }
        }
    }
}
