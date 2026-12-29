//! The test before a dot (spec `language/shared-records`, "A dot on a value that may be NOTHING needs a test";
//! OpenSpec change `ref-type`, design D9): a field of a value declared `OR NOTHING`, and such a value where a record
//! must be ([`ExprKind::Record`]), stand only where a test or an assignment shows that it is not `NOTHING`.
//!
//! The pass runs over a program without other errors, over each body from its first statement to its last, and keeps
//! the [`State`] there: the names known to refer to a record. A loop's body starts without the names that anything in
//! the loop assigns to, which a first walk of it finds. What the pass does not see (a SUB that empties a field, two
//! names of one record, an event's handler) the check at run time catches (design D8), so a call changes nothing
//! here but the places it is given by reference.

use crate::lints::{stmt_exprs, written};
use crate::{
    Arg, BinOp, Case, CaseItem, Expr, ExprKind, FieldId, LoopKind, LoopTest, MemberId, Place, Program, RunTarget, Stmt,
    StmtArg, StmtKind, TestAt, Ty, UnOp, VarId,
};
use qb64rust_base::{Diagnostics, SourceMap, Span};
use std::collections::HashSet;

/// One step of a dotted name.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Step {
    Member(MemberId),
    Field(FieldId),
}

/// What a test can be of: a variable, and the members and fields named after it (`c.army`).
#[derive(Clone, PartialEq, Eq, Hash)]
struct Path {
    var: VarId,
    steps: Vec<Step>,
}

impl Path {
    /// Whether the path is `start` or goes on from it.
    fn starts_with(&self, start: &Path) -> bool {
        self.var == start.var && self.steps.starts_with(&start.steps)
    }
}

/// The path of a place; `None` of one with an index, a key or a FUNCTION's result on the way.
fn path(place: &Place) -> Option<Path> {
    let (mut path, step) = match place {
        Place::Var(var) => {
            return Some(Path {
                var: *var,
                steps: Vec::new(),
            });
        }
        Place::Member { base, member } => (path(base)?, Step::Member(*member)),
        Place::Field { record, field } => (value_path(record)?, Step::Field(*field)),
        Place::Element { .. } | Place::Item { .. } => return None,
    };
    path.steps.push(step);
    Some(path)
}

/// The path a value is read from.
fn value_path(e: &Expr) -> Option<Path> {
    if let ExprKind::Load(place) = &e.kind {
        path(place)
    } else if let ExprKind::Record(from) = &e.kind {
        value_path(from)
    } else {
        None
    }
}

/// What is known at a point of a body.
#[derive(Clone, Default)]
struct State {
    /// The names that refer to a record.
    known: HashSet<Path>,
    /// The names tested under an `AND` or `OR`, which is no test: the error then says what to write.
    beside: HashSet<Path>,
    /// Nothing reaches the point, so nothing is asked of it.
    dead: bool,
}

impl State {
    /// What holds where the two meet.
    fn join(self, other: State) -> State {
        if self.dead {
            return other;
        }
        if other.dead {
            return self;
        }
        State {
            known: &self.known & &other.known,
            beside: &self.beside & &other.beside,
            dead: false,
        }
    }

    /// Nothing is known of `path` any more, nor of what is named through it; of no name for `None`.
    fn forget(&mut self, path: Option<&Path>) {
        match path {
            Some(p) => {
                self.known.retain(|q| !q.starts_with(p));
                self.beside.retain(|q| !q.starts_with(p));
            }
            None => {
                self.known.clear();
                self.beside.clear();
            }
        }
    }

    /// The way here goes through a `FINALLY` part too, which assigns to `killed` and ends as `end`: what is known at
    /// its end is known here.
    fn went_through(&mut self, killed: &[Option<Path>], end: &State) {
        if self.dead || end.dead {
            *self = State::dead();
            return;
        }
        for path in killed {
            self.forget(path.as_ref());
        }
        self.known.extend(end.known.iter().cloned());
    }

    fn dead() -> State {
        State {
            dead: true,
            ..State::default()
        }
    }
}

/// What an `EXIT` or a `_CONTINUE` leaves.
#[derive(Clone, Copy, PartialEq)]
enum Block {
    Loop(LoopKind),
    Select,
}

/// A block open around the statement: what is known after it and at its next pass, from the jumps there.
struct Open {
    block: Block,
    after: State,
    next: State,
}

struct Pass<'p> {
    prog: &'p Program,
    map: &'p SourceMap,
    diags: &'p mut Diagnostics,
    /// Where an error was given: a compound assignment reads its place twice.
    reported: HashSet<Span>,
    open: Vec<Open>,
    /// In the first walk of a loop: each name assigned to, `None` where nothing stays known. No error is given.
    kills: Option<Vec<Option<Path>>>,
}

/// Gives the errors of `prog` into `diags`.
pub(super) fn run(prog: &Program, map: &SourceMap, diags: &mut Diagnostics) {
    if prog.refs.is_empty() {
        return;
    }
    let mut pass = Pass {
        prog,
        map,
        diags,
        reported: HashSet::new(),
        open: Vec::new(),
        kills: None,
    };
    pass.list(&prog.stmts, &mut State::default());
    for proc in &prog.procs {
        pass.list(&proc.stmts, &mut State::default());
    }
}

impl Pass<'_> {
    /// Nothing is known of `path` any more, nor of what is named through it; of no name for `None`.
    fn kill(&mut self, path: Option<Path>, st: &mut State) {
        st.forget(path.as_ref());
        if let Some(kills) = &mut self.kills {
            kills.push(path);
        }
    }

    /// A store into `place`. One reached through an index has no name that could be known.
    fn stored(&mut self, place: &Place, st: &mut State) {
        if let Some(path) = path(place) {
            self.kill(Some(path), st);
        }
    }

    /// `e` is used where a record must be: with a dot after it (`dot`), or as a value of its type.
    fn need(&mut self, e: &Expr, dot: bool, st: &State) {
        let Ty::Ref { id, nothing: true } = e.ty else {
            return;
        };
        let path = value_path(e);
        if path.as_ref().is_some_and(|p| st.known.contains(p)) || st.dead || self.kills.is_some() {
            return;
        }
        if self.reported.insert(e.span) {
            let ty = self.prog.a_type_name(Ty::Ref { id, nothing: false });
            let shown = written(self.map, e.span);
            let why = if dot {
                format!("`{shown}` may be `NOTHING` here, which has no fields")
            } else {
                format!("`{shown}` may be `NOTHING` here, where {ty} is expected")
            };
            let msg = match &path {
                Some(p) if st.beside.contains(p) => format!(
                    "{why}: `AND` and `OR` are no test of it, since they always work out both sides; write `_ANDALSO` \
                     for `AND` (`_ORELSE` for `OR`), or one `IF` inside the other"
                ),
                Some(_) => format!("{why}: use it inside `IF {shown} <> NOTHING THEN`"),
                None => format!(
                    "{why}: store it in a variable `x` declared `OR NOTHING`, and use that inside \
                     `IF x <> NOTHING THEN`"
                ),
            };
            self.diags.error(e.span, msg);
        }
    }

    /// The values a place is found with. One of a reference type is a record with a dot after it: no index and no
    /// key is of such a type.
    fn dots(&mut self, leading: Vec<&Expr>, st: &mut State) {
        for e in leading {
            self.expr(e, st);
            self.need(e, true, st);
        }
    }

    fn place(&mut self, place: &Place, st: &mut State) {
        self.dots(place.indexes(), st);
    }

    fn args(&mut self, args: &[Arg], st: &mut State) {
        for a in args {
            match a {
                Arg::Ref(p) | Arg::Item(p) => self.place(p, st),
                Arg::Temp(e, _) | Arg::Value(e) => self.expr(e, st),
                Arg::Array(a) => self.dots(a.indexes(), st),
                Arg::Null => {}
            }
        }
        // The procedure may assign to what it is given by reference.
        for a in args {
            if let Arg::Ref(p) = a {
                self.stored(p, st);
            }
        }
    }

    fn expr(&mut self, e: &Expr, st: &mut State) {
        match &e.kind {
            ExprKind::Int(_)
            | ExprKind::Float(_)
            | ExprKind::Str(_)
            | ExprKind::ArrayBytes(_)
            | ExprKind::Allocated(_)
            | ExprKind::Nothing => {}
            ExprKind::Load(p) | ExprKind::Address { of: p, .. } => self.place(p, st),
            ExprKind::Bound { array, dim, .. } => {
                self.dots(array.indexes(), st);
                if let Some(dim) = dim {
                    self.expr(dim, st);
                }
            }
            ExprKind::MemOf { of, .. } | ExprKind::AddressOf(of) => self.dots(of.indexes(), st),
            ExprKind::MemRead { block, offset, .. } => {
                self.place(block, st);
                self.expr(offset, st);
            }
            ExprKind::CollOp { place, args, .. } => {
                self.place(place, st);
                self.exprs(args, st);
            }
            ExprKind::CallProc { args, .. } => self.args(args, st),
            ExprKind::Record(from) => {
                self.expr(from, st);
                self.need(from, false, st);
            }
            ExprKind::Binary {
                op: BinOp::AndAlso | BinOp::OrElse | BinOp::And | BinOp::Or,
                ..
            }
            | ExprKind::Unary { .. } => {
                let (yes, no) = self.test(e, st);
                *st = yes.join(no);
            }
            ExprKind::Choice { condition, then, else_ } => {
                let (mut yes, mut no) = self.test(condition, st);
                self.expr(then, &mut yes);
                self.expr(else_, &mut no);
                *st = yes.join(no);
            }
            ExprKind::Convert { from, .. } | ExprKind::EnumLookup { arg: from, .. } => self.expr(from, st),
            ExprKind::Text { text, at, .. } => {
                self.expr(text, st);
                if let Some(at) = at {
                    self.expr(at, st);
                }
            }
            ExprKind::Binary { lhs, rhs, .. }
            | ExprKind::Concat(lhs, rhs)
            | ExprKind::StrCompare { lhs, rhs, .. }
            | ExprKind::RefCompare { lhs, rhs, .. }
            | ExprKind::MemAt { offset: lhs, size: rhs } => {
                self.expr(lhs, st);
                self.expr(rhs, st);
            }
            ExprKind::Call { args, .. } => self.exprs(args.iter().flatten(), st),
            ExprKind::Block { index: items, .. } | ExprKind::ListLit { items, .. } => self.exprs(items, st),
            ExprKind::New { fields, .. } => self.exprs(fields.iter().map(|(_, v)| v), st),
        }
    }

    fn exprs<'e>(&mut self, all: impl IntoIterator<Item = &'e Expr>, st: &mut State) {
        for e in all {
            self.expr(e, st);
        }
    }

    /// [`Self::expr`] of a condition: what is known where it is true, and where it is false.
    fn test(&mut self, e: &Expr, st: &State) -> (State, State) {
        let mut st = st.clone();
        match &e.kind {
            ExprKind::RefCompare { op, lhs, rhs } => {
                self.expr(lhs, &mut st);
                self.expr(rhs, &mut st);
                let of = match (&lhs.kind, &rhs.kind) {
                    (_, ExprKind::Nothing) => value_path(lhs),
                    (ExprKind::Nothing, _) => value_path(rhs),
                    (_, _) => None,
                };
                let mut there = st.clone();
                there.known.extend(of);
                if *op == BinOp::Ne { (there, st) } else { (st, there) }
            }
            ExprKind::Convert { from, .. } => self.test(from, &st),
            // `NOT` turns round a value that is -1 or 0, `_NEGATE` any.
            ExprKind::Unary { op, operand } if *op == UnOp::Negate || (*op == UnOp::Not && truth(operand)) => {
                let (yes, no) = self.test(operand, &st);
                (no, yes)
            }
            ExprKind::Unary { operand, .. } => {
                self.expr(operand, &mut st);
                (st.clone(), st)
            }
            ExprKind::Binary {
                op: BinOp::AndAlso,
                lhs,
                rhs,
                ..
            } => {
                let (both, neither) = self.test(lhs, &st);
                let (yes, no) = self.test(rhs, &both);
                (yes, neither.join(no))
            }
            ExprKind::Binary {
                op: BinOp::OrElse,
                lhs,
                rhs,
                ..
            } => {
                let (first, not_first) = self.test(lhs, &st);
                let (yes, no) = self.test(rhs, &not_first);
                (first.join(yes), no)
            }
            ExprKind::Binary {
                op: BinOp::And | BinOp::Or,
                lhs,
                rhs,
                ..
            } => {
                for side in [lhs, rhs] {
                    let (yes, no) = self.test(side, &st);
                    let tested: Vec<Path> = (&yes.known ^ &no.known).into_iter().collect();
                    st = yes.join(no);
                    st.beside.extend(tested);
                }
                (st.clone(), st)
            }
            ExprKind::Int(_)
            | ExprKind::Float(_)
            | ExprKind::Str(_)
            | ExprKind::Load(_)
            | ExprKind::Bound { .. }
            | ExprKind::Address { .. }
            | ExprKind::Block { .. }
            | ExprKind::Binary { .. }
            | ExprKind::Concat(..)
            | ExprKind::EnumLookup { .. }
            | ExprKind::Text { .. }
            | ExprKind::StrCompare { .. }
            | ExprKind::Choice { .. }
            | ExprKind::Call { .. }
            | ExprKind::CallProc { .. }
            | ExprKind::MemOf { .. }
            | ExprKind::MemAt { .. }
            | ExprKind::AddressOf(_)
            | ExprKind::MemRead { .. }
            | ExprKind::ArrayBytes(_)
            | ExprKind::Allocated(_)
            | ExprKind::CollOp { .. }
            | ExprKind::ListLit { .. }
            | ExprKind::Nothing
            | ExprKind::New { .. }
            | ExprKind::Record(_) => {
                self.expr(e, &mut st);
                (st.clone(), st)
            }
        }
    }

    /// The statements of a part of a `TRY` block, and each name they assign to.
    fn part(&mut self, list: &[Stmt], st: &mut State) -> Vec<Option<Path>> {
        if let Some(from) = self.kills.as_ref().map(Vec::len) {
            self.list(list, st);
            return self.kills.as_ref().map_or_else(Vec::new, |k| k[from..].to_vec());
        }
        // A walk of its own first, as a loop's.
        let outer = std::mem::take(&mut self.open);
        self.kills = Some(Vec::new());
        self.list(list, &mut State::default());
        self.open = outer;
        let killed = self.kills.take().unwrap_or_default();
        self.list(list, st);
        killed
    }

    fn list(&mut self, list: &[Stmt], st: &mut State) {
        for s in list {
            self.stmt(s, st);
        }
    }

    fn stmt(&mut self, s: &Stmt, st: &mut State) {
        match &s.kind {
            StmtKind::Assign { place, value } => {
                self.place(place, st);
                self.assign(place, value, st);
            }
            StmtKind::AssignPinned { pins, place, value } => {
                self.exprs(pins.iter().map(|(_, e)| e), st);
                self.place(place, st);
                self.assign(place, value, st);
            }
            StmtKind::CopyWhole { from, to } => {
                self.place(to, st);
                self.place(from, st);
                self.stored(to, st);
            }
            StmtKind::CollOp { place, args, .. } => {
                self.place(place, st);
                self.exprs(args, st);
            }
            StmtKind::Call { args, .. } => self.args(args, st),
            StmtKind::Builtin { id, args } => {
                self.own(s, st);
                for a in args {
                    if let StmtArg::Place(p) = a {
                        self.stored(p, st);
                    }
                }
                if id.get().callname == "sub_clear" {
                    self.kill(None, st);
                }
            }
            StmtKind::If { branches, else_, .. } => {
                let beside = st.beside.clone();
                let mut after = State::dead();
                for b in branches {
                    self.list(&b.allocs, st);
                    let (mut yes, no) = self.test(&b.cond, st);
                    self.list(&b.body, &mut yes);
                    after = after.join(yes);
                    *st = no;
                }
                self.list(else_.as_deref().unwrap_or_default(), st);
                *st = std::mem::take(st).join(after);
                st.beside.retain(|p| beside.contains(p));
            }
            StmtKind::For { body, .. } => {
                self.own(s, st);
                self.repeat(LoopKind::For, None, body, st);
            }
            StmtKind::Do { test, body, .. } => self.repeat(LoopKind::Do, test.as_ref(), body, st),
            StmtKind::While { cond, body, .. } => {
                let test = LoopTest {
                    at: TestAt::Top,
                    until: false,
                    cond: cond.clone(),
                    allocs: Vec::new(),
                };
                self.repeat(LoopKind::While, Some(&test), body, st);
            }
            StmtKind::Select {
                selector,
                every,
                cases,
                else_,
                ..
            } => {
                self.expr(selector, st);
                self.select(*every, cases, else_.as_deref(), st);
            }
            StmtKind::Try {
                body, catch, finally, ..
            } => {
                let finally = finally.as_ref().map(|f| &f.stmts[..]);
                // What the `EXIT`s and `_CONTINUE`s of the block bring goes through the `FINALLY` part, so it is kept
                // apart from what the open blocks have already.
                let had: Vec<Open> = if finally.is_some() {
                    let fresh = self.open.iter().map(|o| Open::new(o.block)).collect();
                    std::mem::replace(&mut self.open, fresh)
                } else {
                    Vec::new()
                };
                // An error may leave a part after any of its statements: what it assigns to is not known in the part
                // that follows.
                let mut caught = st.clone();
                for path in self.part(body, st) {
                    self.kill(path, &mut caught);
                }
                let mut last = caught.clone();
                if let Some(catch) = catch {
                    for path in self.part(&catch.stmts, &mut caught) {
                        self.kill(path, &mut last);
                    }
                    *st = std::mem::take(st).join(caught);
                }
                let Some(finally) = finally else {
                    return;
                };
                let killed = self.part(finally, &mut last);
                let mut left = std::mem::replace(&mut self.open, had);
                for (open, left) in self.open.iter_mut().zip(&mut left) {
                    for (to, from) in [(&mut open.after, &mut left.after), (&mut open.next, &mut left.next)] {
                        from.went_through(&killed, &last);
                        *to = std::mem::take(to).join(std::mem::take(from));
                    }
                }
                st.went_through(&killed, &last);
            }
            StmtKind::Reset(v) => self.stored(&Place::Var(*v), st),
            StmtKind::ExitLoop(kind) => self.leave(|b| b == Block::Loop(*kind), false, st),
            StmtKind::Continue => self.leave(|b| b != Block::Select, true, st),
            StmtKind::ExitSelect { .. } => self.leave(|b| b == Block::Select, false, st),
            // Any jump of the body may come here.
            StmtKind::Label(_) => {
                self.kill(None, st);
                st.dead = false;
            }
            // The lines at the label may assign to anything.
            StmtKind::Gosub(_) => self.kill(None, st),
            StmtKind::OnJump { gosub, .. } => {
                self.own(s, st);
                if *gosub {
                    self.kill(None, st);
                }
            }
            StmtKind::Goto(_)
            | StmtKind::End(_)
            | StmtKind::System(_)
            | StmtKind::Stop
            | StmtKind::Exit
            | StmtKind::Return(_)
            | StmtKind::Resume(_)
            | StmtKind::Run(RunTarget::Restart | RunTarget::Label(_)) => {
                self.own(s, st);
                st.dead = true;
            }
            StmtKind::ConsoleOnly
            | StmtKind::Run(RunTarget::File(_))
            | StmtKind::MemGet { .. }
            | StmtKind::MemPut { .. }
            | StmtKind::MemFill { .. }
            | StmtKind::ListArray { .. }
            | StmtKind::Allocate { .. }
            | StmtKind::Clear { .. }
            | StmtKind::Release { .. }
            | StmtKind::EraseParam { .. }
            | StmtKind::CopyArray { .. }
            | StmtKind::ArrayCopy { .. }
            | StmtKind::Print { .. }
            | StmtKind::PrintUsing { .. }
            | StmtKind::Field { .. }
            | StmtKind::Lset { .. }
            | StmtKind::Write { .. }
            | StmtKind::Input { .. }
            | StmtKind::Read(_)
            | StmtKind::Restore(_)
            | StmtKind::CallAbsolute { .. }
            | StmtKind::OnError(_)
            | StmtKind::Log { .. }
            | StmtKind::Error(..)
            | StmtKind::PaletteUsing { .. }
            | StmtKind::OnEvent { .. }
            | StmtKind::Key(_) => self.own(s, st),
        }
    }

    /// The expressions a statement holds itself, for one that takes no value of a reference type: one of such a
    /// type leads to a place ([`Self::dots`]).
    fn own(&mut self, s: &Stmt, st: &mut State) {
        let mut all = Vec::new();
        stmt_exprs(s, &mut |e| all.push(e));
        self.dots(all, st);
    }

    /// The value of an assignment, then what it makes of the place's name.
    fn assign(&mut self, place: &Place, value: &Expr, st: &mut State) {
        self.expr(value, st);
        let record = match value.ty {
            Ty::Ref { nothing, .. } => !nothing || value_path(value).is_some_and(|p| st.known.contains(&p)),
            crate::numeric_types!()
            | Ty::Str
            | Ty::FixedStr(_)
            | Ty::User(_)
            | Ty::Enum(_)
            | Ty::Nothing
            | crate::collection_types!() => false,
        };
        self.stored(place, st);
        if record {
            st.known.extend(path(place));
        }
    }

    /// A loop with its test. What the loop assigns to is known neither at the start of a pass nor after the loop,
    /// unless its test or what leaves it shows it.
    fn repeat(&mut self, kind: LoopKind, test: Option<&LoopTest>, body: &[Stmt], st: &mut State) {
        let outer = std::mem::take(&mut self.open);
        if self.kills.is_none() {
            // The first walk; the loops in it are walked once.
            self.kills = Some(Vec::new());
            let mut first = State::default();
            self.open.push(Open::new(Block::Loop(kind)));
            self.test_allocs(test, &mut first);
            self.list(body, &mut first);
            self.open.clear();
            for path in self.kills.take().unwrap_or_default() {
                self.kill(path, st);
            }
        }
        self.open = outer;
        self.open.push(Open::new(Block::Loop(kind)));
        let at_top = test.filter(|t| t.at == TestAt::Top);
        let at_end = test.filter(|t| t.at == TestAt::Bottom);
        let mut after = State::dead();
        let mut pass = std::mem::take(st);
        match at_top {
            Some(t) => {
                let (again, out) = self.loop_test(t, &pass);
                (pass, after) = (again, out);
            }
            // A `FOR` tests its count before each pass.
            None if kind == LoopKind::For => after = pass.clone(),
            None => {}
        }
        self.list(body, &mut pass);
        if let Some(open) = self.open.last_mut() {
            pass = pass.join(std::mem::replace(&mut open.next, State::dead()));
        }
        if let Some(t) = at_end {
            self.list(&t.allocs, &mut pass);
            after = after.join(self.loop_test(t, &pass).1);
        }
        *st = self.open.pop().expect("the loop's own").after.join(after);
    }

    /// In the first walk of a loop: the calls of its test.
    fn test_allocs(&mut self, test: Option<&LoopTest>, st: &mut State) {
        if let Some(t) = test {
            self.list(&t.allocs, st);
            self.expr(&t.cond, st);
        }
    }

    /// What is known where a loop's test goes on with the next pass, and where it leaves the loop.
    fn loop_test(&mut self, t: &LoopTest, st: &State) -> (State, State) {
        let (yes, no) = self.test(&t.cond, st);
        if t.until { (no, yes) } else { (yes, no) }
    }

    fn select(&mut self, every: bool, cases: &[Case], else_: Option<&[Stmt]>, st: &mut State) {
        self.open.push(Open::new(Block::Select));
        let mut after = State::dead();
        for c in cases {
            self.list(&c.allocs, st);
            for item in &c.items {
                match item {
                    CaseItem::Is(_, e) => self.expr(e, st),
                    CaseItem::Range(low, high) => self.exprs([low, high], st),
                }
            }
            let mut body = st.clone();
            self.list(&c.body, &mut body);
            if every {
                // The next `CASE` is tested after this one's lines too, also when an `EXIT CASE` ends them.
                let left = self.open.last().map_or_else(State::dead, |o| o.after.clone());
                *st = std::mem::take(st).join(body).join(left);
            } else {
                after = after.join(body);
            }
        }
        self.list(else_.unwrap_or_default(), st);
        let left = self.open.pop().expect("the `SELECT`'s own").after;
        *st = std::mem::take(st).join(after).join(left);
    }

    /// A jump out of the nearest open block that `of` takes, or to its next pass (`next`).
    fn leave(&mut self, of: impl Fn(Block) -> bool, next: bool, st: &mut State) {
        let here = std::mem::replace(st, State::dead());
        if let Some(open) = self.open.iter_mut().rev().find(|o| of(o.block)) {
            let to = if next { &mut open.next } else { &mut open.after };
            *to = std::mem::replace(to, State::dead()).join(here);
        }
    }
}

impl Open {
    fn new(block: Block) -> Open {
        Open {
            block,
            after: State::dead(),
            next: State::dead(),
        }
    }
}

/// Whether a value is -1 or 0: a comparison, `_ANDALSO`, `_ORELSE`, and `NOT` of one.
fn truth(e: &Expr) -> bool {
    if let ExprKind::Convert { from, .. } = &e.kind {
        return truth(from);
    }
    if let ExprKind::Unary { op, operand } = &e.kind {
        return *op == UnOp::Negate || (*op == UnOp::Not && truth(operand));
    }
    if let ExprKind::Binary { op, .. } = &e.kind {
        return op.is_comparison() || matches!(op, BinOp::AndAlso | BinOp::OrElse);
    }
    matches!(e.kind, ExprKind::RefCompare { .. } | ExprKind::StrCompare { .. })
}
