//! Procedures and bodies: signatures, prototypes, `main0.txt`, the per-procedure fragments, statements with their
//! labels, and `retK.txt`.

use crate::Emitter;
use crate::decl::{declare, dim_count, is_qbs, lock_slot};
use crate::names::{self, c_type, proc_name, var_name};
use qb64rust_base::to_u32;
use qb64rust_ir::{Body, LabelId, Op, Proc, ProcId, ProcKind, Storage, Ty, Var, numeric_types};
use std::fmt::Write as _;

/// The prologue of a procedure, after its signature line (`studies\02` §8, verbatim from the old compiler).
const PROLOGUE: &[&str] = &[
    "qbs *tqbs;",
    "ptrszint tmp_long;",
    "int32 tmp_fileno;",
    "uint32 qbs_tmp_base=qbs_tmp_list_nexti;",
    "uint8 *tmp_mem_static_pointer=mem_static_pointer;",
    "uint32 tmp_cmem_sp=cmem_sp;",
];

const PROLOGUE_AFTER_DATA: &[&str] = &[
    "mem_lock *sf_mem_lock;",
    "new_mem_lock();",
    "sf_mem_lock=mem_lock_tmp;",
    "sf_mem_lock->type=3;",
    "libqb_check_stack();",
    "if (is_error_pending()) goto exit_subfunc;",
];

const EPILOGUE_AFTER_FREE: &[&str] = &[
    "if ((tmp_mem_static_pointer>=mem_static)&&(tmp_mem_static_pointer<=mem_static_limit)) mem_static_pointer=tmp_mem_static_pointer; else mem_static_pointer=mem_static;",
    "cmem_sp=tmp_cmem_sp;",
];

impl<'a> Emitter<'a> {
    /// `int32 FUNC_F(int32*_FUNC_F_LONG_A,qbs*_FUNC_F_STRING_S)`; an array parameter is the descriptor of the
    /// array passed, `ptrszint*_FUNC_F_ARRAY_LONG_M`, a parameter of a user type the bytes of the place passed,
    /// `void*_FUNC_F_UDT_P`.
    fn signature(&self, proc: &Proc) -> String {
        let ret = match proc.kind {
            ProcKind::Sub => "void",
            // A record result: a block the FUNCTION makes and the caller frees (design D10 of `lists-and-maps`).
            ProcKind::Function(Ty::User(_)) => "void*",
            ProcKind::Function(t) => c_type(t.held_value()),
        };
        let params: Vec<String> = proc
            .params
            .iter()
            .map(|&id| {
                let v = self.p.var(id);
                let t = if v.is_array() {
                    "ptrszint*"
                } else if is_qbs(v.ty) {
                    "qbs*"
                } else if let t @ qb64rust_ir::collection_types!() = v.ty {
                    // The caller's list or map itself, as a string's `qbs*` (design D8 of `lists-and-maps`).
                    c_type(t)
                } else if let Ty::User(_) = v.ty {
                    "void*"
                } else {
                    &format!("{}*", c_type(v.ty))
                };
                format!("{t}{}", self.name(id))
            })
            .collect();
        format!("{ret} {}({})", proc_name(proc), params.join(","))
    }

    pub(crate) fn prototypes(&self) -> String {
        self.p
            .procs
            .iter()
            .filter(|q| q.external.is_none())
            .map(|q| format!("{};\n", self.signature(q)))
            .collect()
    }

    pub(crate) fn main0(&mut self) -> String {
        // Tells the runtime that this program tracks error locations itself (it does not: no `$ERRORLOCATION`),
        // so a critical error says "Enable $ErrorLocation:ON" as with the old compiler, instead of a line number
        // from the runtime's fallback for old executables (measured with `s11_on_error`, error 11). Runs once: a
        // handler's or an event's new entry into `QBMAIN` jumps past it (`mainerr.txt` and the event jumpers come
        // first in `qbx.cpp`, and each ends in a `goto`).
        let mut out = String::from("error_track_line(0,0,NULL);\nS_0:;\n");
        // A call-trace build: the thread that runs the main module has its row (`call_trace_rt.h`). It runs once,
        // as the line above does.
        if self.call_trace.is_some() {
            out.insert_str(0, "qbr_ct.main=1;\n");
        }
        let p = self.p;
        self.body(&p.main, 0, &mut out);
        out.push_str("sub_end();\nreturn;\n");
        if self.unwind {
            // A `RUN` in a procedure, once every active procedure has been left (`stmt.rs` `Op::Run`): the program
            // starts again as a `RUN` of the main module starts it, at the label of `qbr_run_target`'s entry of
            // `runline.txt`, or at the top for 0.
            self.func_decls
                .push("static int32 qbr_unwinding=0;\nstatic int32 qbr_run_target=0;\n".into());
            out.push_str("qbr_run:;\n");
            if self.call_trace.is_some() {
                out.push_str("qbr_ct_reset();\n");
            }
            if self.tries {
                out.push_str("qbr_try.state(0,0);\n");
            }
            out.push_str("qbr_diverged(46);\nqbr_unwinding=0;\nsub_run_init();\nsub_clear(NULL,NULL,NULL,NULL);\n");
            out.push_str(&self.console_again());
            out.push_str("run_from_line=qbr_run_target;\n#include \"runline.txt\"\ngoto S_0;\n");
        }
        out.push_str("}\n");
        out
    }

    /// In a program with a `RUN` in a procedure ([`Emitter::unwind`]), the test of the unwind that `RUN` starts: in a
    /// procedure, its exit; in the main module, the block at the end of `main0.txt` that runs the `RUN`. Written at
    /// each statement's event check (a `RUN` sets `qbevent`) and after each statement below `$CHECKING:OFF`, which
    /// has none; a procedure also tests it at its start. Empty in any other program.
    pub(crate) fn unwind_test(&self) -> &'static str {
        match (self.unwind, self.k) {
            (false, _) => "",
            (true, 0) => "if(qbr_unwinding)goto qbr_run;",
            (true, _) => "if(qbr_unwinding)goto exit_subfunc;",
        }
    }

    /// After `RUN` with a target, the console selected again as the output of a `$CONSOLE:ONLY` program, as its start
    /// selects it (`Op::SelectConsole`; the old compiler's `RUN` goes on in screen 0 of a window that does not exist,
    /// so every later line is lost: `verification\v62_g2`, `g3`; `studies\39` row 14, D-046). Nothing for another
    /// program.
    pub(crate) fn console_again(&self) -> String {
        if self.p.settings.console && !self.p.settings.window {
            "qbr_diverged(46);\nsub__dest(func__console());\nsub__source(func__console());\n".into()
        } else {
            String::new()
        }
    }

    /// `retK.txt` of the body just emitted, if it has a `RETURN` without label: pop the last return id and go back
    /// to its `GOSUB`, if that was made in this body; otherwise, or with no `GOSUB` pending, error 3. Id 0 (pushed by
    /// event dispatch, which this compiler does not have yet) returns from `QBMAIN` in the main module and is error 3
    /// in a procedure, as in the old compiler (`qb64pe.bas` 3311, 5433, 17588).
    pub(crate) fn take_ret(&mut self, k: usize) -> Option<String> {
        let cases = std::mem::take(&mut self.ret_cases);
        if !std::mem::take(&mut self.returns) {
            return None;
        }
        let zero = if k == 0 { "return;" } else { "error(3);" };
        Some(format!(
            "if (next_return_point){{\nnext_return_point--;\nswitch(return_point[next_return_point]){{\n\
             case 0:\n{zero}\nbreak;\n{cases}}}\n}}\nerror(3);\n"
        ))
    }

    /// `mainK.txt`, `dataK.txt` and `freeK.txt` of procedure `i`, the K-th program procedure (a library procedure
    /// has none).
    pub(crate) fn procedure(&mut self, i: usize, proc: &'a Proc, k: usize) -> (String, String, String) {
        // A standard module's procedure is the compiler's, as a built-in is (design D6 of `utf8-strings`): coverage
        // counts none of its statements, the value trace records none of its values and the call trace pushes no
        // frame for it, so no record names its file, which no disk holds.
        if self.standard_files.contains(&proc.file)
            && (self.trace.is_some() || self.coverage.is_some() || self.call_trace.is_some())
        {
            let taken = (self.trace.take(), self.coverage.take(), self.call_trace.take());
            let out = self.procedure(i, proc, k);
            (self.trace, self.coverage, self.call_trace) = taken;
            return out;
        }
        let (mut data, mut free) = (String::new(), String::new());
        let mine = |s: Storage| match s {
            Storage::Local(q) | Storage::Result(q) => q.0 as usize == i,
            Storage::Global | Storage::Static(_) | Storage::Param(_) | Storage::Temp(_) => false,
        };
        // The result first, then locals in order of creation.
        let mut per_call: Vec<(usize, &Var)> = proc.result.iter().map(|&r| (r.0 as usize, self.p.var(r))).collect();
        per_call.extend(
            self.p
                .vars
                .iter()
                .enumerate()
                .filter(|(_, v)| matches!(v.storage, Storage::Local(_)) && mine(v.storage)),
        );
        // Each one's declaration and allocation, the slots of the body placed among them once it is written.
        let mut allocs = Vec::new();
        for (i, v) in per_call {
            let n = var_name(self.p, v);
            allocs.push((i, format!("{}{}", declare(v, &n), self.alloc(v, &n))));
            if v.is_array() {
                // A local array: its block, if a statement allocated one, and the `_MEM` lock of its descriptor
                // (the descriptor itself lies in the static pool, which the epilogue gives back).
                free.push_str(&self.release(v, &n, false));
                writeln!(
                    free,
                    "free_mem_lock((mem_lock*)((ptrszint*){n})[{}]);",
                    lock_slot(dim_count(v))
                )
                .unwrap();
                continue;
            }
            // The result is returned with `qbs_maketmp`, so the caller's cleanup frees it.
            if is_qbs(v.ty) && !matches!(v.storage, Storage::Result(_)) {
                writeln!(free, "qbs_free({n});").unwrap();
            }
            // The strings and dynamic member arrays a local variable of a user type holds (its bytes lie in the
            // static pool).
            if let Ty::User(_) = v.ty {
                free.push_str(&self.free_value(v.ty, &format!("(char*){n}")));
            }
            // A local reference: its count. A result's is the caller's.
            if crate::refs::is_ref(v.ty) && !matches!(v.storage, Storage::Result(_)) {
                free.push_str(&self.free_value(v.ty, &format!("(char*){n}")));
            }
            // A local list or map, made anew at each call (spec `language/collections`, "The life of a collection").
            // A result is the caller's to free.
            if let t @ qb64rust_ir::collection_types!() = v.ty
                && !matches!(v.storage, Storage::Result(_))
            {
                free.push_str(&crate::collections::call(t, "free", &n));
            }
        }
        // A string argument that is a temporary, fixed-length or read-only is replaced by a copy for the call;
        // a fixed-length one gets the copy's final value back.
        for (j, &id) in proc.params.iter().enumerate() {
            let v = self.p.var(id);
            if v.is_array() || !is_qbs(v.ty) {
                continue;
            }
            let (n, old) = (self.name(id), format!("oldstr{j}"));
            write!(
                data,
                "qbs*{old}=NULL;\n\
                 if({n}->tmp||{n}->fixed||{n}->readonly){{\n\
                 {old}={n};\n\
                 if ({old}->cmem_descriptor){{\n\
                 {n}=qbs_new_cmem({old}->len,0);\n\
                 }}else{{\n\
                 {n}=qbs_new({old}->len,0);\n\
                 }}\n\
                 memcpy({n}->chr,{old}->chr,{old}->len);\n\
                 }}\n"
            )
            .unwrap();
            write!(
                free,
                "if({old}){{\nif({old}->fixed)qbs_set({old},{n});\nqbs_free({n});\n}}\n"
            )
            .unwrap();
        }
        data.push_str(&self.temps(Some(ProcId(to_u32(i)))));

        let mut main = String::new();
        let mut header = vec![format!("{}{{", self.signature(proc))];
        // A call-trace build's frame, first, so that every way to `exit_subfunc`, which pops it, comes after it
        // (design D1 of `call-trace`). Procedure K is frame procedure K + 1: 0 is the main module, 1 a handler.
        // The thread's state is taken once, as a variable of the function, so that the push and the pop declare
        // none and make no block of their own for a debugger (`call_trace_rt.h`).
        if self.call_trace.is_some() {
            header.push(format!(
                "qbr_ct_state &qbr_ct_s=qbr_ct;qbr_ct_push_to(qbr_ct_s,{},qbr_ct_s.site);",
                k + 1
            ));
        }
        header.extend(PROLOGUE.iter().map(|s| s.to_string()));
        let frame = self.try_frame(&proc.body);
        if !frame.is_empty() {
            header.push(frame.trim_end().to_string());
        }
        header.push(format!("#include \"data{k}.txt\""));
        header.extend(PROLOGUE_AFTER_DATA.iter().map(|s| s.to_string()));
        // While a `RUN` unwinds, a procedure called after it in the same expression (`f(1) + g(2)`, `f` running `RUN`)
        // leaves before its first statement (`studies\39` row 14, D-046).
        if self.unwind {
            header.push("if(qbr_unwinding)goto exit_subfunc;".to_string());
        }
        // Under the procedure's own file: a debugger's step into a procedure of an included file stops at its header
        // line first (design of `m5-debug-build-symbols`, "Measured").
        self.lines_in(Some(proc.file), proc.line, &header, &mut main);
        self.subfunc = Some(names::old_proc_name(proc));
        if let Some(t) = &mut self.trace {
            t.proc = Some(ProcId(to_u32(i)));
        }
        self.body(&proc.body, k, &mut main);
        if let Some(t) = &mut self.trace {
            t.proc = None;
        }
        self.subfunc = None;
        // In a debug build for Linux the label and a statement with code go under the line before the procedure's end,
        // so that every way out of the body (the loop's end, `if(!qbevent)break;`, `goto exit_subfunc`) meets there and
        // the end's line starts at code all of them run: with `g++` each way has a jump of its own, the first under
        // the end's line, and a breakpoint on `END SUB`, set at the line's first entry, was not hit by the usual one.
        // `clang` on Windows needs none, and with it splits the end's line in two (measured, task 4.2 of `m7-linux`).
        let mut footer = Vec::new();
        if self.debug && self.resolved.platform == qb64rust_base::Platform::Linux {
            main.push_str("exit_subfunc:;{volatile char qbr_join=0;(void)qbr_join;}\n");
        } else {
            footer.push("exit_subfunc:;".to_string());
        }
        if self.call_trace.is_some() {
            footer.push("qbr_ct_pop_from(qbr_ct_s);".to_string());
        }
        // A FUNCTION `f$n`: a copy of its n bytes, made before the epilogue releases the static pool they lie in (the
        // old compiler returns the fixed string itself, so a second call in the same expression overwrites the first
        // result: `DIVERGENCES-QB64PE.md` D-014).
        if let Some(r) = proc.result
            && let Ty::FixedStr(len) = self.p.var(r).ty
        {
            let n = self.name(r);
            footer.push(format!(
                "tqbs=qbs_new({len},1);memcpy(tqbs->chr,{n}->chr,{len});qbs_free({n});"
            ));
        }
        // A record result: a deep copy in a block of its own, made before the epilogue frees the result's strings
        // and lists and releases the static pool its bytes lie in (design D10 of `lists-and-maps`).
        if let Some(r) = proc.result
            && let t @ Ty::User(_) = self.p.var(r).ty
        {
            let (n, size) = (self.name(r), self.ty_size(t));
            self.pass_decls.push("void *qbr_result;\n".to_string());
            let make = self.new_value(t, "(char*)qbr_result");
            let copy = self.clone_value(t, "(char*)qbr_result", &format!("(char*){n}"));
            footer.push(format!(
                "qbr_result=malloc({size});memset(qbr_result,0,{size});{make}{copy}"
            ));
        }
        footer.push("free_mem_lock(sf_mem_lock);".to_string());
        footer.push(format!("#include \"free{k}.txt\""));
        footer.extend(EPILOGUE_AFTER_FREE.iter().map(|s| s.to_string()));
        if let Some(r) = proc.result {
            let n = self.name(r);
            footer.push(match self.p.var(r).ty {
                Ty::FixedStr(_) => "return tqbs;".to_string(),
                Ty::Str => format!("qbs_maketmp({n});return {n};"),
                // A reference with its count, which the caller's statement holds (design D7 of `ref-type`).
                numeric_types!() | Ty::Enum(_) | qb64rust_ir::ref_types!() => format!("return *{n};"),
                Ty::User(_) => "return qbr_result;".to_string(),
                // The list or map itself, which the caller holds and frees (design D10 of `lists-and-maps`).
                qb64rust_ir::collection_types!() => format!("return {n};"),
            });
        }
        footer.push("}".to_string());
        self.lines_in(Some(proc.end_file), proc.end_line, &footer, &mut main);
        let mut data = self.with_slots(allocs) + &data;
        for d in std::mem::take(&mut self.pass_decls) {
            data.push_str(&d);
        }
        free.push_str(&std::mem::take(&mut self.pass_frees).concat());
        (main, data, free)
    }

    /// Body number `k` (0 for the main module, K for procedure K). A statement that is not `checked` (below
    /// `$CHECKING:OFF`, design D3 and D4 of `m4-handlers-logging-checking`) is written alone, as the old compiler
    /// writes it there: no event check after it, no index checks ([`Emitter::checking`]), and none at its label.
    fn body(&mut self, b: &'a Body, k: usize, out: &mut String) {
        self.body = b;
        self.k = k;
        for (i, s) in b.stmts.iter().enumerate() {
            self.labels(i, out);
            let mut body = Vec::new();
            self.stmt_at = (Some(s.span.file), s.line, s.include_line);
            self.checking = s.checked;
            self.keeps = s.keeps;
            // Whether an earlier operation of the statement may have left an error pending.
            let mut raised = false;
            if let Some(c) = &mut self.call_trace {
                c.called = false;
            }
            let standard = self.standard_files.contains(&s.span.file);
            let args = self.evnt_args(Some(s.span.file), s.line, s.include_line);
            self.try_test = self.try_test_at(s.catch, &args);
            self.try_to = s.catch;
            // What the lowering makes of `TRY`, `CATCH`, `FINALLY` and `END TRY`: no statement of the source, and an
            // error that is pending there waits for the next one, but for the tests of `TryStart`, `TryEnd` and
            // `FinallyEnd`.
            if s.own
                && matches!(
                    s.ops[0],
                    Op::TryStart
                        | Op::TryState { .. }
                        | Op::TryEnd
                        | Op::Catch { .. }
                        | Op::Finally { .. }
                        | Op::FinallyEnd { .. }
                )
            {
                for op in &s.ops {
                    self.op(op, false, &mut body);
                }
                self.lines_in(Some(s.span.file), s.line, &body, out);
                continue;
            }
            for (k, op) in s.ops.iter().enumerate() {
                self.last = s.checked && !standard && self.trace.is_none() && k + 1 == s.ops.len();
                // A value-trace build counts the operation's bulk stores and stores at an address before it, and
                // writes after it the reads and counters of the calls in its values (`trace.rs`). A line left over
                // here came from C++ written outside this loop, and would land after the wrong operation.
                debug_assert!(
                    self.trace.as_ref().is_none_or(|t| t.after.is_empty()),
                    "a value-trace build's after-call lines were left before {op:?}"
                );
                self.trace_untraced_op(op, &mut body);
                let before = body.len();
                self.op(op, raised, &mut body);
                if let Some(t) = &mut self.trace {
                    body.append(&mut t.after);
                }
                assert!(
                    !self.trace_expected(op) || body[before..].iter().any(|l| l.contains("qbr_trc_")),
                    "a value-trace build wrote no record call for a store by name: {op:?}"
                );
                raised |= op.may_raise();
            }
            let file = Some(s.span.file);
            // A coverage build counts the statement before it runs, outside its `do{…}while(r);`, so a retry by the
            // runtime is not counted again.
            let mut count: Vec<String> = self.coverage.as_mut().and_then(|c| c.count(s)).into_iter().collect();
            // A call-trace build's statement that calls a procedure of the program stores its site first, for the
            // frame the call pushes (design D2 of `call-trace`).
            if let Some(c) = self.call_trace.as_mut().filter(|c| c.called) {
                count.push(c.store(s.span.file, s.line));
            }
            // Under `$ERRORLOCATION:ON` the old compiler records the statement's line before its code, after any
            // label's, for every source statement, block headers, branches and closers included, and not for a
            // label or the `$CONSOLE:ONLY` switch (design D6 of `m4-builtins-remaining`; its C++ of
            // `verification\v58_e26`): `error_track_line(line,0,NULL);` in the main file, and in an included file
            // the main file's line, the file's line and its name, as `evnt` gets them.
            if self.p.settings.error_location && !standard && !matches!(s.ops[..], [Op::SelectConsole]) {
                count.push(format!(
                    "error_track_line({});",
                    self.track_args(file, s.line, s.include_line)
                ));
            }
            // A statement of a standard module is written alone too, with its index checks.
            if !s.checked || standard {
                body.splice(0..0, count);
                // A `RUN` in a procedure this statement calls, in a CALL or in an expression, unwinds: a statement
                // below `$CHECKING:OFF` has no event check, so its test stands after it ([`Emitter::unwind_test`]).
                let test = self.unwind_test();
                if !test.is_empty() {
                    body.push(test.to_string());
                }
                // An error waits for a checked statement, so the stores it leaves out are left out here.
                if let Some(end) = s.next.filter(|_| s.keeps) {
                    body.push(format!("if(is_error_pending())goto {};", self.local_label(end)));
                }
                self.lines_in(file, s.line, &body, out);
                continue;
            }
            let mut lines: Vec<String> = count;
            // With the fix `checking-on-service` (`studies\39` row 19), the first checked statement after unchecked
            // ones services an error they left pending before its own code, as a checked label does: `RESUME NEXT`
            // and `RESUME` both go on with it. Without the fix the error is serviced at its end, so `RESUME NEXT`
            // skips it (`verification\v50_c_checking`). An event that came due meanwhile, with no error, waits for the
            // statement's end as before.
            if i > 0
                && !b.stmts[i - 1].checked
                && self
                    .p
                    .settings
                    .fixes
                    .is_on(qb64rust_base::fixes::Fix::CheckingOnService)
            {
                lines.push(format!(
                    "if(qbevent&&is_error_pending()){{{}evnt({args});r=0;}}",
                    self.try_test
                ));
            }
            lines.push("do{".to_string());
            lines.extend(body);
            // With the fix `resume-after-block` (`studies\39` row 1), a block header's test whose condition raised: after
            // `RESUME NEXT` (no retry) the program goes on at the end of the block.
            let event = match s.next {
                Some(end) => format!(
                    "{{int32 qbr_was=is_error_pending();evnt({args});if(qbr_was&&!r)goto {};}}",
                    self.local_label(end)
                ),
                None => format!("evnt({args});"),
            };
            lines.push(format!(
                "if(!qbevent)break;{}{}{event}}}while(r);",
                self.unwind_test(),
                self.try_test
            ));
            self.lines_in(file, s.line, &lines, out);
        }
        self.labels(b.stmts.len(), out);
        debug_assert!(
            self.trace.as_ref().is_none_or(|t| t.after.is_empty()),
            "a value-trace build's after-call lines were left at the end of body {k}"
        );
        // What is written outside a body (the epilogue, the data fragment) is checked.
        self.checking = true;
        self.keeps = false;
    }

    /// The labels that stand before statement `at`; a line number with the old compiler's store of `last_line`
    /// (for `ERL`, `qb64pe.bas` 3979, also below `$CHECKING:OFF`), and a user label with its event check where it is
    /// `checked`.
    fn labels(&self, at: usize, out: &mut String) {
        for (i, l) in self.body.labels.iter().enumerate().filter(|(_, l)| l.at == at) {
            let mut lines = vec![format!("{}:;", self.local_label(LabelId(to_u32(i))))];
            if let Some(n) = &l.line_number {
                lines.push(format!("last_line={n};"));
            }
            if l.name.is_some() && l.checked {
                let args = self.evnt_args(l.file, l.line, l.include_line);
                lines.push(format!(
                    "if(qbevent){{{}evnt({args});r=0;}}",
                    self.try_test_at(l.catch, &args)
                ));
            }
            self.lines_in(l.file, l.line, &lines, out);
        }
    }
}
