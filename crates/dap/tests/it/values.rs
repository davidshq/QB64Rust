//! Variables, evaluate, set value, data breakpoints and set next line against a scripted backend (tasks 4.5 and 4.6
//! of `m5-dap-proxy`, designs D7 and D8): the fixture `kinds` stopped in `SUB show` at line 24, called from `SUB
//! outer` at line 17, called from the main module at line 11, with each variable's memory in the [`Fake`]'s model.

use crate::support;

use serde_json::{Value, json};
use support::{Fake, Launched, THREAD, bas, frame, launched};

/// The model's memory: each C name's pointer and the bytes behind it.
fn memory(fake: &mut Fake) {
    let p = &mut fake.pointers;
    for (name, at) in [
        ("__LONG_TOTAL", 0x1000),
        ("__STRING_S", 0x2000),
        ("__ARRAY_SINGLE_A", 0x3000),
        ("__UDT_P", 0x4000),
        ("_SUB_SHOW_LONG_N", 0x5000),
        ("_SUB_SHOW_INTEGER_CALLS", 0x5100),
        ("_SUB_SHOW_SINGLE_X", 0x5200),
        ("_SUB_OUTER_LONG_K", 0x5300),
        ("_SUB_OUTER_LONG_Y", 0x5400),
    ] {
        p.insert(name.to_string(), at);
    }
    fake.put(0x1000, &7i32.to_le_bytes());
    // A `qbs`: `chr` at 0, `len` at 8.
    let mut qbs = 0x2100u64.to_le_bytes().to_vec();
    qbs.extend(2u32.to_le_bytes());
    qbs.extend([0; 4]);
    fake.put(0x2000, &qbs);
    fake.put(0x2100, b"hi");
    // The descriptor of `a(1 TO 3)`: the data pointer at slot 0, the one dimension from slot 4 (lower bound 1,
    // count 3, multiplier 1).
    let slots: [u64; 8] = [0x3100, 0, 2, 0, 1, 3, 1, 0];
    fake.put(0x3000, &slots.iter().flat_map(|s| s.to_le_bytes()).collect::<Vec<u8>>());
    fake.put(
        0x3100,
        &[0f32, 1.5, 0.0]
            .iter()
            .flat_map(|f| f.to_le_bytes())
            .collect::<Vec<u8>>(),
    );
    let mut pt = 3i16.to_le_bytes().to_vec();
    pt.extend(b"abcd");
    fake.put(0x4000, &pt);
    fake.put(0x5000, &10i32.to_le_bytes());
    fake.put(0x5100, &1i16.to_le_bytes());
    fake.put(0x5200, &10.5f32.to_le_bytes());
    fake.put(0x5300, &5i32.to_le_bytes());
    fake.put(0x5400, &10i32.to_le_bytes());
}

/// The main module's variables come in one command of `lldb`'s; one missing in its answer is read alone, and a
/// procedure's own always are, since the command does not take the frame.
#[test]
fn the_main_modules_variables_are_read_in_one_command() {
    let mut l = stopped_in_show();
    let all = "target variable __LONG_TOTAL __STRING_S __ARRAY_SINGLE_A __UDT_P";
    let said = "(int32_t *) __LONG_TOTAL = 0x1000\n(qbs *) __STRING_S = 0x2000\n\
                error: can't find global variable '__ARRAY_SINGLE_A'\n";
    l.fake.said = vec![(all, said.to_string())];
    l.fake.seen.clear();
    let scopes = request(&mut l, "scopes", json!({"frameId": 1}));
    let mut asked = Vec::new();
    for (scope, shown) in [(0, "10 1 10.5"), (1, "7 \"hi\" (1 TO 3) AS SINGLE PT")] {
        let reference = &scopes["body"]["scopes"][scope]["variablesReference"];
        let r = request(&mut l, "variables", json!({"variablesReference": reference}));
        let rows = r["body"]["variables"].as_array().unwrap();
        let values: Vec<&str> = rows.iter().map(|v| v["value"].as_str().unwrap()).collect();
        assert_eq!(values.join(" "), shown);
        let evaluated = l.fake.seen.drain(..).filter(|m| m["command"] == "evaluate");
        asked.push(
            evaluated
                .map(|m| {
                    m["arguments"]["expression"]
                        .as_str()
                        .unwrap()
                        .replace("(unsigned long long)", "")
                })
                .collect::<Vec<_>>(),
        );
    }
    assert_eq!(
        asked[0],
        ["_SUB_SHOW_LONG_N", "_SUB_SHOW_INTEGER_CALLS", "_SUB_SHOW_SINGLE_X"]
    );
    assert_eq!(asked[1], [&format!("`{all}"), "__ARRAY_SINGLE_A", "__UDT_P"]);
}

/// The session stopped at the breakpoint in `SUB show`, its stack listed once (so that the frames are known).
fn stopped_in_show() -> Launched {
    stopped_in_show_with(support::Fake::default())
}

fn stopped_in_show_with(fake: support::Fake) -> Launched {
    let mut l = support::launched_with("kinds", false, fake);
    memory(&mut l.fake);
    let b = bas(&l);
    l.fake.frames = vec![
        frame(1, "SUB_SHOW(int*)", &b, 24, 1),
        frame(2, "SUB_OUTER(int*)", &b, 17, 5),
        frame(3, "QBMAIN(void*)", &b, 11, 5),
    ];
    l.backend.send(json!({"seq": 50, "type": "event", "event": "stopped",
                          "body": {"reason": "breakpoint", "threadId": THREAD, "hitBreakpointIds": [99]}}));
    // As a client does, the stack is asked for after the stop is seen.
    l.stop();
    request(&mut l, "stackTrace", json!({"threadId": THREAD}));
    l
}

/// Sends a request and gives its response, answering the backend meanwhile.
fn request(l: &mut Launched, command: &str, arguments: Value) -> Value {
    l.request(command, arguments)
}

/// The variables of a reference: (name, value, type, reference).
fn variables(l: &mut Launched, reference: &Value) -> Vec<(String, String, String, i64)> {
    let r = request(l, "variables", json!({"variablesReference": reference}));
    r["body"]["variables"]
        .as_array()
        .unwrap_or_else(|| panic!("{r}"))
        .iter()
        .map(|v| {
            (
                v["name"].as_str().unwrap().to_string(),
                v["value"].as_str().unwrap().to_string(),
                v["type"].as_str().unwrap_or("").to_string(),
                v["variablesReference"].as_i64().unwrap(),
            )
        })
        .collect()
}

fn pairs(v: &[(String, String, String, i64)]) -> Vec<(&str, &str)> {
    v.iter().map(|x| (x.0.as_str(), x.1.as_str())).collect()
}

#[test]
fn scopes_and_each_kind_of_variable() {
    let mut l = stopped_in_show();
    let scopes = request(&mut l, "scopes", json!({"frameId": 1}));
    let s = &scopes["body"]["scopes"];
    assert_eq!(
        (s[0]["name"].as_str(), s[1]["name"].as_str()),
        (Some("Locals"), Some("Main module"))
    );
    let locals = variables(&mut l, &s[0]["variablesReference"]);
    let typed: Vec<(&str, &str, &str)> = locals
        .iter()
        .map(|v| (v.0.as_str(), v.1.as_str(), v.2.as_str()))
        .collect();
    assert_eq!(
        typed,
        [("N", "10", "LONG"), ("CALLS", "1", "INTEGER"), ("X", "10.5", "SINGLE")]
    );
    let main = variables(&mut l, &s[1]["variablesReference"]);
    assert_eq!(
        pairs(&main),
        [
            ("TOTAL", "7"),
            ("S", "\"hi\""),
            ("A", "(1 TO 3) AS SINGLE"),
            ("P", "PT")
        ]
    );
    let a = variables(&mut l, &json!(main[2].3));
    assert_eq!(pairs(&a), [("A(1)", "0"), ("A(2)", "1.5"), ("A(3)", "0")]);
    let p = variables(&mut l, &json!(main[3].3));
    assert_eq!(pairs(&p), [("X", "3"), ("NM", "\"abcd\"")]);
}

#[test]
fn a_frame_further_down() {
    let mut l = stopped_in_show();
    let scopes = request(&mut l, "scopes", json!({"frameId": 2}));
    let locals = variables(&mut l, &scopes["body"]["scopes"][0]["variablesReference"]);
    assert_eq!(pairs(&locals), [("K", "5"), ("Y", "10")]);
    // The main module's frame has no locals.
    let scopes = request(&mut l, "scopes", json!({"frameId": 3}));
    assert_eq!(scopes["body"]["scopes"][0]["variablesReference"], 0);
}

#[test]
fn not_allocated_yet() {
    let mut l = stopped_in_show();
    l.fake.pointers.insert("_SUB_SHOW_SINGLE_X".into(), 0);
    l.fake.pointers.remove("_SUB_SHOW_INTEGER_CALLS");
    let scopes = request(&mut l, "scopes", json!({"frameId": 1}));
    let locals = variables(&mut l, &scopes["body"]["scopes"][0]["variablesReference"]);
    assert_eq!(locals[1].1, "not allocated yet", "an unknown name");
    assert_eq!(locals[2].1, "not allocated yet", "a null pointer");
    // A descriptor with no data.
    l.fake.put(0x3000, &[0u8; 64]);
    let r = request(
        &mut l,
        "evaluate",
        json!({"expression": "a", "frameId": 1, "context": "watch"}),
    );
    assert_eq!(r["body"]["result"], "not allocated yet");
}

#[test]
fn the_references_go_when_the_program_runs() {
    let mut l = stopped_in_show();
    let scopes = request(&mut l, "scopes", json!({"frameId": 1}));
    let reference = scopes["body"]["scopes"][1]["variablesReference"].clone();
    request(&mut l, "continue", json!({"threadId": THREAD}));
    let r = request(&mut l, "variables", json!({"variablesReference": reference}));
    assert_eq!(r["success"], false);
}

fn evaluate(l: &mut Launched, expression: &str, context: &str) -> Value {
    request(
        l,
        "evaluate",
        json!({"expression": expression, "frameId": 1, "context": context}),
    )
}

#[test]
fn evaluate_names_elements_members_and_display_suffixes() {
    let mut l = stopped_in_show();
    assert_eq!(
        evaluate(&mut l, "total", "hover")["body"]["result"],
        "7",
        "the main module's, seen from the SUB"
    );
    assert_eq!(
        evaluate(&mut l, "TOTAL&", "watch")["body"]["result"],
        "7",
        "with its suffix"
    );
    assert_eq!(evaluate(&mut l, "a(2)", "watch")["body"]["result"], "1.5");
    assert_eq!(evaluate(&mut l, "p.nm", "hover")["body"]["result"], "\"abcd\"");
    assert_eq!(evaluate(&mut l, "n,h", "watch")["body"]["result"], "&HA");
    assert_eq!(evaluate(&mut l, "n,b", "watch")["body"]["result"], "&B1010");
    let hex = request(
        &mut l,
        "evaluate",
        json!({"expression": "n", "frameId": 1, "context": "watch", "format": {"hex": true}}),
    );
    assert_eq!(hex["body"]["result"], "&HA");
    let p = evaluate(&mut l, "p", "watch");
    assert!(
        p["body"]["variablesReference"].as_i64().unwrap() > 0,
        "a user type expands: {p}"
    );
    let none = evaluate(&mut l, "nosuch", "hover");
    assert_eq!(
        (none["success"].clone(), none["message"].clone()),
        (json!(false), json!("not a variable here"))
    );
    let range = evaluate(&mut l, "a(4)", "watch");
    assert!(range["message"].as_str().unwrap().contains("out of range"), "{range}");
    // A suffix of another type names nothing.
    assert_eq!(evaluate(&mut l, "total%", "watch")["success"], false);
}

#[test]
fn a_procedures_own_variable_first() {
    let mut l = stopped_in_show();
    // `x` is SUB show's own SINGLE.
    assert_eq!(evaluate(&mut l, "x", "hover")["body"]["result"], "10.5");
    // From SUB outer, `x` is no variable.
    let r = request(
        &mut l,
        "evaluate",
        json!({"expression": "x", "frameId": 2, "context": "hover"}),
    );
    assert_eq!(r["success"], false);
}

#[test]
fn the_debug_console_passes_what_is_no_variable_to_lldb() {
    let mut l = stopped_in_show();
    l.client
        .send(json!({"seq": 31, "type": "request", "command": "evaluate",
                         "arguments": {"expression": "`bt", "frameId": 1, "context": "repl"}}));
    let m = l.fake.until(&mut l.backend, "evaluate");
    assert_eq!(m["arguments"]["expression"], "`bt");
    l.fake.answer(&mut l.backend, &m);
    assert_eq!(l.client.recv()["request_seq"], 31);
}

#[test]
fn the_debug_console_may_write_memory_so_it_is_read_again() {
    let mut l = stopped_in_show();
    assert_eq!(evaluate(&mut l, "total", "watch")["body"]["result"], "7");
    // An lldb command writes TOTAL behind the proxy's back.
    l.fake.put(0x1000, &9i32.to_le_bytes());
    evaluate(&mut l, "`expr *__LONG_TOTAL = 9", "repl");
    assert_eq!(evaluate(&mut l, "total", "watch")["body"]["result"], "9");
}

#[test]
fn lldb_dap_references_from_2_to_the_32_pass_through() {
    let mut l = stopped_in_show();
    let lasting = (1i64 << 32) + 1;
    l.client
        .send(json!({"seq": 31, "type": "request", "command": "variables",
                         "arguments": {"variablesReference": lasting}}));
    let m = l.fake.until(&mut l.backend, "variables");
    assert_eq!(m["arguments"]["variablesReference"], lasting);
    l.fake.answer(&mut l.backend, &m);
    assert_eq!(l.client.recv()["request_seq"], 31);
}

#[test]
fn bounds_of_garbage_fail_to_read() {
    let mut l = stopped_in_show();
    // A descriptor not set up yet: a count near the largest integer.
    let slots: [u64; 8] = [0x3100, 0, 2, 0, 0, i64::MAX.cast_unsigned(), 1, 0];
    l.fake
        .put(0x3000, &slots.iter().flat_map(|s| s.to_le_bytes()).collect::<Vec<u8>>());
    let r = evaluate(&mut l, "a(9223372036854775806)", "watch");
    assert_eq!(r["success"], false);
    assert!(r["message"].as_str().unwrap().contains("not valid"), "{r}");
    // A `qbs` whose text pointer is garbage, once the page before it was read.
    let mut qbs = u64::MAX.to_le_bytes().to_vec();
    qbs.extend(2u32.to_le_bytes());
    qbs.extend([0; 4]);
    l.fake.put(0x2000, &qbs);
    assert_eq!(evaluate(&mut l, "total", "watch")["body"]["result"], "7");
    assert_eq!(evaluate(&mut l, "s", "watch")["body"]["result"], "not allocated yet");
}

/// The fixture `twins`: `DIM a(1 TO 3) AS SINGLE` and a scalar `a` of the same name and type.
#[test]
fn a_scalar_and_an_array_of_one_name() {
    let mut l = support::launched_on("twins", false);
    let path = l.dir.path().join("twins.bas").to_string_lossy().to_string();
    l.fake.pointers.insert("__ARRAY_SINGLE_A".into(), 0x3000);
    l.fake.pointers.insert("__SINGLE_A".into(), 0x1000);
    l.fake.put(0x1000, &5f32.to_le_bytes());
    let slots: [u64; 8] = [0x3100, 0, 2, 0, 1, 3, 1, 0];
    l.fake
        .put(0x3000, &slots.iter().flat_map(|s| s.to_le_bytes()).collect::<Vec<u8>>());
    l.fake.put(
        0x3100,
        &[0f32, 1.5, 0.0]
            .iter()
            .flat_map(|f| f.to_le_bytes())
            .collect::<Vec<u8>>(),
    );
    l.fake.frames = vec![frame(1, "QBMAIN(void*)", &path, 5, 1)];
    l.backend.send(json!({"seq": 50, "type": "event", "event": "stopped",
                          "body": {"reason": "breakpoint", "threadId": THREAD, "hitBreakpointIds": [99]}}));
    l.stop();
    request(&mut l, "stackTrace", json!({"threadId": THREAD}));
    assert_eq!(evaluate(&mut l, "a", "hover")["body"]["result"], "5");
    assert_eq!(evaluate(&mut l, "a(2)", "hover")["body"]["result"], "1.5");
}

/// A backend with no `writeMemory` (`lldb-dap` 20 and older, which end when sent one; task 4.2 of `m7-linux`): the
/// value is written with `lldb`'s `memory write`, and no `writeMemory` is sent.
#[test]
fn set_value_without_write_memory() {
    let mut l = stopped_in_show_with(support::Fake {
        no_write_memory: true,
        ..support::Fake::default()
    });
    let r = request(
        &mut l,
        "setExpression",
        json!({"expression": "total", "value": "42", "frameId": 1}),
    );
    assert_eq!(r["body"]["value"], "42", "{r}");
    assert_eq!(
        l.fake.memory.iter().rev().find(|(a, _)| *a == 0x1000).unwrap().1,
        42i32.to_le_bytes()
    );
    assert!(l.fake.seen.iter().all(|m| m["command"] != "writeMemory"));
    assert!(
        l.fake.seen.iter().any(|m| m["arguments"]["expression"]
            .as_str()
            .is_some_and(|e| e.starts_with("`memory write -s 1 0x1000 0x2a 0x00 0x00 0x00"))),
        "lldb's command"
    );
}

#[test]
fn set_value() {
    let mut l = stopped_in_show();
    let r = request(
        &mut l,
        "setExpression",
        json!({"expression": "total", "value": "42", "frameId": 1}),
    );
    assert_eq!(r["body"]["value"], "42");
    assert_eq!(
        l.fake.memory.iter().rev().find(|(a, _)| *a == 0x1000).unwrap().1,
        42i32.to_le_bytes()
    );
    let bad = request(
        &mut l,
        "setExpression",
        json!({"expression": "calls", "value": "40000", "frameId": 1}),
    );
    assert_eq!(bad["success"], false);
    assert!(bad["message"].as_str().unwrap().contains("out of the range"), "{bad}");
    let nan = request(
        &mut l,
        "setExpression",
        json!({"expression": "calls", "value": "abc", "frameId": 1}),
    );
    assert_eq!(nan["success"], false);
    // A STRING * 4 in place, padded with spaces.
    let r = request(
        &mut l,
        "setExpression",
        json!({"expression": "p.nm", "value": "\"xy\"", "frameId": 1}),
    );
    assert_eq!(r["body"]["value"], "\"xy  \"");
    // A STRING through libqb's own assignment.
    request(
        &mut l,
        "setExpression",
        json!({"expression": "s", "value": "\"ab\"", "frameId": 1}),
    );
    let call = l
        .fake
        .seen
        .iter()
        .rev()
        .find(|m| {
            m["arguments"]["expression"]
                .as_str()
                .is_some_and(|e| e.contains("qbs_set"))
        })
        .unwrap();
    let e = call["arguments"]["expression"].as_str().unwrap();
    assert!(
        e.contains("(void*)8192") && e.contains("\\141\\142") && e.contains(", 2))"),
        "{e}"
    );
    // setVariable through a scope's reference.
    let scopes = request(&mut l, "scopes", json!({"frameId": 1}));
    let r = request(
        &mut l,
        "setVariable",
        json!({"variablesReference": scopes["body"]["scopes"][0]["variablesReference"],
                                                   "name": "X", "value": "2.25"}),
    );
    assert_eq!(r["body"]["value"], "2.25");
}

#[test]
fn data_breakpoints_up_to_8_bytes() {
    let mut l = stopped_in_show();
    let r = request(&mut l, "dataBreakpointInfo", json!({"name": "total", "frameId": 1}));
    assert_eq!(r["body"]["dataId"], "1000/4");
    let r = request(&mut l, "dataBreakpointInfo", json!({"name": "p.nm", "frameId": 1}));
    assert_eq!(r["body"]["dataId"], "4002/4");
    let r = request(&mut l, "dataBreakpointInfo", json!({"name": "s", "frameId": 1}));
    assert!(r["body"]["dataId"].is_null());
    assert!(r["body"]["description"].as_str().unwrap().contains("STRING"), "{r}");
    let scopes = request(&mut l, "scopes", json!({"frameId": 1}));
    let r = request(
        &mut l,
        "dataBreakpointInfo",
        json!({"variablesReference": scopes["body"]["scopes"][0]["variablesReference"],
                                                         "name": "CALLS"}),
    );
    assert_eq!(r["body"]["dataId"], "5100/2");
}

/// Sends a `stopped` event of the backend at its breakpoint `id`.
fn hit(l: &mut Launched, reason: &str, id: i64) {
    went_on(l);
    at_breakpoint(l, reason, id);
}

/// The backend says that the program goes on.
fn went_on(l: &mut Launched) {
    l.backend
        .send(json!({"seq": 49, "type": "event", "event": "continued", "body": {"threadId": THREAD}}));
}

/// The backend's event of a stop at breakpoint `id`.
fn at_breakpoint(l: &mut Launched, reason: &str, id: i64) {
    l.backend.send(json!({"seq": 51, "type": "event", "event": "stopped",
                          "body": {"reason": reason, "threadId": THREAD, "hitBreakpointIds": [id]}}));
}

/// Conditions of line breakpoints in BASIC terms: the backend gets the breakpoint without it, a stop where it does
/// not hold goes on unseen, and one that cannot be read or names no variable is refused with the reason.
#[test]
fn a_condition_in_basic_terms() {
    let mut l = stopped_in_show();
    let source = json!({"path": bas(&l)});
    let r = request(
        &mut l,
        "setBreakpoints",
        json!({"source": source, "breakpoints": [
            {"line": 24, "condition": "total = 8"},
            {"line": 25, "condition": "total ="},
            {"line": 26, "condition": "nosuch = 1"},
            {"line": 27},
        ]}),
    );
    let set = l
        .fake
        .seen
        .iter()
        .rev()
        .find(|m| m["command"] == "setBreakpoints")
        .unwrap();
    assert_eq!(set["arguments"]["breakpoints"], json!([{"line": 24}, {"line": 27}]));
    let answers = r["body"]["breakpoints"].as_array().unwrap().clone();
    assert_eq!(answers.len(), 4);
    assert_eq!(
        (answers[1]["verified"].clone(), answers[1]["line"].clone()),
        (json!(false), json!(25))
    );
    assert!(answers[1]["message"].as_str().unwrap().contains("such as `i = 500`"));
    assert!(answers[2]["message"].as_str().unwrap().contains("no variable NOSUCH"));
    let id = answers[0]["id"].as_i64().unwrap();
    // `total` is 7: not reported, and the program goes on.
    hit(&mut l, "breakpoint", id);
    l.fake.through(&mut l.backend, "continue");
    l.fake.put(0x1000, &8i32.to_le_bytes());
    hit(&mut l, "breakpoint", id);
    let s = l.stop();
    assert_eq!(
        (s["body"]["reason"].clone(), s["body"]["hitBreakpointIds"].clone()),
        (json!("breakpoint"), json!([id]))
    );
}

/// A hit count counts the stops where the condition holds; a log message shows BASIC values and never stops.
#[test]
fn a_hit_count_and_a_log_message() {
    let mut l = stopped_in_show();
    let source = json!({"path": bas(&l)});
    let r = request(
        &mut l,
        "setBreakpoints",
        json!({"source": source, "breakpoints": [
            {"line": 24, "condition": "s$ = \"hi\"", "hitCondition": "2"},
            {"line": 25, "logMessage": "total {total}, {nosuch}"},
        ]}),
    );
    let id = |i: usize| r["body"]["breakpoints"][i]["id"].as_i64().unwrap();
    hit(&mut l, "breakpoint", id(0));
    l.fake.through(&mut l.backend, "continue");
    hit(&mut l, "breakpoint", id(1));
    let out = l.wait(|m| m["event"] == "output");
    assert_eq!(out["body"]["output"], "total 7, {nosuch: not a variable here}\n");
    l.fake.through(&mut l.backend, "continue");
    hit(&mut l, "breakpoint", id(0));
    assert_eq!(l.stop()["body"]["hitBreakpointIds"], json!([id(0)]));
}

/// A condition on a data breakpoint is on the watched value.
#[test]
fn a_watch_for_a_value() {
    let mut l = stopped_in_show();
    let data = request(&mut l, "dataBreakpointInfo", json!({"name": "total", "frameId": 1}))["body"]["dataId"].clone();
    for (condition, good) in [("k > 100", false), ("total > 100", true), ("> 100", true)] {
        let r = request(
            &mut l,
            "setDataBreakpoints",
            json!({"breakpoints": [{"dataId": data, "accessType": "write", "condition": condition}]}),
        );
        assert_eq!(r["body"]["breakpoints"][0]["id"].is_i64(), good, "{condition}: {r}");
    }
    let id = l.fake.next_id;
    hit(&mut l, "data breakpoint", id);
    l.fake.through(&mut l.backend, "continue");
    l.fake.put(0x1000, &101i32.to_le_bytes());
    hit(&mut l, "data breakpoint", id);
    assert_eq!(l.stop()["body"]["reason"], "data breakpoint");
}

/// A condition on a data breakpoint that has no id, neither in the answer nor at the stop, as from `lldb-dap` 20.
#[test]
fn a_watch_for_a_value_without_an_id() {
    let mut l = stopped_in_show();
    let data = request(&mut l, "dataBreakpointInfo", json!({"name": "total", "frameId": 1}))["body"]["dataId"].clone();
    l.client.send(
        json!({"seq": 90, "type": "request", "command": "setDataBreakpoints", "arguments": {
        "breakpoints": [{"dataId": data, "accessType": "write", "condition": "> 100"}]}}),
    );
    let sent = l.fake.until(&mut l.backend, "setDataBreakpoints");
    l.backend.send(
        json!({"seq": 50, "type": "response", "request_seq": sent["seq"], "command": "setDataBreakpoints",
                          "success": true, "body": {"breakpoints": [{"verified": true}]}}),
    );
    let r = l.wait(|m| m["type"] == "response" && m["request_seq"] == 90);
    assert_eq!(r["body"]["breakpoints"][0]["verified"], true);
    let stop = json!({"seq": 51, "type": "event", "event": "stopped",
                      "body": {"reason": "breakpoint", "description": "watchpoint 1", "threadId": THREAD}});
    went_on(&mut l);
    l.backend.send(stop.clone());
    l.fake.through(&mut l.backend, "continue");
    l.fake.put(0x1000, &101i32.to_le_bytes());
    went_on(&mut l);
    l.backend.send(stop);
    assert_eq!(l.stop()["body"]["reason"], "data breakpoint");
}

/// A data breakpoint without an id goes on counting its hits when one before it in the list is taken away.
#[test]
fn a_watch_without_an_id_keeps_its_count() {
    let mut l = stopped_in_show();
    let data = request(&mut l, "dataBreakpointInfo", json!({"name": "total", "frameId": 1}))["body"]["dataId"].clone();
    let name = request(&mut l, "dataBreakpointInfo", json!({"name": "p.nm", "frameId": 1}))["body"]["dataId"].clone();
    let watch = json!({"dataId": data, "accessType": "write", "condition": "> 100", "hitCondition": "2"});
    let first = json!({"dataId": name, "accessType": "write", "condition": "= \"none\""});
    let set = |l: &mut Launched, list: Value| {
        let verified: Vec<_> = list
            .as_array()
            .unwrap()
            .iter()
            .map(|_| json!({"verified": true}))
            .collect();
        l.client.send(
            json!({"seq": 90, "type": "request", "command": "setDataBreakpoints", "arguments": {"breakpoints": list}}),
        );
        let sent = l.fake.until(&mut l.backend, "setDataBreakpoints");
        l.backend.send(
            json!({"seq": 50, "type": "response", "request_seq": sent["seq"], "command": "setDataBreakpoints",
                              "success": true, "body": {"breakpoints": verified}}),
        );
        l.wait(|m| m["type"] == "response" && m["request_seq"] == 90);
    };
    let stop = json!({"seq": 51, "type": "event", "event": "stopped",
                      "body": {"reason": "breakpoint", "description": "watchpoint 1", "threadId": THREAD}});
    l.fake.put(0x1000, &101i32.to_le_bytes());
    set(&mut l, json!([first, watch]));
    went_on(&mut l);
    l.backend.send(stop.clone());
    l.fake.through(&mut l.backend, "continue");
    set(&mut l, json!([watch]));
    went_on(&mut l);
    l.backend.send(stop);
    assert_eq!(l.stop()["body"]["reason"], "data breakpoint", "the second hit");
}

/// A pause while a condition is checked: the program is stopped then, so the pause brings no stop of its own. The next
/// stop is reported as the pause, though the condition does not hold.
#[test]
fn a_pause_during_a_condition() {
    let mut l = stopped_in_show();
    let source = json!({"path": bas(&l)});
    let r = request(
        &mut l,
        "setBreakpoints",
        json!({"source": source, "breakpoints": [{"line": 24, "condition": "total = 8"}]}),
    );
    let id = r["body"]["breakpoints"][0]["id"].as_i64().unwrap();
    // The backend refuses it, as `lldb-dap` does at times; the client sees no error, since the stop follows.
    l.client
        .send(json!({"seq": 90, "type": "request", "command": "pause", "arguments": {"threadId": THREAD}}));
    let sent = l.fake.until(&mut l.backend, "pause");
    l.backend
        .send(json!({"seq": 51, "type": "response", "request_seq": sent["seq"], "command": "pause", "success": false}));
    assert_eq!(
        l.wait(|m| m["type"] == "response" && m["request_seq"] == 90)["success"],
        true
    );
    hit(&mut l, "breakpoint", id);
    let s = l.stop();
    assert_eq!(s["body"]["reason"], "pause");
    assert!(s["body"]["hitBreakpointIds"].is_null(), "{s}");
    // The pause is over: the next stop there goes on.
    hit(&mut l, "breakpoint", id);
    l.fake.through(&mut l.backend, "continue");
    // `lldb-dap` names the stop of a pause `step` at times (measured on Windows, 2026-12-26).
    request(&mut l, "pause", json!({"threadId": THREAD}));
    l.backend.send(json!({"seq": 52, "type": "event", "event": "stopped",
                          "body": {"reason": "step", "threadId": THREAD}}));
    assert_eq!(l.stop()["body"]["reason"], "pause");
}

/// A pause and a breakpoint in one halt, each with an event of its own, in either order (`lldb-dap` on Linux, where
/// the pause is a signal to another thread): the client is told once, and the program stays stopped.
#[test]
fn a_pause_and_a_breakpoint_in_one_halt() {
    for pause_first in [true, false] {
        let mut l = stopped_in_show();
        let source = json!({"path": bas(&l)});
        let r = request(
            &mut l,
            "setBreakpoints",
            json!({"source": source, "breakpoints": [{"line": 24, "condition": "total = 8"}]}),
        );
        let id = r["body"]["breakpoints"][0]["id"].as_i64().unwrap();
        request(&mut l, "continue", json!({"threadId": THREAD}));
        request(&mut l, "pause", json!({"threadId": THREAD}));
        let signal = json!({"seq": 52, "type": "event", "event": "stopped",
                            "body": {"reason": "exception", "description": "signal SIGSTOP", "threadId": 3}});
        if pause_first {
            l.backend.send(signal);
            at_breakpoint(&mut l, "breakpoint", id);
        } else {
            at_breakpoint(&mut l, "breakpoint", id);
            l.backend.send(signal);
        }
        assert_eq!(l.stop()["body"]["reason"], "pause");
        while let Some(m) = l.backend.try_recv() {
            assert_ne!(m["command"], "continue", "pause first: {pause_first}");
            l.fake.answer(&mut l.backend, &m);
        }
        // The next stop the client sees is that of its next `continue`.
        request(&mut l, "continue", json!({"threadId": THREAD}));
        l.fake.put(0x1000, &8i32.to_le_bytes());
        hit(&mut l, "breakpoint", id);
        assert_eq!(l.stop()["body"]["reason"], "breakpoint", "pause first: {pause_first}");
    }
}

/// A pause while `lldb` takes the program past a breakpoint: the halt has an event for the pause and a `step` of the
/// program's thread (`lldb-dap` on macOS), in either order. The client is told once, of a pause.
#[test]
fn a_pause_and_a_step_past_a_breakpoint_in_one_halt() {
    for pause_first in [true, false] {
        let mut l = stopped_in_show();
        request(&mut l, "continue", json!({"threadId": THREAD}));
        request(&mut l, "pause", json!({"threadId": THREAD}));
        let signal = json!({"seq": 52, "type": "event", "event": "stopped",
                            "body": {"reason": "exception", "description": "signal SIGSTOP", "threadId": 3}});
        let step = json!({"seq": 53, "type": "event", "event": "stopped",
                          "body": {"reason": "step", "description": "trace", "threadId": THREAD}});
        let events = if pause_first { [signal, step] } else { [step, signal] };
        for event in events {
            l.backend.send(event);
        }
        assert_eq!(l.stop()["body"]["reason"], "pause", "pause first: {pause_first}");
        // An answer that comes after both events, with no other stop before it.
        l.client
            .send(json!({"seq": 91, "type": "request", "command": "threads", "arguments": {}}));
        let next = l.wait(|m| m["event"] == "stopped" || m["request_seq"] == 91);
        assert_eq!(next["type"], "response", "pause first: {pause_first}: {next}");
    }
}

/// A watched value that libqb changes, compared with a parameter: that of the nearest BASIC frame.
#[test]
fn a_watch_compared_with_a_parameter_inside_libqb() {
    let mut l = stopped_in_show();
    let data = request(&mut l, "dataBreakpointInfo", json!({"name": "total", "frameId": 1}))["body"]["dataId"].clone();
    let r = request(
        &mut l,
        "setDataBreakpoints",
        json!({"breakpoints": [{"dataId": data, "accessType": "write", "condition": "= n"}]}),
    );
    let id = r["body"]["breakpoints"][0]["id"].as_i64().unwrap();
    l.fake.frames.insert(0, frame(9, "qbs_input", "libqb.cpp", 100, 1));
    hit(&mut l, "data breakpoint", id);
    l.fake.through(&mut l.backend, "continue");
    l.fake.put(0x1000, &10i32.to_le_bytes());
    hit(&mut l, "data breakpoint", id);
    assert_eq!(l.stop()["body"]["reason"], "data breakpoint");
}

#[test]
fn set_next_line_within_the_procedure() {
    let mut l = stopped_in_show();
    let source = json!({"path": bas(&l)});
    let t = request(&mut l, "gotoTargets", json!({"source": source, "line": 22}));
    assert_eq!(t["body"]["targets"][0]["line"], 22);
    for outside in [12, 17, 19, 30] {
        let t = request(&mut l, "gotoTargets", json!({"source": source, "line": outside}));
        assert_eq!(t["body"]["targets"], json!([]), "line {outside}");
    }
    request(&mut l, "gotoTargets", json!({"source": source, "line": 22}));
    l.client.send(
        json!({"seq": 40, "type": "request", "command": "goto", "arguments": {"threadId": THREAD, "targetId": 22}}),
    );
    // The program's thread first: a command runs on lldb's selected thread (task 4.2 of `m7-linux`).
    let m = l.fake.until(&mut l.backend, "evaluate");
    assert_eq!(m["arguments"]["expression"], format!("`thread select -t {THREAD}"));
    l.fake.answer(&mut l.backend, &m);
    let m = l.fake.until(&mut l.backend, "evaluate");
    assert_eq!(
        m["arguments"]["expression"],
        "`thread jump --file \"kinds.bas\" --line 22"
    );
    assert_eq!(m["arguments"]["context"], "repl");
    l.fake.answer(&mut l.backend, &m);
    assert_eq!(l.client.recv()["success"], true);
    let s = l.client.recv();
    assert_eq!(
        (s["event"].clone(), s["body"]["reason"].clone()),
        (json!("stopped"), json!("goto"))
    );
}

/// The fixture `bits`: a `_BIT * 3`, a `_MEM`, a `_BIT` array and `big(1 TO 1500) AS SINGLE`, stopped in the main module.
#[test]
fn bits_mems_and_an_array_past_1000_elements() {
    let mut l = support::launched_on("bits", false);
    let path = l.dir.path().join("bits.bas").to_string_lossy().to_string();
    l.fake.pointers.insert("__BIT3_B".into(), 0x1000);
    l.fake.pointers.insert("__UDT_M".into(), 0x2000);
    l.fake.pointers.insert("__ARRAY_SINGLE_BIG".into(), 0x3000);
    l.fake.put(0x1000, &[1, 0, 0, 0]);
    l.fake.put(0x2000, &[0; 64]);
    let slots: [u64; 8] = [0x4000, 0, 2, 0, 1, 1500, 1, 0];
    l.fake
        .put(0x3000, &slots.iter().flat_map(|s| s.to_le_bytes()).collect::<Vec<u8>>());
    l.fake.put(0x4000, &vec![0u8; 1500 * 4]);
    l.fake.frames = vec![frame(1, "QBMAIN(void*)", &path, 5, 1)];
    l.backend.send(json!({"seq": 50, "type": "event", "event": "stopped",
                          "body": {"reason": "breakpoint", "threadId": THREAD, "hitBreakpointIds": [99]}}));
    l.stop();
    request(&mut l, "stackTrace", json!({"threadId": THREAD}));
    let scopes = request(&mut l, "scopes", json!({"frameId": 1}));
    let main = variables(&mut l, &scopes["body"]["scopes"][1]["variablesReference"]);
    assert_eq!(main[0].1, "1");
    assert_eq!(main[1].1, "not shown yet (_MEM)");
    assert_eq!(main[2].1, "(1 TO 1500) AS SINGLE");
    let elements = variables(&mut l, &json!(main[2].3));
    assert_eq!(elements.len(), 1001, "1000 elements, then a note");
    assert_eq!(elements[999].0, "BIG(1000)");
    assert!(elements[1000].0.contains("500 more"), "{:?}", elements[1000]);
}

/// The fixture `bits`' array `flags(1 TO 10) AS _BIT * 3`, packed as libqb's `setbits` does: element 3 crosses from
/// the first byte into the second, and setting it leaves its neighbors as they are.
#[test]
fn elements_of_a_bit_array() {
    let mut l = support::launched_on("bits", false);
    let path = l.dir.path().join("bits.bas").to_string_lossy().to_string();
    l.fake.pointers.insert("__ARRAY_BIT3_FLAGS".into(), 0x3000);
    let slots: [u64; 8] = [0x4000, 0, 2, 0, 1, 10, 1, 0];
    l.fake
        .put(0x3000, &slots.iter().flat_map(|s| s.to_le_bytes()).collect::<Vec<u8>>());
    // 1, 2, 3, -1, then zeros: bits 0 to 11, three each, the lowest first.
    let packed: u32 = 1 | 2 << 3 | 3 << 6 | 7 << 9;
    l.fake.put(0x4000, &packed.to_le_bytes());
    l.fake.frames = vec![frame(1, "QBMAIN(void*)", &path, 6, 1)];
    l.backend.send(json!({"seq": 50, "type": "event", "event": "stopped",
                          "body": {"reason": "breakpoint", "threadId": THREAD, "hitBreakpointIds": [99]}}));
    l.stop();
    request(&mut l, "stackTrace", json!({"threadId": THREAD}));
    let whole = evaluate(&mut l, "flags", "watch");
    assert_eq!(whole["body"]["result"], "(1 TO 10) AS _BIT * 3");
    let elements = variables(&mut l, &whole["body"]["variablesReference"]);
    let shown: Vec<&str> = elements.iter().map(|e| e.1.as_str()).collect();
    assert_eq!(shown, ["1", "2", "3", "-1", "0", "0", "0", "0", "0", "0"]);
    assert_eq!(evaluate(&mut l, "flags(4),b", "watch")["body"]["result"], "&B111");
    let r = request(
        &mut l,
        "setExpression",
        json!({"expression": "flags(3)", "value": "-4", "frameId": 1}),
    );
    assert_eq!(r["success"], true, "{r}");
    let sent = l
        .fake
        .seen
        .iter()
        .rev()
        .find(|m| m["command"] == "writeMemory")
        .unwrap();
    assert_eq!(sent["arguments"]["memoryReference"], "0x4000");
    let written: u32 = 1 | 2 << 3 | 4 << 6 | 7 << 9;
    assert_eq!(
        sent["arguments"]["data"],
        qb64rust_dap::wire::base64_encode(&written.to_le_bytes()[..2])
    );
    let r = request(
        &mut l,
        "setExpression",
        json!({"expression": "flags(3)", "value": "4", "frameId": 1}),
    );
    assert_eq!(r["success"], false, "4 is no _BIT * 3");
    let r = request(&mut l, "dataBreakpointInfo", json!({"name": "flags(3)", "frameId": 1}));
    assert!(r["body"]["dataId"].is_null(), "{r}");
}

#[test]
fn set_next_line_in_the_main_module() {
    let mut l = launched(false);
    let b = bas(&l);
    l.fake.frames = vec![frame(3, "QBMAIN(void*)", &b, 11, 1)];
    l.backend.send(json!({"seq": 50, "type": "event", "event": "stopped",
                          "body": {"reason": "breakpoint", "threadId": THREAD, "hitBreakpointIds": [99]}}));
    l.stop();
    let source = json!({"path": b});
    let t = request(&mut l, "gotoTargets", json!({"source": source, "line": 10}));
    assert_eq!(t["body"]["targets"][0]["line"], 10);
    let t = request(&mut l, "gotoTargets", json!({"source": source, "line": 16}));
    assert_eq!(t["body"]["targets"], json!([]), "a line of SUB outer");
}
