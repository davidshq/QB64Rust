//! Places: variables, elements and members as C lvalues, addresses and references.
//!
//! A member array lies in the value it is a member of (design D8 of `m2-defxxx-common-arrays`): its elements
//! follow each other from the member's offset, first dimension fastest, and its bounds are constants of its
//! user type, so an element is the member's address plus its checked flat position times the element size.

use crate::Emitter;
use crate::decl::{dim_slot, is_plain, is_qbs};
use crate::names::{c_type, int_const};
use crate::order::{Class, HeldPlace, sequenced};
use qb64rust_ir::{ArrayRef, Expr, MemberId, Place, Ty, VarId};

impl Emitter<'_> {
    /// A variable as a C expression: a `qbs*` or a temporary as it is, any other through its pointer.
    pub(crate) fn scalar(&self, id: VarId) -> String {
        let (v, name) = (self.p.var(id), self.name(id));
        if is_qbs(v.ty) || is_plain(v) {
            name
        } else {
            format!("*{name}")
        }
    }

    /// The flat position of an element, with libqb's `array_check` per dimension (error 9 outside the bounds; it
    /// then gives 0, the first position, as the old compiler reads), first dimension fastest. Below
    /// `$CHECKING:OFF` without it (`qb64pe.bas` 15627–15640, 16136–16149, 16335–16348). With no index, 0: the
    /// first element of a whole array taken as a value or a variable, with no bounds check, as the old compiler
    /// writes it (design D4 of `m4-line-numbers-whole-arrays`), but error 9 while the array has no storage
    /// ([`Self::whole_index`]).
    pub(crate) fn flat_index(&mut self, array: VarId, index: &[Expr]) -> String {
        let name = self.name(array);
        self.flat_index_in(&name, index)
    }

    /// The flat position of an element of an array variable: the temporary its group holds it in (`order.rs`), or
    /// [`Self::flat_index`].
    fn flat_of(&mut self, held: Option<HeldPlace>, array: VarId, index: &[Expr]) -> String {
        match held {
            Some(HeldPlace::Flat(flat)) => flat,
            Some(HeldPlace::Bytes(_)) => unreachable!("an element of an array variable is held by its position"),
            None => self.flat_index(array, index),
        }
    }

    /// The test that the array whose descriptor is `desc` has no storage: not allocated, or with libqb's
    /// `nothingvalue` as its data (as [`Self::copy_whole`] tests it).
    pub(crate) fn whole_missing(desc: &str) -> String {
        format!("(!({desc}[2]&1)||(!{desc}[0])||({desc}[0]==(ptrszint)nothingvalue))")
    }

    /// The position of a whole array's first element, 0, as a C expression that raises error 9 first while the array
    /// has no storage (`studies\39` row 7, `DIVERGENCES-QB64PE.md` D-042): the old compiler takes the 8 bytes of libqb's
    /// `nothingvalue`, which every array without storage shares, so a `READ` or `LINE INPUT #` into it changes
    /// what every later `PRINT` shows (`verification\v54_d_whole_erased`, `v62_c1`–`c5`). The statement then stores
    /// nothing, as after an index outside the bounds. Below `$CHECKING:OFF`, 0 as the old compiler writes it.
    fn whole_index(&self, desc: &str) -> String {
        if !self.checking {
            return "0".to_string();
        }
        format!("({}?(qbr_diverged(42),error(9),0):0)", Self::whole_missing(desc))
    }

    /// [`Self::flat_index`] against the descriptor named `desc`: an array variable's, or the `passN` that holds
    /// a dynamic member array's.
    fn flat_index_in(&mut self, desc: &str, index: &[Expr]) -> String {
        let n = index.len();
        if n == 0 {
            return self.whole_index(desc);
        }
        // The terms are operands of `+` and `*`, whose order C++ leaves open: each one that conflicts with a later
        // one is held, its check included, so that its error 9 comes in its turn (`order.rs`). The descriptor's
        // reads are not counted: a FUNCTION in an index that `REDIM`s the same array leaves the old compiler's
        // program on freed storage on every platform, so there is no order to keep (`SOMEDAY.md`).
        let cx = self.order_ctx();
        let terms: Vec<(Class, String, &str)> = index
            .iter()
            .enumerate()
            .map(|(k, i)| {
                let s = dim_slot(n, k);
                let class = cx
                    .expr(i)
                    .join(if self.checking { Class::INDEX } else { Class::CONSTANT });
                let i = self.value(i);
                let text = match (self.checking, k) {
                    (true, 0) => format!("array_check(({i})-{desc}[{s}],{desc}[{}])", s + 1),
                    (true, _) => format!("array_check(({i})-{desc}[{s}],{desc}[{}])*{desc}[{}]", s + 1, s + 2),
                    (false, 0) => format!("({i})-{desc}[{s}]"),
                    (false, _) => format!("(({i})-{desc}[{s}])*{desc}[{}]", s + 2),
                };
                (class, text, "int64")
            })
            .collect();
        let (holds, texts) = self.hold_texts(terms);
        sequenced(&holds, texts.join("+"))
    }

    /// The lower bound, the number of elements and the multiplier of each dimension of a member array, first
    /// dimension first: the multiplier of a dimension is the number of elements of the dimensions before it.
    pub(crate) fn member_dims(&self, base: &Place, member: MemberId) -> Vec<(i64, i64, i64)> {
        let mut multiplier = 1;
        let bounds = &self.p.member_of(base, member).bounds;
        bounds
            .iter()
            .map(|&(lower, upper)| {
                let count = upper - lower + 1;
                let dim = (lower, count, multiplier);
                multiplier *= count;
                dim
            })
            .collect()
    }

    /// [`Self::flat_index`] for an element of a member array, whose bounds are constants: an index outside
    /// raises error 9 and counts as 0, position 0 of its dimension (measured, `verification\v24_h_member_store`).
    pub(crate) fn member_flat_index(&mut self, base: &Place, member: MemberId, index: &[Expr]) -> String {
        let (holds, terms) = self.member_terms(None, base, member, index);
        sequenced(&holds, terms.join("+"))
    }

    /// The terms of [`Self::member_flat_index`], with the holds they need (`order.rs`). With `first`, the address
    /// of the member array's first element and its class, which goes before the terms as one more operand.
    fn member_terms(
        &mut self,
        first: Option<(Class, String)>,
        base: &Place,
        member: MemberId,
        index: &[Expr],
    ) -> (Vec<String>, Vec<String>) {
        let dims = self.member_dims(base, member);
        let cx = self.order_ctx();
        let index_class = if self.checking { Class::INDEX } else { Class::CONSTANT };
        let mut parts: Vec<(Class, String, &str)> = first.into_iter().map(|(c, t)| (c, t, "char*")).collect();
        for (i, (lower, count, multiplier)) in index.iter().zip(dims) {
            let lower = int_const(lower, Ty::I64);
            let class = cx.expr(i).join(index_class);
            let i = self.value(i);
            let check = if self.checking {
                format!("array_check(({i})-{lower},{count})")
            } else {
                format!("(({i})-{lower})")
            };
            let text = if multiplier == 1 {
                check
            } else {
                format!("{check}*{multiplier}")
            };
            parts.push((class, text, "int64"));
        }
        self.hold_texts(parts)
    }

    /// The address of the first element of a member array, as a `char*` expression.
    pub(crate) fn member_array_at(&mut self, base: &Place, member: MemberId) -> String {
        let offset = self.member_offset(self.p.place_ty(base), member);
        format!("({}+{offset})", self.bytes_of(base))
    }

    /// The element at flat position `flat` of a numeric or string array, as an lvalue; of a fixed-length string
    /// array, a temporary fixed `qbs` over its bytes; of a `_BIT * n` array, the value of its packed element (it
    /// is stored by [`Self::store`]).
    pub(crate) fn element_at(&self, array: VarId, flat: &str) -> String {
        let (v, name) = (self.p.var(array), self.name(array));
        if let Ty::Bit { width, signed } = v.ty {
            let get = if signed { "getbits" } else { "getubits" };
            format!("(({})({get}({width},(uint8*)({name}[0]),{flat})))", c_type(v.ty))
        } else if let Ty::FixedStr(k) = v.ty {
            fixed_at(&format!("&((uint8*)({name}[0]))[({flat})*{k}]"), k)
        } else if is_qbs(v.ty) {
            format!("(((qbs**)({name}[0]))[{flat}])")
        } else {
            format!("(({}*)({name}[0]))[{flat}]", c_type(v.ty))
        }
    }

    /// The address of a place of a user type, of a member, or of an element of a member array, as a `char*`
    /// expression.
    pub(crate) fn bytes_of(&mut self, place: &Place) -> String {
        // A place its group holds (`order.rs`): its address, or its flat position below.
        let held = self.held_place(place);
        if let Some(HeldPlace::Bytes(at)) = held {
            return at;
        }
        match place {
            Place::Var(v) => format!("((char*){})", self.name(*v)),
            Place::Element {
                array: ArrayRef::Var(array),
                index,
            } => {
                let flat = self.flat_of(held, *array, index);
                let size = self.ty_size(self.p.var(*array).ty);
                format!("(((char*){}[0])+(({flat})*{size}))", self.name(*array))
            }
            Place::Element {
                array: ArrayRef::Member { base, member },
                index,
            } if self.dynamic_member(base, *member).is_some() => {
                self.found_after(base.has_item(), base, index, |e| e.dyn_element(base, *member, index))
            }
            Place::Element {
                array: ArrayRef::Member { base, member },
                index,
            } => self.found_after(base.has_item(), base, index, |e| {
                // The first element's address and the terms are operands of `+`: one group (`order.rs`).
                let first = e.keeping_for(index, |e| e.member_array_at(base, *member));
                let class = e.order_ctx().place(base);
                let (holds, mut texts) = e.member_terms(Some((class, first)), base, *member, index);
                let first = texts.remove(0);
                let flat = texts.join("+");
                let size = e.ty_size(e.p.member_of(base, *member).ty);
                sequenced(&holds, format!("({first}+(({flat})*{size}))"))
            }),
            Place::Member { base, member } => {
                let offset = self.member_offset(self.p.place_ty(base), *member);
                format!("({}+{offset})", self.bytes_of(base))
            }
            Place::Field { record, field } => self.field_bytes(record, *field),
            // The helper checks the index: error 9 and the kind's zero item outside it (design D7 of
            // `lists-and-maps`).
            Place::Item { base, key } => self.item_in(base, key, |e, coll| {
                if let Ty::Map(_) = e.p.place_ty(base) {
                    format!("qbr_map_at_v<{}>({coll},{})", c_type(key.ty), e.value(key))
                } else {
                    format!("qbr_list_at({coll},{})", e.value(key))
                }
            }),
        }
    }

    /// The address a store into `place` writes to: [`Self::bytes_of`], except that an item of a map is found with
    /// `qbr_map_put`, which adds a key the map does not hold (spec `language/collections`, "A map's values by key").
    /// A place inside such an item (`m["a"].age`) is found as a read finds it: error 9 when the key is not there.
    pub(crate) fn store_at(&mut self, place: &Place) -> String {
        if let Some((base, key)) = map_item(self.p, place) {
            return self.item_in(base, key, |e, coll| {
                format!("qbr_map_put_v<{}>({coll},{})", c_type(key.ty), e.value(key))
            });
        }
        self.bytes_of(place)
    }

    /// `call`, which is given the list or map `base` holds, as [`Self::coll_ptr`], and finds the item `key` of it. A
    /// variable holds its list or map as long as it lives. Any other place may give it up while a FUNCTION in the
    /// key runs, so it is found after the key ([`Self::found_after`]).
    fn item_in(&mut self, base: &Place, key: &Expr, call: impl FnOnce(&mut Self, String) -> String) -> String {
        let lasts = matches!(base, Place::Var(_));
        self.found_after(!lasts, base, std::slice::from_ref(key), |e| {
            let coll = e.coll_ptr(base);
            call(e, coll)
        })
    }

    /// `write`, which finds something through `base` and evaluates `index`. With `moves`, and a FUNCTION in `index`
    /// that may remove or move what `base` leads to: the indexes on the way are held first and the way is checked,
    /// then `index` is held, and `write` finds the place anew from them, as a store into an item does
    /// (`stmt.rs`, `store_item`).
    pub(crate) fn found_after(
        &mut self,
        moves: bool,
        base: &Place,
        index: &[Expr],
        write: impl FnOnce(&mut Self) -> String,
    ) -> String {
        if !moves || !index.iter().any(|e| e.calls_procedure() && self.held_expr(e).is_none()) {
            return write(self);
        }
        let mut own = Vec::new();
        let mut first = self.hold_each(base.indexes(), true, &mut own);
        first.push(format!("(void)({})", self.bytes_of(base)));
        first.extend(self.hold_each(index, false, &mut own));
        let text = write(self);
        for e in own {
            self.release_expr(e);
        }
        sequenced(&first, text)
    }

    /// The list or map a place of a list or map type holds, as a `qbr_list*` or `qbr_map*` expression: a variable
    /// holds the pointer itself (design D12 of `lists-and-maps`); an element, member or item holds it in its slot.
    pub(crate) fn coll_ptr(&mut self, place: &Place) -> String {
        if let Place::Var(v) = place {
            return self.name(*v);
        }
        let c = c_type(self.p.place_ty(place));
        format!("(*({c}*)({}))", self.bytes_of(place))
    }

    /// The address of an element of a dynamic member array (design D9 of `m3-typefields`), as a `char*`
    /// expression: the place it is part of found once (an index outside its bounds raises error 9 and position 0
    /// stands in), its descriptor through the guard (error 9 when it is not allocated or has another number of
    /// dimensions, and then a dummy element), then the element's flat position from the descriptor, each index
    /// checked as a dynamic array's. The descriptor is held in a `passN` of the body.
    pub(crate) fn dyn_element(&mut self, base: &Place, member: MemberId, index: &[Expr]) -> String {
        self.dyn_element_desc(base, member, index).0
    }

    /// [`Self::dyn_element`], with the `passN` that holds the element's descriptor once the address is found. The
    /// indexes of `base` are found before it and may take `passN`s of their own.
    pub(crate) fn dyn_element_desc(&mut self, base: &Place, member: MemberId, index: &[Expr]) -> (String, String) {
        let (id, m) = self.dynamic_member(base, member).expect("a dynamic member array");
        let size = self.ty_size(self.p.member_of(base, member).ty);
        let slot = self.keeping_for(index, |e| e.dyn_slot(base, member));
        self.pass += 1;
        let d = format!("pass{}", self.pass);
        self.pass_decls.push(format!("ptrszint *{d};\n"));
        let flat = self.flat_index_in(&d, index);
        let at = format!(
            "(({d}={}(*(ptrszint**){slot},{n})),(((char*){d}[0])+(({flat})*{size})))",
            crate::owner::dyn_fn(id, m, "guard"),
            n = index.len()
        );
        (at, d)
    }

    /// A block passed to the runtime (a `_MEM` argument of `_MEMEXISTS`, `_MEMFREE`, `_MEMCOPY`, `_MEMGET`;
    /// design D4 of `m3-mem`): the address of its place, a variable spelled as the old compiler spells it
    /// (`(void*)( ((char*)(__UDT_M)) + ((0+0)) )`, measured, `verification\v32_x01_accepted`).
    pub(crate) fn mem_ref(&mut self, place: &Place) -> String {
        match place {
            Place::Var(v) => format!("(void*)( ((char*)({})) + ((0+0)) )", self.name(*v)),
            Place::Element { .. } | Place::Member { .. } | Place::Item { .. } | Place::Field { .. } => {
                format!("(void*)({})", self.bytes_of(place))
            }
        }
    }

    /// A place as a C lvalue: a scalar as [`Self::scalar`], an element, a member or an element of a member
    /// array through a typed pointer (a `STRING` one is the `qbs*` in its slot; a fixed-length string one is
    /// read through a temporary fixed `qbs` over its bytes, as the old compiler's `udtreference`).
    pub(crate) fn load_place(&mut self, place: &Place) -> String {
        match place {
            Place::Var(id) => self.scalar(*id),
            Place::Element {
                array: ArrayRef::Var(array),
                index,
            } => {
                let held = self.held_place(place);
                let flat = self.flat_of(held, *array, index);
                self.element_at(*array, &flat)
            }
            Place::Member { .. }
            | Place::Item { .. }
            | Place::Field { .. }
            | Place::Element {
                array: ArrayRef::Member { .. },
                ..
            } => {
                let ty = self.p.place_ty(place);
                if let Ty::FixedStr(k) = ty {
                    return fixed_at(&format!("(uint8*){}", self.bytes_of(place)), k);
                }
                format!("*({}*)({})", c_type(ty), self.bytes_of(place))
            }
        }
    }

    /// A place passed by reference: a pointer to it, or a string's own `qbs*`; found in argument order, as the old
    /// compiler passes them (`studies\02` §4.1).
    ///
    /// The shared record a place lies in is kept for the call ([`Emitter::keeping`]).
    pub(crate) fn place_ref(&mut self, place: &Place) -> String {
        self.keeping(place.in_record(), |e| e.place_ref_of(place))
    }

    /// [`Self::place_ref`] itself.
    fn place_ref_of(&mut self, place: &Place) -> String {
        // A place of a user type: its bytes (a variable's pointer is their address).
        if let Ty::User(_) = self.p.place_ty(place) {
            return match place {
                Place::Var(id) => self.name(*id),
                Place::Element { .. } | Place::Member { .. } | Place::Item { .. } | Place::Field { .. } => {
                    format!("((void*){})", self.bytes_of(place))
                }
            };
        }
        match place {
            Place::Var(id) => self.name(*id),
            Place::Element {
                array: ArrayRef::Var(array),
                index,
            } => {
                let held = self.held_place(place);
                let flat = self.flat_of(held, *array, index);
                let element = self.element_at(*array, &flat);
                if is_qbs(self.p.var(*array).ty) {
                    element
                } else {
                    format!("(&{element})")
                }
            }
            Place::Member { .. }
            | Place::Item { .. }
            | Place::Field { .. }
            | Place::Element {
                array: ArrayRef::Member { .. },
                ..
            } => {
                // A string is its own `qbs*`: the one in its slot, or a fixed one over its bytes.
                let ty = self.p.place_ty(place);
                if is_qbs(ty) {
                    return self.load_place(place);
                }
                format!("({}*)(void*)({})", c_type(ty), self.bytes_of(place))
            }
        }
    }
}

/// The map and the key of a place that is an item of a map itself, not a place inside one.
pub(crate) fn map_item<'a>(p: &qb64rust_ir::Program, place: &'a Place) -> Option<(&'a Place, &'a Expr)> {
    match place {
        Place::Item { base, key } if matches!(p.place_ty(base), Ty::Map(_)) => Some((base, key)),
        Place::Var(_) | Place::Element { .. } | Place::Member { .. } | Place::Item { .. } | Place::Field { .. } => None,
    }
}

/// A temporary fixed `qbs` over the `k` bytes at `addr` (a `uint8*` expression): the old compiler's
/// `qbs_new_fixed(addr,k,1)`, freed by the statement's `qbs_cleanup`; `qbs_set` into it cuts and pads.
pub(crate) fn fixed_at(addr: &str, k: u32) -> String {
    format!("qbs_new_fixed({addr},{k},1)")
}
