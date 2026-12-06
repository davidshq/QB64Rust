# To do

How an item is built and removed:
- A larger item becomes an OpenSpec change, named in `STATUS.md` under "Next". Its row is removed when the change
  is archived.
- A small item needs no OpenSpec change (`CLAUDE.md` working rule 11 says what "small" means and what a direct
  change still records). It is built directly, and its row is removed when it is built.

- **Two `ENUM` member errors give the wrong reason** (code review of the 0.5.0 release, 2026-12-06).
  `crates/sema/src/check/enums.rs`, the `Slash` branch: `B = A / 0` says "is not a whole number" because
  that test comes before the division by zero. `B = 1E20` also says "not a whole number", where it is too
  large.
- **The quick fix "Add the line `$EXTENSIONS:ENUM`" can change nothing** (code review of the 0.5.0
  release, 2026-12-06). `crates/lsp/src/server.rs` always inserts the line at the top. A later
  `$EXTENSIONS:!ENUM` in the file still turns `ENUM` off, so the error stays and the fix is offered again.
  It should edit that line instead, or offer no fix.
- **A suffix on an enum constant in a `CONST` is reported unlike in a statement** (code review, 2026-12-06).
  For `CONST Other = Default%`, `enum_const` in `crates/sema/src/check/constants.rs` puts "a constant of an
  enum has no type suffix" on the whole value and does not name `Default%`. In a statement, `const_use` puts
  it on the name and shows it. `CONST Other% = Default`, with the suffix on the `CONST`'s own name, puts the
  error under `Default`, which has no suffix. Each error should go on the token that has the suffix.
- **`--report` ignores a `qb64rust.toml` it cannot read, without a word** (code review, 2026-12-06). `front`
  in `crates/driver/src/report.rs` calls `settings::load(...).ok()`. With one bad key, the program is checked
  with no settings at all: not the file's, and not the default edition's, so `ENUM` and the other default
  extensions are off. Its counts then differ from a build's. It should report the error.
- **An enum member as a member array's bound gets another message** (code review, 2026-12-06). In a `TYPE`,
  `a(Hue.Red) AS LONG` gives "a bound of a member array must be a constant", because the first pass
  (`may_be_constant` in `crates/sema/src/check/places.rs`) does not know enum members. `a(Default)` gets
  "`Default` is a value of the enum `Hue`, which is no number in a constant expression", as it should.

