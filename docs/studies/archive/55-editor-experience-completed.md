# 55. Making the editor feel like BASIC: completed parts

Parts of `studies\55-editor-experience.md` moved here on 2026-11-29, under the same headings. They are
questions 1 to 4 of §7, answered on 2026-11-25, and one item of §8 that §9 since settled. The active study keeps
questions 5 to 8. Read only when needed (`CLAUDE.md` working rule 7).

What came of the answers: the OpenSpec change `editor-side-panel` was written and then set aside on 2026-11-26,
as the commit `409312f7` on the branch `editor-side-panel`. Three pieces of it were brought over, among them the
hover's first sentence of a word's reference page (`DECISIONS.md` 2026-11-26).

## 7. For the user to decide

**Answered on 2026-11-25** (`DECISIONS.md`): question 1, one extension; question 2, yes; question 4, F5 keeps
debugging. Question 3: a save dialog each time, as VS Code asks for any new file, and no folder of our own.
Help gets no key, so F1 in mockup 2 is not built. The plan is the OpenSpec change `editor-side-panel`,
set aside on 2026-11-26 as the commit `409312f7` on the branch `editor-side-panel` (`DECISIONS.md` 2026-11-26).

1. **One extension or two?** The panel: one (§6).
2. **Is the first step mockups 1, 2 and 3, as one OpenSpec change?** The panel: yes (§4).
3. **Where does "New program" put its file?** A beginner should be asked nothing, but a build needs a file on
   disk. The panel: a folder `QB64 Programs` in the user's documents, opened as the workspace, with a setting to
   change it. The other ways: ask for a folder each time, as "New Project" does now, or keep the text unsaved
   and ask at the first run.
4. **What does F5 do?** Today it debugs. The teacher and the QB64 engineer: F5 runs, as in QBasic and the QB64pe
   IDE. The VS Code extension engineer: VS Code's users expect F5 to debug and Ctrl+F5 to run. The panel: F5 runs
   for QB64 files, Debug keeps its button, and a setting gives VS Code's way back.

## 8. Not checked

- How plainly the compiler's messages read for a beginner's common mistakes. (Listed since, §9.)
