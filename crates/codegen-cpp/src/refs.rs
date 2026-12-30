//! Shared records in the generated C++ (spec `language/shared-records`; OpenSpec change `ref-type`, design D6 and
//! D7): a reference is a `qbr_ref*` of the helper `ref_rt.h`, `NULL` for `NOTHING`, and a variable of one is a
//! pointer to it, as a number's is. Each `REF TYPE` has a kind, `qbr_rkind_N`: how many bytes its fields take, and
//! how they are made, released and, for a type that can be part of a circle, visited by the collector. A program
//! with no `REF TYPE` gets none of it, so its C++ is as before.
//!
//! A reference read from a place is not counted: between its reading and its use nothing frees the record, unless a
//! procedure runs between them. Where one may, the reference is kept ([`Emitter::value_kept`]): one more count, which
//! `qbr_ref_temps` holds until the statement ends, as it holds a record that the statement makes.

use crate::Emitter;
use crate::collections::kind_name;
use crate::names::c_type;
use crate::place::fixed_at;
use qb64rust_base::to_u32;
use qb64rust_ir::{Expr, ExprKind, FieldId, Place, Program, RefId, Ty, numeric_types};
use std::collections::BTreeMap;
use std::fmt::Write as _;

/// The helper, C++ that goes into `global.txt` before everything that uses a reference.
const RUNTIME: &str = include_str!("ref_rt.h");

/// Where a field starts: each at a multiple of this, so that the collector reads a pointer at its own alignment.
const FIELD_ALIGN: u32 = 8;

/// The kind of shared record type `id`, a `qbr_rkind` of the helper.
fn rkind(id: RefId) -> String {
    format!("qbr_rkind_{}", id.0)
}

/// The function that visits the references a value of type `t` holds.
fn visit_fn(t: Ty) -> String {
    format!("{}_visit", kind_name(t))
}

/// The shared record type of a reference's type.
fn id_of(t: Ty) -> RefId {
    let Ty::Ref { id, .. } = t else {
        unreachable!("{t:?} is no reference");
    };
    id
}

/// Whether `t` is a shared record type.
pub(crate) fn is_ref(t: Ty) -> bool {
    matches!(t, Ty::Ref { .. })
}

/// Adds `t` to `out` if a value of it holds a reference, and every type in it that does, by name; gives whether it
/// does. `out` has `false` for a type whose answer is not known yet (a `TYPE` with a list of itself).
fn holding(p: &Program, t: Ty, out: &mut BTreeMap<String, (Ty, bool)>) -> bool {
    let parts: Vec<Ty> = match t {
        Ty::Ref { .. } => Vec::new(),
        Ty::User(id) => p.types[id.0 as usize].members.iter().map(|m| m.ty).collect(),
        Ty::List(_) | Ty::Map(_) => vec![p.item_ty(t)],
        Ty::Nothing => unreachable!("{}", qb64rust_ir::NOTHING_UNREACHABLE),
        numeric_types!() | Ty::Str | Ty::FixedStr(_) | Ty::Enum(_) => return false,
    };
    let name = kind_name(t);
    if let Some(&(_, holds)) = out.get(&name) {
        return holds;
    }
    out.insert(name.clone(), (t, is_ref(t)));
    let holds = parts.into_iter().fold(is_ref(t), |h, part| holding(p, part, out) || h);
    out.insert(name, (t, holds));
    holds
}

/// Whether a value of type `t` holds a reference.
pub(crate) fn holds(p: &Program, t: Ty) -> bool {
    holding(p, t, &mut BTreeMap::new())
}

/// The shared record types a value of type `t` refers to, through records, lists and maps.
fn refers_to(p: &Program, t: Ty) -> Vec<RefId> {
    let mut seen = BTreeMap::new();
    holding(p, t, &mut seen);
    let ids = seen.values().filter(|(t, _)| is_ref(*t));
    ids.map(|&(t, _)| id_of(t)).collect()
}

/// Whether records of type `id` can be part of a circle: its fields lead back to it.
fn tracked(p: &Program, id: RefId) -> bool {
    let next = |id: RefId| -> Vec<RefId> {
        let fields = &p.refs[id.0 as usize].fields;
        fields.iter().flat_map(|f| refers_to(p, f.ty)).collect()
    };
    let mut seen = vec![false; p.refs.len()];
    let mut stack = next(id);
    while let Some(k) = stack.pop() {
        if !std::mem::replace(&mut seen[k.0 as usize], true) {
            stack.extend(next(k));
        }
    }
    seen[id.0 as usize]
}

impl Emitter<'_> {
    /// The offset of each field of shared record type `id`, in declaration order, and the bytes they take.
    pub(crate) fn ref_layout(&self, id: RefId) -> (Vec<u32>, u32) {
        let mut offsets = Vec::new();
        let mut at = 0u32;
        for f in &self.p.refs[id.0 as usize].fields {
            offsets.push(at);
            at = (at + self.ty_size(f.ty)).next_multiple_of(FIELD_ALIGN);
        }
        (offsets, at)
    }

    /// `r` (a `qbr_ref*` expression that gives a count of its own: a new record, a FUNCTION's result), held until the
    /// statement ends.
    pub(crate) fn ref_temp(&mut self, r: &str) -> String {
        self.use_ref_temps();
        format!("qbr_ref_temp({r})")
    }

    /// `r`, a reference read from a place, with a count of its own until the statement ends.
    pub(crate) fn ref_keep(&mut self, r: &str) -> String {
        self.use_ref_temps();
        format!("qbr_ref_keep({r})")
    }

    /// Notes that the statement holds references, so that [`Self::release_ref_temps`] follows it, and gives the body
    /// the mark it releases them to. A procedure left in the middle of a statement releases them as it is left.
    fn use_ref_temps(&mut self) {
        const MARK: &str = "const size_t qbr_ref_base=qbr_ref_temps_mark();\n";
        self.ref_temps = true;
        if !self.pass_decls.iter().any(|d| d == MARK) {
            self.pass_decls.push(MARK.to_string());
            // Nothing leaves the main module in the middle of a statement.
            if self.k != 0 {
                self.pass_frees.push("qbr_ref_temps_release(qbr_ref_base);\n".into());
            }
        }
    }

    /// Whether the statement being written holds references, which is then taken as released.
    pub(crate) fn take_ref_temps(&mut self) -> bool {
        std::mem::take(&mut self.ref_temps)
    }

    /// [`Self::value`], which must stay usable while a procedure runs: a reference is kept, and so is the shared
    /// record that a string lies in, since the value is the string itself and not a copy. A string in an item of a
    /// list or a map is copied, since the procedure may remove the item.
    pub(crate) fn value_kept(&mut self, e: &Expr) -> String {
        if let Some(held) = self.held_expr(e) {
            return held;
        }
        if crate::decl::is_qbs(e.ty) {
            let v = self.keeping(true, |x| x.value(e));
            return if in_item(e) {
                format!("qbs_set(qbs_new(0,1),{v})")
            } else {
                v
            };
        }
        if !is_ref(e.ty) {
            return self.value(e);
        }
        let v = self.value(e);
        // Held already: a record the statement makes.
        if matches!(
            e.kind,
            ExprKind::New { .. } | ExprKind::CallProc { .. } | ExprKind::Nothing
        ) {
            v
        } else {
            self.ref_keep(&v)
        }
    }

    /// [`Self::value_kept`]. `after`: a procedure runs before the value is used. In the edition `next` a string is then
    /// copied, since the procedure may change the variable it lies in (OpenSpec change `next-evaluation-order`, design
    /// D2).
    pub(crate) fn value_read(&mut self, e: &Expr, after: bool) -> String {
        let copy = after && self.p.settings.source_order && crate::decl::is_qbs(e.ty) && !in_item(e) && in_place(e);
        if !copy || self.held_expr(e).is_some() {
            return self.value_kept(e);
        }
        format!("qbs_set(qbs_new(0,1),{})", self.value_kept(e))
    }

    /// `write` with the records of the places it finds kept ([`Emitter::keep`]).
    pub(crate) fn keeping<T>(&mut self, keep: bool, write: impl FnOnce(&mut Self) -> T) -> T {
        let outer = std::mem::replace(&mut self.keep, keep);
        let out = write(self);
        self.keep = outer;
        out
    }

    /// `write`, which finds a place, with its shared record kept when a procedure runs in `index`, found after it.
    pub(crate) fn keeping_for<T>(&mut self, index: &[Expr], write: impl FnOnce(&mut Self) -> T) -> T {
        let keep = self.keep || index.iter().any(Expr::calls_procedure);
        self.keeping(keep, write)
    }

    /// The address of a field, as a `char*` expression: error 91 for `NOTHING`, and then the field of a zero record
    /// (design D8).
    pub(crate) fn field_bytes(&mut self, record: &Expr, field: FieldId) -> String {
        let id = id_of(record.ty);
        let keep = self.keep;
        let r = self.keeping(false, |e| if keep { e.value_kept(record) } else { e.value(record) });
        let offset = self.ref_layout(id).0[field.0 as usize];
        format!("(qbr_ref_at({r},&{})+{offset})", rkind(id))
    }

    /// `NEW name(field = value, …)`: the record in a `passN`, then each value stored into its field, in the order
    /// written.
    pub(crate) fn new_ref(&mut self, id: RefId, fields: &[(FieldId, Expr)]) -> String {
        self.pass += 1;
        let n = format!("pass{}", self.pass);
        self.pass_decls.push(format!("qbr_ref *{n}=NULL;\n"));
        let made = self.ref_temp(&format!("qbr_ref_new(&{})", rkind(id)));
        let offsets = self.ref_layout(id).0;
        let mut parts = vec![format!("{n}={made}")];
        for (field, value) in fields {
            let ty = self.p.refs[id.0 as usize].fields[field.0 as usize].ty;
            let at = format!("(qbr_ref_at({n},&{})+{})", rkind(id), offsets[field.0 as usize]);
            parts.push(self.field_set(ty, &at, value));
        }
        parts.push(n);
        format!("({})", parts.join(","))
    }

    /// `value` stored into the zero value of type `ty` at `at` (a `char*` expression), as an expression.
    fn field_set(&mut self, ty: Ty, at: &str, value: &Expr) -> String {
        let c = || c_type(ty);
        match ty {
            Ty::Str => format!("qbs_set(*(qbs**){at},{})", self.value(value)),
            Ty::FixedStr(k) => format!(
                "qbs_set({},{})",
                fixed_at(&format!("(uint8*){at}"), k),
                self.value(value)
            ),
            Ty::Ref { .. } => format!("qbr_ref_set((qbr_ref**){at},{})", self.value(value)),
            Ty::List(_) | Ty::Map(_) => {
                let from = self.coll_value(value);
                let copy = crate::collections::call(ty, "copy", &format!("*({}*){at},{from}", c()));
                copy.trim_end_matches([';', '\n']).to_string()
            }
            Ty::User(_) => {
                let ExprKind::Load(place) = &value.kind else {
                    unreachable!("a record field's value that is no place (`check::collections`)");
                };
                let from = self.bytes_of(place);
                let copy = self.clone_value(ty, "qbr_to", "qbr_from").replace('\n', "");
                format!("[](char *qbr_to,char *qbr_from){{{copy}}}({at},(char*){from})")
            }
            numeric_types!() | Ty::Enum(_) => format!("*({}*){at}={}", c(), self.value(value)),
            Ty::Nothing => unreachable!("{}", qb64rust_ir::NOTHING_UNREACHABLE),
        }
    }

    /// A store into a place in a shared record that no item and no element leads to: the record is found first; when
    /// that raises an error, neither the value is found nor anything stored. The record is kept while the value is
    /// found, unless `quiet`: the value runs no procedure that could free it.
    pub(crate) fn store_field(
        &mut self,
        place: &Place,
        quiet: bool,
        value: &mut dyn FnMut(&mut Self) -> String,
        out: &mut Vec<String>,
    ) {
        let ty = self.p.place_ty(place);
        let at = self.keeping(!quiet, |e| e.bytes_of(place));
        out.push(format!("{{char *fld_at={at};"));
        out.push("if (!is_error_pending()){".into());
        let guard = self.guard;
        let v = value(self);
        let v = if guard {
            out.push(format!("auto kept={v};if (!is_error_pending()){{"));
            "kept".to_string()
        } else {
            v
        };
        let target = if let Ty::FixedStr(k) = ty {
            fixed_at("(uint8*)fld_at", k)
        } else {
            format!("*({}*)fld_at", c_type(ty))
        };
        out.push(put(ty, &target, &v));
        out.push(if guard { "}}}" } else { "}}" }.into());
    }

    /// The helper, for a program that declares a shared record type.
    pub(crate) fn refs_runtime(&self) -> &'static str {
        if self.p.refs.is_empty() { "" } else { RUNTIME }
    }

    /// The kind of each shared record type, and the functions that visit the references of the types a tracked one
    /// is made of. They name the owner types' functions and the item kinds, so they stand after both.
    pub(crate) fn ref_kinds(&self) -> String {
        let p = self.p;
        let all: Vec<(RefId, bool)> = (0..p.refs.len())
            .map(|i| RefId(to_u32(i)))
            .map(|id| (id, tracked(p, id)))
            .collect();
        let mut types = BTreeMap::new();
        for &(id, _) in all.iter().filter(|(_, tracked)| *tracked) {
            for f in &p.refs[id.0 as usize].fields {
                holding(p, f.ty, &mut types);
            }
        }
        types.retain(|_, (_, holds)| *holds);
        let mut out = String::new();
        for &(t, _) in types.values() {
            writeln!(
                out,
                "static void {}(char *at,qbr_ref_visitor f,void *arg);",
                visit_fn(t)
            )
            .unwrap();
        }
        for &(t, _) in types.values() {
            write!(
                out,
                "static void {}(char *at,qbr_ref_visitor f,void *arg){{\n{}}}\n",
                visit_fn(t),
                self.visit_parts(t, &types)
            )
            .unwrap();
        }
        for (id, tracked) in all {
            let (offsets, size) = self.ref_layout(id);
            let (mut make, mut drop, mut visit) = (String::new(), String::new(), String::new());
            for (f, off) in p.refs[id.0 as usize].fields.iter().zip(offsets) {
                let at = format!("(p+{off})");
                make.push_str(&self.new_value(f.ty, &at));
                if f.ty == Ty::Str || self.has_life(f.ty) {
                    drop.push_str(&self.free_value(f.ty, &at));
                }
                if tracked && holds(p, f.ty) {
                    writeln!(visit, "{}({at},f,arg);", visit_fn(f.ty)).unwrap();
                }
            }
            let name = rkind(id);
            let mut function = |what: &str, params: &str, body: &str| {
                if body.is_empty() {
                    return "NULL".to_string();
                }
                write!(out, "static void {name}_{what}({params}){{\n{body}}}\n").unwrap();
                format!("{name}_{what}")
            };
            let make = function("make", "char *p", &make);
            let drop = function("drop", "char *p", &drop);
            let visit = function("visit", "char *p,qbr_ref_visitor f,void *arg", &visit);
            writeln!(
                out,
                "static qbr_rkind {name}={{{size},{},{make},{drop},{visit}}};",
                u8::from(tracked)
            )
            .unwrap();
        }
        out
    }

    /// The body of [`visit_fn`] of a type that holds references: `at` is the value's address, `f` is called with each
    /// reference and `arg`. `types` are the types that hold any.
    fn visit_parts(&self, t: Ty, types: &BTreeMap<String, (Ty, bool)>) -> String {
        let mut out = String::new();
        match t {
            Ty::Ref { .. } => out.push_str("f(*(qbr_ref**)at,arg);\n"),
            Ty::User(id) => {
                let offsets = self.layout(id).0;
                for (m, off) in self.p.types[id.0 as usize].members.iter().zip(offsets) {
                    if !types.contains_key(&kind_name(m.ty)) {
                        continue;
                    }
                    let (visit, size) = (visit_fn(m.ty), self.ty_size(m.ty));
                    if m.dynamic {
                        write!(
                            out,
                            "{{ptrszint *d=*(ptrszint**)(at+{off});\nif (d&&(d[2]&1)){{\nptrszint n=qbr_dyn_count(d);\n\
                             for(ptrszint i=0;i<n;i++) {visit}((char*)d[0]+i*{size},f,arg);\n}}}}\n"
                        )
                    } else {
                        writeln!(
                            out,
                            "for(ptrszint i=0;i<{};i++) {visit}(at+{off}+i*{size},f,arg);",
                            m.count()
                        )
                    }
                    .unwrap();
                }
            }
            Ty::List(_) => {
                let item = self.p.item_ty(t);
                write!(
                    out,
                    "qbr_list *l=*(qbr_list**)at;\nif (!l) return;\n\
                     for(int64 i=0;i<l->count;i++) {}(l->items.data()+i*{},f,arg);\n",
                    visit_fn(item),
                    self.ty_size(item)
                )
                .unwrap();
            }
            Ty::Map(_) => {
                let item = self.p.item_ty(t);
                write!(
                    out,
                    "qbr_map *m=*(qbr_map**)at;\nif (!m) return;\n\
                     for(size_t i=0;i<m->dead.size();i++) if (!m->dead[i]) {}(m->values.data()+i*{},f,arg);\n",
                    visit_fn(item),
                    self.ty_size(item)
                )
                .unwrap();
            }
            numeric_types!() | Ty::Str | Ty::FixedStr(_) | Ty::Enum(_) | Ty::Nothing => {
                unreachable!("{t:?} holds no reference")
            }
        }
        out
    }
}

/// Whether the value of string expression `e` may be a string that lies in an item of a list or a map. libqb gives an
/// operand or an argument back as it is when there is nothing to change (`a + ""`, `LEFT$` of the whole string), so
/// any string in a concatenation or a built-in's arguments counts.
pub(crate) fn in_item(e: &Expr) -> bool {
    gives_string(e, |place| place.has_item())
}

/// Whether the value of string expression `e` may be the string of a variable, an element, a member, a field or an
/// item itself, not one of its own ([`in_item`]): a procedure that changes the place then changes the value.
pub(crate) fn in_place(e: &Expr) -> bool {
    gives_string(e, |_| true)
}

/// Whether the value of string expression `e` may be the string that lies in a place of which `is` holds.
fn gives_string(e: &Expr, is: fn(&Place) -> bool) -> bool {
    if let ExprKind::Choice { then: a, else_: b, .. } | ExprKind::Concat(a, b) = &e.kind {
        return gives_string(a, is) || gives_string(b, is);
    }
    if let ExprKind::Call { args, .. } = &e.kind {
        return args
            .iter()
            .flatten()
            .any(|a| crate::decl::is_qbs(a.ty) && gives_string(a, is));
    }
    matches!(&e.kind, ExprKind::Load(place) if is(place))
}

/// The store of `v` into the C++ lvalue `target` of type `ty`: a reference counts the record.
pub(crate) fn put(ty: Ty, target: &str, v: &str) -> String {
    if is_ref(ty) {
        format!("qbr_ref_set(&({target}),{v});")
    } else if crate::decl::is_qbs(ty) {
        format!("qbs_set({target},{v});")
    } else {
        format!("{target}={v};")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use qb64rust_base::{FileId, Span};
    use qb64rust_ir::{Body, Op, RefField, RefType, Shape, Stmt, Storage, Var, VarId};
    use std::collections::HashMap;

    fn reference(id: u32, nothing: bool) -> Ty {
        Ty::Ref { id: RefId(id), nothing }
    }

    fn e(ty: Ty, kind: ExprKind) -> Expr {
        Expr {
            span: Span::new(FileId(0), 0, 0),
            ty,
            qb: ty,
            kind,
        }
    }

    fn ref_type(name: &str, fields: &[(&str, Ty)]) -> RefType {
        RefType {
            name: name.into(),
            fields: (fields.iter())
                .map(|&(name, ty)| RefField { name: name.into(), ty })
                .collect(),
            span: Span::new(FileId(0), 0, 0),
        }
    }

    /// `Side` of `sname AS STRING` and `cash AS LONG`; `City` of `owner AS Side` and `near AS LIST OF City`; `Army` of
    /// `home AS City`. The variable `C AS City OR NOTHING`, and the statements of the main module.
    fn program(ops: Vec<Op>) -> Program {
        Program {
            vars: vec![Var {
                name: "C".into(),
                ty: reference(1, true),
                storage: Storage::Global,
                shape: Shape::Scalar,
                conventional: false,
                instance: 0,
                sizing: qb64rust_ir::Sizing::Old,
            }],
            refs: vec![
                ref_type("Side", &[("sname", Ty::Str), ("cash", Ty::I32)]),
                ref_type(
                    "City",
                    &[
                        ("owner", reference(0, false)),
                        ("near", Ty::List(qb64rust_ir::ListId(0))),
                    ],
                ),
                ref_type("Army", &[("home", reference(1, false))]),
            ],
            lists: vec![reference(1, false)],
            main: Body {
                labels: Vec::new(),
                stmts: vec![Stmt {
                    span: Span::new(FileId(0), 0, 0),
                    line: 1,
                    include_line: None,
                    ops,
                    may_raise: false,
                    own: false,
                    checked: true,
                    next: None,
                    keeps: false,
                    catch: None,
                }],
            },
            ..Program::default()
        }
    }

    fn cpp(p: &Program) -> String {
        let f = crate::emit(p, "p.bas", &HashMap::new(), &crate::Resolved::default());
        f.files.into_iter().map(|(_, text)| text).collect()
    }

    /// Only a type whose fields lead back to it is tracked by the collector: `City`, through its list, not `Side`
    /// nor `Army`, which refers to a circle but is in none.
    #[test]
    fn the_tracked_types() {
        let p = program(Vec::new());
        let found: Vec<bool> = (0..3).map(|i| tracked(&p, RefId(i))).collect();
        assert_eq!(found, [false, true, false]);
    }

    /// A kind per shared record type: its bytes, whether it is tracked, and a `visit` for the tracked one alone. A
    /// program with no shared type has nothing of the helper.
    #[test]
    fn a_kind_for_each_type() {
        let text = cpp(&program(Vec::new()));
        assert!(
            text.contains("static qbr_rkind qbr_rkind_0={16,0,qbr_rkind_0_make,qbr_rkind_0_drop,NULL};"),
            "{text}"
        );
        assert!(
            text.contains("qbr_rkind_1={16,1,") && text.contains("qbr_rkind_1_drop,qbr_rkind_1_visit};"),
            "{text}"
        );
        assert!(text.contains("qbr_rkind_2={8,0,"), "{text}");
        let none = cpp(&Program::default());
        assert!(!none.contains("qbr_ref") && !none.contains("qbr_rkind"), "{none}");
    }

    /// A `NEW` is a temporary that the statement releases after the store, which counts the record; a store of
    /// `NOTHING` makes no temporary.
    #[test]
    fn a_new_record_is_released_after_its_statement() {
        let side = e(
            reference(0, false),
            ExprKind::New {
                id: RefId(0),
                fields: vec![(FieldId(1), e(Ty::I32, ExprKind::Int(5)))],
            },
        );
        let city = e(
            reference(1, false),
            ExprKind::New {
                id: RefId(1),
                fields: vec![(FieldId(0), side)],
            },
        );
        let place = || Place::Var(VarId(0));
        let text = cpp(&program(vec![Op::Assign {
            place: place(),
            value: city,
        }]));
        let store = text.find("qbr_ref_set(&(*__REF_C)").expect("the store");
        let release = text[store..].find("qbr_ref_temps_release(qbr_ref_base)");
        assert!(
            release.is_some() && text[store..].contains("qbr_ref_temp("),
            "{}",
            &text[store..]
        );

        let text = cpp(&program(vec![Op::Assign {
            place: place(),
            value: e(reference(1, true), ExprKind::Nothing),
        }]));
        let store = text.find("qbr_ref_set(&(*__REF_C)").expect("the store");
        let line = text[store..].lines().next().unwrap_or_default();
        assert!(line.contains("NULL"), "{line}");
        assert!(
            !text.contains("qbr_ref_temps_release(qbr_ref_base)"),
            "{}",
            &text[store..]
        );
    }
}
