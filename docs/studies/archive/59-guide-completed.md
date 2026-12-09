# 59. A guide beside the language reference: completed parts

Parts of `studies\59-guide.md` moved here on 2026-12-09, under the same headings. They are the panel's views,
recommendations and questions of §9 and §9.1 (which topic guides to write), answered by the user on 2026-12-08
(`DECISIONS.md`). The active study keeps the list of guides and what was decided. Read only when needed
(`CLAUDE.md` working rule 7).

## 9. Which topic guides

### As proposed on 2026-12-03

The panel, with the roles of §7:

- **Pragmatic engineer.** Build guides 1 to 4 first. They are what a game maker meets right after the tutorial.
- **QB64 engineer.** Guides 1 and 2 are the questions people ask. Hardware images go in guide 1 only as a short
  closing section.
- **Compiler/languages engineer.** A fact a guide needs and the reference lacks goes into the reference first
  (§3). Guide 2 will likely find some.
- **Rust engineer.** No Rust is needed.
- **Test engineer.** Guides 1, 2, 3 and 6 need a window, a device or a browser. Keep each to two or three
  programs, compared by their screen where possible, and mark the rest as shown but not run (§4).
- **Technical writer.** Each guide opens with what the reader will build and ends with links to the reference
  chapters. One page each.
- **Teacher of beginners.** Continue Gem Hunt in guides 1 to 4: pictures for its tiles, a sound for a gem, a
  saved game. A reader who finished the tutorial then has a next step.

**Recommended:** guides 1 to 5 as one OpenSpec change, guide 6 after it, and the libraries guide when its
questions are answered.

Questions for the user:

1. Is this the list? Should text screens be added, or anything dropped?
2. Should guides 1 to 4 continue Gem Hunt, or each use small programs of its own? Continuing gives a tutorial
   reader a next step. A reader who skipped the tutorial would have to learn the game first.

### 9.1 The list brought up to date (2026-12-08)

At first guides 7, 8 and 9 were to wait for a rule for a program judged by a reviewed output, since every guide
program was recorded with `qb64pe.exe` and it rejects an extension. The user then ruled (2026-12-08,
`DECISIONS.md`) that the documentation's programs are written for `next` and not recorded with QB64pe first.

The panel, with the roles of §7:

- **Pragmatic engineer.** Guides 1 to 4 first, as before, then 5 and 10: they need nothing that is missing.
- **QB64 engineer.** Guide 9 is what a QB64pe user meets first here. Guide 11 answers the questions that follow
  guide 1.
- **Compiler/languages engineer.** Guides 7 and 8 describe features built on 2026-12-06 and 2026-12-07. Write
  them after the features have been used in a real program, so that the advice is measured and not guessed.
- **Rust engineer.** No Rust is needed.
- **Test engineer.** Build the reviewed-output rule before guides 7, 8 and 9, as its own small change. Guide 10
  cannot run the debugger as a test, so its debugger part is shown but not run.
- **Technical writer.** Twelve guides are many. Guide 12 and guide 6 are the first to drop if the list must be
  shorter.
- **Teacher of beginners.** Guide 10 matters most to a new programmer after the tutorial, since their programs
  go wrong and nothing tells them what to do next.

**Recommended:** guides 1 to 5 and 10 as one OpenSpec change. Then the reviewed-output rule, with guides 7, 8
and 9. Then guides 11 and 6. Guide 12 only if the user wants it.

3. Should guides for the new language (7, 8 and 9) be written now, or after Unicode strings, when the `next`
   edition has changed less often?

**The answers** (user, 2026-12-08). Guides 1 to 5 and 10, with guide 8 inside guide 5, as the change
`guide-topics`. Question 2: small programs that stand alone, and four guides end by applying the idea to Gem
Hunt. Questions 1 and 3 were not put on their own: guides 6, 7, 9, 11 and 12 were left for a later change.
