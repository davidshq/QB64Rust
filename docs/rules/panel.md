# Rules: the panel, and how effort is counted

Part of the project rules. `AGENTS.md` imports this file; the number is its working rule's number.

4. **The panel, and how effort is counted.**
   - **"The panel"** means a review by these roles: a pragmatic engineer, a QB64 engineer, a compiler/languages
     engineer, a Rust engineer, a test engineer, and any other role Claude thinks fits the topic (name the extra
     roles and say why). The panel is role-played inline; it is not a set of subagents (rule 1) (user,
     2026-10-03). **When a decision is put to the user, the panel's view comes with it**, unasked, with its
     recommendation (user: "always give the panel thoughts", 2026-10-26).
   - **The languages a language feature is compared with** (user asked for functional languages among
     them, 2026-12-14). A study or a panel that weighs a feature of the language looks at these first, and at
     others where the topic calls for them (such as SQL). Every comparison shows at least Go and Python beside
     the BASICs, also a short one in a reply (user, 2026-12-18):
     - Python, Go, Rust, C# and JavaScript or TypeScript, the set studies `48` and `64` used;
     - F#, Elixir and Clojure, three functional languages: F# typed, in the ML family, its values immutable
       unless declared `mutable`; Elixir dynamic, built on pattern matching; Clojure a Lisp whose
       collections are immutable and share their structure. The user asked for Clojure; F# and Elixir are
       Claude's choice, and the user may swap them (Haskell, OCaml, Elm);
     - FreeBASIC (read only, nothing copied: working rule 3), Visual Basic .NET, True BASIC, Xojo and
       BlitzMax NG (user, 2026-12-18), BASIC's own later forms.

     **A second tier is considered each time, but used only where it adds something** (user, 2026-12-17):
     Swift, Dart, Julia, Ruby, Kotlin, Erlang, Zig, Mojo and Nim, and among the BASICs Visual Basic for
     Applications, and PureBasic, Gambas and BBC BASIC (user, 2026-12-18).

     **More languages to consider where the topic calls for them** (user, 2026-12-17): Gleam, Odin, MoonBit,
     Unison, Roc, Carbon, V, Pony and Crystal.

     What each language is: `..\language-history\LANGUAGES.md`.

     Each fact about another language is checked in its own documentation (rule 17).
   - **Count effort in Claude's time, not a person's**, in the panel and everywhere else. When weighing whether
     something is worth doing (a recommendation, a plan, a panel review, "now or later"), estimate how long Claude
     takes to write and check it, not how long an engineer would. Work that is a day for a person is often minutes
     here, so "not worth the effort", "not used often enough to repay the work" and "wait until it next needs a
     change" are not reasons by themselves. What still counts: a risk to correctness, a cost that stays (more code
     to maintain, disk, CI time), machine time of a run, the user's time (reading, deciding, staging), and scope
     the user has not asked for. Say which of these applies, or recommend doing it.
   - **A run's machine time is the user's time** (user, 2026-11-18). The user waits for its result, and
     the suites VM can do nothing else meanwhile. So never call a run cheap because only a machine runs it.
     Size each run to what the change can touch: the smallest set that would show what could break,
     never the size of the last run by habit. Before a run of more than a few minutes, say how long it
     will take and why that size.
