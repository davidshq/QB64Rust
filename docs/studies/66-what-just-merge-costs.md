# 66. What `just merge` does, and what each part costs

Written by Claude on 2026-12-16, at the user's request. It walks through `just merge` in order and says, for each
part, how long it takes, where it runs, and who uses its result.

**The times** are those of the last whole merge, 2026-12-16 from 15:28 to 18:23 at `b095cdd2`, with no pass cache.
They come from the worktree's records (`..\qb64rust-full\target\check\*.json` and `history.jsonl`). Where another run
is meant, its date is given. What a step reads, and so what makes it run again, is in `tools\check\steps.py`.

## 1. In short

- **The merge took 2 h 55 min.** The rerun of `sandbox`, its one failure, took 15 minutes more.
- **The steps run one after another, never side by side.** So the merge takes as long as all its steps added up.
- **71% of the time is spent in the suites VM**, mostly building programs with the C++ compiler and running them.
- **Four things take 70%**: the three Windows whole suites (34%), `community` (15%), the program lists (11%) and
  `format-rewrites` (9%).
- **The pass cache can serve half of it** (87 minutes). It is built on the branch `merge-pass-cache` and no merge has
  used it yet. The other 88 minutes stay.
- **`community` is then the largest part left, and Microsoft Defender's scanning in the VM took much of it.** The VM
  now skips the folders in question. On three repositories that cut the checking from 60 s to 21 s (§5.2).

## 2. The order of a run

1. **Start.** `check` refuses when `crates\`, `libqb\` or `tests\` has uncommitted changes, or when the QB64pe clone
   is missing. It hashes the files each step reads. A step that passed in an earlier merge with the same files stands
   and does not run.
2. **The writers**: `wording`, then `update-lists`. They rewrite files that later steps read, so they run first, and
   the rest is planned again after them.
3. **The main run.** What failed last time goes first, then the longest steps. Each step comes after the ones it
   needs, such as `build`. The suites VM starts before its first step and is turned off after its last.
4. **The steps that run alone**: `cli`, then `format-rewrites`.
5. **`sandbox`**, last, in a VM of its own.
6. **End.** The report, a line in `history.jsonl`, and the daily clean-up of `target\`.

A failed step does not stop the run. Only the steps that need it are skipped.

## 3. Where the time goes

| Part | Time | Share | Where | Pass cache |
|---|---|---|---|---|
| Windows whole suites (3 steps) | 59 min | 34% | suites VM | yes |
| `community` | 27 min | 15% | suites VM | no |
| Program lists (5 steps) | 20 min | 11% | suites VM | yes |
| `format-rewrites` | 16 min | 9% | host | no |
| Linux (5 steps) | 11 min | 6% | WSL | 8 of the 11 min |
| Other checks in the VM (7 steps) | 10 min | 6% | suites VM | no |
| `sandbox` | 9 min | 5% | desktop VM | no |
| The quick layer's checks (13 steps) | 8 min | 5% | host | no |
| `cli` | 8 min | 4% | suites VM | no |
| The writers (2 steps) | 4 min | 2% | host | no |
| `wasm-slice` | 2 min | 1% | host | no |
| Records and lists (8 steps) | 1 min | 1% | host | no |
| **Together** | **2 h 55 min** | | | **87 min** |

By place: the suites VM 124 minutes, the host 32, WSL 11, the desktop VM 9.

### The last five whole merges, in minutes

| | 12-06 | 12-09 | 12-13 | 12-16, first | 12-16, second |
|---|---|---|---|---|---|
| Windows whole suites | 35 | 94 | 73 | 56 | 59 |
| `community` | 16 | 18 | 18 | 34 | 27 |
| `format-rewrites` | 7 | 13 | 17 | 12 | 16 |
| Linux | 39 | 15 | 30 | 32 | 11 |
| `sandbox` | 5 | 9 | 9 | 4 | 9 |
| **Whole run** | **179** | **211** | **205** | **196** | **175** |

- On 12-09 two runs of `just quick` went on beside the merge and slowed it (`docs\rules\testing.md`).
- On 12-16, `sandbox` took only 4 minutes in the first run because it failed early, on an expired VM password.
- Release 0.8.0 took both runs of 12-16 and the `sandbox` rerun: 6 h 26 min. Fixes from the review changed the
  compiler after the first run. Since that day the review comes before the merge (`DECISIONS.md` 2026-12-16).

## 4. Each step

"Used by" names what reads the step's output. "The verdict" means that nothing does: only its pass or failure counts.

### 4.1 The writers (host)

| Step | Time | What it does | Used by |
|---|---|---|---|
| `wording` | 128 s | Builds the compiler, then compiles the programs QB64pe rejected and writes `crates\base\src\old_wording.tsv` | `build`, which compiles the table in; the user stages it |
| `update-lists` | 125 s | Runs the `inputs.rs` tests and rewrites the lists of known front-end gaps. 74 s of it builds the tests | `lists`, which holds them to the sources; the user stages them |

### 4.2 The whole suites and what reads them

Each program is translated, built with the C++ compiler, run, and compared with its recording.

| Step | Time | Programs | Used by |
|---|---|---|---|
| `verification-whole` | 2,538 s | 4,748 | `verification-list`, `counts`, `builtins` |
| `corpus-whole` | 606 s | 527 | `corpus-list`, `counts`, `builtins` |
| `upstream-whole` | 404 s | 404 | `upstream-list`, `counts`, `builtins` |

Their coverage records, `target\coverage\merge\*.txt`, also serve `just quick --builtins` later.

The readers run on the host and take 16 s together:

- `verification-list` (7 s), `corpus-list` (1 s) and `upstream-list` (1 s) hold each pass list to the results.
- `counts` (6 s) writes the count blocks in `tests\*\README.md`, which the user stages.
- `builtins` (under 1 s) holds `tests\never_run.list` to the built-ins that ran.

### 4.3 The program lists (suites VM)

Same runner, with smaller lists. Used by: the verdict.

| Step | Time | Programs | What it adds |
|---|---|---|---|
| `nofold` | 588 s | 500 | The slice again, with constant folding off |
| `reference-examples` | 342 s | 348 | The examples of the language reference |
| `differential` | 104 s | 65 | Generated programs, operator by operator |
| `guide-recipes` | 96 s | 48 | The cookbook and the tutorial |
| `guide-topics` | 65 s | 24 | The topic guides, in the edition `next` |

### 4.4 The other steps in the suites VM

| Step | Time | What it does |
|---|---|---|
| `community` | 1,621 s | The front end over 4,143 programs of 68 repositories. Nothing is built |
| `cli` | 469 s | 179 command-line and debugger tests that build programs |
| `libqb-unit` | 241 s | libqb's 29 C++ unit test programs |
| `qbasic` | 129 s | QB64pe's 143 QBasic test programs, compiled only |
| `callsite` | 125 s | 2,650 programs: our C++ against QB64pe's, for the statement under test |
| `coverage` | 52 s | Civil War Strategy's scripts, and the lines they must reach |
| `format-corpus`, `format` | 54 s | The formatter against QB64pe's layout |
| `addprefix` | 11 s | QB64pe's tests of adding the `_` prefix |

Used by: the verdict. `community` also leaves `target\community\results.json`, from which its pass list is updated by
hand.

### 4.5 Linux (WSL)

| Step | Time | What it does |
|---|---|---|
| `linux-sync` | 11 s | Copies the changed files into the Linux copy. The four steps below read that copy |
| `linux-verification` | 447 s | The verification suite. 50 s of it builds the compiler for Linux |
| `linux-tier1` | 126 s | The workspace's Rust tests |
| `linux-upstream`, `linux-corpus` | 55 s | The other two suites |

In the first run of 12-16 the three suites took 1,695 s, against 502 s here. WSL keeps a build cache and the VM does
not, so the second run most likely found most programs already built.

### 4.6 The host's checks

| Step | Time | What it does |
|---|---|---|
| `format-rewrites` | 958 s | Rewrites each of 1,182 programs with the formatter and compares the C++ before and after. One test, on every core |
| `wasm-slice` | 141 s | The web target's slice |
| `tools-check`, `tools` | 157 s | The Python tools' own tests |
| `build` | 83 s | The release compiler, which nearly every later step uses |
| `nextest` | 81 s | 1,174 Rust tests. One of them takes 56 s |
| `wording-check` | 54 s | Holds the new wording table to the recordings |
| `lists` | 52 s | The `inputs.rs` tests, which `update-lists` ran already |
| `reference` | 46 s | The reference's pages against their sources |
| `clippy`, `clippy-linux` | 36 s | Lints |
| `libqb-flags-out` | 20 s | `libqb.cpp` is the same text under every program flag |
| `fmt`, `doc`, `ruff`, `citations`, `demand-corpus`, `demand-upstream` | 7 s | Small checks |

`v37-libs` stood. Used by: the verdict, but for `build`. The two `demand-` reports go only to their logs.

### 4.7 `sandbox` (desktop VM)

27 programs that use the real desktop: dialogs, the clipboard, the mouse, the printer. They run one at a time. Used
by: the verdict.

Its time varies. The programs took 333 s in the merge and 667 s in the rerun, for the same 27 programs. The cause is
not known.

## 5. What costs the time inside the big parts

### 5.1 The suites: the C++ compiler

`verification-whole`, its time added up over its 8 jobs:

| Programs | Number | Time of all jobs | Each |
|---|---|---|---|
| Built and run | 2,173 | 17,876 s | 8.2 s |
| Rejected by the compiler, as they should be | 2,575 | 557 s | 0.2 s |

So 46% of the programs take 97% of the time. On the host, two small programs took about 0.1 s each to translate and 3
to 4 s each to build. The building is the cost, not our compiler. On average 7.3 of the 8 jobs were busy, so better
scheduling would gain little.

The pass cache skips exactly this: a program whose C++, libqb objects and expected files did not change is translated
but not built or run. Two things still run in full:

- **Programs with an `.external` sidecar** (the clock, sound, the desktop, the network): 116 in verification and 100
  in the corpus.
- **Everything, when a change reaches every program**, such as a header of libqb or the code every program gets.

### 5.2 `community`: Defender scanned every file

The step took 1,621 s: 128 s to start the VM and copy files in, and 1,493 s of checking. Programs that take about a
second on the host took up to 100 s. In the runs below, most of the extra time was Microsoft Defender, which scanned each file that the
compiler read or wrote.

**The measurement** (2026-12-16). The check ran three times in the VM on `vga-font-editor`, `qb64-mod-player` and
`p5js.bas` alone: 66 programs, the same results each time. Only what Defender skips was changed:

| Defender skips | Checking | All programs added up | Defender's CPU time |
|---|---|---|---|
| Nothing of ours | 60 s | 467 s | 112 s |
| The cache disk, where the sources are | 38 s | 294 s | 86 s |
| The cache disk and `tester`'s temp folder, where the C++ is written | 21 s | 164 s | 19 s |

| Program | In the merge | Nothing skipped | Both skipped | Host, alone |
|---|---|---|---|---|
| `vga-font-editor/VGAFontEditor.bas` | 101 s | 24 s | 6 s | 1.4 s |
| `p5js.bas/Samples/2D Rendering/arc.bas` | 97 s | 14 s | 4 s | 0.7 s |

**The suites VM skips both folders since that day** (user; `tools\winvm\README.md`, "The suites VM"). The times in
§3 and §4 are from before it.

Not known yet:

- **What the whole step gains.** The same 66 programs took 1,532 s added up in the merge, three times the 467 s of the
  first run here. Why the merge was slower still is not known.
- **What the suites gain.** They build their programs in the same VM.
- **Whether the timeouts end.** `community` failed on them in three of the last five whole merges: 12-09, 12-13 and the
  first of 12-16. `STATUS.md` reports timeouts of `libqb-unit` in the same VM.

The next merge shows all three, with no run of its own.

### 5.3 `format-rewrites`: one test that keeps growing

It took 375 s on 2026-11-13 and 958 s now. It gained one more rewrite to compare (`CallParens`). It
has no cache, and any change under `crates\` runs it again, whole.

## 6. After the pass cache

| | Time |
|---|---|
| The last merge | 175 min |
| What the cache can serve | 87 min |
| What stays | 88 min |

A merge where nearly every program is served should take about 1 h 40 min. That is the estimate in the change's
design, not a measurement. The next merge runs with `--force` to fill the cache, so it takes about 3 hours again. The
merge after it is the first to gain.

Of the 88 minutes that stay, `community` takes 27, `format-rewrites` 16, `sandbox` 9 and `cli` 8. The 27 are from
before the Defender change (§5.2).

## 7. What could be cut next

Claude's proposals. Nothing here is decided or built.

| | What | Could save | Cost or risk |
|---|---|---|---|
| A | **Leave `lists` out of the merge**, since `update-lists` runs the same tests (already a row in `someday\project.md`) | 1 min | None found |
| B | **Cache `format-rewrites` per program**, keyed by the compiler's output for it | Not estimated | Every key needs the translation, which is most of the work, so it may gain little. Measure first |
| C | **Run steps side by side**, such as WSL beside the VM | Up to 11 min | Not advised: they share 8 cores, and load already makes programs miss their timeouts |
| D | **A build cache in the VM** | Little, once the pass cache works | Not advised: about 15 GB, and the pass cache covers nearly the same programs |

**The panel's view**

- *Pragmatic engineer*: wait for the next two merges. The pass cache and the Defender change may be enough.
- *Test engineer*: compare `community` and the suites with §3 at the next merge. Keep C out.
- *Compiler engineer*: B only after a look at which programs take the time.
- *QB64 engineer*: keep `nofold` and `sandbox` whole. They test what no other step does.
- *Rust engineer*: A is a one-line change. Make it with the next edit of `steps.py`.

**Recommendation:** A with the next change to `tools\check`. Look at B only if the merge is still too long after the
first run that uses the cache.
