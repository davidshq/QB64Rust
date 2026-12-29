//! Typed tree to IR. A plain statement becomes one IR statement; a label statement becomes a position in its body;
//! a block becomes statements, labels and jumps, as in the table of design D8 (`m2-control-flow-slice`):
//!
//! | Source | Lowered (`L…`: labels the lowering makes) |
//! |---|---|
//! | `IF c THEN a ELSE b` | `Branch(c, Zero → Lelse)`; `a`; `Jump(Lend)`; `Lelse:` `b`; `Lend:` |
//! | `ELSEIF c THEN` | `Branch(c, Zero → Lnext, UseValue)` |
//! | `WHILE c` … `WEND` | `Ltop:` `Branch(c, Zero → Lexit)`; body; `Jump(Ltop)`; `Lexit:` |
//! | `DO WHILE c` / `DO UNTIL c` | as `WHILE`, with `Zero` / `NonZero` |
//! | `LOOP WHILE c` / `LOOP UNTIL c` | `Ltop:` body; `Branch(c, NonZero / Zero → Ltop)`; `Lexit:` |
//! | `FOR v = a TO b STEP s` | see [`Lowerer::for_loop`] |
//! | `EXIT FOR/DO/WHILE` | `Jump(Lexit)` of the innermost loop of that kind |
//! | `EXIT SELECT` | `Jump(Lend)` of the `SELECT` whose `CASE` it stands in ([`Lowerer::select`]) |
//! | `EXIT CASE` | `Jump` to the end of its `CASE` body ([`Lowerer::case_end`]); in a `CASE ELSE` as `EXIT SELECT` |
//! | `GOTO x` / `GOSUB x` / `RETURN` | `Jump(x)` / `Gosub(x)` / `Return` |
//! | `TRY a CATCH b FINALLY c END TRY` | see [`Lowerer::try_block`] |
//!
//! `IF c GOTO x` is an `IF` whose branch is `GOTO x`. Conditions of `IF`, `WHILE`, `DO` and `LOOP` are
//! [`OnError::Skip`] branches.

use crate::{
    Allocation, Body, EventHandler, Expr, ExprKind, Label, LabelId, OnError, Op, Place, PrintItem, Proc, ProcId,
    Program, Resume, Stmt, Storage, Ty, Var, VarId, When,
};
use crate::{ErrorTo, RunTarget, Takes};
use qb64rust_base::fixes::Fix;
use qb64rust_base::{Span, to_u32};
use qb64rust_sema as sema;
use qb64rust_sema::{BinOp, UnOp};

/// Lowers a checked program (one without errors).
/// The type the IR holds for a `sema` type: an enum's is `LONG`, as its values are (design D7 of
/// `extensions-switch-enum`). An expression's value is held as a `LONG` already (`Ty::storage`).
fn as_long(t: Ty) -> Ty {
    match t {
        Ty::Enum(_) => Ty::I32,
        // A list's or a map's ids stay; their item types are lowered in [`Program::lists`] and `maps`.
        sema::numeric_types!() | Ty::Str | Ty::FixedStr(_) | Ty::User(_) | sema::collection_types!() => t,
        // A shared record type's id stays too; its fields are lowered in [`Program::refs`].
        Ty::Ref { .. } => t,
        Ty::Nothing => unreachable!("{}", crate::NOTHING_UNREACHABLE),
    }
}

pub fn lower(p: &sema::Program) -> Program {
    let ids = LabelIds::new(p);
    let mut vars: Vec<Var> = p
        .vars
        .iter()
        .map(|v| Var {
            name: v.name.clone(),
            ty: as_long(v.ty),
            storage: storage(v.storage),
            shape: v.shape.clone(),
            conventional: v.conventional,
            instance: v.instance,
            sizing: v.sizing,
        })
        .collect();
    // The main module first, so the temporaries are numbered in source order as far as possible.
    let mut counts = Counts::default();
    let main = Lowerer::new(p, &ids, None, &mut vars, &mut counts).body(&p.stmts);
    let mut procs = Vec::new();
    for (q, i) in p.procs.iter().zip(0..) {
        let body = Lowerer::new(p, &ids, Some(sema::ProcId(i)), &mut vars, &mut counts).body(&q.stmts);
        procs.push(Proc {
            name: q.name.clone(),
            kind: match q.kind {
                sema::ProcKind::Function(t) => sema::ProcKind::Function(as_long(t)),
                sema::ProcKind::Sub => sema::ProcKind::Sub,
            },
            params: q.params.iter().map(|v| VarId(v.0)).collect(),
            copied: q.copied.iter().map(|(hidden, _)| VarId(hidden.0)).collect(),
            result: q.result.map(|v| VarId(v.0)),
            body,
            file: q.file,
            line: q.line,
            end_file: q.end_file,
            end_line: q.end_line,
            external: q.external.clone(),
        });
    }
    let program = Program {
        vars,
        procs,
        main,
        types: p
            .types
            .iter()
            .map(|t| sema::UserType {
                name: t.name.clone(),
                members: t
                    .members
                    .iter()
                    .map(|m| sema::Member {
                        ty: as_long(m.ty),
                        ..m.clone()
                    })
                    .collect(),
            })
            .collect(),
        enums: p.enums.clone(),
        lists: p.lists.iter().map(|&t| as_long(t)).collect(),
        maps: p.maps.iter().map(|&(k, v)| (as_long(k), as_long(v))).collect(),
        refs: p
            .refs
            .iter()
            .map(|r| {
                let mut r = r.clone();
                for f in &mut r.fields {
                    f.ty = as_long(f.ty);
                }
                r
            })
            .collect(),
        data: p.data.clone(),
        start_allocations: p.start_allocations.clone(),
        start_values: p.start_values.clone(),
        commons: p.commons.clone(),
        lends: p.lends,
        libraries: p.libraries.clone(),
        settings: crate::Settings {
            console: p.settings.console,
            window: p.settings.window,
            window_hidden: p.settings.window_hidden,
            asserts: p.settings.asserts,
            resize: p.settings.resize,
            runtime_parts: p.settings.runtime_parts.clone(),
            compile_stamp: p.settings.compile_stamp,
            exe_icon: p.settings.exe_icon.is_some(),
            version_info: p.settings.version_info.clone(),
            error_location: p.settings.error_location,
            errors_end: p.settings.errors_end,
            source_order: p.settings.source_order,
            fixes: p.settings.fixes,
        },
        platform: p.platform,
        strings: p.strings,
        helpers: p.helpers.clone(),
    };
    if cfg!(debug_assertions)
        && let Err(problems) = crate::validate(&program)
    {
        panic!("the lowering made an invalid IR:\n{}", problems.join("\n"));
    }
    program
}

/// A part of a `TRY` block that stands around a statement.
#[derive(Clone, Copy)]
struct Part {
    /// Of a `TRY` part, the label of its `CATCH` part.
    catch: Option<LabelId>,
    /// Of a `TRY` or a `CATCH` part, the label of the block's `FINALLY` part.
    finally: Option<LabelId>,
    /// It is a `CATCH` part.
    is_catch: bool,
}

/// The `FINALLY` part of an open block: the label it starts at, and the ways out of the block met so far.
struct Finally {
    label: LabelId,
    ways: Vec<Way>,
}

/// Where a way out of a block with a `FINALLY` part goes after that part.
#[derive(Clone, Copy, PartialEq)]
enum Way {
    Label(LabelId),
    /// Out of the procedure.
    Exit,
}

/// How many blocks of each kind with hidden variables the lowering has met in the program.
#[derive(Default)]
struct Counts {
    fors: u32,
    selects: u32,
    ons: u32,
}

/// The lowering of one body.
struct Lowerer<'a> {
    p: &'a sema::Program,
    ids: &'a LabelIds,
    /// The body: `None` for the main module.
    owner: Option<sema::ProcId>,
    /// The program's variables; the lowering adds its temporaries.
    vars: &'a mut Vec<Var>,
    /// Blocks lowered so far in the program, for the names of their hidden variables.
    counts: &'a mut Counts,
    labels: Vec<Label>,
    /// The parts of `TRY` blocks around the statement being lowered, innermost last.
    parts: Vec<Part>,
    /// The `FINALLY` parts of the blocks around it, the outermost first; its own part, when it stands in one, too.
    finallys: Vec<Finally>,
    /// How many of them stand around each label of `labels`. No jump enters a part, so the parts around a jump's
    /// target are the first ones of those around the jump.
    label_parts: Vec<usize>,
    stmts: Vec<Stmt>,
    /// The exit labels of the loops around the statement being lowered, innermost last, each with its continue
    /// label, made by the first `_CONTINUE` that targets the loop (design D1 of `m4-devices-continue-paths`).
    exits: Vec<(sema::LoopKind, LabelId, Option<LabelId>)>,
    /// The `CASE` bodies around the statement being lowered, innermost last: the end label of each one's
    /// `SELECT`, and whether it is a `CASE ELSE`. A loop inside a `CASE` does not hide it, and a `SELECT` inside
    /// a loop does not hide the loop from `EXIT FOR`.
    selects: Vec<(LabelId, bool)>,
    /// The labels `EXIT CASE`s jump to, waiting to be placed at the end of the next `CASE` body that closes
    /// ([`Lowerer::case_end`]), each with whether it was made in a part of a `TRY` block. Such a one waits for the
    /// `CASE` its block stands in, also past a `SELECT` after the block.
    case_ends: Vec<(LabelId, bool)>,
    /// Operations that belong to the next statement and run first in it ([`sema::Join::First`] of
    /// [`sema::StmtKind::Allocate`]), each with the span and line it was written at.
    joined: Vec<(Span, u32, Op)>,
    /// Allocations that belong inside the next statement, just before one of its parts ([`sema::Join::Before`]),
    /// which the next op of items takes ([`Allocation`]).
    inside: Vec<(usize, Allocation)>,
    /// The [`sema::Stmt::include_line`] of the statement being lowered.
    include_line: Option<u32>,
    /// The [`sema::Stmt::checked`] of the statement being lowered: a block's, for what the lowering makes of it.
    checked: bool,
}

impl<'a> Lowerer<'a> {
    fn new(
        p: &'a sema::Program,
        ids: &'a LabelIds,
        owner: Option<sema::ProcId>,
        vars: &'a mut Vec<Var>,
        counts: &'a mut Counts,
    ) -> Self {
        // The body's own labels keep their order, so a label's IR id is its index among its own body's labels
        // ([`LabelIds`]); their positions are set where their statements stand.
        let labels: Vec<Label> = p
            .labels
            .iter()
            .filter(|l| l.proc == owner)
            .map(|l| Label {
                name: Some(l.name.clone()),
                line: l.line,
                include_line: l.include_line,
                file: Some(l.file),
                line_number: l.line_number.clone(),
                at: 0,
                checked: true,
                catch: None,
            })
            .collect();
        Lowerer {
            p,
            ids,
            owner,
            vars,
            counts,
            label_parts: vec![0; labels.len()],
            parts: Vec::new(),
            finallys: Vec::new(),
            labels,
            stmts: Vec::new(),
            exits: Vec::new(),
            selects: Vec::new(),
            case_ends: Vec::new(),
            joined: Vec::new(),
            inside: Vec::new(),
            include_line: None,
            checked: true,
        }
    }

    /// The label of an `EXIT CASE` in a `CASE`: **the end of the next `CASE` body that closes in the body's
    /// text**, before what ends that `CASE` (the jump out of a plain `SELECT`, the mark of a match of `SELECT
    /// EVERYCASE`). That is the `CASE` the statement stands in, unless a `SELECT` with a `CASE` follows it inside
    /// that `CASE`: then it is the first `CASE` of that inner `SELECT`, and the program goes on after the inner
    /// `END SELECT`. The old compiler names the label by a count of the `CASE`s closed so far (`qb64pe.bas`
    /// 7511, `sc_ec_<n + 1>_end`); kept as it is and listed for review (`SOMEDAY.md`). In a part of a `TRY` block,
    /// which the old compiler does not have, it is always the `CASE` the statement stands in.
    fn case_end(&mut self, line: u32) -> LabelId {
        let in_try = !self.parts.is_empty();
        if let Some(&(l, _)) = self.case_ends.iter().rev().find(|e| e.1 == in_try) {
            return l;
        }
        let l = self.label_beside(line, self.selects.last().map(|s| s.0));
        self.case_ends.push((l, in_try));
        l
    }

    fn body(mut self, stmts: &[sema::Stmt]) -> Body {
        self.count_label_parts(stmts, 0);
        self.stmts_of(stmts);
        self.flush_joined();
        Body {
            labels: self.labels,
            stmts: self.stmts,
        }
    }

    fn stmts_of(&mut self, stmts: &[sema::Stmt]) {
        // Where an error goes on that leaves out the statements after its own ([`sema::Stmt::skip`]).
        let mut ends: Vec<(usize, LabelId)> = Vec::new();
        for (i, s) in stmts.iter().enumerate() {
            self.place_ends(&ends, i);
            // Every statement lowered from `s` stands where `s` stands: a block does not cross a file.
            let outer = std::mem::replace(&mut self.include_line, s.include_line);
            let outer_checked = std::mem::replace(&mut self.checked, s.checked);
            self.stmt(s);
            if s.skip > 0 {
                let end = self.label(s.line);
                self.stmts.last_mut().expect("the statement just lowered").next = Some(end);
                ends.push((i + 1 + s.skip, end));
            }
            self.include_line = outer;
            self.checked = outer_checked;
        }
        self.place_ends(&ends, stmts.len());
    }

    /// Places the labels of `ends` that stand before statement `at` of the list being lowered.
    fn place_ends(&mut self, ends: &[(usize, LabelId)], at: usize) {
        for &(_, l) in ends.iter().filter(|&&(k, _)| k == at) {
            self.place(l);
        }
    }

    /// A new label of this body, placed later by [`Lowerer::place`].
    fn label(&mut self, line: u32) -> LabelId {
        self.labels.push(Label {
            name: None,
            line,
            include_line: self.include_line,
            file: None,
            line_number: None,
            at: usize::MAX,
            checked: self.checked,
            catch: None,
        });
        self.label_parts.push(self.parts.len());
        LabelId(to_u32(self.labels.len() - 1))
    }

    /// [`Self::label`] for one that is placed in the block that made `other`, not where it is first needed.
    fn label_beside(&mut self, line: u32, other: Option<LabelId>) -> LabelId {
        let l = self.label(line);
        if let Some(other) = other {
            self.label_parts[l.0 as usize] = self.label_parts[other.0 as usize];
        }
        l
    }

    /// Closes the innermost loop's entry in `exits`, placing its continue label (if a `_CONTINUE` made one) before
    /// the loop's bottom statement: before the step of `NEXT`, the test or jump back of `LOOP` and the jump back of
    /// `WEND`, the old compiler's `fornext_continue_`, `dl_continue_` and `ww_continue_` (`qb64pe.bas` 6246, 6315,
    /// 6398, 6405).
    fn place_continue(&mut self) {
        if let Some((_, _, Some(cont))) = self.exits.pop() {
            self.place(cont);
        }
    }

    /// Puts a label before the next statement.
    fn place(&mut self, l: LabelId) {
        self.flush_joined();
        self.labels[l.0 as usize].at = self.stmts.len();
        self.labels[l.0 as usize].catch = self.catch();
    }

    /// Where an error of the statement being lowered goes ([`Stmt::catch`]).
    fn catch(&self) -> Option<ErrorTo> {
        self.parts
            .iter()
            .rev()
            .find_map(|p| p.catch.map(ErrorTo::Catch).or(p.finally.map(ErrorTo::Finally)))
    }

    /// How deep in `CATCH` parts the body runs inside the first `n` of the parts around the statement, and who waits
    /// for an error there.
    fn state(&self, n: usize) -> (u32, Takes) {
        let parts = &self.parts[..n];
        let takes = if parts.iter().any(|p| p.catch.is_some()) {
            Takes::Catch
        } else if parts.iter().any(|p| p.finally.is_some()) {
            Takes::Finally
        } else {
            Takes::Around
        };
        (to_u32(parts.iter().filter(|p| p.is_catch).count()), takes)
    }

    /// The operation that says that the body runs inside the first `n` of the parts around the statement
    /// ([`Op::TryState`]).
    fn try_state(&self, n: usize) -> Op {
        let (level, takes) = self.state(n);
        Op::TryState { level, takes }
    }

    /// The operations of a jump: `jump`, and before it, where it leaves a part of a `TRY` block, the test for an
    /// error that a `TRY` block around it takes ([`Op::TryEnd`]) and the state of the place it goes to, which `n` parts
    /// stand around. Where it leaves a block with a `FINALLY` part, it goes to that part instead, which goes on with the
    /// jump. The end of the procedure puts the state back by itself.
    fn jump_out(&mut self, n: usize, jump: Op) -> Vec<Op> {
        let mut ops = Vec::new();
        if n < self.parts.len() {
            ops.extend(self.catch().map(|_| Op::TryEnd));
            let way = if let Op::Jump(l) = &jump {
                Some(Way::Label(*l))
            } else if matches!(jump, Op::Exit) {
                Some(Way::Exit)
            } else {
                // A `RUN` starts the program again, and no `RESUME` stands in a block with a `FINALLY` part.
                None
            };
            if self.parts[n..].iter().any(|p| p.finally.is_some())
                && let Some(way) = way
                && let Some(f) = self.finallys.last_mut()
            {
                let number = f.ways.iter().position(|w| *w == way).unwrap_or_else(|| {
                    f.ways.push(way);
                    f.ways.len() - 1
                });
                ops.push(self.leave(to_u32(number + 1)));
                return ops;
            }
            if !matches!(jump, Op::Exit) {
                ops.push(self.try_state(n));
            }
        }
        ops.push(jump);
        ops
    }

    /// The way out `way` through the innermost `FINALLY` part.
    fn leave(&self, way: u32) -> Op {
        let f = self.finallys.last().expect("a block with a `FINALLY` part is open");
        Op::Leave {
            slot: to_u32(self.finallys.len() - 1),
            way,
            to: f.label,
        }
    }

    /// `TRY` … `CATCH` … `END TRY` (design D3 to D5 of `try-catch`), in a place that `n` `CATCH` parts stand around:
    ///
    /// ```text
    ///         TryStart                             `catch` as around the block
    ///         TryState(n, protected)               every statement of the part has `catch` Lcatch
    ///         the TRY part
    ///         TryEnd; TryState(n, as around); Jump(Lend)
    /// Lcatch: Catch(n + 1, as around)
    ///         the CATCH part                       `catch` as around the block
    ///         TryState(n, as around)
    /// Lend:
    /// ```
    ///
    /// With a `FINALLY` part (design D2 to D5 of `try-finally`) both parts end with a way out, and so does each jump that
    /// leaves them ([`Self::jump_out`]). A block without a `CATCH` has no `Lcatch`, and every statement of its `TRY` part
    /// has `catch` Lfinally:
    ///
    /// ```text
    ///         the TRY part and the CATCH part, whose statements have `catch` Lcatch and Lfinally; a way out is
    ///         TryEnd; Leave(slot, way, Lfinally), with 0 for the end of a part
    /// Lfinally: Finally(slot, n, as around)
    ///         the FINALLY part                     `catch` as around the block
    ///         FinallyEnd(slot, [L1, …]); Jump(Lend)
    /// L1:     the jump of way 1, from around the block; a label there that needs no more is the way itself
    /// Lend:
    /// ```
    fn try_block(
        &mut self,
        s: &sema::Stmt,
        body: &[sema::Stmt],
        catch: Option<&sema::TryPart>,
        finally: Option<&sema::TryPart>,
        end_line: u32,
    ) {
        let around = self.parts.len();
        let lend = self.label(end_line);
        let lcatch = catch.map(|c| self.label(c.line));
        let lfinally = finally.map(|f| self.label(f.line));
        // An `EXIT CASE` met before the block goes on after it, not at a `CASE` inside it ([`Self::case_end`]).
        let case_ends = std::mem::take(&mut self.case_ends);
        self.emit_own(s.span, s.line, vec![Op::TryStart]);
        if let Some(label) = lfinally {
            self.finallys.push(Finally {
                label,
                ways: Vec::new(),
            });
        }
        self.parts.push(Part {
            catch: lcatch,
            finally: lfinally,
            is_catch: false,
        });
        let start = self.try_state(around + 1);
        self.emit_own(s.span, s.line, vec![start]);
        self.stmts_of(body);
        let next_line = catch.or(finally).map_or(end_line, |p| p.line);
        let end = if finally.is_some() {
            vec![Op::TryEnd, self.leave(0)]
        } else {
            self.jump_out(around, Op::Jump(lend))
        };
        self.emit_own(s.span, next_line, end);
        self.parts.pop();
        if let (Some(catch), Some(lcatch)) = (catch, lcatch) {
            self.parts.push(Part {
                catch: None,
                finally: lfinally,
                is_catch: true,
            });
            let (level, takes) = self.state(around + 1);
            self.place(lcatch);
            self.emit_own(s.span, catch.line, vec![Op::Catch { level, takes }]);
            self.stmts_of(&catch.stmts);
            let (line, end) = match finally {
                Some(f) => (f.line, vec![Op::TryEnd, self.leave(0)]),
                None => (end_line, vec![self.try_state(around)]),
            };
            self.emit_own(s.span, line, end);
            self.parts.pop();
        }
        if let (Some(finally), Some(at)) = (finally, lfinally) {
            self.finally_part(s, finally, at, lend, end_line);
        }
        self.place(lend);
        // Those met in the block wait for the same `CASE`.
        self.case_ends.extend(case_ends);
    }

    /// The `FINALLY` part of the block `s` ([`Self::try_block`]), which starts at `at`, and where the program goes after
    /// it. No jump leaves the part, so its ways are all known.
    fn finally_part(&mut self, s: &sema::Stmt, part: &sema::TryPart, at: LabelId, lend: LabelId, end_line: u32) {
        let around = self.parts.len();
        let slot = to_u32(self.finallys.len() - 1);
        let (level, takes) = self.state(around);
        self.place(at);
        self.emit_own(s.span, part.line, vec![Op::Finally { slot, level, takes }]);
        self.parts.push(Part {
            catch: None,
            finally: None,
            is_catch: false,
        });
        self.stmts_of(&part.stmts);
        self.parts.pop();
        let ways = self.finallys.pop().expect("the block's own").ways;
        let mut onward: Vec<(LabelId, usize, Op)> = Vec::new();
        let ways = ways
            .into_iter()
            .map(|way| {
                let (to, jump) = match way {
                    Way::Label(l) if self.label_parts[l.0 as usize] == around => return l,
                    Way::Label(l) => (self.label_parts[l.0 as usize], Op::Jump(l)),
                    Way::Exit => (0, Op::Exit),
                };
                let label = self.label(end_line);
                onward.push((label, to, jump));
                label
            })
            .collect();
        let mut end = vec![Op::FinallyEnd { slot, at, ways }];
        if !onward.is_empty() {
            end.push(Op::Jump(lend));
        }
        self.emit_own(s.span, end_line, end);
        for (label, to, jump) in onward {
            self.place(label);
            let ops = self.jump_out(to, jump);
            self.emit_own(s.span, end_line, ops);
        }
    }

    /// Enters in `label_parts` how many parts of `TRY` blocks stand around each label of `stmts`, which `n` stand
    /// around: a jump may name a label further down.
    fn count_label_parts(&mut self, stmts: &[sema::Stmt], n: usize) {
        for s in stmts {
            if let sema::StmtKind::Label(l) = &s.kind {
                let l = self.ids.get(*l);
                self.label_parts[l.0 as usize] = n;
            } else if let sema::StmtKind::If { branches, else_, .. } = &s.kind {
                for b in branches {
                    self.count_label_parts(&b.body, n);
                }
                self.count_label_parts(else_.as_deref().unwrap_or_default(), n);
            } else if let sema::StmtKind::For { body, .. }
            | sema::StmtKind::Do { body, .. }
            | sema::StmtKind::While { body, .. } = &s.kind
            {
                self.count_label_parts(body, n);
            } else if let sema::StmtKind::Select { cases, else_, .. } = &s.kind {
                for c in cases {
                    self.count_label_parts(&c.body, n);
                }
                self.count_label_parts(else_.as_deref().unwrap_or_default(), n);
            } else if let sema::StmtKind::Try {
                body, catch, finally, ..
            } = &s.kind
            {
                self.count_label_parts(body, n + 1);
                for part in [catch, finally].into_iter().flatten() {
                    self.count_label_parts(&part.stmts, n + 1);
                }
            }
        }
    }

    /// The joined operations that no statement followed, as statements of their own (`sema` makes none: the
    /// statement that names an array first comes right after its allocation).
    fn flush_joined(&mut self) {
        for (span, line, op) in std::mem::take(&mut self.joined) {
            self.emit(span, line, vec![op]);
        }
    }

    /// A statement of `ops`, after the operations joined to it ([`Lowerer::joined`]).
    fn emit(&mut self, span: Span, line: u32, ops: Vec<Op>) {
        self.emit_as(span, line, ops, false);
    }

    /// [`Self::emit`] of a statement of the lowering's own, which stands for no source statement ([`Stmt::own`]);
    /// one that operations were joined to is not.
    fn emit_own(&mut self, span: Span, line: u32, ops: Vec<Op>) {
        self.emit_as(span, line, ops, true);
    }

    fn emit_as(&mut self, span: Span, line: u32, ops: Vec<Op>, own: bool) {
        let mut joined: Vec<Op> = std::mem::take(&mut self.joined).into_iter().map(|j| j.2).collect();
        let own = own && joined.is_empty();
        joined.extend(ops);
        let ops = joined;
        let may_raise = ops.iter().any(Op::may_raise);
        self.stmts.push(Stmt {
            span,
            line,
            include_line: self.include_line,
            ops,
            may_raise,
            own,
            checked: self.checked,
            next: None,
            keeps: false,
            catch: self.catch(),
        });
    }

    /// [`Self::emit`] of a block header's test whose block ends at `end`: with the fix `resume-after-block`, `RESUME
    /// NEXT` after an error in its condition goes on there ([`Stmt::next`]; `studies\39` row 1).
    fn emit_header(&mut self, span: Span, line: u32, ops: Vec<Op>, end: LabelId) {
        self.emit(span, line, ops);
        if self.p.settings.fixes.is_on(Fix::ResumeAfterBlock)
            && let Some(s) = self.stmts.last_mut()
        {
            s.next = Some(end);
        }
    }

    fn stmt(&mut self, s: &sema::Stmt) {
        // `sema` makes an allocation inside a statement only before a statement of items, which takes it.
        debug_assert!(
            self.inside.is_empty()
                || matches!(
                    s.kind,
                    sema::StmtKind::Allocate { .. }
                        | sema::StmtKind::Print { .. }
                        | sema::StmtKind::PrintUsing { .. }
                        | sema::StmtKind::Write { .. }
                        | sema::StmtKind::Input { .. }
                        | sema::StmtKind::Read(_)
                ),
            "an allocation inside a statement before {:?}",
            s.kind
        );
        let op = match &s.kind {
            sema::StmtKind::Label(l) => {
                let l = self.ids.get(*l);
                self.labels[l.0 as usize].checked = s.checked;
                self.place(l);
                return;
            }
            sema::StmtKind::If {
                branches,
                else_,
                end_line,
            } => return self.if_block(s, branches, else_.as_deref(), *end_line),
            sema::StmtKind::While {
                cond,
                body,
                end_line,
                end_at,
            } => {
                let test = sema::LoopTest {
                    at: sema::TestAt::Top,
                    until: false,
                    cond: cond.clone(),
                    allocs: Vec::new(),
                };
                let end = (*end_line, end_at.unwrap_or(s.span));
                return self.loop_block(s, sema::LoopKind::While, Some(&test), body, end);
            }
            sema::StmtKind::Do {
                test,
                body,
                end_line,
                end_at,
            } => {
                let end = (*end_line, end_at.unwrap_or(s.span));
                return self.loop_block(s, sema::LoopKind::Do, test.as_ref(), body, end);
            }
            sema::StmtKind::For {
                var,
                temp,
                start,
                end,
                step,
                exact,
                body,
                end_line,
                end_at,
            } => {
                let parts = ForParts {
                    var: var.clone(),
                    temp: *temp,
                    start,
                    end,
                    step: step.as_ref(),
                    exact: *exact,
                };
                return self.for_loop(s, parts, body, (*end_line, end_at.unwrap_or(s.span)));
            }
            sema::StmtKind::OnJump { value, gosub, targets } => return self.on_jump(s, value, *gosub, targets),
            // A compound assignment with its indexes kept (design 4 of `compound-assign`): the stores of the hidden
            // variables and the assignment are one statement.
            sema::StmtKind::AssignPinned { pins, place, value } => {
                let ops = vec![
                    Op::AssignAll(pins.clone()),
                    Op::Assign {
                        place: place.clone(),
                        value: value.clone(),
                    },
                ];
                self.emit(s.span, s.line, ops);
                self.keep(s);
                return;
            }
            sema::StmtKind::Select {
                selector,
                copied,
                every,
                cases,
                else_,
                end_line,
            } => {
                let parts = SelectParts {
                    selector,
                    copied: *copied,
                    every: *every,
                    cases,
                    else_: else_.as_deref(),
                    end_line: *end_line,
                };
                return self.select(s, parts);
            }
            sema::StmtKind::ExitLoop(kind) => {
                let (_, exit, _) = *self
                    .exits
                    .iter()
                    .rev()
                    .find(|(k, _, _)| k == kind)
                    .expect("the parser checked that a loop of this kind is open");
                Op::Jump(exit)
            }
            sema::StmtKind::Try {
                body,
                catch,
                finally,
                end_line,
            } => return self.try_block(s, body, catch.as_ref(), finally.as_ref(), *end_line),
            sema::StmtKind::Continue => {
                let open = self.exits.last().map(|e| (e.1, e.2));
                let (exit, cont) = open.expect("the parser checked that a loop is open");
                let cont = match cont {
                    Some(l) => l,
                    None => {
                        let l = self.label_beside(s.line, Some(exit));
                        self.exits.last_mut().unwrap().2 = Some(l);
                        l
                    }
                };
                Op::Jump(cont)
            }
            sema::StmtKind::ExitSelect { case } => {
                let &(end, in_else) = self
                    .selects
                    .last()
                    .expect("the parser checked that a `CASE` of a `SELECT` is open");
                if *case && !in_else {
                    Op::Jump(self.case_end(s.line))
                } else {
                    Op::Jump(end)
                }
            }
            sema::StmtKind::Goto(l) => Op::Jump(self.ids.get(*l)),
            sema::StmtKind::Gosub(l) => Op::Gosub(self.ids.get(*l)),
            sema::StmtKind::Return(l) => Op::Return(l.map(|l| self.ids.get(l))),
            sema::StmtKind::ConsoleOnly => Op::SelectConsole,
            sema::StmtKind::End(code) => Op::End(code.clone()),
            sema::StmtKind::System(code) => Op::System(code.clone()),
            sema::StmtKind::Stop => Op::Stop,
            sema::StmtKind::Exit => Op::Exit,
            sema::StmtKind::OnError(h) => match *h {
                sema::ErrorHandler::Set(l) => Op::SetHandler(l.map(|l| self.ids.get(l))),
                sema::ErrorHandler::New(l) => Op::NewHandler(self.ids.get(l)),
                sema::ErrorHandler::Last => Op::LastHandler,
            },
            sema::StmtKind::OnEvent { event, handler } => Op::OnEvent {
                event: event.clone(),
                handler: match handler {
                    sema::Handler::Label(l) => EventHandler::Label(self.ids.get(*l)),
                    sema::Handler::Sub { proc, arg } => EventHandler::Sub {
                        proc: *proc,
                        arg: arg.clone(),
                    },
                },
            },
            sema::StmtKind::Key(form) => Op::Key(form.clone()),
            sema::StmtKind::Resume(r) => Op::Resume(match r {
                sema::Resume::Retry => Resume::Retry,
                sema::Resume::Next => Resume::Next,
                sema::Resume::To(l) => Resume::To(self.ids.get(*l)),
            }),
            sema::StmtKind::Error(code, None) => Op::Raise(code.clone()),
            sema::StmtKind::Error(code, Some(message)) => Op::RaiseText(code.clone(), message.clone()),
            sema::StmtKind::Run(t) => Op::Run(match t {
                sema::RunTarget::Restart => RunTarget::Restart,
                sema::RunTarget::Label(l) => RunTarget::Label(self.ids.get(*l)),
                sema::RunTarget::File(f) => RunTarget::File(f.clone()),
            }),
            sema::StmtKind::PaletteUsing { array, index, bits } => Op::PaletteUsing {
                array: *array,
                index: index.clone(),
                bits: *bits,
            },
            sema::StmtKind::Log { level, msg } => Op::Log {
                level: *level,
                msg: msg.clone(),
            },
            sema::StmtKind::Assign { place, value } => Op::Assign {
                place: place.clone(),
                value: value.clone(),
            },
            sema::StmtKind::CopyWhole { from, to } => Op::CopyWhole {
                from: from.clone(),
                to: to.clone(),
            },
            sema::StmtKind::Allocate {
                array,
                bounds,
                mode,
                join,
            } => {
                if let sema::Join::Before(n) = join {
                    let a = Allocation {
                        array: array.clone(),
                        bounds: bounds.clone(),
                        mode: *mode,
                    };
                    self.inside.push((*n, a));
                    return;
                }
                let op = Op::Allocate {
                    array: array.clone(),
                    bounds: bounds.clone(),
                    mode: *mode,
                };
                if *join == sema::Join::First {
                    self.joined.push((s.span, s.line, op));
                    return;
                }
                op
            }
            sema::StmtKind::Clear { array, join } | sema::StmtKind::Release { array, join } => {
                let array = array.clone();
                let op = if let sema::StmtKind::Clear { .. } = &s.kind {
                    Op::Clear { array }
                } else {
                    Op::Release { array }
                };
                if *join == sema::Join::First {
                    self.joined.push((s.span, s.line, op));
                    return;
                }
                op
            }
            sema::StmtKind::Reset(var) => Op::Reset { var: *var },
            sema::StmtKind::EraseParam { array } => Op::EraseParam { array: *array },
            sema::StmtKind::CopyArray { from, to } => Op::CopyArray {
                from: from.clone(),
                to: to.clone(),
            },
            sema::StmtKind::ArrayCopy {
                from,
                to,
                ranges,
                starts,
            } => Op::ArrayCopy {
                from: from.clone(),
                to: to.clone(),
                ranges: ranges.clone(),
                starts: starts.clone(),
            },
            sema::StmtKind::Print { to, items, newline } => Op::Print {
                to: to.clone(),
                items: print_items(items),
                newline: *newline,
                allocs: std::mem::take(&mut self.inside),
            },
            sema::StmtKind::PrintUsing {
                to,
                before,
                format,
                values,
                newline,
            } => Op::PrintUsing {
                to: to.clone(),
                before: print_items(before),
                format: format.clone(),
                values: values.clone(),
                newline: *newline,
                allocs: std::mem::take(&mut self.inside),
            },
            sema::StmtKind::MemGet { block, offset, target } => Op::MemGet {
                block: block.clone(),
                offset: offset.clone(),
                target: target.clone(),
            },
            sema::StmtKind::MemPut { block, offset, value } => Op::MemPut {
                block: block.clone(),
                offset: offset.clone(),
                value: value.clone(),
            },
            sema::StmtKind::CollOp { place, op, args } => Op::CollOp {
                place: place.clone(),
                op: *op,
                args: args.clone(),
            },
            sema::StmtKind::ListArray { place, to_array, array } => Op::ListArray {
                place: place.clone(),
                to_array: *to_array,
                array: sema::ArrayRef::Var(*array),
            },
            sema::StmtKind::MemFill {
                block,
                offset,
                bytes,
                value,
            } => Op::MemFill {
                block: block.clone(),
                offset: offset.clone(),
                bytes: bytes.clone(),
                value: value.clone(),
            },
            sema::StmtKind::Field { file, parts } => Op::Field {
                file: file.clone(),
                parts: parts.clone(),
            },
            sema::StmtKind::Lset { right, target, value } => Op::Lset {
                right: *right,
                target: target.clone(),
                value: value.clone(),
            },
            sema::StmtKind::Write { to, items, newline } => Op::Write {
                to: to.clone(),
                items: print_items(items),
                newline: *newline,
                allocs: std::mem::take(&mut self.inside),
            },
            sema::StmtKind::Input { from, line, targets } => Op::Input {
                from: from.clone(),
                line: *line,
                targets: targets.clone(),
                allocs: std::mem::take(&mut self.inside),
            },
            sema::StmtKind::Read(targets) => Op::Read {
                targets: targets.clone(),
                allocs: std::mem::take(&mut self.inside),
            },
            sema::StmtKind::Restore(None) => Op::Restore { at: 0, label: None },
            sema::StmtKind::Restore(Some(l)) => {
                let l = self.p.label(*l);
                Op::Restore {
                    at: l.data_at,
                    label: Some(l.name.clone()),
                }
            }
            sema::StmtKind::Call { proc, args } => Op::Call {
                proc: ProcId(proc.0),
                args: args.clone(),
            },
            sema::StmtKind::CallAbsolute { args, offset } => Op::CallAbsolute {
                args: args.clone(),
                offset: offset.clone(),
            },
            sema::StmtKind::Builtin { id, args } => Op::Builtin {
                id: *id,
                args: args.clone(),
            },
        };
        // A jump out of a `TRY` block says so. The `RETURN` of a `GOSUB` stands in none (`sema` refuses it there).
        let to = if let Op::Jump(l) | Op::Resume(Resume::To(l)) = &op {
            self.label_parts[l.0 as usize]
        } else if let Op::Exit | Op::Run(RunTarget::Restart | RunTarget::Label(_)) = &op {
            0
        } else {
            self.parts.len()
        };
        let ops = self.jump_out(to, op);
        self.emit(s.span, s.line, ops);
        self.keep(s);
    }

    /// Marks the statement just made as one that is abandoned after an error where `s` says so
    /// ([`Stmt::keeps`]).
    fn keep(&mut self, s: &sema::Stmt) {
        if let Some(made) = self.stmts.last_mut() {
            made.keeps = s.keeps;
        }
    }

    /// `IF`, `ELSEIF`, `ELSE`: each branch tests its condition and jumps to the next branch when it is false; a
    /// branch that ran jumps to the end. The `IF` condition skips on a pending error (the body runs, measured); an
    /// `ELSEIF` condition uses the placeholder value (measured, design D8). The jumps to the end carry the
    /// `END IF` line.
    fn if_block(&mut self, s: &sema::Stmt, branches: &[sema::Branch], else_: Option<&[sema::Stmt]>, end_line: u32) {
        let end = self.label(end_line);
        for (k, b) in branches.iter().enumerate() {
            let last = k + 1 == branches.len();
            let next = if last && else_.is_none() {
                end
            } else {
                self.label(end_line)
            };
            let on_error = if k == 0 { OnError::Skip } else { OnError::UseValue };
            let branch = Op::Branch {
                cond: b.cond.clone(),
                when: When::Zero,
                to: next,
                on_error,
            };
            let mut ops = allocations(&b.allocs);
            ops.push(branch);
            self.emit_header(b.cond.span, b.line, ops, end);
            self.stmts_of(&b.body);
            if next != end {
                self.emit_own(s.span, end_line, vec![Op::Jump(end)]);
                self.place(next);
            }
        }
        if let Some(body) = else_ {
            self.stmts_of(body);
        }
        self.place(end);
    }

    /// `WHILE` and `DO`: a test at the top leaves the loop, a test at the bottom repeats it; without a test at the
    /// bottom the loop jumps back to its top. The bottom statement carries the `WEND` or `LOOP` line and keyword
    /// (`end`), so that a coverage build counts it apart from the top on a one-line loop.
    fn loop_block(
        &mut self,
        s: &sema::Stmt,
        kind: sema::LoopKind,
        test: Option<&sema::LoopTest>,
        body: &[sema::Stmt],
        (end_line, end_at): (u32, Span),
    ) {
        let top = self.label(s.line);
        let exit = self.label(end_line);
        // `WHILE c` and `DO WHILE c` leave when `c` is zero, `DO UNTIL c` when it is not.
        let leave = |t: &sema::LoopTest| if t.until { When::NonZero } else { When::Zero };
        let top_test = test.filter(|t| t.at == sema::TestAt::Top).map(|t| Op::Branch {
            cond: t.cond.clone(),
            when: leave(t),
            to: exit,
            on_error: OnError::Skip,
        });
        // An allocation of the loop's line runs once, in the statement of its first test (measured,
        // `verification\v24_x262` case 7, `v55_a_implicit_headers` cases 11, 12, 14, 15: an error of it enters the
        // body): that test is written apart, before the top the loop goes back to (design D2 of
        // `m4-names-implicit-arrays`).
        if let Some(first) = top_test.clone().filter(|_| !self.joined.is_empty()) {
            let body = self.label(s.line);
            self.emit_header(s.span, s.line, vec![first], exit);
            self.emit_own(s.span, s.line, vec![Op::Jump(body)]);
            self.place(top);
            self.emit_header(s.span, s.line, vec![top_test.expect("a test at the top")], exit);
            self.place(body);
        } else {
            self.place(top);
            if let Some(branch) = top_test {
                self.emit_header(s.span, s.line, vec![branch], exit);
            }
        }
        self.exits.push((kind, exit, None));
        self.stmts_of(body);
        self.place_continue();
        let back = match test.filter(|t| t.at == sema::TestAt::Bottom) {
            // `LOOP WHILE c` goes back when `c` is not zero, `LOOP UNTIL c` when it is.
            Some(t) => {
                let mut ops = allocations(&t.allocs);
                ops.push(Op::Branch {
                    cond: t.cond.clone(),
                    when: if t.until { When::Zero } else { When::NonZero },
                    to: top,
                    on_error: OnError::Skip,
                });
                ops
            }
            None => vec![Op::Jump(top)],
        };
        self.emit(end_at, end_line, back);
        self.place(exit);
    }

    /// `FOR v = a TO b STEP s` … `NEXT`, as the old compiler emits it (`studies\02` §6.5), with four temporaries:
    /// the count `t`, the limit `f`, the step `st` and the step's sign `neg`, taken once at the header.
    ///
    /// ```text
    ///         AssignAll(t = a, f = b, st = s, neg = st < 0); Jump(Lentry)      FOR line, one statement
    /// Lbody:  body
    ///         t = st + v                                                      NEXT line
    /// Lentry: v = t; Branch((neg AND t < f) OR (NOT neg AND t > f), NonZero → Lexit); Jump(Lbody)
    /// Lexit:
    /// ```
    ///
    /// The header is one statement, so `RESUME` re-runs all of it (measured). With an error pending its jump is
    /// not taken: the body runs with `v` unassigned, after the limits were stored from the placeholder values.
    /// The step statement carries the `NEXT` line and keyword (`end`).
    ///
    /// One that a program of the edition `next` writes ends, as [`Self::exact_for_loop`] does, when the sum is infinite in
    /// the type of `v`, and a first value that is raises error 6.
    fn for_loop(&mut self, s: &sema::Stmt, f: ForParts, body: &[sema::Stmt], (end_line, end_at): (u32, Span)) {
        if f.exact && f.temp.is_int() {
            return self.exact_for_loop(s, f, body, (end_line, end_at));
        }
        let lbody = self.label(s.line);
        let entry = self.label(end_line);
        let exit = self.label(end_line);
        self.counts.fors += 1;
        let n = self.counts.fors;
        let t = self.temp(format!("for{n}.value"), f.temp);
        let lim = self.temp(format!("for{n}.limit"), f.temp);
        let st = self.temp(format!("for{n}.step"), f.temp);
        let neg = self.temp(format!("for{n}.negative"), Ty::I32);
        let var_ty = self.p.place_ty(&f.var);

        // The made values carry the `FOR` statement's span.
        let m = Make(s.span);
        let step = match f.step {
            Some(e) => e.clone(),
            None => m.number(1, f.temp),
        };
        let header = vec![
            Op::AssignAll(vec![
                (t, f.start.clone()),
                (lim, f.end.clone()),
                (st, step),
                (
                    neg,
                    m.binary(BinOp::Lt, Ty::I32, m.var(st, f.temp), m.number(0, f.temp)),
                ),
            ]),
            Op::Jump(entry),
        ];
        let maybe_zero = f.exact && f.step.is_some_and(|e| !is_not_zero(e));
        self.for_header(s, header, maybe_zero.then(|| m.var(st, f.temp)), exit);

        self.place(lbody);
        self.exits.push((sema::LoopKind::For, exit, None));
        self.stmts_of(body);
        self.place_continue();

        // The step is added to the variable's current value (measured: `k = k + 1` in the body counts on from it).
        let current = m.convert(m.expr(var_ty, ExprKind::Load(f.var.clone())), f.temp);
        let next = if f.exact {
            let fits = self.temp(format!("for{n}.fits"), Ty::I32);
            let count = Op::NextCount {
                value: current,
                step: m.var(st, f.temp),
                next: t,
                counter: var_ty,
                fits,
            };
            let leave = Op::Branch {
                cond: m.var(fits, Ty::I32),
                when: When::Zero,
                to: exit,
                on_error: if s.checked { OnError::Skip } else { OnError::UseValue },
            };
            vec![count, leave]
        } else {
            vec![Op::Assign {
                place: Place::Var(t),
                value: m.binary(BinOp::Add, f.temp, m.var(st, f.temp), current),
            }]
        };
        let count = m.var(t, f.temp);
        let store = Op::Assign {
            place: f.var.clone(),
            value: if f.exact && var_ty != f.temp {
                m.expr(
                    var_ty,
                    ExprKind::Convert {
                        how: sema::ConvKind::Finite,
                        from: Box::new(count),
                    },
                )
            } else {
                m.convert(count, var_ty)
            },
        };
        let neg_v = || m.var(neg, Ty::I32);
        let below = m.binary(BinOp::Lt, Ty::I32, m.var(t, f.temp), m.var(lim, f.temp));
        let above = m.binary(BinOp::Gt, Ty::I32, m.var(t, f.temp), m.var(lim, f.temp));
        let not_neg = m.expr(
            Ty::I32,
            ExprKind::Unary {
                op: UnOp::Not,
                operand: Box::new(neg_v()),
            },
        );
        let past = m.binary(
            BinOp::Or,
            Ty::I32,
            m.binary(BinOp::And, Ty::I32, neg_v(), below),
            m.binary(BinOp::And, Ty::I32, not_neg, above),
        );
        // An element of a member array as the variable (design D4 of `m4-left-marked`): its index may raise where
        // the loop names it, so the step, the store and the test are one statement, as the old compiler writes them
        // with no event check between them, the test taking its value; a pending error is serviced at the `FOR`
        // line and `RESUME NEXT` goes on into the body (its C++ of `verification\v60_c3`: `fornext_error2:;
        // if(qbevent){evnt(10);…}` before the body). The step statement holds its own store and test, so only the
        // entry from the header reaches the second store.
        if f.var.has_element() {
            let test = || Op::Branch {
                cond: past.clone(),
                when: When::NonZero,
                to: exit,
                on_error: OnError::UseValue,
            };
            let mut step = next;
            step.extend([store.clone(), test()]);
            self.emit(end_at, s.line, step);
            self.emit(s.span, s.line, vec![Op::Jump(lbody)]);
            self.place(entry);
            self.emit(s.span, s.line, vec![store, test()]);
            if f.exact {
                self.keep(s);
            }
            self.emit(s.span, s.line, vec![Op::Jump(lbody)]);
            self.place(exit);
            return;
        }
        self.emit(end_at, end_line, next);

        self.place(entry);
        // The old compiler's test is `if (value>final) break;`, which an error left pending does not stop. Below
        // `$CHECKING:OFF` one may be pending from any earlier statement, so there the test takes its value (else the
        // loop would never end, `verification\v50_c_checking`). With checking on at the header the step statement
        // above takes the header's flag, and its event check services any error the body left (one raised below
        // OFF too), so the two are the same, and `Skip` keeps a checked program's C++ as it was (design D4 of
        // `m4-handlers-logging-checking`).
        let test = Op::Branch {
            cond: past,
            when: When::NonZero,
            to: exit,
            on_error: if s.checked { OnError::Skip } else { OnError::UseValue },
        };
        // Only the first value of an exact loop can raise an error here, so it is the `FOR` line's.
        let line = if f.exact { s.line } else { end_line };
        self.emit(s.span, line, vec![store, test, Op::Jump(lbody)]);
        if f.exact {
            self.keep(s);
        }
        self.place(exit);
    }

    /// The header of a `FOR`, whose last operation is the jump to the loop's entry. With `step`, a step that may be 0
    /// (the edition `next`): the jump is taken when it is not, else error 5 is raised, and the body does not run (spec
    /// `language/control-flow`, "A FOR step of zero in the edition next").
    fn for_header(&mut self, s: &sema::Stmt, mut header: Vec<Op>, step: Option<Expr>, exit: LabelId) {
        let Some(cond) = step else {
            return self.emit(s.span, s.line, header);
        };
        let Some(Op::Jump(to)) = header.pop() else {
            unreachable!("a `FOR` header ends with its jump");
        };
        header.push(Op::Branch {
            cond,
            when: When::NonZero,
            to,
            on_error: OnError::Skip,
        });
        header.push(Op::Raise(Make(s.span).number(5, Ty::I32)));
        self.emit(s.span, s.line, header);
        self.emit_own(s.span, s.line, vec![Op::Jump(exit)]);
    }

    /// [`Self::for_loop`] of a whole-number counter that a program of the edition `next` writes (OpenSpec change
    /// `next-numbers`, design D7). The count `t` has the counter's type, the limit `f` its own, a fraction too, and the two
    /// are compared by value. A step written as a number needs no temporary.
    ///
    /// ```text
    ///         AssignAll(t = a, f = b, st = s); Jump(Lentry)               FOR line, one statement
    /// Lbody:  body
    ///         NextCount(t = v + st, fits); Branch(fits, Zero → Lexit)     NEXT line
    /// Lentry: v = t; Branch(t past f, NonZero → Lexit); Jump(Lbody)
    /// Lexit:
    /// ```
    fn exact_for_loop(&mut self, s: &sema::Stmt, f: ForParts, body: &[sema::Stmt], (end_line, end_at): (u32, Span)) {
        let lbody = self.label(s.line);
        let entry = self.label(end_line);
        let exit = self.label(end_line);
        self.counts.fors += 1;
        let n = self.counts.fors;
        let t = self.temp(format!("for{n}.value"), f.temp);
        let lim = self.temp(format!("for{n}.limit"), f.end.ty);
        let fits = self.temp(format!("for{n}.fits"), Ty::I32);
        let m = Make(s.span);
        let mut stores = vec![(t, f.start.clone()), (lim, f.end.clone())];
        let step = match f.step {
            None => m.number(1, Ty::I64),
            Some(e) if is_not_zero(e) => e.clone(),
            Some(e) => {
                let st = self.temp(format!("for{n}.step"), Ty::I64);
                stores.push((st, e.clone()));
                m.var(st, Ty::I64)
            }
        };
        let known = is_not_zero(&step);
        let header = vec![Op::AssignAll(stores), Op::Jump(entry)];
        self.for_header(s, header, (!known).then(|| step.clone()), exit);

        self.place(lbody);
        self.exits.push((sema::LoopKind::For, exit, None));
        self.stmts_of(body);
        self.place_continue();
        let count = Op::NextCount {
            value: m.expr(f.temp, ExprKind::Load(f.var.clone())),
            step: step.clone(),
            next: t,
            counter: f.temp,
            fits,
        };
        let on_error = if s.checked { OnError::Skip } else { OnError::UseValue };
        let leave = |cond: Expr, when: When| Op::Branch {
            cond,
            when,
            to: exit,
            on_error,
        };
        self.emit(end_at, end_line, vec![count, leave(m.var(fits, Ty::I32), When::Zero)]);

        self.place(entry);
        let past = |op: BinOp| m.by_value(op, m.var(t, f.temp), m.var(lim, f.end.ty));
        let zero = || m.number(0, Ty::I64);
        let past = if let (true, ExprKind::Int(by)) = (known, &step.kind) {
            past(if *by > 0 { BinOp::Gt } else { BinOp::Lt })
        } else {
            let down = m.binary(BinOp::Lt, Ty::I32, step.clone(), zero());
            let up = m.binary(BinOp::Gt, Ty::I32, step, zero());
            m.binary(
                BinOp::Or,
                Ty::I32,
                m.binary(BinOp::And, Ty::I32, down, past(BinOp::Lt)),
                m.binary(BinOp::And, Ty::I32, up, past(BinOp::Gt)),
            )
        };
        let store = Op::Assign {
            place: f.var.clone(),
            value: m.var(t, f.temp),
        };
        self.emit(
            s.span,
            end_line,
            vec![store, leave(past, When::NonZero), Op::Jump(lbody)],
        );
        self.place(exit);
    }

    /// `SELECT CASE` / `SELECT EVERYCASE` (design D7 of `m2-core-builtins`, as the old compiler emits it,
    /// `qb64pe.bas` 6790–7209):
    ///
    /// ```text
    ///         copy = selector; matched = 0                            SELECT line, one statement (each part if any)
    ///         Branch(items, Zero → Lnext1, Skip)                      CASE line
    ///         body; Jump(Lend)   (EVERYCASE: matched = -1)
    /// Lnext1: Branch(items, Zero → Lnext2, Skip)                      next CASE line
    ///         …
    /// Lnextk: (EVERYCASE: Branch(matched, NonZero → Lend))  CASE ELSE body
    /// Lend:
    /// ```
    ///
    /// The items of a `CASE` are joined by `_ORELSE` and a range is `>=` `_ANDALSO` `<=`, as the old compiler's
    /// `||` and `&&` (a later item is not evaluated once one matched). A test that raises takes its `CASE`, as `IF`
    /// does (measured). The copy of a selector that is not a plain variable is one per `SELECT` statement: a global
    /// variable in the main module, a `STATIC` one in a procedure, so a recursive call overwrites it
    /// (`DIVERGENCES-QB45.md` Q-002); its name starts with a digit, so no BASIC name meets it. In the edition `next` it is
    /// a local variable, one per call (design D6 of `next-evaluation-order`). The `EVERYCASE` flag
    /// is a temporary of the body (per call in a procedure, measured from the C++).
    fn select(&mut self, s: &sema::Stmt, sel: SelectParts) {
        self.counts.selects += 1;
        let n = self.counts.selects;
        let m = Make(s.span);
        let end = self.label(sel.end_line);
        let mut head = Vec::new();
        let value = if sel.copied && !self.unchanged(&sel) {
            let storage = match self.owner {
                None => Storage::Global,
                Some(q) if self.p.settings.source_order => Storage::Local(ProcId(q.0)),
                Some(q) => Storage::Static(ProcId(q.0)),
            };
            let copy = self.hidden(format!("{n}SELECT"), sel.selector.ty, storage);
            head.push(Op::Assign {
                place: Place::Var(copy),
                value: sel.selector.clone(),
            });
            m.var(copy, sel.selector.ty)
        } else {
            sel.selector.clone()
        };
        let matched = sel.every.then(|| {
            let f = self.temp(format!("select{n}.matched"), Ty::I32);
            head.push(Op::Assign {
                place: Place::Var(f),
                value: m.number(0, Ty::I32),
            });
            f
        });
        if !head.is_empty() {
            self.emit(s.span, s.line, head);
        }
        let by_value = self.p.settings.source_order;
        for c in sel.cases {
            let next = self.label(sel.end_line);
            let mut tests = c.items.iter().map(|item| match item {
                sema::CaseItem::Is(op, v) => m.compare(by_value, *op, &value, v),
                sema::CaseItem::Range(low, high) => m.binary(
                    BinOp::AndAlso,
                    Ty::I32,
                    m.compare(by_value, BinOp::Ge, &value, low),
                    m.compare(by_value, BinOp::Le, &value, high),
                ),
            });
            let first = tests.next().expect("a `CASE` has an item");
            let cond = tests.fold(first, |acc, t| m.binary(BinOp::OrElse, Ty::I32, acc, t));
            let mut ops = allocations(&c.allocs);
            ops.push(Op::Branch {
                cond,
                when: When::Zero,
                to: next,
                on_error: OnError::Skip,
            });
            self.emit(s.span, c.line, ops);
            // An `EXIT CASE` in a part of a `TRY` block waits for its own `CASE`, not for this one of a `SELECT` further
            // down ([`Self::case_end`]).
            let (outer, open) = std::mem::take(&mut self.case_ends).into_iter().partition(|e| e.1);
            self.case_ends = open;
            self.selects.push((end, false));
            self.stmts_of(&c.body);
            self.selects.pop();
            // Where an `EXIT CASE` met since the last `CASE` closed continues.
            for (l, _) in std::mem::take(&mut self.case_ends) {
                self.place(l);
            }
            self.case_ends = outer;
            let leave = match matched {
                Some(f) => Op::Assign {
                    place: Place::Var(f),
                    value: m.number(-1, Ty::I32),
                },
                None => Op::Jump(end),
            };
            self.emit_own(s.span, sel.end_line, vec![leave]);
            self.place(next);
        }
        if let Some(body) = sel.else_ {
            if let Some(f) = matched {
                let skip = Op::Branch {
                    cond: m.var(f, Ty::I32),
                    when: When::NonZero,
                    to: end,
                    on_error: OnError::UseValue,
                };
                self.emit_own(s.span, sel.end_line, vec![skip]);
            }
            self.selects.push((end, true));
            self.stmts_of(body);
            self.selects.pop();
        }
        self.place(end);
    }

    /// Whether the selector is a variable that nothing can change between two tests, so that it needs no copy: a long
    /// string costs more to copy than to compare (measured; design D6 of `next-evaluation-order`).
    fn unchanged(&self, sel: &SelectParts) -> bool {
        let calls = |c: &sema::Case| {
            c.items.iter().any(|item| match item {
                sema::CaseItem::Is(_, v) => v.calls_procedure(),
                sema::CaseItem::Range(low, high) => low.calls_procedure() || high.calls_procedure(),
            })
        };
        matches!(sel.selector.kind, sema::ExprKind::Load(Place::Var(_)))
            && !sel.every
            && !self.p.events
            && !sel.cases.iter().any(calls)
    }

    /// `ON n GOTO …` / `ON n GOSUB …` (design D8 of `m2-core-builtins`, as the old compiler emits it, `qb64pe.bas`
    /// 27620–27709), all statements on the `ON` line:
    ///
    /// ```text
    ///         n = value; Branch(n = 1 → l1, UseValue); …; Branch(n = k → lk, UseValue)     GOTO: one statement
    ///         n = value                                                                     GOSUB: the store, then
    ///         Branch(n <> 1 → Lskip1, UseValue); Gosub(l1); Jump(Lend)                      per target
    /// Lskip1: …
    ///         Branch(n >= 0 → Lend, UseValue)
    ///         Raise 5
    /// Lend:
    /// ```
    ///
    /// The tests use the value even when computing it raised (measured: `ON ASC("") + 1 GOTO` goes to the first
    /// label); such an error is serviced at the first event check reached, the target label's or the store's
    /// statement's, as in the old compiler.
    fn on_jump(&mut self, s: &sema::Stmt, value: &Expr, gosub: bool, targets: &[sema::LabelId]) {
        self.counts.ons += 1;
        let n = self.counts.ons;
        let m = Make(s.span);
        let v = self.temp(format!("on{n}.value"), Ty::I32);
        let end = self.label(s.line);
        // A target outside a `TRY` block the statement stands in is reached through a jump of its own, which says so.
        let mut ways: Vec<(LabelId, LabelId)> = Vec::new();
        let targets: Vec<LabelId> = targets
            .iter()
            .map(|l| {
                let l = self.ids.get(*l);
                if gosub || self.label_parts[l.0 as usize] == self.parts.len() {
                    return l;
                }
                let way = self.label(s.line);
                ways.push((way, l));
                way
            })
            .collect();
        let test = |op: BinOp, k: i64| m.binary(op, Ty::I32, m.var(v, Ty::I32), m.number(k, Ty::I32));
        let store = Op::Assign {
            place: Place::Var(v),
            value: value.clone(),
        };
        if gosub {
            self.emit(s.span, s.line, vec![store]);
            for (k, &l) in (1..).zip(&targets) {
                let skip = self.label(s.line);
                let other = Op::Branch {
                    cond: test(BinOp::Ne, k),
                    when: When::NonZero,
                    to: skip,
                    on_error: OnError::UseValue,
                };
                self.emit(s.span, s.line, vec![other, Op::Gosub(l), Op::Jump(end)]);
                self.place(skip);
            }
        } else {
            let mut ops = vec![store];
            for (k, &l) in (1..).zip(&targets) {
                ops.push(Op::Branch {
                    cond: test(BinOp::Eq, k),
                    when: When::NonZero,
                    to: l,
                    on_error: OnError::UseValue,
                });
            }
            self.emit(s.span, s.line, ops);
        }
        let not_negative = Op::Branch {
            cond: test(BinOp::Ge, 0),
            when: When::NonZero,
            to: end,
            on_error: OnError::UseValue,
        };
        self.emit(s.span, s.line, vec![not_negative]);
        self.emit(s.span, s.line, vec![Op::Raise(m.number(5, Ty::I32))]);
        if !ways.is_empty() {
            self.emit_own(s.span, s.line, vec![Op::Jump(end)]);
        }
        for (way, l) in ways {
            self.place(way);
            let ops = self.jump_out(self.label_parts[l.0 as usize], Op::Jump(l));
            self.emit_own(s.span, s.line, ops);
        }
        self.place(end);
    }

    /// A new hidden variable of this body.
    fn temp(&mut self, name: String, ty: Ty) -> VarId {
        let storage = Storage::Temp(self.owner.map(|q| ProcId(q.0)));
        self.hidden(name, ty, storage)
    }

    /// A new variable the lowering makes, of any storage class.
    fn hidden(&mut self, name: String, ty: Ty, storage: Storage) -> VarId {
        self.vars.push(Var {
            name,
            ty,
            storage,
            shape: crate::Shape::Scalar,
            conventional: false,
            instance: 0,
            sizing: crate::Sizing::Old,
        });
        VarId(to_u32(self.vars.len() - 1))
    }
}

/// A `SELECT`, with its parts still typed-tree values and statements.
struct SelectParts<'e> {
    selector: &'e sema::Expr,
    copied: bool,
    every: bool,
    cases: &'e [sema::Case],
    else_: Option<&'e [sema::Stmt]>,
    end_line: u32,
}

/// The header of a `FOR`, with its values still typed-tree expressions.
struct ForParts<'e> {
    /// A variable, or a member of a `TYPE` variable through members only.
    var: Place,
    /// The type the loop counts in: start, end and step are already of this type.
    temp: Ty,
    start: &'e sema::Expr,
    end: &'e sema::Expr,
    step: Option<&'e sema::Expr>,
    /// [`sema::StmtKind::For`]'s.
    exact: bool,
}

/// Whether the step of a `FOR` is a number written in the program that is not 0.
fn is_not_zero(e: &Expr) -> bool {
    if let ExprKind::Int(v) = e.kind {
        v != 0
    } else if let ExprKind::Float(text) = &e.kind {
        text.parse::<f64>().is_ok_and(|v| v != 0.0)
    } else {
        false
    }
}

/// Makes the values of a lowered statement, all with its span (`qb` is the type: the emitter does not read it).
struct Make(Span);

impl Make {
    fn expr(&self, ty: Ty, kind: ExprKind) -> Expr {
        Expr {
            span: self.0,
            ty,
            qb: ty,
            kind,
        }
    }

    fn var(&self, id: VarId, ty: Ty) -> Expr {
        self.expr(ty, ExprKind::Load(Place::Var(id)))
    }

    /// A whole number of a numeric type.
    fn number(&self, n: i64, ty: Ty) -> Expr {
        let kind = if ty.is_float() {
            ExprKind::Float(n.to_string())
        } else {
            ExprKind::Int(n)
        };
        self.expr(ty, kind)
    }

    fn binary(&self, op: BinOp, ty: Ty, lhs: Expr, rhs: Expr) -> Expr {
        let kind = ExprKind::Binary {
            op,
            checked: false,
            lhs: Box::new(lhs),
            rhs: Box::new(rhs),
        };
        self.expr(ty, kind)
    }

    /// A comparison of a `SELECT`'s value with a `CASE` value, which is already of the comparison's type (the value
    /// is converted to it; narrower only in the edition `next`, as `=` does): -1 or 0, LONG. In the edition `next` two whole
    /// numbers of which one is signed and the other an `_UNSIGNED _INTEGER64` stay as they are, and compare by value.
    fn compare(&self, by_value: bool, op: BinOp, value: &Expr, item: &Expr) -> Expr {
        if item.ty == Ty::Str {
            let kind = ExprKind::StrCompare {
                op,
                lhs: Box::new(value.clone()),
                rhs: Box::new(item.clone()),
            };
            return self.expr(Ty::I32, kind);
        }
        let as_they_are = by_value
            && value.ty.is_int()
            && item.ty.is_int()
            && sema::conversion(value.ty, item.ty) != crate::Conv::Widen;
        let value = if as_they_are {
            value.clone()
        } else {
            self.convert(value.clone(), item.ty)
        };
        self.binary(op, Ty::I32, value, item.clone())
    }

    /// A comparison of a whole number with a number of any type, by their values: two whole numbers in a type that holds
    /// both, or as they are when none does ([`ExprKind::Binary`]); with a fraction in a type that holds every value of
    /// both, a `DOUBLE` or a `_FLOAT`.
    fn by_value(&self, op: BinOp, a: Expr, b: Expr) -> Expr {
        let wide = |t: Ty| t.is_unsigned() && t.int_bits() == Some(64);
        let to = if b.ty.is_float() {
            if a.ty.int_bits() == Some(64) || b.ty == Ty::F80 {
                Ty::F80
            } else {
                Ty::F64
            }
        } else if wide(a.ty) != wide(b.ty) {
            return self.binary(op, Ty::I32, a, b);
        } else if a.ty == b.ty {
            a.ty
        } else if wide(a.ty) {
            Ty::U64
        } else {
            Ty::I64
        };
        self.binary(op, Ty::I32, self.convert(a, to), self.convert(b, to))
    }

    /// Between a `FOR` variable's type and the type its loop counts in: wider (exact), or back (an integer keeps
    /// its low bits, measured: `FOR i% = 32760 TO 32767 STEP 4` ends with -32768; a float rounds to nearest).
    fn convert(&self, v: Expr, to: Ty) -> Expr {
        if v.ty == to {
            return v;
        }
        let how = sema::conversion(v.ty, to);
        self.expr(to, ExprKind::Convert { how, from: Box::new(v) })
    }
}

/// The allocations of a part of a block's line ([`sema::Branch::allocs`], [`sema::LoopTest::allocs`],
/// [`sema::Case::allocs`]), as operations that run first in the statement of that part's test.
fn allocations(stmts: &[sema::Stmt]) -> Vec<Op> {
    stmts
        .iter()
        .map(|s| {
            let sema::StmtKind::Allocate {
                array, bounds, mode, ..
            } = &s.kind
            else {
                unreachable!("an allocation of a block's line, not {:?}", s.kind);
            };
            Op::Allocate {
                array: array.clone(),
                bounds: bounds.clone(),
                mode: *mode,
            }
        })
        .collect()
}

fn print_items(items: &[sema::PrintItem]) -> Vec<PrintItem> {
    items
        .iter()
        .map(|i| match i {
            sema::PrintItem::Str(e) => PrintItem::Str(e.clone()),
            sema::PrintItem::Num(e) => PrintItem::Num(e.clone()),
            sema::PrintItem::Zone => PrintItem::Zone,
        })
        .collect()
}

fn storage(s: sema::Storage) -> Storage {
    let id = |p: sema::ProcId| ProcId(p.0);
    match s {
        sema::Storage::Main => Storage::Global,
        sema::Storage::Static(p) => Storage::Static(id(p)),
        sema::Storage::Local(p) => Storage::Local(id(p)),
        sema::Storage::Param(p) => Storage::Param(id(p)),
        sema::Storage::Result(p) => Storage::Result(id(p)),
    }
}

/// The IR id of each label (by its `sema` id): its index among the labels of its own body.
struct LabelIds(Vec<LabelId>);

impl LabelIds {
    fn new(p: &sema::Program) -> LabelIds {
        let mut counts: std::collections::HashMap<Option<sema::ProcId>, u32> = std::collections::HashMap::new();
        LabelIds(
            p.labels
                .iter()
                .map(|l| {
                    let n = counts.entry(l.proc).or_default();
                    *n += 1;
                    LabelId(*n - 1)
                })
                .collect(),
        )
    }

    fn get(&self, l: sema::LabelId) -> LabelId {
        self.0[l.0 as usize]
    }
}
