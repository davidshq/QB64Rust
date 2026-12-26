# Tasks

Standing rules: AGENTS.md.

- [x] 1.1 Measure what a BASIC condition does today, the rounds a second, and a step with a stop inside it; the results
  are in `design.md`
- [x] 1.2 Read and compare conditions in `crates\dap\src\conditions.rs` (D2); verify by unit tests of each form and each
  comparison, on numbers and strings
- [x] 1.3 Judge line and data breakpoints, hit counts and log messages at a stop (D1, D3, D4); verify against the
  scripted backend in `crates\dap\tests\it\values.rs`
- [x] 1.4 Verify on a real build with the test `dap_conditions_in_basic_terms` in `crates\driver\tests\it\cli.rs`, and
  that the other tests of the real debugger still pass
- [x] 1.5 `vscode\README.md`, `vscode\CHANGELOG.md`, `docs\todo\someday\tools.md`, `docs\todo\NOT-DOING.md` and
  `docs\DECISIONS.md`
- [x] 1.6 Report a pause that comes while a condition is checked (D5), and find a condition's local variables when
  libqb changes the watched value; verify against the scripted backend, and with 20 pauses of a real build
- [ ] 1.7 Run `just quick`. The tests of the real debugger on Linux and macOS run at the next merge into `main`
