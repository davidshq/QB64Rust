# Rules: writing style

Part of the project rules. `AGENTS.md` imports this file; the numbers are its working rules' numbers.

9. **American English spelling in new text** (user, 2026-10-28): "license", "behavior", "color", "-ize". This
    covers new prose, comments, identifiers, messages and file names, and any line already being edited for
    another reason. Existing text is not swept to change its spelling; that is a `SOMEDAY.md` row. Text copied
    from elsewhere (upstream files, licenses, recorded outputs) keeps its own spelling.
10. **Write plainly and specifically** (user, 2026-11-02). The reader is technical but may not have the context.
    - Use short sentences with one idea each. About 25 words at most is a rule of thumb, not a limit.
    - Say what happened or what is meant first. Put references (`D7`, a `DECISIONS.md` row, a study number) after
      it, never in place of it.
    - Keep the specifics: file names, program names, line numbers, counts, exact messages. Plain means clear, not
      general. "18 programs where we report the error at the SUB line" beats both "some exceptions" and
      "18 rows (D5)".
    - Use normal word order and common words. Avoid chains of parentheses and semicolons.
    - Never write "upstream" alone: name the project, such as "QB64pe's new commits" or "upstream QBJS"
      (user, 2026-11-21). Several projects here have an upstream.
    - Commit messages: a subject of about 50 characters that completes "If applied, this commit will …", and a
      body wrapped at 72 characters that says what changed and why.

    This covers new text: documents, comments, commit messages and replies. Existing text is rewritten when it
    is next edited for another reason, not in a sweep (only the sentence being fixed, rule 14).
    *Why:* the project's documents grew dense and hard to read, and each session copied that style (user,
    2026-11-02). The rule asks for specifics so that plain writing does not turn vague (plain-language guidance:
    clarity and precision go together).

14. **Keep diffs small; do not churn** (user, 2026-11-09). Updating a document means fixing what is wrong or
    missing. Correct text stays as it is, even if it could be worded better. The goal is the smallest diff that
    makes the document right.
    - This limits rules 9 and 10: "rewritten when next edited" covers only the sentence being fixed, not its
      paragraph or section.
    - The same goes for code: change what the task needs, not the code around it.
    *Why:* small diffs cost the user less time to read and stage (user: "don't change prose for the fun of it.
    smaller diffs are desired", 2026-11-09).

19. **No profanity, and profanity found in the repo is removed** (user, 2026-12-07).
    - Claude uses no profanity: not in replies, documents, comments, identifiers, messages, commit messages
      or pull requests.
    - Profanity in the repo's own text is removed when found. This includes quotes of the user: the word is
      replaced by a plain word, and the quote keeps its meaning.
    - This is an exception to rule 14: removing it is not churn.
    - Text copied from elsewhere keeps its words, as in rule 9: third-party code under `libqb\` and recorded
      outputs. A BASIC word or a test string that happens to match, such as `hell` cut from `hello` by
      `PRINT USING`, is not profanity. Neither is "crap" (user, 2026-12-07).
