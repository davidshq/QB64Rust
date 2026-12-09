# 50. QB64 library collections: completed parts

Parts of `studies\50-libraries-pack-and-standard-library.md` moved here on 2026-11-29, under the same
headings. They are the two compiler bugs the study found, both fixed, and question 5 of §7, answered on
2026-11-16. Questions 3 and 4, answered on 2026-12-06, followed on 2026-12-09. The active study keeps the
collections and the design of §6. Read only when
needed (`CLAUDE.md` working rule 7).

## 2. What QB64Rust already does with the pack

**One bug, fixed on 2026-11-15.** A `DECLARE LIBRARY` header that stands beside a `$USELIBRARY` file was found only
when the compiler was started from the library root.
- The old compiler looks for a header in the folder of the file that holds the block (`qb64pe.bas` lines
  4906–4926). QB64Rust has the same fallback (`crates\driver\src\library.rs`).
- The bug: QB64Rust took that folder from the file's name in the source map. A `$USELIBRARY` file is named there by
  its path under the root (`libraries/includes/RhoSigma/Sha2-Hash/sha2.bi`), and that path was resolved against the
  working directory.
- The fix: the loader now gives the real folder of each file it read (`Loader::folders`, `Frontend.folders`).
- The new program `verification\v58_u27_header_beside` measures it. It uses the test library `test/header` of
  `v58_root`, whose `hd_beside.h` stands beside its top file.
- 9 programs of the pack compile since the fix and are on `tests\community\pass.list`:
  - RhoSigma's QB-StdArg (2 programs), QB-StdIo, QB-Time and Sha2-Hash examples;
  - `CheckAll.bas`;
  - Tony3068's VLC and VID examples (`SimplePlay.bas`, `VLCpromo.bas`, `VideoPlay.bas`), whose `qbvlc.h` stands
    beside `VLC-HANDLES.BI`.

## 3. Three other collections

### 3.1 a740g's Toolbox64

- **Our results**: 5 of its 9 programs compile. Of the other 4:
  - `Audio/MIDIPlayer.bas` fails with QB64pe too ("File ../IO/File.bas not found").
  - **`DS/HashTable.bas`, `tests/test_basic.bas` and `tests/test_opl3x.bas` are a QB64Rust bug.** QB64pe accepts
    all three (`-z`, 2026-11-15). Each holds a `DECLARE LIBRARY` block that declares a SUB and a FUNCTION of the
    same name: `SUB HashTable_Remove` and `FUNCTION HashTable_Remove%%` in `DS/HashTable.bi` lines 17–18, and
    `OPL3X_WriteChipRegister` in `Audio/OPL3X.bi` lines 16 and 18. QB64Rust rejects it, with an error that depends
    on the order. With the SUB first: "name already in use: `HashTable_Remove%%`". With the FUNCTION first, a call
    as a statement: "the library FUNCTION `OPL3X_WriteChipRegister` cannot be called as a statement". The bug
    blocked 12 programs of the corpus, counting the copies of Toolbox64 in the projects below (`GIFPlay.bas` of
    `mplayer64` among them). Fixed on 2026-11-22 (`DECISIONS.md`): all 12 compile, and so do 8 of
    Toolbox64's 9 programs.

## 7. Questions for the user

3. **Libraries:** build §6.4 step 1 (dependencies per project, pinned, of both kinds) as the next OpenSpec change in
   this area? **Answered** (user, `DECISIONS.md` 2026-12-06): yes, after modules. Moved here on 2026-12-09.
4. **The syntax:** keep `$USELIBRARY` and `$INCLUDE` as the ways to name a library, or add a new statement under
   the extensions switch (for instance `IMPORT json`)? The recommendation was to keep them. **Answered** (user,
   `DECISIONS.md` 2026-12-06): both. `$USELIBRARY` and `$INCLUDE` keep working, and `IMPORT` is the module's form,
   built in the change `modules`. Moved here on 2026-12-09.
5. **The corpus:** add QB64_GJ_LIB at its latest commit and Steve McNeill's Toolbox as community repositories of
   their own? **Answered** (user, 2026-11-16: "Yes"; `DECISIONS-SMALL.md` 2026-11-16). Both are in, with 40 and 9
   programs on the pass list (§3.2, §3.3).
