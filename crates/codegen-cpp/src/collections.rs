//! Lists and maps (OpenSpec change `lists-and-maps`, design D12): the helper `collections_rt.h`, an item kind for
//! each item type a program uses, and the life of a list or map variable. A program with no list or map type gets
//! none of it, so its C++ is as before.

use crate::Emitter;
use crate::names::{c_type, type_word};
use qb64rust_ir::{CollOp, Expr, Facts, Place, Program, Ty, numeric_types};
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
        t @ (numeric_types!() | Ty::Str | Ty::FixedStr(_) | Ty::Enum(_)) => {
            format!("qbr_kind_{}", type_word(t).to_ascii_lowercase())
        }
    }
}

/// A new empty list or map of type `t`, as a C expression.
fn new_of(p: &Program, t: Ty) -> String {
    match t {
        Ty::List(id) => format!("qbr_list_new(&{})", kind_name(p.lists[id.0 as usize])),
        Ty::Map(id) => {
            let (k, v) = p.maps[id.0 as usize];
            format!("qbr_map_new(&{},&{})", kind_name(k), kind_name(v))
        }
        numeric_types!() | Ty::Str | Ty::FixedStr(_) | Ty::Enum(_) | Ty::User(_) => {
            unreachable!("a new list or map of {t:?}")
        }
    }
}

/// The helper's word for a list or a map, in the names of its functions.
fn word(t: Ty) -> &'static str {
    match t {
        Ty::List(_) => "list",
        Ty::Map(_) => "map",
        numeric_types!() | Ty::Str | Ty::FixedStr(_) | Ty::Enum(_) | Ty::User(_) => {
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
    /// An operation of a list that gives a value (design D6 of `lists-and-maps`), a LONG.
    pub(crate) fn coll_op_value(&mut self, place: &Place, op: CollOp, args: &[Expr]) -> String {
        let l = self.coll_ptr(place);
        let item = c_type(self.p.item_ty(self.p.place_ty(place)));
        match (op, args) {
            (CollOp::Count, []) => format!("((int32)qbr_list_count({l}))"),
            (CollOp::Find, [v]) => format!("((int32)qbr_list_find_v<{item}>({l},{}))", self.value(v)),
            (CollOp::Has, [v]) => format!("((int32)(qbr_list_find_v<{item}>({l},{})>=0?-1:0))", self.value(v)),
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
            let v = self.value(e);
            out.push(format!("{} {t}={v};", c_type(e.ty)));
            self.hold_expr_as(e, t);
        }
        let mut a = Vec::new();
        for (k, e) in args.iter().enumerate() {
            let t = format!("col_a{}", k + 1);
            let v = self.value(e);
            out.push(format!("{} {t}={v};", c_type(e.ty)));
            a.push(t);
        }
        let l = self.coll_ptr(place);
        let item = c_type(self.p.item_ty(self.p.place_ty(place)));
        let call = match (op, &a[..]) {
            (CollOp::Add, [v]) => format!("qbr_list_add_v<{item}>({l},{v})"),
            (CollOp::Insert, [i, v]) => format!("qbr_list_insert_v<{item}>({l},{i},{v})"),
            (CollOp::Remove, [i]) => format!("qbr_list_remove({l},{i})"),
            (CollOp::Clear, []) => format!("qbr_list_clear({l})"),
            (CollOp::Sort, []) => format!("qbr_list_sort({l})"),
            (CollOp::Reverse, []) => format!("qbr_list_reverse({l})"),
            _ => unreachable!("{op:?} with {} arguments as a statement (`validate`)", a.len()),
        };
        out.push(format!("if (!is_error_pending()) {call};"));
        out.push("}".into());
        for e in keys {
            self.release_expr(e);
        }
        if place.uses_strings(self.p) || args.iter().any(|e| e.uses_strings(self.p)) {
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
            t @ (numeric_types!() | Ty::Str | Ty::FixedStr(_) | Ty::Enum(_) | Ty::User(_))
                if t == Ty::Str || self.has_life(t) =>
            {
                (
                    self.new_value(t, "(char*)at"),
                    self.free_value(t, "(char*)at"),
                    self.clone_value(t, "(char*)to", "(char*)from"),
                )
            }
            numeric_types!() | Ty::Str | Ty::FixedStr(_) | Ty::Enum(_) | Ty::User(_) => {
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
