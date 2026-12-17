# Design

## Context

See `proposal.md` for why. What the code does today:

- `check merge` calls `execute(root, plan, True, ...)` (`tools\check\check.py`, `run_asked`). The `True` removes
  `--pass-cache` from every command in `command_of`. It also selects the Linux sync's exact form, unless the step
  is planned as `usual`.
- The whole suites (`whole` in `tools\check\steps.py`) run with `--coverage`, which the runner refuses beside
  `--pass-cache`. The Linux ones (`linux_whole`) are bash lines with neither.
- `command_of` returns a bash line as it is, so `--force` leaves the `--pass-cache` inside `linux-slice`.
- A pass is an empty file named by its key. `pass_key` takes the program's C++, the libqb objects it links, the
  toolchain, the source and the expected files.
- `check_list` in the runner and `full_run` in `counts.py` refuse a run that used the cache.

Measured in the merge of 2026-12-16 (11,415 s):

| Steps the pass cache can serve | Seconds |
|---|---|
| `corpus-whole`, `upstream-whole`, `verification-whole` | 3,331 |
| `linux-corpus`, `linux-upstream`, `linux-verification` | 1,695 |
| `nofold`, `reference-examples`, `guide-recipes`, `differential`, `guide-topics` | 1,176 |
| Together | 6,202 (103 min) |

The other 87 minutes do not change. So a merge where nearly every program is served takes about an hour and 40
minutes, if a served program costs what it did on 2026-10-30: 4.5 minutes for the verification list
(`studies\archive\40`). That is an estimate. Task 5.2 measures it.

## Goals / Non-Goals

**Goals:**
- A merge runs the programs a change can affect, and the same checks read the same records as today.
- A wrong pass in the cache is found by the uncached run and cannot come back after it.

**Non-Goals:**
- A pass of `check full` standing for a merge. The reason against it (it may have used the cache) goes away, but
  the whole suites run only in a merge, so little is won.
- Narrower inputs than the two causes in `TODO.md`. `check history` shows which steps to look at next.
- A pass cache for `community`, `cli`, `callsite`, `qbasic` or `format-rewrites`.

## Decisions

### D1. "Forced" and "uncached" stop being the merge's default

`run_asked` passes `a.force` to `execute`, not `True`. `Planned` gets a field `exact`, which `make_plan` sets for
the Linux sync in a merge with no earlier merge's passed sync; it replaces `usual`. `command_of` takes a step's
`forced` form when the run is forced or the step is `exact`.

*Alternative:* a switch `--cached` for the merge. Rejected: the usual command should be the usual case.

### D2. The cache holds the coverage record

A pass file holds the bytes the program appended to the counts file, where today it is empty.

- A helper `remember(args, path, counts)` in the runner replaces the three places that `touch` the file. It
  writes a temporary file and renames it, so that a run cut short leaves no half record.
- A helper `serve(args, path)` replaces the three lookups. It appends the stored bytes under `COVERAGE_LOCK`.
- With `--coverage`, `pass_key` gets one part more, `b"coverage"`. Without it the parts are as they are, so the
  passes of `quick` stay valid.
- A run whose program wrote no record, such as one stopped by an unhandled error, is remembered with none. That
  is what the counts file would get today.

About 2 MB of records come from one merge (`target\coverage\merge`), so the cache stays small.

*Alternative 1:* whole suites without `--coverage`, and records only from the uncached run. Rejected: the
built-ins' check would fail on each new built-in until then, and `--builtins` would narrow by old records.
*Alternative 2:* whole suites without `--coverage` and a second run for the records. Rejected: it runs everything.

### D3. `--pass-cache-refresh` for a forced run

`command_of` adds `--pass-cache-refresh` after the cache's folder where it removes the two arguments today. The
runner computes each key, serves none, writes the passes, and deletes the file of a program that fails.

Removing `--pass-cache`, as today, has a fault once merges use the cache. A program that fails only in the
uncached run keeps its old pass, so the next merge serves it and the failure disappears. A failure must leave the
cache. Computing the key costs one more translation per program.

`linux-slice` and the three Linux whole suites get a `forced` form with the same option.

### D4. Who reads a cached run

- `check_list` drops `pass_cache` from the settings it refuses, and counts `PASSED_BEFORE` as a pass.
- `full_run` in `counts.py` drops it too. `results_block` adds "N not run, passed before" to its sentence.
- Every other condition stays: the same compiler build and runner, a whole run, folding on, inputs older than the
  run.

### D5. The last uncached run

A step's record gets `uncached`, the start of its last run of every program. `run_step` sets it when a forced
run's log holds the line the runner prints at its end, and carries it over otherwise. A run with failures counts:
their passes left the cache (D3), so the next merge runs them. A run cut short prints no such line. A function `uncached_line(root)` gives the
oldest over the six whole suites. `check merge` prints it after the plan, and `status` at its end, in a tree where a merge ran: the dates are in that tree.

The limit of 30 days is a constant, `UNCACHED_DAYS`. A toolchain upgrade needs no rule: it changes every key
(D6). The skill `release` names the line. When a run is due, Claude proposes it for after the release, at a time
the user does not need the machine, such as overnight. When no whole suite has a date, no uncached run is on
record, and the merge itself is run with `--force`.

*Alternative:* `check merge` runs uncached by itself when due. Rejected: a run would take three hours instead of
under two without anyone having chosen it.

### D6. The toolchain part of the key on Linux

`toolchain_stamp` lists the files of `<folder>\bin`. For the system's toolchain `qb64rust toolchain path` prints
`/usr/bin`, and `/usr/bin/bin` does not exist (checked in WSL, 2026-12-16). So the stamp is only the folder's
name. When its second line starts with `system:`, the stamp becomes the first lines of `g++ --version`,
`make --version` and `ldd --version` (macOS: `clang++` and `make`). The Linux passes are made again once.

### D7. A need that only orders

`Step` gets `after: tuple[str, ...]`, beside `needs`. `with_needs`, `order` and `execute` treat the two alike.
`inputs_of` reads only `needs`. The steps `linux-tier1`, `linux-slice` and the three Linux whole suites move
`linux-sync` from `needs` to `after`.

This is sound when two things hold:
1. **The step's own inputs name all it reads.** For the suites, the Windows steps' inputs are held by
   `test_every_file_a_suite_reads_is_an_input_of_its_step`, and the Linux steps take the same globs. But
   `linux-tier1` runs `cargo test`, the tests of `inputs.rs` included, and its inputs lack what those read: the
   recordings and `DIVERGENCES-QB64PE.md`. The sync's fingerprint has hidden that. It gets the inputs of `lists`.
2. **Every such input is an input of the sync**, or the step would read an old copy. `linux-sync` gets
   `DIVERGENCES-QB64PE.md`. A new test, `test_the_sync_takes_every_input_of_the_linux_steps`, holds it.

`TODO.md` asks for the test the other way round: that each step's inputs cover every file the sync copies. That
cannot hold, since the sync copies every suite and each step reads one.

### D8. Snapshots

`cli` and `format-rewrites` take back `crates/*/tests/it/snapshots/**`. They run only `#[ignore]` tests. Of the
681 snapshots, none has a `source:` file that holds one (checked 2026-12-16: `frontend.rs`,
`language_features.rs`, `features.rs`, `symbols.rs`, `lexer.rs` and `parser.rs`). A test in `test_check.py` reads
every snapshot's `source:` line and fails when that changes.

`TODO.md` asks `check` to read the `source:` line while planning. The glob with a test gives the same result with
no code in the planner, and it fails in `just quick`, before a stale pass can stand.

### D9. A failed test of `cli` runs once more

`cli` runs `cargo test` with `--ignored`, which has no retry. It failed in five runs, each on one or two
tests that time or drive the debugger, and each passed alone. The four runs of 2026-12-09 failed on
`dap_step_in_on_lines_without_a_call`, `debug_next_steps_by_line` and `a_timeout` (twice), and the merge
of 2026-12-16 on `collection_program_other_builds` (`target\check\logs\failed\cli-*.log`). The user's rule
of 2026-12-08 says such a failure needs nothing (`docs\rules\testing.md` rule 6). This makes `check` act on
it, so that a merge does not fail on it.

- `Step` gets `retry_failed: int`, the most failed tests to run again; `cli` sets 3.
- When such a step fails, `run_step` reads the names under libtest's last `failures:` heading in its log.
  It runs them once more, in the same place (host or VM), with the step's command up to `--`, then
  `-- --ignored --exact <names>`. The output goes on in the same log.
- The step passes when the second run passes. Its record and its line in the report name the tests run
  again: `passed; run again: <names>`.
- No second run when the log names no failed test (the test binary crashed or was not built), or more than
  three. Many failures at once point to a real fault, and a crash is never forgiven.

*Alternative 1:* run `cli` under nextest, whose `retries` exists. Rejected: nextest runs each test in a
process of its own and many at once. The debugger tests were written for libtest's threads, and the
workspace's profile sets `flaky-result = "fail"`, which would fail the step anyway.
*Alternative 2:* a retry inside each slow test. Rejected: the faults are in no one test, and the list would
grow by hand.

## Risks / Trade-offs

- **A retry hides an intermittent fault in the debugger or the CLI.** → The tests run again are named in
  the report and the record. A test that fails twice in a row still fails the step.

- **A fault that depends on time or load is seen later**, up to the next uncached run. `m10_screen_10` was found
  that way. → The `.external` programs, 316 sidecars, run at every merge. The uncached run has a date that
  `check` prints.
- **An input missing from the key gives a wrong pass.** → The same key has served `just quick` since November.
  The uncached run finds such a pass and D3 removes it.
- **A release can ship between two uncached runs.** → This is the trade the change makes. `just merge --force`
  remains for a large release.
- **The uncached run is put off.** → The line appears at every merge and in `just status`.
- **A step of the Linux family reads a file its inputs miss**, now that the sync's fingerprint no longer covers
  it. → D7's first point, and the uncached run.

## Migration Plan

1. The fingerprints of the Linux steps, `cli` and `format-rewrites` change once, so they run at the next merge.
2. The first merge fills the cache for the coverage builds and takes as long as today's. It is run with
   `--force`, so that it also sets the first uncached date.
3. To go back, run `just merge --force` each time. Nothing has to be undone.
