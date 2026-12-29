"""The steps of `check` (tools/check/README.md): each one's command, the files it reads and the steps it needs first.

This list is the specification of what a result rests on (design D3 of the OpenSpec change testing-reset): a step's
fingerprint is taken over the files its `inputs` globs match, and a passing result stands while that fingerprint is
unchanged. A glob left out here makes a stale pass stand, so test_check.py holds every glob to at least one file,
and each runner suite's step to every file a `--list-only` run of it names.

Globs are repo-relative with `/`: `*` stays within a folder, `**` crosses folders, and a glob starting with `!`
takes back files an earlier glob matched. `external` names inputs outside the repository (check.py,
`EXTERNALS`): the C++ toolchain and the reference clone.
"""

from __future__ import annotations

from dataclasses import dataclass, field, replace

QUICK = "quick"
FULL = "full"
# The merge into main: every step but those its whole suites stand for (MERGE_REPLACES), always run again, and the
# steps of its own, which regenerate files (the lists, the wording table, the coverage records, the count blocks)
# and hold the pass lists and the built-ins' list to the whole suites' results.
MERGE = "merge"
# No layer: a step that runs only when named (`check <step>`), never in `quick`, `full` or `merge`. The whole wasm
# family takes hours, and the user wants such runs on a schedule, not after each change (DECISIONS.md 2026-11-20).
NAMED = "named"

RUNNER = "tools/legacy_tests/run_legacy_tests.py"
EXE = "target/release/qb64rust.exe"
# Every runner suite builds with the build cache and remembers passes; the pass cache's key is the program's build
# inputs (design D1), so a hit neither builds nor runs.
CACHES = (
    "--jobs",
    "8",
    "--build-cache",
    "target/build-cache",
    "--pass-cache",
    "target/pass-cache-2",
)

# What `cargo` builds the compiler and its tests from.
RUST = (
    "crates/**",
    "Cargo.toml",
    "Cargo.lock",
    "rust-toolchain.toml",
    ".cargo/config.toml",
    "clippy.toml",
    "rustfmt.toml",
    "vscode/snippets/**",  # the language server holds them (crates/lsp/src/closing.rs)
    "!crates/**/*.md",
)
# What the release build is made from: not the crates' integration tests, which only cargo's tests build.
BUILT = RUST + ("!crates/*/tests/**",)
# What the `lists` step (crates/driver/tests/it/inputs.rs) is built from: the release build's files and the parts of
# the driver's test binary that inputs.rs is compiled with.
LISTS_RUST = BUILT + (
    "crates/driver/tests/it/main.rs",
    "crates/driver/tests/it/inputs.rs",
    "crates/driver/tests/it/support/**",
)
# libqb, this project's runtime: what every built program links.
LIBQB = ("libqb/**",)
# The part of libqb that a window program with a keyboard, a mouse, dialogs and SHELL uses, for `self-build-ide`.
# Without libqb.cpp, on purpose: it changes so often that the step would nearly always
# be to run. A change there to what the IDE uses is a reason to name the step by hand.
IDE_LIBQB = (
    "libqb/internal/c/libqb/src/window-gui.cpp",
    "libqb/internal/c/libqb/src/main-thread-gui.cpp",
    "libqb/internal/c/libqb/src/glut-emu.cpp",
    "libqb/internal/c/libqb/src/key*.cpp",
    "libqb/internal/c/libqb/src/input.cpp",
    "libqb/internal/c/libqb/src/mouse.cpp",
    "libqb/internal/c/libqb/src/screen.cpp",
    "libqb/internal/c/libqb/src/display.cpp",
    "libqb/internal/c/libqb/src/text-output.cpp",
    "libqb/internal/c/libqb/src/hardware-rendering.cpp",
    "libqb/internal/c/libqb/src/fonts.cpp",
    "libqb/internal/c/libqb/src/qb64rust-utf8.cpp",
    "libqb/internal/c/libqb/src/shell.cpp",
    "libqb/internal/c/libqb/include/window.h",
    "libqb/internal/c/libqb/include/main-thread.h",
    "libqb/internal/c/libqb/include/glut-emu.h",
    "libqb/internal/c/libqb/include/key*.h",
    "libqb/internal/c/libqb/include/mouse.h",
    "libqb/internal/c/libqb/include/font.h",
    "libqb/internal/c/libqb/include/display-frame.h",
    "libqb/internal/c/libqb/include/gui.h",
    "libqb/internal/c/libqb/include/clipboard.h",
    "libqb/internal/c/libqb/include/shell.h",
    "libqb/internal/c/libqb/include/qb64rust-fonts.h",
    "libqb/internal/c/libqb/include/qb64rust-hardware-rendering.h",
    "libqb/internal/c/libqb/include/qb64rust-screen0.h",
    "libqb/internal/c/libqb/include/qb64rust-utf8.h",
    "libqb/internal/c/parts/core/glfw/**",
    "libqb/internal/c/parts/gui/**",
    "libqb/internal/c/parts/os/clipboard/**",
)
# The runner and what it runs programs with.
RUNNER_FILES = ("tools/legacy_tests/*.py", "tools/legacy_tests/*.txt", "tools/screen/**")
# The files the Rust tests read outside crates/ (the integration tests' reads, crates/*/tests), but not the
# recordings of the program suites, which only `lists` (crates/driver/tests/it/inputs.rs) reads: a new recording
# plans `lists` and its suite's programs, not the workspace's tests (spec testing/check-workflow).
RUST_TEST_READS = (
    "tests/frontend/**",
    "tests/format/**",
    "tests/differential/**",
    "tests/snippets/**",
    "tests/unit_tests/**",
    "tests/programs/**",
    "tests/callsite/**",
    "tests/upstream/root/**",
    "tests/upstream/compile_tests/**/*.bas",
    "tests/corpus/**/*.bas",
    "tests/corpus/*.list",
    # editions::guide_programs_compile_in_the_next_edition (OpenSpec change edition-next, design D9), and its test of
    # the topic programs with their `.files` folders.
    "tests/guide/**/*.bas",
    # guide_transcripts: the topic guides' transcripts, and the files their commands run beside (OpenSpec change
    # guide-topics, design 5).
    "tests/guide/topics/**",
    # skill.rs compiles the programs of the skill for coding agents.
    "skills/**",
    "tests/*.list",
    # grammar.rs: the grammar, the chapters' rule names, the list of known differences and its programs (OpenSpec
    # change language-specification, designs D4 and D6).
    "docs/specification/**",
    "tests/specification/**",
    "verification/v15_builtin_names.txt",
    "verification/v19_proc_names.txt",
    "verification/v52_builtin_name_suffixes.txt",
)
# What inputs.rs reads besides its binary's sources: every program suite's files and recordings, and
# DIVERGENCES-QB64PE.md for the rows a `.divergences` sidecar names. With the reference clone (`external`).
LISTS_READS = (
    "tests/**",
    "verification/**",
    "!verification/*.exe",
    "docs/divergences/DIVERGENCES-QB64PE.md",
)
# The snapshots of the Rust tests. The steps that run only ignored tests (`cli`, `format-rewrites`) take them back:
# no file of a snapshot's `source:` line holds an ignored test, which test_check.py holds (OpenSpec change
# merge-pass-cache, design D8).
SNAPSHOTS = "!crates/*/tests/it/snapshots/**"


# What the Python tools' tests read in tools/.
TOOL_FILES = ("tools/**/*.py", "tools/**/*.txt", "tools/**/*.json")
# The version of ruff the `ruff` step runs. Raise it in a change of its own, with what its new rules find, and
# turn off in `.pylintrc.toml` the pylint messages that its new rules repeat.
RUFF = "0.17.6"


@dataclass(frozen=True)
class Step:
    """One step of `check`: its name and layer, its command, the files that make it run, the steps
    it needs, and how and where it runs. The comments on the fields say what each one does."""

    name: str
    layer: str
    # The command as arguments; a str is run by bash (the WSL steps).
    command: tuple[str, ...] | str
    inputs: tuple[str, ...]
    needs: tuple[str, ...] = ()
    external: tuple[str, ...] = ()
    # Steps it runs after, and not after a failed one, as with `needs`, but whose fingerprints are not part of its
    # own (OpenSpec change merge-pass-cache, design D7): the Linux sync, which copies what the step reads, so that
    # a step whose own inputs did not change stands after a sync that ran for another step's file.
    after: tuple[str, ...] = ()
    # A runner suite whose programs a change can be narrowed to (check.py, `narrow`): the runner's suite and the
    # list it runs.
    suite: str | None = None
    program_list: str | None = None
    # Lists whose rows each name one program first (`<name><TAB><reason>`): a changed row narrows to its program.
    side_lists: tuple[str, ...] = ()
    # Run with nothing beside it (its window takes the screen).
    alone: bool = False
    # A writer of the merge: it writes files the others read or build in, so `check merge` runs the writers as a
    # plan of their own and plans the rest after them (check.py, `main`).
    first: bool = False
    # Run after its needs whatever their result (not when one was skipped): it reads what they wrote, not their
    # verdict (a whole suite with one failure still has results to hold the pass lists to).
    after_failure: bool = False
    env: dict[str, str] = field(default_factory=dict)
    # The command under `--force`, when it differs: the exact form of a step whose usual form trusts something a
    # forced run does not (linux-sync's modification times, a Linux suite's pass cache). The merge takes the sync's
    # exact form in a tree with no earlier merge's passed sync (check.py, `Planned.exact`).
    forced: str | None = None
    # The most failed tests that run once more when the step fails, each named in its record (`cli`; OpenSpec change
    # merge-pass-cache, design D9). The step's command must be `cargo test … -- …`, whose libtest names them.
    retry_failed: int = 0
    # The command that judges the step's stored results again under today's known lists, without a run (a whole
    # suite's `--rejudge`; check.py, `can_rejudge`; OpenSpec change check-rejudge, design D2).
    rejudge: tuple[str, ...] | str | None = None
    # It builds and runs programs, so it may run in the suites VM as well as on the host (`--where`; OpenSpec change
    # vm-suites, design D9). Its command must then be a tuple.
    vm: bool = False
    # The files that steps after it read, copied from the VM's tree to the host's when it ran there (design D8). A
    # runner's results file (`*.json`) brings the files of the programs that failed in it too, for their logs.
    # Executables are never copied.
    outputs: tuple[str, ...] = ()
    # Files removed (and their folder made) before the step runs, in the place it runs: a record that the step adds
    # to and that must hold this run's alone.
    clears: tuple[str, ...] = ()
    # A command run in the VM before the step's own, for what the tree's copy lacks: files git ignores, which the
    # copy does not carry (design D9).
    vm_first: tuple[str, ...] | None = None
    # The least time the step may take in the VM, above check.py's VM_LIMIT_FLOOR: for a step whose first run is
    # known to take longer than that floor (wasm-verification).
    vm_limit_floor: int = 0


# What a wasm step reads: the release build, libqb, the runner and wasm_slice.py, the browser
# launcher, the lists, and the verification programs with their recordings.
WASM_READS = (
    BUILT
    + LIBQB
    + RUNNER_FILES
    + (
        "tools/wasm/**",
        "tests/wasm/**",
        "tests/verification/**",
        "verification/**",
        "!verification/*.exe",
    )
)
# The wasm family's own results folder, so that its results-verification.json never stands for the Windows
# family's, which the merge's lists are held to.
WASM_RESULTS = "target/legacy-tests/wasm"

# The format oracle's test that compares the C++ of every rewrite, run by `format-rewrites` alone.
REWRITES = "format_oracle::rewrites_give_the_same_cpp"


def runner(suite: str, *extra: str) -> tuple[str, ...]:
    """The command that runs a suite of the test runner with the release compiler."""
    return ("python", RUNNER, "--suite", suite, "--qb64", EXE, *extra)


# The runner's results folder unless a step gives its own (`--results`). A run of a list writes results-partial.json
# there, a whole suite results-<suite>.json.
RESULTS = "target/legacy-tests"


def results(name: str, folder: str = RESULTS) -> tuple[str, ...]:
    """A step's results file in the runner's results folder, as a step's outputs."""
    return (f"{folder}/{name}.json",)


# The v37 programs' libraries: git-ignored, so the VM's copy of the tree has none, and a verification step builds
# them there first.
V37_LIBS = ("python", "verification/v37_lib/build_libs.py")


# The coverage records of the merge's whole suites, one file each, which check.py's libqb narrowing reads.
COUNTS = "target/coverage/merge"
# (step, runner suite, pass list): the merge's whole suites, and the list each stands for.
WHOLE = (
    ("corpus", "corpus", "tests/corpus/slice.list"),
    ("upstream", "compile", "tests/upstream/pass.list"),
    ("verification", "verification", "tests/verification/pass.list"),
)
# The steps the merge leaves out: its whole suites run every program of their lists, and write the results that
# `--check-list` reads, which a run of a list would replace.
MERGE_REPLACES = frozenset({"slice", "upstream", "verification", "linux-slice"})


def counts_of(name: str) -> str:
    """The coverage counts file of one of the merge's whole suites."""
    return f"{COUNTS}/{name}.txt"


def whole(name: str, suite: str) -> tuple[str, ...]:
    """The command of a merge's whole suite: eight jobs, the build and pass caches, and coverage counts
    written to the step's own file."""
    # The programs add to the counts file: the step clears it first (`clears`), so it holds this run's alone. A
    # program the pass cache serves adds the record it was remembered with (OpenSpec change merge-pass-cache,
    # design D2).
    return runner(suite, *CACHES, "--coverage", counts_of(name))


# The Linux steps run in WSL, in this tree's Linux copy (tools/linux/run.sh; one copy per source tree, named by
# tools/linux/copy.sh, OpenSpec change linux-sync-per-tree, design D1). `$(pwd -W)` is Git bash's Windows path
# of the tree, which `wsl --cd` takes; the command after run.sh is one single-quoted argument.
LINUX_SYNC = 'wsl --cd "$(pwd -W)" -e bash tools/linux/sync.sh'
IN_COPY = 'wsl --cd "$(pwd -W)" -e bash tools/linux/run.sh '
# What the Linux steps are run through: a change to the rule runs them again.
LINUX_SCRIPTS = ("tools/linux/copy.sh", "tools/linux/run.sh")


# The pass cache of the Linux copy, and what its forced form adds: every program is run, the passes are remembered
# and a failure's pass is removed (OpenSpec change merge-pass-cache, design D3).
LINUX_PASS_CACHE = "--pass-cache target/pass-cache-2"
REFRESH = "--pass-cache-refresh"
# How the runner's line at the end of such a run starts, whether programs failed or not (run_legacy_tests.py).
REFRESHED = f"{REFRESH}: every program of "


def linux_whole(suite: str, refresh: bool = False) -> str:
    """The bash command of a whole suite in the Linux copy: it builds the compiler (and the v37
    libraries for verification) first, then runs the suite with the pass cache, refreshed when asked."""
    # Each builds first, so that none runs an older build beside another's: cargo builds nothing when it is current.
    # The sync copies no git-ignored file, so the v37 programs' libraries are built in the copy.
    libs = "python3 verification/v37_lib/build_libs.py && " if suite == "verification" else ""
    return (
        f"{IN_COPY}'cargo build --release --locked && {libs}{linux_runner(suite)} --jobs 8 "
        f"--build-cache target/build-cache {LINUX_PASS_CACHE}{' ' + REFRESH if refresh else ''}'"
    )


def linux_slice(refresh: bool = False) -> str:
    """The bash command of the slice list in the Linux copy, with the pass cache, refreshed when asked."""
    return (
        f"{IN_COPY}'cargo build --release --locked && {linux_runner('corpus')} --jobs 8 "
        f"--build-cache target/build-cache {LINUX_PASS_CACHE}{' ' + REFRESH if refresh else ''} "
        "--list tests/corpus/slice.list'"
    )


def linux_runner(suite: str) -> str:
    """The bash command of the test runner for a suite in the Linux copy."""
    # The compile suite reads the reference clone beside the Windows tree: there is none beside the copy.
    root = ' --qb-root "$QB64RUST_TREE/../QB64pe"' if suite == "compile" else ""
    return f"python3 tools/legacy_tests/run_legacy_tests.py --suite {suite} --qb64 target/release/qb64rust{root}"


# What libqb's C++ unit tests read (tools/libqb/unit_tests.py, which imports same.py, libqb_lcov.py and
# mesa_dlls.py). The documents of tests/libqb/ are no input: the coverage steps write two of them.
LIBQB_UNIT_READS = (
    "tests/libqb/**",
    "!tests/libqb/**/*.md",
    "tools/libqb/unit_tests.py",
    "tools/libqb/same.py",
    "tools/coverage/libqb_lcov.py",
    "tools/legacy_tests/press_any_key.py",
    "tools/legacy_tests/mesa_dlls.py",
)

# The lists that only judge a run, never change what a program does: a step whose inputs differ from its last run
# only in these has its stored results judged again (`Step.rejudge`; OpenSpec change check-rejudge, design D2).
# They must name every file the runner's `known_lists` reads (test_check.py holds them to it).
JUDGE_LISTS = (
    "tools/legacy_tests/known_failures.txt",
    "tests/*/known.list",
    "tests/*/known.linux.list",
)


# `nextest` and `lists` split the workspace's tests by whether a test is inputs.rs's (the folded driver binary's
# module `inputs`); without cargo-nextest, `nextest` falls back to `cargo test` (FALLBACK), inputs.rs's tests too.
NOT_INPUTS = "not (package(qb64rust-driver) & test(/^inputs::/))"

STEPS: tuple[Step, ...] = (
    Step("fmt", QUICK, ("cargo", "fmt", "--all", "--check"), RUST),
    Step("build", QUICK, ("cargo", "build", "--release"), BUILT),
    # Warnings fail the step, as in CI's `rust.yml`: the workspace's lints are at `warn`.
    Step(
        "clippy",
        QUICK,
        ("cargo", "clippy", "--workspace", "--all-targets", "--", "-D", "warnings"),
        RUST,
    ),
    # The same lints for Linux, checked from Windows: code under `cfg(windows)` or `cfg(unix)` differs, so a
    # helper whose callers are all Windows-only is dead code there (CI's `linux` job found one, 2026-11-07).
    # A check only, with no linking, so no Linux C++ toolchain is needed. The target is in rust-toolchain.toml.
    Step(
        "clippy-linux",
        QUICK,
        (
            "cargo",
            "clippy",
            "--workspace",
            "--all-targets",
            "--target",
            "x86_64-unknown-linux-gnu",
            "--",
            "-D",
            "warnings",
        ),
        RUST,
    ),
    Step(
        "nextest",
        QUICK,
        ("cargo", "nextest", "run", "--workspace", "--locked", "--no-fail-fast", "-E", NOT_INPUTS),
        RUST + RUST_TEST_READS + LIBQB + (".config/nextest.toml",),
    ),
    Step(
        "lists",
        QUICK,
        # Under `cargo test`, not nextest: inputs.rs computes the outcome of every input once per process and its
        # tests share it, so nextest's process per test took 85 s against 33 s (2026-10-31).
        ("cargo", "test", "-p", "qb64rust-driver", "--locked", "--test", "it", "inputs::"),
        # The crates' sources, not their tests: a test file other than inputs.rs (and the binary's `main.rs` and
        # `support`, which it is built with) changes nothing inputs.rs computes. It reads the reference clone's
        # qbasic test cases and sources too (LISTS_READS).
        LISTS_RUST + LISTS_READS,
        external=("clone",),
    ),
    Step("doc", QUICK, ("cargo", "test", "--workspace", "--locked", "--doc"), RUST),
    # The Python tools' tests in two steps, so that a change to one tool does not wait for check's own tests,
    # about 80 s of the 100 s of all of them (2026-11-04). No other folder's tests import tools/check.
    Step(
        "tools",
        QUICK,
        ("python", "tools/check/tool_tests.py", "--except", "check"),
        TOOL_FILES + ("!tools/check/**", "tools/check/tool_tests.py"),
    ),
    Step(
        "tools-check",
        QUICK,
        ("python", "tools/check/tool_tests.py", "--only", "check"),
        # check.py and its tests read these folders' files: the runner and its lists, the coverage records'
        # reader, and the scripts of the Linux, sandbox and VM steps. Not their documents.
        tuple(
            f"tools/{folder}/**"
            for folder in (
                "check",
                "coverage",
                "legacy_tests",
                "linux",
                "sandbox",
                "winvm",
            )
        )
        + ("!tools/**/*.md",),
    ),
    # libqb's C++ unit tests (tests/libqb/): QB64pe's tests/c, each built with the libqb sources it tests, and the
    # tests of tests/libqb/whole/, built by the compiler against the whole libqb. About 20 s on the host; it runs
    # when libqb, the compiler or the tests change. The loopback checks of whole/network listen, so they run only
    # in the VM: in `just full` and `just merge`, or with --where vm.
    Step(
        "libqb-unit",
        QUICK,
        ("python", "tools/libqb/unit_tests.py", "--qb64", EXE),
        BUILT + LIBQB + LIBQB_UNIT_READS,
        needs=("build",),
        external=("toolchain",),
        vm=True,
    ),
    # libqb.cpp is one object for every program, so its text must not depend on a program's flags: same.py
    # preprocesses it with every flag and with none (OpenSpec change libqb-flags-out, design D1). A few seconds; the
    # compiler only names the toolchain. Its inputs are all of libqb, since libqb.cpp includes headers across it.
    Step(
        "libqb-flags-out",
        QUICK,
        ("python", "tools/libqb/same.py", "--flags-out", "--qb64", EXE),
        BUILT + LIBQB + ("tools/libqb/same.py",),
        needs=("build",),
        external=("toolchain",),
    ),
    # libqb's own sources compiled with clang's warnings for a variable read before it is set, as errors
    # (OpenSpec change libqb-static-locals, design D4). About 12 s on the host; the compiler only names the
    # toolchain, and same.py gives each unit's flags.
    Step(
        "libqb-uninitialized",
        QUICK,
        ("python", "tools/libqb/uninitialized.py", "--qb64", EXE),
        BUILT + LIBQB + ("tools/libqb/uninitialized.py", "tools/libqb/same.py"),
        needs=("build",),
        external=("toolchain",),
    ),
    # Ruff's lint and format check of the repository's Python, at a pinned version, so that a new release with new
    # default rules does not fail a run by itself. `uvx` fetches that version once and keeps it in uv's cache.
    Step(
        "ruff",
        QUICK,
        f"uvx ruff@{RUFF} check . && uvx ruff@{RUFF} format --check .",
        ("**/*.py", "ruff.toml", "!docs/studies/archive/**"),
    ),
    # No local path and no stray control byte in any file git tracks or would track, before it is staged
    # (tools/repo_check/check_repo.py). Every file is an input, so nearly every change runs it: 15 to 30 s
    # (user, DECISIONS.md 2026-12-24).
    Step(
        "repo-check",
        QUICK,
        ("python", "tools/repo_check/check_repo.py", "--untracked"),
        ("**",),
    ),
    # The language reference's pages against their sources, and which forms of each page's words compile
    # (tools/reference/README.md; OpenSpec change language-reference). Not every file a page's `src:` names is an
    # input: a recording that is removed or renamed is found at the step's next run, so that a new recording does
    # not plan this step.
    Step(
        "reference",
        QUICK,
        ("python", "tools/reference/reference.py", "--check", "--compiler", EXE),
        BUILT
        + (
            "docs/reference/**",
            # The guide's pages and recipes, which the same check reads (OpenSpec change guide-cookbook).
            "docs/guide/**",
            "tests/guide/**",
            "docs/divergences/DIVERGENCES-QB64PE.md",
            "docs/divergences/DIVERGENCES-QB45.md",
            # A family's line, which a page's source `v22` names (reference.py, VERIFICATION_README).
            "verification/README.md",
            "tests/reference/**",
            "tests/callsite/**",
            "openspec/specs/**",
            "tools/reference/**",
            "tools/builtins/builtins.json",
            "vscode/syntaxes/qb64rust.tmLanguage.json",
        ),
        needs=("build",),
    ),
    # The line numbers the reference's pages cite, against the cited files' changes since HEAD: it fails when lines
    # were added or removed above a citation and tools/reference/shift_citations.py has not moved it
    # (tools/reference/README.md, "When cited lines move"). The pages cite files under libqb/ and crates/ only.
    Step(
        "citations",
        QUICK,
        ("python", "tools/reference/shift_citations.py", "--check"),
        ("docs/reference/**", "libqb/**", "crates/**", "tools/reference/shift_citations.py"),
    ),
    # The language specification's rules against their sources and tests, its chapters' grammar against grammar.md,
    # and the form of its sections (tools/specification/README.md; OpenSpec change language-specification). It
    # reads the divergence rows and the specs through reference.py. Not every file a rule's `src:` or `test:` names
    # is an input, as for `reference`.
    Step(
        "specification",
        QUICK,
        ("python", "tools/specification/specification.py", "--check"),
        (
            "docs/specification/**",
            "openspec/specs/**",
            "docs/divergences/DIVERGENCES-QB64PE.md",
            "docs/divergences/DIVERGENCES-QB45.md",
            "tools/specification/**",
            "tools/reference/reference.py",
        ),
    ),
    Step(
        "slice",
        QUICK,
        runner("corpus", *CACHES, "--pass-list", "--list", "tests/corpus/slice.list"),
        BUILT + LIBQB + RUNNER_FILES + ("tests/corpus/**", "tests/upstream/root/**"),
        needs=("build",),
        external=("toolchain",),
        suite="corpus",
        program_list="tests/corpus/slice.list",
        vm=True,
        outputs=results("results-partial"),
    ),
    Step(
        "upstream",
        FULL,
        runner("compile", *CACHES, "--pass-list", "--list", "tests/upstream/pass.list"),
        BUILT + LIBQB + RUNNER_FILES + ("tests/upstream/**",),
        needs=("build",),
        external=("toolchain", "clone"),
        suite="compile",
        program_list="tests/upstream/pass.list",
        vm=True,
        outputs=results("results-partial"),
    ),
    # The libraries the v37 programs link, built into verification/ with the reference clone's C compiler. A source
    # edit builds them again, and `verification` after it, which takes this step's fingerprint: the libraries are
    # git-ignored, so no fingerprint holds them, and libraries deleted by hand are built again by
    # `just check v37-libs`. `clone` sees the clone's commit, not its compiler (ignored there); `toolchain` the
    # programs link with. In the quick layer, which runs the verification programs a change reaches.
    Step(
        "v37-libs",
        QUICK,
        V37_LIBS,
        ("verification/v37_lib/**",),
        external=("clone", "toolchain"),
    ),
    Step(
        "verification",
        FULL,
        runner("verification", *CACHES, "--pass-list", "--list", "tests/verification/pass.list"),
        BUILT
        + LIBQB
        + RUNNER_FILES
        + ("verification/**", "!verification/*.exe", "tests/verification/**"),
        needs=("build", "v37-libs"),
        external=("toolchain",),
        suite="verification",
        program_list="tests/verification/pass.list",
        side_lists=("tests/verification/known.list", "tests/verification/known.linux.list"),
        vm=True,
        outputs=results("results-partial"),
        vm_first=V37_LIBS,
    ),
    Step(
        "callsite",
        FULL,
        ("python", "tools/callsite/callsite.py", "--jobs", "8", "--wait"),
        BUILT
        + (
            "tools/callsite/**",
            "tools/legacy_tests/digest.py",
            "tests/callsite/**",
            "tests/upstream/root/**",
        ),
        needs=("build",),
        external=("clone",),
        vm=True,
    ),
    # qb64rust builds QB64pe itself, and the result translates QB64pe's source as the original does
    # (tools/self_build/README.md).
    Step(
        "self-build",
        FULL,
        ("python", "tools/self_build/self_build.py"),
        BUILT
        + LIBQB
        + (
            "tools/self_build/self_build.py",
            "tools/legacy_tests/compiler_copy.py",
            "tools/legacy_tests/digest.py",
        ),
        needs=("build",),
        external=("toolchain", "clone"),
        vm=True,
    ),
    # In the VM, the test binary built on the host runs there (check.py, `cli_binary`; design D9): it is not
    # `cargo test`, and outside it every path the binary holds is the host tree's, which is the copy's too (D5).
    # Without the format oracle's C++ comparison, which has a step of its own (`format-rewrites`).
    Step(
        "cli",
        FULL,
        (
            "cargo",
            "test",
            "-p",
            "qb64rust-driver",
            "--locked",
            "--test",
            "it",
            "--",
            "--ignored",
            "--skip",
            REWRITES,
        ),
        RUST
        + LIBQB
        + (
            "verification/**",
            "!verification/*.exe",
            "tests/corpus/slice/**",
            "tests/upstream/root/**",
            SNAPSHOTS,
        ),
        external=("toolchain", "clone"),
        alone=True,
        vm=True,
        # Its tests that time or drive the debugger failed now and then under load, and passed alone (design D9).
        retry_failed=3,
    ),
    # The C++ of the formatter's rewrites (format-statement-lines, design D9): a thread on every core for 375 s on the
    # host. Inside `cli` it starved the tests beside it, which have deadlines: in the suites VM a test of 120 s failed,
    # a window's close was lost, and on 2026-11-13 the step stalled until it was stopped. It builds and runs nothing,
    # so it runs on the host, alone.
    Step(
        "format-rewrites",
        FULL,
        (
            "cargo",
            "test",
            "-p",
            "qb64rust-driver",
            "--locked",
            "--test",
            "it",
            "--",
            "--ignored",
            "--exact",
            REWRITES,
        ),
        RUST
        + (
            "tests/format/**",
            "tests/corpus/**",
            "tests/upstream/compile_tests/**",
            "tests/snippets/**",
            "tests/programs/**",
            SNAPSHOTS,
        ),
        alone=True,
    ),
    Step(
        "qbasic",
        FULL,
        runner("qbasic", "--jobs", "8", "--wait"),
        BUILT + LIBQB + RUNNER_FILES,
        needs=("build",),
        external=("toolchain", "clone"),
        vm=True,
        outputs=results("results-qbasic"),
    ),
    Step(
        "addprefix",
        FULL,
        runner("addprefix", "--wait"),
        BUILT + LIBQB + RUNNER_FILES,
        needs=("build",),
        external=("toolchain", "clone"),
        vm=True,
        outputs=results("results-addprefix"),
    ),
    Step(
        "format",
        FULL,
        runner("format"),
        BUILT + RUNNER_FILES,
        needs=("build",),
        external=("clone",),
        vm=True,
        outputs=results("results-format"),
    ),
    Step(
        "format-corpus",
        FULL,
        runner("format-corpus", "--jobs", "8"),
        BUILT + RUNNER_FILES + ("tests/format/**", "tools/format/**"),
        needs=("build",),
        vm=True,
        outputs=results("results-format-corpus"),
    ),
    Step(
        "differential",
        FULL,
        runner(
            "corpus",
            "--corpus-root",
            "tests/differential",
            *CACHES,
            "--results",
            "target/legacy-tests-differential",
            "--pass-list",
            "--list",
            "tests/differential/pass.list",
        ),
        BUILT + LIBQB + RUNNER_FILES + ("tests/differential/**", "tests/upstream/root/**"),
        needs=("build",),
        external=("toolchain",),
        vm=True,
        outputs=results("results-partial", "target/legacy-tests-differential"),
    ),
    # The language reference's examples, each a program recorded with qb64pe.exe (tools/reference/README.md).
    Step(
        "reference-examples",
        FULL,
        runner(
            "corpus",
            "--corpus-root",
            "tests/reference",
            *CACHES,
            "--results",
            "target/legacy-tests-reference",
            "--pass-list",
            "--list",
            "tests/reference/pass.list",
        ),
        BUILT + LIBQB + RUNNER_FILES + ("tests/reference/**", "tests/upstream/root/**"),
        needs=("build",),
        external=("toolchain",),
        vm=True,
        outputs=results("results-partial", "target/legacy-tests-reference"),
    ),
    # The guide's recipes, each a program recorded with qb64pe.exe (tests/guide/README.md; OpenSpec change
    # guide-cookbook).
    Step(
        "guide-recipes",
        FULL,
        runner(
            "corpus",
            "--corpus-root",
            "tests/guide",
            *CACHES,
            "--results",
            "target/legacy-tests-guide",
            "--pass-list",
            "--list",
            "tests/guide/pass.list",
        ),
        BUILT + LIBQB + RUNNER_FILES + ("tests/guide/**", "tests/upstream/root/**"),
        needs=("build",),
        external=("toolchain",),
        vm=True,
        outputs=results("results-partial", "target/legacy-tests-guide"),
    ),
    # The guide's topic programs, written for the edition `next` and judged by qb64rust's own recordings, each read
    # before it was accepted (tests/guide/README.md; OpenSpec change guide-topics, design 4). A step of its own, not
    # a second run of `guide-recipes`: a step is one command, and these build with `--edition next`.
    Step(
        "guide-topics",
        FULL,
        runner(
            "corpus",
            "--corpus-root",
            "tests/guide",
            "--edition",
            "next",
            *CACHES,
            "--results",
            "target/legacy-tests-guide-topics",
            "--pass-list",
            "--list",
            "tests/guide/topics/pass.list",
        ),
        BUILT + LIBQB + RUNNER_FILES + ("tests/guide/topics/**", "tests/upstream/root/**"),
        needs=("build",),
        external=("toolchain",),
        vm=True,
        outputs=results("results-partial", "target/legacy-tests-guide-topics"),
    ),
    Step(
        "nofold",
        FULL,
        runner(
            "corpus",
            *CACHES[:4],
            "--pass-cache",
            "target/pass-cache-nofold",
            "--results",
            "target/legacy-tests-nofold",
            "--wait",
            "--pass-list",
            "--list",
            "tests/corpus/slice.list",
        ),
        BUILT + LIBQB + RUNNER_FILES + ("tests/corpus/**", "tests/upstream/root/**"),
        needs=("build",),
        external=("toolchain",),
        env={"QB64RUST_NO_FOLD": "1"},
        vm=True,
        outputs=results("results-partial", "target/legacy-tests-nofold"),
    ),
    # The programs that run with a language extension on (those whose sidecar names D-085), each built with
    # AddressSanitizer: the code generator's own memory rules, for lists, maps, shared records and copied
    # arguments, are where a use of freed memory would come from (spec testing/check-workflow, "The sanitizer
    # step"). No pass cache: the runner refuses it with --sanitize, and a pass of this build is no other step's.
    Step(
        "sanitize",
        FULL,
        runner(
            "verification",
            *CACHES[:4],
            "--results",
            "target/legacy-tests-sanitize",
            "--wait",
            "--sanitize",
            "address",
            "--divergence",
            "D-085",
        ),
        BUILT
        + LIBQB
        + RUNNER_FILES
        + ("verification/**", "!verification/*.exe", "tests/verification/**"),
        needs=("build",),
        external=("toolchain",),
        vm=True,
        outputs=results("results-partial", "target/legacy-tests-sanitize"),
    ),
    Step(
        "coverage",
        FULL,
        ("python", "tools/coverage/coverage.py", "--check"),
        BUILT
        + LIBQB
        + RUNNER_FILES
        + ("tools/coverage/**", "tests/corpus/screen/**", "tests/programs/**"),
        needs=("build",),
        external=("toolchain",),
        vm=True,
        outputs=results("results-partial", "target/coverage/runs"),
    ),
    # The front end over every .bas file of the community repositories' pinned clones (OpenSpec change
    # community-programs, design D6). The clones are outside the repository: the step rests on their commits
    # (`external("community")`, the clones' heads.txt) and the manifest. The VM has no network, so suites.ps1
    # copies the clones in; the step builds and runs nothing.
    Step(
        "community",
        FULL,
        ("python", "tools/community/community.py", "check"),
        BUILT + ("tests/community/**", "tools/community/**"),
        needs=("build",),
        external=("community",),
        vm=True,
        outputs=("target/community/results.json",),
    ),
    # The same over some repositories only, run as `check community/<name>[,<name>...]` (check.py,
    # `community_repos`), which adds one `--only` per name: what a change can touch, when a run of all of them would
    # be far larger (AGENTS.md working rule 4, a run's size). Its record and results are its own, so a pass never
    # stands for `community`, and the whole run's results.json is left as it was.
    Step(
        "community-partial",
        NAMED,
        (
            "python",
            "tools/community/community.py",
            "check",
            "--results",
            "target/community/results-partial.json",
        ),
        BUILT + ("tests/community/**", "tools/community/**"),
        needs=("build",),
        external=("community",),
        vm=True,
        outputs=("target/community/results-partial.json",),
    ),
    # The copy gets the files git reports changed since the last sync; under --force, and at a tree's first merge,
    # every file, compared by content (design D2). The Linux steps run after it (`after`), each by its own inputs,
    # so its inputs must hold every input of theirs (test_check.py), or a step would read an old copy.
    Step(
        "linux-sync",
        FULL,
        LINUX_SYNC,
        RUST
        + LIBQB
        + RUNNER_FILES
        + (
            "tools/linux/**",
            "tools/libqb/unit_tests.py",
            "tools/libqb/same.py",
            "tools/coverage/libqb_lcov.py",
            "tests/**",
            "verification/**",
            "!verification/*.exe",
            "docs/divergences/DIVERGENCES-QB64PE.md",
            "docs/specification/**",
            "skills/**",
        ),
        forced=LINUX_SYNC + " --checksum",
    ),
    # The workspace's tests, inputs.rs's among them, so it reads what `lists` reads.
    Step(
        "linux-tier1",
        FULL,
        IN_COPY + "'cargo test --workspace --locked --no-fail-fast'",
        RUST + RUST_TEST_READS + LIBQB + LINUX_SCRIPTS + LISTS_READS,
        external=("clone",),
        after=("linux-sync",),
    ),
    Step(
        "linux-slice",
        FULL,
        linux_slice(),
        BUILT
        + LIBQB
        + RUNNER_FILES
        + ("tools/linux/**", "tests/corpus/**", "tests/upstream/root/**"),
        after=("linux-sync",),
        forced=linux_slice(refresh=True),
    ),
    # libqb's C++ unit tests again, on Linux: where libqb's code or the C library differs, a check names both values
    # (WINDOWS_OR, tests/libqb/whole/check.h). The loopback checks of whole/network listen: nothing asks there.
    Step(
        "linux-libqb-unit",
        FULL,
        IN_COPY
        + "'cargo build --release --locked && QB64RUST_ALLOW_NETWORK=1 python3 tools/libqb/unit_tests.py "
        + "--qb64 target/release/qb64rust --jobs 8'",
        BUILT + LIBQB + LIBQB_UNIT_READS + LINUX_SCRIPTS,
        after=("linux-sync",),
    ),
    Step(
        "sandbox",
        FULL,
        ("python", "tools/sandbox/run.py"),
        # It runs in the test VM (tools/winvm), whose scripts are inputs too. Not alone: the VM takes no screen, and
        # the family passed there with the verification step loading the host to 88-100% (OpenSpec change
        # windows-vm, task 4.2). `--where sandbox`, run by hand, still wants the machine to itself.
        BUILT
        + LIBQB
        + ("tools/sandbox/**", "tools/winvm/**", "tests/sandbox/**", "tests/never_run.list"),
        needs=("build",),
        external=("toolchain",),
    ),
    # QB64pe's IDE built by qb64rust, driven in the desktop VM (tools/self_build/README.md, "The IDE check"). It runs
    # only when named, and `status` says "to run" only after a change to the check, the clone or IDE_LIBQB (user,
    # DECISIONS.md 2026-12-24). So the build is in `after`, not `needs`: a compiler change alone does not ask for it.
    # `self-build` covers that.
    Step(
        "self-build-ide",
        NAMED,
        ("python", "tools/self_build/ide.py"),
        IDE_LIBQB
        + (
            "tools/self_build/*.py",
            "!tools/self_build/test_*.py",
            "tools/self_build/ide_inside.ps1",
            "tools/self_build/ide_shots/**",
            "tools/sandbox/run.py",
            "tools/legacy_tests/compiler_copy.py",
            "tools/legacy_tests/digest.py",
            "tools/winvm/run.ps1",
            "tools/winvm/ready.ps1",
        ),
        external=("clone",),
        after=("build",),
    ),
    # The wasm target (OpenSpec change wasm-console, design D8; spec testing/check-workflow, "The wasm steps"): the
    # slice list on the host, 225 s on 2026-12-11 with its 9 window programs; and the whole family, every program
    # of tests/verification, in no layer (NAMED). Both need the Emscripten SDK (`external("emsdk")`): without it
    # they are not run, and fail only in a merge (check.py, `emsdk_missing`).
    Step(
        "wasm-slice",
        FULL,
        (
            "python",
            "tools/legacy_tests/wasm_slice.py",
            "--qb64",
            EXE,
            "--jobs",
            "4",
            "--results",
            WASM_RESULTS,
        ),
        WASM_READS + ("tests/corpus/**", "!tests/corpus/**/*.exe"),
        needs=("build",),
        external=("toolchain", "emsdk"),
    ),
    Step(
        "wasm-verification",
        NAMED,
        runner("verification", "--platform", "wasm", *CACHES, "--results", WASM_RESULTS),
        WASM_READS,
        needs=("build",),
        external=("toolchain", "emsdk"),
        vm=True,
        outputs=results("results-verification", WASM_RESULTS),
        # The first whole run: about 2 to 4.5 hours (wasm-console, design "Measured").
        vm_limit_floor=6 * 3600,
    ),
    # The programs named in tests/wasm/rerun.list, for the wasm platform in the VM: what a change can touch, or the
    # failures of an earlier run, when the whole family is too large (AGENTS.md working rule 4, a run's size). The
    # list is empty in the repository; a run fills it in the working tree, and an empty list runs nothing.
    Step(
        "wasm-rerun",
        NAMED,
        runner(
            "verification",
            "--platform",
            "wasm",
            *CACHES,
            "--results",
            WASM_RESULTS,
            "--list",
            "tests/wasm/rerun.list",
        ),
        WASM_READS,
        needs=("build",),
        external=("toolchain", "emsdk"),
        vm=True,
        outputs=results("results-partial", WASM_RESULTS),
        # 270 programs were estimated at 20 to 50 minutes (wasm-pointer-width, task 6.2).
        vm_limit_floor=2 * 3600,
    ),
)

_BY_NAME = {s.name: s for s in STEPS}
_WORDING = BUILT + ("tools/diagnostics/**", "tests/**", "verification/**", "!verification/*.exe")
# What the libqb-coverage steps read: the inputs of the merge's three whole suites, and the coverage tools.
_LIBQB_COVERAGE_READS = tuple(
    dict.fromkeys(
        sum((_BY_NAME["slice" if name == "corpus" else name].inputs for name, _, _ in WHOLE), ())
        + ("tools/coverage/**",)
    )
)

# The merge's own steps (the merge set of the old tools/close/close.py, git history). In `check merge` a step stands
# only on an earlier merge's pass. A step named alone (`check counts`) follows the rule of a named step, and the steps
# it needs may stand.
STEPS += (
    Step(
        "update-lists",
        MERGE,
        ("cargo", "test", "-p", "qb64rust-driver", "--locked", "--test", "it", "inputs::"),
        _BY_NAME["lists"].inputs,
        external=("clone",),
        first=True,
        env={"QB64RUST_UPDATE_LISTS": "1"},
    ),
    # The table is written from the rejections compiled by the release build, and the compiler holds the table:
    # it is built first here, and `build` builds the new table in.
    Step(
        "wording",
        MERGE,
        "cargo build --release && python tools/diagnostics/old_wording.py",
        _WORDING,
        first=True,
    ),
    Step(
        "wording-check",
        MERGE,
        ("python", "tools/diagnostics/old_wording.py", "--check"),
        _WORDING,
        needs=("build",),
    ),
    *(
        Step(
            f"{name}-whole",
            MERGE,
            whole(name, suite),
            _BY_NAME["slice" if name == "corpus" else name].inputs,
            needs=_BY_NAME["slice" if name == "corpus" else name].needs,
            external=("toolchain", "clone"),
            rejudge=runner(suite, "--rejudge"),
            vm=True,
            # `--check-list`, `builtins` and `counts` read these on the host after it.
            outputs=results(f"results-{suite}") + (counts_of(name),),
            clears=(counts_of(name),),
            vm_first=V37_LIBS if suite == "verification" else None,
        )
        for name, suite, _ in WHOLE
    ),
    *(
        Step(
            f"{name}-list",
            MERGE,
            runner(suite, "--check-list", path),
            _BY_NAME["slice" if name == "corpus" else name].inputs,
            needs=(f"{name}-whole",),
            after_failure=True,
        )
        for name, suite, path in WHOLE
    ),
    # libqb's coverage (OpenSpec change libqb-coverage): the merge's three whole suites again, built against a copy
    # of libqb compiled for clang's coverage, and the report of which of libqb's own lines, branches and functions
    # they ran. In no layer (NAMED): 94 minutes in the VM on 2026-12-10, so it is run when asked for.
    Step(
        "libqb-coverage",
        NAMED,
        ("python", "tools/coverage/libqb_coverage.py", "--run", "--qb64", EXE),
        _LIBQB_COVERAGE_READS,
        needs=("build",),
        external=("toolchain", "clone"),
        vm=True,
        outputs=(
            "tests/libqb/coverage.md",
            "target/coverage/libqb/report.txt",
            "target/coverage/libqb/records",
        ),
        vm_first=V37_LIBS,
        vm_limit_floor=8 * 3600,
    ),
    # The programs named in tests/libqb/coverage-rerun.list (`<suite> <program>` per line), with no summary: a
    # check of what a change can touch. The list is empty in the repository; an empty list runs nothing.
    Step(
        "libqb-coverage-rerun",
        NAMED,
        (
            "python",
            "tools/coverage/libqb_coverage.py",
            "--run",
            "--list",
            "tests/libqb/coverage-rerun.list",
            "--qb64",
            EXE,
        ),
        _LIBQB_COVERAGE_READS + ("tests/libqb/coverage-rerun.list",),
        needs=("build",),
        external=("toolchain", "clone"),
        vm=True,
        outputs=("target/coverage/libqb/report.txt", "target/coverage/libqb/records"),
        vm_first=V37_LIBS,
        vm_limit_floor=2 * 3600,
    ),
    # What libqb's unit tests run of the files they are written for: the tests of `libqb-unit` again, built to
    # count libqb's code, and the summary tests/libqb/unit-coverage.md. In no layer (NAMED). About a minute on the
    # host once libqb's coverage objects are built; in the VM the network tests' loopback checks run too.
    Step(
        "libqb-unit-coverage",
        NAMED,
        ("python", "tools/coverage/libqb_coverage.py", "--unit", "--qb64", EXE),
        _BY_NAME["libqb-unit"].inputs + ("tools/coverage/**",),
        needs=("build",),
        external=("toolchain",),
        vm=True,
        outputs=(
            "tests/libqb/unit-coverage.md",
            "target/coverage/libqb-unit/report.txt",
            "target/coverage/libqb-unit/records",
        ),
    ),
    Step(
        "builtins",
        MERGE,
        (
            "python",
            "tools/coverage/builtin_runs.py",
            "--check",
            *(f"{COUNTS}/{name}.txt" for name, _, _ in WHOLE),
        ),
        BUILT + ("tools/coverage/**",),
        needs=tuple(f"{name}-whole" for name, _, _ in WHOLE),
        after_failure=True,
    ),
    # A str: bash runs the release build by its path from the repository's top.
    Step(
        "demand-corpus",
        MERGE,
        f"{EXE} --report unsupported tests/corpus tests/programs",
        BUILT + ("tests/corpus/**", "tests/programs/**"),
        needs=("build",),
    ),
    Step(
        "demand-upstream",
        MERGE,
        f"{EXE} --report unsupported --include-root tests/upstream/root tests/upstream/compile_tests",
        BUILT + ("tests/upstream/**",),
        needs=("build",),
    ),
    # After the whole suites, whose results it reads; `--strict` fails a block left as it is (no results, or of
    # another build), which at a merge means a whole suite did not run as it should.
    Step(
        "counts",
        MERGE,
        ("python", "tools/legacy_tests/counts.py", "--strict"),
        ("tools/legacy_tests/counts.py", "tests/**"),
        needs=tuple(f"{name}-whole" for name, _, _ in WHOLE),
        after_failure=True,
    ),
    *(
        Step(
            f"linux-{name}",
            MERGE,
            linux_whole(suite),
            _BY_NAME["linux-slice"].inputs + _BY_NAME["slice" if name == "corpus" else name].inputs,
            after=("linux-sync",),
            forced=linux_whole(suite, refresh=True),
            rejudge=f"{IN_COPY}'{linux_runner(suite)} --rejudge'",
        )
        for name, suite, _ in WHOLE
    ),
)

# The suites' READMEs hold count blocks that `counts` writes at each merge, and no other step but `repo-check`
# reads them. As inputs they changed the whole suites' fingerprints at every merge, so that none could
# stand at the next (2026-11-13).
# verification/README.md describes the families, and only `reference` and `repo-check` read it; a new family's line
# there re-ran every step that reads verification/ (2026-11-14).
# Last in each step's globs: a `!glob` takes back only what the globs before it took.
COUNT_BLOCKS = "!tests/*/README.md"
FAMILY_NOTES = "!verification/README.md"
STEPS = tuple(
    replace(
        s,
        inputs=s.inputs
        + tuple(
            g
            for g, reader in ((COUNT_BLOCKS, "counts"), (FAMILY_NOTES, "reference"))
            if s.name not in (reader, "repo-check")
        ),
    )
    for s in STEPS
)

BY_NAME = {s.name: s for s in STEPS}

# Without cargo-nextest: the same tests under `cargo test` (check.py says so when it uses one).
FALLBACK: dict[str, tuple[str, ...]] = {
    "nextest": ("cargo", "test", "--workspace", "--locked", "--no-fail-fast"),
}
