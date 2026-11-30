//! The lookups in an enum's members (OpenSpec change `extensions-switch-enum`, design D8): `Hue(n)`, `Hue(name$)`,
//! `ENUMNAME$`, `ENUMVALID`, `PRINT` of an enum's value and the member of a `FOR EACH` pass. Each is a call of a
//! helper of `enum_rt.h` over the enum's tables, which [`tables`] writes after the bodies, for each enum a
//! program looks up. A program with no lookup gets no table and no helper. A value of an enum is a `LONG` here.

use crate::Emitter;
use crate::names::c_string;
use qb64rust_ir::{EnumId, EnumOp, Expr, Program};
use std::collections::BTreeSet;
use std::fmt::Write as _;

/// The helpers, C++ that goes into the program after the tables.
const RUNTIME: &str = include_str!("enum_rt.h");

impl Emitter<'_> {
    /// The C++ of a lookup of `op` in the enum `id` of the argument `arg`.
    pub(crate) fn enum_lookup(&mut self, id: EnumId, op: EnumOp, arg: &Expr) -> String {
        self.enums_used.insert(id.0);
        let x = self.value(arg);
        let k = id.0;
        let (v, s, n) = (
            format!("qbr_enum_v{k}"),
            format!("qbr_enum_s{k}"),
            format!("qbr_enum_n{k}"),
        );
        match op {
            EnumOp::FromNumber => format!("qbr_enum_from_i64({v},{n},(int64)({x}))"),
            EnumOp::FromUnsigned => format!("qbr_enum_from_u64({v},{n},(uint64)({x}))"),
            EnumOp::Valid => format!("qbr_enum_valid_i64({v},{n},(int64)({x}))"),
            EnumOp::ValidUnsigned => format!("qbr_enum_valid_u64({v},{n},(uint64)({x}))"),
            EnumOp::Name => format!("qbr_enum_name({v},{s},{n},{x})"),
            EnumOp::FromName => format!("qbr_enum_from_name({v},{s},{n},{x})"),
            EnumOp::Text => format!("qbr_enum_text({v},{s},{n},qbr_enum_t{k},{x})"),
            EnumOp::Ordinal => format!("{v}[({x})-1]"),
        }
    }
}

/// The tables of the enums `used`, then the helpers; nothing when no enum is looked up.
pub(crate) fn tables(p: &Program, used: &BTreeSet<u32>) -> String {
    if used.is_empty() {
        return String::new();
    }
    let mut out = String::new();
    for &k in used {
        let e = &p.enums[k as usize];
        let values: Vec<String> = e.members.iter().map(|m| m.value.to_string()).collect();
        let names: Vec<String> = e.members.iter().map(|m| c_string(m.name.as_bytes())).collect();
        writeln!(
            out,
            "static const int32 qbr_enum_v{k}[]={{{}}};\nstatic const char *const qbr_enum_s{k}[]={{{}}};\n\
             static const int32 qbr_enum_n{k}={};\nstatic const char *const qbr_enum_t{k}={};",
            values.join(","),
            names.join(","),
            e.members.len(),
            c_string(e.name.as_bytes())
        )
        .unwrap();
    }
    out.push_str(RUNTIME);
    out
}
