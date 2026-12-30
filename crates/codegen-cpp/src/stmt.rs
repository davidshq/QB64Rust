//! Operations: one IR operation as C++ lines of its statement, stores by the rule of their place.

use crate::Emitter;
use crate::decl::{Part, dim_count, dim_slot, is_qbs};
use crate::names::{c_type, escape_string, int_const, proc_name};
use crate::place::fixed_at;
use crate::refs::put;
use crate::trace::Read;
use qb64rust_ir::{
    ArrayRef, ErrorTo, Event, EventHandler, Expr, ExprKind, Facts, LabelId, LogLevel, MemberId, OnError, Op, Place,
    PrintTo, Resume, RunTarget, Ty, When,
};
use std::fmt::Write as _;

impl Emitter<'_> {
    /// The handler number of a label, assigned on first use.
    fn handler(&mut self, l: LabelId) -> usize {
        match self.handlers.iter().position(|&h| h == l) {
            Some(i) => i + 1,
            None => {
                self.handlers.push(l);
                self.handlers.len()
            }
        }
    }

    /// The exit code of `END n` and `SYSTEM n`, as the old compiler writes it (`qb64pe.bas` 9850–9895; design D5 of
    /// `m3-asserts-debug-zlib`): a pending error is serviced first (the event check of the statement's line, with the
    /// included file's name when it stands in one), then the code is stored into libqb's `exit_code`.
    fn exit_code(&mut self, code: Option<&Expr>, out: &mut Vec<String>) {
        if let Some(code) = code {
            let (file, line, include_line) = self.stmt_at;
            out.push(format!(
                "if(qbevent){{evnt({});}}",
                self.evnt_args(file, line, include_line)
            ));
            out.push(format!("exit_code={};", self.value(code)));
            if code.may_raise() && !self.try_test.is_empty() {
                out.push(self.try_test.clone());
            } else if let ExprKind::Convert { how, .. } = &code.kind
                && how.may_raise()
            {
                // In the edition `next` a code that a `LONG` does not hold raises error 6, and the program must not
                // end before it is serviced.
                out.push(format!(
                    "if(qbevent){{evnt({});}}",
                    self.evnt_args(file, line, include_line)
                ));
            }
        }
    }

    /// One operation. `raised`: an earlier operation of the statement may have raised, so a jump checks for a
    /// pending error (design D9). An operation written as one call has the holds of its group as lines before it
    /// (`order.rs`).
    ///
    /// The references the operation holds ([`Emitter::ref_temp`]) are released after it.
    pub(crate) fn op(&mut self, op: &Op, raised: bool, out: &mut Vec<String>) {
        self.op_held(op, raised, out);
        if self.take_ref_temps() {
            out.push("qbr_ref_temps_release(qbr_ref_base);".into());
        }
        out.append(&mut self.ref_colls);
    }

    /// [`Self::op`] with the holds of its group.
    fn op_held(&mut self, op: &Op, raised: bool, out: &mut Vec<String>) {
        if let Op::Call { proc, args } = op {
            self.note_lent(*proc, args);
        }
        if self.abandons()
            && (raised || op.may_raise())
            && let Some(parts) = crate::order::acting_parts(self.order_ctx(), op)
        {
            let holds = self.hold_parts(&parts, true);
            // A part without an error to raise leaves nothing to test for.
            if raised || !holds.is_empty() {
                out.extend(holds.into_iter().map(|h| format!("{h};")));
                out.push("if (!is_error_pending()){".into());
                self.op_of(op, raised, out);
                self.release_holds(&parts);
                // The temporary strings of the parts go whether the call was made or not.
                let cleanup = out.pop_if(|l| l == "qbs_cleanup(qbs_tmp_base,0);");
                out.push("}".into());
                out.extend(cleanup);
                return;
            }
            self.release_holds(&parts);
        }
        match crate::order::op_group(self.order_ctx(), op) {
            crate::order::OpGroup::Call(parts) => {
                let holds = self.hold(&parts);
                out.extend(holds.into_iter().map(|h| format!("{h};")));
                self.op_of(op, raised, out);
                self.release_holds(&parts);
            }
            crate::order::OpGroup::None | crate::order::OpGroup::PerCall => self.op_of(op, raised, out),
        }
    }

    /// [`Self::op`] of the operation itself.
    fn op_of(&mut self, op: &Op, raised: bool, out: &mut Vec<String>) {
        let unless_error = if raised { "if (!is_error_pending()) " } else { "" };
        match op {
            Op::SelectConsole => {
                out.push("sub__dest(func__console());".into());
                out.push("sub__source(func__console());".into());
            }
            Op::End(code) => {
                self.exit_code(code.as_ref(), out);
                out.push("sub_end();".into());
            }
            Op::System(code) => {
                self.exit_code(code.as_ref(), out);
                out.push("if (sub_gl_called) error(271);".into());
                out.push("close_program=1;".into());
                out.push("end();".into());
            }
            // `qb64pe.bas` 9918–9919. In a program with `SUB _GL`, `STOP` inside it ends with error 271 as `END` and
            // `SYSTEM` do there, where the old compiler's program hangs (`DIVERGENCES-QB64PE.md` D-036; measured,
            // `verification\v59_f9`); every other program's C++ is the old compiler's.
            Op::Stop => {
                if self.p.settings.runtime_parts.contains(&qb64rust_ir::RuntimePart::Gl) {
                    out.push("if (sub_gl_called){qbr_diverged(36);error(271);}".into());
                }
                out.push("close_program=1;".into());
                out.push("end();".into());
            }
            Op::Exit => out.push("goto exit_subfunc;".into()),
            Op::SetHandler(Some(l)) => {
                let n = self.handler(*l);
                out.push(format!("error_goto_line={n};"));
            }
            Op::SetHandler(None) => {
                out.push("error_goto_line=0;".into());
                out.push("qbs_set(error_handler_history, qbs_new_txt_len(\"\", 0));".into());
            }
            // The handler chain as the old compiler writes it (`qb64pe.bas` 10066–10068, 10106–10110): the history
            // is a string of handler numbers, each followed by `|`, the last kept first.
            Op::NewHandler(l) => {
                let n = self.handler(*l);
                out.push(
                    "qbs_set(error_handler_history, qbs_add(qbs_add(qbs_str((int32)(error_goto_line)), \
                     qbs_new_txt_len(\"|\", 1)), error_handler_history));"
                        .into(),
                );
                out.push("qbs_cleanup(qbs_tmp_base, 0);".into());
                out.push(format!("error_goto_line={n};"));
            }
            Op::LastHandler => {
                out.push("error_goto_line = qbr(qbs_val<uint64_t>(error_handler_history));".into());
                out.push(
                    "qbs_set(error_handler_history, func_mid(error_handler_history, func_instr(NULL, \
                     error_handler_history, qbs_new_txt_len(\"|\", 1), 0) + 1 , NULL, 0));"
                        .into(),
                );
                out.push("qbs_cleanup(qbs_tmp_base, 0);".into());
            }
            Op::Raise(v) => {
                let n = self.error_number(v);
                out.push(format!("error({n});"));
                if v.uses_strings(self.p) {
                    out.push("qbs_cleanup(qbs_tmp_base,0);".into());
                }
            }
            // libqb keeps the message (`qb64rust-error-message.cpp`), unless a part raised an error.
            Op::RaiseText(v, message) => {
                let (n, text) = (self.error_number(v), self.value(message));
                out.push(format!("{{int32 raised={n};qb64rust_error(raised,{text});}}"));
                out.push("qbs_cleanup(qbs_tmp_base,0);".into());
            }
            // As the old compiler writes it (`emit\logging.bas`): libqb's macro with the file, the procedure's C name
            // (or "Main QB64 Code") and the line in that file, the two names escaped as its `escapeString$` does.
            Op::Log { level, msg } => {
                let (file, line, _) = self.stmt_at;
                let file = file
                    .and_then(|f| self.log_files.get(&f))
                    .unwrap_or(&self.log_main)
                    .clone();
                let func = escape_string(self.subfunc.as_deref().unwrap_or("Main QB64 Code").as_bytes());
                let entry = match level {
                    LogLevel::Trace => "trace",
                    LogLevel::Info => "info",
                    LogLevel::Warn => "warn",
                    LogLevel::Error => "error",
                };
                out.push(format!("sub__log{entry}({file}, {func}, {line}, {});", self.value(msg)));
                if msg.uses_strings(self.p) {
                    out.push("qbs_cleanup(qbs_tmp_base,0);".into());
                }
            }
            // As the old compiler writes `RUN` (`qb64pe.bas` 9764–9836; read with `-z`, design D5 of
            // `m4-statements-metacommands`): from a procedure a label is reached through a new run of the main
            // module and an entry of `runline.txt`, which `QBMAIN` includes at its start.
            Op::Run(RunTarget::File(f)) => out.push(format!("sub_run({});", self.value(f))),
            // In a procedure (`studies\39` row 14, `DIVERGENCES-QB64PE.md` D-046), where the old compiler calls `QBMAIN`
            // again inside the procedure, so the stack grows with each `RUN` and the procedures' strings stay
            // (`verification\v62_g1`: "Out of stack space" after about 2,400 runs from a SUB): the target is kept,
            // every active procedure is left through its exit, and the main module runs the `RUN` (`procs.rs`
            // `main0`). In a `$CONSOLE:ONLY` program the console is the output again after a `RUN` with a target.
            Op::Run(t) if self.k != 0 => {
                let target = match t {
                    RunTarget::Restart => 0,
                    RunTarget::Label(l) => {
                        self.runs += 1;
                        let n = self.runs;
                        let label = self.label_name(*l);
                        writeln!(
                            self.run_lines,
                            "if (run_from_line=={n}){{run_from_line=0;goto {label};}}"
                        )
                        .unwrap();
                        n
                    }
                    RunTarget::File(_) => unreachable!("matched above"),
                };
                out.push(format!("qbr_run_target={target};"));
                out.push("qbr_unwinding=1;".into());
                out.push("qbevent=1;".into());
                out.push("goto exit_subfunc;".into());
            }
            Op::Run(t) => {
                if self.call_trace.is_some() {
                    out.push("qbr_ct_reset();".into());
                }
                out.push("sub_run_init();".into());
                out.push("sub_clear(NULL,NULL,NULL,NULL);".into());
                match t {
                    RunTarget::Restart => out.push("goto S_0;".into()),
                    RunTarget::Label(l) => {
                        let console = self.console_again();
                        out.extend(console.lines().map(str::to_string));
                        out.push(format!("goto {};", self.label_name(*l)));
                    }
                    RunTarget::File(_) => unreachable!("matched above"),
                }
            }
            Op::PaletteUsing { array, index, bits } => {
                let bytes = self.block(*array, index);
                out.push(format!("sub_paletteusing({bytes},{bits});"));
            }
            // In a procedure, `RESUME` and `RESUME NEXT` leave it through its exit, as `EXIT SUB` does, so that its
            // strings are freed and the locks of its locals released (`studies\39` row 13, `DIVERGENCES-QB64PE.md`
            // D-045); the old compiler's bare `return;` skips that (`verification\v62_f5`). In the main module,
            // `return` leaves the handler's `evnt` call as the old compiler's does.
            Op::Resume(r) => {
                let leave = if self.k == 0 {
                    "return;"
                } else {
                    "qbr_diverged(45); goto exit_subfunc;"
                };
                // A call-trace build takes the handler's frame off. `RESUME label` in the main module leaves the
                // code that raised the error, so its frames go too (design D5 of `call-trace`).
                let frames = match (self.call_trace.is_some(), r, self.k) {
                    (false, ..) => "",
                    (true, Resume::To(_), 0) => "qbr_ct_reset(); ",
                    (true, ..) => "qbr_ct_resume(); ",
                };
                let then = match r {
                    Resume::Retry => {
                        format!("{frames}error_retry=1; qbevent=1; error_handling=0; error_err=0; {leave}")
                    }
                    Resume::Next => format!("{frames}error_handling=0; error_err=0; {leave}"),
                    // A label of the body it stands in, as `RESUME label` in a SUB names the SUB's own.
                    Resume::To(l) => format!("{frames}error_handling=0; error_err=0; goto {};", self.local_label(*l)),
                };
                out.push(format!("if (!error_handling){{error(20);}}else{{{then}}}"));
            }
            Op::Assign { place, value } => {
                self.guard = self.keeps && (raised || op.may_raise());
                self.assign(place, value, out);
                self.guard = false;
            }
            Op::CopyWhole { from, to } => {
                self.guard = self.keeps && (raised || op.may_raise());
                self.copy_whole(from, to, out);
                self.guard = false;
            }
            Op::Allocate { array, bounds, mode } => self.allocate(array, bounds, *mode, out),
            Op::Clear {
                array: ArrayRef::Var(array),
            } => self.clear_array(*array, out),
            Op::Clear {
                array: ArrayRef::Member { base, member },
            } => self.clear_member_array(base, *member, out),
            Op::Release { array } => self.release_array(array, out),
            Op::Reset { var } => self.reset(*var, out),
            Op::EraseParam { array } => self.erase_param(*array, out),
            Op::CopyArray { from, to } => self.copy_array(from, to, out),
            Op::ArrayCopy {
                from,
                to,
                ranges,
                starts,
            } => self.array_copy((from, to), ranges, starts, out),
            // The builtin tests the true sum against the type of `next`, the counter's.
            Op::NextCount {
                value,
                step,
                next,
                counter,
                fits,
            } => {
                let (v, by) = (self.value(value), self.value(step));
                let (next, fits) = (self.scalar(*next), self.scalar(*fits));
                if counter.is_float() {
                    out.push(format!("{next}={v}+{by};"));
                    out.push(format!("{fits}=-!!__builtin_isfinite(({})({next}));", c_type(*counter)));
                } else {
                    out.push(format!("{fits}=-(!__builtin_add_overflow({v},{by},&({next})));"));
                }
            }
            Op::AssignAll(stores) => {
                for (place, value) in stores {
                    self.assign(&Place::Var(*place), value, out);
                }
            }
            // As at a checked label: `RESUME` goes on with the block too.
            Op::TryStart => out.push(self.try_service()),
            Op::TryState { level, takes } => out.push(self.try_state("state", *level, *takes)),
            // An error of this statement itself, which nobody waits for, is handled at its end, where `RESUME` may run it
            // again.
            Op::TryEnd if matches!(self.try_to, Some(ErrorTo::Finally(_))) && !(raised && self.checking) => {
                out.push(self.try_service());
            }
            Op::TryEnd => out.push(self.try_test.clone()),
            Op::Catch { level, takes } => out.push(self.try_state("take", *level, *takes)),
            Op::Leave { slot, way, to } => out.push(format!(
                "{unless_error}{{qbr_try.leave({slot},{way});goto {};}}",
                self.local_label(*to)
            )),
            Op::Finally { slot, level, takes } => {
                out.push(format!(
                    "qbr_try.start({slot});{}",
                    self.try_state("state", *level, *takes)
                ));
            }
            Op::FinallyEnd { slot, ways, .. } => out.push(self.finally_end(*slot, ways, self.try_to)),
            Op::Jump(l) => out.push(format!("{unless_error}goto {};", self.local_label(*l))),
            Op::Branch {
                cond,
                when,
                to,
                on_error,
            } => {
                let mut c = self.value(cond);
                if cond.uses_strings(self.p) {
                    c = format!("qbs_cleanup(qbs_tmp_base,{c})");
                }
                if self.take_ref_temps() {
                    c = format!("qbr_ref_temps_after(qbr_ref_base,{c})");
                }
                if !self.ref_colls.is_empty() {
                    let frees = std::mem::take(&mut self.ref_colls).concat();
                    c = format!("[&]{{auto qbr_c={c};{frees}return qbr_c;}}()");
                }
                let test = match when {
                    When::Zero => format!("!({c})"),
                    When::NonZero => format!("({c})"),
                };
                // The condition is evaluated first, so a raising condition never jumps.
                // One that goes by the placeholder value would leave the statement before its test for a `TRY` block
                // (design D7 of `try-catch`), so it stands here too.
                let tried = !self.try_test.is_empty() && (raised || cond.may_raise());
                let test = match on_error {
                    OnError::Skip => format!("({test})&&(!is_error_pending())"),
                    OnError::UseValue if tried => {
                        out.push(format!("{{bool qbr_go={test};{}", self.try_test));
                        "qbr_go".to_string()
                    }
                    OnError::UseValue => test,
                };
                let end = if test == "qbr_go" { "}" } else { "" };
                // A value-trace build reads the variables the condition's calls were given by reference before the
                // jump, which would skip the lines after the operation (design D1 of `value-trace`).
                let after = self
                    .trace
                    .as_mut()
                    .map(|t| std::mem::take(&mut t.after))
                    .unwrap_or_default();
                if after.is_empty() {
                    out.push(format!("if ({test}) goto {};{end}", self.local_label(*to)));
                } else {
                    out.push(format!("{{bool qbr_trc_taken={test};"));
                    out.extend(after);
                    out.push(format!("if (qbr_trc_taken) goto {};}}{end}", self.local_label(*to)));
                }
            }
            Op::Gosub(l) => {
                self.gosubs += 1;
                let g = self.gosubs;
                // A call-trace build reads a pending GOSUB's line from this id (design D4 of `call-trace`).
                if let Some(c) = &mut self.call_trace {
                    let file = self.stmt_at.0.unwrap_or(c.main());
                    c.gosub(g, file, self.stmt_at.1);
                }
                // With an error pending the jump is not taken and nothing is pushed.
                if raised {
                    out.push("if (!is_error_pending()){".into());
                }
                out.push(format!("return_point[next_return_point++]={g};"));
                out.push("if (next_return_point>=return_points) more_return_points();".into());
                out.push(format!("goto {};", self.local_label(*l)));
                if raised {
                    out.push("}".into());
                }
                out.push(format!("RETURN_{g}:;"));
                writeln!(self.ret_cases, "case {g}:\ngoto RETURN_{g};\nbreak;").unwrap();
            }
            Op::Return(None) => {
                self.returns = true;
                out.push(format!("#include \"ret{}.txt\"", self.k));
            }
            // The decrement is guarded, unlike the old compiler's, whose counter wrapped below zero (DIVERGENCES-QB64PE.md
            // D-003).
            Op::Return(Some(l)) => {
                out.push("if (!next_return_point){qbr_diverged_on(3);error(3);} else next_return_point--;".into());
                out.push(format!("goto {};", self.label_name(*l)));
            }
            // As the old compiler writes it (`qb64pe.bas` 10687–10766; its C++ of `verification\v61_c4`): each
            // argument's offset in `dblock`, a value's through a slot there, then the call with their number.
            Op::CallAbsolute { args, offset } => {
                for (i, a) in args.iter().enumerate() {
                    let at = match a {
                        qb64rust_ir::AbsArg::Address(e) => self.value(e),
                        qb64rust_ir::AbsArg::Value(v, made) => {
                            let n = self.cmem_slot(v.ty, *made);
                            format!("(uint16)(((uint8*)&(*{n}={}))-((uint8*)dblock))", self.value(v))
                        }
                    };
                    out.push(format!("call_absolute_offsets[{i}]={at};"));
                }
                out.push(format!("call_absolute({},{});", args.len(), self.value(offset)));
            }
            Op::Call { proc, args } => {
                let q = self.p.proc(*proc);
                if q.external.is_some() {
                    let call = self.library_call(*proc, args);
                    out.push(format!("{call};"));
                } else {
                    let (a, backs) = self.args(*proc, args);
                    out.push(format!("{}({a});", proc_name(q)));
                    out.extend(backs.into_iter().map(|b| format!("{b};")));
                    self.trace_call(*proc, args);
                    if let Some(c) = &mut self.call_trace {
                        c.called = true;
                    }
                }
                let string_param = |v: &qb64rust_ir::Var| !v.is_array() && is_qbs(v.ty);
                let strings = args.iter().any(|a| a.uses_strings(self.p))
                    || q.params.iter().any(|&v| string_param(self.p.var(v)));
                if strings {
                    out.push("qbs_cleanup(qbs_tmp_base,0);".into());
                }
            }
            Op::Builtin { id, args } => self.stmt_call(*id, args, out),
            Op::OnEvent { event, handler } => {
                self.on_event(event, handler, out);
                let strings = |e: &Expr| e.uses_strings(self.p);
                let operands = match event {
                    Event::Timer { number, seconds } => number.as_ref().is_some_and(strings) || strings(seconds),
                    Event::Key { key } => strings(key),
                    Event::Strig { button, controller } => strings(button) || controller.as_ref().is_some_and(strings),
                };
                if operands || matches!(handler, EventHandler::Sub { arg: Some(a), .. } if strings(a)) {
                    out.push("qbs_cleanup(qbs_tmp_base,0);".into());
                }
            }
            Op::Key(form) => self.key_stmt(form, out),
            Op::MemGet { block, offset, target } => {
                self.mem_get_stmt(block, offset, target, out);
                let p = self.p;
                if block.uses_strings(p) || offset.uses_strings(p) || reference_strings(p, target) {
                    out.push("qbs_cleanup(qbs_tmp_base,0);".into());
                }
            }
            Op::CollOp { place, op, args } => self.coll_op_stmt(place, *op, args, out),
            Op::ListArray {
                place,
                to_array,
                array: ArrayRef::Var(array),
            } => self.list_array(place, *to_array, *array, out),
            Op::ListArray {
                array: ArrayRef::Member { .. },
                ..
            } => unreachable!("ToArray of a member array (`check::collections`)"),
            Op::MemPut { block, offset, value } => {
                self.mem_put_stmt(block, offset, value, out);
                let p = self.p;
                if block.uses_strings(p) || offset.uses_strings(p) || value_strings(p, value) {
                    out.push("qbs_cleanup(qbs_tmp_base,0);".into());
                }
            }
            Op::MemFill {
                block,
                offset,
                bytes,
                value,
            } => {
                self.mem_fill_stmt((block, offset, bytes), value, out);
                let p = self.p;
                if block.uses_strings(p) || offset.uses_strings(p) || bytes.uses_strings(p) || value_strings(p, value) {
                    out.push("qbs_cleanup(qbs_tmp_base,0);".into());
                }
            }
            Op::Print {
                to,
                items,
                newline,
                allocs,
            } => {
                self.inside.clone_from(allocs);
                match to {
                    PrintTo::File(n) => self.file_print(n, items, *newline, out),
                    PrintTo::Screen => self.print(false, items, *newline, out),
                    PrintTo::Printer => self.print(true, items, *newline, out),
                }
            }
            Op::PrintUsing {
                to,
                before,
                format,
                values,
                newline,
                allocs,
            } => {
                self.inside.clone_from(allocs);
                self.print_using(to, before, format, values, *newline, out);
            }
            Op::Write {
                to,
                items,
                newline,
                allocs,
            } => {
                self.inside.clone_from(allocs);
                self.write(to.as_ref(), items, *newline, out);
            }
            Op::Field { file, parts } => self.field(file, parts, out),
            Op::Lset { right, target, value } => self.lset(*right, target, value, out),
            Op::Input {
                from,
                line,
                targets,
                allocs,
            } => {
                self.inside.clone_from(allocs);
                self.input(from, *line, targets, out);
            }
            Op::Read { targets, allocs } => {
                self.inside.clone_from(allocs);
                self.read(targets, out);
            }
            Op::Restore { label, .. } => self.restore(label.as_deref(), out),
        }
    }

    /// A store of a value, by the rule of its place.
    fn assign(&mut self, place: &Place, value: &Expr, out: &mut Vec<String>) {
        if let (Ty::User(_), ExprKind::CallProc { .. }) = (value.ty, &value.kind) {
            return self.store_result(place, value, out);
        }
        if let Ty::User(_) = value.ty {
            return self.store_block(place, value, out);
        }
        if let qb64rust_ir::collection_types!() = value.ty {
            return self.coll_assign(place, value, out);
        }
        let cleanup = value.uses_strings(self.p) || place.uses_strings(self.p);
        self.last &= !cleanup;
        if place.in_record() && !place.has_item() && !place.has_element() {
            let quiet = !self.order_ctx().expr(value).state;
            self.store_field(place, quiet, &mut |e| e.value(value), out);
        } else if !place.has_item()
            && self.place_before(place, value)
            && (value.calls_procedure()
                || !matches!(
                    place,
                    Place::Element {
                        array: ArrayRef::Var(_),
                        ..
                    }
                ))
        {
            self.store_ordered(place, value, out);
        } else {
            let after = value.calls_procedure();
            self.store(place, (is_qbs(value.ty), after), &mut |e| e.value(value), out);
        }
        if cleanup {
            out.push("qbs_cleanup(qbs_tmp_base,0);".into());
        }
    }

    /// Opens the block of a store that finds its place first (OpenSpec change `next-evaluation-order`, design D4): every
    /// index and key on the way into a temporary, outermost first, then the place looked for. With an error pending after
    /// that, what follows does not run. `after`: the value calls a procedure. Gives the held indexes, for
    /// [`Self::place_done`].
    pub(crate) fn place_first<'e>(&mut self, place: &'e Place, after: bool, out: &mut Vec<String>) -> Vec<&'e Expr> {
        let mut own = Vec::new();
        out.push("{".into());
        let keys = self.hold_each(place.indexes(), after, &mut own);
        out.extend(keys.into_iter().map(|k| format!("{k};")));
        // An item of a map is not looked for: the store adds its key. The way to the map is checked.
        let way = match crate::place::map_item(self.p, place) {
            Some((base, _)) => self.coll_ptr(base),
            None => self.bytes_of(place),
        };
        out.push(format!("(void)({way});"));
        out.push("if (!is_error_pending()){".into());
        own
    }

    /// Closes the block of [`Self::place_first`].
    pub(crate) fn place_done(&mut self, own: Vec<&Expr>, out: &mut Vec<String>) {
        out.push("}}".into());
        for e in own {
            self.release_expr(e);
        }
    }

    /// A store of a number, a string or a reference by the rule of the edition `next` (design D4 of
    /// `next-evaluation-order`): the place first ([`Self::place_first`]), then the value, then the store unless an error
    /// is pending. The place is found again from the same temporaries, since a procedure in the value may have given the
    /// array another block or other bounds.
    fn store_ordered(&mut self, place: &Place, value: &Expr, out: &mut Vec<String>) {
        let ty = self.p.place_ty(place);
        let own = self.place_first(place, value.calls_procedure(), out);
        let v = self.value(value);
        let c = if is_qbs(value.ty) { "qbs*" } else { c_type(value.ty) };
        out.push(format!("{c} ord_v={v};"));
        let (store, record) = if let Place::Element {
            array: ArrayRef::Var(array),
            index,
        } = place
        {
            let flat = self.flat_index(*array, index);
            out.push(format!("tmp_long={flat};"));
            let store = if let Ty::Bit { width, .. } = ty {
                format!("setbits({width},(uint8*)({}[0]),tmp_long,ord_v);", self.name(*array))
            } else {
                put(ty, &self.element_at(*array, "tmp_long"), "ord_v")
            };
            (store, self.trace_element(*array, "tmp_long"))
        } else {
            let at = self.bytes_of(place);
            out.push(format!("char *ord_at=(char*)({at});"));
            let target = if let Ty::FixedStr(k) = ty {
                fixed_at("(uint8*)ord_at", k)
            } else {
                format!("*({}*)ord_at", c_type(ty))
            };
            (put(ty, &target, "ord_v"), self.trace_store(place, Read::Addr("ord_at")))
        };
        out.push(format!(
            "if (!is_error_pending()) {{{store}{}}}",
            record.unwrap_or_default()
        ));
        self.place_done(own, out);
    }

    /// A FUNCTION's record result stored into a place of its type (design D10 of `lists-and-maps`): the FUNCTION
    /// made a block of its own, a deep copy, which is moved into the place after the place's own strings and lists
    /// are freed, and the block is freed. The call runs before the place is found.
    ///
    /// In the edition `next` the place's indexes are evaluated before the call, and the place is found again after it.
    fn store_result(&mut self, place: &Place, value: &Expr, out: &mut Vec<String>) {
        let own = self
            .place_before(place, value)
            .then(|| self.place_first(place, true, out));
        let v = self.value(value);
        let to = self.bytes_of(place);
        let size = self.ty_size(value.ty);
        let free = self.free_value(value.ty, "qbr_to");
        if self.guard || own.is_some() {
            // The place is not looked for after an error of the call; what is not stored is freed.
            let unused = self.free_value(value.ty, "(char*)qbr_from");
            out.push(format!(
                "{{void *qbr_from=(void*)({v});char *qbr_to=is_error_pending()?NULL:(char*)({to});\n\
                 if (!is_error_pending()){{\n{free}memcpy(qbr_to,qbr_from,{size});\n}}else{{\n{unused}}}\nfree(qbr_from);}}"
            ));
            if let Some(own) = own {
                self.place_done(own, out);
            }
            if value.uses_strings(self.p) || place.uses_strings(self.p) {
                out.push("qbs_cleanup(qbs_tmp_base,0);".into());
            }
            return;
        }
        out.push(format!(
            "{{void *qbr_from=(void*)({v});char *qbr_to=(char*)({to});\n{free}memcpy(qbr_to,qbr_from,{size});free(qbr_from);}}"
        ));
        if value.uses_strings(self.p) || place.uses_strings(self.p) {
            out.push("qbs_cleanup(qbs_tmp_base,0);".into());
        }
    }

    /// A block a built-in gives, stored into a place of type `_MEM` (design D2 of `m3-mem`), as the old compiler
    /// writes it: the call's result into a `mem_block` temporary of its own, declared in `global.txt`, and its 56
    /// bytes copied (`memcpy((((char*)__UDT_M)+((0+0))+(0)),(((char*)&(func1=func__memnew( 64 )))+(0)),56);`,
    /// measured, `verification\v32_x01_accepted`). The place is found as a whole value's is, not guarded.
    fn store_block(&mut self, place: &Place, value: &Expr, out: &mut Vec<String>) {
        let own = self
            .place_before(place, value)
            .then(|| self.place_first(place, value.calls_procedure(), out));
        let to = match place {
            Place::Var(v) => format!("(((char*){})+((0+0))+(0))", self.name(*v)),
            Place::Element { .. } | Place::Member { .. } | Place::Item { .. } | Place::Field { .. } => {
                format!("({}+(0))", self.keeping(place.in_record(), |e| e.bytes_of(place)))
            }
        };
        let v = self.value(value);
        // A value of a user type read by `_MEMGET` is the address of its bytes in the block (`((void*)+…)`),
        // copied from there (measured, `verification\v32_x01_accepted`); a block a built-in gives is held first.
        let from = if let ExprKind::MemRead { .. } = value.kind {
            v
        } else {
            self.funcs += 1;
            let t = format!("func{}", self.funcs);
            self.func_decls.push(format!("mem_block {t};\n"));
            format!("&({t}={v})")
        };
        let size = self.ty_size(value.ty);
        out.push(if own.is_some() {
            format!(
                "{{char *kept_from=((char*){from})+(0);\
                 if (!is_error_pending()){{char *kept_to=(char*){to};if (!is_error_pending()) memcpy(kept_to,kept_from,{size});}}}}"
            )
        } else if self.guard {
            format!(
                "{{char *kept_from=((char*){from})+(0);char *kept_to=(char*){to};\
                 if (!is_error_pending()) memcpy(kept_to,kept_from,{size});}}"
            )
        } else {
            format!("memcpy({to},(((char*){from})+(0)),{size});")
        });
        if let Some(own) = own {
            self.place_done(own, out);
        }
        if value.uses_strings(self.p) || place.uses_strings(self.p) {
            out.push("qbs_cleanup(qbs_tmp_base,0);".into());
        }
    }

    /// `CopyWhole`: the bytes of a type that holds no string in one move; of a type that holds strings each part
    /// by itself, a string assigned and any other part's bytes copied (the old compiler's `copy_full_udt`). Both
    /// addresses are written anew for every copy, target first, as the IR says: an index in them is evaluated
    /// each time. Nothing checks for a pending error: after an index outside its bounds `array_check` gives the
    /// first position. A type that owns dynamic member arrays: [`Self::copy_owner`].
    fn copy_whole(&mut self, from: &Place, to: &Place, out: &mut Vec<String>) {
        // A map's item as the target: its store adds the key, so the way to the map and then the value are found
        // first, from keys held once, and nothing is stored when either raised an error (spec `language/collections`,
        // "A map's values by key"). The copy then finds the target before the value, as below, so the value is not
        // read through an address that adding the key moved.
        //
        // The same for any target in a statement that stores nothing after an error ([`Emitter::guard`]), and in the
        // edition `next` where another order, or evaluating an index for each part, could be seen.
        let item = crate::place::map_item(self.p, to);
        let cx = self.order_ctx();
        let (to_class, from_class) = (cx.place(to), cx.place(from));
        let ordered = self.p.settings.source_order
            && (to_class.state || from_class.state || crate::order::conflict(to_class, from_class));
        // The target is looked for before a procedure in the value runs.
        let first = self.p.settings.source_order && !to.indexes().is_empty() && from.calls_procedure();
        if item.is_some() || self.guard || ordered {
            out.push("{".into());
            let mut own = Vec::new();
            let ways = to.indexes().len();
            let all: Vec<&Expr> = to.indexes().into_iter().chain(from.indexes()).collect();
            for (k, &e) in all.iter().enumerate() {
                if first && k == ways {
                    let way = match item {
                        Some((base, _)) => self.coll_ptr(base),
                        None => self.bytes_of(to),
                    };
                    out.push(format!("(void)({way});"));
                    out.push("if (!is_error_pending()){".into());
                }
                if self.held_expr(e).is_some() {
                    continue;
                }
                let t = self.seq_temp(c_type(e.ty));
                let v = self.value_read(e, all[k + 1..].iter().any(|e| e.calls_procedure()));
                out.push(format!("{t}={v};"));
                self.hold_expr_as(e, t);
                own.push(e);
            }
            let way = match item {
                Some((base, _)) => self.coll_ptr(base),
                None => self.bytes_of(to),
            };
            let value = self.bytes_of(from);
            out.push(format!("(void)({way});"));
            out.push(format!("if (!is_error_pending()) (void)({value});"));
            out.push("if (!is_error_pending()){".into());
            self.copy_whole_found(from, to, out);
            out.push("}".into());
            out.push("}".into());
            if first {
                out.push("}".into());
            }
            for e in own {
                self.release_expr(e);
            }
            return;
        }
        // A place in a shared record: what leads to it is found once, not for each part of the copy.
        let mut own = Vec::new();
        for place in [to, from].into_iter().filter(|place| place.in_record()) {
            for e in place.indexes() {
                let t = self.seq_temp(c_type(e.ty));
                let v = self.value_kept(e);
                out.push(format!("{t}={v};"));
                self.hold_expr_as(e, t);
                own.push(e);
            }
        }
        self.copy_whole_found(from, to, out);
        for e in own {
            self.release_expr(e);
        }
    }

    /// [`Self::copy_whole`] once the target and the value are known to be found.
    fn copy_whole_found(&mut self, from: &Place, to: &Place, out: &mut Vec<String>) {
        let ty = self.p.place_ty(to);
        let (to_at, from_at) = (self.store_at(to), self.bytes_of(from));
        let path = crate::trace::path(to);
        // A value-trace build records each number and string of the target (design D1 of `value-trace`). A whole
        // `_MEM` is counted as a bulk store.
        let whole = self.p.is_mem(ty);
        if whole {
            out.extend(self.trace_untraced("TYPE copy", crate::trace::borrowed(&path)));
        } else if to.has_item() {
            // A whole value stored into an item, or into a place inside one: counted on its list or map.
            out.extend(self.trace_untraced("item", crate::trace::borrowed(&path)));
        }
        // A value in a shared record or in an item has no entry.
        let traced = path.filter(|_| self.trace.is_some() && !whole && !to.has_item());
        let inside = crate::trace::Inside::Stored("TYPE copy");
        if self.owns_desc(ty) {
            // The copy of an owner value finds the target anew for each part. Its last part leaves the address in a
            // variable, and the target is read through it, so an index in `to` is evaluated no more often.
            let hold = traced.is_some().then(|| self.trace_temp("char *"));
            let records = match (&hold, traced) {
                (Some(hold), Some(path)) => self.trace_members(path, ty, hold, false, inside),
                _ => Vec::new(),
            };
            out.extend(hold.iter().map(|hold| format!("{hold}=NULL;")));
            self.copy_owner(ty, &to_at, &from_at, hold.as_deref(), out);
            if let Some(hold) = &hold {
                out.push(format!("if ({hold}){{{}}}", records.concat()));
            }
        } else {
            let records = match traced {
                Some(path) => self.trace_members(path, ty, "copy_to", false, inside),
                None => Vec::new(),
            };
            self.copy_parts(ty, &to_at, &from_at, records, out);
        }
        if from.uses_strings(self.p) || to.uses_strings(self.p) {
            out.push("qbs_cleanup(qbs_tmp_base,0);".into());
        }
    }

    /// [`Self::copy_whole`] of a type that owns no dynamic member array. `records` are the record calls of a
    /// value-trace build: they read the target through `copy_to` and go into the block of the last part.
    fn copy_parts(&mut self, ty: Ty, to_at: &str, from_at: &str, mut records: Vec<String>, out: &mut Vec<String>) {
        let parts = if self.has_life(ty) {
            self.parts(ty)
        } else {
            vec![(0, Part::Bytes(self.ty_size(ty)))]
        };
        let last = parts.len().saturating_sub(1);
        for (k, (offset, part)) in parts.into_iter().enumerate() {
            out.push("{".into());
            out.push(format!("char *copy_to={to_at};"));
            out.push(format!("char *copy_from={from_at};"));
            out.push(match part {
                Part::Str => format!("qbs_set(*(qbs**)(copy_to+{offset}),*(qbs**)(copy_from+{offset}));"),
                // A place copied to itself: the two may be the same bytes.
                Part::Bytes(n) => format!("memmove(copy_to+{offset},copy_from+{offset},{n});"),
                Part::Dyn { .. } => unreachable!("a type that owns no dynamic member array"),
            });
            if k == last {
                out.append(&mut records);
            }
            out.push("}".into());
        }
    }

    /// `Clear` of a member array: the place it is part of is found once, then its elements become zero, empty or
    /// NUL bytes. Nothing checks for a pending error: after an index outside its bounds `array_check` gives
    /// position 0 (measured, `verification\v24_x312`).
    fn clear_member_array(&mut self, base: &Place, member: MemberId, out: &mut Vec<String>) {
        let m = self.p.member_of(base, member);
        let (ty, count) = (m.ty, m.count());
        let first = self.member_array_at(base, member);
        out.push("{".into());
        out.push(format!("char *clear_at={first};"));
        if ty == Ty::Str {
            out.push(format!("tmp_long={count};"));
            // Each element is the pointer to its string: 8 bytes apart, 4 where a pointer is 4 bytes.
            let step = self.ty_size(Ty::Str);
            out.push(format!(
                "while(tmp_long--) (*(qbs**)(clear_at+tmp_long*{step}))->len=0;"
            ));
        } else if self.has_life(ty) {
            let text = self.each_element(ty, "clear_at", &count.to_string(), |at| self.zero_value(ty, at));
            out.extend(text.lines().map(str::to_string));
        } else {
            out.push(format!("memset((void*)clear_at,0,{});", self.ty_size(ty) * count));
        }
        out.push("}".into());
        if base.uses_strings(self.p) {
            out.push("qbs_cleanup(qbs_tmp_base,0);".into());
        }
    }

    /// A store, by the rule of its place (the IR's error rule; `studies\02` §2.3 for the old compiler's forms).
    /// `value` writes the C++ of the value to store; it is called once, where the rule evaluates the value (after
    /// an element's indexes; through a member with an index on the way, a number before the indexes and a string
    /// after them). `string`: the value is a string. `after`: it calls a procedure ([`Self::value_read`]).
    pub(crate) fn store(
        &mut self,
        place: &Place,
        (string, after): (bool, bool),
        value: &mut dyn FnMut(&mut Self) -> String,
        out: &mut Vec<String>,
    ) {
        if place.has_item() {
            return self.store_item(place, (string, after), value, out);
        }
        if place.in_record() && !place.has_element() {
            return self.store_field(place, false, value, out);
        }
        match place {
            Place::Var(id) => {
                let guard = self.guard;
                let v = value(self);
                // The value first, then the store unless an error is pending, its trace record included.
                let v = if guard {
                    // A number that ends its statement: with no event the store and the way out take one test.
                    let ty = self.p.var(*id).ty;
                    let plain = !string && !crate::refs::is_ref(ty) && !matches!(ty, Ty::Bit { .. });
                    if plain && self.last && !self.ref_temps && self.ref_colls.is_empty() {
                        let store = put(ty, &self.scalar(*id), "kept");
                        out.push(format!(
                            "{{auto kept={v};if (!qbevent){{{store}break;}}if (!is_error_pending()){{{store}}}}}"
                        ));
                        return;
                    }
                    out.push(format!("{{auto kept={v};if ({NO_ERROR}){{"));
                    "kept".to_string()
                } else {
                    v
                };
                if string {
                    out.push(format!("qbs_set({},{v});", self.name(*id)));
                } else if let Ty::Bit { width, signed } = self.p.var(*id).ty {
                    out.push(bit_store(&self.scalar(*id), &v, width, signed));
                } else {
                    out.push(put(self.p.var(*id).ty, &self.scalar(*id), &v));
                }
                // A value-trace build records the value the variable holds now (design D1 of `value-trace`).
                let stored = self.scalar(*id);
                out.extend(self.trace_store(place, Read::Value(&stored)));
                if guard {
                    out.push("}}".into());
                }
            }
            // The index first; with an error pending after it, neither the value nor the store.
            Place::Element {
                array: ArrayRef::Var(array),
                index,
            } => {
                let flat = self.flat_index(*array, index);
                out.push(format!("tmp_long={flat};"));
                let element = self.element_at(*array, "tmp_long");
                let guard = self.guard;
                let v = value(self);
                let v = if guard {
                    out.push(format!("if (!is_error_pending()){{auto kept={v};"));
                    "kept".to_string()
                } else {
                    v
                };
                let store = if let Ty::Bit { width, .. } = self.p.var(*array).ty {
                    // A packed element: `setbits` keeps the low bits of the value, as a `_BIT` variable does.
                    let name = self.name(*array);
                    format!("setbits({width},(uint8*)({name}[0]),tmp_long,{v});")
                } else if crate::refs::is_ref(self.p.var(*array).ty) {
                    // The value first, as C++ finds it in an assignment: a FUNCTION in it may `REDIM` the array.
                    format!("{{qbr_ref *set_v={v};qbr_ref_set(&({element}),set_v);}}")
                } else if string {
                    format!("qbs_set({element},{v});")
                } else {
                    format!("{element}={v};")
                };
                // A value-trace build records the element under the store's own guard, read at `tmp_long`.
                match self.trace_element(*array, "tmp_long") {
                    Some(record) => out.push(format!("if (!is_error_pending()) {{{store}{record}}}")),
                    None => out.push(format!("if (!is_error_pending()) {store}")),
                }
                if guard {
                    out.push("}".into());
                }
            }
            Place::Element {
                array: ArrayRef::Member { .. },
                ..
            } => self.store_through_member(place, value, out),
            Place::Member { .. } if place.has_element() => self.store_through_member(place, value, out),
            Place::Member { .. } => {
                let guard = self.guard;
                let v = value(self);
                let v = if guard {
                    out.push(format!("{{auto kept={v};if ({NO_ERROR}){{"));
                    "kept".to_string()
                } else {
                    v
                };
                let member = self.load_place(place);
                out.push(put(self.p.place_ty(place), &member, &v));
                // No index is on the way: the address evaluates nothing.
                if self.trace.is_some() {
                    let at = self.bytes_of(place);
                    out.extend(self.trace_store(place, Read::Addr(&at)));
                }
                if guard {
                    out.push("}}".into());
                }
            }
            Place::Item { .. } => unreachable!("routed to `store_item` above"),
            Place::Field { .. } => unreachable!("routed to `store_field` above"),
        }
    }

    /// A store into a list's item, or into a place in one (design D7 of `lists-and-maps`). Every index and key
    /// on the way is evaluated once, outermost first, into a temporary. The place is found from them, which
    /// checks each one: with an error pending after that, neither the value nor the store. The value comes next,
    /// and the place is found again from the same temporaries before the store, because a FUNCTION in the value
    /// may have added to the list or removed from it and so moved its items.
    fn store_item(
        &mut self,
        place: &Place,
        (string, after): (bool, bool),
        value: &mut dyn FnMut(&mut Self) -> String,
        out: &mut Vec<String>,
    ) {
        let ty = self.p.place_ty(place);
        out.push("{".into());
        let keys = place.indexes();
        for (k, e) in keys.iter().enumerate() {
            let t = format!("itm_k{}", k + 1);
            let v = self.value_read(e, after || keys[k + 1..].iter().any(|e| e.calls_procedure()));
            out.push(format!("{} {t}={v};", c_type(e.ty)));
            self.hold_expr_as(e, t);
        }
        // An item of a map is not looked for: the store adds its key. The way to the map is checked.
        let check = match crate::place::map_item(self.p, place) {
            Some((base, _)) => self.coll_ptr(base),
            None => self.bytes_of(place),
        };
        out.push(format!("(void)({check});"));
        out.push("if (!is_error_pending()){".into());
        let v = value(self);
        if string {
            out.push(format!("qbs *itm_v={v};"));
        } else {
            out.push(format!("{} itm_v={v};", c_type(ty)));
        }
        let target = match crate::place::map_item(self.p, place) {
            Some(_) => format!("*({}*)({})", c_type(ty), self.store_at(place)),
            None => self.load_place(place),
        };
        let store = put(ty, &target, "itm_v");
        // A value-trace build reads the item again through the same temporaries (design D14).
        let record = if crate::trace::traced_by_name(self.p, place) {
            self.trace_store(place, Read::Value(&target))
        } else {
            None
        };
        match record {
            Some(record) => out.push(format!("if (!is_error_pending()) {{{store}{record}}}")),
            None => out.push(format!("if (!is_error_pending()) {store}")),
        }
        out.push("}".into());
        out.push("}".into());
        for e in keys {
            self.release_expr(e);
        }
    }

    /// A store into a place reached through a member with an index on the way (`a(i).m = v`, `t.v(i) = v`,
    /// `a(i).v(j) = v`): a number is evaluated before the indexes and a string after them, as in the old
    /// compiler's program (measured, `verification\v18_h_member_index_order`, `v24_x313`, `x316`; its string
    /// store is one call whose first argument, the place, is evaluated first). Each index is checked against
    /// its dimension, outermost first. The store is skipped when an index is out of range or the indexes
    /// raised an error while none was pending before them; the old compiler writes position 0 of that dimension
    /// then (`DIVERGENCES-QB64PE.md` D-004). The block's own variables are in braces, so no `goto` crosses their
    /// initialisation.
    fn store_through_member(
        &mut self,
        place: &Place,
        value: &mut dyn FnMut(&mut Self) -> String,
        out: &mut Vec<String>,
    ) {
        let ty = self.p.place_ty(place);
        let string = is_qbs(ty);
        out.push("{".into());
        if !string {
            let mut v = value(self);
            if crate::refs::is_ref(ty) {
                // An index found after it may run a procedure.
                v = self.ref_keep(&v);
            }
            out.push(format!("{} mbr_value={v};", c_type(ty)));
        }
        out.push("int32 mbr_pending=is_error_pending();".into());
        out.push("int32 mbr_bad=0;".into());
        out.push("int64 mbr_k;".into());
        out.push("ptrszint mbr_off=0;".into());
        let root = self.member_path(place, out);
        out.push(if self.guard {
            "int32 mbr_ok=!mbr_bad&&!is_error_pending();".into()
        } else {
            "int32 mbr_ok=!mbr_bad&&(mbr_pending||!is_error_pending());".to_string()
        });
        // An index that raised with nothing pending: the old compiler stores into element 0 (D-004); one outside its
        // bounds is traced where it is checked.
        out.push("if (!mbr_bad&&!mbr_ok) qbr_diverged_on(4);".into());
        // The address last: an index may have given the array another block.
        let at = format!("((char*){root})+mbr_off");
        let store = if let Ty::FixedStr(k) = ty {
            format!("qbs_set({},mbr_value);", fixed_at(&format!("(uint8*)({at})"), k))
        } else {
            put(ty, &format!("*({}*)({at})", c_type(ty)), "mbr_value")
        };
        if string {
            // The value is the string itself, not a copy: what an index stored into a variable it reads is
            // what is stored (measured, `v24_x316`).
            let v = value(self);
            out.push(format!("qbs *mbr_value={v};"));
            if self.guard {
                out.push("mbr_ok=mbr_ok&&!is_error_pending();".into());
            }
        }
        // A value-trace build records the place under `mbr_ok`, through the address computed here.
        match self.trace_store(place, Read::Addr(&format!("({at})"))) {
            Some(record) => out.push(format!("if (mbr_ok) {{{store}{record}}}")),
            None => out.push(format!("if (mbr_ok) {store}")),
        }
        out.push("}".into());
    }

    /// The way to a place for [`Self::store_through_member`]: writes the check of every index on it, outermost
    /// first, adding the place's distance in bytes from its root to `mbr_off` and setting `mbr_bad` for an index
    /// outside its bounds. Gives the root: the pointer of a variable of a user type, or the block of an array.
    /// Below `$CHECKING:OFF` no index is checked (design D4 of `m4-handlers-logging-checking`).
    fn member_path(&mut self, place: &Place, out: &mut Vec<String>) -> String {
        let checking = self.checking;
        let check = |count: &str, out: &mut Vec<String>| {
            if checking {
                out.push(format!(
                    "if ((uptrszint)mbr_k>=(uptrszint){count}){{qbr_diverged_on(4);error(9);mbr_bad=1;}}"
                ));
            }
        };
        match place {
            Place::Var(v) => self.name(*v),
            Place::Element {
                array: ArrayRef::Var(array),
                index,
            } => {
                let n = dim_count(self.p.var(*array));
                let name = self.name(*array);
                let size = self.ty_size(self.p.var(*array).ty);
                for (k, i) in index.iter().enumerate() {
                    let s = dim_slot(n, k);
                    out.push(format!("mbr_k=({})-{name}[{s}];", self.value(i)));
                    check(&format!("{name}[{}]", s + 1), out);
                    if k == 0 {
                        out.push("mbr_off=mbr_k;".into());
                    } else {
                        out.push(format!("mbr_off+=mbr_k*{name}[{}];", s + 2));
                    }
                }
                out.push(format!("mbr_off*={size};"));
                format!("{name}[0]")
            }
            // An element of a dynamic member array (design D9 of `m3-typefields`): the descriptor is read from the
            // slot where the way so far leads, unless an index on it was outside, and goes through the guard; the
            // element's place starts again from the descriptor's block.
            Place::Element {
                array: ArrayRef::Member { base, member },
                index,
            } if self.dynamic_member(base, *member).is_some() => {
                let (id, m) = self.dynamic_member(base, *member).expect("a dynamic member array");
                let root = self.member_path(base, out);
                let offset = self.member_offset(self.p.place_ty(base), *member);
                let size = self.ty_size(self.p.member_of(base, *member).ty);
                let n = index.len();
                self.pass += 1;
                let d = format!("mbr_d{}", self.pass);
                out.push(format!(
                    "ptrszint *{d}=mbr_bad?NULL:*(ptrszint**)(((char*){root})+mbr_off+{offset});"
                ));
                out.push(format!("if (!({d}&&({d}[2]&1)&&{d}[3]=={n})) mbr_bad=1;"));
                out.push(format!("{d}={}({d},{n});", crate::owner::dyn_fn(id, m, "guard")));
                out.push("mbr_off=0;".into());
                for (k, i) in index.iter().enumerate() {
                    let s = dim_slot(n, k);
                    out.push(format!("mbr_k=({})-{d}[{s}];", self.value(i)));
                    check(&format!("{d}[{}]", s + 1), out);
                    out.push(format!("mbr_off+=mbr_k*{d}[{}]*{size};", s + 2));
                }
                format!("{d}[0]")
            }
            Place::Element {
                array: ArrayRef::Member { base, member },
                index,
            } => {
                let root = self.member_path(base, out);
                let offset = self.member_offset(self.p.place_ty(base), *member);
                let size = i64::from(self.ty_size(self.p.member_of(base, *member).ty));
                if offset != 0 {
                    out.push(format!("mbr_off+={offset};"));
                }
                for (i, (lower, count, multiplier)) in index.iter().zip(self.member_dims(base, *member)) {
                    out.push(format!("mbr_k=({})-{};", self.value(i), int_const(lower, Ty::I64)));
                    check(&count.to_string(), out);
                    out.push(format!("mbr_off+=mbr_k*{};", multiplier * size));
                }
                root
            }
            Place::Member { base, member } => {
                let root = self.member_path(base, out);
                let offset = self.member_offset(self.p.place_ty(base), *member);
                if offset != 0 {
                    out.push(format!("mbr_off+={offset};"));
                }
                root
            }
            Place::Item { .. } => unreachable!("a store into a list's item goes to `store_item`"),
            // The record does not move, and is kept while the later indexes are found.
            Place::Field { record, field } => {
                let at = self.keeping(true, |e| e.field_bytes(record, *field));
                self.pass += 1;
                let root = format!("mbr_r{}", self.pass);
                out.push(format!("char *{root}={at};"));
                root
            }
        }
    }
}

/// The test that no error is pending, for a store that nearly always happens: `error()` sets `qbevent` too, a plain
/// variable that the statement's end tests anyway, while `new_error` is atomic and read anew each time (design D6 of
/// `try-catch`, measured).
pub(crate) const NO_ERROR: &str = "!qbevent||!is_error_pending()";

/// Whether the variable of a statement of memory blocks makes string temporaries: an index that involves strings,
/// or a fixed-length string element (a temporary fixed `qbs` over its bytes).
fn reference_strings(p: &qb64rust_ir::Program, of: &qb64rust_ir::Reference) -> bool {
    of.indexes().iter().any(|i| i.uses_strings(p))
        || matches!(of, qb64rust_ir::Reference::Place(Place::Element { array, .. })
            if matches!(p.array_ty(array), Ty::FixedStr(_)))
}

/// Whether the value of `_MEMPUT` or `_MEMFILL` makes string temporaries.
fn value_strings(p: &qb64rust_ir::Program, v: &qb64rust_ir::MemValue) -> bool {
    match v {
        qb64rust_ir::MemValue::Typed { value, .. } => value.uses_strings(p),
        qb64rust_ir::MemValue::Bytes(of) => reference_strings(p, of),
        qb64rust_ir::MemValue::Str(_) => true,
    }
}

/// A store into a `_BIT * width` scalar `r` (design D5; `qb64pe.bas` 27054–27077): an unsigned one keeps the low
/// `width` bits of the value, a signed one is assigned and then sign-extended from bit `width - 1`.
fn bit_store(r: &str, v: &str, width: u8, signed: bool) -> String {
    let mask = if width == 64 { u64::MAX } else { (1u64 << width) - 1 };
    if signed {
        let sign = 1u64 << (width - 1);
        format!("if (({r}={v})&0x{sign:X}ull){{{r}|=~0x{mask:X}ull;}}else{{{r}&=0x{mask:X}ull;}}")
    } else {
        format!("{r}=({v})&0x{mask:X}ull;")
    }
}
