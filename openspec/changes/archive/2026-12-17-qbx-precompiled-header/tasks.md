# Tasks

## 1. The header

- [x] 1.1 Move the headers `qbx.cpp` includes first into `libqb\internal\c\libqb\include\qb64rust-qbx.h`, with an
  include guard, and include it from `qbx.cpp`.
- [x] 1.2 Move the reference's citations of `qbx.cpp` (`tools\reference\shift_citations.py`).

## 2. The build

- [x] 2.1 `libqb\Makefile`: with `QBX_PCH`, make `$(QBX_PCH).gch` with a dependency file, and compile `qbx.cpp`
  with `-include $(QBX_PCH)`. `-DDEPENDENCY_SHELL` reaches both.
- [x] 2.2 The driver: the key (`qbx_pch_key`), the wrapper, `QBX_PCH` for every target but wasm, and the `.gch` in
  `program.mk`'s target list and in the objects' `make -q` check.
- [x] 2.3 Unit tests: the key, and the guard of the macro flags.
- [x] 2.4 Check on the host: the object is the same bytes with and without the header; a console program gets a
  header of its own; a changed header remakes it; `cargo test -p qb64rust-driver`.

## 3. Records

- [x] 3.1 `DECISIONS.md` row; `LAYOUT.md` row for the header; the `someday\tools.md` row to
  `SOMEDAY-completed.md`.

## 4. At the next merge into `main`

- [ ] 4.1 The merge's own run covers the change (Linux's g++ and macOS's clang included). Count the folders under
  `qbx-pch` afterward (design D5).
