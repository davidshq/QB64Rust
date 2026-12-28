//! The copies a caller makes of its arguments in the edition `next` (OpenSpec change `next-evaluation-order`, design D3).
//!
//! A procedure copies a string, a record, a list, a map or an array passed without `BYREF` in its first statements, once
//! every argument is evaluated. An argument that calls a procedure may change the variable before that. The caller then
//! copies the value where the argument stands ([`crate::order::Part::Copy`]), passes that copy, and frees it after the
//! call.

use crate::Emitter;
use crate::names::c_type;
use qb64rust_ir::{Arg, ArrayRef, ExprKind, Ty, VarId};

/// The array copy, for a program that makes one.
const ARRAY_COPY: &str = include_str!("array_copy_rt.h");

impl Emitter<'_> {
    /// The copy of argument `a`, made for `param`: the C++ type of the temporary that holds it, and the expression that
    /// makes it. [`Self::copied_arg`] passes it.
    pub(crate) fn early_copy(&mut self, a: &Arg, param: VarId) -> (&'static str, String) {
        let place = match a {
            Arg::Array(array) => return ("ptrszint*", self.early_array(array, param)),
            Arg::Ref(place) | Arg::Item(place) => place,
            Arg::Temp(v, _) => {
                let ExprKind::Load(place) = &v.kind else {
                    unreachable!("a value of its own is held as any other (`order::arg_parts`)");
                };
                place
            }
            Arg::Value(_) | Arg::Null => unreachable!("only a library procedure takes it, which copies nothing"),
        };
        let ty = self.p.place_ty(place);
        match ty {
            Ty::Str | Ty::FixedStr(_) => {
                let from = self.place_ref(place);
                ("qbs*", format!("qbs_set(qbs_new(0,0),{from})"))
            }
            qb64rust_ir::collection_types!() => (c_type(ty), self.coll_copied(place)),
            Ty::User(_) => {
                let from = self.keeping(place.in_record(), |e| e.bytes_of(place));
                let (make, copy) = (self.new_value(ty, "qbr_to"), self.clone_value(ty, "qbr_to", "qbr_from"));
                let size = self.ty_size(ty);
                let body = format!("{make}{copy}").replace('\n', "");
                let text = format!(
                    "[](char *qbr_from){{char *qbr_to=(char*)calloc(1,{size});{body}return (void*)qbr_to;}}((char*)({from}))"
                );
                ("void*", text)
            }
            qb64rust_ir::numeric_types!() | Ty::Enum(_) | qb64rust_ir::ref_types!() => {
                unreachable!("a number or a reference is copied by the call")
            }
        }
    }

    /// The argument `a` for `param`, which the temporary `held` holds a copy of. What frees it goes to `item_backs`, to
    /// run after the call.
    pub(crate) fn copied_arg(&mut self, param: VarId, held: String) -> String {
        let v = self.p.var(param);
        let ty = v.ty;
        if v.is_array() {
            let dims = v.dim_count().unwrap_or(1);
            let size = self.element_bytes(ty);
            let free = self.free_value(ty, &format!("(qbr_at+qbr_i*{size})")).replace('\n', "");
            let drop = each("char *qbr_at", &free);
            self.item_backs
                .push(format!("qbr_array_copy_free({held},{dims},{drop})"));
            return held;
        }
        match ty {
            Ty::Str => self.item_backs.push(format!("qbs_free({held})")),
            Ty::User(_) => {
                let free = self.free_value(ty, "qbr_at").replace('\n', "");
                self.item_backs
                    .push(format!("[](char *qbr_at){{{free}free(qbr_at);}}((char*){held})"));
            }
            // A `passN` of the body holds it.
            qb64rust_ir::collection_types!() => {}
            qb64rust_ir::numeric_types!() | Ty::FixedStr(_) | Ty::Enum(_) | qb64rust_ir::ref_types!() => {
                unreachable!("a value copied by the call")
            }
        }
        held
    }

    /// [`Self::early_copy`] of a whole array.
    fn early_array(&mut self, array: &ArrayRef, param: VarId) -> String {
        if !self.func_decls.iter().any(|d| d == ARRAY_COPY) {
            self.func_decls.push(ARRAY_COPY.to_string());
        }
        // The dimensions of the parameter are those of every array passed to it. Without any, nothing allocates it.
        let v = self.p.var(param);
        let (ty, dims) = (v.ty, v.dim_count().unwrap_or(1));
        let size = self.element_bytes(ty);
        let from = self.whole_desc(array);
        let fill = if ty == Ty::Str || self.has_life(ty) {
            let (to, at) = (format!("(qbr_to+qbr_i*{size})"), format!("(qbr_at+qbr_i*{size})"));
            let body = format!("{}{}", self.new_value(ty, &to), self.clone_value(ty, &to, &at));
            each("char *qbr_to,char *qbr_at", &body.replace('\n', ""))
        } else {
            format!("[](char *qbr_to,char *qbr_at,ptrszint qbr_n){{memcpy(qbr_to,qbr_at,qbr_n*{size});}}")
        };
        format!("qbr_array_copy({from},{dims},{size},{fill})")
    }

    /// The bytes an allocated array has for each element of type `t`, as a C++ expression ([`Self::allocate_with`]).
    fn element_bytes(&self, t: Ty) -> String {
        if let Ty::Bit { width, .. } = t {
            format!("({width}/8+1)")
        } else {
            self.ty_size(t).to_string()
        }
    }
}

/// A C++ function without a name that runs `body` for each of `qbr_n` elements, numbered `qbr_i`; it takes `params`
/// first.
fn each(params: &str, body: &str) -> String {
    if body.is_empty() {
        return format!("[]({params},ptrszint){{}}");
    }
    format!("[]({params},ptrszint qbr_n){{for (ptrszint qbr_i=0;qbr_i<qbr_n;qbr_i++){{{body}}}}}")
}
