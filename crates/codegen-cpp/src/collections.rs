//! Lists and maps (OpenSpec change `lists-and-maps`, design D12): the helper `collections_rt.h`, an item kind for
//! each item type a program uses, and the life of a list or map variable. A program with no list or map type gets
//! none of it, so its C++ is as before.

use crate::Emitter;
use crate::names::{c_type, type_word};
use qb64rust_ir::{AllocMode, CollOp, Expr, ExprKind, Facts, MemberId, Place, Program, Ty, VarId, numeric_types};
use std::collections::BTreeSet;
use std::fmt::Write as _;

/// The helper, C++ that goes into `global.txt` before the item kinds.
const RUNTIME: &str = include_str!("collections_rt.h");

/// The name of the item kind of type `t`, a `qbr_kind` of the helper. An enum's value is a `LONG`'s.
pub(crate) fn kind_name(t: Ty) -> String {
    match t {
        Ty::List(id) => format!("qbr_kind_list{}", id.0),
        Ty::Map(id) => format!("qbr_kind_map{}", id.0),
        Ty::User(id) => format!("qbr_kind_udt{}", id.0),
        Ty::Ref { id, .. } => format!("qbr_kind_ref{}", id.0),
        Ty::Nothing => unreachable!("{}", qb64rust_ir::NOTHING_UNREACHABLE),
        t @ (numeric_types!() | Ty::Str | Ty::FixedStr(_) | Ty::Enum(_)) => {
            format!("qbr_kind_{}", type_word(t).to_ascii_lowercase())
        }
    }
}

/// A new empty list or map of type `t`, as a C expression.
pub(crate) fn new_of(p: &Program, t: Ty) -> String {
    match t {
        Ty::List(id) => format!("qbr_list_new(&{})", kind_name(p.lists[id.0 as usize])),
        Ty::Map(id) => {
            let (k, v) = p.maps[id.0 as usize];
            format!("qbr_map_new(&{},&{})", kind_name(k), kind_name(v))
        }
        numeric_types!() | Ty::Str | Ty::FixedStr(_) | Ty::Enum(_) | Ty::User(_) | qb64rust_ir::ref_types!() => {
            unreachable!("a new list or map of {t:?}")
        }
    }
}

/// The helper's word for a list or a map, in the names of its functions.
fn word(t: Ty) -> &'static str {
    match t {
        Ty::List(_) => "list",
        Ty::Map(_) => "map",
        numeric_types!() | Ty::Str | Ty::FixedStr(_) | Ty::Enum(_) | Ty::User(_) | qb64rust_ir::ref_types!() => {
            unreachable!("a list or map function of {t:?}")
        }
    }
}

/// The making of the list or map variable `n` of type `t`, empty, once per lifetime of its pointer.
pub(crate) fn alloc(p: &Program, t: Ty, n: &str) -> String {
    format!("if(!{n}){n}={};\n", new_of(p, t))
}

/// The call of the helper's function `what` (`clear`, `free`) on the list or map variable `n` of type `t`.
pub(crate) fn call(t: Ty, what: &str, n: &str) -> String {
    format!("qbr_{}_{what}({n});\n", word(t))
}

impl Emitter<'_> {
    /// A whole list or map value, as a `qbr_list*` or `qbr_map*` expression: a place's own (design D3 of
    /// `lists-and-maps`). The use copies it where a copy is needed.
    pub(crate) fn coll_value(&mut self, v: &Expr) -> String {
        match &v.kind {
            ExprKind::Load(place) => self.coll_ptr(place),
            // A new list in a `passN` of its own, emptied and filled anew each time it runs (design D16): a comma
            // expression, so the values are found in order.
            ExprKind::ListLit { items, .. } => {
                let n = self.coll_pass(v.ty);
                let item_ty = self.p.item_ty(v.ty);
                let mut parts = vec![format!("qbr_list_reset(&{n},&{})", kind_name(item_ty))];
                for e in items {
                    let add = match self.item_at(e) {
                        Some(at) => format!("qbr_list_add({n},{at})"),
                        None => format!("qbr_list_add_v<{}>({n},{})", c_type(item_ty), self.value(e)),
                    };
                    parts.push(add);
                }
                parts.push(n);
                format!("({})", parts.join(","))
            }
            // `map.Keys` and `map.Values`.
            ExprKind::CollOp { place, op, args } => self.coll_op_value(v.ty, place, *op, args),
            // A FUNCTION's result (design D10): a new list or map, held in a `passN` until the code runs again.
            ExprKind::CallProc { .. } => {
                let n = self.coll_pass(v.ty);
                format!("qbr_{}_own(&{n},{})", word(v.ty), self.value(v))
            }
            ExprKind::Int(_)
            | ExprKind::Float(_)
            | ExprKind::Str(_)
            | ExprKind::Bound { .. }
            | ExprKind::Address { .. }
            | ExprKind::Block { .. }
            | ExprKind::Convert { .. }
            | ExprKind::Binary { .. }
            | ExprKind::Unary { .. }
            | ExprKind::Concat(..)
            | ExprKind::EnumLookup { .. }
            | ExprKind::Text { .. }
            | ExprKind::StrCompare { .. }
            | ExprKind::Choice { .. }
            | ExprKind::Call { .. }
            | ExprKind::MemOf { .. }
            | ExprKind::MemAt { .. }
            | ExprKind::AddressOf(_)
            | ExprKind::MemRead { .. }
            | ExprKind::ArrayBytes(_)
            | ExprKind::Allocated(_)
            | ExprKind::Nothing
            | ExprKind::New { .. }
            | ExprKind::RefCompare { .. }
            | ExprKind::Record(_) => {
                unreachable!("a list or map value of {:?} (`check::collections`)", v.kind)
            }
        }
    }

    /// The address of a value of a record, list or map type stored as an item (the value of `Add` and `Insert`, an
    /// item of a literal), as a `const char*` expression that the helper copies the item from: a record place's
    /// bytes, or the slot of a `qbr_list*` or `qbr_map*`. `None` for a value of any other type, which is passed as
    /// the item's C++ type.
    fn item_at(&mut self, e: &Expr) -> Option<String> {
        match (e.ty, &e.kind) {
            (Ty::User(_), ExprKind::Load(place)) => Some(format!("(const char*){}", self.bytes_of(place))),
            (Ty::User(_), _) => unreachable!("a record item that is no place (`check::collections`)"),
            (Ty::List(_) | Ty::Map(_), _) => Some(format!("qbr_slot({})", self.coll_value(e))),
            (numeric_types!() | Ty::Str | Ty::FixedStr(_) | Ty::Enum(_) | qb64rust_ir::ref_types!(), _) => None,
        }
    }

    /// A `passN` of the body that holds a list or map of type `t`, made at its first use and held until the code
    /// that uses it runs again. A procedure frees it when it is left. The main module's is `static`, since a handler
    /// enters `QBMAIN` again and its declarations with it, and lasts the whole run. One that holds references is
    /// freed as the operation ends, so that it keeps no record alive.
    fn coll_pass(&mut self, t: Ty) -> String {
        self.pass += 1;
        let n = format!("pass{}", self.pass);
        if self.k == 0 {
            self.pass_decls.push(format!("static {} {n}=NULL;\n", c_type(t)));
        } else {
            self.pass_decls.push(format!("{} {n}=NULL;\n", c_type(t)));
            self.pass_frees.push(call(t, "free", &n));
        }
        if crate::refs::holds(self.p, t) {
            self.ref_colls
                .push(format!("{}{n}=NULL;", call(t, "free", &n).trim_end()));
        }
        n
    }

    /// A copy of a list or map value for a call (design D8 of `lists-and-maps`), in a `passN` ([`Self::coll_pass`]).
    /// A literal is already a list of its own. A copy its group holds (`order.rs`) is made already.
    pub(crate) fn coll_temp(&mut self, v: &Expr) -> String {
        if let Some(held) = self.held_expr(v) {
            return held;
        }
        if let ExprKind::ListLit { .. } | ExprKind::CallProc { .. } = v.kind {
            return self.coll_value(v);
        }
        let n = self.coll_pass(v.ty);
        let from = self.coll_value(v);
        format!("qbr_{}_temp(&{n},{from})", word(v.ty))
    }

    /// [`Self::coll_temp`] of the list or map in `place`.
    pub(crate) fn coll_copied(&mut self, place: &Place) -> String {
        let ty = self.p.place_ty(place);
        let n = self.coll_pass(ty);
        let from = self.keeping(place.in_record(), |e| e.coll_ptr(place));
        format!("qbr_{}_temp(&{n},{from})", word(ty))
    }

    /// An item passed by reference to `param` (design D8 of `lists-and-maps`; spec `language/collections`, "An item
    /// as an argument"): its keys held in temporaries, a copy of it in a `passN` block, and that block as the
    /// parameter's pointer. What stores the copy back through the same keys after the call, and frees the block, goes
    /// to `item_backs`. A missing index or key raises error 9 before the call (the copy is the zero item, and the
    /// procedure returns at once with the error pending) or after it (nothing is stored). Not `back`: an item in
    /// parentheses, whose copy is only freed.
    pub(crate) fn item_arg(&mut self, place: &Place, param: VarId, back: bool) -> String {
        let ty = self.p.place_ty(place);
        let kind = kind_name(ty);
        let mut own = Vec::new();
        let mut parts = self.hold_each(place.indexes(), back, &mut own);
        self.pass += 1;
        let slot = format!("pass{}", self.pass);
        self.pass_decls.push(format!("char *{slot};\n"));
        let from = self.bytes_of(place);
        parts.push(format!("{slot}=qbr_item_dup(&{kind},(const char*)({from}))"));
        let to = if back {
            let to = self.bytes_of(place);
            format!("is_error_pending()?NULL:qbr_item_to((const char*)({to}))")
        } else {
            "NULL".to_string()
        };
        self.item_backs.push(format!("qbr_item_back(&{kind},{to},{slot})"));
        for e in own {
            self.release_expr(e);
        }
        parts.push(match ty {
            Ty::User(_) => format!("(void*){slot}"),
            Ty::Str | Ty::List(_) | Ty::Map(_) => format!("*({}*){slot}", c_type(ty)),
            numeric_types!() | Ty::FixedStr(_) | Ty::Enum(_) | qb64rust_ir::ref_types!() => {
                format!("({}*){slot}", c_type(self.p.var(param).ty))
            }
        });
        format!("({})", parts.join(","))
    }

    /// A whole member array of an item passed to an array parameter (spec `language/collections`, "An item as an
    /// argument"): [`Self::item_arg`] for its elements. The keys on the way are held in temporaries, a copy of the
    /// elements goes into a `passN` block, and the descriptor of [`Self::member_array_desc`] stands over that block.
    /// What stores the elements back through the same keys after the call, and frees the block, goes to
    /// `item_backs`. With a missing index or key the copy is of the zero item, and nothing is stored back.
    ///
    /// A `_DYNAMIC` member array is copied with its descriptor, which the procedure gets, so that a `REDIM` there
    /// is stored back too.
    pub(crate) fn item_array_arg(&mut self, base: &Place, member: MemberId) -> String {
        if let Some((id, i)) = self.dynamic_member(base, member) {
            let f = |what: &str| crate::owner::dyn_fn(id, i, what);
            let mut own = Vec::new();
            let mut parts = self.hold_each(base.indexes(), true, &mut own);
            self.pass += 1;
            let slot = format!("pass{}", self.pass);
            self.pass_decls.push(format!("ptrszint *{slot}=NULL;\n"));
            let from = self.dyn_slot(base, member);
            parts.push(format!("{}(&{slot},(ptrszint**)({from}))", f("set")));
            let to = self.dyn_slot(base, member);
            let to = format!("is_error_pending()?NULL:qbr_item_to((const char*)({to}))");
            self.item_backs
                .push(format!("qbr_dyn_back({},(ptrszint**)({to}),&{slot})", f("free")));
            for e in own {
                self.release_expr(e);
            }
            parts.push(format!("{}((char*)&{slot})", f("desc")));
            return format!("({})", parts.join(","));
        }
        let m = self.p.member_of(base, member);
        let (ty, count) = (m.ty, m.count());
        let size = self.ty_size(ty);
        // The elements are made, copied and freed by their kind; those that are only bytes have none.
        let kind = if ty == Ty::Str || self.has_life(ty) {
            format!("&{}", kind_name(ty))
        } else {
            "NULL".to_string()
        };
        let mut own = Vec::new();
        let mut parts = self.hold_each(base.indexes(), true, &mut own);
        self.pass += 1;
        let slot = format!("pass{}", self.pass);
        self.pass_decls.push(format!("char *{slot};\n"));
        let from = self.member_array_at(base, member);
        parts.push(format!(
            "{slot}=qbr_items_dup({kind},{count},{size},(const char*)({from}))"
        ));
        let to = self.member_array_at(base, member);
        let to = format!("is_error_pending()?NULL:qbr_item_to((const char*)({to}))");
        self.item_backs
            .push(format!("qbr_items_back({kind},{count},{size},{to},{slot})"));
        for e in own {
            self.release_expr(e);
        }
        parts.push(self.member_array_desc(base, member, &slot));
        format!("({})", parts.join(","))
    }

    /// `to = from` of two lists or maps of one type: a copy of every item (spec `language/collections`, "A list and
    /// a map are values"). A list assigned to itself is left as it is.
    /// An item of a map as the target adds its key (spec `language/collections`, "A map of lists"); the value is
    /// found first, so a key is added only when it is found without an error.
    ///
    /// A list in an item or an element, which a FUNCTION may remove: the way is held and checked, then the value is
    /// found, then the place, as a single value's (`stmt.rs`, `store_item`).
    pub(crate) fn coll_assign(&mut self, place: &Place, value: &Expr, out: &mut Vec<String>) {
        // In the edition `next` the keys come first there too (design D4 of `next-evaluation-order`).
        let map_item = crate::place::map_item(self.p, place).is_some();
        if map_item && self.place_before(place, value) {
            let own = self.place_first(place, value.calls_procedure(), out);
            let (from, c) = (self.coll_value(value), c_type(value.ty));
            out.push(format!("{c} asg_from={from};"));
            let to = self.store_at(place);
            out.push(format!(
                "if (!is_error_pending()) qbr_{}_copy(*({c}*)({to}),asg_from);",
                word(value.ty)
            ));
            self.place_done(own, out);
        } else if map_item {
            // A list in a shared record: a FUNCTION in the key, found after it, may let the record go.
            let keep = place.calls_procedure();
            // One in an item or an element is copied, since that FUNCTION may remove it.
            let copy = keep && matches!(&value.kind, ExprKind::Load(v) if v.has_item() || v.has_element());
            let from = self.keeping(keep, |e| if copy { e.coll_temp(value) } else { e.coll_value(value) });
            let c = c_type(value.ty);
            out.push("{".into());
            out.push(format!("{c} asg_from={from};"));
            let to = self.store_at(place);
            out.push(format!(
                "if (!is_error_pending()) qbr_{}_copy(*({c}*)({to}),asg_from);",
                word(value.ty)
            ));
            out.push("}".into());
        } else if (place.has_item() || place.has_element()) && (place.calls_procedure() || value.calls_procedure()) {
            let mut own = Vec::new();
            out.push("{".into());
            let keys = self.hold_each(place.indexes(), value.calls_procedure(), &mut own);
            out.extend(keys.into_iter().map(|k| format!("{k};")));
            out.push(format!("(void)({});", self.bytes_of(place)));
            out.push("if (!is_error_pending()){".into());
            let from = self.coll_value(value);
            out.push(format!("{} asg_from={from};", c_type(value.ty)));
            let to = self.coll_ptr(place);
            out.push(format!(
                "if (!is_error_pending()) qbr_{}_copy({to},asg_from);",
                word(value.ty)
            ));
            out.push("}}".into());
            for e in own {
                self.release_expr(e);
            }
        } else {
            // A list in a shared record: a FUNCTION in the value may let the record go.
            let ordered = self.place_before(place, value);
            let to = self.keeping(place.in_record(), |e| e.coll_ptr(place));
            let from = self.coll_value(value);
            let copy = word(value.ty);
            out.push(if self.guard || ordered {
                format!("{{auto asg_to={to};auto asg_from={from};if (!is_error_pending()) qbr_{copy}_copy(asg_to,asg_from);}}")
            } else {
                format!("qbr_{copy}_copy({to},{from});")
            });
            // A value-trace build records the count the copy gave (design D14).
            out.extend(self.trace_count(place, &to));
        }
        if value.uses_strings(self.p) || place.uses_strings(self.p) {
            out.push("qbs_cleanup(qbs_tmp_base,0);".into());
        }
    }

    /// An operation of a list or a map that gives a value (design D6 of `lists-and-maps`): a LONG, or for `Keys` and
    /// `Values` a new list of type `ty` in a `passN` of its own, as a `qbr_list*`.
    pub(crate) fn coll_op_value(&mut self, ty: Ty, place: &Place, op: CollOp, args: &[Expr]) -> String {
        let lasts = matches!(place, Place::Var(_));
        self.found_after(!lasts, place, args, |e| e.coll_op_found(ty, place, op, args))
    }

    /// [`Self::coll_op_value`] once its arguments' FUNCTIONs have run.
    fn coll_op_found(&mut self, ty: Ty, place: &Place, op: CollOp, args: &[Expr]) -> String {
        let coll_ty = self.p.place_ty(place);
        if let Ty::Map(id) = coll_ty {
            let key = self.p.maps[id.0 as usize].0;
            let m = self.coll_ptr(place);
            return match (op, args) {
                (CollOp::Count, []) => format!("((int32)qbr_map_count({m}))"),
                (CollOp::Has, [k]) => format!("qbr_map_has_v<{}>({m},{})", c_type(key), self.value(k)),
                (CollOp::Keys | CollOp::Values, []) => {
                    let n = self.coll_pass(ty);
                    format!("qbr_map_list(&{n},{m},{})", i32::from(op == CollOp::Values))
                }
                _ => unreachable!("{op:?} of a map with {} arguments as a value (`validate`)", args.len()),
            };
        }
        let l = self.coll_ptr(place);
        let item = self.p.item_ty(coll_ty);
        match (op, args) {
            (CollOp::Count, []) => format!("((int32)qbr_list_count({l}))"),
            (CollOp::Find, [v]) => {
                format!("((int32)qbr_list_find_v<{}>({l},{}))", c_type(item), self.value(v))
            }
            (CollOp::Has, [v]) => {
                format!(
                    "((int32)(qbr_list_find_v<{}>({l},{})>=0?-1:0))",
                    c_type(item),
                    self.value(v)
                )
            }
            _ => unreachable!("{op:?} with {} arguments as a value (`validate`)", args.len()),
        }
    }

    /// An operation of a list as a statement (design D6 and D7 of `lists-and-maps`): each index on the way to the
    /// list and each argument into a temporary of its own, in order, then the operation unless an error is pending.
    /// An index outside its range raises error 9 in the helper and changes nothing.
    pub(crate) fn coll_op_stmt(&mut self, place: &Place, op: CollOp, args: &[Expr], out: &mut Vec<String>) {
        out.push("{".into());
        let keys = place.indexes();
        for (k, e) in keys.iter().enumerate() {
            let t = format!("col_k{}", k + 1);
            let after = keys[k + 1..].iter().any(|e| e.calls_procedure()) || args.iter().any(Expr::calls_procedure);
            let v = self.value_read(e, after);
            out.push(format!("{} {t}={v};", c_type(e.ty)));
            self.hold_expr_as(e, t);
        }
        // A record value is held as its address, a list or map value as its pointer, whose slot is the address
        // (`by_at`); any other value as the item's C++ type.
        let mut a = Vec::new();
        let mut by_at = false;
        for (k, e) in args.iter().enumerate() {
            let t = format!("col_a{}", k + 1);
            match (e.ty, &e.kind) {
                (Ty::User(_), ExprKind::Load(at)) => {
                    by_at = true;
                    out.push(format!("const char *{t}=(const char*){};", self.bytes_of(at)));
                    a.push(t);
                }
                (Ty::List(_) | Ty::Map(_), _) => {
                    by_at = true;
                    out.push(format!("{} {t}={};", c_type(e.ty), self.coll_value(e)));
                    a.push(format!("(const char*)&{t}"));
                }
                _ => {
                    let v = self.value(e);
                    out.push(format!("{} {t}={v};", c_type(e.ty)));
                    a.push(t);
                }
            }
        }
        let l = self.coll_ptr(place);
        let coll_ty = self.p.place_ty(place);
        let item = self.p.item_ty(coll_ty);
        let map = matches!(coll_ty, Ty::Map(_));
        let call = match (op, &a[..]) {
            (CollOp::Remove, [k]) if map => format!("qbr_map_remove_v<{}>({l},{k})", c_type(args[0].ty)),
            (CollOp::Clear, []) if map => format!("qbr_map_clear({l})"),
            _ if map => unreachable!("{op:?} of a map with {} arguments as a statement (`validate`)", a.len()),
            (CollOp::Add, [v]) if by_at => format!("qbr_list_add({l},{v})"),
            (CollOp::Insert, [i, v]) if by_at => format!("qbr_list_insert({l},{i},{v})"),
            (CollOp::Add, [v]) => format!("qbr_list_add_v<{}>({l},{v})", c_type(item)),
            (CollOp::Insert, [i, v]) => format!("qbr_list_insert_v<{}>({l},{i},{v})", c_type(item)),
            (CollOp::Remove, [i]) => format!("qbr_list_remove({l},{i})"),
            (CollOp::Clear, []) => format!("qbr_list_clear({l})"),
            (CollOp::Sort, []) => format!("qbr_list_sort({l})"),
            (CollOp::Reverse, []) => format!("qbr_list_reverse({l})"),
            _ => unreachable!("{op:?} with {} arguments as a statement (`validate`)", a.len()),
        };
        // A value-trace build records the count after the change (design D14); the statement is counted before it.
        match self.trace_count(place, &l) {
            Some(record) => out.push(format!("if (!is_error_pending()) {{{call};{record}}}")),
            None => out.push(format!("if (!is_error_pending()) {call};")),
        }
        out.push("}".into());
        for e in keys {
            self.release_expr(e);
        }
        if place.uses_strings(self.p) || args.iter().any(|e| e.uses_strings(self.p)) {
            out.push("qbs_cleanup(qbs_tmp_base,0);".into());
        }
    }

    /// `list.ToArray a()` or `list.FromArray a()` (spec `language/collections`, "A list and an array"): the indexes on
    /// the way to the list, then the copy unless an error is pending. `ToArray` gives the array the bounds 0 to the
    /// count less one, as `REDIM` does, and copies each item; an empty list erases the array. `FromArray` of an array
    /// that is not allocated raises error 9 and changes nothing; otherwise the list's items are the elements, in order.
    pub(crate) fn list_array(&mut self, place: &Place, to_array: bool, array: VarId, out: &mut Vec<String>) {
        let v = self.p.var(array);
        let n = self.name(array);
        out.push("{".into());
        let l = self.coll_ptr(place);
        out.push(format!("qbr_list *la_l={l};"));
        out.push("if (!is_error_pending()){".into());
        if to_array {
            out.push("int64 la_n=qbr_list_count(la_l);".into());
            self.unless_lent(array, out, |e, out| {
                out.push("if (!la_n){".into());
                out.push(format!("if ({n}[2]&2){{error(10);}}else{{"));
                out.extend(e.release(v, &n, true).lines().map(str::to_string));
                out.push("}".into());
                out.push("}else{".into());
                e.allocate_with(v.ty, &n, &[("0".into(), "la_n-1".into())], AllocMode::Redim, out);
                out.push(format!("if (!is_error_pending()) qbr_list_to(la_l,(char*){n}[0]);"));
                out.push("}".into());
            });
        } else {
            out.push(format!("if (!({n}[2]&1)){{error(9);}}else{{"));
            out.push(format!(
                "qbr_list_from(la_l,(const char*){n}[0],{});",
                crate::decl::count_of(1, &n)
            ));
            out.push("}".into());
        }
        out.push("}".into());
        out.push("}".into());
        if place.uses_strings(self.p) || v.ty == Ty::Str {
            out.push("qbs_cleanup(qbs_tmp_base,0);".into());
        }
    }

    /// The helper and the item kind of each item and key type of the program's lists and maps; nothing in a program
    /// with no list or map type.
    pub(crate) fn collections_runtime(&self) -> String {
        let p = self.p;
        if p.lists.is_empty() && p.maps.is_empty() {
            return String::new();
        }
        let mut out = String::from(RUNTIME);
        let mut done = BTreeSet::new();
        for &t in &p.lists {
            self.kind(t, &mut done, &mut out);
        }
        for &(k, v) in &p.maps {
            self.kind(k, &mut done, &mut out);
            self.kind(v, &mut done, &mut out);
        }
        out
    }

    /// The item kind of type `t` and its functions, after the kinds they name; nothing when it is `done`.
    fn kind(&self, t: Ty, done: &mut BTreeSet<String>, out: &mut String) {
        let name = kind_name(t);
        if !done.insert(name.clone()) {
            return;
        }
        // A member of a record item may be passed as an argument, copied in and back by its own kind (`item_arg`).
        // A `STRING * n` member is not (`check::proc`), and an item is never one.
        if let Ty::User(id) = t {
            for m in &self.p.types[id.0 as usize].members {
                if !matches!(m.ty, Ty::FixedStr(_)) {
                    self.kind(m.ty, done, out);
                }
            }
        }
        // Make, free and copy, as statements over `at`, `to` and `from`; none for a type whose bytes are the item.
        let (make, free, copy) = match t {
            Ty::List(id) => {
                self.kind(self.p.lists[id.0 as usize], done, out);
                (
                    format!("*(qbr_list**)at={};\n", new_of(self.p, t)),
                    "qbr_list_free(*(qbr_list**)at);\n".to_string(),
                    "qbr_list_copy(*(qbr_list**)to,*(qbr_list*const*)from);\n".to_string(),
                )
            }
            Ty::Map(id) => {
                let (k, v) = self.p.maps[id.0 as usize];
                self.kind(k, done, out);
                self.kind(v, done, out);
                (
                    format!("*(qbr_map**)at={};\n", new_of(self.p, t)),
                    "qbr_map_free(*(qbr_map**)at);\n".to_string(),
                    "qbr_map_copy(*(qbr_map**)to,*(qbr_map*const*)from);\n".to_string(),
                )
            }
            t @ (numeric_types!()
            | Ty::Str
            | Ty::FixedStr(_)
            | Ty::Enum(_)
            | Ty::User(_)
            | qb64rust_ir::ref_types!())
                if t == Ty::Str || self.has_life(t) =>
            {
                (
                    self.new_value(t, "(char*)at"),
                    self.free_value(t, "(char*)at"),
                    self.clone_value(t, "(char*)to", "(char*)from"),
                )
            }
            numeric_types!() | Ty::Str | Ty::FixedStr(_) | Ty::Enum(_) | Ty::User(_) | qb64rust_ir::ref_types!() => {
                (String::new(), String::new(), String::new())
            }
        };
        let mut function = |what: &str, params: &str, body: &str| {
            if body.is_empty() {
                return "NULL".to_string();
            }
            writeln!(out, "static void {name}_{what}({params}){{\n{body}}}").unwrap();
            format!("{name}_{what}")
        };
        let make = function("make", "void *at", &make);
        let free = function("free", "void *at", &free);
        let copy = function("copy", "void *to,const void *from", &copy);
        let compare = match t {
            Ty::Str => "qbr_str_compare".to_string(),
            numeric_types!() | Ty::Enum(_) => {
                let c = c_type(t);
                writeln!(
                    out,
                    "static int32 {name}_compare(const void *a,const void *b){{\n\
                     {c} x=*(const {c}*)a,y=*(const {c}*)b;\nreturn (x>y)-(x<y);\n}}"
                )
                .unwrap();
                format!("{name}_compare")
            }
            // A record, a list and a map have no order (spec `language/collections`).
            Ty::User(_) | Ty::List(_) | Ty::Map(_) => "NULL".to_string(),
            // Whether two items refer to the same record, for `Find` and `Has`. It is no order: `Sort` is refused.
            qb64rust_ir::ref_types!() => {
                writeln!(
                    out,
                    "static int32 {name}_compare(const void *a,const void *b){{\n\
                     return *(qbr_ref*const*)a!=*(qbr_ref*const*)b;\n}}"
                )
                .unwrap();
                format!("{name}_compare")
            }
            Ty::FixedStr(_) => unreachable!("a `STRING * n` item (`check`)"),
        };
        writeln!(
            out,
            "static qbr_kind {name}={{{},{make},{free},{copy},{compare}}};",
            self.ty_size(t)
        )
        .unwrap();
    }
}
