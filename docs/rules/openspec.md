# Rules: when to use OpenSpec

Part of the project rules. `CLAUDE.md` imports this file; the number is its working rule's number.

11. **OpenSpec is for changes that need a design** (user, 2026-11-02). Use an OpenSpec change when a change has
    an open design question, spans several crates or sessions, or adds a mechanism (a tool, a test kind, a
    runtime part). Otherwise build directly: one measured behavior, small code, no open question. A direct change
    still gets its usual records:
    - a `DECISIONS.md` row, and a `DIVERGENCES-QB64PE.md` row if it differs from QB64pe;
    - the merged spec under `openspec\specs\` edited in place, so that it never says the opposite of the code;
    - the word's page of the language reference (`docs\reference\entries\`) edited with the spec, then
      `tools\reference\reference.py render` (`tools\reference\README.md`);
    - its tests, including recorded programs for the behavior, not only unit tests.

    *Why:* a change's proposal, design and tasks cost the user reading time, and for a small change the
    `DECISIONS.md` row and the spec edit carry the same facts. Examples built directly: the 40-character limit on
    names and `_BIT` parameters (2026-11-02).
