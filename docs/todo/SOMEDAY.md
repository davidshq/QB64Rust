# Someday

Features and ideas deliberately left out of the first versions of the rewrite. Each entry says why it was deferred
and where the details are. Nothing here is rejected; it is just not on the roadmap yet. The parts that were built
are in `docs\archived\SOMEDAY-completed.md`.

The list is split by subject into the files of `docs\todo\someday\` (user, 2026-12-11). This file is their index.
A reference elsewhere to "`SOMEDAY.md`" and a section name means that section in the file the table below names.

| File | What it holds | Sections of the old single file |
|---|---|---|
| `someday\qb64pe-features.md` | Forms QB64pe accepts that we still reject or never test, and features QB64pe added after the reference `16f629784e` | "Deferred QB64pe features" |
| `someday\qb64pe-behaviors.md` | Questionable behaviors implemented QB64pe's way, for the user to review | "QB64pe behaviours to review" |
| `someday\quickbasic-and-pds.md` | A strict QuickBASIC 4.5 mode, and BASIC PDS 7.1 features | "Strict QuickBASIC 4.5 mode", "Popular BASIC PDS 7.1 features" |
| `someday\language.md` | Language extensions: enums, modules, collections, UTF-8 text, foreign libraries, other new forms | "Other ideas raised during the study", in part |
| `someday\tools.md` | The VS Code extension, language server, debugger, formatter, lints, `qb64rust test` and messages | "VS Code parity left", and "Other ideas", in part |
| `someday\runtime-and-platforms.md` | libqb's future, the wasm target, operating systems and CPUs | "Other ideas", in part |
| `someday\project.md` | The test infrastructure, releases, real programs to test with, and the project's own process | "Other ideas", in part |

The first column of each table is the row's priority from the user, P1 (highest) to P5 (lowest), given from
2026-11-07. An empty cell means no priority has been given yet. A priority marked "(Claude)" is a suggestion
by Claude as the pragmatic engineer (2026-12-11, asked for by the user), not the user's: the user confirms one
by deleting the mark, or changes it. A priority of "On demand" means the row does not wait to be built: it is
built only when a real program needs it or a user asks for it (Claude's proposal, accepted by the user on
2026-12-13). Such a row stays listed so that the form is known when it is met.

The second column names a group: rows that touch the same subject and are best built together, as one change.
The same name stands in each row of a group, in any table of any file; a row of two groups names both.
An empty cell means the row stands alone. Rows point at each other by group, not by "the row above", so that
they can be sorted or moved. To see a whole group, search `docs\todo\someday\` for its name.

A new row goes in the file of its subject. A row whose groups lead to two files goes by its first group.
