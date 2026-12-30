//! IR to the C++ fragments that the old runtime's `qbx.cpp` includes (design D7).
//!
//! Only the ABI must match the old compiler: the names `qbx.cpp` and libqb refer to, calling conventions, the
//! fragment set, the statement wrapper and the per-item error check of PRINT. Spelling and layout are free;
//! variable names follow the old scheme (`__LONG_A`, `_SUB_BUMP_LONG_X`) for readers of generated code and the M5
//! debugger.
//!
//! Storage classes (design D7 of `m2-procedures-and-errors`): global and `STATIC` variables are pointers declared
//! in `global.txt` and allocated once in `maindata.txt`; locals and FUNCTION results are pointers declared and
//! allocated in the procedure's `dataK.txt` on every call, from the `mem_static` arena that the epilogue rewinds;
//! a parameter is the C parameter itself. An [`Arg::Temp`] becomes `&(passN=<value>)` with `passN` declared in the
//! data fragment of the body that makes the call; a string copy passes the temporary `qbs*` directly.
//!
//! Error handling (D7): each label used by [`Op::SetHandler`] or [`Op::NewHandler`] gets a handler number from 1, in
//! the order the emitter meets them; `error_goto_line` holds the active one, `error_handler_history` the kept ones, and `mainerr.txt`, which `qbx.cpp` places at the top
//! of `QBMAIN`, jumps to it. The runtime runs a handler by calling `QBMAIN` again from the statement boundary
//! (`evnt`); the handler's resume returns from that call (retry and next) or jumps to a label in it.
//!
//! Control flow (design D9 of `m2-control-flow-slice`): a body's labels are C++ labels of its function, user labels
//! `LABEL_<NAME>` followed by the old compiler's event check, the lowering's `L_<n>` without one. A jump or branch
//! is a `goto` out of its statement's `do{…}while(r);`, which skips the statement's boundary, as in the old
//! compiler. `GOSUB` pushes a program-wide return id G on libqb's `return_point` stack and jumps; `RETURN_G:;`
//! inside the same statement is where `RETURN` comes back, through the switch in `retK.txt` of its body (K = 0 for
//! the main module), which the `RETURN` statement includes. The lowering's temporaries are plain C variables:
//! `static` in `maindata.txt` for the main module, per call in `dataK.txt`; none is declared inside a statement,
//! so no `goto` crosses an initialisation.

// A new type or operator must be handled everywhere, not fall into a `_ =>` arm (studies\archive\21).
#![warn(clippy::wildcard_enum_match_arm)]

// The emitter by concern (design D6 of `m2-core-builtins`): each module adds the `Emitter` methods of its part.
mod arrays;
mod builtins;
mod call_trace;
mod chain;
mod cmem;
mod collections;
mod copies;
mod coverage;
mod debug;
mod decl;
mod enums;
mod events;
mod io;
mod library;
mod mem;
mod names;
mod order;
mod owner;
mod place;
mod procs;
mod quickbasic_args;
mod refs;
mod stmt;
mod text;
mod trace;
mod tries;
mod value;

pub use call_trace::CallTrace;
pub use coverage::Coverage;
pub use debug::{DebugFile, DebugInfo, Reach, reach};
pub use library::{Linkage, Resolved, ResolvedLibrary, dll_handle, split_version, strip_version};
pub use names::{c_type, proc_name, var_name};
pub use trace::Trace;

use decl::is_qbs;
use names::{c_string, line_name};
use qb64rust_base::FileId;
use qb64rust_ir::{Body, ErrorTo, LabelId, Op, Program, RunTarget, Shape, StartBounds, Var};
use std::collections::HashMap;
use std::fmt::Write as _;

/// The version string `func__compvers` returns (measured from `qb64pe.exe` 4.7.0).
pub const COMPILER_VERSION: &str = "QB64-PE v4.7.0-GLFW-UNKNOWN";

/// Every fragment `qbx.cpp` includes, in a fixed order. Those the program has nothing for are written empty.
/// Each procedure K (from 1) adds `mainK.txt`, `dataK.txt` and `freeK.txt` after them.
pub const FRAGMENTS: &[&str] = &[
    "global.txt",
    "regsf.txt",
    "dyninfo.txt",
    "clear.txt",
    "inpchain.txt",
    "chain.txt",
    "onstrig.txt",
    "onkey.txt",
    "ontimer.txt",
    "maindata.txt",
    "mainerr.txt",
    "runline.txt",
    "ontimerj.txt",
    "onkeyj.txt",
    "onstrigj.txt",
    "main.txt",
    "main0.txt",
    "mainfree.txt",
];

/// The emitted fragments: (file name, contents), one per entry of [`FRAGMENTS`], then three per procedure, and a
/// `retK.txt` for each body that has a `RETURN` without label (`ret0.txt` for the main module).
pub struct Fragments {
    pub files: Vec<(String, String)>,
}

impl Fragments {
    pub fn get(&self, name: &str) -> &str {
        &self.files.iter().find(|(n, _)| n == name).unwrap().1
    }
}

/// Emits the program. `source_name` goes into the `#line` directives; `included` names the files the program
/// included, as shown in diagnostics (their statements get their own `#line` name, and their event checks report
/// the file, as the old compiler's do: `evnt(line, line in file, "file")`, measured `verification\
/// v19_include_runtime_error`: "Line: 3 (in raise.bi)"). `resolved` is what the driver found for the program's
/// `DECLARE LIBRARY` blocks.
pub fn emit(p: &Program, source_name: &str, included: &HashMap<FileId, String>, resolved: &Resolved) -> Fragments {
    emit_with(p, source_name, included, resolved, Watch::default(), None)
}

/// What a build adds to the program to watch it run. Each is `None` in a build without it, and the build with none
/// is [`emit`]'s.
#[derive(Clone, Copy, Default)]
pub struct Watch<'w> {
    /// A counter at each source statement (design D1 of `cws-whole-game`, `coverage.rs`).
    pub coverage: Option<&'w Coverage<'w>>,
    /// A record call at each store into a variable (OpenSpec change `value-trace`, `trace.rs`).
    pub trace: Option<&'w Trace>,
    /// A call stack in a runtime error's message (OpenSpec change `call-trace`, `call_trace.rs`).
    pub call_trace: Option<&'w CallTrace<'w>>,
}

/// [`emit`], with what `watch` adds. `log_folder` (the working folder with its separator) is put before each name
/// of `source_name` and `included` that is relative, for the file a log statement names, as the old compiler names
/// it from its start folder (design D2 of `m4-handlers-logging-checking`); without it the names are as given.
pub fn emit_with(
    p: &Program,
    source_name: &str,
    included: &HashMap<FileId, String>,
    resolved: &Resolved,
    watch: Watch,
    log_folder: Option<&str>,
) -> Fragments {
    emit_all(p, source_name, included, resolved, watch, log_folder, None).0
}

/// [`emit_with`], and the debug symbol file of the program as these fragments build it (design D2 of
/// `m5-debug-build-symbols`, `debug.rs`); `files` is each file's path, as `source_name` and `included` name it, and
/// the hash of its bytes, by its index. The fragments are [`emit_with`]'s.
pub fn emit_debug(
    p: &Program,
    source_name: &str,
    included: &HashMap<FileId, String>,
    resolved: &Resolved,
    watch: Watch,
    log_folder: Option<&str>,
    files: &[DebugFile],
) -> (Fragments, DebugInfo) {
    let (fragments, info) = emit_all(p, source_name, included, resolved, watch, log_folder, Some(files));
    (fragments, info.expect("asked for"))
}

fn emit_all(
    p: &Program,
    source_name: &str,
    included: &HashMap<FileId, String>,
    resolved: &Resolved,
    watch: Watch,
    log_folder: Option<&str>,
    debug_files: Option<&[DebugFile]>,
) -> (Fragments, Option<DebugInfo>) {
    let log_name = |name: &str| {
        let full = match log_folder {
            Some(folder) if std::path::Path::new(name).is_relative() => format!("{folder}{name}"),
            _ => name.to_string(),
        };
        names::escape_string(full.as_bytes())
    };
    let log_files: HashMap<FileId, String> = included.iter().map(|(&f, name)| (f, log_name(name))).collect();
    let log_main = log_name(source_name);
    let standard_files = (included.iter())
        .filter(|(_, name)| qb64rust_builtins::standard_module_file(name).is_some())
        .map(|(&f, _)| f)
        .collect();
    let included = included
        .iter()
        .map(|(&f, name)| {
            let base = name.rsplit(['/', '\\']).next().unwrap_or(name);
            (f, (line_name(name), c_string(base.as_bytes())))
        })
        .collect();
    let mut e = Emitter {
        p,
        debug: debug_files.is_some(),
        resolved,
        line_file: line_name(source_name),
        included,
        standard_files,
        skip: 0,
        inside: Vec::new(),
        pass: 0,
        pass_decls: Vec::new(),
        pass_frees: Vec::new(),
        item_backs: Vec::new(),
        ref_temps: false,
        ref_colls: Vec::new(),
        keep: false,
        held_exprs: HashMap::new(),
        held_places: HashMap::new(),
        held_bytes: HashMap::new(),
        held_args: HashMap::new(),
        lent_places: HashMap::new(),
        slots: Vec::new(),
        byte_element: 0,
        runs: 0,
        run_lines: String::new(),
        unwind: p.procs.iter().any(|q| {
            q.body
                .stmts
                .iter()
                .flat_map(|s| &s.ops)
                .any(|op| matches!(op, Op::Run(t) if !matches!(t, RunTarget::File(_))))
        }),
        tries: tries::in_program(p),
        finallys: tries::finally_in_program(p),
        nums: false,
        try_test: String::new(),
        try_to: None,
        handlers: Vec::new(),
        body: &p.main,
        k: 0,
        gosubs: 0,
        ret_cases: String::new(),
        returns: false,
        funcs: 0,
        func_decls: Vec::new(),
        enums_used: std::collections::BTreeSet::new(),
        text_used: false,
        file_types: Vec::new(),
        file_buffers: 0,
        stmt_at: (None, 0, None),
        checking: true,
        keeps: false,
        guard: false,
        last: false,
        log_files,
        log_main,
        subfunc: None,
        on_timer: events::EventCode::default(),
        on_key: events::EventCode::default(),
        on_strig: events::EventCode::default(),
        coverage: watch.coverage.map(coverage::Counters::new),
        trace: watch.trace.map(|t| trace::Entries::new(t, p)),
        call_trace: watch.call_trace.map(call_trace::Sites::new),
    };
    let mut files: Vec<(String, String)> = FRAGMENTS.iter().map(|n| (n.to_string(), String::new())).collect();
    let mut set = |name: &str, text: String| files.iter_mut().find(|(n, _)| n == name).unwrap().1 = text;
    set("global.txt", e.global() + &e.library_globals());
    // The window's resizing, which libqb reads from here (`qb64pe.bas` 13100–13106).
    let mut dyninfo = String::new();
    if p.settings.resize != qb64rust_ir::Resize::Off {
        dyninfo.push_str("ScreenResize=1;\n");
    }
    let scale = p.settings.resize.scale();
    if scale != 0 {
        writeln!(dyninfo, "ScreenResizeScale={scale};").unwrap();
    }
    set("dyninfo.txt", dyninfo);
    set("chain.txt", e.chain_save());
    set("inpchain.txt", e.chain_load());
    // The libraries' headers and prototypes first: a program procedure's prototype names no type of theirs.
    set("regsf.txt", e.library_prototypes() + &e.prototypes());
    set("clear.txt", e.per_program_var(|v, n| e.clear(v, n)) + &e.start_values());
    set(
        "mainfree.txt",
        e.per_program_var(|v, n| {
            if v.is_array() {
                String::new()
            } else if is_qbs(v.ty) {
                format!("qbs_free({n});\n")
            } else if let t @ qb64rust_ir::collection_types!() = v.ty {
                collections::call(t, "free", n)
            } else {
                // The strings and dynamic member arrays a variable of a user type holds; a reference's count.
                if let qb64rust_ir::Ty::User(_) | qb64rust_ir::ref_types!() = v.ty {
                    e.free_value(v.ty, &format!("(char*){n}"))
                } else {
                    String::new()
                }
            }
        }),
    );
    // Procedure K is the K-th program procedure; a library procedure has no fragments.
    let program_procs = p.procs.iter().filter(|q| q.external.is_none()).count();
    let mut main = String::from("#include \"main0.txt\"\n");
    for k in 1..=program_procs {
        writeln!(main, "#include \"main{k}.txt\"").unwrap();
    }
    // The time of the C++ build only for a program that calls `_COMPILEDATE$` or `_COMPILETIME$`, which is never taken
    // from a cache; any other program's build is the same bytes each time (`DECISIONS.md` 2026-10-27), and nothing
    // calls these two functions in it.
    let (date, time) = if p.settings.compile_stamp {
        ("__DATE__", "__TIME__")
    } else {
        ("\"\"", "\"\"")
    };
    write!(
        main,
        "qbs *func__compdate() {{\nreturn qbs_new_txt({date});\n}}\n\
         qbs *func__comptime() {{\nreturn qbs_new_txt({time});\n}}\n\
         qbs *func__compvers() {{\nreturn qbs_new_txt(\"{COMPILER_VERSION}\");\n}}\n"
    )
    .unwrap();
    set("main.txt", main);
    // main0 first: it collects the `passN` declarations that go into maindata.txt.
    let main0 = e.main0();
    set("main0.txt", main0);
    // The libraries' start first, as the old compiler's: a `DYNAMIC` library's errors come before anything else.
    // The first line of `QBMAIN` that the emitter writes, before any jump in it. A handler and an event's label enter
    // `QBMAIN` again, where no `TRY` part is open.
    let mut maindata = e.try_frame(&p.main);
    maindata.push_str(&e.library_start());
    // Each variable's allocation, and that of an array `STATIC a(bounds)` declared with bounds known when
    // compiling after it; the allocations with bounds read when they run follow the declarations they may use.
    let mut read = String::new();
    let mut at_start = |e: &mut Emitter, maindata: &mut String, v: &Var, n: &str, bounds: &StartBounds| {
        let text = e.allocate_at_start(v, n, bounds);
        match bounds {
            StartBounds::Values(_) => maindata.push_str(&text),
            StartBounds::Read(_) => read.push_str(&text),
        }
    };
    let mut allocs = Vec::new();
    for (i, v) in p.vars.iter().enumerate().filter(|(_, v)| decl::lives_for_program(v)) {
        let n = names::var_name(p, v);
        let mut text = e.alloc(v, &n);
        if let Shape::Dynamic {
            at_start: Some(bounds), ..
        } = &v.shape
        {
            at_start(&mut e, &mut text, v, &n, bounds);
        }
        allocs.push((i, text));
    }
    // The allocations other declarations add (`STATIC a(n)` beside a shared array), after every array's own.
    let mut added = String::new();
    for (id, bounds) in &p.start_allocations {
        let v = p.var(*id);
        at_start(&mut e, &mut added, v, &names::var_name(p, v), bounds);
    }
    let temps = e.temps(None);
    // The main module's slots in conventional memory among the variables, as the old compiler writes its data
    // fragment; taken after everything above, which may make one.
    maindata.push_str(&e.with_slots(allocs));
    maindata.push_str(&added);
    maindata.push_str(&e.start_values());
    maindata.push_str(&temps);
    for d in std::mem::take(&mut e.pass_decls) {
        maindata.push_str(&d);
    }
    maindata.push_str(&read);
    set("maindata.txt", maindata);
    if let Some(ret) = e.take_ret(0) {
        files.push(("ret0.txt".into(), ret));
    }
    let program_procs = p.procs.iter().enumerate().filter(|(_, q)| q.external.is_none());
    for (k, (i, proc)) in (1..).zip(program_procs) {
        let (main_k, data_k, free_k) = e.procedure(i, proc, k);
        files.push((format!("main{k}.txt"), main_k));
        files.push((format!("data{k}.txt"), data_k));
        files.push((format!("free{k}.txt"), free_k));
        if let Some(ret) = e.take_ret(k) {
            files.push((format!("ret{k}.txt"), ret));
        }
    }
    // Last: the handlers are numbered while the bodies are emitted.
    let mut mainerr = String::from(
        "if (!error_handler_history) error_handler_history = qbs_new(0, 0);\nif (error_occurred){ error_occurred=0;\n",
    );
    // A call-trace build's handler runs in a frame of its own, with no place below it (design D5 of `call-trace`).
    let handler_frame = if e.call_trace.is_some() {
        " qbr_ct_push_at(1,0);"
    } else {
        ""
    };
    for (i, &l) in e.handlers.iter().enumerate() {
        writeln!(
            mainerr,
            "if (error_goto_line=={}){{error_handling=1;{handler_frame} goto {};}}",
            i + 1,
            e.label_name(l)
        )
        .unwrap();
    }
    mainerr.push_str("exit(99);\n}\n");
    files.iter_mut().find(|(n, _)| n == "mainerr.txt").unwrap().1 = mainerr;
    // Also last: the handlers of events are numbered while the bodies are emitted.
    for (name, text) in [
        ("ontimer.txt", std::mem::take(&mut e.on_timer.cases)),
        ("ontimerj.txt", std::mem::take(&mut e.on_timer.jumpers)),
        ("onkey.txt", std::mem::take(&mut e.on_key.cases)),
        ("onkeyj.txt", std::mem::take(&mut e.on_key.jumpers)),
        ("onstrig.txt", std::mem::take(&mut e.on_strig.cases)),
        ("onstrigj.txt", std::mem::take(&mut e.on_strig.jumpers)),
    ] {
        files.iter_mut().find(|(n, _)| n == name).unwrap().1 = text;
    }
    // Also last: the entries of `RUN label` in procedures are numbered while the bodies are emitted.
    files.iter_mut().find(|(n, _)| n == "runline.txt").unwrap().1 = std::mem::take(&mut e.run_lines);
    // Also last: the temporaries of blocks are counted while the bodies are emitted.
    let global = &mut files.iter_mut().find(|(n, _)| n == "global.txt").unwrap().1;
    global.extend(e.func_decls.drain(..));
    // Also last: the enums are looked up while the bodies are emitted (design D8 of `extensions-switch-enum`).
    global.push_str(&enums::tables(p, &e.enums_used));
    // Also last: the characters of strings are read while the bodies are emitted (OpenSpec change `utf8-strings`).
    global.push_str(&text::runtime(p, e.text_used || p.helpers.contains(&"text")));
    if e.tries {
        global.push_str(tries::RUNTIME);
    }
    global.push_str(tries::message_header(p));
    global.push_str(tries::errors_end(p));
    if e.finallys {
        global.push_str(tries::FINALLY_RUNTIME);
    }
    if p.lends {
        global.push_str(value::LENT_RUNTIME);
    }
    // Also last: known once the bodies are emitted.
    if e.nums {
        global.push_str(value::NUM_RUNTIME);
    }
    // A UTF-8 program's screen reads characters (OpenSpec change `utf8-screen`, design D1).
    global.push_str(text::screen_flag(p));
    global.push_str(&e.chain_globals());
    // Also last: the statements are numbered while the bodies are emitted.
    if let Some(c) = &e.coverage {
        global.push_str(&c.table());
    }
    // Also last: the entries of a value-trace build are numbered while the bodies are emitted.
    if let Some(t) = &e.trace {
        // A line left here came from C++ written after the last body, and would never be written.
        debug_assert!(
            t.after.is_empty(),
            "a value-trace build's after-call lines were left after the bodies"
        );
        global.push_str(&t.table());
    }
    // Also last: the sites of a call-trace build are numbered while the bodies are emitted.
    if let Some(c) = &e.call_trace {
        global.push_str(&c.table(p));
        if e.keeps_stack() {
            global.push_str(tries::FINALLY_STACK);
        }
    }
    let info = debug_files.map(|f| e.debug_info(f));
    (Fragments { files }, info)
}

/// Text form for snapshots: each non-empty fragment under a header, then the list of empty ones.
pub fn dump(f: &Fragments) -> String {
    let mut out = String::new();
    let mut empty = Vec::new();
    for (name, text) in &f.files {
        if text.is_empty() {
            empty.push(name.as_str());
        } else {
            writeln!(out, "==> {name} <==").unwrap();
            out.push_str(text);
        }
    }
    writeln!(out, "==> empty: {}", empty.join(" ")).unwrap();
    out
}

struct Emitter<'a> {
    p: &'a Program,
    /// A debug build (`emit_debug`): the C++ is laid out for a debugger where that differs (`procs.rs`, the label of
    /// a procedure's end on Linux).
    debug: bool,
    /// The files of the program's libraries (`library.rs`).
    resolved: &'a Resolved,
    line_file: String,
    /// Per included file: its `#line` name and its base name as a C string (for `evnt`).
    included: HashMap<FileId, (String, String)>,
    /// The files of the standard modules the program imports: their statements have no event check, so an error
    /// they raise is raised at the caller's statement, with its line, as a built-in's is (user, 2026-12-09).
    standard_files: std::collections::HashSet<FileId>,
    /// Counter for the `skipN` labels of PRINT statements.
    skip: u32,
    /// The allocations of the op of items being written, each by the part it runs before (`io.rs`,
    /// [`Emitter::allocs_before`]).
    inside: Vec<(usize, qb64rust_ir::Allocation)>,
    /// Counter for the `passN` by-value temporaries.
    pass: u32,
    /// Declarations of the `passN` of the body being emitted.
    pass_decls: Vec<String>,
    /// What frees the `passN` of the procedure being emitted when it is left: a list's or map's copy for a call.
    pass_frees: Vec<String>,
    /// What stores the items passed to the call being written back after it (design D8 of `lists-and-maps`):
    /// [`Emitter::args`] gathers them from [`Emitter::arg`].
    item_backs: Vec<String>,
    /// Whether the operation being written holds references until it ends ([`Emitter::ref_temp`], `refs.rs`).
    ref_temps: bool,
    /// The lists and maps of references that the operation being written holds ([`Emitter::coll_pass`]), each as what
    /// frees it: their records are let go as the operation ends, as those of [`Emitter::ref_temps`] are.
    ref_colls: Vec<String>,
    /// Whether a shared record a place lies in is kept while the place is used ([`Emitter::keeping`]): the place is
    /// passed to a procedure, or held while one runs.
    keep: bool,
    /// The parts of the group being written that are held in a `seqN` temporary, by their address in the IR
    /// (`order.rs`): an expression's temporary, which [`Emitter::value`] gives for it, and a place's position, which
    /// `load_place`, `place_ref` and `bytes_of` start from.
    held_exprs: HashMap<*const qb64rust_ir::Expr, order::Hold<String>>,
    held_places: HashMap<*const qb64rust_ir::Place, order::Hold<order::HeldPlace>>,
    /// The bytes of an array or a place held as a whole `byte_element` call, by [`order::Bytes::key`], which `block`
    /// and `rest_bytes` give.
    held_bytes: HashMap<*const (), order::Hold<String>>,
    /// The arguments copied before a later one is evaluated ([`Emitter::early_copy`]), which `arg` passes.
    held_args: HashMap<*const qb64rust_ir::Arg, order::Hold<String>>,
    /// The places that the call being written lends and that are not written yet, each with the array it lies in
    /// ([`Emitter::note_lent`]).
    lent_places: HashMap<*const qb64rust_ir::Place, qb64rust_ir::VarId>,
    /// The slots in conventional memory of the body being emitted, each with the number of variables made before
    /// it ([`Emitter::cmem_slot`]).
    slots: Vec<(u32, String)>,
    /// Counter for the `byte_element_N` temporaries of graphics `GET` and `PUT`.
    byte_element: u32,
    /// The `RUN label` statements of procedures so far, and their entries of `runline.txt` (`stmt.rs`).
    runs: u32,
    run_lines: String,
    /// A procedure of the program holds a `RUN` that starts the program again (not `RUN file$`): the active procedures
    /// are left first, and the main module runs it (`studies\39` row 14, `DIVERGENCES-QB64PE.md` D-046; `stmt.rs`
    /// `Op::Run`). Only then is the code of that unwind written.
    unwind: bool,
    /// The program has a `TRY` block: `try_rt.h` goes into `global.txt`, and the statements get their tests
    /// ([`Emitter::try_test_at`]).
    tries: bool,
    /// The program has a `FINALLY` part: `finally_rt.h` goes into `global.txt` too.
    finallys: bool,
    /// A body calls a helper of `num_rt.h`.
    nums: bool,
    /// The test of the statement being emitted, and where it goes.
    try_test: String,
    try_to: Option<ErrorTo>,
    /// Handler labels; handler number N is entry N - 1.
    handlers: Vec<LabelId>,
    /// The body being emitted, whose labels the jumps name, and its number K (0 for the main module).
    body: &'a Body,
    k: usize,
    /// Return ids of `GOSUB`s emitted so far in the program; the next one is this plus 1.
    gosubs: u32,
    /// The `case`s of `retK.txt` of the body being emitted, one per `GOSUB` in it.
    ret_cases: String,
    /// Whether the body being emitted has a `RETURN` without label (which includes its `retK.txt`).
    returns: bool,
    /// Counter for the `funcN` temporaries a block of a built-in is held in, and their declarations, which go into
    /// `global.txt` (design D2 of `m3-mem`).
    funcs: u32,
    func_decls: Vec<String>,
    /// The enums the program looks up, by id: their tables go into `global.txt` (`enums.rs`).
    enums_used: std::collections::BTreeSet<u32>,
    /// Whether the program reads a string's characters: `text_rt.h` then goes into `global.txt` (`text.rs`).
    text_used: bool,
    /// The owner types whose file functions are in `func_decls` (`Emitter::owner_file`).
    file_types: Vec<qb64rust_ir::TypeId>,
    /// Counter for the buffers of those file statements, one per statement (`qbr_fbufN`).
    file_buffers: u32,
    /// The file, line and main-file line of the statement being emitted, for an event check inside it (`END n`).
    stmt_at: (Option<FileId>, u32, Option<u32>),
    /// The statement being emitted is checked ([`qb64rust_ir::Stmt::checked`]): false below `$CHECKING:OFF`, where an
    /// index has no `array_check` and the memory statements are written unchecked (design D4 of
    /// `m4-handlers-logging-checking`). True outside a body.
    checking: bool,
    /// The statement being emitted is an assignment that stores nothing once an error is pending
    /// (`qb64rust_ir::Stmt::keeps`).
    keeps: bool,
    /// The store being written tests for a pending error first: [`Self::keeps`], and an error is possible.
    guard: bool,
    /// Nothing is written after the operation being emitted but the end of its statement's `do{…}while(r);`, so a
    /// `break` in it ends the statement.
    last: bool,
    /// The file each included file is to a log statement, as a C string ([`emit_with`]), and the main file.
    log_files: HashMap<FileId, String>,
    log_main: String,
    /// The old compiler's C name of the procedure whose body is being emitted ([`names::old_proc_name`]); `None` in
    /// the main module.
    subfunc: Option<String>,
    /// The handlers of `ON TIMER` and of `ON KEY` (`events.rs`).
    on_timer: events::EventCode,
    on_key: events::EventCode,
    on_strig: events::EventCode,
    /// The counters of a coverage build (`coverage.rs`), `None` in any other.
    coverage: Option<coverage::Counters<'a>>,
    /// The entries of a value-trace build (`trace.rs`), `None` in any other.
    trace: Option<trace::Entries<'a>>,
    /// The sites of a call-trace build (`call_trace.rs`), `None` in any other.
    call_trace: Option<call_trace::Sites<'a>>,
}
