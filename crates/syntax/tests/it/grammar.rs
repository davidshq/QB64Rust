//! The specification's grammar against the parser (OpenSpec change `language-specification`, designs D3 to D6; spec
//! `testing/language-specification`).
//!
//! `docs\specification\grammar.md` is read, its EBNF turned into plain rules, and Earley's algorithm run over a
//! program's tokens. The algorithm takes any context-free grammar, ambiguous and left-recursive ones too, so the
//! grammar can be written for its reader. Every program is read as a file of the edition `next`: the group
//! `QB64RUST` on, UTF-8 source, declared variables. The grammar's yes or no is compared with whether the parser
//! reported an error or made an `Error` node. A library statement, a `BuiltinStmt` node, is one token, so its form is
//! not judged here.
//!
//! The differences that are meant are lines of `tests\specification\grammar-differences.list`, each naming the rule
//! of the specification that states what the grammar cannot. A line that matches no difference fails the test.
//!
//! The broken copies are made with a fixed seed: `QB64RUST_GRAMMAR_SEED` gives another. `QB64RUST_GRAMMAR_ALL=1`
//! adds the rest of `tests\` and `verification\` to the programs, for a run by hand at the end of a change to the
//! grammar.

#![allow(
    clippy::cast_possible_truncation,
    reason = "indexes into the grammar's rules, items and tokens, far below u32::MAX"
)]
#![allow(
    clippy::disallowed_methods,
    reason = "grammar.md and the lists are UTF-8 documents, and a token's text is shown in messages"
)]

use qb64rust_base::edition::Strict;
use qb64rust_base::extensions::{Extensions, Group};
use qb64rust_base::{Platform, SourceEncoding, SourceMap};
use qb64rust_syntax::SyntaxKind::{self, *};
use qb64rust_syntax::tree::{Element, Node};
use qb64rust_syntax::{NoLoader, ParsedProgram, parse_settled_strict};
use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasherDefault, Hasher};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

// ---------------------------------------------------------------------------------------------------------------
// The EBNF reader
// ---------------------------------------------------------------------------------------------------------------

/// A production's right side, as written.
#[derive(Clone, Debug, PartialEq)]
enum Expr {
    Alt(Vec<Expr>),
    Seq(Vec<Expr>),
    Name(String),
    Lit(String),
    /// `"a" … "z"`: one character of a range.
    Range(u8, u8),
    /// `<…>`: a token or a character described in words.
    Desc(String),
    Opt(Box<Expr>),
    Rep(Box<Expr>),
}

/// One production of the grammar and the line of the Markdown file it starts on.
#[derive(Clone, Debug)]
struct Production {
    name: String,
    expr: Expr,
    line: usize,
}

/// A token of the EBNF text.
#[derive(Clone, Debug, PartialEq)]
enum ETok {
    Ident(String),
    Str(String),
    Desc(String),
    Sym(char),
}

/// The productions of the `ebnf` blocks of a Markdown text.
fn read_grammar(text: &str) -> Result<Vec<Production>, String> {
    // The blocks' lines, the others left empty, so that the line numbers stay those of the file.
    let mut src = String::new();
    let mut in_block = false;
    for line in text.lines() {
        if line.starts_with("```") {
            in_block = line.trim() == "```ebnf";
        } else if in_block {
            src.push_str(line);
        }
        src.push('\n');
    }
    let toks = lex_ebnf(&src)?;
    let mut r = EbnfReader { toks, pos: 0 };
    let mut out = Vec::new();
    while r.pos < r.toks.len() {
        out.push(r.production()?);
    }
    Ok(out)
}

/// The tokens of EBNF text, each with its line.
fn lex_ebnf(src: &str) -> Result<Vec<(ETok, usize)>, String> {
    let chars: Vec<char> = src.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    let mut line = 1;
    while i < chars.len() {
        let c = chars[i];
        if c == '\n' {
            line += 1;
            i += 1;
        } else if c.is_whitespace() {
            i += 1;
        } else if c.is_ascii_alphabetic() || c == '_' {
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            out.push((ETok::Ident(chars[start..i].iter().collect()), line));
        } else if c == '"' || c == '`' || c == '<' {
            let close = if c == '<' { '>' } else { c };
            let start = i + 1;
            i += 1;
            while i < chars.len() && chars[i] != close && chars[i] != '\n' {
                i += 1;
            }
            if i >= chars.len() || chars[i] != close || i == start {
                return Err(format!("grammar line {line}: an empty or unclosed {c}…{close}"));
            }
            let text: String = chars[start..i].iter().collect();
            out.push((if c == '<' { ETok::Desc(text) } else { ETok::Str(text) }, line));
            i += 1;
        } else if "=|[]{}().…".contains(c) {
            out.push((ETok::Sym(c), line));
            i += 1;
        } else {
            return Err(format!("grammar line {line}: unexpected character {c:?}"));
        }
    }
    Ok(out)
}

/// Reads productions from EBNF tokens: `name = expr .`.
struct EbnfReader {
    toks: Vec<(ETok, usize)>,
    pos: usize,
}

impl EbnfReader {
    /// The token at the reading position.
    fn peek(&self) -> Option<&ETok> {
        self.toks.get(self.pos).map(|t| &t.0)
    }

    /// The line of the token at the reading position, or of the last one.
    fn line(&self) -> usize {
        self.toks.get(self.pos).or(self.toks.last()).map_or(0, |t| t.1)
    }

    /// Takes the sign `c`, or fails.
    fn expect(&mut self, c: char) -> Result<(), String> {
        if self.peek() == Some(&ETok::Sym(c)) {
            self.pos += 1;
            Ok(())
        } else {
            Err(format!(
                "grammar line {}: expected `{c}`, found {:?}",
                self.line(),
                self.peek()
            ))
        }
    }

    /// `name = expr .`
    fn production(&mut self) -> Result<Production, String> {
        let line = self.line();
        let Some(ETok::Ident(name)) = self.peek().cloned() else {
            return Err(format!("grammar line {line}: expected the name of a production"));
        };
        self.pos += 1;
        self.expect('=')?;
        let expr = self.alternatives()?;
        self.expect('.')?;
        Ok(Production { name, expr, line })
    }

    /// `seq { "|" seq }`
    fn alternatives(&mut self) -> Result<Expr, String> {
        let mut alts = vec![self.sequence()?];
        while self.peek() == Some(&ETok::Sym('|')) {
            self.pos += 1;
            alts.push(self.sequence()?);
        }
        Ok(if alts.len() == 1 {
            alts.pop().unwrap()
        } else {
            Expr::Alt(alts)
        })
    }

    /// `{ term }`
    fn sequence(&mut self) -> Result<Expr, String> {
        let mut items = Vec::new();
        loop {
            let item = match self.peek().cloned() {
                Some(ETok::Ident(n)) => {
                    self.pos += 1;
                    Expr::Name(n)
                }
                Some(ETok::Str(s)) => {
                    self.pos += 1;
                    if self.peek() == Some(&ETok::Sym('…')) {
                        self.pos += 1;
                        let Some(ETok::Str(to)) = self.peek().cloned() else {
                            return Err(format!("grammar line {}: a range needs a string after …", self.line()));
                        };
                        self.pos += 1;
                        if s.len() != 1 || to.len() != 1 {
                            return Err(format!("grammar line {}: a range is of one character", self.line()));
                        }
                        Expr::Range(s.as_bytes()[0], to.as_bytes()[0])
                    } else {
                        Expr::Lit(s)
                    }
                }
                Some(ETok::Desc(d)) => {
                    self.pos += 1;
                    Expr::Desc(d)
                }
                Some(ETok::Sym(open @ ('[' | '{' | '('))) => {
                    self.pos += 1;
                    let inner = self.alternatives()?;
                    let close = match open {
                        '[' => ']',
                        '{' => '}',
                        _ => ')',
                    };
                    self.expect(close)?;
                    match open {
                        '[' => Expr::Opt(Box::new(inner)),
                        '{' => Expr::Rep(Box::new(inner)),
                        _ => inner,
                    }
                }
                _ => break,
            };
            items.push(item);
        }
        Ok(if items.len() == 1 {
            items.pop().unwrap()
        } else {
            Expr::Seq(items)
        })
    }
}

/// The names an expression uses.
fn names_used(e: &Expr, out: &mut Vec<String>) {
    match e {
        Expr::Alt(v) | Expr::Seq(v) => v.iter().for_each(|x| names_used(x, out)),
        Expr::Opt(x) | Expr::Rep(x) => names_used(x, out),
        Expr::Name(n) => out.push(n.clone()),
        _ => {}
    }
}

/// A production is over tokens when its name starts with a capital letter.
fn is_token_name(name: &str) -> bool {
    !name.starts_with(|c: char| c.is_ascii_uppercase())
}

/// The token productions whose text the test checks against the lexer's tokens (design D4, step 1), with the kind
/// of token each describes.
const CHECKED_TOKENS: [(&str, SyntaxKind); 4] = [
    ("word", Ident),
    ("number", Number),
    ("string", StringLit),
    ("interp_text", InterpText),
];

/// What is wrong with the names of a grammar: a name used and not defined, a name defined twice, and a production
/// reached from neither `roots` nor a token the test checks.
fn name_problems(prods: &[Production], roots: &[&str]) -> Vec<String> {
    let mut problems = Vec::new();
    let mut by_name: HashMap<&str, &Production> = HashMap::new();
    for p in prods {
        if by_name.insert(&p.name, p).is_some() {
            problems.push(format!("{} is defined twice (grammar line {})", p.name, p.line));
        }
    }
    for p in prods {
        let mut used = Vec::new();
        names_used(&p.expr, &mut used);
        for n in used {
            if !by_name.contains_key(n.as_str()) {
                problems.push(format!(
                    "{n} is used by {} (grammar line {}) and defined nowhere",
                    p.name, p.line
                ));
            }
        }
    }
    let mut reached: HashSet<&str> = HashSet::new();
    let mut todo: Vec<&str> = roots
        .iter()
        .copied()
        .chain(CHECKED_TOKENS.iter().map(|t| t.0))
        .collect();
    while let Some(n) = todo.pop() {
        if !reached.insert(n) {
            continue;
        }
        if let Some(p) = by_name.get(n) {
            let mut used = Vec::new();
            names_used(&p.expr, &mut used);
            for u in used {
                if let Some(q) = by_name.get(u.as_str()) {
                    todo.push(&q.name);
                }
            }
        }
    }
    for p in prods {
        if !reached.contains(p.name.as_str()) {
            problems.push(format!(
                "{} (grammar line {}) is reached from no source file and no token",
                p.name, p.line
            ));
        }
    }
    problems
}

// ---------------------------------------------------------------------------------------------------------------
// Plain rules
// ---------------------------------------------------------------------------------------------------------------

/// A symbol of a plain rule: a rule's name or a terminal.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Sym {
    N(u32),
    T(u32),
}

/// What one item of the input must be.
#[derive(Clone, Debug, PartialEq)]
enum Term {
    /// A word or a sign, in capitals: a token whose text it is, in any case.
    Word(String),
    /// A token of this kind.
    Kind(SyntaxKind),
    /// A token that a description names.
    Token(TokenDesc),
    /// One character, in either case of letters.
    Byte(u8),
    /// One character of a range, in either case of letters.
    Bytes(u8, u8),
    /// One character that a description names.
    ByteDesc(ByteDesc),
}

/// The descriptions of tokens the test knows (design D1).
#[derive(Clone, Debug, PartialEq)]
enum TokenDesc {
    /// `<a name other than A, B and C>`, or with `value`, `<a value_name other than …>`.
    Except {
        value: bool,
        words: Vec<String>,
    },
    Name,
    ValueName,
    EnumFunction,
    Newline,
    DataText,
    Library,
    TargetName,
    IndexedName,
    SubName,
    Label,
    PlainName,
    LetterWord,
    OptionToken,
    ArrayMark,
    FnName,
}

/// The descriptions of characters the test knows.
#[derive(Clone, Copy, Debug, PartialEq)]
enum ByteDesc {
    StringChar,
    InterpChar,
}

/// Each description the grammar may use, by its words.
fn description(text: &str) -> Option<Result<TokenDesc, ByteDesc>> {
    Some(match text {
        "a word with none of ENUM, ENUMNAME, ENUMVALID, MODULE, EXPORT, IMPORT, REF, NEW, NOTHING, TRY, CATCH and FINALLY as a part between dots" => {
            Ok(TokenDesc::Name)
        }
        "a name other than AND, ELSE, EQV, IMP, MOD, NOT, OR, THEN, TO, XOR, _ANDALSO, _NEGATE and _ORELSE" => {
            Ok(TokenDesc::ValueName)
        }
        "ENUMNAME or ENUMVALID, with any type suffix" => Ok(TokenDesc::EnumFunction),
        "a line end: CR LF, LF or CR" => Ok(TokenDesc::Newline),
        "the items of a DATA statement: the rest of its line, up to a : outside quotes" => Ok(TokenDesc::DataText),
        "a library statement, one token here: its form is on the reference's page of its word" => {
            Ok(TokenDesc::Library)
        }
        "a name, but not a statement word without a type suffix" => Ok(TokenDesc::TargetName),
        "a target_name, but not another statement word without a type suffix other than OPTION, DEFINE and _DEFINE" => {
            Ok(TokenDesc::IndexedName)
        }
        "a target_name, but not a reserved word or another statement word without a type suffix" => {
            Ok(TokenDesc::SubName)
        }
        "a name with no type suffix that is no reserved word, END or SYSTEM" => Ok(TokenDesc::Label),
        "a name with no dot and no type suffix" => Ok(TokenDesc::PlainName),
        "a word that is one letter or _" => Ok(TokenDesc::LetterWord),
        "any token but a line end, : or ELSE" => Ok(TokenDesc::OptionToken),
        "any token but (, ), AS, a line end, : or ELSE" => Ok(TokenDesc::ArrayMark),
        "a name that starts with FN and is longer than FN" => Ok(TokenDesc::FnName),
        _ if text.starts_with("a name other than ") || text.starts_with("a value_name other than ") => {
            let (value, list) = match text.strip_prefix("a name other than ") {
                Some(list) => (false, list),
                None => (true, &text["a value_name other than ".len()..]),
            };
            let words: Vec<String> = list
                .split(", ")
                .flat_map(|w| w.split(" and "))
                .map(str::to_string)
                .collect();
            if words
                .iter()
                .any(|w| w.is_empty() || !w.bytes().all(|b| b.is_ascii_uppercase() || b == b'_'))
            {
                return None;
            }
            Ok(TokenDesc::Except { value, words })
        }
        "any character but a line end or \"" => Err(ByteDesc::StringChar),
        "any character but a line end, \", { or }" => Err(ByteDesc::InterpChar),
        _ => return None,
    })
}

/// The kinds of the lexer's tokens that a token production stands for, at the level of tokens.
fn token_kind(name: &str) -> Option<SyntaxKind> {
    Some(match name {
        "number" => Number,
        "string" => StringLit,
        "interp_start" => InterpStart,
        "interp_text" => InterpText,
        "interp_end" => InterpEnd,
        _ => return None,
    })
}

/// A plain rule: `lhs = rhs`.
#[derive(Clone, Debug)]
struct Rule {
    lhs: u32,
    rhs: Vec<Sym>,
}

/// A grammar of plain rules, ready for the recognizer.
#[derive(Debug, Default)]
struct Bnf {
    names: Vec<String>,
    rules: Vec<Rule>,
    by_lhs: Vec<Vec<u32>>,
    nullable: Vec<bool>,
    terms: Vec<Term>,
}

impl Bnf {
    /// The id of a rule's name, if the grammar has it.
    fn id(&self, name: &str) -> Option<u32> {
        self.names.iter().position(|n| n == name).map(|i| i as u32)
    }
}

/// Turns productions into plain rules, from the start names on: over tokens, or over characters.
struct Compiler<'g> {
    prods: HashMap<&'g str, &'g Production>,
    chars: bool,
    bnf: Bnf,
    ids: HashMap<String, u32>,
    errors: Vec<String>,
    fresh: u32,
}

impl<'g> Compiler<'g> {
    /// A compiler over tokens (`chars` false) or characters.
    fn new(prods: &'g [Production], chars: bool) -> Compiler<'g> {
        Compiler {
            prods: prods.iter().map(|p| (p.name.as_str(), p)).collect(),
            chars,
            bnf: Bnf::default(),
            ids: HashMap::new(),
            errors: Vec::new(),
            fresh: 0,
        }
    }

    /// A new rule's name with no rules yet.
    fn new_nt(&mut self, name: String) -> u32 {
        let id = self.bnf.names.len() as u32;
        self.bnf.names.push(name);
        self.bnf.by_lhs.push(Vec::new());
        id
    }

    /// A terminal's id.
    fn term(&mut self, t: Term) -> Sym {
        if let Some(i) = self.bnf.terms.iter().position(|x| *x == t) {
            return Sym::T(i as u32);
        }
        self.bnf.terms.push(t);
        Sym::T(self.bnf.terms.len() as u32 - 1)
    }

    /// Adds a rule.
    fn rule(&mut self, lhs: u32, rhs: Vec<Sym>) {
        self.bnf.by_lhs[lhs as usize].push(self.bnf.rules.len() as u32);
        self.bnf.rules.push(Rule { lhs, rhs });
    }

    /// The id of a production's name, compiling it the first time.
    fn production(&mut self, name: &str) -> u32 {
        if let Some(&id) = self.ids.get(name) {
            return id;
        }
        let id = self.new_nt(name.to_string());
        self.ids.insert(name.to_string(), id);
        match self.prods.get(name).copied() {
            Some(p) => self.alternatives(id, &p.expr),
            None => self.errors.push(format!("{name} is not defined")),
        }
        id
    }

    /// Adds a rule `lhs = …` for each alternative of `e`.
    fn alternatives(&mut self, lhs: u32, e: &Expr) {
        match e {
            Expr::Alt(alts) => {
                for a in alts {
                    let rhs = self.sequence(a);
                    self.rule(lhs, rhs);
                }
            }
            _ => {
                let rhs = self.sequence(e);
                self.rule(lhs, rhs);
            }
        }
    }

    /// The symbols of a sequence.
    fn sequence(&mut self, e: &Expr) -> Vec<Sym> {
        match e {
            Expr::Seq(items) => items.iter().flat_map(|x| self.item(x)).collect(),
            _ => self.item(e),
        }
    }

    /// A helper rule's name.
    fn helper(&mut self) -> u32 {
        self.fresh += 1;
        let n = self.fresh;
        self.new_nt(format!("#{n}"))
    }

    /// The symbols of one part of a sequence.
    fn item(&mut self, e: &Expr) -> Vec<Sym> {
        match e {
            Expr::Name(n) if !self.chars && is_token_name(n) => vec![self.token(n)],
            Expr::Name(n) => vec![Sym::N(self.production(n))],
            Expr::Lit(s) if !self.chars => vec![self.term(Term::Word(s.to_ascii_uppercase()))],
            Expr::Lit(s) => s.bytes().map(|b| self.term(Term::Byte(b))).collect(),
            Expr::Range(a, b) => vec![self.term(Term::Bytes(*a, *b))],
            Expr::Desc(d) => match description(d) {
                Some(Err(b)) if self.chars => vec![self.term(Term::ByteDesc(b))],
                Some(Ok(t)) if !self.chars => vec![self.term(Term::Token(t))],
                _ => {
                    self.errors
                        .push(format!("the test does not know the description <{d}> here"));
                    vec![]
                }
            },
            Expr::Opt(x) => {
                let h = self.helper();
                self.rule(h, vec![]);
                self.alternatives(h, x);
                vec![Sym::N(h)]
            }
            Expr::Rep(x) => {
                let h = self.helper();
                let body = self.helper();
                self.alternatives(body, x);
                self.rule(h, vec![]);
                self.rule(h, vec![Sym::N(h), Sym::N(body)]);
                vec![Sym::N(h)]
            }
            Expr::Alt(_) | Expr::Seq(_) => {
                let h = self.helper();
                self.alternatives(h, e);
                vec![Sym::N(h)]
            }
        }
    }

    /// The terminal a token's name stands for, at the level of tokens: a kind of the lexer's tokens, or the
    /// description that is the whole of its production.
    fn token(&mut self, name: &str) -> Sym {
        if let Some(k) = token_kind(name) {
            return self.term(Term::Kind(k));
        }
        if let Some(Expr::Desc(d)) = self.prods.get(name).map(|p| &p.expr)
            && let Some(Ok(t)) = description(d)
        {
            return self.term(Term::Token(t));
        }
        self.errors.push(format!(
            "the token {name} is neither a kind of the lexer's tokens nor a description of tokens the test knows"
        ));
        self.term(Term::Word(String::new()))
    }

    /// The finished grammar, with which rules can match nothing.
    fn finish(mut self) -> Result<Bnf, Vec<String>> {
        if !self.errors.is_empty() {
            return Err(self.errors);
        }
        let n = self.bnf.names.len();
        let mut nullable = vec![false; n];
        loop {
            let mut changed = false;
            for r in &self.bnf.rules {
                if !nullable[r.lhs as usize] && r.rhs.iter().all(|s| matches!(s, Sym::N(x) if nullable[*x as usize])) {
                    nullable[r.lhs as usize] = true;
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        self.bnf.nullable = nullable;
        Ok(self.bnf)
    }
}

/// Plain rules over tokens from `starts` on, or over characters.
fn compile(prods: &[Production], starts: &[&str], chars: bool) -> Result<Bnf, Vec<String>> {
    let mut c = Compiler::new(prods, chars);
    for s in starts {
        c.production(s);
    }
    c.finish()
}

// ---------------------------------------------------------------------------------------------------------------
// Earley's recognizer
// ---------------------------------------------------------------------------------------------------------------

/// A fast hasher for the recognizer's small keys.
#[derive(Default)]
struct Fx(u64);

impl Hasher for Fx {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.write_u64(u64::from(b));
        }
    }

    fn write_u32(&mut self, n: u32) {
        self.write_u64(u64::from(n));
    }

    fn write_u64(&mut self, n: u64) {
        self.0 = (self.0.rotate_left(5) ^ n).wrapping_mul(0x517c_c1b7_2722_0a95);
    }
}

type FxBuild = BuildHasherDefault<Fx>;

/// An Earley item: a rule, how much of it is matched, and where it started.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Item {
    rule: u32,
    dot: u32,
    origin: u32,
}

/// The recognizer's sets and the indexes that make completing fast.
struct Earley<'b> {
    bnf: &'b Bnf,
    sets: Vec<Vec<Item>>,
    /// (set, name) -> the items of the set that wait for the name.
    waiting: HashMap<(u32, u32), Vec<u32>, FxBuild>,
    seen_here: HashSet<Item, FxBuild>,
    seen_next: HashSet<Item, FxBuild>,
}

impl Earley<'_> {
    /// The symbol after the dot of an item.
    fn next(&self, it: Item) -> Option<Sym> {
        self.bnf.rules[it.rule as usize].rhs.get(it.dot as usize).copied()
    }

    /// Adds an item to set `set`, which is the current set (`here`) or the next one.
    fn add(&mut self, set: usize, here: bool, it: Item) {
        let seen = if here { &mut self.seen_here } else { &mut self.seen_next };
        if !seen.insert(it) {
            return;
        }
        let idx = self.sets[set].len() as u32;
        self.sets[set].push(it);
        if let Some(Sym::N(a)) = self.next(it) {
            self.waiting.entry((set as u32, a)).or_default().push(idx);
        }
    }
}

/// Whether the input of `len` items is a `start`. `Err(i)` gives how many items were taken before the grammar
/// stopped: `i < len` when item `i` could not follow, `len` when the input ended too early.
fn recognize(bnf: &Bnf, start: u32, len: usize, matches: &dyn Fn(&Term, usize) -> bool) -> Result<(), usize> {
    let mut e = Earley {
        bnf,
        sets: vec![Vec::new(); len + 1],
        waiting: HashMap::default(),
        seen_here: HashSet::default(),
        seen_next: HashSet::default(),
    };
    for &r in &bnf.by_lhs[start as usize] {
        e.add(
            0,
            true,
            Item {
                rule: r,
                dot: 0,
                origin: 0,
            },
        );
    }
    for i in 0..=len {
        let mut k = 0;
        while k < e.sets[i].len() {
            let it = e.sets[i][k];
            k += 1;
            match e.next(it) {
                None => {
                    let lhs = bnf.rules[it.rule as usize].lhs;
                    let o = it.origin as usize;
                    let mut j = 0;
                    while let Some(&idx) = e.waiting.get(&(o as u32, lhs)).and_then(|v| v.get(j)) {
                        let p = e.sets[o][idx as usize];
                        e.add(i, true, Item { dot: p.dot + 1, ..p });
                        j += 1;
                    }
                }
                Some(Sym::N(b)) => {
                    for &r in &bnf.by_lhs[b as usize] {
                        e.add(
                            i,
                            true,
                            Item {
                                rule: r,
                                dot: 0,
                                origin: i as u32,
                            },
                        );
                    }
                    if bnf.nullable[b as usize] {
                        e.add(i, true, Item { dot: it.dot + 1, ..it });
                    }
                }
                Some(Sym::T(t)) => {
                    if i < len && matches(&bnf.terms[t as usize], i) {
                        e.add(i + 1, false, Item { dot: it.dot + 1, ..it });
                    }
                }
            }
        }
        if i < len && e.sets[i + 1].is_empty() {
            return Err(i);
        }
        e.seen_here = std::mem::take(&mut e.seen_next);
        // The indexes of sets no complete item can reach again are not freed: a program's sets are few enough.
    }
    let done = e.sets[len]
        .iter()
        .any(|it| it.origin == 0 && bnf.rules[it.rule as usize].lhs == start && e.next(*it).is_none());
    if done { Ok(()) } else { Err(len) }
}

// ---------------------------------------------------------------------------------------------------------------
// Tokens of programs
// ---------------------------------------------------------------------------------------------------------------

/// A token as the recognizer sees it: its kind, its text in capitals, and where it starts and ends.
#[derive(Clone, Debug)]
struct In {
    kind: SyntaxKind,
    upper: String,
    start: u32,
    end: u32,
    library: bool,
}

/// The text of a sign, as the grammar writes it.
fn sign_text(k: SyntaxKind) -> Option<&'static str> {
    Some(match k {
        Plus => "+",
        Minus => "-",
        Star => "*",
        Slash => "/",
        Backslash => "\\",
        Caret => "^",
        Eq => "=",
        Lt => "<",
        Gt => ">",
        Le => "<=",
        Ge => ">=",
        Ne => "<>",
        LParen => "(",
        RParen => ")",
        LBracket => "[",
        RBracket => "]",
        Comma => ",",
        Semicolon => ";",
        Colon => ":",
        Question => "?",
        Hash => "#",
        Dot => ".",
        LBrace => "{",
        RBrace => "}",
        _ => return None,
    })
}

/// The words of `next`'s extensions that no name may hold as a part between dots (the parser's
/// `check_feature_word`).
const FEATURE_WORDS: [&str; 12] = [
    "ENUM",
    "ENUMNAME",
    "ENUMVALID",
    "MODULE",
    "EXPORT",
    "IMPORT",
    "REF",
    "NEW",
    "NOTHING",
    "TRY",
    "CATCH",
    "FINALLY",
];

/// A word's parts between dots, each without its type suffix, as the parser's `reserved_part` takes them.
fn feature_part(upper: &str) -> bool {
    upper.split('.').any(|part| {
        let part = part.strip_suffix('$').unwrap_or(part);
        let end = part.rfind(|c: char| !"%&!#~`".contains(c)).map_or(0, |i| i + 1);
        FEATURE_WORDS.contains(&&part[..end])
    })
}

/// The words that cannot start an operand (the parser's `RESERVED_IN_EXPR`, and the prefix operators).
const NOT_VALUES: [&str; 13] = [
    "AND", "ELSE", "EQV", "IMP", "MOD", "NOT", "OR", "THEN", "TO", "XOR", "_ANDALSO", "_NEGATE", "_ORELSE",
];

/// The statement words that a statement of their own always starts (grammar.md, "Words a name may not be"; the
/// parser's `word_statement`, `simple_word_statement` and `closer_here`).
const STATEMENT_WORDS: [&str; 49] = [
    "PRINT", "LPRINT", "WRITE", "INPUT", "FIELD", "DIM", "REDIM", "COMMON", "DEFINT", "DEFLNG", "DEFSNG", "DEFDBL",
    "DEFSTR", "CONST", "SHARED", "STATIC", "LET", "END", "SYSTEM", "STOP", "RUN", "CALL", "EXIT", "ON", "RESUME",
    "ERROR", "GOTO", "GOSUB", "RETURN", "DATA", "READ", "RESTORE", "IF", "FOR", "DO", "WHILE", "SELECT", "TYPE", "DEF",
    "DECLARE", "SUB", "FUNCTION", "ELSE", "ELSEIF", "ENDIF", "NEXT", "LOOP", "WEND", "CASE",
];

/// The other statement words, which cannot name the SUB a statement calls.
const OTHER_STATEMENT_WORDS: [&str; 13] = [
    "CLOSE",
    "ERASE",
    "OPTION",
    "SWAP",
    "LSET",
    "RSET",
    "LINE",
    "DEFINE",
    "_DEFINE",
    "_CONTINUE",
    "_MEMPUT",
    "_MEMFILL",
    "_ARRAYCOPY",
];

/// A word without its type suffix: up to the first character that is no letter, digit, `_` or `.` (the parser's
/// `name_part`).
fn name_part(upper: &str) -> &str {
    let end = upper
        .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '.'))
        .unwrap_or(upper.len());
    &upper[..end]
}

/// Whether a word without its type suffix is a reserved word of `next`.
fn reserved(upper: &str) -> bool {
    qb64rust_syntax::is_keyword_in(name_part(upper).as_bytes(), next_extensions())
}

/// A name that an assignment may start with: no statement word without a type suffix.
fn target_name(t: &In) -> bool {
    let bare = name_part(&t.upper) == t.upper;
    t.kind == Ident && !feature_part(&t.upper) && !(bare && STATEMENT_WORDS.contains(&t.upper.as_str()))
}

/// The extensions of the edition `next`.
fn next_extensions() -> Extensions {
    Extensions::OFF.with_group(Group::Qb64Rust, true)
}

/// Whether a token is what a terminal asks for.
fn token_matches(term: &Term, t: &In) -> bool {
    if t.library {
        return *term == Term::Token(TokenDesc::Library);
    }
    match term {
        Term::Word(w) => match t.kind {
            Ident => t.upper == *w,
            // `+=`, `-=` and `*=` are one token of the kind of their sign (see `collect`).
            Plus | Minus | Star => t.upper == *w,
            k => sign_text(k) == Some(w.as_str()),
        },
        Term::Kind(k) => t.kind == *k,
        Term::Token(d) => {
            let bare = name_part(&t.upper) == t.upper;
            match d {
                TokenDesc::Name => t.kind == Ident && !feature_part(&t.upper),
                TokenDesc::Except { value, words } => {
                    t.kind == Ident
                        && !feature_part(&t.upper)
                        && !(*value && NOT_VALUES.contains(&t.upper.as_str()))
                        && !words.contains(&t.upper)
                }
                TokenDesc::ValueName => {
                    t.kind == Ident && !feature_part(&t.upper) && !NOT_VALUES.contains(&t.upper.as_str())
                }
                TokenDesc::EnumFunction => {
                    let base = t.upper.trim_end_matches(|c: char| "$%&!#~`".contains(c));
                    t.kind == Ident && (base == "ENUMNAME" || base == "ENUMVALID")
                }
                TokenDesc::Newline => t.kind == Newline,
                TokenDesc::DataText => t.kind == DataText,
                TokenDesc::Library => false,
                TokenDesc::TargetName => target_name(t),
                TokenDesc::IndexedName => {
                    let word = t.upper.as_str();
                    target_name(t)
                        && !(bare
                            && OTHER_STATEMENT_WORDS.contains(&word)
                            && !matches!(word, "OPTION" | "DEFINE" | "_DEFINE"))
                }
                TokenDesc::SubName => {
                    target_name(t)
                        && !(bare && (reserved(&t.upper) || OTHER_STATEMENT_WORDS.contains(&t.upper.as_str())))
                }
                TokenDesc::Label => {
                    t.kind == Ident
                        && !feature_part(&t.upper)
                        && bare
                        && !reserved(&t.upper)
                        && t.upper != "END"
                        && t.upper != "SYSTEM"
                }
                TokenDesc::PlainName => t.kind == Ident && !feature_part(&t.upper) && bare && !t.upper.contains('.'),
                TokenDesc::LetterWord => {
                    t.kind == Ident
                        && t.upper.len() == 1
                        && (t.upper.as_bytes()[0].is_ascii_alphabetic() || t.upper == "_")
                }
                TokenDesc::OptionToken => !matches!(t.kind, Newline | Colon) && !(t.kind == Ident && t.upper == "ELSE"),
                TokenDesc::ArrayMark => {
                    !matches!(t.kind, Newline | Colon | LParen | RParen)
                        && !(t.kind == Ident && (t.upper == "ELSE" || t.upper == "AS"))
                }
                TokenDesc::FnName => {
                    t.kind == Ident && !feature_part(&t.upper) && t.upper.len() > 2 && t.upper.starts_with("FN")
                }
            }
        }
        _ => false,
    }
}

/// Whether a character is what a terminal asks for.
fn byte_matches(term: &Term, b: u8) -> bool {
    let either = |f: &dyn Fn(u8) -> bool| f(b) || f(b.to_ascii_uppercase()) || f(b.to_ascii_lowercase());
    match term {
        Term::Byte(x) => either(&|c| c == *x),
        Term::Bytes(lo, hi) => either(&|c| (*lo..=*hi).contains(&c)),
        Term::ByteDesc(ByteDesc::StringChar) => !matches!(b, b'\r' | b'\n' | b'"'),
        Term::ByteDesc(ByteDesc::InterpChar) => !matches!(b, b'\r' | b'\n' | b'"' | b'{' | b'}'),
        _ => false,
    }
}

/// The tokens of a parsed file that the grammar reads (design D4): no blanks, comments, metacommand lines or code a
/// `$IF` leaves out, and each library statement as one token.
fn grammar_tokens(root: Node, bytes: &[u8]) -> Vec<In> {
    let reading = Reading::new(root, bytes);
    let mut out = Vec::new();
    reading.collect(root, &mut out);
    out
}

/// A parsed file, as the grammar reads it.
struct Reading<'a> {
    bytes: &'a [u8],
    /// Where the statements start: the first significant token of the file, and each one after a line end, a `:`,
    /// a line number, `THEN` or `ELSE`.
    starts: HashSet<u32>,
}

impl<'a> Reading<'a> {
    /// Finds where the statements of a file start.
    fn new(root: Node, bytes: &'a [u8]) -> Reading<'a> {
        /// Adds the significant tokens of a node, in order: their start, and whether a statement may follow.
        fn walk(node: Node, bytes: &[u8], out: &mut Vec<(u32, bool)>) {
            for e in node.children() {
                match e {
                    Element::Node(n) if n.kind() == InactiveCode => {}
                    Element::Node(n) => {
                        walk(n, bytes, out);
                        if n.kind() == LineNumber
                            && let Some(number) = out.last_mut()
                        {
                            number.1 = true;
                        }
                    }
                    Element::Token(t) if t.kind.is_trivia() || matches!(t.kind, Metacommand | MetaComment) => {}
                    Element::Token(t) => {
                        let text = &bytes[t.span.start as usize..t.span.end as usize];
                        let ends = matches!(t.kind, Newline | Colon)
                            || (t.kind == Ident
                                && (text.eq_ignore_ascii_case(b"THEN") || text.eq_ignore_ascii_case(b"ELSE")));
                        out.push((t.span.start, ends));
                    }
                }
            }
        }
        let mut toks = Vec::new();
        walk(root, bytes, &mut toks);
        let mut starts = HashSet::new();
        let mut after_end = true;
        for (start, ends) in toks {
            if after_end {
                starts.insert(start);
            }
            after_end = ends;
        }
        Reading { bytes, starts }
    }

    /// The text of a token.
    fn text(&self, span: qb64rust_base::Span) -> &'a [u8] {
        &self.bytes[span.start as usize..span.end as usize]
    }

    /// Adds the tokens of a node to `out` (see [`grammar_tokens`]). A `+`, `-` or `*` with `=` right after it is
    /// one token, `+=`, `-=` or `*=`, of the sign's kind.
    fn collect(&self, node: Node, out: &mut Vec<In>) {
        for e in node.children() {
            match e {
                Element::Node(n) if n.kind() == InactiveCode => {}
                Element::Node(n) if self.library_node(n) => out.push(In {
                    kind: BuiltinStmt,
                    upper: String::new(),
                    start: n.span().start,
                    end: n.span().end,
                    library: true,
                }),
                Element::Node(n) => self.collect(n, out),
                Element::Token(t) => {
                    let text = self.text(t.span);
                    if t.kind == Comment
                        && text.len() >= 3
                        && text[..3].eq_ignore_ascii_case(b"REM")
                        && out.last().is_some_and(|l| l.kind == Ident && l.upper == "THEN")
                    {
                        // A `REM` comment right after `THEN` is the word `REM` (grammar.md, chapter 2, "Comments").
                        let (start, end) = (t.span.start, t.span.start + 3);
                        out.push(In {
                            kind: Ident,
                            upper: "REM".into(),
                            start,
                            end,
                            library: false,
                        });
                        continue;
                    }
                    if t.kind.is_trivia() || matches!(t.kind, Metacommand | MetaComment) {
                        continue;
                    }
                    if t.kind == Eq
                        && let Some(last) = out.last_mut()
                        && matches!(last.kind, Plus | Minus | Star)
                        && last.upper.len() == 1
                        && last.end == t.span.start
                    {
                        last.upper.push('=');
                        last.end = t.span.end;
                        continue;
                    }
                    out.push(In {
                        kind: t.kind,
                        upper: String::from_utf8_lossy(text).to_ascii_uppercase(),
                        start: t.span.start,
                        end: t.span.end,
                        library: false,
                    });
                }
            }
        }
    }

    /// Whether a node is a library statement, which the grammar reads as one token (design D4): a `BuiltinStmt`;
    /// the forms of `KEY` and `PALETTE USING` that the parser reads by hand; a call of a built-in statement, which
    /// the parser reads quietly where no template matches, so that `sema` judges it; and a statement of a library
    /// word that matches none of its forms, which the parser leaves in an `Error` node.
    fn library_node(&self, n: Node) -> bool {
        let library_word = |text: &[u8]| {
            !qb64rust_builtins::statement_templates(text).is_empty()
                || qb64rust_builtins::find_any(text).any(|b| b.kind == qb64rust_builtins::Kind::Sub)
        };
        match n.kind() {
            BuiltinStmt | KeyStmt | PaletteUsingStmt => true,
            CallStmt => {
                let mut words = n
                    .tokens()
                    .into_iter()
                    .filter(|t| t.kind == Ident)
                    .map(|t| self.text(t.span));
                let first = words.next();
                let name = if first.is_some_and(|w| w.eq_ignore_ascii_case(b"CALL")) {
                    words.next()
                } else {
                    first
                };
                name.is_some_and(library_word)
            }
            Error => n.first_token().is_some_and(|t| {
                let upper = String::from_utf8_lossy(self.text(t.span)).to_ascii_uppercase();
                // `LINE` is the library's graphics statement, unless `INPUT` follows.
                let line_input = upper == "LINE"
                    && n.tokens()
                        .into_iter()
                        .filter(|t| !t.kind.is_trivia())
                        .nth(1)
                        .is_some_and(|t| self.text(t.span).eq_ignore_ascii_case(b"INPUT"));
                t.kind == Ident
                    && self.starts.contains(&t.span.start)
                    && library_word(self.text(t.span))
                    && !STATEMENT_WORDS.contains(&upper.as_str())
                    && (upper == "LINE" || !OTHER_STATEMENT_WORDS.contains(&upper.as_str()))
                    && !line_input
            }),
            _ => false,
        }
    }

    /// The spans of what the grammar does not read: library statements, metacommand lines, and `IMPORT`
    /// statements, whose errors of a file not found are the loader's.
    fn not_read(&self, node: Node, out: &mut Vec<(u32, u32, NotRead)>) {
        for e in node.children() {
            match e {
                // An error after a library statement's first word is about its form. One at the word may be the
                // error of a block around it (a `TYPE` that a statement ends).
                Element::Node(n) if self.library_node(n) => {
                    let after = n.first_token().map_or(n.span().start, |t| t.span.end);
                    out.push((after, n.span().end, NotRead::Library));
                }
                Element::Node(n) => {
                    if n.kind() == ImportStmt {
                        out.push((n.span().start, n.span().end, NotRead::Import));
                    }
                    self.not_read(n, out);
                }
                Element::Token(t) if t.kind == Metacommand => {
                    out.push((t.span.start, t.span.end, NotRead::Metacommand));
                }
                Element::Token(t) if t.kind == MetaComment => {
                    out.push((t.span.start, t.span.end, NotRead::MetaComment));
                }
                Element::Token(_) => {}
            }
        }
    }

    /// Where the tree's first `Error` node outside the library statements starts.
    fn first_error_node(&self, node: Node) -> Option<u32> {
        if node.kind() == Error {
            return Some(node.span().start);
        }
        node.child_nodes()
            .filter(|c| !self.library_node(*c))
            .find_map(|c| self.first_error_node(c))
    }
}

/// What a span the grammar does not read holds.
#[derive(Clone, Copy, Debug)]
enum NotRead {
    /// A library statement, after its first word.
    Library,
    /// An `IMPORT` statement.
    Import,
    /// A metacommand line.
    Metacommand,
    /// A comment that looks like a metacommand.
    MetaComment,
}

/// A program parsed as a file of the edition `next`.
struct Parsed {
    program: ParsedProgram,
    bytes: Vec<u8>,
}

impl Parsed {
    /// Parses `bytes` with the group `QB64RUST` on, UTF-8 source and declared variables.
    fn new(name: &str, bytes: &[u8]) -> Parsed {
        let mut map = SourceMap::new();
        let file = map.add(name.to_string(), bytes.to_vec());
        map.set_project_extensions(file, Extensions::OFF.with_group(Group::Qb64Rust, true));
        map.set_project_encoding(file, Some(SourceEncoding::Utf8));
        let strict = Strict {
            explicit: true,
            used_labels: true,
            no_old_forms: true,
            next_forms: true,
        };
        let program = parse_settled_strict(Platform::Windows, strict, &mut map, file, &mut NoLoader);
        Parsed {
            program,
            bytes: bytes.to_vec(),
        }
    }

    /// The parser's first error in the main file, or `Some("")` for an `Error` node with no message; `None` when
    /// it accepted the file.
    fn error(&self) -> Option<String> {
        self.error_at().map(|(m, _)| m)
    }

    /// [`Self::error`], with the byte offset where it is. Errors in what the grammar does not read are left out:
    /// in a library statement, on a metacommand line, and a module's file that is not found.
    fn error_at(&self) -> Option<(String, u32)> {
        let tree = self.program.main();
        let reading = Reading::new(tree.root(), &self.bytes);
        let mut skip = Vec::new();
        reading.not_read(tree.root(), &mut skip);
        let read = |d: &&qb64rust_base::Diagnostic| {
            !skip.iter().any(|(s, e, what)| {
                (*s..*e).contains(&d.span.start)
                    && match what {
                        NotRead::Library => true,
                        NotRead::Import => d.message.starts_with("no file `"),
                        NotRead::Metacommand => true,
                        // A statement cut short by a comment that looks like a metacommand has its error there.
                        NotRead::MetaComment => !(d.message.starts_with("expected ") && d.span.start == *s),
                    }
            }) && !d.message.contains("statement matches none of its forms")
        };
        if let Some(d) = tree.diagnostics.errors().find(read) {
            return Some((d.message.clone(), d.span.start));
        }
        reading.first_error_node(tree.root()).map(|at| (String::new(), at))
    }
}

/// The line of a byte offset, from 1.
fn line_of(bytes: &[u8], offset: u32) -> usize {
    1 + bytes[..(offset as usize).min(bytes.len())]
        .iter()
        .filter(|&&b| b == b'\n')
        .count()
}

// ---------------------------------------------------------------------------------------------------------------
// The grammar of the repository
// ---------------------------------------------------------------------------------------------------------------

/// The repository's root.
fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The grammar of `docs\specification\grammar.md`, compiled once: over tokens from `Expression` and, once it is
/// written, `SourceFile`; and over characters from each checked token.
struct Spec {
    prods: Vec<Production>,
    tokens: Bnf,
    chars: Bnf,
}

/// The productions' names a grammar's rules start from.
const ROOTS: [&str; 2] = ["SourceFile", "Expression"];

impl Spec {
    /// Reads and compiles the repository's grammar; panics with every problem found.
    fn load() -> Spec {
        let text = std::fs::read_to_string(repo().join("docs/specification/grammar.md")).unwrap();
        let prods = read_grammar(&text).unwrap_or_else(|e| panic!("grammar.md: {e}"));
        let problems = name_problems(&prods, &ROOTS);
        assert!(problems.is_empty(), "grammar.md:\n{}", problems.join("\n"));
        let starts: Vec<&str> = ROOTS
            .iter()
            .copied()
            .filter(|r| prods.iter().any(|p| p.name == *r))
            .collect();
        let tokens = compile(&prods, &starts, false).unwrap_or_else(|e| panic!("grammar.md:\n{}", e.join("\n")));
        let checked: Vec<&str> = CHECKED_TOKENS.iter().map(|t| t.0).collect();
        let chars = compile(&prods, &checked, true).unwrap_or_else(|e| panic!("grammar.md:\n{}", e.join("\n")));
        Spec { prods, tokens, chars }
    }

    /// Whether the tokens are a `start` of the grammar; `Err(i)` as [`recognize`] gives it.
    fn accepts(&self, start: &str, toks: &[In]) -> Result<(), usize> {
        let id = self.tokens.id(start).unwrap_or_else(|| panic!("no production {start}"));
        recognize(&self.tokens, id, toks.len(), &|t, i| token_matches(t, &toks[i]))
    }

    /// Whether a token's text is what its production over characters allows.
    fn token_text_ok(&self, production: &str, text: &[u8]) -> bool {
        let id = self.chars.id(production).unwrap();
        recognize(&self.chars, id, text.len(), &|t, i| byte_matches(t, text[i])).is_ok()
    }
}

/// The programs compared (design D4): the folders that are inputs of `nextest` already, `tests\specification\`
/// (where a difference that only a broken copy found gets a program of its own, so every seed meets it), and with
/// `QB64RUST_GRAMMAR_ALL=1` the rest of `tests\` and `verification\`. A program that includes a file is left out.
fn programs() -> Vec<PathBuf> {
    /// The `.bas` files under `dir`.
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
        let Ok(entries) = std::fs::read_dir(dir) else { return };
        for e in entries {
            let p = e.unwrap().path();
            if p.is_dir() {
                walk(&p, out);
            } else if p.extension().is_some_and(|x| x.eq_ignore_ascii_case("bas")) {
                out.push(p);
            }
        }
    }
    let root = repo();
    let mut out = Vec::new();
    if std::env::var("QB64RUST_GRAMMAR_ALL").is_ok_and(|v| v == "1") {
        walk(&root.join("tests"), &mut out);
        walk(&root.join("verification"), &mut out);
    } else {
        for d in [
            "tests/frontend",
            "tests/corpus",
            "tests/callsite",
            "tests/guide",
            "tests/specification",
        ] {
            walk(&root.join(d), &mut out);
        }
    }
    out.sort();
    // A program that includes a file, or that spells `ENUM`, `MODULES`, `REFTYPES` or `TRYCATCH` with an
    // underscore and so reserves other words than `next`, is left out.
    out.retain(|p| {
        let upper = String::from_utf8_lossy(&std::fs::read(p).unwrap()).to_ascii_uppercase();
        !upper.contains("$INCLUDE")
            && !upper.lines().any(|l| {
                l.trim_start().starts_with("$EXTENSIONS")
                    && ["_ENUM", "_MODULES", "_REFTYPES", "_TRYCATCH"]
                        .iter()
                        .any(|w| l.contains(w))
            })
    });
    out
}

/// A program's name for messages: its path from the repository's root, with `/`.
fn shown(p: &Path) -> String {
    let root = repo().canonicalize().unwrap();
    let full = p.canonicalize().unwrap_or_else(|_| p.to_path_buf());
    full.strip_prefix(&root)
        .unwrap_or(&full)
        .to_string_lossy()
        .replace('\\', "/")
}

// ---------------------------------------------------------------------------------------------------------------
// The list of known differences (design D6)
// ---------------------------------------------------------------------------------------------------------------

/// One line of `tests\specification\grammar-differences.list`.
#[derive(Debug)]
struct Known {
    line: usize,
    /// The side that accepts: `grammar` (the parser rejects) or `parser`.
    accepts: String,
    /// Part of the parser's message, or part of the program's name when the parser accepts.
    what: String,
    rule: String,
}

/// The list's lines; panics on a line of the wrong form.
fn known_differences() -> Vec<Known> {
    let path = repo().join("tests/specification/grammar-differences.list");
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    let rule = names_rule_or_chapter;
    let mut out = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let line_no = i + 1;
        if line.trim().is_empty() || line.starts_with('#') {
            continue;
        }
        let parts: Vec<&str> = line.split(" | ").map(str::trim).collect();
        assert!(
            parts.len() == 3 && (parts[0] == "grammar" || parts[0] == "parser") && rule(parts[2]),
            "grammar-differences.list line {line_no}: write `grammar|parser | what | rule`, where the rule is a \
             name such as expr.form.3 or `chapter N not written`: {line}"
        );
        out.push(Known {
            line: line_no,
            accepts: parts[0].into(),
            what: parts[1].into(),
            rule: parts[2].into(),
        });
    }
    out
}

/// Whether a list line's last part is a rule's name or says that the rule's chapter is not written.
fn names_rule_or_chapter(s: &str) -> bool {
    let parts: Vec<&str> = s.split('.').collect();
    let named = parts.len() == 3
        && parts[..2]
            .iter()
            .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_lowercase()))
        && parts[2].parse::<u32>().is_ok_and(|n| n > 0);
    named || unwritten_chapter(s).is_some()
}

/// The chapter's number of a list line's last part `chapter N not written`, for N from 1 to 14.
fn unwritten_chapter(s: &str) -> Option<u32> {
    s.strip_prefix("chapter ")
        .and_then(|r| r.strip_suffix(" not written"))
        .and_then(|n| n.parse::<u32>().ok())
        .filter(|n| (1..=14).contains(n))
}

/// The specification's chapters: the files whose names start with two digits and `-`.
fn chapter_files() -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(repo().join("docs/specification")) else {
        return Vec::new();
    };
    entries
        .map(|e| e.unwrap().path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.len() > 3 && n.as_bytes()[..2].iter().all(u8::is_ascii_digit) && &n[2..3] == "-")
        })
        .collect()
}

/// Whether chapter `n` of the specification is written: a file `NN-….md` exists.
fn chapter_written(n: u32) -> bool {
    let prefix = format!("{n:02}-");
    chapter_files().iter().any(|p| {
        p.file_name()
            .and_then(|f| f.to_str())
            .is_some_and(|f| f.starts_with(&prefix))
    })
}

/// The rules the specification's chapters define, by name. `retired.md` and the first page's list of open rules
/// name rules too, but define none.
fn spec_rules() -> HashSet<String> {
    let mut out = HashSet::new();
    for path in chapter_files() {
        let text = std::fs::read_to_string(path).unwrap_or_default();
        for line in text.lines() {
            if let Some(rest) = line.strip_prefix("- `")
                && let Some(end) = rest.find('`')
            {
                out.insert(rest[..end].to_string());
            }
        }
    }
    out
}

/// A difference between the grammar and the parser.
#[derive(Clone, Debug)]
struct Difference {
    program: String,
    /// The parser's first error when the grammar accepts, else `None`.
    parser_error: Option<String>,
    /// Where it shows: the line where the grammar stopped, or that of the parser's error.
    line: usize,
    /// The text compared, for a program made by the test.
    text: Option<String>,
}

/// Matches each difference with a line of the list. Returns the differences no line covers, and fails on lines
/// that cover none or name a rule the specification lacks.
fn unexplained(diffs: Vec<Difference>, known: &[Known], all_used: bool) -> Vec<Difference> {
    let rules = spec_rules();
    for k in known {
        match unwritten_chapter(&k.rule) {
            Some(n) => assert!(
                !chapter_written(n),
                "grammar-differences.list line {}: chapter {n} is written now; name its rule instead of `{}`",
                k.line,
                k.rule
            ),
            None => assert!(
                rules.contains(&k.rule),
                "grammar-differences.list line {}: no rule {} in docs/specification",
                k.line,
                k.rule
            ),
        }
    }
    let mut used = vec![false; known.len()];
    let mut left = Vec::new();
    for d in diffs {
        let hit = known.iter().position(|k| match &d.parser_error {
            Some(msg) => k.accepts == "grammar" && msg.contains(&k.what),
            None => k.accepts == "parser" && d.program.contains(&k.what),
        });
        match hit {
            Some(i) => used[i] = true,
            None => left.push(d),
        }
    }
    if all_used {
        let stale: Vec<String> = known
            .iter()
            .zip(&used)
            .filter(|(_, u)| !**u)
            .map(|(k, _)| format!("line {}: {} | {} | {}", k.line, k.accepts, k.what, k.rule))
            .collect();
        assert!(
            stale.is_empty(),
            "grammar-differences.list: these lines match no difference; remove them:\n{}",
            stale.join("\n")
        );
    }
    left
}

/// The report of the differences no line covers, at most 20 of them.
fn report(left: &[Difference], how: &str) -> String {
    let mut out = format!("{} differences between grammar.md and the parser:\n", left.len());
    let shown: usize = std::env::var("QB64RUST_GRAMMAR_SHOW")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(20);
    for d in left.iter().take(shown) {
        match &d.parser_error {
            Some(m) => {
                out += &format!(
                    "- {} line {}: the grammar accepts, the parser says: {m}\n",
                    d.program, d.line
                )
            }
            None => {
                out += &format!(
                    "- {} line {}: the parser accepts, the grammar stops here\n",
                    d.program, d.line
                )
            }
        }
        if let Some(t) = &d.text {
            out += &format!("  text: {t:?}\n");
        }
    }
    out + &format!(
        "Correct grammar.md, or add a line to tests/specification/grammar-differences.list with the rule that \
         states the difference (design D6). Repeat: {how}\n"
    )
}

// ---------------------------------------------------------------------------------------------------------------
// Broken copies (design D5)
// ---------------------------------------------------------------------------------------------------------------

/// The seed of the broken copies, as in `mutate.rs` of the driver.
const DEFAULT_SEED: u64 = 0x5EED_0000_6721;

/// A small random number generator with a fixed seed (splitmix64).
struct Rng(u64);

impl Rng {
    /// A generator for one seed.
    fn new(seed: u64) -> Rng {
        Rng(seed ^ 0x9E37_79B9_7F4A_7C15)
    }

    /// The generator of one program or expression, from the run's seed and its name (FNV-1a). Not from its place in
    /// the list: a new program would then change the copies of every program after it.
    fn of(seed: u64, name: &str) -> Rng {
        let hash = name.bytes().fold(0xCBF2_9CE4_8422_2325, |h: u64, b| {
            (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01B3)
        });
        Rng::new(seed ^ hash)
    }

    /// The next number.
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A number below `n`, which must not be 0.
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

/// The run's seed.
fn seed() -> u64 {
    std::env::var("QB64RUST_GRAMMAR_SEED")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(DEFAULT_SEED)
}

/// A copy of `text` with one of its tokens (`spans`, byte ranges) dropped, doubled, swapped with the next, or
/// replaced by a token of `donors`. The tokens are joined again with the text between them.
fn broken_copy(text: &str, spans: &[(usize, usize)], donors: &[String], rng: &mut Rng) -> String {
    let i = rng.below(spans.len());
    let tok = |k: usize| &text[spans[k].0..spans[k].1];
    let mut parts: Vec<String> = (0..spans.len()).map(|k| tok(k).to_string()).collect();
    match rng.below(4) {
        0 => {
            parts.remove(i);
        }
        1 => parts.insert(i, tok(i).to_string()),
        2 if i + 1 < parts.len() => parts.swap(i, i + 1),
        _ if !donors.is_empty() => parts[i] = donors[rng.below(donors.len())].clone(),
        _ => {
            parts.remove(i);
        }
    }
    parts.join(" ")
}

// ---------------------------------------------------------------------------------------------------------------
// The tests
// ---------------------------------------------------------------------------------------------------------------

/// The nodes of expressions.
const EXPR_KINDS: [SyntaxKind; 11] = [
    Literal,
    NameRef,
    CallExpr,
    FieldExpr,
    ItemExpr,
    ListLit,
    InterpString,
    ParenExpr,
    PrefixExpr,
    BinExpr,
    TypeArg,
];
/// The nodes inside an expression that are no expression themselves.
const EXPR_PARTS: [SyntaxKind; 3] = [ArgList, ByRefArg, InterpHole];

/// The texts of the outermost expressions of a tree.
fn outer_expressions(node: Node, parent_is_expr: bool, bytes: &[u8], out: &mut Vec<String>) {
    let inside = EXPR_KINDS.contains(&node.kind()) || EXPR_PARTS.contains(&node.kind());
    if EXPR_KINDS.contains(&node.kind()) && node.kind() != TypeArg && !parent_is_expr {
        let s = node.span();
        out.push(String::from_utf8_lossy(&bytes[s.start as usize..s.end as usize]).into_owned());
    }
    for c in node.child_nodes() {
        outer_expressions(c, inside, bytes, out);
    }
}

/// Runs `f` over `items` on all of the machine's threads, and gathers what it gives.
fn in_parallel<T: Sync, R: Send>(items: &[T], f: impl Fn(&T) -> Vec<R> + Sync) -> Vec<R> {
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    let out = Mutex::new(Vec::new());
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| {
                loop {
                    let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let Some(item) = items.get(i) else { break };
                    let r = f(item);
                    out.lock().unwrap().extend(r);
                }
            });
        }
    });
    out.into_inner().unwrap()
}

/// Every name of the grammar is defined and reached, and every description is one the test knows.
#[test]
fn grammar_names_are_defined_and_reached() {
    let spec = Spec::load();
    assert!(
        spec.prods.len() > 10,
        "grammar.md has only {} productions",
        spec.prods.len()
    );
}

/// Each name, number and string the lexer makes in the programs is what its production allows (design D4, step 1).
#[test]
fn tokens_match_their_productions() {
    let spec = Spec::load();
    let files = programs();
    let bad = in_parallel(&files, |p| {
        let bytes = std::fs::read(p).unwrap();
        let mut out = Vec::new();
        let mut offset = 0usize;
        for t in qb64rust_syntax::lexer::tokenize(&bytes) {
            let text = &bytes[offset..offset + t.len as usize];
            offset += t.len as usize;
            if let Some((name, _)) = CHECKED_TOKENS.iter().find(|c| c.1 == t.kind)
                && !spec.token_text_ok(name, text)
            {
                out.push(format!(
                    "{} line {}: {:?} is no {name}",
                    shown(p),
                    line_of(&bytes, offset as u32),
                    String::from_utf8_lossy(text)
                ));
            }
        }
        out
    });
    assert!(
        bad.is_empty(),
        "{} tokens:\n{}",
        bad.len(),
        bad[..bad.len().min(20)].join("\n")
    );
}

/// Each outermost expression of the programs the parser accepts, and broken copies of it, put after `x =`: the
/// grammar's `Expression` and the parser agree (design D4).
#[test]
fn expressions_agree_with_the_parser() {
    let spec = Spec::load();
    let files = programs();
    // The expressions, each once, and the tokens of all of them, which the broken copies take from.
    let found = in_parallel(&files, |p| {
        let bytes = std::fs::read(p).unwrap();
        let parsed = Parsed::new(&shown(p), &bytes);
        if parsed.error().is_some() {
            return Vec::new();
        }
        let mut out = Vec::new();
        outer_expressions(parsed.program.main().root(), false, &bytes, &mut out);
        out
    });
    let mut exprs: Vec<String> = found.into_iter().collect::<HashSet<_>>().into_iter().collect();
    exprs.sort();
    assert!(exprs.len() >= 5000, "only {} expressions found", exprs.len());
    let seed = seed();
    // Tokens that keep a copy on one line and in one statement.
    let donors: Vec<String> = {
        let mut set = HashSet::new();
        for e in exprs.iter().take(4000) {
            for t in qb64rust_syntax::lexer::tokenize(e.as_bytes())
                .iter()
                .scan(0usize, |o, t| {
                    let s = *o;
                    *o += t.len as usize;
                    Some((t.kind, s, *o))
                })
            {
                let (k, s, end) = t;
                let text = &e[s..end];
                if !k.is_trivia() && !matches!(k, Newline | Colon | DataText) && !text.eq_ignore_ascii_case("DATA") {
                    set.insert(text.to_string());
                }
            }
        }
        let mut v: Vec<String> = set.into_iter().collect();
        v.sort();
        v
    };
    let exprs: Vec<&String> = exprs.iter().collect();
    let diffs = in_parallel(&exprs, |&e| {
        let mut out = Vec::new();
        let mut texts = vec![e.clone()];
        let toks: Vec<(usize, usize)> = {
            let mut o = 0usize;
            let mut v = Vec::new();
            for t in qb64rust_syntax::lexer::tokenize(e.as_bytes()) {
                if !t.kind.is_trivia() {
                    v.push((o, o + t.len as usize));
                }
                o += t.len as usize;
            }
            v
        };
        if !toks.is_empty() {
            let mut rng = Rng::of(seed, e);
            texts.push(broken_copy(e, &toks, &donors, &mut rng));
        }
        for text in texts {
            out.push(compare_expression(&spec, &text));
        }
        out
    });
    let accepted = diffs.iter().filter(|c| c.parser_accepts).count();
    let rejected = diffs.len() - accepted;
    eprintln!(
        "{} expressions, {} texts compared: {accepted} accepted, {rejected} rejected",
        exprs.len(),
        diffs.len()
    );
    assert!(
        rejected >= 2000,
        "only {rejected} broken copies of expressions were rejected"
    );
    let diffs: Vec<Difference> = diffs.into_iter().filter_map(|c| c.difference).collect();
    let known = known_differences();
    let left = unexplained(diffs, &known, false);
    assert!(
        left.is_empty(),
        "{}",
        report(
            &left,
            &format!("QB64RUST_GRAMMAR_SEED={seed} cargo test -p qb64rust-syntax --test it grammar::")
        )
    );
}

/// What one comparison found: whether the parser accepted the text, and the difference, if any.
struct Compared {
    parser_accepts: bool,
    difference: Option<Difference>,
}

/// Compares the grammar and the parser on the line `x = <text>`.
fn compare_expression(spec: &Spec, text: &str) -> Compared {
    let program = format!("x = {text}\n");
    let parsed = Parsed::new("expression", program.as_bytes());
    let mut toks = grammar_tokens(parsed.program.main().root(), program.as_bytes());
    if toks.last().is_some_and(|t| t.kind == Newline) {
        toks.pop();
    }
    let parser = parsed.error();
    let parser_accepts = parser.is_none();
    // A copy whose first tokens are no longer `x =` (a `'` that starts a comment) is not compared.
    if toks.len() < 2 || toks[0].upper != "X" || toks[1].kind != Eq {
        return Compared {
            parser_accepts,
            difference: None,
        };
    }
    let grammar = spec.accepts("Expression", &toks[2..]);
    let text = Some(text.to_string());
    let program = "x = …".to_string();
    let difference = match (grammar, parser) {
        (Ok(()), Some(msg)) => Some(Difference {
            program,
            parser_error: Some(msg),
            line: 1,
            text,
        }),
        (Err(_), None) => Some(Difference {
            program,
            parser_error: None,
            line: 1,
            text,
        }),
        _ => None,
    };
    Compared {
        parser_accepts,
        difference,
    }
}

/// How many broken copies of each program are compared (design D5).
const COPIES: usize = 3;

/// Each program, as the repository has it and in broken copies: the grammar's `SourceFile` and the parser agree
/// (designs D4 and D5).
#[test]
fn programs_agree_with_the_parser() {
    let spec = Spec::load();
    let files = programs();
    let seed = seed();
    let compared = in_parallel(&files, |p| {
        let bytes = std::fs::read(p).unwrap();
        let name = shown(p);
        let started = std::time::Instant::now();
        let mut out = vec![(
            compare_program(&spec, &name, &bytes, None),
            started.elapsed(),
            name.clone(),
            false,
        )];
        let parsed = Parsed::new(&name, &bytes);
        let toks: Vec<In> = grammar_tokens(parsed.program.main().root(), &bytes)
            .into_iter()
            .filter(|t| !t.library && t.kind != Newline)
            .collect();
        if toks.is_empty() {
            return out;
        }
        let mut rng = Rng::of(seed, &name);
        for k in 0..COPIES {
            let (copy, what) = broken_program(&bytes, &toks, &mut rng);
            let started = std::time::Instant::now();
            let c = compare_program(&spec, &name, &copy, Some(format!("copy {k}: {what}")));
            out.push((c, started.elapsed(), name.clone(), true));
        }
        out
    });
    let count = |copy: bool| compared.iter().filter(|c| c.3 == copy).count();
    let accepted = |copy: bool| compared.iter().filter(|c| c.3 == copy && c.0.parser_accepts).count();
    let (programs, copies) = (count(false), count(true));
    let (kept, broken) = (accepted(true), copies - accepted(true));
    let slowest = compared.iter().max_by_key(|c| c.1).unwrap();
    eprintln!(
        "{programs} programs compared, {} accepted; {copies} broken copies, {kept} accepted and {broken} rejected; \
         the slowest, {}, took {:?}",
        accepted(false),
        slowest.2,
        slowest.1
    );
    assert!(programs >= 3000, "only {programs} programs compared");
    assert!(
        kept >= 3000 && broken >= 3000,
        "too few broken copies: {kept} accepted, {broken} rejected"
    );
    let diffs: Vec<Difference> = compared.into_iter().filter_map(|c| c.0.difference).collect();
    let known = known_differences();
    // A line that only broken copies match may match none with another seed.
    let left = unexplained(diffs, &known, seed == DEFAULT_SEED);
    assert!(
        left.is_empty(),
        "{}",
        report(
            &left,
            &format!("QB64RUST_GRAMMAR_SEED={seed} cargo test -p qb64rust-syntax --test it grammar::")
        )
    );
}

/// A copy of a program with one of its tokens dropped, doubled, swapped with the next, or replaced by another of
/// its tokens; the text between the tokens stays. Gives the copy and what was done, for the report.
fn broken_program(bytes: &[u8], toks: &[In], rng: &mut Rng) -> (Vec<u8>, String) {
    let span = |t: &In| (t.start as usize, t.end as usize);
    let i = rng.below(toks.len());
    let (s, e) = span(&toks[i]);
    let token = &bytes[s..e];
    let line = line_of(bytes, toks[i].start);
    let shown = String::from_utf8_lossy(token).into_owned();
    let mut out = Vec::with_capacity(bytes.len() + 16);
    let what = match rng.below(4) {
        0 => {
            out.extend_from_slice(&bytes[..s]);
            out.extend_from_slice(&bytes[e..]);
            format!("`{shown}` dropped at line {line}")
        }
        1 => {
            out.extend_from_slice(&bytes[..e]);
            out.push(b' ');
            out.extend_from_slice(&bytes[s..]);
            format!("`{shown}` doubled at line {line}")
        }
        2 if i + 1 < toks.len() => {
            let (s2, e2) = span(&toks[i + 1]);
            out.extend_from_slice(&bytes[..s]);
            out.extend_from_slice(&bytes[s2..e2]);
            out.extend_from_slice(&bytes[e..s2]);
            out.extend_from_slice(token);
            out.extend_from_slice(&bytes[e2..]);
            format!("`{shown}` swapped with the next token at line {line}")
        }
        _ => {
            let (ds, de) = span(&toks[rng.below(toks.len())]);
            out.extend_from_slice(&bytes[..s]);
            out.extend_from_slice(&bytes[ds..de]);
            out.extend_from_slice(&bytes[e..]);
            format!(
                "`{shown}` replaced by `{}` at line {line}",
                String::from_utf8_lossy(&bytes[ds..de])
            )
        }
    };
    (out, what)
}

/// For a look at one program by hand: the tokens the grammar reads, up to where it stops, of the file
/// `QB64RUST_GRAMMAR_FILE` (`cargo test -p qb64rust-syntax --test it grammar::one_program -- --ignored --nocapture`).
#[test]
#[ignore = "run by hand on one program"]
fn one_program() {
    let spec = Spec::load();
    let path = std::env::var("QB64RUST_GRAMMAR_FILE").expect("set QB64RUST_GRAMMAR_FILE");
    let bytes = std::fs::read(repo().join(&path)).unwrap();
    let parsed = Parsed::new(&path, &bytes);
    let toks = grammar_tokens(parsed.program.main().root(), &bytes);
    let stop = spec.accepts("SourceFile", &toks).err();
    for (i, t) in toks.iter().enumerate().take(stop.map_or(toks.len(), |s| s + 1)) {
        let mark = if Some(i) == stop {
            "  <- the grammar stops here"
        } else {
            ""
        };
        eprintln!(
            "{:5} line {:4}: {:?} {}{mark}",
            i,
            line_of(&bytes, t.start),
            t.kind,
            t.upper
        );
    }
    eprintln!("grammar: {stop:?}; parser: {:?}", parsed.error_at());
}

/// Compares the grammar and the parser on one program; `text` is set for a program the test made.
fn compare_program(spec: &Spec, program: &str, bytes: &[u8], text: Option<String>) -> Compared {
    let parsed = Parsed::new(program, bytes);
    let toks = grammar_tokens(parsed.program.main().root(), bytes);
    let parser = parsed.error_at();
    let parser_accepts = parser.is_none();
    let grammar = spec.accepts("SourceFile", &toks);
    let program = program.to_string();
    let difference = match (grammar, parser) {
        (Ok(()), Some((msg, at))) => Some(Difference {
            program,
            parser_error: Some(msg),
            line: line_of(bytes, at),
            text,
        }),
        (Err(i), None) => {
            let at = toks.get(i).map_or(bytes.len() as u32, |t| t.start);
            Some(Difference {
                program,
                parser_error: None,
                line: line_of(bytes, at),
                text,
            })
        }
        _ => None,
    };
    Compared {
        parser_accepts,
        difference,
    }
}

// ---- the reader and the recognizer, alone (task 2.2) ----

/// Compiles a small grammar over characters, and whether it accepts `input` from `start`.
fn small(grammar: &str, start: &str, input: &str) -> bool {
    let prods = read_grammar(&format!("```ebnf\n{grammar}\n```\n")).unwrap();
    let bnf = compile(&prods, &[start], true).unwrap();
    let bytes = input.as_bytes();
    recognize(&bnf, bnf.id(start).unwrap(), bytes.len(), &|t, i| {
        byte_matches(t, bytes[i])
    })
    .is_ok()
}

#[test]
fn an_ambiguous_grammar() {
    let g = r#"e = e "+" e | e "*" e | "a" ."#;
    assert!(small(g, "e", "a+a*a+a"));
    assert!(!small(g, "e", "a+*a"));
    assert!(!small(g, "e", "a+"));
}

#[test]
fn a_left_recursive_grammar() {
    let g = r#"l = l "b" | "a" ."#;
    assert!(small(g, "l", "abbbb"));
    assert!(!small(g, "l", "ba"));
}

#[test]
fn an_empty_repetition() {
    let g = r#"r = { "a" } [ "b" ] { { "c" } } ."#;
    assert!(small(g, "r", ""));
    assert!(small(g, "r", "aab"));
    assert!(small(g, "r", "bccc"));
    assert!(!small(g, "r", "ba"));
}

#[test]
fn ranges_and_case() {
    let g = r#"w = "A" … "Z" { "a" … "z" | "0" … "9" } "$" ."#;
    assert!(small(g, "w", "Ab9$"));
    assert!(small(g, "w", "zZ$"));
    assert!(!small(g, "w", "9a$"));
}

#[test]
fn an_undefined_name() {
    let prods = read_grammar("```ebnf\nSourceFile = Statement CaseItem .\nStatement = \"x\" .\n```\n").unwrap();
    let problems = name_problems(&prods, &ROOTS);
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(
        problems[0].starts_with("CaseItem is used by SourceFile"),
        "{problems:?}"
    );
}

#[test]
fn an_unreached_production() {
    let prods = read_grammar("```ebnf\nSourceFile = \"x\" .\nLonely = \"y\" .\n```\n").unwrap();
    let problems = name_problems(&prods, &ROOTS);
    assert_eq!(
        problems,
        ["Lonely (grammar line 3) is reached from no source file and no token"]
    );
}

#[test]
fn an_unknown_description() {
    let prods = read_grammar("```ebnf\nSourceFile = thing .\nthing = <a thing> .\n```\n").unwrap();
    let errors = compile(&prods, &["SourceFile"], false).unwrap_err();
    assert!(errors[0].contains("the token thing"), "{errors:?}");
}

#[test]
fn a_list_line_names_a_rule_or_an_unwritten_chapter() {
    assert_eq!(unwritten_chapter("chapter 10 not written"), Some(10));
    assert_eq!(unwritten_chapter("chapter 15 not written"), None);
    assert_eq!(unwritten_chapter("source.name.3"), None);
    assert!(names_rule_or_chapter("source.name.3"));
    assert!(!names_rule_or_chapter("source.name"));
    // Chapter 2 is written, so a line may no longer say it is not.
    assert!(chapter_written(2));
    assert!(!spec_rules().is_empty());
}

#[test]
fn library_statements_are_one_token() {
    let bytes = b"LINE (0, 0)-(9, 9), , BF\n";
    let parsed = Parsed::new("line", bytes);
    let toks = grammar_tokens(parsed.program.main().root(), bytes);
    assert_eq!(toks.len(), 2, "{toks:?}");
    assert!(toks[0].library);
}
