//! `TRY` blocks (OpenSpec change `try-catch`, design D3 to D5): the helper `try_rt.h`, the state each body with a block
//! keeps, and the test for an error a block takes, which `procs.rs` writes at the end of each statement. A program
//! without a block gets none of it. A program with a `FINALLY` part gets `finally_rt.h` too (OpenSpec change
//! `try-finally`, design D2 to D4).

use crate::Emitter;
use qb64rust_ir::{Body, ErrorTo, LabelId, Op, Program, Takes};
use std::fmt::Write as _;

pub(crate) const RUNTIME: &str = include_str!("try_rt.h");

/// Written after [`RUNTIME`] and [`message_header`] in a program with a `FINALLY` part.
pub(crate) const FINALLY_RUNTIME: &str = include_str!("finally_rt.h");

/// Written after a call-trace build's run-time part: [`Emitter::try_note`] calls it in place of `qbr_try_line`, and it
/// keeps the call stack of an error that only `FINALLY` parts wait for.
pub(crate) const FINALLY_STACK: &str = "\
static char qbr_finally_text[sizeof(qbr_ct_text)];
static void qbr_try_note(uint32 line, uint32 include_line = 0, const char *file = NULL) {
    if (!qbr_try_lined && qbr_try_open == 2) {
        strcpy(qbr_finally_text, qbr_ct_hook(line, include_line, file));
        qbr_finally_stack = qbr_finally_text;
    }
    qbr_try_line(line, include_line, file);
}
";

/// Whether a program has a `TRY` block.
pub(crate) fn in_program(p: &Program) -> bool {
    depth(&p.main).is_some() || p.procs.iter().any(|q| depth(&q.body).is_some())
}

/// Whether a program has a `FINALLY` part.
pub(crate) fn finally_in_program(p: &Program) -> bool {
    finally_depth(&p.main) > 0 || p.procs.iter().any(|q| finally_depth(&q.body) > 0)
}

/// The line that sets how an error that nothing takes ends a program of the edition `next` (design D7 of `try-finally`).
pub(crate) fn errors_end(p: &Program) -> &'static str {
    if p.settings.errors_end {
        "static const int32 qbr_errors_end=(qb64rust_errors_end=1,0);\n"
    } else {
        ""
    }
}

/// The header of libqb's `qb64rust_error`, for a program with an `ERROR n, message$`, and of what else it declares.
pub(crate) fn message_header(p: &Program) -> &'static str {
    let texts = |b: &Body| {
        b.stmts
            .iter()
            .flat_map(|s| &s.ops)
            .any(|op| matches!(op, Op::RaiseText(..)))
    };
    if p.settings.errors_end || finally_in_program(p) || texts(&p.main) || p.procs.iter().any(|q| texts(&q.body)) {
        "#include \"qb64rust-error-message.h\"\n"
    } else {
        ""
    }
}

/// How deep the `CATCH` parts of a body stand in each other; `None` for a body without a block.
fn depth(b: &Body) -> Option<u32> {
    let level = |op: &Op| {
        if let Op::Catch { level, .. } | Op::Finally { level, .. } = op {
            Some(*level)
        } else {
            None
        }
    };
    b.stmts.iter().flat_map(|s| &s.ops).filter_map(level).max()
}

/// How deep the blocks of a body with a `FINALLY` part stand in each other; 0 for a body without one.
fn finally_depth(b: &Body) -> u32 {
    let deep = |op: &Op| {
        if let Op::Finally { slot, .. } = op { slot + 1 } else { 0 }
    };
    b.stmts.iter().flat_map(|s| &s.ops).map(deep).max().unwrap_or(0)
}

impl Emitter<'_> {
    /// The state of a body's blocks, a variable of the C++ function that puts the caller's back however the function
    /// ends: in a procedure with a block, and in the main module of any program with one. `QBMAIN` is also entered
    /// again for a handler and for an event's label, around which no `TRY` part is open.
    pub(crate) fn try_frame(&self, b: &Body) -> String {
        let main = std::ptr::eq(b, &self.p.main);
        let around = if main { "0" } else { "qbr_try_open" };
        match (depth(b), finally_depth(b)) {
            (Some(n), 0) => format!("qbr_try_frame<{n}> qbr_try({around});\n"),
            (Some(n), f) => format!("qbr_finally_frame<{n},{f}> qbr_try({around});\n"),
            (None, _) if main && self.tries => "qbr_try_frame<0> qbr_try(0);\n".into(),
            (None, _) => String::new(),
        }
    }

    /// Whether the statement being written is abandoned once an error is pending: its built-in and library calls that
    /// do something are not made with the empty value of a FUNCTION that failed (design D6 of `try-catch`). In a file
    /// with `TRYCATCH` on, and in every file of a program with a block, since an error rises through all of them.
    pub(crate) fn abandons(&self) -> bool {
        self.keeps || self.tries
    }

    /// The test for an error that a block takes, with `args` the line as `evnt` gets it: in a `TRY` part, the jump to
    /// its `CATCH` part; in a part of a block with `FINALLY`, the jump to that part while someone waits for the error;
    /// elsewhere in a procedure, its exit while a caller does. Empty in the main module outside a `TRY` block, and in a
    /// program without one.
    pub(crate) fn try_test_at(&self, catch: Option<ErrorTo>, args: &str) -> String {
        let note = self.try_note();
        match catch {
            Some(ErrorTo::Finally(l)) => format!(
                "if(qbr_try_open&&qbr_try_takes()){{{note}({args});goto {};}}",
                self.local_label(l)
            ),
            Some(ErrorTo::Catch(l)) => format!(
                "if(qbr_try_takes()){{qbr_try_line({args});goto {};}}",
                self.local_label(l)
            ),
            None if self.tries && self.k != 0 => {
                format!("if(qbr_try_open&&qbr_try_takes()){{{note}({args});goto exit_subfunc;}}")
            }
            None => String::new(),
        }
    }

    /// The function that notes the line of an error on its way out, and in a call-trace build of the edition `next` the
    /// call stack too, which a program with a `FINALLY` part shows after the procedures are left (design D4 of
    /// `try-finally`).
    fn try_note(&self) -> &'static str {
        if self.keeps_stack() {
            "qbr_try_note"
        } else {
            "qbr_try_line"
        }
    }

    /// Whether [`FINALLY_STACK`] is written.
    pub(crate) fn keeps_stack(&self) -> bool {
        self.call_trace.is_some() && self.p.settings.errors_end && self.finallys
    }

    /// The handling of an error still pending where a `TRY` block starts or ends: by whoever waits for it, or here.
    pub(crate) fn try_service(&self) -> String {
        let (file, line, include_line) = self.stmt_at;
        format!(
            "if(qbevent&&is_error_pending()){{{}evnt({});r=0;}}",
            self.try_test,
            self.evnt_args(file, line, include_line)
        )
    }

    /// The C++ of [`Op::TryState`] (`call` is `state`) and [`Op::Catch`] (`take`).
    pub(crate) fn try_state(&self, call: &str, level: u32, takes: Takes) -> String {
        let watch = if takes == Takes::Finally && self.p.settings.errors_end {
            "qbr_try.watch();"
        } else {
            ""
        };
        format!("qbr_try.{call}({level},{});{watch}", u8::from(takes == Takes::Catch))
    }

    /// The C++ of [`Op::FinallyEnd`], whose error goes to `catch`: on to whoever waits around the block, or to the
    /// report. In the edition `qb64pe` an error only waits when someone does.
    pub(crate) fn finally_end(&self, slot: u32, ways: &[LabelId], catch: Option<ErrorTo>) -> String {
        let on = match catch {
            Some(to) => format!("goto {};", self.local_label(to.label())),
            None if !self.p.settings.errors_end => "goto exit_subfunc;".into(),
            None if self.k != 0 => "if(qbr_try_open)goto exit_subfunc;qbr_finally_report();".into(),
            None => "qbr_finally_report();".into(),
        };
        let mut out = self.try_service();
        // The main module of the edition `qb64pe` has nobody around it to wait.
        if catch.is_some() || self.k != 0 || self.p.settings.errors_end {
            write!(out, "if(qbr_try.raise({slot})){{{on}}}").unwrap();
        }
        if !ways.is_empty() {
            write!(out, "switch(qbr_try.waits[{slot}].way){{").unwrap();
            for (way, &l) in (1..).zip(ways) {
                write!(out, "case {way}:goto {};", self.local_label(l)).unwrap();
            }
            out.push('}');
        }
        out
    }
}
