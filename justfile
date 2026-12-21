# The one entry point for testing: tools/check/README.md. Each recipe is one line calling tools/check/check.py, but
# `fuzz`, which calls tools/fuzz/fuzz.py.
# Install: cargo install just --locked (and cargo-nextest: cargo install cargo-nextest --locked).

set windows-shell := ["cmd.exe", "/c"]

default:
    @just --list

# fmt, lints, the Rust tests, the tool tests, the slice list; what stands is not run again
quick *flags:
    python tools/check/check.py quick {{flags}}

# every suite, the Linux and sandbox families too; in a worktree of a commit
full *flags:
    python tools/check/check.py full {{flags}}

# the merge into main: the whole suites with the pass cache, the lists, tables and records regenerated; in a worktree
merge *flags:
    python tools/check/check.py merge {{flags}}

# one step, crate folder, suite folder or list, or one program by name
check target *flags:
    python tools/check/check.py {{target}} {{flags}}

# each step: standing, to run, or failed, with its last run
status:
    python tools/check/check.py status

# per day: the runs, the steps run and standing, the wall time; the steps that took the most
history days="14":
    python tools/check/check.py history --days {{days}}

# a layer again, what stands too, and every program (the pass cache refreshed)
force layer="quick":
    python tools/check/check.py {{layer}} --force

# a fuzz target (parse, compile, server or all) for some minutes, in WSL; started by hand only (tools/fuzz/README.md)
fuzz target minutes *flags:
    python tools/fuzz/fuzz.py {{target}} {{minutes}} {{flags}}
