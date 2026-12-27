//! `COMMON` and `CHAIN`: the fragments `chain.txt`, which `sub_chain` of `qbx.cpp` runs to save the `COMMON` values,
//! and `inpchain.txt`, which `chain_input` runs at the start of the program chained to. The bytes, and the helpers over
//! them, are in `chain_rt.h`. A program without `COMMON` gets none of it.

use crate::Emitter;
use crate::decl::{count_of, dim_slot};
use qb64rust_ir::{AllocMode, Program, Ty, VarId};
use std::fmt::Write as _;

const RUNTIME: &str = include_str!("chain_rt.h");

/// The name of what the program keeps of the array `n`, which it never gives bounds.
fn kept(n: &str) -> String {
    format!("qbr_chain_kept_{n}")
}

/// Whether the program never gives the array bounds nor an index, so that its number of dimensions is not known.
fn is_bare(p: &Program, id: VarId) -> bool {
    p.var(id).is_array() && p.var(id).dim_count().is_none()
}

impl Emitter<'_> {
    /// The helpers for `global.txt`, with the kept bytes of each array that has no bounds in this program.
    pub(crate) fn chain_globals(&self) -> String {
        if self.p.commons.is_empty() {
            return String::new();
        }
        let mut out = String::from(RUNTIME);
        for &id in self.p.commons.iter().filter(|&&id| is_bare(self.p, id)) {
            writeln!(out, "static qbr_chain_kept {}={{NULL,0}};", kept(&self.name(id))).unwrap();
        }
        out
    }

    /// `chain.txt`: the values in the order of the `COMMON` lines, into the file `FF`.
    pub(crate) fn chain_save(&self) -> String {
        let mut out = String::new();
        for &id in &self.p.commons {
            let (v, n) = (self.p.var(id), self.name(id));
            let Some(dims) = v.dim_count() else {
                if v.is_array() {
                    let k = kept(&n);
                    writeln!(out, "qbr_chain_put32(FF,2);\nqbr_chain_put(FF,{k}.data,{k}.size);").unwrap();
                } else {
                    out.push_str("qbr_chain_put32(FF,1);\n");
                    if v.ty == Ty::Str {
                        writeln!(out, "qbr_chain_put_string(FF,{n});").unwrap();
                    } else {
                        let size = self.ty_size(v.ty);
                        let at = self.chain_scalar(id);
                        writeln!(
                            out,
                            "qbr_chain_put64(FF,{});\nqbr_chain_put(FF,{at},{size});",
                            u64::from(size) * 8
                        )
                        .unwrap();
                    }
                }
                continue;
            };
            // An array without elements is its command alone.
            writeln!(out, "qbr_chain_put32(FF,2);\nif ({n}[2]&1){{").unwrap();
            if v.ty == Ty::Str {
                out.push_str("qbr_chain_put32(FF,4);\n");
            } else {
                writeln!(
                    out,
                    "qbr_chain_put32(FF,3);\nqbr_chain_put64(FF,{});",
                    u64::from(self.ty_size(v.ty)) * 8
                )
                .unwrap();
            }
            writeln!(out, "qbr_chain_put32(FF,{dims});").unwrap();
            for k in 0..dims {
                let s = dim_slot(dims, k);
                writeln!(
                    out,
                    "qbr_chain_put64(FF,{n}[{s}]);\nqbr_chain_put64(FF,{n}[{s}]+{n}[{}]-1);",
                    s + 1
                )
                .unwrap();
            }
            let count = count_of(dims, &n);
            if v.ty == Ty::Str {
                writeln!(
                    out,
                    "for (bytei=0;bytei<{count};bytei++) qbr_chain_put_string(FF,((qbs**)({n}[0]))[bytei]);"
                )
                .unwrap();
            } else {
                let size = self.ty_size(v.ty);
                writeln!(out, "qbr_chain_put(FF,(void*)({n}[0]),(int64)({count})*{size});").unwrap();
            }
            out.push_str("}\n");
        }
        out
    }

    /// `inpchain.txt`: reads what [`Self::chain_save`] wrote. `int32val` holds the command to read next.
    pub(crate) fn chain_load(&self) -> String {
        let mut out = String::new();
        for &id in &self.p.commons {
            let (v, n) = (self.p.var(id), self.name(id));
            let Some(dims) = v.dim_count() else {
                if v.is_array() {
                    writeln!(
                        out,
                        "if (int32val==2) int32val=qbr_chain_keep_array(FF,&{},qbr_chain_get32(FF));",
                        kept(&n)
                    )
                    .unwrap();
                    continue;
                }
                out.push_str("if (int32val==1){\n");
                if v.ty == Ty::Str {
                    writeln!(out, "qbr_chain_get_string(FF,{n});").unwrap();
                } else {
                    let at = self.chain_scalar(id);
                    writeln!(
                        out,
                        "qbr_chain_get64(FF);\nqbr_chain_get(FF,{at},{});",
                        self.ty_size(v.ty)
                    )
                    .unwrap();
                }
                out.push_str("int32val=qbr_chain_get32(FF);\n}\n");
                continue;
            };
            let command = if v.ty == Ty::Str { 4 } else { 3 };
            writeln!(
                out,
                "if (int32val==2){{\nint32val=qbr_chain_get32(FF);\nif (int32val=={command}){{"
            )
            .unwrap();
            if v.ty != Ty::Str {
                out.push_str("qbr_chain_get64(FF);\n");
            }
            writeln!(
                out,
                "qbr_chain_get32(FF);\nint64 chain_bound[{}];\nqbr_chain_get(FF,chain_bound,{});",
                2 * dims,
                16 * dims
            )
            .unwrap();
            let bounds: Vec<(String, String)> = (0..dims)
                .map(|k| (format!("chain_bound[{}]", 2 * k), format!("chain_bound[{}]", 2 * k + 1)))
                .collect();
            let mut lines = Vec::new();
            self.allocate_with(v.ty, &n, &bounds, AllocMode::Redim, &mut lines);
            for line in lines {
                out.push_str(&line);
                out.push('\n');
            }
            let count = count_of(dims, &n);
            if v.ty == Ty::Str {
                writeln!(
                    out,
                    "for (bytei=0;bytei<{count};bytei++) qbr_chain_get_string(FF,((qbs**)({n}[0]))[bytei]);"
                )
                .unwrap();
            } else {
                let size = self.ty_size(v.ty);
                writeln!(out, "qbr_chain_get(FF,(void*)({n}[0]),(int64)({count})*{size});").unwrap();
            }
            out.push_str("int32val=qbr_chain_get32(FF);\n}\n}\n");
        }
        out
    }

    /// Where the bytes of a scalar that is no `STRING` lie.
    fn chain_scalar(&self, id: VarId) -> String {
        let n = self.name(id);
        if matches!(self.p.var(id).ty, Ty::FixedStr(_)) {
            format!("{n}->chr")
        } else {
            n
        }
    }
}
