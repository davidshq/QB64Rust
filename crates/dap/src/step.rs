//! Stepping by BASIC line (design D6 of `m5-dap-proxy`, amended by "Measured"): a client's step is answered at once
//! and sent on; each stop of the backend's is looked at and stepped on until it is on a line of BASIC code. Every
//! `stopped` event of the backend comes here first.
//!
//! | Where the stop is | Then |
//! |---|---|
//! | a function that is no BASIC code (libqb, `is_error_pending`, `evnt`) | `stepOut` |
//! | the main module or a procedure, on a line of no listed file or past a file's end (`qbx.cpp`, `maindata.txt`, `data1.txt`) | `next` |
//! | a procedure's header line | `next` (on to the first statement) |
//! | the caller after a return, or a line after a `stepOut` of libqb's, at a column other than 1 (the rest of a `CALL`, of the line) | `next`; `stepIn` for a client's `stepIn` |
//! | after a pause in code that is no BASIC code, the line that code was called from | the client's own step |
//! | on entry, the setup before the first BASIC line | a run to that line (`thread until`); `next` when there is none, or when `lldb` counts a breakpoint's hits |
//! | on entry, a line with no statement (blank, a comment, a metacommand) | `next` |
//! | anything else | the stop is reported |

use crate::breakpoints::{self, Own, error_text};
use crate::conditions;
use crate::proxy::Proxy;
use crate::stack;
use crate::waits;
use serde_json::{Value, json};

/// The bound on the steps the proxy takes for one step of the client's: a bound on a rule's mistake, not on a long
/// statement (each step on is a short `lldb` step).
pub const MAX_STEPS: u32 = 200;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Next,
    In,
    Out,
    /// From the proxy's breakpoint on the main module to the first BASIC line.
    Entry,
}

impl Kind {
    /// The request that takes such a step.
    fn command(self) -> &'static str {
        match self {
            Kind::In => "stepIn",
            Kind::Out => "stepOut",
            Kind::Next | Kind::Entry => "next",
        }
    }
}

pub struct Step {
    kind: Kind,
    /// The number of frames of the program's thread when the step began.
    depth: i64,
    /// The BASIC line (file, line) it began on.
    from: Option<(usize, u64)>,
    count: u32,
    /// The last step on was a `stepOut` of code that is no BASIC code, so the stop after it may be in the middle of
    /// the line it was called from.
    returning: bool,
    /// The line (file, line) of the last stop in the middle of a line that was stepped on from: a stop on another
    /// line is at its start, whatever its column. `clang` on Windows gives each BASIC line one entry, at column 1;
    /// `g++` on Linux one per C++ statement, at its own column (`steps.bas:4:29`; measured, task 4.2 of `m7-linux`).
    mid_line: Option<(usize, u64)>,
    /// The step began at a pause in code that is no BASIC code, such as the wait of `_LIMIT`, and has not come back to
    /// the BASIC line yet: the client's own step is taken from there.
    waiting: bool,
}

impl Step {
    /// Whether a stop at a breakpoint whose condition does not hold is where the step ends: `total` frames are on the
    /// stack, `frame` on top.
    pub fn reached(&self, s: &crate::Session, frame: &Value, total: i64) -> bool {
        let at = mid_line_of(s, frame);
        let moved = at.is_some() && at != self.from;
        match self.kind {
            Kind::Entry => true,
            Kind::In => moved,
            Kind::Next => total <= self.depth && moved,
            Kind::Out => total < self.depth && at.is_some(),
        }
    }
}

/// A client's `next`, `stepIn` or `stepOut`.
pub fn start(p: &mut Proxy, m: Value) -> Result<(), String> {
    let Some(thread) = p.state.session.as_ref().and_then(|s| s.program_thread) else {
        return p.forward(m);
    };
    let kind = match m["command"].as_str() {
        Some("stepIn") => Kind::In,
        Some("stepOut") => Kind::Out,
        _ => Kind::Next,
    };
    let (frames, total) = match stack::backend_frames(p, &json!(thread)) {
        Ok(f) => f,
        Err(e) => return p.respond(&m, Err(e)),
    };
    p.respond(&m, Ok(Value::Null))?;
    let mut waiting = None;
    if let Some(s) = p.state.session.as_mut() {
        s.resumed();
        s.told = false;
        s.pausing = false;
        // The frame the step is from: the BASIC one that called what the program was paused in.
        let at = if s.paused && frames.first().is_some_and(|f| s.basic_function(f).is_none()) {
            frames.iter().position(|f| s.basic_frame(f).is_some())
        } else {
            None
        };
        waiting = at.map(|at| at - 1);
        let at = at.unwrap_or(0);
        let from = frames.get(at).and_then(|f| mid_line_of(s, f));
        let depth = total - i64::try_from(at).unwrap_or(0);
        s.step = Some(Step {
            kind,
            depth,
            from,
            count: 0,
            returning: false,
            mid_line: None,
            waiting: waiting.is_some(),
        });
    }
    match waiting {
        Some(frame) => waits::leave(p, thread, frame),
        None => p.send(kind.command(), json!({"threadId": thread})),
    }
}

/// The most lines [`run_to_first_line`] runs to at once: the first the program reaches ends the run.
const ENTRY_LINES: usize = 20;

/// Goes from the proxy's breakpoint on the main module to the first BASIC line, past the setup of the variables: in
/// one run of `lldb`'s, or by steps when it finds no address to run to. Civil War Strategy's setup takes over 2,600
/// steps, more than [`MAX_STEPS`] (measured, 2026-12-28). By steps too when `lldb` counts the hits of a breakpoint:
/// one on the first line whose count is not reached takes the run's stop there with it.
fn start_entry(p: &mut Proxy, thread: i64) -> Result<(), String> {
    if let Some(s) = p.state.session.as_mut() {
        s.step = Some(Step {
            kind: Kind::Entry,
            depth: 0,
            from: None,
            count: 0,
            returning: false,
            waiting: false,
            mid_line: None,
        });
    }
    let counts = p.state.session.as_ref().is_some_and(|s| s.conditions.lldb_counts());
    if !counts && run_to_first_line(p, thread).unwrap_or(false) {
        return Ok(());
    }
    p.send("next", json!({"threadId": thread}))
}

/// Has `lldb` run `thread` to the first of the main module's lines with a statement; false when it cannot.
fn run_to_first_line(p: &mut Proxy, thread: i64) -> Result<bool, String> {
    let Some(main) = p.state.session.as_ref().map(|s| s.symbols.main_c_name.clone()) else {
        return Ok(false);
    };
    let entries = waits::lldb(p, &format!("source info -n {main}"))?;
    let addresses = match p.state.session.as_ref() {
        Some(s) => first_lines(s, &entries),
        None => Vec::new(),
    };
    if addresses.is_empty() {
        return Ok(false);
    }
    let until: String = addresses.iter().map(|a| format!(" -a 0x{a:x}")).collect();
    for command in [format!("thread select -t {thread}"), format!("thread until{until}")] {
        if waits::lldb(p, &command)?.contains("error:") {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Has `lldb` forget the run of [`run_to_first_line`] when something else, such as a breakpoint, stopped the program
/// first: it would stop there once more when the program goes on.
fn drop_run(p: &mut Proxy) {
    let Some(s) = p.state.session.as_ref() else {
        return;
    };
    let entry = s.step.as_ref().is_some_and(|step| step.kind == Kind::Entry);
    let Some(thread) = s.program_thread.filter(|_| entry) else {
        return;
    };
    // Without a run to forget `lldb` only says so.
    for command in [
        format!("thread select -t {thread}"),
        "thread plan discard 1".to_string(),
    ] {
        let _ = waits::lldb(p, &command);
    }
}

/// Where the first [`ENTRY_LINES`] BASIC lines with a statement begin, from the line entries `lldb` lists:
/// `[0x7ff6cfd4312f-0x7ff6cfd4313d): <folder>/game.bas:14:5`, at times without the column.
fn first_lines(s: &crate::Session, entries: &str) -> Vec<u64> {
    let mut lines = std::collections::HashMap::new();
    for (at, path, line) in entries.lines().filter_map(line_entry) {
        let Some(file) = s.file_of(path).filter(|&f| s.within(f, line)) else {
            continue;
        };
        if s.line_text(file, line).is_some_and(no_statement) {
            continue;
        }
        let first = lines.entry((file, line)).or_insert(at);
        *first = at.min(*first);
    }
    let mut addresses: Vec<u64> = lines.into_values().collect();
    addresses.sort_unstable();
    addresses.truncate(ENTRY_LINES);
    addresses
}

/// The address, the path and the line of one of `lldb`'s line entries.
fn line_entry(entry: &str) -> Option<(u64, &str, u64)> {
    let (range, place) = entry.trim().strip_prefix("[0x")?.split_once("): ")?;
    let at = u64::from_str_radix(range.split_once('-')?.0, 16).ok()?;
    let (rest, last) = place.rsplit_once(':')?;
    let last = last.parse().ok()?;
    match rest.rsplit_once(':').map(|(path, line)| (path, line.parse())) {
        Some((path, Ok(line))) => Some((at, path, line)),
        _ => Some((at, rest, last)),
    }
}

/// What to do at a stop during a step.
#[derive(PartialEq, Eq, Debug)]
enum Then {
    StepOut,
    Next,
    StepIn,
    Report,
}

/// Whether a line's text holds no statement: blank, a comment or a metacommand.
fn no_statement(text: &[u8]) -> bool {
    let t = text.trim_ascii();
    t.is_empty()
        || t.starts_with(b"'")
        || t.starts_with(b"$")
        || t.get(..3).is_some_and(|w| w.eq_ignore_ascii_case(b"REM"))
}

fn decide(s: &crate::Session, step: &Step, frame: &Value, total: i64) -> Then {
    let Some(procedure) = s.basic_function(frame) else {
        return Then::StepOut;
    };
    let Some((_, file)) = s.basic_frame(frame) else {
        return Then::Next;
    };
    let line = frame["line"].as_u64().unwrap_or(0);
    let column = frame["column"].as_u64().unwrap_or(1);
    if let Some(pr) = procedure.map(|i| &s.symbols.procedures[i])
        && pr.file == file
        && pr.line == line
    {
        return Then::Next;
    }
    let new_line = step.mid_line.is_some_and(|at| at != (file, line));
    match step.kind {
        Kind::Entry if s.line_text(file, line).is_some_and(no_statement) => Then::Next,
        Kind::Entry => Then::Report,
        _ if column == 1 || new_line || !(total < step.depth || step.returning) => Then::Report,
        Kind::In => Then::StepIn,
        _ => Then::Next,
    }
}

/// The BASIC line of a stop that [`decide`] steps on from in the middle of a line, for [`Step::mid_line`].
fn mid_line_of(s: &crate::Session, frame: &Value) -> Option<(usize, u64)> {
    let (_, file) = s.basic_frame(frame)?;
    Some((file, frame["line"].as_u64()?))
}

/// A `stopped` event of the backend.
pub fn stopped(p: &mut Proxy, m: Value) -> Result<(), String> {
    let body = &m["body"];
    let reason = body["reason"].as_str().unwrap_or("").to_string();
    let thread = body["threadId"].as_i64().unwrap_or(0);
    // A negative one is `lldb`'s own, such as that of a `thread until` at the address of the client's.
    let hits: Vec<i64> = body["hitBreakpointIds"]
        .as_array()
        .map(|h| h.iter().filter_map(Value::as_i64).filter(|&id| id >= 0).collect())
        .unwrap_or_default();
    if reason != "step" || p.state.session.as_ref().is_some_and(|s| s.pausing) {
        drop_run(p);
    }
    let Some(s) = p.state.session.as_mut() else {
        return p.send_client(m).map(|_| ());
    };
    let was_paused = std::mem::take(&mut s.paused);
    match s.breakpoints.own_stop(&hits) {
        Some(Own::Main) => {
            s.program_thread = Some(thread);
            s.breakpoints.drop_main();
            let entry = s.stop_on_entry;
            s.starting = !entry;
            // The program goes on without the breakpoint's removal rather than stop where the client set nothing.
            if let Err(e) = breakpoints::sync(p) {
                p.event(
                    "output",
                    json!({"category": "console", "output": format!("qb64rust dap: {e}\n")}),
                )?;
            }
            return if entry {
                start_entry(p, thread)
            } else {
                p.send("continue", json!({"threadId": thread}))
            };
        }
        Some(Own::Error) => return error_stop(p, thread),
        None => {}
    }
    if reason == "step" && s.step.is_some() && !s.pausing {
        return step_on(p, thread);
    }
    // `lldb-dap` sends an event for each thread with a reason to stop. On Linux a pause is a signal to one thread,
    // and the program's thread may be at a breakpoint in the same halt (measured, 2026-12-29). When the client has
    // been told of the halt, another event of it neither resumes the program nor takes the pause back. On macOS the
    // other event is a `step` when `lldb` was taking the program past a breakpoint (measured, 2026-12-29).
    let told = s.told;
    let other_thread = s.program_thread.is_some_and(|t| t != thread);
    if told && was_paused && (reason == "step" || reason == "exception" && other_thread) {
        s.paused = true;
        return Ok(());
    }
    // `lldb-dap` 19 reports a stop at a data breakpoint as `breakpoint`, described `watchpoint <n>`; later ones as
    // `data breakpoint` (measured, task 4.2 of `m7-linux`).
    let watchpoint = reason == "breakpoint"
        && body["description"]
            .as_str()
            .is_some_and(|d| d.starts_with("watchpoint "));
    let data = watchpoint || reason == "data breakpoint";
    let skipped = (data || reason == "breakpoint")
        && !hits.iter().any(|&h| s.breakpoints.is_own(Some(h)))
        && !conditions::stops(p, thread, &hits, data)?;
    if skipped && told {
        if let Some(s) = p.state.session.as_mut() {
            s.paused = was_paused;
        }
        return Ok(());
    }
    // A pause that came while the program was stopped here brings no stop of its own: this one is it.
    if skipped && p.state.session.as_ref().is_none_or(|s| !s.pausing) {
        return conditions::go_on(p, thread);
    }
    let Some(s) = p.state.session.as_mut() else {
        return Ok(());
    };
    s.step = None;
    let is_program = s.program_thread.is_none_or(|t| t == thread);
    let pausing = std::mem::take(&mut s.pausing);
    // A pause stops the process on a thread of its own (`DbgUiRemoteBreakin`), reported as an exception. Any other
    // exception on another thread (a fault in a thread of libqb's) is reported as it came. `lldb-dap` names the stop
    // of a pause `step` at times (measured on Windows, 2026-12-26).
    let paused = skipped || pausing && (reason == "step" || reason == "exception" && !is_program);
    let reason = if paused {
        "pause".to_string()
    } else if watchpoint {
        "data breakpoint".to_string()
    } else {
        reason
    };
    s.paused = paused;
    let client_hits: Vec<i64> = hits.into_iter().filter(|&h| !s.breakpoints.is_own(Some(h))).collect();
    let mut out = json!({"reason": reason, "allThreadsStopped": true});
    for key in ["description", "text"] {
        if !body[key].is_null() && reason != "pause" {
            out[key] = body[key].clone();
        }
    }
    if !client_hits.is_empty() && !paused {
        out["hitBreakpointIds"] = json!(client_hits);
    }
    // Without the line the pause is still one.
    if paused && let Err(e) = waits::find_line(p) {
        eprintln!("qb64rust dap: the line of a wait: {e}");
    }
    report(p, out, thread)
}

/// Sends the client a stop on the program's thread.
pub(crate) fn report(p: &mut Proxy, mut body: Value, thread: i64) -> Result<(), String> {
    let program = match p.state.session.as_mut() {
        Some(s) => {
            s.step = None;
            s.starting = false;
            s.told = true;
            s.resumed();
            s.program_thread.unwrap_or(thread)
        }
        None => thread,
    };
    body["threadId"] = json!(program);
    body["allThreadsStopped"] = json!(true);
    p.event("stopped", body)
}

pub(crate) fn step_on(p: &mut Proxy, thread: i64) -> Result<(), String> {
    let (frames, total) = stack::backend_frames(p, &json!(thread))?;
    let Some(s) = p.state.session.as_mut() else {
        return Ok(());
    };
    let Some(step) = s.step.as_mut() else {
        return Ok(());
    };
    step.count += 1;
    let kind = step.kind;
    let reason = if kind == Kind::Entry { "entry" } else { "step" };
    if step.count > MAX_STEPS {
        p.event(
            "output",
            json!({"category": "console", "output": format!(
                "qb64rust dap: the step was cut short after {MAX_STEPS} steps of lldb's\n")}),
        )?;
        return report(p, json!({"reason": reason}), thread);
    }
    if step.waiting
        && let Some(at) = frames.first().and_then(|f| mid_line_of(s, f))
        && let Some(step) = s.step.as_mut()
    {
        step.waiting = false;
        if step.from == Some(at) && step.depth == total {
            // From here on it is a step from the BASIC line, as from a breakpoint on it.
            step.returning = false;
            return p.send(kind.command(), json!({"threadId": thread}));
        }
    }
    let then = match (frames.first(), s.step.as_ref()) {
        (Some(top), Some(step)) => decide(s, step, top, total),
        _ => Then::Report,
    };
    // A step on with `next` or `stepIn` from a BASIC line that was not reported is from the middle of that line.
    let mid = match (&then, frames.first()) {
        (Then::Next | Then::StepIn, Some(top)) => mid_line_of(s, top),
        _ => None,
    };
    if let Some(step) = s.step.as_mut() {
        step.returning = then == Then::StepOut;
        if mid.is_some() {
            step.mid_line = mid;
        }
    }
    match then {
        Then::Report => report(p, json!({"reason": reason}), thread),
        Then::Next => p.send("next", json!({"threadId": thread})),
        Then::StepIn => p.send("stepIn", json!({"threadId": thread})),
        Then::StepOut => p.send("stepOut", json!({"threadId": thread})),
    }
}

/// A stop on the proxy's breakpoint on libqb's `error` (design D10): the code is the first argument, in
/// [`crate::FIRST_ARG`].
fn error_stop(p: &mut Proxy, thread: i64) -> Result<(), String> {
    let (frames, _) = stack::backend_frames(p, &json!(thread))?;
    let frame = frames.first().map_or(Value::Null, |f| f["id"].clone());
    let code = p
        .call(
            "evaluate",
            json!({"expression": format!("(int){}", crate::FIRST_ARG), "frameId": frame, "context": "watch"}),
        )
        .ok()
        .and_then(|b| b["result"].as_str().and_then(|r| r.trim().parse::<i64>().ok()))
        .unwrap_or(0);
    let (code, text) = error_text(code);
    let description = format!("Error {code}: {text}");
    if let Some(s) = p.state.session.as_mut() {
        s.error = Some((code, text));
    }
    report(
        p,
        json!({"reason": "exception", "description": description, "text": format!("Error {code}")}),
        thread,
    )
}

#[cfg(test)]
mod tests {
    use super::{line_entry, no_statement};

    #[test]
    fn lines_without_a_statement() {
        assert!(no_statement(b"$CONSOLE:ONLY\r"));
        assert!(no_statement(b"  ' a comment"));
        assert!(no_statement(b"REM x"));
        assert!(no_statement(b""));
        assert!(!no_statement(b"x = 1"));
    }

    #[test]
    fn line_entries_with_and_without_a_column() {
        let read = |place: &str| {
            let entry = format!("[0x00007ff6000000a0-0x00007ff6000000af): {place}");
            line_entry(&entry).map(|(at, path, line)| (at, path.to_string(), line))
        };
        let found = |path: &str| Some((0x7ff6_0000_00a0, path.to_string(), 14));
        assert_eq!(read("<c:>/a.bas:14:5"), found("<c:>/a.bas"));
        assert_eq!(read("<c:>/a.bas:14"), found("<c:>/a.bas"));
        assert_eq!(read("a.bas:14"), found("a.bas"));
        assert_eq!(read("a.bas"), None);
        assert_eq!(line_entry("Lines found in module `a.exe"), None);
    }
}
