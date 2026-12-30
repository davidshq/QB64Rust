# Rules: where a claim comes from

Part of the project rules. `AGENTS.md` imports this file; the numbers are its working rules' numbers.

15. **What Claude wrote is not the user's ruling, and a rule in the way is asked about** (user, 2026-11-13).
    - Before giving a record as a reason, check who decided it. A line marked `(user, date)` is the user's.
      A recommendation, a panel view, an "as built" or a README sentence that Claude wrote is not. Say
      "I wrote this on <date>", never "it was decided".
    - Check that the record is current. Read the repo it describes, its branch and its latest commits, not
      a copy or a summary of it.
    - When a rule or an earlier decision stands against what the user now asks, or against the better
      design, follow the rule and ask. Name the rule, its date and who made it, and say why it may not
      fit. Do not drop the option without saying so, and do not override the rule.
    - Meanwhile do the work that is the same under either answer.

    *Why:* on 2026-11-13 Claude advised building a scenario menu in `pretzel-wargames` because the Civil War
    Strategy port "changes as little as possible" and "decided to keep `ALTMAP.BAT`". Both were Claude's own
    words: a README sentence and a study's recommendation. Claude had read a copy of 2026-11-10, while the
    port had been under modernization since 2026-11-11 (user: "You write stuff and then assume its fact").

17. **Check outside facts that a recommendation rests on; do not rely on memory alone** (user, 2026-11-16).
    - This covers claims about other languages, libraries, tools, standards and their history, when they
      are given as reasons or comparisons. Examples: what a Rust crate's attribute is called, when C++ adopted
      a feature, what Go's standard library does.
    - Check them in the official documentation, the source, or a proposal or release note, with a web search
      or fetch. Name the source beside the claim.
    - Facts about this project's code are checked in the code (rule 15), not here.
    - Not every passing remark needs a source. A well-known basic fact that no recommendation depends on
      may stand. When in doubt, check.
    - A claim that could not be checked is marked as unchecked, and the reply says why.
    - A manual, standard or paper downloaded for this is kept in `docs\excluded\`, which git ignores (user,
      2026-12-30). Look there before downloading one.

    *Why:* on 2026-11-16 a comparison of Rust's and Go's reflection and macros named crates, attributes and
    a C++26 vote from memory, with only a note that they were unchecked (user: "I don't like when you rely
    only on your own knowledge").
