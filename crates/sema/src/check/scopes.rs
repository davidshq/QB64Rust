//! Where a declared name is known (OpenSpec change `next-declarations`, design D1). In the edition `next` each block
//! has a scope of its own: what a `DIM` or `STATIC` in it declares is known to the block's end. In either edition the
//! variable that a `FOR` or `FOR EACH` line declares is known in its loop. A name used below the block or loop it was
//! declared in is an error that names the block.

use super::blocks::Around;
use super::walk::{Cursor, Event};
use super::{Checker, R, Scope, Skips, first_token_span};
use crate::{SymbolKind, Ty, VarId};
use qb64rust_base::{Span, show_bytes};
use qb64rust_syntax::tree::{Node, Tok};
use std::collections::HashMap;

/// A block open in the edition `next`.
#[derive(Clone)]
pub(super) struct OpenBlock {
    /// Its first word (`FOR`, `ELSE`, `CASE`) and that word's line.
    word: &'static str,
    line: u32,
    /// What its declarations put into the tables of the [`Scope`], in order, each with the entry it replaced.
    added: Vec<Added>,
    /// As [`Scope::ended`], for the blocks and loops inside this one.
    ended: HashMap<String, Ended>,
}

/// An entry of a table of the [`Scope`], with what stood there before.
#[derive(Clone)]
enum Added {
    Var((String, Ty), Option<VarId>),
    Plain(String, Option<Ty>),
    Array((String, Ty), Option<VarId>),
    ArrayPlain(String, Option<Ty>),
}

/// What declared a name that is no longer known.
#[derive(Clone, Copy)]
pub(super) struct Ended {
    by: EndedBy,
    line: u32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum EndedBy {
    /// A `FOR` line: its counter.
    For,
    /// A `FOR EACH` line: its variable.
    ForEach,
    /// A `DIM` or `STATIC` in the block of this first word.
    Block(&'static str),
}

/// The variable declared by the line of an open loop.
#[derive(Clone)]
pub(super) struct LoopCounter {
    pub(super) name: String,
    pub(super) ty: Ty,
    pub(super) line: u32,
    /// The line is a `FOR EACH`.
    pub(super) each: bool,
}

impl Ended {
    /// "`x` is known only inside the `IF` of line 2", with `the` ("the" or "the main module's") before the block.
    fn message(self, shown: &str, the: &str) -> String {
        let line = self.line;
        match self.by {
            EndedBy::For => {
                format!("`{shown}` is the counter of {the} `FOR` loop of line {line} and is known only inside it")
            }
            EndedBy::ForEach => {
                format!("`{shown}` is the variable of {the} `FOR EACH` loop of line {line} and is known only inside it")
            }
            EndedBy::Block(word) => {
                format!("`{shown}` is known only inside {the} `{word}` of line {line}, where it is declared")
            }
        }
    }
}

impl Scope {
    /// The names that ended in the innermost open block, or outside every block.
    fn ended_here(&mut self) -> &mut HashMap<String, Ended> {
        match self.blocks.last_mut() {
            Some(b) => &mut b.ended,
            None => &mut self.ended,
        }
    }

    /// Notes an entry put into a table, for the end of the block.
    fn note(&mut self, added: Added) {
        if let Some(b) = self.blocks.last_mut() {
            b.added.push(added);
        }
    }

    /// Declares a variable here ([`Self::vars`]).
    pub(super) fn declare_var(&mut self, key: (String, Ty), id: VarId) {
        let before = self.vars.insert(key.clone(), id);
        self.note(Added::Var(key, before));
    }

    /// The type a declaration here gives a plain name ([`Self::plain`]).
    pub(super) fn declare_plain(&mut self, name: String, ty: Ty) {
        let before = self.plain.insert(name.clone(), ty);
        self.note(Added::Plain(name, before));
    }

    /// Declares an array here ([`Self::arrays`]).
    pub(super) fn declare_array(&mut self, key: (String, Ty), id: VarId) {
        let before = self.arrays.insert(key.clone(), id);
        self.note(Added::Array(key, before));
    }

    /// The type a declaration here gives an array's plain name ([`Self::array_plain`]).
    pub(super) fn declare_array_plain(&mut self, name: String, ty: Ty) {
        let before = self.array_plain.insert(name.clone(), ty);
        self.note(Added::ArrayPlain(name, before));
    }
}

/// Puts back what a table held for `key` before a block's declaration.
fn restore<K: std::hash::Hash + Eq, V>(table: &mut HashMap<K, V>, key: K, before: Option<V>) {
    match before {
        Some(v) => {
            table.insert(key, v);
        }
        None => {
            table.remove(&key);
        }
    }
}

impl<'a> Checker<'a> {
    /// Whether the blocks at `span` are scopes: in the edition `next`, but not in QB64pe's own files.
    fn blocks_scope(&self, span: Span) -> bool {
        self.settings.next_forms && !self.own_file(span)
    }

    /// Whether a declaration here stands in a block of the edition `next`.
    pub(super) fn in_scoped_block(&mut self) -> bool {
        !self.scope().blocks.is_empty()
    }

    /// Whether a `DIM` at `span` may run more than once in one call and then sets its variables again (design D2):
    /// in a loop, or below a label of its body, which a jump may go back to. Never in a procedure with `STATIC` after
    /// its header, whose variables keep their values.
    pub(super) fn runs_again(&self, span: Span) -> bool {
        let line = self.line(span);
        self.blocks_scope(span)
            && !self.cur.is_some_and(|p| self.static_procs.contains(&p))
            && (self.around.iter().any(|a| matches!(a, Around::Loop(_)))
                || (self.prog.labels.iter()).any(|l| l.proc == self.cur && (l.file != span.file || l.line <= line)))
    }

    /// [`Self::walk_to_end`] over the statements of the block, or its part, that starts at `node` with `word`, in a
    /// scope of its own where the edition has them.
    pub(super) fn walk_block(
        &mut self,
        node: Node,
        word: &'static str,
        cur: &mut Cursor<'a, '_>,
        skips: &Skips,
    ) -> Option<Event<'a>> {
        let at = first_token_span(node);
        if !self.blocks_scope(at) {
            return self.walk_to_end(cur, skips);
        }
        let line = self.line(at);
        self.scope().blocks.push(OpenBlock {
            word,
            line,
            added: Vec::new(),
            ended: HashMap::new(),
        });
        let result = self.walk_to_end(cur, skips);
        // To the word that ends it, where that stands in the same file.
        let end = match result {
            Some(Event::Branch(n) | Event::Close(Some(n), _)) if n.span().file == at.file => first_token_span(n).start,
            _ => node.span().end,
        };
        let span = Span { end, ..at };
        let scope = self.scope();
        let block = scope.blocks.pop().expect("pushed above");
        scope.ended_here().extend(block.ended);
        let ended = Ended {
            by: EndedBy::Block(block.word),
            line: block.line,
        };
        let mut vars = Vec::new();
        for added in block.added.into_iter().rev() {
            let name = match &added {
                Added::Var((name, _), _)
                | Added::Array((name, _), _)
                | Added::Plain(name, _)
                | Added::ArrayPlain(name, _) => name.clone(),
            };
            scope.ended_here().insert(name, ended);
            match added {
                Added::Var(key, before) => {
                    vars.extend(scope.vars.get(&key).copied());
                    restore(&mut scope.vars, key, before);
                }
                Added::Plain(name, before) => restore(&mut scope.plain, name, before),
                Added::Array(key, before) => {
                    vars.extend(scope.arrays.get(&key).copied());
                    restore(&mut scope.arrays, key, before);
                }
                Added::ArrayPlain(name, before) => restore(&mut scope.array_plain, name, before),
            }
        }
        for var in vars {
            self.prog.symbols.mark_block(SymbolKind::Var(var), span);
        }
        result
    }

    /// The variables declared by the lines of the loops that end here, above the first `open` ones: their names
    /// leave the scope, and a use of one below is an error that names its loop. `span` is the loop's.
    pub(super) fn close_loop_counters(&mut self, open: usize, span: Span) {
        while self.scope().loops.len() > open {
            let c = self.scope().loops.pop().expect("checked");
            let scope = self.scope();
            let var = scope.vars.remove(&(c.name.clone(), c.ty));
            scope.plain.remove(&c.name);
            let by = if c.each { EndedBy::ForEach } else { EndedBy::For };
            scope.ended_here().insert(c.name, Ended { by, line: c.line });
            if let Some(var) = var {
                self.prog.symbols.mark_block(SymbolKind::Var(var), span);
            }
        }
    }

    /// The error for a name used below the block or loop that declared it (specs `language/control-flow`, "A
    /// variable belongs to its block in the edition next" and "The scope of a declared FOR counter"). `r.v` is a use
    /// of `r` too.
    pub(super) fn used_after_block(&mut self, t: Tok, name: &str) -> R<()> {
        let scope = self.scope();
        let find = |name: &str| {
            let blocks = scope.blocks.iter().rev().map(|b| &b.ended);
            blocks
                .chain(std::iter::once(&scope.ended))
                .find_map(|e| e.get(name).copied())
        };
        let head = name.split_once('.').map(|(head, _)| head);
        let Some(ended) = find(name).or_else(|| head.and_then(find)) else {
            return Ok(());
        };
        let shown = show_bytes(self.text(t.span));
        let shown = match head {
            Some(_) => shown.split('.').next().unwrap_or_default().trim_end(),
            None => &shown,
        };
        let mut msg = ended.message(shown, "the");
        if self.loop_test_of == Some(ended.line) && ended.by == EndedBy::Block("DO") {
            msg += ": the test after `LOOP` stands outside it, so declare the variable above the `DO`";
        }
        Err(self.error(t.span, msg))
    }

    /// The error for a name declared below a block or loop that declared it, in the code around that block. The
    /// blocks that ended further out do not count, so that two blocks of which neither holds the other may declare one
    /// name.
    pub(super) fn declared_after_block(&mut self, t: Tok, name: &str) -> R<()> {
        let Some(ended) = self.scope().ended_here().get(name).copied() else {
            return Ok(());
        };
        let shown = show_bytes(self.text(t.span));
        Err(self.error(t.span, ended.message(&shown, "the")))
    }

    /// The error for a `SHARED name` whose name a block or loop of the main module declared.
    pub(super) fn shared_after_block(&mut self, t: Tok, name: &str) -> R<()> {
        let Some(ended) = self.main.ended.get(name).copied() else {
            return Ok(());
        };
        let shown = show_bytes(self.text(t.span));
        Err(self.error(t.span, ended.message(&shown, "the main module's")))
    }

    /// Numbers a variable that a declaration made ([`crate::Var::instance`]), so that two of one name in one body have
    /// two C++ names. In the edition `next` every declaration is counted, whatever its type: two record types have one
    /// word in a C++ name. In `qb64pe` only the counters that `FOR` lines declare are, by name and type.
    pub(super) fn number_instance(&mut self, id: VarId, counter: bool) {
        let next = self.settings.next_forms;
        if !next && !counter {
            return;
        }
        let var = self.prog.var(id);
        let key = (var.name.clone(), var.is_array(), (!next).then_some(var.ty));
        let count = self.scope().made.entry(key).or_insert(0);
        let instance = *count;
        *count += 1;
        self.prog.vars[id.0 as usize].instance = instance;
    }
}
