//! `TRY` blocks (OpenSpec change `try-catch`, design D3 to D5): the helper `try_rt.h`, the state each body with a block
//! keeps, and the test for an error a block takes, which `procs.rs` writes at the end of each statement. A program
//! without a block gets none of it.

use crate::Emitter;
use qb64rust_ir::{Body, LabelId, Op, Program};

pub(crate) const RUNTIME: &str = include_str!("try_rt.h");

/// Whether a program has a `TRY` block.
pub(crate) fn in_program(p: &Program) -> bool {
    depth(&p.main).is_some() || p.procs.iter().any(|q| depth(&q.body).is_some())
}

/// The header of libqb's `qb64rust_error`, for a program with an `ERROR n, message$`.
pub(crate) fn message_header(p: &Program) -> &'static str {
    let texts = |b: &Body| {
        b.stmts
            .iter()
            .flat_map(|s| &s.ops)
            .any(|op| matches!(op, Op::RaiseText(..)))
    };
    if texts(&p.main) || p.procs.iter().any(|q| texts(&q.body)) {
        "#include \"qb64rust-error-message.h\"\n"
    } else {
        ""
    }
}

/// How deep the `CATCH` parts of a body stand in each other; `None` for a body without a block.
fn depth(b: &Body) -> Option<u32> {
    let level = |op: &Op| {
        if let Op::Catch { level, .. } = op {
            Some(*level)
        } else {
            None
        }
    };
    b.stmts.iter().flat_map(|s| &s.ops).filter_map(level).max()
}

impl Emitter<'_> {
    /// The state of a body's blocks, a variable of the C++ function that puts the caller's back however the function
    /// ends: in a procedure with a block, and in the main module of any program with one. `QBMAIN` is also entered
    /// again for a handler and for an event's label, around which no `TRY` part is open.
    pub(crate) fn try_frame(&self, b: &Body) -> String {
        let main = std::ptr::eq(b, &self.p.main);
        match depth(b) {
            Some(n) if main => format!("qbr_try_frame<{n}> qbr_try(0);\n"),
            Some(n) => format!("qbr_try_frame<{n}> qbr_try(qbr_try_open);\n"),
            None if main && self.tries => "qbr_try_frame<0> qbr_try(0);\n".into(),
            None => String::new(),
        }
    }

    /// Whether the statement being written is abandoned once an error is pending: its built-in and library calls that
    /// do something are not made with the empty value of a FUNCTION that failed (design D6 of `try-catch`). In a file
    /// with `TRYCATCH` on, and in every file of a program with a block, since an error rises through all of them.
    pub(crate) fn abandons(&self) -> bool {
        self.keeps || self.tries
    }

    /// The test for an error that a block takes, with `args` the line as `evnt` gets it: in a `TRY` part, the jump to
    /// its `CATCH` part; elsewhere in a procedure, its exit while a caller runs a `TRY` part. Empty in the main
    /// module outside a `TRY` part, and in a program without a block.
    pub(crate) fn try_test_at(&self, catch: Option<LabelId>, args: &str) -> String {
        match catch {
            Some(l) => format!(
                "if(qbr_try_takes()){{qbr_try_line({args});goto {};}}",
                self.local_label(l)
            ),
            None if self.tries && self.k != 0 => {
                format!("if(qbr_try_open&&qbr_try_takes()){{qbr_try_line({args});goto exit_subfunc;}}")
            }
            None => String::new(),
        }
    }
}
