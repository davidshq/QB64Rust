# Tasks

Standing rules: CLAUDE.md. As with `ENUM` and `MODULES`, a program with collections has no `qb64pe.exe`
output: it is judged by a reviewed output of our own and, where one can be written, by a twin in plain
QB64 that QB64pe records (design D15).

## 1. Before the types

- [x] 1.1 Put the nine open points of `design.md`, "Context", to the user, one by one with the panel's
  view, and record the answers in one `DECISIONS.md` row that names this change. Change the specs, the
  design and these tasks where an answer differs. Verify: the row is there, and `design.md` says for each
  point whose choice it now is.
- [x] 1.2 Start the family `v85` (check that the number is free). Measure with `qb64pe.exe`, one program
  each, what it does with `$EXTENSIONS:COLLECTIONS`, `DIM a AS LIST OF STRING`, `DIM m AS MAP OF STRING TO
  LONG`, `a.Add 1` on an undeclared `a`, `FOR EACH n IN a`, `FUNCTION f (n AS LONG) AS LONG`, `PRINT a[0]`
  and `a = [1, 2]`, and record at which line. Add the family's line to `verification\README.md`. Verify:
  the eight recordings exist; write what each shows into `design.md` under D2 and D5.
- [x] 1.3 Record the twins of the error model (design D7, D15): an array's subscript out of range under
  `RESUME NEXT` in an expression, in a store and as an argument, with `ERR` and `ERL` printed. Verify:
  QB64pe's recordings exist and QB64Rust passes them.

## 2. The feature and the types

- [x] 2.1 Add `Feature::Collections` (design D1). Edit the page `meta-extensions.md`, the row of
  `COLLECTIONS` in the chapter `extensions.md` (it says the feature is being built) and the `$EXTENSIONS`
  section of `docs\MANUAL.md` where it is wrong (it was not: it names `ENUM` and `MODULES` as examples).
  Verify: the unit tests of `extensions.rs` name it; the CLI test of "Listing the extensions" prints four
  lines; a frontend snapshot for "The underscore name" (`extensions_collections_underscore_errors`);
  `cargo test -p qb64rust-base`; `reference.py --check`. The scenarios that need a list to compile, "The
  group turns collections on" and "Beside a feature with the underscore spelling", are task 2.2's.
- [x] 2.2 Parse the type clause (design D2): `CollType` in `kind.rs`, `as_clause_with`, the AST accessors,
  the refusal of the leading form, and the error with the feature off in `type_of_in`. Verify: unit tests
  in `crates\syntax` for each scenario of "The LIST and MAP types"; frontend snapshots for its two error
  scenarios, for "LIST, MAP and OF are not reserved" and for "A declaration with the feature off"; the
  parser's fuzz target runs 60 s without a panic. Until 2.3, `sema` gives "not supported yet" for a list or
  map type. *Found:* `LIST` is a word QB64pe reserves (`verification\v85_c1`, `v85_c2`); task 2.3 makes it
  a name where the feature is on (user, 2026-12-07). The scenarios that need a list to compile ("A list and a
  map", "Nested types", "An unsigned item type", and in `compiler/extensions` "The group turns collections
  on" and "Beside a feature with the underscore spelling") are task 2.3's.
- [x] 2.3 Add `Ty::List` and `Ty::Map` with `Program::lists` and `Program::maps`, their arms at every
  `match` over `Ty` in `sema`, `ir`, `codegen-cpp`, `driver`, `dap` and `lsp`, and `owns_heap` (design D3).
  Check item and key types, where a collection type may stand, and a list's name by the rule for a scalar
  (design D4). Make `LIST` a name where the feature is on (user, 2026-12-07; `is_keyword_in`, D-092).
  Verify: no existing snapshot changes; frontend snapshots for the error scenarios of "What may
  be an item", "What may be a key" and "A collection variable's name"; check-ok programs for "A list and a
  map" (its declarations), "Nested types", "An unsigned item type", "The group turns collections on" and
  "Beside a feature with the underscore spelling"; `cargo test -p qb64rust-sema -p qb64rust-ir`. *As
  built:* a whole list is refused as a value (`Checker::load`) until the tasks that copy and pass one; an
  array of lists, a `TYPE` member and an array parameter of one are "not supported yet" until 4.4, a
  scalar argument for one until 4.3, `SWAP` of one is not in the spec and stays "not supported yet".
  `COMMON`, `_DEFINE`, `DECLARE LIBRARY`, `_MEM`, `_OFFSET`, `VARPTR`, `LEN`, `GET` and `PUT` refuse one.
  A key type nested in a key stops at `TO` (`MAP OF LIST OF LONG TO STRING`).
- [x] 2.4 Write the run-time helper for lists and the life of a list variable (design D12):
  `collections_rt.h`, the item kinds for numbers, strings and enums in `codegen-cpp\src\collections.rs`,
  and a variable made and freed in `decl.rs` and `procs.rs` for main, local, `STATIC` and `DIM SHARED`
  storage. Add the rows of `docs\LAYOUT.md` for the new source files. Verify: verification programs with
  reviewed outputs for "A list and a map" (the list half) and both scenarios of "The life of a
  collection"; a program with no list has the same C++ as before.
  *As built:* the helper also holds `qbr_map`'s life (new, clear, free, copy), and there is a kind for every
  item type `sema` accepts (records, lists and maps too), so no declared list or map reaches a gap in the
  code generator. `CLEAR` empties a list or map. `verification\v85_d1_list_storage` makes and frees them in
  every storage. The scenarios "A list and a map" and "The life of a collection" print `.Count` after
  `.Add`, so their programs come with task 3.2. No snapshot of a program without a list changed. The
  formatter dropped the tokens of a list type, which the format oracle found on `v85_d1`; it now writes them
  word by word, in the keyword style (task 6.1 still formats the operations).

## 3. Lists

- [x] 3.1 Add the tokens `[` and `]`, the node `ItemExpr` after any operand, a target that starts
  `name[`, and their refusal with the feature off (design D5). Add `Place::Item` for a list, with its arms
  at every `match` over `Place`. Raise error 9 as design D7 says. Verify: unit tests in `crates\syntax` for
  `names[0]`, `grid[0][1]`, `rows(1)[0]`, `people[2].name` and `names[0] = x`, and for each with the
  feature off; verification programs for each scenario of "A list's items by index" and for "An array of
  the same name", with an array twin for "Read and replace"; frontend snapshots for "Brackets with the
  feature off" and "Brackets on what is no list or map"; the error scenarios print the same `ERR` and
  `ERL` as the twins of task 1.3; the parser's fuzz target runs 60 s without a panic.
  *As built:* `verification\v85_d2` (the scenarios and the error lines), its twin `v85_d3` recorded with
  QB64pe, and `v85_d4` (an array of the same name); frontend snapshots `coll_brackets_off_errors` and
  `coll_item_errors`. A store into an item holds each index in a temporary, finds the item (the check),
  computes the value, and finds the item again before the store, since a FUNCTION in the value may move the
  list's items (`store_item` in `stmt.rs`). An item as the target of `INPUT`, `SWAP` and the like, and as
  the place of `VARPTR`, `_MEM` and the like, is refused in `sema`; an item as an argument and an item of
  a map wait for tasks 4.3 and 4.2. The value trace does not record an item yet (task 6.3). The fuzz run
  took 227 inputs in 1.6 minutes with no failure.
- [x] 3.2 Add the operations table `COLLECTION_OPS` and the list's operations `Add`, `Insert`, `Remove`,
  `Clear`, `Count`, `Find`, `Has`, `Sort` and `Reverse` (design D6), resolved for the dotted-name forms.
  Verify: verification programs for "Adding and removing a list's items", "Asking a list" and "Sorting a
  list", with array twins for `Add`, `Count` and `Sort`; frontend snapshots for their error scenarios and
  for each scenario of "An operation is named after a dot".
  *As built:* the table is the module `crates\builtins\src\collections.rs` of the crate's `lib.rs`, with all
  seventeen rows, so an error lists every operation; `ToArray`, `FromArray` and a map's operations are "not
  supported yet" until tasks 3.5 and 4.2. `sema` resolves in `check\collections.rs`; the program has
  `StmtKind::CollOp` and `ExprKind::CollOp`. A statement holds each index and argument in a temporary and
  runs the operation unless an error is pending. `Sort` is a stable sort by the kind's compare function.
  `verification\v85_d5` (the operations and "Any letter case"), its twin `v85_d6` recorded with QB64pe, and
  `v85_d7` (the list half of "A list and a map", whose map half is task 4.2's, and "The life of a
  collection"); the frontend snapshot `coll_op_errors`. An item passed by reference is "not supported yet"
  until task 4.3, since the procedure could move the list's items under it. Found on the way: a one-line `IF`
  with `REDIM … AS type ELSE` is refused, an older bug now in `STATUS.md`.
- [x] 3.3 Make a list a value (design D3, D8): assignment as a deep copy, the exact-type check, a whole
  list as an argument by reference, a value that is no variable as a temporary, the refusal in `DECLARE
  LIBRARY`, and `SWAP`. Verify: verification programs for "A list and a map are values" and "A collection
  as an argument"; frontend snapshots for their error scenarios.
  *As built:* `coll_value` and `coll_arg` in `check\collections.rs`. A whole list is a value only where one of
  exactly its type is taken, and is an `Assign` whose value loads the place; the code generator writes
  `qbr_list_copy`, which leaves a list assigned to itself as it is. A list parameter is the caller's
  `qbr_list*`. A list in parentheses goes to a `passN` copy, `qbr_list_temp`: a procedure frees it when it
  is left; in the main module it is `static`, since a handler enters `QBMAIN` again. `SWAP` is `std::swap`
  of the two lists' contents, not their pointers, since a list parameter's pointer is the caller's passed by
  value. `verification\v85_d8_list_values`; the frontend snapshot `coll_value_errors`. "A
  nested list is copied too" needs `copy[0].Add 6`, an operation through an item, so its program comes with
  task 4.1. The `DECLARE LIBRARY` refusal was already built in task 2.3.
- [x] 3.4 Add the list literal (design D16): `ListLit` in the parser, the expected type passed down to it,
  and the temporary list in the code generator. Verify: verification programs for each accepted scenario
  of "A list literal" but "A nested literal", which is task 4.1's (its scenario after `IN` is task
  5.1's); frontend snapshots for its error scenarios; unit tests in
  `crates\syntax` for `[]`, `[1]`, `[[1], [2, 3]]` and `["a": 1]`; the parser's fuzz target runs 60 s
  without a panic.
  *As built:* `ast::Expr::List` and `ExprKind::ListLit`. `coll_value` takes a literal where it takes a list,
  so an assignment and an argument have it; `Add`, `Insert` and an outer literal take one with the item
  kinds of task 4.1, and `FOR EACH` with task 5.1. Anywhere else the expression checker refuses it. In C++ it
  is a comma expression over a `passN` list (`qbr_list_reset`, then one `qbr_list_add_v` per value), so its
  values are found in order; the `passN` follows the copy for a call of task 3.3. A map literal is refused
  at its `:`, and the parser skips to the `]`. `verification\v85_d9_list_literal`; the frontend snapshots
  `coll_literal_errors` and `coll_map_literal_errors`; the parser tests `list_literals` and
  `list_literal_items_and_map_literal`. The formatter keeps a literal's tokens as written. The fuzz run took
  219 inputs in 1.6 minutes with no failure.
- [x] 3.5 Add `ToArray` and `FromArray`. Record with `qb64pe.exe` what `LBOUND` and `UBOUND` give for a
  dynamic array after `ERASE`, and write it into `design.md`, "Open Questions", and the reference page of
  task 3.7. Verify: verification programs for each scenario of "A list and an array"; a frontend snapshot
  for "A static array".
  *As built:* QB64pe raises error 9 for `LBOUND` and `UBOUND` of a dynamic array after `ERASE`
  (`verification\v85_b4_erased_bounds`), written into "Open Questions"; the reference page says it in task
  3.7. The two are a statement kind of their own, `StmtKind::ListArray` and `Op::ListArray`, since an array
  is no value. `ToArray` emits `REDIM` 0 to the count less one through `allocate_with`, then
  `qbr_list_to`; an empty list releases the array as `ERASE` does. `FromArray` raises error 9 for an array
  that is not allocated and leaves the list as it was, else `qbr_list_from`. The spec got two scenarios,
  "An empty list" and "An array not allocated". A record, list or map item is "not supported yet" until
  task 4.1. `verification\v85_e1_list_array` covers every scenario but "A static array", and also a string
  array both ways, a `_FLOAT` list, and a parameter array in a SUB; the frontend snapshot
  `coll_array_errors` covers "A static array" and the other refusals.
- [x] 3.6 Refuse what a list is not used for (design D11). Verify: a frontend snapshot for each statement
  and built-in that "What a list or a map is refused for" and "An item is not every statement's target"
  name, written from the spec's lists; the program of "A built-in reads an item" prints ` 3 ANN`. Also
  decide the note under `ToArray` of an array parameter given another number of dimensions: it shows QB64pe's
  "Cannot change the number of elements an array has!", which QB64pe never gives for `ToArray`
  (`coll_array_errors`, line 22).
  *As built:* the frontend snapshots `coll_refused_errors` and `coll_item_target_errors`, one line for each
  word of the two lists. Every error of a whole list or map now names its type (`whole_coll_error` in
  `check\collections.rs`). Three operands get a hint of their own, found by the operand's span
  (`Checker::coll_hint`): a `PRINT` or `WRITE` item says to print the items one by one with a `FOR` loop up to `.Count - 1`
  (not `FOR EACH`, which loops over no list until task 5.1), a side of a comparison says a
  list cannot be compared, and `LEN`'s argument names `.Count`. Gaps found and closed: `COMMON SHARED names`
  of a list declared before was accepted; `LSET`, `RSET` and `GET` stored into an item; a built-in
  statement took no item as an argument at all (`expr_extent` in `parser\template.rs` knew no brackets), so
  `PUT #1, , nums[0]` failed; `FOR nums[0] =` was only "expected `=`". `CONST c = names` names the type.
  `verification\v85_e2_item_reads` prints ` 3 ANN` and writes an item with `PUT`. The note under `ToArray`:
  the deferred count of a parameter now carries the operation (`DimFact::Count`, `op`), so line 22 of
  `coll_array_errors` says "`ToArray` takes an array of one dimension; `x` has 2", as line 13 does, with no
  QB64pe note.
- [x] 3.7 Sync the spec `language/collections` into `openspec\specs\`, then write the reference pages
  this group needs: a new chapter `docs\reference\chapters\collections.md` with the rules of group 3,
  which says in one paragraph that `b = a` copies; a new page for `LIST` in `docs\reference\entries\` from
  `reference.py skeleton`, with each operation; and the pages `dim.md`, `swap.md`, `len.md` and
  `declare-library.md` where they say what holds for a list (check each file's name first). Verify:
  `reference.py render` and `reference.py --check` pass.
  *As built:* a partial sync (user, 2026-12-07; `DECISIONS-SMALL.md`): the merged spec holds the requirements
  of groups 2 and 3 only, with "A list is a value", "A list as an argument" and "An index's error behaves as a
  built-in function's" narrowed to lists, and the scenarios that need later tasks left out. Tasks 4.6 and 5.4
  sync the rest. `LIST` was a helper word on the page of `KEY` (for `KEY LIST`); `words.toml` now gives it a page
  of its own in batch 6, and `KEY LIST` stays on `key.md`. The example `tests\reference\examples\list_1` is
  built, not run, as `enum_1` is. `render` and `--check` pass: 411 pages, 0 problems.

## 4. Items of every type, and maps

- [x] 4.1 Add the item kinds for records, lists and maps, a statement that starts with an item or an
  element and ends in an operation (`OpStmt`), and members and operations through an item (design D5, D6,
  D12). Verify: verification programs for "A member of a record item", "A list of lists", "Nested types"
  and "A nested literal"; unit tests in `crates\syntax` for `grid[0].Add 5` and `rows(1).Add 5`, and for
  both with the feature off; the parser's fuzz target runs 60 s without a panic.
  *As built:* the item kinds were already there (task 2.4). `Add`, `Insert` and a literal take a record place
  of the item's `TYPE`, or a list or map value of the item's type, and copy it in by address
  (`item_value` in `check\collections.rs`, `item_at` and `qbr_slot` in the code generator). A `FieldExpr`
  whose base is a list or map place is its operation (`field_or_op` in `check\places.rs`), so
  `grid[0].Count` and `rows(1).Find(5)` read one. The parser starts an `OpStmt` where `name(` or `name[`
  leads through brackets, parentheses and dots to a last `.name` with no `=` after it (`op_stmt_dot`); the
  parentheses or a literal right after that name are the first argument (`grid[1].Insert (0), 5`). With the
  feature off, `grid[0].Add 5` gets the bracket error that names the extension, and `rows(1).Add 5` stays a
  call statement, as before. `verification\v85_e3_item_places` covers the four scenarios and "A nested list
  is copied too" of task 3.3; the frontend snapshot `coll_item_op_errors`; the parser tests `op_statements`,
  `op_statement_accessors`, `op_statement_off`, and `collection_items_off` with `grid[0].Add 5`. The fuzz
  run took 185 inputs in 1.7 minutes with no failure.
- [x] 4.2 Add maps: `qbr_map` in `collections_rt.h`, `Place::Item` with a key, the store that adds a key,
  and the operations `Has`, `Remove`, `Clear`, `Count`, `Keys` and `Values`. Verify: verification programs
  for "A map's values by key", "A map's operations", "A map keeps the order its keys were added in", "A
  key of each kind", "Letter case counts" and "A map of lists"; frontend snapshots for their error
  scenarios; the copy, argument and refusal programs of tasks 3.3 and 3.6 each get a map case. Among them
  `SWAP` of two maps, one of them a SUB's parameter, as `SwapIn` in `verification\v85_d8_list_values` does
  for lists.
  *As built:* a key is converted as an assignment to a variable of the key's type converts it. A read of an item
  is `qbr_map_at` (error 9 and the zero value for a missing key); a store into a map's own item is
  `qbr_map_put`, which adds the key after the value is found (`store_at` in `place.rs`, used by a value's
  store, a whole list's or map's assignment and a record's `CopyWhole`). A place inside an item
  (`index["b"].Add`, `m["a"].age = 1`) is found as a read is, so a missing key is error 9 and adds nothing.
  `Keys` and `Values` give a new list in a `passN` (`qbr_map_list`); they stand only where a list value is taken
  (`keys_or_values` in `check\collections.rs`), and elsewhere get "store it in a list variable first". `Remove`
  marks an entry dead and packs the entries once dead ones are at least half of them plus 8. The map half of
  the copy and argument program is `verification\v85_e4_maps`, which also holds every scenario named here, not
  a new part of `v85_d8`; the refusal and value snapshots `coll_refused_errors` and `coll_value_errors` got map
  lines, and `coll_map_errors` is new. `ToArray` and `FromArray` of a list of records, left "not supported
  yet" by task 3.5, are built too (`v85_e1_list_array`); of a list of lists too (`v85_e6_coll_arrays`, task
  4.4). A whole record stored into a map's item finds the way to the map and the value first, from keys held
  once, and stores nothing after an error, as a number does (`copy_whole` in `stmt.rs`). `qbr_map_put` copies a
  new string key's characters itself: `qbs_set` takes a temporary string's and frees it, so a literal key used
  for the second part of a record was read after it was freed. `v85_e4_maps` copies a record to 20 new keys of
  the same map, and stores from a missing key into a map of records and of numbers.
- [x] 4.3 Pass an item to a procedure by copy in and copy back (design D8). Verify: verification programs
  for each scenario of "An item as an argument".
  *As built:* a new argument kind `Arg::Item(place)`, made for any place with an item on the way
  (`people[0]`, `people[0].age`, `ages["Bob"]`, `ll[0]`). The emitter (`item_arg` in `collections.rs`) holds
  the keys in temporaries, copies the item into a block of its own with `qbr_item_dup`, passes that, and
  after the call `qbr_item_back` stores it through the same keys, unless an error is pending, and frees it.
  A FUNCTION's result is held in a `passN` while that runs. A missing index raises error 9 before the call,
  and the procedure returns at once since the error is pending. A record item in parentheses, an error for
  a record variable, is a copy not stored back, as the spec's "In parentheses" asks. The value trace does
  not record an item argument yet (task 6.3). Verified by `verification\v85_e5_item_args`, which also shows
  that the index is found once when the SUB changes the variable it came from. The requirement is synced
  into the merged spec, and the chapter `collections.md` has a paragraph on it. Each member type of a record
  item has an item kind of its own, written with the record's, since a member may be passed (`v85_e5` passes a
  `SINGLE` and an `_INTEGER64` that no list holds; without them the C++ did not build). A `STRING * n` member of
  an item, as an argument, is "not supported yet", in parentheses too: its copy back, cut and padded, is not
  built (frontend snapshot `coll_item_op_errors`).
- [x] 4.4 Allow a list or a map as a `TYPE` member and as an array's element type (design D4): the owner
  functions' lines for such a member, the array statements, and the refusals where a record's bytes are
  taken. Verify: verification programs for "A list in a record", "A record is copied with its list" and
  each scenario of "An array of collections"; a frontend snapshot for each statement of "A collection in a
  TYPE"; the pages `type.md`, `erase.md`, `redim.md`, `put.md`, `get.md` and `_mem.md` say what holds
  (check each file's name first), and `reference.py --check` passes.
  *Built so far, with tasks 4.1–4.3:* the refusals of a list or map member, an array of lists or maps and
  such an array parameter are gone. A record with a list or map member is an owner value (`owns_desc` in
  `decl.rs`): made, freed and copied deep by the functions of `owner.rs`. An array's elements are each made,
  emptied and copied as a list (`new_value`, `zero_value`, `arrays.rs`). The refusals where a record's bytes
  are taken were already there (`owns_heap`). `verification\v85_e6_coll_arrays` shows `REDIM`, `REDIM
  _PRESERVE`, `ERASE`, an array parameter, a local array new on each call, a record with a list member copied
  and as a list's item, and `ToArray` and `FromArray` of a list of lists.
  *As built, the rest:* an element of an array of lists or maps is a whole value where one is taken
  (`whole_place` in `check\places.rs`), so `st(2) = st(1)`, `one = st(2)`, `Grow st(1)` and `SWAP st(0),
  st(1)` work. `v85_e6` also shows a static array of lists and of maps with `ERASE`, an array of records
  with a list member, and a whole-array assignment `st2() = st()` (under `$UNSTABLE:TYPEFIELDS`, as for any
  array). The refusals where a record's bytes are taken now name the member that holds the list
  (`heap_member` in `sema`, `heap_why` and `heap_error` in `check\collections.rs`): "`PUT` of a `TEAM`
  value: its member `MEMBERS` is a `LIST OF STRING`, which has no bytes to read or write". `FIELD` refuses a record
  with its own error, as it refuses any record. The frontend snapshot `coll_type_member_errors`; the
  requirements "A collection in a TYPE" and "An array of collections" synced into the merged spec.
- [x] 4.5 Show that the errors behave as a built-in's (design D7), and that memory is freed. Verify:
  verification programs for both scenarios of "An operation's error behaves as a built-in function's"
  (out of memory by a test hook, or noted as not tested with the reason); the memory program of design
  D15 runs clean under the address sanitizer in WSL, or by the counter the design's open question names.
  Decide there whether the zero items of failed reads, which the helper never frees (design D7), are freed
  at the end of each statement.
  *As built:* the scenarios of a missing key, a store's value and an argument were shown by tasks 3.1, 4.2
  and 4.3 (`v85_d2`, `v85_e4`, `v85_e5`). Out of memory and the count limit now raise error 7 and change
  nothing (`qbr_room`, `qbr_limit` in `collections_rt.h`); not tested, for the reason design D7 gives. The
  memory check is the counter, not the sanitizer: the helper counts what it makes and frees
  (`qbr_live_items`, `qbr_live_colls`), and `verification\v85_e7_memory` reads them through
  `verification\v85_lib\v85h.h`: 200 rounds leave nothing behind. The zero items stay unfreed (design D7,
  Claude's choice); `v85_e7` shows one per failed read.
- [x] 4.6 Add the page for `MAP` from `reference.py skeleton`, and the map's rules and "An item is a
  place" to the chapter `collections.md`. Verify: `reference.py render` and `reference.py --check` pass,
  and each example of the chapter compiles in the reference's example run.
  *As built:* `MAP` was no word of the reference, so `words.toml` names it (`[extra]`, batch 6) before the
  skeleton. The page `map.md` and the example `map_1` (counting words, built, not run, as `list_1`), on the
  reference's `pass.list`. The chapter has the sections "Maps" and "An item is a place", the latter with a
  paragraph on lists in a `TYPE` and in an array. The merged spec now holds every requirement but those of
  `FOR EACH`, the result clause and "An operation is used on a place", which tasks 5.1 and 5.2 sync; three
  narrowed requirements took their full names, and the pages that cited them follow. `v85_e4` now stores a
  member through a map's item, which the page shows. `render --compiler` and `--check` pass, 412 pages;
  `list_1` and `map_1` compile in the example run.

## 5. `FOR EACH` and a FUNCTION's result

- [x] 5.1 Loop over a list and a map (design D9): an expression after `IN` in the parser, the hidden list
  and the hidden `FOR` in `for_each_header`. Verify: verification programs for each accepted scenario of
  "FOR EACH over a list or a map", with an array twin for "A list's items"; frontend snapshots for its two
  error scenarios; the enum programs of `v81` that use `FOR EACH` pass unchanged. Then the hint of `PRINT`
  of a whole list (`whole_coll_error`) says to use `FOR EACH`, as the change's spec has it, and the merged
  spec's "PRINT of a list", `list.md` and `coll_refused_errors` follow.
  *As built:* `FOR EACH` is now recognized where `COLLECTIONS` is on too, not only `ENUM`, and there takes an
  expression after `IN` (`ForEachHeader::source`); with only `ENUM` on it still takes a name. A name of an
  enum still loops over the enum. Otherwise `for_each_items` in `check\blocks.rs` checks the variable, then
  the source (`each_source`: a place, `Keys` or `Values`, or a literal of the variable's type). It lowers
  the loop to `hidden = list` (a map's `Keys`; a map that is no place is held in a hidden map first), a
  `FOR` of a hidden counter from 0 to `hidden.Count - 1` whose first statement stores `hidden[counter]`
  into the variable, and `hidden.Clear` after it. Records, enums, lists and maps take only their own type;
  numbers and strings convert as a store does. The scenario "A FUNCTION's result" waits for task 5.2.
  `verification\v85_e8_for_each`, its twin `v85_e9_for_each_twin` recorded with QB64pe, the frontend
  snapshot `coll_for_each_errors` (also a whole array, which gets a hint of its own), the parser test
  `for_each_sources`. `v81_a3`, `c1` and `e2` pass. The `PRINT` hint of a map names `FOR EACH` too. The
  merged spec has the requirement but its scenario "A FUNCTION's result"; `list.md` and `map.md` have a
  paragraph each.
- [x] 5.2 Take `AS type` after a FUNCTION's parameter list with `COLLECTIONS` on (design D10): the parser's
  branch, the header's check, and a result that is a record, a list or a map returned through the caller's
  temporary. Verify: verification programs for each accepted scenario of "A FUNCTION's result written
  with AS" and for "Keys of a map, used directly", with a twin in plain QB64 for the list result (a SUB
  that fills an array parameter) and for the number result (a suffix); frontend snapshots for "A suffix
  and AS", "With the feature off" and "An operation on a result"; the enum programs with a result clause
  pass unchanged.
  *As built:* the FUNCTION returns a pointer, not a hidden first parameter (D10 has the reason). A list or
  map result is the FUNCTION's local, taken into the call site's temporary (`qbr_list_own`,
  `qbr_map_own`); a record result is a new block, a deep copy, which `store_result` in `stmt.rs` moves
  into the place. A whole result stands only where `value_or_result` takes it: an assignment, an
  argument (a list or map result only: a `TYPE` parameter takes only a place), after `IN`; elsewhere it is "store it in a variable first". `Pair("x", "y").Count` and
  `Origin().x` are that error at the dot (`whole_result_call`); `Origin.x` and `Pair.Count` outside the
  FUNCTION too, which would otherwise be new dotted variables (`result_head`). The suffix-and-`AS` error
  has its own words, not `DIM`'s, whose QB64pe note would be wrong. `verification\v85_f1_function_results`
  (also a string, a map and a record with a list as results, items as the arguments, `EXIT FUNCTION`,
  recursion, and the counters after 200 rounds in a SUB: 0 0); its twin `v85_f2_function_results_twin`
  recorded with QB64pe; "Keys of a map, used directly" is in `v85_e8`. Frontend snapshots
  `coll_result_errors` and `coll_result_off_errors`. The 14 programs of `verification\` with a FUNCTION
  result clause (`v24`, `v37`, `v57`, `v75`, `v79`, `v81_e1`) pass. The merged spec has the requirement,
  "An operation is used on a place", and `FOR EACH`'s scenario "A FUNCTION's result".
- [x] 5.3 Cover collections in modules (the delta of spec `language/modules`): the export check reads a
  list's item type and a map's key and value types. Verify: verification programs for "An exported
  FUNCTION returns a list" and "An exported list variable", with their module files in a folder
  `verification\v85_mod\`; a frontend snapshot for "A list of a hidden type".
  *As built:* `check_export_types` in `check\modules.rs` reads a type after `AS`, and in a list or map
  type after its `OF` and `TO` too; `check_exports` reads an exported variable's list or map type to any
  depth (`hidden_in`), enums included. A fault found on the way: `Words.seen.Count` and `Words.seen.Add`
  split the name at the module's dot, so the first was read as a new plain variable (it printed 0) and the
  second was no statement; `coll_op_named` now skips the module's name (`module_prefix_len`).
  `verification\v85_f3_module_collections` with `v85_mod\words.bas` (no twin: plain QB64 has no modules);
  the frontend snapshot `module_coll_hidden_errors` (with `tests\frontend\mod\words_coll_hidden.bas`): a
  list, a map of lists and a list of lists of a hidden `TYPE`, and a map of a hidden enum. The `v84`
  programs that use exports pass.
- [x] 5.4 Write the pages these tasks make wrong or need: `for.md`, which holds `FOR EACH` for an enum
  today, `function.md` ("A user type as the result" and the result
  clause), the chapters `procedures.md`, `enums.md` and `modules.md` where they name `FOR EACH`, the result
  clause or an export's types. Sync the delta of `language/modules`. Verify: `reference.py render` and
  `reference.py --check` pass.
  *As built:* `for.md` has `FOR EACH` over a list or a map and its type error; `function.md` the clause in
  its syntax, a paragraph, and the errors of a suffix with `AS` and of an operation on a result;
  `procedures.md` and `modules.md` a paragraph each; `list.md` a paragraph on a FUNCTION's list result;
  `collections.md` says to print with `FOR EACH`. `enums.md` stays: what it says of `FOR EACH` is still
  right. The syntax line is `[STATIC | AS type]`, since the parser takes `AS LONG STATIC` as one type name
  ("no type is named `LONG STATIC`"); a `SOMEDAY.md` row (task 7.1). The merged `language/modules` has
  "An export's list or map type", after "An export's types are exported too". `render` and `--check`
  pass, 412 pages.

## 6. The formatter, the editor and the other builds

- [x] 6.1 Format the type words and the operations (design D13), with `SymbolKind::CollOp` and its arms in
  every match. Verify: format tests for each scenario of "Layout of a list or map type" and "Operations
  spelled as the language names them"; a formatted program with collections compiles to the same C++ as
  before formatting.
  *As built:* `named_op` records `SymbolKind::CollOp` at the operation's name; the formatter's `name`
  spells it from the table (`op_name`), also in an incomplete program. The type words were already laid
  out (`as_clause`); a FUNCTION header's result clause now goes through it too. Items and list literals
  have an arm of their own in `expr.rs`; they were written as read before. The hover index has
  `EntryKind::Operation` (the form and the description), which completion leaves out except after a dot
  (task 6.2). `crates\format\tests\it\collections.rs`: the six scenarios, items in statements, `FOR EACH`
  lines, and operations after an item, a member and a map. `format_oracle::collections_format_to_the_same_cpp`
  formats the 18 `v85` programs with `COLLECTIONS` that compile and compares their C++. The merged
  `compiler/format` has the three requirements.
- [x] 6.2 Add collections to the language server and the grammar (design D13): the index's types,
  completion after a dot and after `AS`, hover, references and rename (renaming to `list` in a file with
  `COLLECTIONS` on, which `crates\lsp\src\rename.rs` still refuses as a reserved word); the patterns in
  `vscode\syntaxes\qb64rust.tmLanguage.json` and a line in `vscode\CHANGELOG.md`. Verify: tests in
  `crates\lsp\tests\it` and `crates\driver\tests\it\language_features.rs` for each scenario of the delta of
  spec `editor/language-server`; the grammar's tests in `vscode` pass with a case for each new scenario of
  "Highlighting of extension words".
  *As built:* `SymbolKind::CollOp` carries the place's type, so the hover of an operation shows its form
  with the item's (and a map's key's) type, as `Insert index, value AS STRING`. Completion after a dot
  finds a list or map variable or member by its index entry's type and offers the type's operations
  (`METHOD`, the form as detail); `LIST OF` and `MAP OF` are among the items where the feature is on. Go to
  definition gives nothing for an operation; a rename at one is refused ("`Insert` is an operation of the
  language"). A rename to `list` passes where `COLLECTIONS` is on in every file that uses the name: the
  check uses `is_keyword_in`, and the built-in table's `LIST` does not count there. The grammar has a region
  from `AS` before `LIST OF` or `MAP OF` to a comma, a parenthesis, `=`, a colon or the line's end.
  `language_features::collection_features` holds the scenarios; `rename::tests::list_with_collections`;
  `vscode\test\grammar\collections.bas`; a line in `vscode\CHANGELOG.md`. The merged
  `editor/language-server` and `editor/language-support` have the requirements.
- [x] 6.3 Show that the other builds take collections (design D13, D14): the debugger's variables view,
  the value trace's lines, and one program built with `--coverage`, with the call trace, and for wasm.
  Verify: a debugger test for each scenario of the delta of spec `editor/debug-adapter`; a CLI test for
  each of the other builds; the program named in one browser run of `tools\wasm\browser.mjs`.
  *As built:* the value trace panicked on an item store; it now records `NAMES[]`, `NAMES.COUNT` and the
  operations' `untraced` lines (design D14, "As built"; `tools\trace\README.md`; a new requirement "A list
  or a map" in the merged spec `compiler/value-trace`). The debugger shows `2 items` from a new `count`
  field of `qbr_list` and `qbr_map`, which `Count` now reads too (D13, "As built"; `layouts.collection` in
  the merged spec `compiler/debug-info`). CLI test `collection_program_other_builds` (coverage, value trace,
  call trace, `lldb`) and debugger test `dap_lists_and_maps` (both scenarios, and a record never stored
  into) pass. In `lldb`, the first `next` after a breakpoint on `names.Add "a"` stops a second time on the
  same line, at the column of `qbs_new_txt_len` in the statement's own block; a line reached by a step is
  one stop, and arrays step cleanly. The test records it, and task 7.1 adds a `SOMEDAY.md` row. The wasm
  page of `target\scratch` program `wcolls.bas` (lists, a map, a record's list, a FUNCTION, `Sort`, `Find`,
  `Has`) printed `ac 3  1  4  2` and ` 1 -1  0` in headless Chrome; its first try needed more than 8 s to
  start. Of `v85`, five programs ran on the host after the `count` field (`d5`, `d7`, `e4`, `e6`, `e7`);
  the other 31 wait for the family's run in the suites VM.

## 7. Close

- [x] 7.1 Add the `SOMEDAY.md` rows: each item of the proposal's "Not in this change" as a row of its own.
  Edit the row "The first language extensions behind the switch" to say lists and maps are built. Add a
  row of `DIVERGENCES-QB64PE.md` only if a program with `COLLECTIONS` off now differs from QB64pe. Verify:
  each row names this change.
  *As built:* nine rows of group `extensions, collections`, one per item, the first four marked as the
  user's; two more from this change's work: `STATIC` after a result clause (task 5.4) and the second `lldb`
  stop after a breakpoint (task 6.3). Each refusal a row quotes was checked against the compiler. No
  `DIVERGENCES-QB64PE.md` row: with `COLLECTIONS` off, `LIST`, `MAP` and `OF` stay names and nothing else
  changed (frontend snapshot `coll_result_off_errors`).
- [x] 7.2 Add a `SOMEDAY.md` row for a cookbook recipe with a list and a map (counting words). It is not
  written here: each recipe of `tests\guide\recipes\` is recorded with `qb64pe.exe`, which rejects such a
  program, so the guide first needs a rule for a recipe judged by a reviewed output. Verify: the row names
  this change and that reason.
  *As built:* the row is in group `extensions, collections, guide`, beside the rows of 7.1.
- [x] 7.3 Run `just quick` in the background and read its log. Verify: every step passes, and no snapshot
  of a program without `COLLECTIONS` changed (`git status --short` shows only new snapshot files).
  *As built:* the third run passed (5 run, 8 standing). The first found `cargo fmt` changes, five clippy
  findings in code of this change (fixed), and a stale `docs\reference\inventory.json` (the grammar now
  colors `LIST` and `MAP`; rendered). Five snapshots of programs without `COLLECTIONS` changed, each only in
  its `layouts` line: `debug_info_end_file`, `debug_info_include`, `debug_info_library`,
  `debug_info_storages` and `debug_info_types` now hold `"collection": {"count": 0, "count_size": 8}`
  (task 6.3). No other snapshot changed.
- [x] 7.4 Update `STATUS.md`'s "Next": lists and maps built, Unicode strings stage 1 next. Verify: it
  names this change as built, not archived.

## Workflow follow-up

- `check full` in the suites VM, at the merge into `main`.
- Archive the change after the user has reviewed it.
