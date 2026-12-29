//! Conditions, hit counts and log messages of breakpoints in BASIC terms (OpenSpec change `debugger-conditions`).
//! `lldb` reads a condition as C++, where a BASIC name means nothing. So the proxy keeps the condition, sets the
//! breakpoint without it, and at each stop there reads the values, compares them, and reports the stop or goes on.

use crate::eval::{self, Place};
use crate::format::{Radix, parse_float, parse_integer, string_literal};
use crate::proxy::Proxy;
use crate::vars::{self, Datum, Val};
use crate::{Session, stack, step};
use serde_json::{Value, json};
use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

/// A comparison of BASIC's.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Op {
    Equal,
    NotEqual,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
}

impl Op {
    fn holds(self, order: Option<Ordering>) -> bool {
        match self {
            Op::Equal => order == Some(Ordering::Equal),
            Op::NotEqual => order != Some(Ordering::Equal),
            Op::Less => order == Some(Ordering::Less),
            Op::LessEqual => matches!(order, Some(Ordering::Less | Ordering::Equal)),
            Op::Greater => order == Some(Ordering::Greater),
            Op::GreaterEqual => matches!(order, Some(Ordering::Greater | Ordering::Equal)),
        }
    }
}

/// The right side of a comparison.
#[derive(Clone, PartialEq, Debug)]
pub enum Right {
    Literal(Datum),
    Place(Place),
}

/// `<variable> <op> <number, "text" or variable>`, or a variable alone, which holds when it is not 0. The left side is
/// `None` for the value a data breakpoint watches (`> 100`).
#[derive(Clone, PartialEq, Debug)]
pub struct Condition {
    pub left: Option<Place>,
    pub test: Option<(Op, Right)>,
}

const FORM: &str = "a condition is a variable, `=`, `<>`, `<`, `<=`, `>` or `>=`, and a number, a \"text\" or a \
                    variable, such as `i = 500`";

/// The first comparison outside quotes: the text before it, the comparison, the text after it.
fn split(text: &str) -> Option<(&str, Op, &str)> {
    let mut quoted = false;
    for (i, c) in text.char_indices() {
        match c {
            '"' => quoted = !quoted,
            '=' | '<' | '>' if !quoted => {
                let rest = &text[i..];
                let (op, len) = match rest.get(..2) {
                    Some("<>") => (Op::NotEqual, 2),
                    Some("<=" | "=<") => (Op::LessEqual, 2),
                    Some(">=" | "=>") => (Op::GreaterEqual, 2),
                    _ if c == '=' => (Op::Equal, 1),
                    _ if c == '<' => (Op::Less, 1),
                    _ => (Op::Greater, 1),
                };
                return Some((text[..i].trim(), op, rest[len..].trim()));
            }
            _ => {}
        }
    }
    None
}

/// Reads a condition; the error says what one looks like.
pub fn parse(text: &str) -> Result<Condition, String> {
    let bad = || format!("`{}` is not a condition here: {FORM}", text.trim());
    let place = |t: &str| eval::parse(t).filter(|p| p.radix == Radix::Decimal).ok_or_else(bad);
    let Some((left, op, right)) = split(text) else {
        return Ok(Condition {
            left: Some(place(text)?),
            test: None,
        });
    };
    let right = if let Some(bytes) = string_literal(right) {
        Right::Literal(Datum::Text(bytes))
    } else if let Some(n) = parse_integer(right) {
        Right::Literal(Datum::Whole(n))
    } else if let Ok(x) = parse_float(right) {
        Right::Literal(Datum::Double(x))
    } else {
        Right::Place(place(right)?)
    };
    Ok(Condition {
        left: if left.is_empty() { None } else { Some(place(left)?) },
        test: Some((op, right)),
    })
}

#[expect(
    clippy::cast_precision_loss,
    reason = "BASIC compares a whole number with a DOUBLE as a DOUBLE"
)]
fn double(d: &Datum) -> Option<f64> {
    match d {
        Datum::Whole(n) => Some(*n as f64),
        Datum::Single(x) => Some(f64::from(*x)),
        Datum::Double(x) => Some(*x),
        Datum::Text(_) => None,
    }
}

/// The order of two values, `None` for a NaN; an error for a string with a number.
fn order(a: &Datum, b: &Datum) -> Result<Option<Ordering>, String> {
    match (a, b) {
        (Datum::Text(a), Datum::Text(b)) => Ok(Some(a.cmp(b))),
        (Datum::Whole(a), Datum::Whole(b)) => Ok(Some(a.cmp(b))),
        _ => match (double(a), double(b)) {
            (Some(a), Some(b)) => Ok(a.partial_cmp(&b)),
            _ => Err("a string cannot be compared with a number".into()),
        },
    }
}

/// Whether the comparison of two values holds. A literal compared with a `SINGLE` is taken as a `SINGLE`, as BASIC
/// takes `.1` in `x! = .1`.
fn holds(left: &Datum, op: Op, right: &Datum, literal: bool) -> Result<bool, String> {
    #[expect(clippy::cast_possible_truncation, reason = "a literal beside a SINGLE is one")]
    let rounded = match (left, right) {
        (Datum::Single(_), Datum::Double(x)) if literal => Some(Datum::Single(*x as f32)),
        _ => None,
    };
    Ok(op.holds(order(left, rounded.as_ref().unwrap_or(right))?))
}

/// What the proxy keeps of a breakpoint of the client's.
#[derive(Clone, PartialEq, Debug)]
pub struct Kept {
    /// The source file's path of a line breakpoint; `None` for a data breakpoint.
    source: Option<String>,
    data_id: Option<String>,
    condition: Option<Condition>,
    /// The hit from which on it stops: `hitCondition`.
    from_hit: u64,
    log: Option<String>,
    hits: u64,
}

/// The client's breakpoints that the proxy judges, by the backend's id.
#[derive(Default)]
pub struct Conditions {
    kept: HashMap<i64, Kept>,
    /// The value behind each `dataId` given out.
    watched: HashMap<String, Val>,
    /// A data breakpoint without a condition is set, whose stops are all reported.
    plain_data: bool,
    /// The source files with a breakpoint that has a hit count alone, which `lldb` counts.
    counted: HashSet<String>,
}

impl Conditions {
    /// Whether `lldb` counts the hits of a line breakpoint.
    pub fn lldb_counts(&self) -> bool {
        !self.counted.is_empty()
    }

    /// Whether the proxy judges any breakpoint.
    pub fn any(&self) -> bool {
        !self.kept.is_empty()
    }

    /// Remembers the value a `dataId` watches.
    pub fn watch(&mut self, data_id: String, v: Val) {
        self.watched.insert(data_id, v);
    }
}

fn text_of<'a>(b: &'a Value, key: &str) -> Option<&'a str> {
    b[key].as_str().map(str::trim).filter(|t| !t.is_empty())
}

/// An error when no variable of the program has a place's name.
fn known(s: &Session, place: &Place) -> Result<(), String> {
    let found = s
        .symbols
        .variables
        .iter()
        .any(|v| v.name == place.name && place.suffix_type.is_none_or(|t| eval::suffix_matches(t, &v.ty)));
    if found {
        Ok(())
    } else {
        Err(format!("the program has no variable {}", place.name))
    }
}

/// What to keep of one breakpoint, `None` when the backend can judge it alone; an error to refuse it with.
fn keep(s: &Session, b: &Value, source: Option<&str>) -> Result<Option<Kept>, String> {
    let condition = text_of(b, "condition").map(parse).transpose()?;
    let log = text_of(b, "logMessage").map(String::from);
    if condition.is_none() && log.is_none() {
        return Ok(None);
    }
    if let Some(c) = &condition {
        if let Some((_, Right::Place(p))) = &c.test {
            known(s, p)?;
        }
        match (source, &c.left) {
            (Some(_), None) => return Err(format!("the variable is missing: {FORM}")),
            (Some(_), Some(p)) => known(s, p)?,
            (None, None) => {}
            // The watched value's own name may stand on the left.
            (None, Some(p)) => {
                let path = b["dataId"]
                    .as_str()
                    .and_then(|d| s.conditions.watched.get(d))
                    .map(|v| &v.path);
                let own = path.and_then(|path| eval::parse(path));
                if !own.is_some_and(|o| (&o.name, &o.subscripts, &o.members) == (&p.name, &p.subscripts, &p.members)) {
                    return Err(format!(
                        "a condition here is on the watched value{}, such as `> 100`",
                        path.map_or_else(String::new, |p| format!(", {p}"))
                    ));
                }
            }
        }
    }
    let from_hit = match text_of(b, "hitCondition") {
        None => 1,
        Some(t) => t
            .parse()
            .map_err(|_| format!("the hit count `{t}` is not a whole number"))?,
    };
    Ok(Some(Kept {
        source: source.map(String::from),
        data_id: b["dataId"].as_str().map(String::from),
        condition,
        from_hit,
        log,
        hits: 0,
    }))
}

/// `setBreakpoints` and `setDataBreakpoints`: those with a condition or a log message go to the backend without it.
/// One that cannot be read is not set, and its answer says why.
pub fn set(p: &mut Proxy, m: Value) -> Result<(), String> {
    let command = m["command"].as_str().unwrap_or("").to_string();
    let source =
        (command == "setBreakpoints").then(|| m["arguments"]["source"]["path"].as_str().unwrap_or("").to_string());
    let Some(list) = m["arguments"]["breakpoints"].as_array().cloned() else {
        return p.forward(m);
    };
    let Some(s) = p.state.session.as_ref() else {
        return p.forward(m);
    };
    let judged: Vec<Result<Option<Kept>, String>> = list.iter().map(|b| keep(s, b, source.as_deref())).collect();
    let mut sent = Vec::new();
    for (b, j) in list.iter().zip(&judged) {
        let Ok(kept) = j else { continue };
        let mut b = b.clone();
        if let (Some(_), Some(o)) = (kept, b.as_object_mut()) {
            for key in ["condition", "hitCondition", "logMessage"] {
                o.remove(key);
            }
        }
        sent.push(b);
    }
    let mut arguments = m["arguments"].clone();
    arguments["breakpoints"] = json!(sent);
    let body = match p.call(&command, arguments) {
        Ok(b) => b,
        Err(e) => return p.respond(&m, Err(e)),
    };
    let Some(s) = p.state.session.as_mut() else {
        return p.respond(&m, Ok(body));
    };
    let c = &mut s.conditions;
    let mut old = HashMap::new();
    c.kept.retain(|id, k| {
        let replaced = k.source == source;
        if replaced {
            old.insert(*id, k.clone());
        }
        !replaced
    });
    if let Some(file) = &source {
        let mut passed = list.iter().zip(&judged).filter(|(_, j)| matches!(j, Ok(None)));
        if passed.any(|(b, _)| text_of(b, "hitCondition").is_some()) {
            c.counted.insert(file.clone());
        } else {
            c.counted.remove(file);
        }
    } else {
        c.plain_data = judged.iter().any(|j| matches!(j, Ok(None)));
    }
    let mut answers = body["breakpoints"].as_array().cloned().unwrap_or_default().into_iter();
    let mut out = Vec::new();
    for (n, (b, j)) in (1..).zip(list.iter().zip(judged)) {
        match j {
            Err(why) => {
                let mut refused = json!({"verified": false, "message": why, "reason": "failed"});
                if !b["line"].is_null() {
                    refused["line"] = b["line"].clone();
                }
                out.push(refused);
            }
            Ok(kept) => {
                let answer = answers.next().unwrap_or_else(|| json!({"verified": false}));
                // `lldb-dap` 20 gives a data breakpoint no id, neither here nor at its stop (measured on Linux,
                // 2026-12-29). It is kept under a negative one, which no stop names.
                let own = (source.is_none() && answer["verified"] == true).then_some(-n);
                if let (Some(mut kept), Some(id)) = (kept, answer["id"].as_i64().or(own)) {
                    // The client sends all of a file's breakpoints when one changes: the others go on counting. A data
                    // breakpoint is known by its value, since its own number is only its place in the list.
                    let before = match &source {
                        Some(_) => old.get(&id),
                        None => old.values().find(|o| o.data_id == kept.data_id),
                    };
                    if let Some(o) = before {
                        kept.hits = o.hits;
                        if kept != *o {
                            kept.hits = 0;
                        }
                    }
                    c.kept.insert(id, kept);
                }
                out.push(answer);
            }
        }
    }
    p.respond(&m, Ok(json!({"breakpoints": out})))
}

/// Whether a condition holds, the watched value being `watched`, or its places being seen from `frame`.
fn met(p: &mut Proxy, c: &Condition, frame: &Value, watched: Option<&Val>) -> Result<bool, String> {
    let value = |p: &mut Proxy, place: &Place| match eval::resolve(p, frame, place)? {
        Some(v) => vars::datum(p, &v),
        None => Err(format!("{} is not a variable here", place.name)),
    };
    let left = match (watched, &c.left) {
        (Some(v), _) => vars::datum(p, v)?,
        (None, Some(place)) => value(p, place)?,
        (None, None) => return Err("nothing to compare".into()),
    };
    match &c.test {
        None => holds(&left, Op::NotEqual, &Datum::Whole(0), true),
        Some((op, Right::Literal(d))) => holds(&left, *op, d, true),
        Some((op, Right::Place(place))) => {
            let right = value(p, place)?;
            holds(&left, *op, &right, false)
        }
    }
}

/// A log message with each `{variable}` as the debugger shows it.
fn logged(p: &mut Proxy, text: &str, frame: &Value) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some((before, name, after)) = rest
        .split_once('{')
        .and_then(|(before, r)| r.split_once('}').map(|(name, after)| (before, name, after)))
    {
        out.push_str(before);
        let shown = match eval::parse(name) {
            Some(place) => match eval::resolve(p, frame, &place) {
                Ok(Some(v)) => vars::shown(p, &v, place.radix).map(|(t, _)| t),
                Ok(None) => Err("not a variable here".into()),
                Err(e) => Err(e),
            },
            None => Err("not a variable here".into()),
        };
        out.push_str(&shown.unwrap_or_else(|e| format!("{{{name}: {e}}}")));
        rest = after;
    }
    out.push_str(rest);
    out
}

/// The id of the nearest BASIC frame among the top `levels` at a stop, known to [`eval::resolve`] with its procedure.
/// A line breakpoint stops in one; a watched value may change inside libqb.
fn nearest(p: &mut Proxy, thread: i64, levels: u32) -> Result<Value, String> {
    let body = p.call(
        "stackTrace",
        json!({"threadId": thread, "startFrame": 0, "levels": levels}),
    )?;
    if let (Some(s), Some(frames)) = (p.state.session.as_mut(), body["stackFrames"].as_array()) {
        for frame in frames {
            if let (Some((procedure, _)), Some(id)) = (s.basic_frame(frame), frame["id"].as_i64()) {
                s.frames.insert(id, procedure);
                return Ok(json!(id));
            }
        }
    }
    Ok(body["stackFrames"][0]["id"].clone())
}

/// Whether a stop at the client's breakpoints `hits` is to be reported. `data` says that it is a data breakpoint's.
/// A condition that cannot be judged stops, with the reason in the Debug Console.
pub fn stops(p: &mut Proxy, thread: i64, hits: &[i64], data: bool) -> Result<bool, String> {
    let Some(s) = p.state.session.as_mut() else {
        return Ok(true);
    };
    let c = &s.conditions;
    // An older `lldb-dap` may not say which data breakpoint it was: each is then judged by its value.
    let ids: Vec<i64> = if hits.is_empty() && data && !c.plain_data {
        c.kept
            .iter()
            .filter(|(_, k)| k.source.is_none())
            .map(|(id, _)| *id)
            .collect()
    } else {
        hits.to_vec()
    };
    if ids.is_empty() || !ids.iter().all(|id| c.kept.contains_key(id)) {
        return Ok(true);
    }
    // What was read at the stop before this one is out of date.
    s.resumed();
    let lines = ids.iter().any(|id| s.conditions.kept[id].source.is_some());
    let frame = if lines
        || ids.iter().any(|id| {
            matches!(
                &s.conditions.kept[id].condition,
                Some(Condition {
                    test: Some((_, Right::Place(_))),
                    ..
                })
            )
        }) {
        nearest(p, thread, if data { 50 } else { 1 })?
    } else {
        Value::Null
    };
    let mut stop = false;
    for id in ids {
        let Some(s) = p.state.session.as_ref() else {
            return Ok(true);
        };
        let kept = s.conditions.kept[&id].clone();
        let watched = kept.data_id.as_ref().and_then(|d| s.conditions.watched.get(d)).cloned();
        let holds = match &kept.condition {
            None => Ok(true),
            Some(c) => met(p, c, &frame, watched.as_ref()),
        };
        match holds {
            Ok(false) => continue,
            Ok(true) => {}
            Err(e) => {
                console(p, &format!("qb64rust dap: the condition could not be checked: {e}"))?;
                stop = true;
                continue;
            }
        }
        let mut hits = 0;
        if let Some(k) = p.state.session.as_mut().and_then(|s| s.conditions.kept.get_mut(&id)) {
            k.hits += 1;
            hits = k.hits;
        }
        if hits < kept.from_hit {
            continue;
        }
        match &kept.log {
            Some(text) => {
                let line = logged(p, text, &frame);
                console(p, &line)?;
            }
            None => stop = true,
        }
    }
    Ok(stop)
}

fn console(p: &mut Proxy, line: &str) -> Result<(), String> {
    p.event("output", json!({"category": "console", "output": format!("{line}\n")}))
}

/// Goes on after a stop that is not reported. A step in progress that has reached another line ends there; otherwise
/// `continue` also takes up `lldb`'s own step again (measured, design D3).
pub fn go_on(p: &mut Proxy, thread: i64) -> Result<(), String> {
    if p.state.session.as_ref().is_some_and(|s| s.step.is_some()) {
        let (frames, total) = stack::backend_frames(p, &json!(thread))?;
        if let (Some(s), Some(frame)) = (p.state.session.as_ref(), frames.first())
            && s.step.as_ref().is_some_and(|step| step.reached(s, frame, total))
        {
            return step::step_on(p, thread);
        }
    }
    if let Some(s) = p.state.session.as_mut() {
        s.resumed();
        s.starting = true;
    }
    p.send("continue", json!({"threadId": thread}))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn literal(text: &str) -> (Op, Datum) {
        match parse(text).unwrap().test {
            Some((op, Right::Literal(d))) => (op, d),
            other => panic!("{text}: {other:?}"),
        }
    }

    #[test]
    fn forms() {
        assert_eq!(literal("i = 500"), (Op::Equal, Datum::Whole(500)));
        assert_eq!(literal("i<>-1"), (Op::NotEqual, Datum::Whole(-1)));
        assert_eq!(literal("x! <= 1.5"), (Op::LessEqual, Datum::Double(1.5)));
        assert_eq!(literal("n >= &HFF"), (Op::GreaterEqual, Datum::Whole(255)));
        assert_eq!(literal("s$ = \"a = b\""), (Op::Equal, Datum::Text(b"a = b".to_vec())));
        assert_eq!(parse("> 100").unwrap().left, None);
        assert_eq!(parse("p.x < 3").unwrap().left.unwrap().members.len(), 1);
        assert!(matches!(parse("i = n").unwrap().test, Some((Op::Equal, Right::Place(p))) if p.name == "N"));
        assert_eq!(parse("found").unwrap().test, None);
        for bad in [
            "i = ",
            "= ",
            "i + 1 = 2",
            "i = 5 AND k = 2",
            "i = \"open",
            "",
            "nonsense(",
        ] {
            assert!(parse(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn each_comparison() {
        use Op::{Equal, Greater, GreaterEqual, Less, LessEqual, NotEqual};
        let whole = |a, op, b| holds(&Datum::Whole(a), op, &Datum::Whole(b), true).unwrap();
        let text = |a: &str, op, b: &str| holds(&Datum::Text(a.into()), op, &Datum::Text(b.into()), true).unwrap();
        for (op, less, same, more) in [
            (Equal, false, true, false),
            (NotEqual, true, false, true),
            (Less, true, false, false),
            (LessEqual, true, true, false),
            (Greater, false, false, true),
            (GreaterEqual, false, true, true),
        ] {
            assert_eq!(
                [whole(1, op, 2), whole(2, op, 2), whole(3, op, 2)],
                [less, same, more],
                "{op:?}"
            );
            assert_eq!(
                [text("a", op, "b"), text("b", op, "b"), text("ba", op, "b")],
                [less, same, more],
                "{op:?}"
            );
        }
    }

    #[test]
    fn numbers_of_other_types() {
        let single = Datum::Single(0.1);
        assert!(
            holds(&single, Op::Equal, &Datum::Double(0.1), true).unwrap(),
            "a literal is a SINGLE beside one"
        );
        assert!(
            !holds(&single, Op::Equal, &Datum::Double(0.1), false).unwrap(),
            "a DOUBLE variable is not"
        );
        assert!(holds(&Datum::Whole(2), Op::Less, &Datum::Double(2.5), true).unwrap());
        assert!(!holds(&Datum::Double(f64::NAN), Op::Equal, &Datum::Whole(0), true).unwrap());
        assert!(holds(&Datum::Text(vec![]), Op::Equal, &Datum::Whole(0), true).is_err());
    }
}
