# Rules: documents, what is read when, and when the paperwork is done

Part of the project rules. `CLAUDE.md` imports this file; the number is its working rule's number. The last
two parts of rule 7, on the version and the release at a merge into `main`, are in `release.md`.

7. **Documents: what is read when, and when the paperwork is done.**
   - **`studies\archive\` is read only when needed**: when a live document points there for a fact or a reason the
     task in hand needs, or when the user asks. It is not read to get oriented, and its files are never edited
     (paths inside them may be out of date). A study keeps its number when it is archived: a `studies\NN` that is
     not in `studies\` is in `studies\archive\`. A study is archived once its recommendations are all
     decided and built, so that what came of it lives in `DECISIONS.md` or `CLAUDE.md`; a study of the
     old system stays active while a milestone still needs it, and a review stays active while the user has not
     answered it. *Why:* by 2026-10-18 `studies\` held 32 documents, two thirds of them reviews whose outcomes were
     already recorded elsewhere (user, 2026-10-18).
   - **What is completed moves to the archive when it is completed** (user, 2026-11-13). This holds for every
     document in this repo and in the game repos. The archive is `studies\archive\` for a study here, and
     `docs\archived\` elsewhere (a game's repo, or this repo's `docs\`).
     - **A game's repo has one archive file, `docs\archived\devnotes-completed.md`** (user, 2026-11-27). No
       new file is made in the archive. A finished document, or the finished part of one, becomes a section
       of it: `## <title>`, its own headings one level down, and a line saying where it came from.
     - **This repo's `docs\archived\` keeps its `<name>-completed.md` files** (`SOMEDAY-completed.md`,
       `UPSTREAM-completed.md`) until the user decides whether it follows the one-file rule (`DECISIONS.md`
       2026-11-27). A finished part of a document here goes to its own `<name>-completed.md`.
     - A document that is all completed moves into its section whole, and its file is deleted.
     - When only part is completed, that part moves to its section, under the same headings. Example:
       `docs\code-smells-review.md` keeps its open items, and the section "Code smells review: completed
       items" holds the done ones. Each names the other at its top.
     - Only what is still valuable is kept: what was wrong, why, and what was done, with its commit or its
       record row. Text that only repeats another record is cut.
     - A numbered study still moves whole to `studies\archive\`, with `git mv`.
     - What stays out is what is still open or still in use: a step not done, a question not answered, a rule
       that new work still follows, a reference that describes the code as it is now.
     - What moves: a step or phase that is done, an answered question, a finished review's findings and its
       record of what was built, a survey or measurement that only served a step now done.
     - A `TODO.md` item that is done is still removed, not archived, as a `TODO.md` says at its top; its
       record is the commit.

     *Why:* only what is relevant should be out and about, and everything else in the archive (user,
     2026-11-13). One file, because a file per finished document multiplied the files (user, 2026-11-27).
   - **The paperwork around a change goes at the merge cadence, not per change** (`studies\35` §3 item 3, user,
     2026-10-18). The end of a change asks the user nothing about the behaviours it kept QB64pe's way: each is a row
     in `SOMEDAY.md`'s "QB64pe behaviours to review" and stays silent until the user asks for them. Reviews, and
     the edits of `STATUS.md` beyond its "Next" and known bugs, come once per merge into
     `main`. `studies\00` §5 takes no new facts: a fact measured from now on lives in its family's recorded output,
     with the family's line in `verification\README.md` saying what it shows; a change's `design.md` names the
     programs it rests on. *Why:* every change ended with rulings to ask for, and `studies\00` §5 had grown to about
     3,000 lines that no session reads whole (`studies\35` §2).
   - **Upstream's new commits are reviewed at each merge into `main`** (user, 2026-11-12). Pull
     `..\QB64pe-latest` and read every commit since the one `STATUS.md` names as last reviewed. Give each commit
     one result: already the same here, wanted (a `SOMEDAY.md` row that names the commit), or not relevant.
     Then update the commit named in `STATUS.md`. Add the wanted commits to the table of `UPSTREAM-REVIEW.md`,
     and move the finished review to `docs\archived\UPSTREAM-REVIEW-completed.md`. When a wanted commit is
     taken, remove its row from that table (user, 2026-11-29).
