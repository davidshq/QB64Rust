# Rules: when to use OpenSpec

Part of the project rules. `AGENTS.md` imports this file; the number is its working rule's number.

11. **OpenSpec is for changes that need a design** (user, 2026-11-02). Use an OpenSpec change when a change has
    an open design question, spans several crates or sessions, or adds a mechanism (a tool, a test kind, a
    runtime part). Otherwise build directly: one measured behavior, small code, no open question. A direct change
    still gets its usual records:
    - a `DECISIONS.md` row, and a `DIVERGENCES-QB64PE.md` row if it differs from QB64pe;
    - the merged spec under `openspec\specs\` edited in place, so that it never says the opposite of the code;
    - the word's page of the language reference (`docs\reference\entries\`) edited with the spec, then
      `tools\reference\reference.py render` (`tools\reference\README.md`);
    - its tests, including recorded programs for the behavior, not only unit tests.

    **An approved change is built in one go, with one handover** (user, 2026-12-28).
    - The groups in `tasks.md` are Claude's checklist. They are not parts that the user starts, stages or commits
      one by one. After a group, go on to the next without asking.
    - Stop early only for a decision that is the user's, a limit the design sets, or a result that makes the
      plan wrong. Then say which one it is.
    - When the user agreed to a number of parts, keep that number. Do not divide a part further, and do not
      write "each group is a commit of its own" in a task list. If a part turns out too large for one
      handover, say why and ask before dividing it.
    - Report progress in the parts the user knows ("part 2 of 2, 11 of 14 rulings built"), not in group numbers.

    *Why:* 19 rulings were split into two changes. Claude then cut the second one, `next-numbers`, into six groups
    and had the user start each, so the work seemed to grow (user: "keep dividing things up so small").

    *Why OpenSpec only for a design:* a change's proposal, design and tasks cost the user reading time, and for a
    small change the `DECISIONS.md` row and the spec edit carry the same facts. Examples built directly: the 40-character limit on
    names and `_BIT` parameters (2026-11-02).
