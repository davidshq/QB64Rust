# 53. Libraries of other languages: completed parts

Parts of `studies\53-libraries-of-other-languages.md` moved here on 2026-12-09, under the same headings. They
are the four questions of §8, answered by the user on 2026-12-06 (`DECISIONS.md`), and the recommendation that
asked for them. Their rows are in `SOMEDAY.md`, group `foreign-libraries`. Read only when needed (`CLAUDE.md`
working rule 7).

## 7. The panel's view

**Recommendation** as written on 2026-11-17: answer §8. Then build stage 1 as a probe, and add `SOMEDAY.md` rows
for the C interop gaps of §2 and for stages 2 and 3.

## 8. Questions for the user

1. **A Python folder beside the program:** is a built program that needs one acceptable? It sits beside the
   ruling of 2026-11-16, "a BASIC program should not need another language to be written" (`DECISIONS.md`).
   Claude reads that ruling as being about writing code, not about using libraries. The reading is the user's to
   confirm. **Answered:** yes, when its project asks for a Python library; the ruling is about writing code.
2. **The probe:** should stage 1 be built now, as a library in this repository? **Answered:** not now.
3. **C interop first:** are arrays, callbacks and a header-reading tool for `DECLARE LIBRARY` wanted, ahead of
   stage 3? **Answered:** yes, before any language support for Python objects.
4. **Stage 3:** does a foreign-object type join the extension order of `studies\48` §5, after methods, lists and
   maps, and `TRY`/`CATCH`? **Answered:** yes, as the last planned extension, after those and the probe.
