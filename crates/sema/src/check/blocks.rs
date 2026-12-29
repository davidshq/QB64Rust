//! Blocks (design D3 of `m2-control-flow-slice`). `IF` (both forms), `FOR`, `DO` and `WHILE` become typed block
//! statements that keep the source structure; `EXIT FOR/DO/WHILE` leaves one. The other blocks are still marked as
//! a whole, with the statements inside checked one by one.

use super::scopes::LoopCounter;
use super::walk::{Cursor, Event};
use super::{Checker, NoJoin, R, Skips, first_token_span};
use crate::{
    BinOp, Branch, Case, CaseItem, Expr, ExprKind, LoopKind, LoopTest, PLACE_ONLY_UNREACHABLE, Place, Stmt, StmtKind,
    SymbolKind, TestAt, TryPart, Ty,
};
use qb64rust_base::extensions::Feature;
use qb64rust_base::{Span, show_bytes};
use qb64rust_syntax::SyntaxKind;
use qb64rust_syntax::ast;
use qb64rust_syntax::tree::{Node, Tok};

/// A block that an `EXIT` or a `_CONTINUE` may leave, or a part that nothing may ([`Checker::leaves_finally`]).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Around {
    Loop(LoopKind),
    Select,
    /// A `FINALLY` part, with its line.
    Finally(u32),
}

/// What a `FOR EACH` loops over.
enum EachOver {
    /// An enum's members.
    Enum(crate::EnumId),
    /// A list's items or a map's keys (design D9 of `lists-and-maps`): the statements that fill the hidden list
    /// `hidden`, read by the hidden counter `counter`, and the store of an item into the variable that starts
    /// each pass.
    Items {
        prelude: Vec<StmtKind>,
        hidden: crate::VarId,
        counter: crate::VarId,
        first: Box<StmtKind>,
    },
    /// A string's characters (OpenSpec change `utf8-strings`, design D4): the store of the string into the hidden
    /// string `hidden` and of 1 into the byte position `pos`, a `FOR` of `counter` from 1 to the number of
    /// characters, and the statements that start each pass: the code point into the variable, the position moved
    /// on.
    Chars {
        prelude: Vec<StmtKind>,
        hidden: crate::VarId,
        counter: crate::VarId,
        first: Vec<StmtKind>,
    },
}

impl<'a> Checker<'a> {
    /// A block statement the walk gives as a statement (a single-line `IF`, `TYPE`, `DECLARE LIBRARY`, a
    /// single-line `DEF FN`); false for any other statement.
    pub(super) fn block_statement(&mut self, node: Node<'a>, skips: &Skips) -> bool {
        self.stamped(|c| {
            if let Some(s) = ast::IfStmt::cast(node) {
                c.if_stmt(s, skips);
            } else if let Some(b) = ast::TypeBlock::cast(node) {
                c.type_block(b);
            } else if ast::EnumBlock::cast(node).is_some() {
                // Pass 1 entered it (`enums.rs`), where it stands in the file.
            } else if ast::DeclareLibraryBlock::cast(node).is_some() {
                // Its declarations were entered in pass 1 (`library.rs`), where they stand in the file.
            } else if ast::DefFnStmt::cast(node).is_some() {
                c.marked_block(node, None, skips);
            } else {
                return false;
            }
            true
        })
    }

    /// A block the walk opened at `node`, other than a procedure: its events are taken up to its end.
    pub(super) fn open_block(&mut self, node: Node<'a>, cur: &mut Cursor<'a, '_>, skips: &Skips) {
        let around = if ast::ForBlock::cast(node).is_some() {
            Some(Around::Loop(LoopKind::For))
        } else if ast::DoBlock::cast(node).is_some() {
            Some(Around::Loop(LoopKind::Do))
        } else if ast::WhileBlock::cast(node).is_some() {
            Some(Around::Loop(LoopKind::While))
        } else {
            ast::SelectBlock::cast(node).map(|_| Around::Select)
        };
        let open = self.around.len();
        self.around.extend(around);
        self.stamped(|c| {
            if let Some(b) = ast::IfBlock::cast(node) {
                c.if_block(b, cur, skips);
            } else if let Some(b) = ast::ForBlock::cast(node) {
                c.for_block(b, cur, skips);
            } else if let Some(b) = ast::DoBlock::cast(node) {
                c.do_block(b, cur, skips);
            } else if let Some(b) = ast::WhileBlock::cast(node) {
                c.while_block(b, cur, skips);
            } else if let Some(b) = ast::SelectBlock::cast(node) {
                c.select_block(b, cur, skips);
            } else if ast::TryBlock::cast(node).is_some() {
                c.try_block(node, cur, skips);
            } else {
                c.marked_block(node, Some(cur), skips);
            }
        });
        self.around.truncate(open);
    }

    /// The error of a statement (`what`, at `span`) that would leave a `FINALLY` part, which runs to its end (spec
    /// `language/try-blocks`, "Leaving the FINALLY part"): one stands inside the block that `leaves` takes, or, when it
    /// takes none, anywhere around the statement.
    pub(super) fn leaves_finally(&mut self, span: Span, what: &str, leaves: impl Fn(Around) -> bool) -> R<()> {
        for &a in self.around.iter().rev() {
            if leaves(a) {
                break;
            }
            if let Around::Finally(line) = a {
                let msg = format!(
                    "`{what}` would leave the `FINALLY` part on line {line}, which runs to its end: write it after \
                     `END TRY`"
                );
                return Err(self.error(span, msg));
            }
        }
        Ok(())
    }

    /// Runs `check` on a block. A block's own statements check as `$CHECKING` stood at its header, whatever a line
    /// inside it sets (design D3 of `m4-handlers-logging-checking`); [`Self::push`] gave them the state at their
    /// end.
    fn stamped<T>(&mut self, check: impl FnOnce(&mut Self) -> T) -> T {
        let checked = self.at.checking;
        let before = self.sink().len();
        let result = check(self);
        for s in &mut self.sink()[before..] {
            s.checked = checked;
        }
        result
    }

    /// Checks the events up to the end or the next branch of the innermost open block as the statements of a
    /// block, and returns them typed, with the event that ended them (`None` at the end of the walk). Statements
    /// with errors are left out. The block, or its part, starts at `node` with `word`: in the edition `next` what it
    /// declares is known only in it ([`Self::walk_block`]).
    fn block_body(
        &mut self,
        (node, word): (Node, &'static str),
        cur: &mut Cursor<'a, '_>,
        skips: &Skips,
    ) -> (Vec<Stmt>, Option<Event<'a>>) {
        self.sinks.push(Vec::new());
        let end = self.walk_block(node, word, cur, skips);
        (self.sinks.pop().expect("pushed above"), end)
    }

    /// [`Self::block_body`] over a list of statements of their own (a branch of a single-line `IF`).
    fn list_body(
        &mut self,
        part: (Node, &'static str),
        nodes: impl Iterator<Item = Node<'a>>,
        skips: &Skips,
    ) -> Vec<Stmt> {
        let program = self.program;
        let mut cur = Cursor::new(program, skips, nodes);
        self.block_body(part, &mut cur, skips).0
    }

    /// Checks the events up to the end or the next branch of the innermost open block into the current body, and
    /// returns the event that ended them.
    pub(super) fn walk_to_end(&mut self, cur: &mut Cursor<'a, '_>, skips: &Skips) -> Option<Event<'a>> {
        loop {
            let event = cur.next()?;
            if self.pp_dropped(event, cur) {
                continue;
            }
            match event {
                Event::Stmt(n) => self.check_statement(n, skips),
                Event::Open(n) => self.check_open(n, cur, skips),
                e @ (Event::Branch(_) | Event::Close(..)) => return Some(e),
            }
        }
    }

    /// Checks a block's header (`check`, which reports its own errors) as one statement: names are recorded only
    /// when it has no error. `None` after an error or when the header has a parse error.
    fn header<T>(&mut self, header: Option<Node>, skips: &Skips, check: impl FnOnce(&mut Self) -> R<T>) -> Option<T> {
        let header = header?;
        if !skips.usable(header) {
            return None;
        }
        self.stmt.stmt_error = false;
        self.hidden_names(header).ok()?;
        let result = self.unjoined(NoJoin::Header, check).ok();
        self.flush_names();
        result
    }

    /// [`Self::header`] for a header tested each time its part of the block runs (`ELSEIF`, a test at `LOOP`, a
    /// `CASE`): the allocations its check makes are its own, run first in its test, not statements before the block
    /// (design D2 of `m4-names-implicit-arrays`; measured, `verification\v24_x262`, `v55_a_implicit_headers`).
    fn part_header<T>(
        &mut self,
        header: Option<Node>,
        skips: &Skips,
        check: impl FnOnce(&mut Self) -> R<T>,
    ) -> (Option<T>, Vec<Stmt>) {
        let before = self.sink().len();
        let result = self.header(header, skips, check);
        let allocs = self.sink().split_off(before);
        debug_assert!(allocs.iter().all(|s| matches!(s.kind, StmtKind::Allocate { .. })));
        (result, allocs)
    }

    /// A condition of `IF`, `ELSEIF`, `WHILE`, `DO` or `LOOP`: any number (true when not zero). A string is an
    /// error, with a message per statement in the old compiler (measured, `verification\v17_c_err_*_string`).
    fn condition(&mut self, cond: Option<ast::Expr>, span: qb64rust_base::Span, what: &str) -> R<Expr> {
        let node = self.need(cond, span)?;
        let e = self.expr(node)?;
        if e.ty == Ty::Str {
            return Err(self.error(
                e.span,
                format!("the condition of `{what}` must be a number, not a string"),
            ));
        }
        Ok(self.used(e))
    }

    fn if_block(&mut self, b: ast::IfBlock<'a>, cur: &mut Cursor<'a, '_>, skips: &Skips) {
        let node = b.node();
        let mut branches = Some(Vec::new());
        // The header of the branch to check next; `None` for a branch after `ELSE`.
        let mut header = b.if_branch().map(|f| f.header());
        let mut else_ = None;
        let mut k = 0;
        let mut part = (node, "IF");
        let end = loop {
            let Some(head) = header else {
                // A branch after `ELSE` (a parse error): its header is not checked, its statements are, for their
                // own errors, as any statement after a parse error is; they are then thrown away, since the program
                // is rejected anyway.
                let (_, ev) = self.block_body(part, cur, skips);
                match ev {
                    Some(Event::Branch(_)) => continue,
                    ev => break ev,
                }
            };
            let line = head.map_or(0, |h| self.line(first_token_span(h.node())));
            let check = |c: &mut Self| {
                let h = head.expect("checked by `header`");
                let what = h.keyword().map_or("IF".to_string(), |k| c.word(k));
                c.condition(h.condition(), h.node().span(), &what)
            };
            // The `IF`'s allocations stand before the statement, an `ELSEIF`'s run with its test.
            let (cond, allocs) = if k == 0 {
                (self.header(head.map(|h| h.node()), skips, check), Vec::new())
            } else {
                self.part_header(head.map(|h| h.node()), skips, check)
            };
            let (body, ev) = self.block_body(part, cur, skips);
            match (cond, &mut branches) {
                (Some(cond), Some(list)) => list.push(Branch {
                    cond,
                    body,
                    line,
                    allocs,
                }),
                _ => branches = None,
            }
            k += 1;
            match ev {
                Some(Event::Branch(n)) => match ast::ElseIfBranch::cast(n) {
                    Some(e) => {
                        header = Some(e.header());
                        part = (n, "ELSEIF");
                    }
                    None => {
                        part = (n, "ELSE");
                        let (body, ev) = self.block_body(part, cur, skips);
                        else_ = Some(body);
                        match ev {
                            Some(Event::Branch(_)) => header = None,
                            ev => break ev,
                        }
                    }
                },
                ev => break ev,
            }
        };
        let end_line = match end {
            Some(Event::Close(Some(e), _)) => self.line(first_token_span(e)),
            _ => 0,
        };
        if let Some(branches) = branches.filter(|l| !l.is_empty()) {
            let kind = StmtKind::If {
                branches,
                else_,
                end_line,
            };
            self.push(node, kind);
        }
    }

    /// A single-line `IF`: the same statement as the block form (`IF c GOTO x` has the `GOTO` as its branch).
    fn if_stmt(&mut self, s: ast::IfStmt<'a>, skips: &Skips) {
        let header = s.header();
        let cond = self.header(header.map(|h| h.node()), skips, |c| {
            let h = header.expect("checked by `header`");
            c.condition(h.condition(), h.node().span(), "IF")
        });
        let then = s.then_branch().into_iter().flat_map(|b| b.statements());
        let body = self.list_body((s.node(), "IF"), then, skips);
        let else_ = s
            .else_branch()
            .map(|b| self.list_body((b.node(), "ELSE"), b.statements(), skips));
        if let Some(cond) = cond {
            let line = self.line(first_token_span(s.node()));
            let branches = vec![Branch {
                cond,
                body,
                line,
                allocs: Vec::new(),
            }];
            let kind = StmtKind::If {
                branches,
                else_,
                end_line: line,
            };
            self.push(s.node(), kind);
        }
    }

    fn for_block(&mut self, b: ast::ForBlock<'a>, cur: &mut Cursor<'a, '_>, skips: &Skips) {
        // A variable the loop's line declares is known from there to the `NEXT`, which names it (design 8 of
        // `declare-with-value`, D3 of `next-declarations`).
        let open = self.scope().loops.len();
        match b.each_header() {
            Some(h) => self.for_each_block(b, h, cur, skips),
            None => self.for_loop(b, cur, skips),
        }
        self.close_loop_counters(open, b.node().span());
    }

    /// A `FOR` loop with its counter declared or not ([`Self::for_block`]).
    fn for_loop(&mut self, b: ast::ForBlock<'a>, cur: &mut Cursor<'a, '_>, skips: &Skips) {
        let header = b.header();
        let parts = self.header(header.map(|h| h.node()), skips, |c| {
            c.for_header(header.expect("checked"))
        });
        let (body, end) = self.block_body((b.node(), "FOR"), cur, skips);
        // The `NEXT` that ends this loop, and this loop's place among the variables it names.
        let (next, depth) = match end {
            Some(Event::Close(Some(n), depth)) => (ast::NextStmt::cast(n), depth),
            _ => (None, 0),
        };
        let end_at = next.map(|n| first_token_span(n.node()));
        let end_line = end_at.map_or(0, |s| self.line(s));
        let Some(((var, name), temp, start, end, step)) = parts else {
            return;
        };
        // The variable `NEXT` names for this loop, checked as a statement of its own where `NEXT` stands. One
        // `NEXT j, i` closes two loops, inner first; once it had an error, the outer loop reports no second one.
        if let Some(next) = next
            && let Some(next_name) = next.vars().nth(depth)
        {
            let key = next.node().key();
            if self.bad_next == Some(key) {
                return;
            }
            if self
                .header(Some(next.node()), skips, |c| c.next_var(next_name, &var, name))
                .is_none()
            {
                self.bad_next = Some(key);
                return;
            }
        }
        let kind = StmtKind::For {
            var,
            temp,
            start,
            end,
            step,
            exact: self.next_numbers(b.node().span()),
            body,
            end_line,
            end_at,
        };
        self.push(b.node(), kind);
    }

    /// `FOR EACH c IN Hue … NEXT` (design D8 of `extensions-switch-enum`; spec `language/enums`, "A loop over all
    /// members" and "How a FOR EACH loop is closed and left"): a `FOR` over a hidden `LONG` from 1 to the number of
    /// members, whose first statement stores the member of that place into `c`, then one statement that stores the
    /// last member when the loop ended by itself (the counter is past the last place) and `c` again when it was left
    /// by `EXIT FOR` or `GOTO`. `NEXT c` closes it as `NEXT` closes a `FOR c`. The edition `next` leaves the last
    /// statement out, so `c` holds what the body left in it.
    fn for_each_block(
        &mut self,
        b: ast::ForBlock<'a>,
        h: ast::ForEachHeader<'a>,
        cur: &mut Cursor<'a, '_>,
        skips: &Skips,
    ) {
        let parts = self.header(Some(h.node()), skips, |c| c.for_each_header(h));
        let (mut body, end) = self.block_body((b.node(), "FOR EACH"), cur, skips);
        let (next, depth) = match end {
            Some(Event::Close(Some(n), depth)) => (ast::NextStmt::cast(n), depth),
            _ => (None, 0),
        };
        let end_at = next.map(|n| first_token_span(n.node()));
        let end_line = end_at.map_or(0, |s| self.line(s));
        let Some(((var, name), over)) = parts else {
            return;
        };
        if let Some(next) = next
            && let Some(next_name) = next.vars().nth(depth)
        {
            let key = next.node().key();
            if self.bad_next == Some(key) {
                return;
            }
            if self
                .header(Some(next.node()), skips, |c| c.next_var(next_name, &var, name))
                .is_none()
            {
                self.bad_next = Some(key);
                return;
            }
        }
        let span = h.node().span();
        let id = match over {
            EachOver::Enum(id) => id,
            EachOver::Items {
                prelude,
                hidden,
                counter,
                first,
            } => {
                // `hidden = <list>`, a `FOR` of the counter from 0 to the count less 1 whose first statement stores
                // the item into the variable, then the hidden list emptied.
                for kind in prelude {
                    self.push(b.node(), kind);
                }
                let stmt = Stmt {
                    span,
                    line: self.line(span),
                    include_line: self.include_line(h.node()),
                    checked: self.at.checking,
                    keeps: false,
                    skip: 0,
                    kind: *first,
                };
                body.insert(0, stmt);
                let i32_of = |kind| Expr {
                    span,
                    ty: Ty::I32,
                    qb: Ty::I32,
                    kind,
                };
                let count = i32_of(ExprKind::CollOp {
                    place: Box::new(Place::Var(hidden)),
                    op: crate::CollOp::Count,
                    args: Vec::new(),
                });
                let end = i32_of(ExprKind::Binary {
                    op: BinOp::Sub,
                    checked: false,
                    lhs: Box::new(count),
                    rhs: Box::new(i32_of(ExprKind::Int(1))),
                });
                let kind = StmtKind::For {
                    var: Place::Var(counter),
                    temp: for_temp(Ty::I32),
                    start: i32_of(ExprKind::Int(0)),
                    end,
                    step: None,
                    exact: false,
                    body,
                    end_line,
                    end_at,
                };
                self.push(b.node(), kind);
                let clear = StmtKind::CollOp {
                    place: Place::Var(hidden),
                    op: crate::CollOp::Clear,
                    args: Vec::new(),
                };
                self.push(b.node(), clear);
                return;
            }
            EachOver::Chars {
                prelude,
                hidden,
                counter,
                first,
            } => {
                // `hidden = <string>` and `pos = 1`, a `FOR` of the counter from 1 to the number of characters whose
                // first statements store the code point and move the position on, then the hidden string emptied.
                for kind in prelude {
                    self.push(b.node(), kind);
                }
                for (i, kind) in first.into_iter().enumerate() {
                    let stmt = Stmt {
                        span,
                        line: self.line(span),
                        include_line: self.include_line(h.node()),
                        checked: self.at.checking,
                        keeps: false,
                        skip: 0,
                        kind,
                    };
                    body.insert(i, stmt);
                }
                let text = Expr {
                    span,
                    ty: Ty::Str,
                    qb: Ty::Str,
                    kind: ExprKind::Load(Place::Var(hidden)),
                };
                let count = Expr {
                    span,
                    ty: Ty::I32,
                    qb: Ty::I32,
                    kind: ExprKind::Text {
                        op: crate::TextOp::Count,
                        text: Box::new(text),
                        at: None,
                    },
                };
                let temp = for_temp(Ty::I32);
                let kind = StmtKind::For {
                    var: Place::Var(counter),
                    temp,
                    start: Expr {
                        span,
                        ty: Ty::I32,
                        qb: Ty::I32,
                        kind: ExprKind::Int(1),
                    },
                    end: count,
                    step: None,
                    exact: false,
                    body,
                    end_line,
                    end_at,
                };
                self.push(b.node(), kind);
                let clear = StmtKind::Assign {
                    place: Place::Var(hidden),
                    value: Expr {
                        span,
                        ty: Ty::Str,
                        qb: Ty::Str,
                        kind: ExprKind::Str(Vec::new()),
                    },
                };
                self.push(b.node(), clear);
                return;
            }
        };
        let storage = match self.cur {
            Some(p) => self.local_storage(p),
            None => crate::Storage::Main,
        };
        // A name no program can write: no name starts with a digit.
        let counter = self.new_var(format!("0EACH{}", self.prog.vars.len()), Ty::I32, storage);
        let count = i64::from(qb64rust_base::to_u32(self.prog.enum_of(id).members.len()));
        let last = self.prog.enum_of(id).members.last().map_or(0, |m| m.value);
        let int = |v: i64, ty: Ty| Expr {
            span,
            ty,
            qb: ty,
            kind: ExprKind::Int(v),
        };
        let load = |place: Place, ty: Ty| Expr {
            span,
            ty,
            qb: ty,
            kind: ExprKind::Load(place),
        };
        let member = Expr {
            span,
            ty: Ty::I32,
            qb: Ty::I32,
            kind: ExprKind::EnumLookup {
                id,
                op: crate::EnumOp::Ordinal,
                arg: Box::new(load(Place::Var(counter), Ty::I32)),
            },
        };
        let first = Stmt {
            span,
            line: self.line(span),
            include_line: self.include_line(h.node()),
            checked: self.at.checking,
            keeps: false,
            skip: 0,
            kind: StmtKind::Assign {
                place: var.clone(),
                value: member,
            },
        };
        body.insert(0, first);
        let temp = for_temp(Ty::I32);
        let kind = StmtKind::For {
            var: Place::Var(counter),
            temp,
            start: int(1, temp),
            end: int(count, temp),
            step: None,
            exact: false,
            body,
            end_line,
            end_at,
        };
        self.push(b.node(), kind);
        if self.settings.next_forms {
            return;
        }
        let ended = Expr {
            span,
            ty: Ty::I32,
            qb: Ty::I32,
            kind: ExprKind::Binary {
                op: BinOp::Gt,
                checked: false,
                lhs: Box::new(load(Place::Var(counter), Ty::I32)),
                rhs: Box::new(int(count, Ty::I32)),
            },
        };
        let value = Expr {
            span,
            ty: Ty::I32,
            qb: Ty::I32,
            kind: ExprKind::Choice {
                condition: Box::new(ended),
                then: Box::new(int(i64::from(last), Ty::I32)),
                else_: Box::new(load(var.clone(), Ty::I32)),
            },
        };
        self.push(b.node(), StmtKind::Assign { place: var, value });
    }

    /// `FOR EACH c IN Hue`: the variable `c`, a scalar variable of the enum, and the enum (spec `language/enums`,
    /// "A variable of another type"). With `COLLECTIONS` on, `FOR EACH n IN names`: a list or a map
    /// ([`Self::for_each_items`]).
    fn for_each_header(&mut self, h: ast::ForEachHeader) -> R<((Place, Tok), EachOver)> {
        let span = h.node().span();
        let collections = self.file_extensions(span.file).is_on(Feature::Collections);
        let source = self.need(h.source(), span)?;
        let enum_tok = match source {
            ast::Expr::NameRef(n) => n.name(),
            ast::Expr::Literal(_)
            | ast::Expr::Call(_)
            | ast::Expr::Field(_)
            | ast::Expr::Item(_)
            | ast::Expr::List(_)
            | ast::Expr::Interp(_)
            | ast::Expr::New(_)
            | ast::Expr::Nothing(_)
            | ast::Expr::Paren(_)
            | ast::Expr::Prefix(_)
            | ast::Expr::Bin(_) => None,
        };
        let id = enum_tok.and_then(|t| {
            let upper = show_bytes(self.text(t.span)).to_ascii_uppercase();
            self.enum_named(&upper)
        });
        let Some(id) = id else {
            if collections {
                return self.for_each_items(h, source);
            }
            let enum_tok = self.need(enum_tok, span)?;
            let shown = show_bytes(self.text(enum_tok.span));
            // A string variable's name, found without making the variable (spec `language/unicode-strings`, "FOR
            // EACH over a string where the feature is off").
            let (name, suffix) = self.split_var_name(enum_tok)?;
            if self.var_key(name, suffix).1.is_string() {
                return Err(self.error(
                    enum_tok.span,
                    format!(
                        "`{shown}` is a string: a `FOR EACH` over a string's characters is a language extension, \
                         which `$EXTENSIONS:COLLECTIONS` turns on"
                    ),
                ));
            }
            return Err(self.error(
                enum_tok.span,
                format!("`{shown}` is no enum: `FOR EACH` loops over an enum's members"),
            ));
        };
        let enum_tok = enum_tok.expect("an enum's name");
        self.stmt.names.push((SymbolKind::Enum(id), enum_tok.span));
        let (var, t, ty) = self.each_var(h)?;
        let place = self.each_place(var, t, ty)?;
        if ty != Ty::Enum(id) {
            let shown = show_bytes(self.text(t.span));
            let enum_name = self.prog.enum_of(id).name.clone();
            let ty = self.prog.a_type_name(ty);
            return Err(self.error(
                t.span,
                format!("`{shown}` is {ty}: the variable of `FOR EACH … IN {enum_name}` is declared `AS {enum_name}`"),
            ));
        }
        Ok(((place, t), EachOver::Enum(id)))
    }

    /// The loop variable of a `FOR EACH`: a variable or a member, with its name token and its type. `None` where the
    /// line declares it: [`Self::each_place`] makes it when what stands after `IN` is read.
    fn each_var(&mut self, h: ast::ForEachHeader) -> R<(Option<Place>, Tok, Ty)> {
        let span = h.node().span();
        let t = self.need(h.var().and_then(|v| v.name()), span)?;
        if let Some(a) = h.as_clause() {
            return Ok((None, t, self.loop_var_type(t, "FOR EACH", a)?));
        }
        let (name, suffix) = self.split_var_name(t)?;
        let place = match self.dotted(t, &name, suffix)? {
            Some(place) => place,
            None => Place::Var(self.variable(t, name, suffix)?),
        };
        if let Place::Var(v) = place {
            self.stmt.names.push((SymbolKind::Var(v), t.span));
        }
        let ty = self.prog.place_ty(&place);
        Ok((Some(place), t, ty))
    }

    /// The variable of [`Self::each_var`], declared here where the line declares it.
    fn each_place(&mut self, var: Option<Place>, t: Tok, ty: Ty) -> R<Place> {
        match var {
            Some(place) => Ok(place),
            None => self.declare_counter(t, ty, true),
        }
    }

    /// `FOR EACH n IN names` over a list's items, or over a map's keys (spec `language/collections`, "FOR EACH over
    /// a list or a map"; design D9 of `lists-and-maps`). The list is copied once into a hidden list, which the
    /// loop reads by a hidden counter: so a FUNCTION after `IN` is called once, and what the body does to the list
    /// does not change the loop. A map gives the hidden list its `Keys`.
    fn for_each_items(&mut self, h: ast::ForEachHeader, source: ast::Expr) -> R<((Place, Tok), EachOver)> {
        let (var, t, var_ty) = self.each_var(h)?;
        let value = self.each_source(source, var_ty);
        // Declared also when the source failed, as a `FOR` counter is.
        let var = self.each_place(var, t, var_ty)?;
        let value = value?;
        if value.ty == Ty::Str {
            return self.for_each_chars(var, t, value);
        }
        let span = value.span;
        let storage = match self.cur {
            Some(p) => self.local_storage(p),
            None => crate::Storage::Main,
        };
        // A map's keys; a map that is no place (a FUNCTION's result) is held first.
        let mut prelude = Vec::new();
        let what = if matches!(value.ty, Ty::Map(_)) {
            "keys"
        } else {
            "items"
        };
        let (list, item) = match value.ty {
            Ty::List(id) => {
                let item = self.prog.lists[id.0 as usize];
                (value, item)
            }
            Ty::Map(id) => {
                let place = if let ExprKind::Load(place) = value.kind {
                    place
                } else {
                    let held = self.new_var(format!("0EACH{}", self.prog.vars.len()), value.ty, storage);
                    prelude.push(StmtKind::Assign {
                        place: Place::Var(held),
                        value,
                    });
                    Place::Var(held)
                };
                let key = self.prog.maps[id.0 as usize].0;
                let ty = Ty::List(self.intern_list(key));
                let keys = Expr {
                    span,
                    ty,
                    qb: ty,
                    kind: ExprKind::CollOp {
                        place: Box::new(place),
                        op: crate::CollOp::Keys,
                        args: Vec::new(),
                    },
                };
                (keys, key)
            }
            crate::numeric_types!() | Ty::Str | Ty::FixedStr(_) | Ty::Enum(_) | Ty::User(_) | crate::ref_types!() => {
                unreachable!("a list or a map after `IN`")
            }
        };
        let (var_shown, source_shown) = (show_bytes(self.text(t.span)), show_bytes(self.text(span)));
        // A record, an enum, a list, a map and a reference take only their own type; numbers and strings convert as
        // a store does.
        let exact = |t: Ty| matches!(t, Ty::User(_) | Ty::Enum(_) | Ty::List(_) | Ty::Map(_) | Ty::Ref { .. });
        let compatible = if exact(item) || exact(var_ty) {
            item.fits(var_ty)
        } else {
            item.is_string() == var_ty.is_string()
        };
        if !compatible {
            let msg = format!(
                "`{var_shown}` is {}, and the {what} of `{source_shown}` are `{}`: the variable of `FOR EACH` takes \
                 each one",
                self.prog.a_type_name(var_ty),
                self.prog.type_name(item)
            );
            return Err(self.error(t.span, msg));
        }
        let hidden = self.new_var(format!("0EACH{}", self.prog.vars.len()), list.ty, storage);
        prelude.push(StmtKind::Assign {
            place: Place::Var(hidden),
            value: list,
        });
        let counter = self.new_var(format!("0EACH{}", self.prog.vars.len()), Ty::I32, storage);
        let index = Expr {
            span,
            ty: Ty::I32,
            qb: Ty::I32,
            kind: ExprKind::Load(Place::Var(counter)),
        };
        let item_place = Place::Item {
            base: Box::new(Place::Var(hidden)),
            key: Box::new(self.convert_exact(index, Ty::I64)),
        };
        let first = match item {
            Ty::User(_) => StmtKind::CopyWhole {
                from: item_place,
                to: var.clone(),
            },
            crate::numeric_types!()
            | Ty::Str
            | Ty::FixedStr(_)
            | Ty::Enum(_)
            | crate::collection_types!()
            | crate::ref_types!() => {
                let load = Expr {
                    span,
                    ty: item,
                    qb: item,
                    kind: ExprKind::Load(item_place),
                };
                let value = if exact(item) { load } else { self.store(load, var_ty)? };
                StmtKind::Assign {
                    place: var.clone(),
                    value,
                }
            }
        };
        Ok((
            (var, t),
            EachOver::Items {
                prelude,
                hidden,
                counter,
                first: Box::new(first),
            },
        ))
    }

    /// `FOR EACH c IN s$` over a string's characters (spec `language/unicode-strings`, "FOR EACH over a string's
    /// characters"; OpenSpec change `utf8-strings`, design D4). The string `text` is copied once into a hidden
    /// string, which the loop reads at a hidden byte position: so a FUNCTION after `IN` is called once, and what the
    /// body does to the string does not change the loop. The variable is a number that holds every code point.
    fn for_each_chars(&mut self, var: Place, t: Tok, text: Expr) -> R<((Place, Tok), EachOver)> {
        let span = text.span;
        let var_ty = self.prog.place_ty(&var);
        if !matches!(
            var_ty,
            Ty::I32 | Ty::U32 | Ty::I64 | Ty::U64 | Ty::F32 | Ty::F64 | Ty::F80
        ) {
            let shown = show_bytes(self.text(t.span));
            let ty = self.prog.a_type_name(var_ty);
            let msg = if var_ty.is_string() {
                format!(
                    "`{shown}` is {ty}: the variable of a `FOR EACH` over a string holds each character's code point, \
                     a number; `Text.Char$` gives the character of a code point"
                )
            } else {
                format!(
                    "`{shown}` is {ty}: the variable of a `FOR EACH` over a string holds each character's code point, \
                     which needs a `LONG` or a larger type"
                )
            };
            return Err(self.error(t.span, msg));
        }
        let storage = match self.cur {
            Some(p) => self.local_storage(p),
            None => crate::Storage::Main,
        };
        let hidden = self.new_var(format!("0EACH{}", self.prog.vars.len()), Ty::Str, storage);
        let pos = self.new_var(format!("0EACH{}", self.prog.vars.len()), Ty::I32, storage);
        let counter = self.new_var(format!("0EACH{}", self.prog.vars.len()), Ty::I32, storage);
        let i32_of = |kind| Expr {
            span,
            ty: Ty::I32,
            qb: Ty::I32,
            kind,
        };
        let op = |op| {
            i32_of(ExprKind::Text {
                op,
                text: Box::new(Expr {
                    span,
                    ty: Ty::Str,
                    qb: Ty::Str,
                    kind: ExprKind::Load(Place::Var(hidden)),
                }),
                at: Some(Box::new(i32_of(ExprKind::Load(Place::Var(pos))))),
            })
        };
        let prelude = vec![
            StmtKind::Assign {
                place: Place::Var(hidden),
                value: text,
            },
            StmtKind::Assign {
                place: Place::Var(pos),
                value: i32_of(ExprKind::Int(1)),
            },
        ];
        let code = self.store(op(crate::TextOp::Code), var_ty)?;
        let next = i32_of(ExprKind::Binary {
            op: BinOp::Add,
            checked: false,
            lhs: Box::new(i32_of(ExprKind::Load(Place::Var(pos)))),
            rhs: Box::new(op(crate::TextOp::Length)),
        });
        let first = vec![
            StmtKind::Assign {
                place: var.clone(),
                value: code,
            },
            StmtKind::Assign {
                place: Place::Var(pos),
                value: next,
            },
        ];
        Ok((
            (var, t),
            EachOver::Chars {
                prelude,
                hidden,
                counter,
                first,
            },
        ))
    }

    /// The list or map after `IN` of a `FOR EACH` whose variable is of type `var_ty`: a place, `Keys` or `Values`, or
    /// a literal, which is a list of `var_ty`. Anything else is the error that says what `FOR EACH` loops over.
    fn each_source(&mut self, node: ast::Expr, var_ty: Ty) -> R<Expr> {
        let span = node.node().span();
        let inner = super::whole::without_parens(node);
        if let ast::Expr::List(_) = inner {
            let ty = Ty::List(self.intern_list(var_ty));
            return self.coll_value(node, ty);
        }
        if let Some(e) = self.keys_or_values(inner)? {
            return Ok(Expr { span, ..e });
        }
        let shown = show_bytes(self.text(span));
        if self.whole_array(inner).is_some() {
            let name = shown.trim_end_matches("()");
            let msg = format!(
                "`{shown}` is an array: `FOR EACH` loops over an enum's members, a list's items, a map's keys or a \
                 string's characters, and `FOR i = LBOUND({name}) TO UBOUND({name})` over an array"
            );
            return Err(self.error(span, msg));
        }
        let ty = match self.whole_place(inner)? {
            Some(place) => match self.prog.place_ty(&place) {
                ty @ crate::collection_types!() => {
                    return Ok(Expr {
                        span,
                        ty,
                        qb: ty,
                        kind: ExprKind::Load(place),
                    });
                }
                ty @ (Ty::Str | Ty::FixedStr(_)) => {
                    let e = Expr {
                        span,
                        ty,
                        qb: ty,
                        kind: ExprKind::Load(place),
                    };
                    return self.store(e, Ty::Str);
                }
                ty @ (crate::numeric_types!() | Ty::Enum(_) | Ty::User(_) | crate::ref_types!()) => ty,
            },
            None => {
                // A FUNCTION's list or map result (design D10 of `lists-and-maps`), or any string expression.
                let e = self.value_or_result(inner)?;
                if let crate::collection_types!() = e.ty {
                    return Ok(Expr { span, ..e });
                }
                if e.ty.is_string() {
                    let e = Expr { span, ..e };
                    return self.store(e, Ty::Str);
                }
                e.ty
            }
        };
        let msg = format!(
            "`{shown}` is {}: `FOR EACH` loops over an enum's members, a list's items, a map's keys or a string's \
             characters",
            self.prog.a_type_name(ty)
        );
        Err(self.error(span, msg))
    }

    /// `FOR var = start TO end [STEP step]`: the variable (and its name token), the type the loop counts in, and
    /// the three values converted to it; in the edition `next` as [`StmtKind::For`] says.
    #[expect(clippy::type_complexity, reason = "one use; the parts of `StmtKind::For`")]
    fn for_header(&mut self, h: ast::ForHeader) -> R<((Place, Tok), Ty, Expr, Expr, Option<Expr>)> {
        let span = h.node().span();
        let name = self.need(h.var().and_then(|v| v.name()), span)?;
        // A counter the line declares is made after the three values are read, so that its name in one of them
        // is a variable already there, which the declaration refuses (design 8 of `declare-with-value`).
        let (var, ty) = match h.as_clause() {
            Some(a) => (None, self.counter_type(name, h.var_args(), a)?),
            None => {
                let var = self.for_var(name, h.var_args())?;
                let ty = self.prog.place_ty(&var);
                (Some(var), ty)
            }
        };
        let next = self.next_numbers(span);
        let temp = if next && ty.is_int() { ty } else { for_temp(ty) };
        let value = |c: &mut Self, e: Option<ast::Expr>| -> R<Expr> {
            let node = c.need(e, span)?;
            let e = c.expr(node)?;
            if e.ty == Ty::Str {
                // Measured: "Illegal string-number conversion" (`v17_c_err_for_string_limit`).
                return Err(c.error(e.span, "a `FOR` start, limit or step must be a number, not a string"));
            }
            Ok(e)
        };
        let values = (|c: &mut Self| -> R<(Expr, Expr, Option<Expr>)> {
            let start = value(c, h.start())?;
            let end = value(c, h.end())?;
            let step = match h.step() {
                Some(s) => Some(value(c, Some(s))?),
                None => None,
            };
            if next {
                let by = if temp.is_int() { Ty::I64 } else { temp };
                let start = c.for_value(start, temp);
                let end = c.for_limit(end, temp);
                return Ok((start, end, step.map(|s| c.for_value(s, by))));
            }
            let step = match step {
                Some(s) => Some(c.store(s, temp)?),
                None => None,
            };
            Ok((c.store(start, temp)?, c.store(end, temp)?, step))
        })(self);
        // Declared even when a value failed, so that the body's uses of the counter are not errors of their own
        // (the statement's first error is the one shown).
        let var = match var {
            Some(var) => var,
            None => self.declare_counter(name, ty, false)?,
        };
        let (start, end, step) = values?;
        Ok(((var, name), temp, start, end, step))
    }

    /// The type of a counter its `FOR` line declares (`FOR i AS INTEGER = …`): one a `FOR` counter may have, on a
    /// plain name with no suffix, no dot and no indexes (spec `language/control-flow`, "A FOR line that declares
    /// its counter").
    fn counter_type(&mut self, t: Tok, args: Option<ast::ArgList>, a: ast::AsClause) -> R<Ty> {
        let shown = show_bytes(self.text(t.span));
        if let Some(args) = args {
            let msg = format!("a counter declared in its `FOR` line is a plain variable, not `{shown}(…)`");
            return Err(self.error(args.node().span(), msg));
        }
        let ty = self.loop_var_type(t, "FOR", a)?;
        // The types a plain `FOR` variable may have, below.
        let refused = !matches!(ty, crate::numeric_value_types!());
        if refused {
            let msg = format!(
                "a `FOR` counter is a number: `{}` cannot be its type",
                self.prog.type_name(ty)
            );
            return Err(self.error(a.node().span(), msg));
        }
        Ok(ty)
    }

    /// The type of the variable that the line of a loop (`word`: `FOR` or `FOR EACH`) declares, whose name is a plain
    /// one.
    fn loop_var_type(&mut self, t: Tok, word: &str, a: ast::AsClause) -> R<Ty> {
        let what = if word == "FOR" { "counter" } else { "variable" };
        let shown = show_bytes(self.text(t.span));
        let (name, suffix) = self.split_name(t)?;
        if suffix.is_some() {
            let msg = format!("a {what} declared with `AS` takes no type suffix: `{shown}`");
            return Err(self.error(t.span, msg));
        }
        if name.contains('.') {
            let msg = format!("a {what} declared in its `{word}` line has a name without a dot, not `{shown}`");
            return Err(self.error(t.span, msg));
        }
        self.type_of(a)
    }

    /// The variable of a counter its `FOR` line declares, or of a `FOR EACH` line (`each`), put in the scope until the
    /// loop's `NEXT` ([`Self::for_block`] takes it out). Refused where the name is already a variable, a parameter, a constant or a procedure's
    /// (spec `language/control-flow`, "Names a declared FOR counter cannot take"). Each loop has a variable of its
    /// own; a later one of a name and type an earlier loop here declared is numbered after it
    /// ([`crate::Var::instance`]), which keeps their C++ names apart.
    fn declare_counter(&mut self, t: Tok, ty: Ty, each: bool) -> R<Place> {
        let shown = show_bytes(self.text(t.span));
        let (name, _) = self.split_name(t)?;
        if self.name_is_a_variable(&name) {
            let msg = if each {
                format!(
                    "`{shown}` is already a variable here: a `FOR EACH` line declares a new name, so drop `AS` to use it"
                )
            } else {
                format!(
                    "`{shown}` is already a variable here: a `FOR` line declares a new name, so drop `AS` to count in it"
                )
            };
            return Err(self.error(t.span, msg));
        }
        if self.procs_by_name.contains_key(&name)
            || self.visible_const(&name).is_some()
            || qb64rust_builtins::auto_constant(name.as_bytes()).is_some()
        {
            return Err(self.in_use(t));
        }
        self.record_name_taken(t, &name, ty)?;
        let key = (name.clone(), ty);
        let storage = match self.cur {
            Some(p) => self.local_storage(p),
            None => crate::Storage::Main,
        };
        let var = self.new_var(name.clone(), ty, storage);
        self.number_instance(var, true);
        let line = self.line(t.span);
        let scope = self.scope();
        scope.vars.insert(key, var);
        scope.plain.insert(name.clone(), ty);
        scope.loops.push(LoopCounter { name, ty, line, each });
        self.stmt.names.push((SymbolKind::Var(var), t.span));
        Ok(Place::Var(var))
    }

    /// The `FOR` variable: a numeric scalar variable (measured, `v17_c_err_for_*`, `v17_c_for_array`), or a
    /// numeric member of a `TYPE` variable reached through members (design D8 of `m4-memory-records`; measured,
    /// `v17_c_for_type_member`, `v56_f1`, `f4`). Its indexes, when written (`FOR r.m(i) = …`), are those of an
    /// element of a member array, which the old compiler finds again at every pass, the indexes evaluated at each
    /// use (`v56_f3`, `v60_c1`–`c6`; design D4 of `m4-left-marked`); of anything else they are an error
    /// (`v17_c_for_array`).
    fn for_var(&mut self, t: Tok, args: Option<ast::ArgList>) -> R<Place> {
        let shown = show_bytes(self.text(t.span));
        let (name, suffix) = self.split_name(t)?;
        if let Some(args) = args {
            if name.contains('.')
                && let Some(place) = self.dotted_any(t, &name, suffix)?
                && let Place::Member { base, member } = &place
                && self.prog.member(self.prog.place_ty(base), *member).is_array()
            {
                let span = args.node().span();
                if self.prog.member(self.prog.place_ty(base), *member).dynamic {
                    // Not measured.
                    let msg = format!("an element of the dynamic member array `{shown}` as a `FOR` variable");
                    return Err(self.unsupported(span, msg));
                }
                // An element of a member array: its place, which the loop names again at each use, so its indexes
                // are evaluated there (measured, `verification\v56_f3`, `v60_c1`–`c6`; design D4 of
                // `m4-left-marked`).
                let element = self.member_element(place, Some(Some(args)), span, t)?;
                return match self.prog.place_ty(&element) {
                    crate::numeric_value_types!() => Ok(element),
                    Ty::Str | Ty::FixedStr(_) => Err(self.error(
                        t.span,
                        format!("the `FOR` variable `{shown}` must be a number, not a string"),
                    )),
                    Ty::Bit { .. } | Ty::User(_) => {
                        let msg = format!("an element of the member array `{shown}` of this type as a `FOR` variable");
                        Err(self.unsupported(span, msg))
                    }
                    Ty::Enum(_) => Err(self.error(t.span, enum_for_variable(&shown))),
                    crate::collection_types!() => Err(self.error(t.span, coll_for_variable(&shown))),
                    crate::ref_types!() => Err(self.error(t.span, ref_for_variable(&shown))),
                };
            }
            return Err(self.error(args.node().span(), "a `FOR` variable cannot be an array element"));
        }
        if name.contains('.')
            && let Some(place) = self.dotted(t, &name, suffix)?
        {
            return match self.prog.place_ty(&place) {
                crate::numeric_value_types!() => Ok(place),
                Ty::Str | Ty::FixedStr(_) => {
                    // Measured: "Unsupported variable used in FOR statement" (`verification\v56_x13`).
                    Err(self.error(
                        t.span,
                        format!("the `FOR` variable `{shown}` must be a number, not a string"),
                    ))
                }
                Ty::Bit { .. } | Ty::User(_) => {
                    let msg = format!("the member `{shown}` of a `TYPE` as a `FOR` variable");
                    Err(self.unsupported(t.span, msg))
                }
                Ty::Enum(_) => Err(self.error(t.span, enum_for_variable(&shown))),
                crate::collection_types!() => Err(self.error(t.span, coll_for_variable(&shown))),
                crate::ref_types!() => Err(self.error(t.span, ref_for_variable(&shown))),
            };
        }
        if self.procs_by_name.contains_key(&name) {
            return Err(self.unsupported(
                t.span,
                format!("the name of a SUB or FUNCTION as a `FOR` variable: `{shown}`"),
            ));
        }
        // A constant of the auto-included file is one whether the program named it before or not.
        if self.visible_const(&name).is_some() || qb64rust_builtins::auto_constant(name.as_bytes()).is_some() {
            return Err(self.error(t.span, format!("the constant `{shown}` cannot be a `FOR` variable")));
        }
        let var = self.variable(t, name, suffix)?;
        if let Ty::User(_) = self.prog.var(var).ty {
            return Err(self.unsupported(t.span, format!("the `TYPE` variable `{shown}` as a `FOR` variable")));
        }
        if let Ty::Enum(_) = self.prog.var(var).ty {
            return Err(self.error(t.span, enum_for_variable(&shown)));
        }
        if let crate::collection_types!() = self.prog.var(var).ty {
            return Err(self.error(t.span, coll_for_variable(&shown)));
        }
        if let crate::ref_types!() = self.prog.var(var).ty {
            return Err(self.error(t.span, ref_for_variable(&shown)));
        }
        if self.prog.var(var).ty.is_string() {
            return Err(self.error(
                t.span,
                format!("the `FOR` variable `{shown}` must be a number, not a string"),
            ));
        }
        if let Ty::Bit { .. } = self.prog.var(var).ty {
            // Measured: "Unsupported variable used in FOR statement" (`verification\v21_x29`, `x30`).
            return Err(self.error(
                t.span,
                format!("the `_BIT` variable `{shown}` cannot be a `FOR` variable"),
            ));
        }
        Ok(Place::Var(var))
    }

    /// A variable named by `NEXT` for the loop of `var` (named at `for_name`): the same variable, by name and type
    /// (measured: `NEXT i!` closes `FOR i`, `NEXT i` does not close `FOR i%`). It is looked up, never created. A
    /// member is named as the `FOR` names it (`NEXT r.v`, `verification\v56_f1`).
    fn next_var(&mut self, next: ast::NameRef, var: &Place, for_name: Tok) -> R<()> {
        let t = self.need(next.name(), next.node().span())?;
        let (name, suffix) = self.split_name(t)?;
        if let Place::Var(var) = *var {
            if self.lookup_var(name, suffix) == Some(var) {
                self.stmt.names.push((SymbolKind::Var(var), t.span));
                return Ok(());
            }
        } else if (name, suffix) == self.split_name(for_name)? {
            return Ok(());
        }
        let msg = format!(
            "`NEXT {}` does not close `FOR {}`",
            show_bytes(self.text(t.span)),
            show_bytes(self.text(for_name.span))
        );
        Err(self.error(t.span, msg))
    }

    fn do_block(&mut self, b: ast::DoBlock<'a>, cur: &mut Cursor<'a, '_>, skips: &Skips) {
        let header = b.header();
        let top = self.header(header.map(|h| h.node()), skips, |c| {
            let h = header.expect("checked");
            c.loop_test(h.cond_word(), h.condition(), h.node().span(), TestAt::Top)
        });
        let (body, end) = self.block_body((b.node(), "DO"), cur, skips);
        let end = match end {
            Some(Event::Close(Some(n), _)) => ast::LoopStmt::cast(n),
            _ => None,
        };
        self.loop_test_of = Some(self.line(first_token_span(b.node())));
        let (bottom, allocs) = self.part_header(end.map(|e| e.node()), skips, |c| {
            let e = end.expect("checked");
            c.loop_test(e.cond_word(), e.condition(), e.node().span(), TestAt::Bottom)
        });
        self.loop_test_of = None;
        let bottom = bottom.map(|t| t.map(|t| LoopTest { allocs, ..t }));
        let end_at = end.map(|e| first_token_span(e.node()));
        let end_line = end_at.map_or(0, |s| self.line(s));
        if let (Some(top), Some(bottom)) = (top, bottom) {
            // The parser reports a condition at both ends.
            let test = top.or(bottom);
            let kind = StmtKind::Do {
                test,
                body,
                end_line,
                end_at,
            };
            self.push(b.node(), kind);
        }
    }

    /// The condition after `DO` or `LOOP`, if there is one.
    fn loop_test(
        &mut self,
        word: Option<Tok>,
        cond: Option<ast::Expr>,
        span: qb64rust_base::Span,
        at: TestAt,
    ) -> R<Option<LoopTest>> {
        let Some(word) = word else {
            return Ok(None);
        };
        let until = self.word(word) == "UNTIL";
        let what = if at == TestAt::Top { "DO" } else { "LOOP" };
        let cond = self.condition(cond, span, what)?;
        Ok(Some(LoopTest {
            at,
            until,
            cond,
            allocs: Vec::new(),
        }))
    }

    fn while_block(&mut self, b: ast::WhileBlock<'a>, cur: &mut Cursor<'a, '_>, skips: &Skips) {
        let header = b.header();
        let cond = self.header(header.map(|h| h.node()), skips, |c| {
            let h = header.expect("checked");
            c.condition(h.condition(), h.node().span(), "WHILE")
        });
        let (body, end) = self.block_body((b.node(), "WHILE"), cur, skips);
        let end_at = match end {
            Some(Event::Close(Some(n), _)) => Some(first_token_span(n)),
            _ => None,
        };
        let end_line = end_at.map_or(0, |s| self.line(s));
        if let Some(cond) = cond {
            let kind = StmtKind::While {
                cond,
                body,
                end_line,
                end_at,
            };
            self.push(b.node(), kind);
        }
    }

    /// `TRY` … `CATCH` … `FINALLY` … `END TRY` (spec `language/try-blocks`). `SUB _GL` runs on a thread of its
    /// own while the main program runs, and both have the one pending error, so a block there could take the main
    /// program's (design D4 of `try-catch`).
    fn try_block(&mut self, node: Node<'a>, cur: &mut Cursor<'a, '_>, skips: &Skips) {
        self.stmt.stmt_error = false;
        if self
            .cur
            .is_some_and(|p| self.prog.proc(p).name.eq_ignore_ascii_case("_GL"))
        {
            let msg = "`SUB _GL` cannot hold a `TRY` block: it runs beside the main program, and an error of one could \
                       reach the other's `CATCH`";
            let _ = self.error(first_token_span(node), msg);
        }
        self.try_depth += 1;
        let resumes = self.resumes.len();
        let (body, mut event) = self.block_body((node, "TRY"), cur, skips);
        let (mut catch, mut finally) = (None, None);
        while let Some(Event::Branch(part)) = event {
            let line = self.line(first_token_span(part));
            let is_finally = ast::FinallyPart::cast(part).is_some();
            if is_finally {
                self.around.push(Around::Finally(line));
            }
            let stmts;
            let word = if is_finally { "FINALLY" } else { "CATCH" };
            (stmts, event) = self.block_body((part, word), cur, skips);
            if is_finally {
                self.around.pop();
            }
            let slot = if is_finally { &mut finally } else { &mut catch };
            *slot = Some(TryPart { stmts, line });
        }
        self.try_depth -= 1;
        if finally.is_some() {
            for span in self.resumes.split_off(resumes) {
                self.stmt.stmt_error = false;
                let msg = "`RESUME` cannot stand in a `TRY` block with a `FINALLY` part, which it would skip: write it \
                           after `END TRY`";
                let _ = self.error(span, msg);
            }
        }
        if self.try_depth == 0 {
            self.resumes.clear();
        }
        let end_line = match event {
            Some(Event::Close(Some(e), _)) => self.line(first_token_span(e)),
            _ => 0,
        };
        // One with neither part is a parse error.
        if catch.is_some() || finally.is_some() {
            let kind = StmtKind::Try {
                body,
                catch,
                finally,
                end_line,
            };
            self.push(node, kind);
        }
    }

    /// `SELECT CASE` / `SELECT EVERYCASE` (design D7 of `m2-core-builtins`). The header and each `CASE` are checked
    /// as statements of their own; the items of a `CASE` can be typed only when the selector could.
    fn select_block(&mut self, b: ast::SelectBlock<'a>, cur: &mut Cursor<'a, '_>, skips: &Skips) {
        let header = b.header();
        let head = self.header(header.map(|h| h.node()), skips, |c| {
            c.select_header(header.expect("checked by `header`"))
        });
        // Statements before the first `CASE` are parse errors; checked for recovery only.
        let (_, mut end) = self.block_body((b.node(), "SELECT"), cur, skips);
        let mut cases = Some(Vec::new());
        let mut else_ = None;
        while let Some(Event::Branch(n)) = end {
            let h = ast::CaseClause::cast(n).and_then(|c| c.header());
            if else_.is_some() {
                // Measured: "Expected END SELECT" (`verification\v20_x31_case_after_else`); also a second `CASE ELSE`.
                self.header(h.map(|h| h.node()), skips, |c| -> R<()> {
                    let at = first_token_span(h.expect("checked by `header`").node());
                    Err(c.error(at, "a `CASE` after `CASE ELSE` (`CASE ELSE` comes last)"))
                });
                end = self.block_body((n, "CASE"), cur, skips).1;
                cases = None;
                continue;
            }
            let line = h.map_or(0, |h| self.line(first_token_span(h.node())));
            let is_else = h.and_then(|h| h.else_word()).is_some();
            let (items, allocs) = match (&head, is_else) {
                (_, true) => (None, Vec::new()),
                (Some((selector, _, _)), false) => self.part_header(h.map(|h| h.node()), skips, |c| {
                    c.case_items(h.expect("checked by `header`"), selector)
                }),
                (None, false) => (None, Vec::new()),
            };
            let (body, next) = self.block_body((n, "CASE"), cur, skips);
            end = next;
            match (is_else, items, &mut cases) {
                (true, _, _) => else_ = Some(body),
                (false, Some(items), Some(list)) => list.push(Case {
                    items,
                    body,
                    line,
                    allocs,
                }),
                (false, _, _) => cases = None,
            }
        }
        let end_line = match end {
            Some(Event::Close(Some(e), _)) => self.line(first_token_span(e)),
            _ => 0,
        };
        // The old compiler's warning at the `END SELECT` of a `SELECT` with no `CASE` at all (`qb64pe.bas` 6923;
        // measured, `verification\v68_e1_select_empty`). A statement before the first `CASE` is an error.
        if let (Some(Event::Close(Some(e), _)), Some(list)) = (end, &cases)
            && list.is_empty()
            && else_.is_none()
        {
            let at = first_token_span(e);
            let code = crate::lints::EMPTY_SELECT;
            self.prog
                .qb64pe_warnings
                .push((at, code, "Empty SELECT CASE block".to_string()));
        }
        if let (Some((selector, copied, every)), Some(cases)) = (head, cases) {
            if let Ty::Enum(id) = selector.qb {
                self.prog.enum_selects.push((b.node().span(), id));
                if else_.is_none() && self.enum_cases_cover(id, &selector, &cases).is_err() {
                    return;
                }
            }
            let selector = Expr {
                qb: selector.ty,
                ..selector
            };
            let kind = StmtKind::Select {
                selector,
                copied,
                every,
                cases,
                else_,
                end_line,
            };
            self.push(b.node(), kind);
        }
    }

    /// A `SELECT CASE` over the enum `id` with no `CASE ELSE` names every member in its `CASE`s (spec
    /// `language/enums`, "A SELECT CASE over an enum names every member"): each member's value matches an item that
    /// is a constant. An item that is no constant asks for `CASE ELSE`; the members no item matches are named. The
    /// error is at the selector.
    fn enum_cases_cover(&mut self, id: crate::EnumId, selector: &Expr, cases: &[Case]) -> R<()> {
        let value = |e: &Expr| if let ExprKind::Int(v) = e.kind { Some(v) } else { None };
        let mut tests: Vec<Box<dyn Fn(i64) -> bool>> = Vec::new();
        for item in cases.iter().flat_map(|c| &c.items) {
            match item {
                CaseItem::Is(op, e) => {
                    let Some(k) = value(e) else {
                        return Err(self.enum_case_else(selector, id, None));
                    };
                    let op = *op;
                    tests.push(Box::new(move |v| match op {
                        BinOp::Eq => v == k,
                        BinOp::Ne => v != k,
                        BinOp::Lt => v < k,
                        BinOp::Gt => v > k,
                        BinOp::Le => v <= k,
                        BinOp::Ge => v >= k,
                        BinOp::Add
                        | BinOp::Sub
                        | BinOp::Mul
                        | BinOp::Div
                        | BinOp::And
                        | BinOp::Or
                        | BinOp::Xor
                        | BinOp::Eqv
                        | BinOp::Imp
                        | BinOp::AndAlso
                        | BinOp::OrElse
                        | BinOp::IDiv
                        | BinOp::Mod
                        | BinOp::Pow => unreachable!("a `CASE IS` is one of the six comparisons"),
                    }));
                }
                CaseItem::Range(lo, hi) => {
                    let (Some(lo), Some(hi)) = (value(lo), value(hi)) else {
                        return Err(self.enum_case_else(selector, id, None));
                    };
                    tests.push(Box::new(move |v| lo <= v && v <= hi));
                }
            }
        }
        let e = self.prog.enum_of(id);
        let missed: Vec<String> = e
            .members
            .iter()
            .filter(|m| !tests.iter().any(|t| t(i64::from(m.value))))
            .map(|m| format!("`{}.{}`", e.name, m.name))
            .collect();
        if missed.is_empty() {
            return Ok(());
        }
        Err(self.enum_case_else(selector, id, Some(missed)))
    }

    /// The error of [`Self::enum_cases_cover`]: the members missed, or (`None`) an item that is no constant.
    fn enum_case_else(&mut self, selector: &Expr, id: crate::EnumId, missed: Option<Vec<String>>) -> super::Failed {
        let name = self.prog.enum_of(id).name.clone();
        let msg = match missed {
            Some(m) => format!(
                "this `SELECT CASE` over the enum `{name}` has no `CASE ELSE` and no `CASE` for {}",
                m.join(", ")
            ),
            None => format!(
                "this `SELECT CASE` over the enum `{name}` has a `CASE` that is no constant, so it needs `CASE ELSE`"
            ),
        };
        self.stmt.stmt_error = false;
        self.error(selector.span, msg)
    }

    /// `SELECT CASE e` / `SELECT EVERYCASE e`: the selector, whether it is copied, and `EVERYCASE`. A plain scalar
    /// variable is read at each test; anything else is copied once into a variable of the old compiler's type for
    /// it (`qb64pe.bas` 6831–6884: a string, `int64`, `int32` for narrower integers, the float type it believes).
    ///
    /// In the edition `next` a variable is copied too, and the copy has the type the selector is computed in, so that a
    /// `CASE` compares as `=` does (OpenSpec change `next-evaluation-order`, design D6). The lowering leaves out the copy of
    /// a variable that nothing can change between two tests.
    fn select_header(&mut self, h: ast::SelectHeader) -> R<(Expr, bool, bool)> {
        let span = h.node().span();
        let every = h.kind_word().is_some_and(|w| self.word(w) == "EVERYCASE");
        let node = self.need(h.selector(), span)?;
        // A selector of an enum keeps its enum for its `CASE`s (`case_value`, `enum_cases_cover`).
        let e = self.expr_or_enum(node)?;
        let next = self.settings.next_forms;
        if !next && matches!(e.kind, ExprKind::Load(Place::Var(_))) {
            return Ok((e, false, every));
        }
        // Measured (`v21_d_select`, C++): signed up to 32 bits `int32`, unsigned up to 32 `uint32`, the 64-bit types
        // and `_OFFSET` themselves (`ptrszint` is `int64`), a `_BIT * n` as its storage.
        let copy = match e.qb.storage() {
            // An enum's value is copied as it is; it is a `LONG` after the lowering.
            Ty::Str | Ty::Enum(_) => return Ok((e, true, every)),
            crate::numeric_types!() if next => return Ok((self.used(e), true, every)),
            Ty::I8 | Ty::I16 | Ty::I32 => Ty::I32,
            Ty::U8 | Ty::U16 | Ty::U32 => Ty::U32,
            Ty::Off => Ty::I64,
            Ty::UOff => Ty::U64,
            t @ (Ty::I64 | Ty::U64 | Ty::F32 | Ty::F64 | Ty::F80) => t,
            Ty::User(_) => unreachable!("a whole `TYPE` value is no value"),
            crate::collection_types!() => unreachable!("a whole list or map is no value here (`Checker::load`)"),
            crate::ref_types!() => {
                let msg = "`SELECT CASE` needs a number or a string, not a shared record";
                return Err(self.error(e.span, msg));
            }
            crate::place_only_types!() => unreachable!("{PLACE_ONLY_UNREACHABLE}"),
            crate::Ty::Bit { .. } => unreachable!("`storage` gives no `_BIT`"),
        };
        Ok((self.convert_exact(e, copy), true, every))
    }

    /// The items of a `CASE`, each converted for its comparison with `selector` ([`CaseItem`]).
    fn case_items(&mut self, h: ast::CaseHeader, selector: &Expr) -> R<Vec<CaseItem>> {
        let mut items = Vec::new();
        for item in h.items() {
            let span = item.node().span();
            let op = match item.is_op().map(|t| t.kind) {
                None | Some(SyntaxKind::Eq) => BinOp::Eq,
                Some(SyntaxKind::Ne) => BinOp::Ne,
                Some(SyntaxKind::Lt) => BinOp::Lt,
                Some(SyntaxKind::Gt) => BinOp::Gt,
                Some(SyntaxKind::Le) => BinOp::Le,
                Some(SyntaxKind::Ge) => BinOp::Ge,
                Some(other) => unreachable!("`IS` with {other:?}"),
            };
            let low = self.need(item.value(), span)?;
            let low = self.case_value(low, selector)?;
            items.push(match item.upper() {
                Some(high) => CaseItem::Range(low, self.case_value(high, selector)?),
                None => CaseItem::Is(op, low),
            });
        }
        Ok(items)
    }

    /// A `CASE` value converted for the comparison (`qb64pe.bas` 7091–7107, 7167–7188): a string for a string
    /// selector; for an integer selector a float rounded half to even (to `_INTEGER64` for an `_INTEGER64` selector,
    /// else to LONG: measured, `CASE 2.4` matches 2), then both sides in C's common type; for a float selector the
    /// value converted to the selector's type.
    ///
    /// In the edition `next` it is converted as the operand of `selector = item` is.
    fn case_value(&mut self, node: ast::Expr, selector: &Expr) -> R<Expr> {
        if let Ty::Enum(id) = selector.qb {
            // A `CASE` of a `SELECT CASE` over an enum is a value of that enum (spec `language/enums`, "What may be
            // done with an enum value").
            let e = self.expr_or_enum(node)?;
            return self.enum_value(e, id);
        }
        let e = self.expr(node)?;
        match (selector.ty == Ty::Str, e.ty == Ty::Str) {
            (true, true) => return Ok(e),
            // Measured: "Expected string expression" / "Expected numeric expression" (`v20_x16`, `x17`, `x25`, `x26`).
            (true, false) => return Err(self.error(e.span, "a `CASE` of a string `SELECT CASE` needs a string")),
            (false, true) => return Err(self.error(e.span, "a `CASE` of a numeric `SELECT CASE` needs a number")),
            (false, false) => {}
        }
        if self.next_numbers(e.span) {
            let (l, r) = self.types_of(BinOp::Eq, selector, &e);
            let typing = super::numbers::next_typing(super::ops::Op::Bin(BinOp::Eq), l, Some(r));
            let to = typing
                .unwrap_or_else(|e| unreachable!("two numbers can be compared: {e:?}"))
                .right;
            let e = self.as_operand(e, to);
            return Ok(self.used(e));
        }
        if self.settings.next_forms {
            // As `selector = item` compares them (spec `language/control-flow`, "The comparisons of a CASE in the edition
            // next"). All six comparisons compute in one type.
            let op = super::ops::Op::Bin(BinOp::Eq);
            let typing = super::ops::op_typing(op, (selector.ty, selector.qb), Some((e.ty, e.qb)));
            let Ok(super::ops::Typed::Num(typing)) = typing else {
                unreachable!("two numbers can be compared");
            };
            return Ok(self.operand(e, &typing, typing.operands));
        }
        let s = selector.ty;
        if s.is_float() {
            return Ok(self.convert_exact(e, s));
        }
        let e = if e.ty.is_float() {
            // Rounded to a 64-bit selector's own type, to LONG for any narrower one (measured, `v21_d_select`).
            self.store(e, if s.int_bits() == Some(64) { s } else { Ty::I32 })?
        } else {
            e
        };
        // C++ compares the item as written (measured, `v21_d_select`).
        let common = super::ops::held(s, e.ty);
        Ok(self.convert_exact(e, common))
    }

    /// `EXIT FOR`, `EXIT DO`, `EXIT WHILE`, `EXIT SELECT`, `EXIT CASE` (`word`); the parser checked that such a
    /// block is open in this body (`EXIT SELECT without SELECT CASE`: measured, `verification\v30_x60`, `x63`,
    /// `x64`), and a statement between `SELECT` and its first `CASE` is its error too (`x61`).
    pub(super) fn exit_loop(&mut self, node: Node, word: &str) -> R<()> {
        let kind = match word {
            "FOR" => LoopKind::For,
            "DO" => LoopKind::Do,
            "WHILE" => LoopKind::While,
            "SELECT" | "CASE" => {
                self.leaves_finally(node.span(), &format!("EXIT {word}"), |a| a == Around::Select)?;
                self.push(node, StmtKind::ExitSelect { case: word == "CASE" });
                return Ok(());
            }
            _ => {
                let words = node.child_tokens().map(|t| self.word(t)).collect::<Vec<_>>().join(" ");
                return Err(self.unsupported(first_token_span(node), format!("`{words}`")));
            }
        };
        self.leaves_finally(node.span(), &format!("EXIT {word}"), |a| a == Around::Loop(kind))?;
        self.push(node, StmtKind::ExitLoop(kind));
        Ok(())
    }

    /// `_CONTINUE`; the parser checked that a loop is open in this body.
    pub(super) fn continue_loop(&mut self, node: Node) -> R<()> {
        self.leaves_finally(node.span(), "_CONTINUE", |a| matches!(a, Around::Loop(_)))?;
        self.push(node, StmtKind::Continue);
        Ok(())
    }

    /// A block the old compiler rejects (design D10 of `m2-parser-breadth`): one error at its first token, unless
    /// its header has a parse error; then the statements inside (the events up to its end, `cur`) are checked one
    /// by one, as everywhere else. `DEF FN` in both its forms.
    fn marked_block(&mut self, node: Node<'a>, cur: Option<&mut Cursor<'a, '_>>, skips: &Skips) {
        const DEF_FN: &str = "`DEF FN` is not available in QB64; use a FUNCTION";
        let header = match ast::DefFnBlock::cast(node) {
            Some(b) => b.header().map(|h| h.node()),
            None => Some(node),
        };
        if header.is_none_or(|h| skips.usable(h)) && !skips.past_cap(node) {
            self.stmt.stmt_error = false;
            let _ = self.error(first_token_span(node), DEF_FN);
            self.flush_names();
        }
        if let Some(cur) = cur {
            while let Some(Event::Branch(_)) = self.walk_to_end(cur, skips) {}
        }
    }
}

/// The error for a `FOR` variable that is a list or a map (spec `language/collections`).
pub(super) fn coll_for_variable(shown: &str) -> String {
    format!("the `FOR` variable `{shown}` must be a number; `FOR EACH x IN {shown}` loops over a list's items")
}

/// The error for a `FOR` variable of a shared record type (spec `language/shared-records`).
pub(super) fn ref_for_variable(shown: &str) -> String {
    format!("the `FOR` variable `{shown}` must be a number, not a shared record")
}

/// The error for a `FOR` variable of an enum (spec `language/enums`, "A loop over all members").
pub(super) fn enum_for_variable(shown: &str) -> String {
    format!(
        "the `FOR` variable `{shown}` is of an enum, which is no number; `FOR EACH {shown} IN <enum>` loops over its members"
    )
}

/// The type a `FOR` loop counts in, for a variable of type `ty` (`studies\02` §6.5, measured in task 1.1).
fn for_temp(ty: Ty) -> Ty {
    match ty {
        // Measured (`v21_d_for`, C++): signed or not, 8 bits count in INTEGER, 16 in LONG, 32 and 64 and `_OFFSET` in
        // `_INTEGER64`.
        Ty::I8 | Ty::U8 => Ty::I16,
        Ty::I16 | Ty::U16 => Ty::I32,
        Ty::I32 | Ty::U32 | Ty::I64 | Ty::U64 | Ty::Off | Ty::UOff => Ty::I64,
        Ty::F32 => Ty::F64,
        Ty::F64 | Ty::F80 => Ty::F80,
        Ty::Str => Ty::Str,
        Ty::User(_) => unreachable!("a `TYPE` variable as a `FOR` variable is rejected first"),
        Ty::Enum(_) => unreachable!("an enum variable as a `FOR` variable is rejected first"),
        crate::collection_types!() => unreachable!("a list or map as a `FOR` variable is rejected first"),
        crate::ref_types!() => unreachable!("a reference as a `FOR` variable is rejected first"),
        crate::place_only_types!() => unreachable!("{PLACE_ONLY_UNREACHABLE}"),
        crate::Ty::Bit { .. } => unreachable!("a `_BIT` variable as a `FOR` variable is rejected first"),
    }
}

/// The statements of a single-line `IF`, in both branches, in order; `None` for any other statement. The label
/// pre-pass reads them: the walk gives the `IF` as one statement.
pub(super) fn line_if_statements(node: Node) -> Option<Vec<Node>> {
    let s = ast::IfStmt::cast(node)?;
    let mut inner: Vec<Node> = s.then_branch().into_iter().flat_map(|b| b.statements()).collect();
    inner.extend(s.else_branch().into_iter().flat_map(|b| b.statements()));
    Some(inner)
}
