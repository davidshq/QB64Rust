# Proposal: debugger-conditions

## Why

`vscode\README.md` says that breakpoints take conditions and log points. They did not work with BASIC names (tried on
2026-12-26). The adapter passed them to `lldb`, which reads them as C++. A breakpoint with the condition `i = 500`
stopped at the first pass, with "use of undeclared identifier 'i'" in the Debug Console. A condition that is no code at
all was marked as good.

QB64pe's debugger also has a watchpoint on a value, such as `total > 100`. Ours stopped at every change.

## What Changes

- A condition on a line breakpoint is read in BASIC terms: `i = 500`, `s$ = "done"`, `n > limit`, `found`.
- A data breakpoint ("Break on Value Change") takes a condition on its value: `> 100`.
- A log message shows BASIC variables: `total is {total}`.
- A hit count beside a condition counts the hits where the condition holds.
- A condition that cannot be read, or that names no variable of the program, is refused with the reason.

## Not in this change

- `AND`, `OR`, arithmetic and function calls in a condition. They need the evaluator of `docs\todo\someday\tools.md`.
- Watchpoints on a `STRING` or a `_FLOAT` (`docs\todo\someday\tools.md`).
- Skip lines, which the user dropped on 2026-12-26 (`docs\todo\NOT-DOING.md`).

## Impact

- `crates\dap`: the new file `conditions.rs`; the stops in `step.rs`.
- The spec `editor/debug-adapter`; `vscode\README.md` and `vscode\CHANGELOG.md`.
