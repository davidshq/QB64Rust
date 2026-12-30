# Changelog: the compiler

What changed in the compiler `qb64rust`: the language it accepts, the programs it builds, its command line and
`qb64rust.toml`. What changed in the VS Code extension is in [vscode/CHANGELOG.md](vscode/CHANGELOG.md). The two
are released together under one version number.

## Unreleased

- **A `TRY` block can have a `FINALLY` part**, which runs last, whether or not something went wrong: close a file or free an
  image there. It also runs when `RETURN`, `EXIT` or `GOTO` leaves the block. A block with a `FINALLY` part needs no `CATCH`; the
  error then goes on to the caller, after the part has run.
- **Breaking in the edition `next`: an error that nothing takes ends the program.** It no longer asks "Continue?": the message
  box has only an "OK", and the exit code is 1. `QB64PE_NOPROMPT=continue` ends such a program too. The edition `qb64pe` keeps
  the question.
- **Breaking in the edition `next`: `FINALLY` is a reserved word.** A program that uses it as a name sets
  `trycatch = "underscore"` under `[extensions]` in `qb64rust.toml`; the word is then `_FINALLY`.
- **In the edition `next`, the message of such an error shows its number**, as `Subscript out of range (error 9)`.
- **Breaking in the edition `next`: each part of a statement is computed once, from left to right, and the store comes
  last.** `a(F(1)).n = F(2)` calls `F(1)` first. In `t + Change()` and `Show(t, Change())`, `t` is what it was before `Change`
  ran, also when it is a string, a record or an array. A `BYREF` argument still passes the variable itself.
- **Breaking in the edition `next`: `SELECT CASE` and `SELECT EVERYCASE` read their selector once**, also when it is a
  variable. A body of `SELECT EVERYCASE` that changes the variable no longer leads to a later `CASE`. In a recursive
  procedure each call has its own value.
- **Breaking in the edition `next`: a `CASE` compares as an `IF` does.** With an `INTEGER` of 2, `CASE 1.6` no longer matches,
  and `CASE IS > 1.6` does.
- **In the edition `next`, a value that makes its target's array smaller no longer writes outside it.** `a(5) = Shrink()` raises
  error 9 when `Shrink` leaves `a` without an element 5. Such a program could crash.
- **Breaking in the edition `next`: a variable belongs to the block that declares it.** A `DIM` in a loop, in a part of an `IF`,
  in a `CASE` or in a part of a `TRY` is known only there, and two blocks may use one name. The error for a use below the block
  names the block: move the `DIM` above it. `DIM SHARED` and `COMMON` in a block are errors.
- **Breaking in the edition `next`: a `DIM` that runs again starts fresh.** `DIM n AS LONG` in a loop is 0 at each pass, and an
  array has new elements, with the bounds that hold then. It kept its value before, and `DIM a(n)` raised error 10. Declare a
  variable that adds up over the passes above the loop.
- **Breaking in the edition `next`: the `DIM` says whether an array can be resized.** `DIM a(9)` and `DIM a(n)` are fixed.
  `DIM names() AS STRING` declares an array without elements that `REDIM names(9)` resizes; it declared a string before. A
  `REDIM` of any other array, or of a misspelled name, is a compile error that shows the `DIM` to write. `ERASE` of a fixed
  array clears it and keeps its bounds. `REDIM SHARED`, `'$DYNAMIC` and `'$STATIC` are errors.
- **Breaking in the edition `next`: a procedure that resizes its caller's array says so**:
  `SUB Grow (BYREF REDIM a() AS LONG)`. The elements of an array argument have exactly the parameter's type, so an
  `_UNSIGNED LONG` array no longer goes to a `LONG` parameter.
- **In the edition `next`, an array cannot be resized while one of its elements is passed `BYREF`.** The `REDIM` raises error 10.
  The procedure's parameter named memory that was already freed. A member array marked `_DYNAMIC` is not covered yet.
- **`FOR EACH n AS LONG IN items` declares its variable**, which is then known only in the loop, with `DIMINIT` on.
- **Breaking in the edition `next`: after a `FOR EACH` over an enum, the variable holds what the body left in it**, as after one
  over a list. It held the last member again.
- **Breaking in the edition `next`: whole numbers compute in 64 bits, and none is silently wrong.** `days * 24 * 60 * 60 * 1000`
  is 2592000000 for 30 days. A result or a stored value that does not fit raises error 6, where it lost its high bits before;
  `_CAST` still gives the low bits. Whole numbers compare by value, so -2 is less than an `_UNSIGNED LONG` of 1. A tight loop
  of additions takes up to 4 times as long in a default build, a whole game about 2% longer.
- **Breaking in the edition `next`: a fraction becomes a whole number only when the program says how.** `avg = sum / n` with
  `avg` a `LONG` is a compile error that offers `\`, `CLNG`, `INT` and `FIX`. The same holds for an argument, an index, and the
  operands of `\`, `MOD`, `AND`, `OR`, `XOR`, `EQV`, `IMP` and `NOT`: write `IF d <> 0 OR ready`, and `_SHL(1, k)` for `2 ^ k`.
- **Breaking in the edition `next`: fractions compute in `DOUBLE`**, and two `SINGLE`s in `SINGLE`. A written number takes the
  type beside it, so `s = 2.1` is true after `s = 2.1`. `/` by 0 raises error 11, and an infinite result error 6.
- **Breaking in the edition `next`: `&HFFFF` is 65535**, not -1. A written number that does not fit its place, as `i = 70000`
  with an `INTEGER`, is a compile error, and so is a 32-bit color in a `LONG`: declare it `AS _UNSIGNED LONG`.
- **Breaking in the edition `next`: a `FOR` does not round.** `FOR i = 1 TO 7 / 2` stops at 3, a step that may be a fraction is a
  compile error for a whole-number counter, and a step of 0 raises error 5.
- **Breaking in the edition `next`: a `CONST` computes as a statement does.** `CONST c = 2 ^ 3 ^ 2` is 64; it was 512.
  `CONST n% = 2.5` and `CONST b%% = 200` are compile errors, and so are such first values of a `STATIC`.
- **In the edition `next`, `PRINT +5` is allowed**, and a `+` or `-` before a string is an error.
- **Breaking in the edition `next`: an exit code that a `LONG` does not hold raises error 6.** `SYSTEM 4294967299` ended the
  program with 3.
- **Two new lints for the edition `next`:** `power-chain` asks for parentheses in `2 ^ 3 ^ 2`, and `computed-equality` warns of
  `=` and `<>` on a computed fraction, such as `x + y = .3`.
- **`CHAIN` passes the variables and arrays in `COMMON` to the program it starts**, as in QB64pe, on Windows. They
  arrived as zeros and empty strings. A `_BIT`, or a `TYPE` with a `STRING` member, in `COMMON` is now a compile error,
  as in QB64pe.
- **`qb64rust --check game.bas` checks a program and writes no file.** `-z` still writes the program's C++, in a folder
  `game.exe.qb64rust` beside it.
- **`-z` no longer deletes the built program when the source has an error.** Only a build removes an earlier one.
- **An `IF` without its `THEN` says so.** `IF x PRINT 3` was reported as "not supported yet: word `PRINT`".
- **`Show(3, 4)` or `Refresh()` without the extension `CALLPARENS` says what is missing**: the extension, or `CALL`.
  It was reported as "cannot read the arguments".
- **The formatter can write every SUB call with `CALL`**: `call-keyword = true` beside `call-parens = true` under
  `[format]` in `qb64rust.toml` (or `-f:CallKeyword=true`) gives `CALL Show(3, 4)`.
- **The formatter's `call-parens` writes a call with no arguments as `Refresh()`**, where it left `Refresh`.
- **The formatter no longer changes the case of single letters in a program with an error** where `call-parens` is on:
  `CALL save_game` became `CaLL save_game`.
- **A skill for AI coding agents**, `skills/qb64rust`, teaches them this compiler's language. The manual's "Using an AI
  assistant" says where to put it.

## 0.11.0

- **`TRY … CATCH … END TRY` takes run-time errors**, behind the new extension `TRYCATCH`, which the edition `next` turns
  on. The lines after `CATCH` run when anything goes wrong in the block or in a SUB that it called: a file is missing, the
  program raised an error of its own, or it has a mistake such as a bad subscript. The program then goes on after `END TRY`.
  The block works in a SUB, a FUNCTION and a module, where `ON ERROR` could not take their errors.
- **`ERROR 100, "No level file"`** gives an error a message of its own, with `TRYCATCH` on. `_ERRORMESSAGE$` gives it, and
  so does the program's report when nothing takes the error.
- **Breaking in the edition `next`: `TRY` and `CATCH` are reserved words.** A program that uses one as a name sets
  `trycatch = "underscore"` under `[extensions]` in `qb64rust.toml`; the words are then `_TRY` and `_CATCH`.
- **Breaking in the edition `next`: `ON ERROR` and `RESUME` are compile errors.** A `TRY` block takes their place. The
  edition `qb64pe` keeps both.
- **A statement that fails stores nothing where `TRYCATCH` is on**, as in the edition `next`. After `title = FirstLine$(f$)`
  fails, `title` keeps its value.
- **A new warning, `gosub-no-return`**, names a `GOSUB` routine that can leave its SUB or FUNCTION without
  `RETURN`, by `EXIT SUB`, by `END SUB` or by a `GOTO` that leads to one. The caller's next `RETURN` can then stop
  the program with "RETURN without GOSUB". Programs from QuickBASIC 4.5 and PDS 7.1, where this worked, have it.
- **A variable may be passed to a parameter that `VARPTR`, `VARSEG` or `SADD` names**, as old QuickBASIC mouse
  routines need. What the SUB writes through the address reaches the variable. It was a compile error, as in QB64pe.
- **A program that uses `VARPTR` or `SADD` no longer runs out of memory that is free.** Strings freed in
  conventional memory were not always given back, so a long loop could end in "Out of memory", as in QB64pe.
- **A program whose large variables do not fit in conventional memory ends in "Out of memory"**, not in a crash, as
  QB64pe's does. An example is a `STRING * 70000` whose `VARPTR` is taken.
- **Sound files of 2 GB or more open on Windows**, and `_SNDLEN` and `_SNDGETPOS` give exact `DOUBLE` values: 800
  frames at 8000 Hz are `.1`, where QB64pe gives `.1000000014901161`.
- **Sound programs on Linux no longer hang now and then without a sound card**, nor crash when they end while a MIDI
  file is being decoded.
- **Fixes QB64pe made after 4.7.0 are taken over**: Ctrl+Pause in a window ends the program, or gives 2 through
  `_EXIT`, where it paused the program. `_FULLSCREEN` works with a screen larger than the display. The two diagonal
  cursors of `_MOUSESHOW` are no longer swapped, `_MOUSESHOW` with no style keeps the cursor's shape, and an unknown
  style no longer shows a hidden cursor. `_SNDNEW` with a negative count gives 0 at once. On macOS a program may
  recurse as deep as on Linux.
- **A prompt such as `INPUT "Name? ", n$` reaches a pipe before its answer on Windows**, as it did on Linux. An editor
  that shows a console program's output saw the question only after the answer.
- **`PRINT 15 NOT 7` prints two items**, as in QuickBASIC: a `NOT` after an item of `PRINT` or `LPRINT` needs no `;`
  before it.
- **Programs are smaller.** On Windows a console program with one `PRINT` is 368 KB, where it was 819 KB. One with a
  window is 1,076 KB, where it was 1,526 KB, and Civil War Strategy is 5.0 MB, where it was 5.5 MB. A console
  program's files for the web are 470 KB, where they were 711 KB.
- **On the web, `GET` and `PUT` in turn on one file work.** A `GET` right after a `PUT`, without a position, read from
  the wrong place, and a `PUT` after a `GET` wrote to the wrong place.
- **The stack trace of a log entry names a procedure without its C++ types**: `INNER (QB64)`, where it was
  `INNER(short*, qbs*) (QB64)`.
- **On Windows, a program that uses HTTP is built with curl 8.24.0**, where it was 8.17.0.
- **On Linux and macOS, `OPEN` and `RUN` do as on Windows** where QB64pe's do not: a `PUT` to a file open with
  `ACCESS WRITE` goes to the place it names, not to the file's end; a file you may only read opens `FOR BINARY` and
  `FOR RANDOM`; a file you may only write is no longer emptied by a failed `OPEN`; and `RUN` of a program that is not
  there, or that you may not run, raises error 53.

## 0.10.0

- **`STATIC` takes a first value**, behind `DIMINIT`: `STATIC calls AS LONG = 0`. The value is a constant, stored
  once when the program starts and again by `CLEAR`. A whole number that does not fit the type is an error.
- **`CONST` takes a type**, behind `DIMINIT`: `CONST n AS LONG = 3`, read as `CONST n& = 3`.
- **An enum's value in an interpolated string writes its member's name**, as `PRINT` does: `$"{h}"` gives `Blue`.
- **An element or an item may be the first of several targets**: `a(1), r = DivMod(17, 5)`. This needs
  `RETURNVALUE` and `CALLPARENS`, since without `CALLPARENS` the line is a call of `a`.
- **In the edition `next`, a parameter's `TYPE` may be defined below its procedure**, and a `CONST` may use
  `_ANDALSO`, `_ORELSE` and `_NEGATE`.
- **Two forms QB64pe accepts now compile**: `END SUB` closing a FUNCTION or `END FUNCTION` closing a SUB, and a
  `DECLARE SUB` or `DECLARE FUNCTION` line whose parameters QB64pe never reads, such as QuickBASIC's `SEG`. The
  edition `next` refuses the mismatched `END`.
- **Dependencies per project**: a `[dependencies]` table in `qb64rust.toml` names the libraries a project uses,
  each from a git repository pinned by `rev`, `tag` or `branch`, or from a folder (`path`). `qb64rust fetch`
  checks them out into a cache in your profile and writes `qb64rust.lock`, the exact commit of each; `--update`
  resolves the pins again. `'$INCLUDE:'toolbox64/DS/HashTable.bi'`, `$USELIBRARY` and `IMPORT` find files in the
  dependencies, in the editor too. A build never fetches: a dependency that is not fetched is an error where the
  program uses it.
- **A program builds whatever its folder is called.** A space, `$`, `'`, `&`, `;`, `%` or a letter such as `日` in
  the path of a program's folder made its build fail, so a user whose profile is `C:\Users\John Smith` could build
  nothing in Documents. Such a program is now built in a folder inside libqb's `build` folder, and the finished
  files are moved beside it. `--keep-build` prints where that folder is. A library file of `DECLARE LIBRARY` still
  has to be in a folder without `$`, `&` or a letter outside the Windows code page.
- **Programs are smaller**, since the linker leaves out the code a program does not reach. A console program with
  one `PRINT` went from 1.50 MB to 0.82 MB on Windows, and from 0.51 MB to 0.25 MB on Linux. A small window
  program went from 2.32 MB to 1.53 MB, and from 1.18 MB to 0.85 MB. On Windows and Linux,
  `-f:ExtraLinkerFlags=-Wl,--no-gc-sections` keeps everything, should a library need it.
- **The compiler builds from a folder whose path has a space**, such as `C:\Users\John Smith\qb64rust` or
  `C:\Tools\QB64Rust IDE\qb64rust`. In 0.9.0 every build failed there with a clang error naming the path's
  second half (`no such file or directory: 'IDE/qb64rust/libqb/internal/c'`).
- **Infinity and NaN print as `INF`, `-INF`, `NAN` and `-NAN`** on every system, also in `STR$`. Leftover bytes of
  an earlier number could follow them, as in QB64pe.
- **Faults that QB64pe has too are fixed**: `PAINT` could write past its memory in a maze with very many branches,
  `PRINT USING` crashed on a `_FLOAT` of about 1E+770 or more, `DRAW` dropped commands after an `X` substring in a
  string longer than 65,535 characters, and `_KEYDOWN` could report a key as held after a character such as `€`.
- **On Linux, UTF-16 text cut off inside a character is invalid**, as on Windows, for `_UPRINTSTRING`,
  `_UPRINTWIDTH` and `_UCHARPOS`.
- **A refused `CONST` gives one error**, not a second one at each place its name is used.

## 0.9.0

- **Shared records**, behind the new extension `REFTYPES`. `REF TYPE City … END TYPE` defines a record that is
  shared and not copied, and `NEW City(cname = "Cairo")` makes one. After `b = a` both names refer to the same
  city, so records can refer to each other, as a city to its army and the army to its city. A place whose type
  says `OR NOTHING` may refer to no record. The compiler takes a field of it only after a test such as
  `IF c.army <> NOTHING THEN`, and a use that meets `NOTHING` at run time raises the new error 91, "Object
  variable not set". `=` and `<>` ask whether two values are the same record. A program frees nothing: a record
  goes when nothing can reach it, also when records refer to each other in a circle. Lists, maps, arrays, a
  `TYPE`'s members, parameters and FUNCTION results may all hold references. `PRINT`, `PUT`, `LEN`, `_MEM` and
  the like refuse them. The formatter, the editor's hover, completion and rename, and the debugger know them.
- **The edition `next` gained `REFTYPES`**, through the group `QB64RUST`. **Breaking**: `REF`, `NEW` and
  `NOTHING` can no longer name a variable or a procedure there. A project that uses one as a name sets
  `reftypes = "underscore"` under `[extensions]`, which spells the words `_REF TYPE`, `_NEW` and `_NOTHING`, or
  turns the extension off with `reftypes = false`.
- **A label that nothing uses is an error in the edition `next`.** **Breaking** there: take the label out.
  Outside `next` it stays the warning `unused-label`, shown with `-w`. Line numbers are free in both. No setting
  turns the error off.
- **The edition `next` leaves out older forms.** **Breaking** there: each is a compile error whose message shows what
  to write. A declaration names its type: `DIM a, b AS LONG` is refused at `a`, and so are a parameter and a FUNCTION
  without one, `DEFINT` and the like, and `_DEFINE`. `DECLARE SUB` and `DECLARE FUNCTION` lines are left out of a
  program, while `DECLARE LIBRARY` stays. A `GOTO` and a `RESUME label` may leave a block but not go into one, and
  the label of an `ON ERROR GOTO` or a `RUN` stands in no block. A SUB and a FUNCTION
  cannot share a name. `ON TIMER(1) Tick 3` is written `ON TIMER(1) Tick(3)`. A `$IF` takes no parentheses and no name
  that no `$LET` sets, but `$IF DEBUG = DEFINED` still asks. No setting turns these off. The edition `qb64pe` is as
  it was.
- **A list operation read as a label is named as such.** `cities.Clear: armies.Clear` is the label
  `cities.Clear` and one statement, so `cities` keeps its items. The message, an error in `next` and a warning
  elsewhere, says to write `cities.Clear` on a line of its own.
- **Error 91 has a message in every program**, "Object variable not set", where `ERROR 91` gave "Unprintable
  error".
- **A list or map copied for a call** no longer stops the compiler with an internal error when a later argument calls
  a FUNCTION, as in `Show([1, 2], Count(x))`.
- **An item that a FUNCTION removes while the statement still uses it** no longer reads freed memory. In
  `PRINT names[0] + F$`, where `F$` clears `names`, the text was lost. In `grid[0][F(0)]`, where `F` replaces the
  rows, the old row was read; now the item is found after `F` has run. The same holds for a list stored into an
  item, as `grid[0] = [F(0)]`. A string such as `LEFT$(names[0], 9)` passed to a SUB that clears `names` also keeps
  its text.
- **A member array of an item passed to a SUB**, as in `Cells people[0].scores(), Grow(1)`, no longer reads or
  writes freed memory when `Grow`, or the SUB itself, adds to `people` or clears it. The SUB gets a copy of the
  array, which is stored back when the call returns, as for an item. If the item is gone by then, error 9 is
  raised at the line of the call.
- **`--trace-values` no longer stops the compiler** on a store into a member of a record item, such as
  `p[0].age = 4` or `p[0].kids = ["a"]`. It gave "internal compiler error: a member of a place of type List". The
  store is counted as an `untraced` line `item` under the list's name.
- **`qb64rust --sanitize address` builds a program whose own C++ runs under AddressSanitizer.** The program stops
  with a report at a use of freed memory or a write past a block, in the code the compiler writes or in a
  `DECLARE LIBRARY` header, and the report names the BASIC line. libqb itself is built as before. On Windows the
  toolchain's `bin` folder must be on `PATH` when the program runs. Tested on Windows only. Not for the wasm
  target.
- **A file saved in QuickBASIC 4.5's binary format is one error** that says so and how to save it as text, where
  it gave a page of parse errors. The same holds for BASIC PDS 7.1's QBX, Visual Basic for DOS, and any other file
  that starts with the byte 0xFC and holds a zero byte, as the main file or an included one.
- **`_UPRINTWIDTH` and `_UPRINTSTRING` with encoding 8 treat text that ends inside a UTF-8 character the same on
  every platform**: the text is invalid, so the width is 0 and nothing is drawn. On Linux
  `_UPRINTWIDTH("a" + CHR$(195), 8)` gave 8.
- **`_LOADIMAGE` of an ICO or CUR file with 16 bits per pixel shows the file's colors.** The image was
  read with the wrong bits for each color and decoded a second time as a 24-bit one, with red and blue
  swapped. A 16-bit image with color masks of its own (`BI_BITFIELDS`) does not load.
- **`INPUT` of a `_FLOAT` takes a number of more than 1,024 digits.** The program crashed with an access
  violation, for example at 1,100 digits.
- **`_ARRAYCOPY` of an array of lists or maps is a compile error.** It was accepted, and the program crashed.
- **Renaming a `TYPE` in the editor** also works when the type is used in a list or a map, as `LIST OF City`. It
  was refused.

## 0.8.0

- **A variable declared with its value, and a `FOR` counter declared in its loop**, behind the new extension
  `DIMINIT`. `DIM n AS LONG = 5` declares `n` and assigns it 5 each time the line runs; each item of a list may
  have its own value (`DIM a AS LONG = 1, b AS LONG = a + 1`). `FOR i AS INTEGER = 1 TO 3` declares its counter,
  which is known only inside that loop, so two loops of one procedure may each declare `i`; a use of `i` after
  the loop is an error that names the `FOR` line. A value needs a written type (`DIM n = 5` is refused), and an
  array, `STATIC`, `REDIM`, `COMMON` and `SHARED` take no value.
- **Compound assignment**, behind the new extension `OPASSIGN`: `n += 1`, `n -= 1` and `n *= 2`. Each stores
  what `n = n + (1)` stores, with the same types, conversions and errors. The target may be a variable, an
  array element, a record's member or an item of a list or a map; its indexes and keys are evaluated once,
  before the value, so `a(NextSlot%) += 1` calls `NextSlot%` once. A FUNCTION's own name is refused as the
  target inside that FUNCTION; a result named after `RETURNS` is not, the first one too.
- **Interpolated strings**, behind the new extension `INTERPOLATION`: `$"Hello, {name$}! You have {n} items"`.
  Each expression in braces stands in the text, a string as it is and a number as `_TOSTR$` gives it, with no
  blank before it (`$"{n}"` is `5`, where `STR$(n)` is ` 5`). `{{` and `}}` give a brace and `""` a quote; a
  backslash is plain text. An empty `{}`, an unclosed `{`, a lone `}` and a value that is no number and no
  string are compile errors. A format in the braces (`{x:0.00}`) is not available yet. The text of each value
  is taken where it stands, so a FUNCTION in later braces that changes the variable leaves the earlier text as
  it was, and the string is always a value: passed to a SUB it is a copy, and `BYREF $"{s$}"` is an error. It
  may be the argument of a built-in statement, as `_PRINTSTRING (1, 1), $"{n}"`.
- **RETURN with a value, and several results**, behind the new extension `RETURNVALUE`. In a FUNCTION,
  `RETURN value` sets the result and leaves; in a SUB, a bare `RETURN` leaves. A FUNCTION may name several
  results, `FUNCTION DivMod (a AS LONG, b AS LONG) RETURNS (quotient AS LONG, remainder AS LONG)`, gives them
  with `RETURN a \ b, a MOD b`, and is called by a statement that takes them all, `q, r = DivMod(17, 5)`. Each
  result is a variable of the FUNCTION under its name, of any type a variable may have but `STRING * n`.
- **A FUNCTION's result written after its parameter list takes `RETURNS`** where `ENUM`, `COLLECTIONS` or
  `RETURNVALUE` is on: `FUNCTION Pair (a AS STRING) RETURNS LIST OF STRING`, `FUNCTION Mix (a AS Hue) RETURNS
  Hue`. **Breaking**: the form `AS type` there is now an error that names the form to write.
- **Copied arguments and `BYREF`**, behind the new extension `PARAMS`. Every argument of a SUB or FUNCTION
  defined in a file with it on is a copy: a number, a string, a record, a list, a map or a whole array.
  `BYREF` before a parameter, and before the argument at every call, shares the caller's variable: `SUB Bump
  (BYREF n AS LONG)`, `Bump BYREF total&`. A `BYREF` argument is a variable, an array element, a member or a
  whole array of the parameter's exact type. A file with `PARAMS` off calls such a procedure without the
  mark. `BYVAL` stays for `DECLARE LIBRARY` and is an error in a SUB's or FUNCTION's header.
- **The edition `next` gained `DIMINIT`, `OPASSIGN`, `INTERPOLATION`, `RETURNVALUE` and `PARAMS`**, through
  the group `QB64RUST`. **Breaking**: with `RETURNVALUE`, `GOSUB`, `ON … GOSUB`, `RETURN` in the main module
  and the `GOSUB` handlers of `ON TIMER`, `ON KEY` and `ON STRIG` are errors that say to write a SUB and call
  it. A project that keeps them sets `returnvalue = false` under `[extensions]`. With `PARAMS`, a procedure no
  longer changes its caller's variable through a parameter without `BYREF`; a project that keeps the old
  passing sets `params = false`. The other three break nothing: their forms were errors before.
- **A module's procedure may take or give a `TYPE` of a module it imports**: `SUB Show (p AS Geom.Pt)`, or
  `FUNCTION Make (x AS LONG) RETURNS Pt` after `IMPORT Pt FROM Geom`. Such a parameter could be refused as a type
  "defined below" the SUB, and an exported procedure that named it asked for the type to be exported again.

## 0.7.0

- **Unicode strings.** `$STRINGS:UTF8` at the top of the main file, or `strings = "utf-8"` under `[project]` in
  `qb64rust.toml`, makes the program's strings UTF-8, so a string may hold text in any language. A source file
  of the project that declares no encoding is then read as UTF-8, and an old include file saved as code page 437
  joins without being rewritten. Built-ins still count bytes (`LEN("é")` is 2). A screen reads the string as
  characters: `PRINT`, `_PRINTSTRING` and `_PRINTWIDTH` take one position a character. A text screen and a
  built-in font show code page 437's characters, and `?` for any other; a font loaded with `_LOADFONT` draws
  every character it has. `_UPRINTSTRING`, `_UPRINTWIDTH` and `_UCHARPOS` read UTF-8 when no encoding is given.
  Typed text arrives as UTF-8: `INKEY$` gives a typed character's bytes in one call, any character;
  `INPUT` and `LINE INPUT` take typed characters, and backspace removes a whole one; `INPUT$(n)` from the
  keyboard counts keys. On Windows the console shows UTF-8 for the run, and console input is read as UTF-8 on
  every version of Windows. `_SCREENPRINT` types any character. Without the line or the key, a program is built
  exactly as before. With
  `COLLECTIONS`, `FOR EACH c IN s$` gives each character's code point, in a code page 437 program too. The
  reference chapter "Unicode strings" has the rules. A test file of `qb64rust test` may have its own `$STRINGS`
  line.
- **Breaking: the edition `next` chooses UTF-8 strings.** In a project with `edition = "next"`, `LEN("é")` is
  now 2, and `CHR$(196)` is one byte, no character by itself, where it drew a box line. `qb64rust -w` names each
  `CHR$` above 127, and `strings = "cp437"` under `[project]` keeps code page 437 strings.
- **The standard module `Text`**, the first module that ships inside the compiler: `IMPORT Text` needs no file.
  Its eleven functions count, cut and convert by characters: `Text.Count`, `Text.Left$`, `Text.Right$`,
  `Text.Mid$`, `Text.Char$`, `Text.Code`, `Text.Codes`, `Text.FromCodes$`, `Text.Valid`, `Text.Cp437ToUtf8$` and
  `Text.Utf8ToCp437$`. An error in one is raised at the caller's line, as a built-in's is, and coverage, the
  traces and the debugger treat its code as a built-in's. A procedure a module exports may now have a built-in's
  name, as `Text.Left$`; it is called only with the module's name. A project's own `text.bas` is imported in its
  place. The reference chapter "The Text module" has the functions.
- **Two new lints.** `chr-above-127` warns of `CHR$` of a number from 128 to 255 in a UTF-8 program, where that
  byte is no character, and names the `Text.Char$` of its code page 437 character. `hides-standard-module` warns
  when `IMPORT Text` finds a file of the project's own instead of the standard module.
- **Six fixes in the runtime.** `_PRINTSTRING STEP(x, y)` draws from the last point, as `PSET STEP` does; it drew
  at (x, y) itself. `_UPRINTSTRING` with an image argument that raises an error leaves `_DEST` where it was; it
  left it on that image. Four fixes stop libqb reading or writing past a buffer:
  - `PAINT` with a tile of more than 64 rows paints each row as given. In `SCREEN 1` a row went into the next
    column, and in `SCREEN 2` and 7 to 12 it wrote past an array, which crashed QB64pe.
  - `GET` of a variable-length string whose length word says more than the `RANDOM` record holds raises error
    59, "Bad record length", as `PUT` of that string does. Before, it read bytes past the record.
  - `INPUT` of an `&H`, `&O` or `&B` number into an `_INTEGER64` takes every digit up to 64 bits. Before, the
    limit was whatever the stack held.
  - A hardware image with a size the graphics driver refuses, such as 4 by 3, no longer writes a pixel past its
    texture buffer.
- **libqb is built once and linked by parts.** libqb's objects go into a build folder in libqb's copy, one for
  each toolchain and set of flags. A build with another toolchain or with coverage keeps the other folder, where
  before it deleted every object and built them all again. A folder no build has used for 30 days is removed.
  `libqb.cpp` is compiled once for every program, not once for each set of features a program uses. A program
  links only the parts of libqb it uses: 14 parts, among them `PRINT USING`, `DRAW`, graphics `GET` and `PUT`,
  `_PUTIMAGE`, `SHELL` and the x86 emulator of `CALL ABSOLUTE`, come only with a statement that needs them. A
  `$CONSOLE:ONLY` program
  links no window code. On macOS such a program no longer shows a Dock icon. The first build after the update
  removes the objects an earlier version left beside libqb's sources and builds libqb again, which takes a few
  minutes.
- **Two fixes in modules.** A module's exported variable now works inside a SUB or FUNCTION of the file that
  imports it, and inside another module that imports it. Before, `Game.score` there was "not declared" under
  `OPTION _EXPLICIT`, and without it a new variable of its own, so the SUB read 0. A member of an exported
  record, `Game.player.moves`, now works too; it had the same faults everywhere.
- **Six topic guides, the third part of the guide.** Each explains one area of making a game in several steps:
  pictures and sprites, the keyboard, mouse and controllers, sound and music, saving and loading data, growing a
  program into modules with a first unit test, and finding a bug. Four of them end by adding their area to the
  tutorial's Gem Hunt. Their programs are written for the edition `next`, with lists, maps, enums and modules
  where those fit, and the tests judge them by reviewed recordings of qb64rust's own; what a command prints is
  shown in transcripts that the tests compare too (`docs\guide\topics\`).

## 0.6.0

- **Modules, the second language extension.** With `$EXTENSIONS:MODULES`, a file that starts with `MODULE Words`
  is a module: its names are its own, and its `EXPORT` line says which ones other files may use. A program
  writes `IMPORT Words` and calls `Words.Tidy$`, or imports names bare with `IMPORT Tidy FROM Words`. The
  module's file is found beside the importing file or in the project's folder. A module's top-level statements
  run before the main program. A module may declare C functions with `DECLARE LIBRARY`. Some statements, such as
  `GOTO` at the top level, `DATA` and `ON ERROR`, are not supported in a module yet. The reference chapter
  "Modules" has the rules. A test file of `qb64rust test` may import modules too.
- **Lists and maps, the extension `COLLECTIONS`.** With `$EXTENSIONS:COLLECTIONS`, `DIM names AS LIST OF STRING`
  declares a list that grows and shrinks, with items in square brackets (`names[0]`) and operations after a dot
  (`names.Add "Ann"`, `names.Count`, `names.Sort`, `names.Find`). `DIM ages AS MAP OF STRING TO LONG` declares a
  map, which keeps its keys in the order they were added. A list literal `["Ann", "Bob"]` builds a list.
  `FOR EACH` runs over a list's items or a map's keys. A list or a map is a value: `b = a` copies it. They may be
  items of each other, members of a `TYPE`, elements of an array and the result of a FUNCTION. An index or key
  that is not there raises error 9. The reference chapter "Lists and maps" has the rules.
- **The extensions `MODULES` and `COLLECTIONS` are in the group `QB64RUST`**, so the edition `next` turns them
  on, as it does `ENUM`.
- **Bright backgrounds in `SCREEN 0` after `_BLINK OFF`.** `COLOR 7, 12` now gives a bright red background, and
  `_BACKGROUNDCOLOR` gives 12. Before, only the low 3 bits were kept, so the background was 4. With `_BLINK ON`
  nothing changes. This is QB64pe's own later fix, taken as it is (`DIVERGENCES-QB64PE.md` D-093).
- **SUB calls with parentheses, the extension `CALLPARENS`, and `next` gains it.** With `$EXTENSIONS:CALLPARENS`,
  a SUB is called as `Show(3, 4)`, with no `CALL`, and a list's operation as `names.Add("Ann")`. The parentheses
  belong to the call, so `Bump(n)` passes `n` itself and the SUB can change it; `Bump((n))` passes a copy. Built-in
  statements keep their forms. The extension is in the group `QB64RUST`, so the edition `next` turns it on.
  **BREAKING for a project in `next`:** a call written `Show 3, 4` no longer compiles, and the error shows the
  line to write. A line `Bump(n)` or `Bump (n)` that passed a copy now passes `n` itself. A project that keeps
  its old calls writes `callparens = false` in its `[extensions]` table. To move it, keep that line, run
  `qb64rust -y -f:CallParens=true` on each file, then remove the line: the new rewrite `CallParens` (`call-parens`
  under `[format]`) writes every call in the new form and keeps what each passes, so `Bump (n)` becomes
  `Bump((n))`. The reference chapter "Procedures" has the rules.

## 0.5.0

- **Editions: `edition = "next"` for the modern language.** `edition` under `[project]` in `qb64rust.toml` names
  the language a project is written in. `"next"` turns on every fix, the language extensions of `QB64RUST`, UTF-8
  source files, and declared variables: the program is checked as if it began with `OPTION _EXPLICIT`. `"qb64pe"`,
  the default, is QB64pe 4.7.0's language, so a project without the line builds as before. The file's
  `[fixes]`, `[extensions]`, `encoding` and the new `explicit = true|false` go over the edition. On the command
  line, `--edition next|qb64pe` replaces the file's `edition`, and `qb64rust --list-editions` lists the editions.
  What `next` turns on may grow in later releases; this changelog will say when. `qb64rust init` in an empty
  folder now writes `edition = "next"`, and takes `--edition` (manual, "The settings file"; reference, chapter
  "Editions").
- **macOS on Apple silicon.** `qb64rust-macos-arm64-<version>.tar.gz` builds, runs and debugs programs on a Mac
  with an M1 or later, with Apple's `clang++` from the Xcode Command Line Tools (`xcode-select --install`); nothing
  is downloaded. A program behaves as QB64pe's macOS build of it: `_OS$` is `[MACOSX][LINUX][64BIT][ARM]`, `$IF
  LINUX` and `$IF MAC` are both true, a `_FLOAT` holds what a `DOUBLE` holds, and `DECLARE LIBRARY` finds
  `.dylib` files. `SINGLE` and `DOUBLE` arithmetic gives the digits it gives on Windows and Linux. The download is
  not signed by Apple: after unpacking it, run `xattr -dr com.apple.quarantine` on its folder (MANUAL, "On
  macOS"). An Intel Mac is not supported.
- **Language extensions, and the first one: `ENUM`, a checked type.** A file turns an extension on with a line
  `$EXTENSIONS:ENUM`, and a project with `[extensions]` in `qb64rust.toml`. An `ENUM` block names its members,
  written `Hue.Red`. Giving an enum a plain number or another enum's value is a compile error, and so is a
  `SELECT CASE` that misses a member and has no `CASE ELSE`. `ENUMNAME$`, `ENUMVALID` and `FOR EACH c IN Hue`
  work on them. QB64pe cannot build a file that uses an extension (reference, chapters "Language extensions" and
  "Enums").
- **`hides-shared` reports more locals.** A `DIM` in a SUB of another type under the plain name of a `DIM SHARED`
  variable (`DIM score` beside `DIM SHARED score AS LONG`) now gets the warning, and so does a local array of
  another type than a `DIM SHARED` array, as "a new local array" (reference, chapter "Lints").
- **The lint warning `sets-clock`.** `DATE$ =` and `TIME$ =`, which set the computer's clock in QuickBASIC 4.5,
  do nothing in QB64, and QB64pe says nothing. The warning now points at each one (MANUAL, "Warnings about likely
  mistakes").
- **QuickBASIC's `CDECL` and `BYVAL` in a `DECLARE` line.** `DECLARE SUB s CDECL (x AS INTEGER)` and
  `DECLARE SUB s (BYVAL x AS INTEGER)` now build, as in QB64pe, which ignores such a line. Both mean nothing:
  the `SUB` takes its arguments as its own line says (reference, `DECLARE`).
- **A cookbook, the first part of a guide beside the reference.** 28 short recipes, one task each: read a line or
  a number, a menu, the arrow keys, files, a high score, a window, shapes, a picture, a sprite without flicker, a
  game loop, sound, sorting, splitting, records, random numbers, formatting, time and errors. Each recipe's program
  is compiled and run by the tests and compared with QB64pe's (`docs\guide\README.md`).
- **A tutorial for someone who has never programmed.** Ten chapters, read in order, build a maze game, Gem Hunt:
  `PRINT`, variables, `IF`, loops, a window, keys, arrays and `DATA`, `SUB` and `FUNCTION`, a user type, and a file
  of best scores. Every program a chapter shows runs in the tests and is compared with QB64pe's, and the last one
  is played through all three mazes (`docs\guide\tutorial\`).
- **A glossary of BASIC terms** in the reference, for readers new to BASIC (`docs\reference\glossary.md`).
- **`qb64rust serve` keeps serving when nothing reads its output.** Before, `qb64rust serve | head -1` ended the
  server as soon as `head` stopped reading, with "Broken pipe".

## 0.4.0

- **The wasm target (experimental).** `qb64rust -x --target wasm game.bas` builds a window program for a web page,
  and `qb64rust serve game.bas --open` serves it on this machine. The folder `build\web` is what a web host needs.
  It needs the Emscripten SDK, 815 MB, which `qb64rust toolchain install --target wasm` fetches. What a page has
  and does not have, such as `SHELL`, is in the reference's chapter "The wasm target" (README, "Features"; MANUAL,
  "A game in a browser").
- **The call stack of a runtime error.** A program built with `--call-trace`, with `call_trace = true` in
  `qb64rust.toml` or for the debugger lists, under the error's line, the SUBs and FUNCTIONs that were running and
  the line of each call (MANUAL, "The call stack of a runtime error").
- **UTF-8 source files.** A file that says it is UTF-8, by a line `'$ENCODING:UTF8` or by `encoding = "utf-8"` in
  `qb64rust.toml`, has each character of its strings stored as its code page 437 byte: `LEN("─")` is 1 and the
  screen shows `─`. `qb64rust convert --to utf8|cp437` rewrites files. A file that declares nothing is read as
  before, and the warning `undeclared-utf8` names one that looks like UTF-8 (MANUAL, "UTF-8 source files").
- **More lint warnings.** `never-set`: a variable of a SUB that is read and never set. `single-fraction`: a SINGLE
  set to a fraction such as `.3` and used in a product stored in an integer. `pds-function`: `CURDIR$`, `DIR$`,
  `STACK` or `SAVEPOINT` with no argument, which are BASIC PDS 7.1's functions and plain variables in QB64
  (MANUAL, "Warnings about likely mistakes").
- **`qb64rust init`** asks where the program goes and which data files it reads, and writes the folder's
  `qb64rust.toml`. The file lists every other setting as a commented line (MANUAL, "The settings file").
- **Layout and lints in `qb64rust.toml`.** A `[format]` table sets the keyword case, the indent and the layout of
  `qb64rust -y` for everyone who builds the project. A `[lints]` table turns lint warnings off, one by one or all
  at once (MANUAL, "The settings file").
- **`exclude` in `qb64rust.toml`.** `exclude` in `[project]` names files and folders the editor leaves alone: no
  errors, no warnings, no formatting (MANUAL, "The settings file").
- **Two rewrites in the formatter**, both off by default. `one-statement-per-line` in the `[format]` table puts
  each statement of a line packed with colons on a line of its own, and `block-if` writes a single-line `IF` as a
  block (MANUAL, "The settings file").
- **Formatting a program with an error.** Only a syntax error stops `qb64rust -y`; a SUB that is not defined or a
  type error no longer does. `qb64pe -y` writes nothing for such a program (`DIVERGENCES-QB64PE.md` D-064).
- **A syntax error at `AndAlso` or `OrElse` asks "did you mean `_ANDALSO`?"**, as for any word that is QB64's with
  an underscore.
- **Eighteen forms that QB64pe rejects are plain errors now.** They were "not supported yet" here. Among them:
  `VARPTR` of a `TYPE` member and `_OFFSET` of a whole `STRING` array.
- **Libraries.** A `DECLARE LIBRARY` header beside a `$USELIBRARY` file is found from any working folder. A
  library SUB and FUNCTION of one name are accepted, as in QB64pe. A `DECLARE FUNCTION` may give its type after
  `AS`, a library's parameter may have a procedure's name, and an array may have a constant's name.
- **Strings past 2 GB.** A program whose strings pass 4 GB together no longer crashes. A concatenation longer than
  2,147,483,647 bytes and `_READFILE$` of a file of 2 GB or more are runtime errors (`DIVERGENCES-QB64PE.md` D-066,
  D-067).
- **Five fixes QB64pe made after 4.7.0.** `_TITLE$` and `_DROPPEDFILE$` no longer read freed memory, `_ICON` does
  not hang with `$SCREENHIDE`, `TIMER` with an accuracy finer than .001 reads microseconds, and `_SNDCLOSE` frees
  a `_MEMSOUND` block safely (D-080 to D-084).
- **A window of the screen's size at any display scale on Windows.** At 125% a 1280 x 960 screen got a window of
  1024 x 768 pixels (D-079).
- **The fix `quickbasic-argument-errors`.** With it on, the arguments QuickBASIC 4.5 rejects raise error 5: `0 ^
  -1`, `INSTR` and `MID$` with a start below 1, `SPACE$` and `STRING$` of a negative count. Off by default.
- **A language reference.** `docs/reference` has a page for every statement, function, keyword and metacommand,
  with examples that are recorded test programs.
- **`PRINT` with a comma ends when a console program's output goes to a file.** On Windows, `program > out.txt`
  with `PRINT "a", "b"` in a `$CONSOLE:ONLY` program wrote spaces for ever, as QB64pe's program does. It now
  writes the console's 10-column zones and ends (`DIVERGENCES-QB64PE.md` D-011).
- **A program built with `qb64rust` is next to its source again**, as with QB64pe, unless `qb64rust.toml` names an
  output folder or has a `copy` list. Builds from `main` since 2026-11-21 put it in a folder `build`. That folder
  is no longer used and can be deleted.
- **Known limits of this release.**
  - A few forms that QB64pe accepts give the error "not supported yet", which names the form: `CALL INTERRUPT` and
    `CALL INTERRUPTX`; `VARPTR`, `VARSEG` and `VARPTR$` of a whole array of strings or of a `TYPE`; `_OFFSET`,
    `_MEMGET`, `_MEMPUT` and `_MEMFILL` of a variable-length string element or of a `_DYNAMIC` member array; a
    `STATIC` variable in a SUB beside a `DIM SHARED` one of the same name; a `TYPE` named like a keyword; a string
    element in parentheses as an argument, `f((a$(1)))`.
  - A few programs that QB64pe compiles stop at "name already in use", among them programs that include InForm-PE's
    `InFormPropertyGrid.bm`.
  - The wasm target is experimental: a page has no `SHELL` and no window of the system, and a very deep recursion
    ends the page's program without error 256. The reference's chapter "The wasm target" lists the rest.
  - On Linux with no sound device, a program that plays sound can crash, as QB64pe's does.
  - There is no macOS release.

## 0.3.0

- **The compiler as a download of its own.** The release page also has `qb64rust-win-x64-<version>.zip`: the
  same `qb64rust.exe` and copy of libqb as in the extension, for a command line, a build script or another
  editor. Unpack it into a folder you can write to, run `qb64rust toolchain install`, and read its `MANUAL.md`. The
  compiler finds the `libqb` folder beside it. `qb64rust --version` prints its version, which is the extension's,
  and `qb64rust --help` prints its options.
- **Linux x64.** The compiler runs on Linux (glibc), as a `qb64rust-linux-x64-<version>.tar.gz` download. Programs
  build with the system's `g++` and the packages libqb needs; when they are missing, the first build says which.
  `DECLARE LIBRARY` finds `.so` files and `DECLARE DYNAMIC LIBRARY` loads them; `$IF LINUX` is true there.
- **The same results on Linux as on Windows.** QB64pe leaves the order of a call's arguments and an operator's
  operands to the C++ compiler, so a program whose parts change and read the same state printed other results on
  Linux. Such parts now run left to right, as on Windows, on every platform. `SWAP` with FUNCTION calls in its
  indexes is one case of this (`DIVERGENCES-QB64PE.md` D-054, D-060).
- **The compiler starts on a clean Windows.** `qb64rust.exe` no longer needs Microsoft's Visual C++ runtime
  (`VCRUNTIME140.dll`), which 0.2.0 needed and a fresh Windows 11 does not have.
- **QB64pe is no longer needed to build.** `qb64rust toolchain install` downloads a C++ toolchain: llvm-mingw
  23.1.2 from github.com/mstorsjo/llvm-mingw (190 MB, about 460 MB on disk, checked against its SHA-256), the
  toolchain QB64pe ships byte for byte.
- **Lint warnings.** With `qb64rust -w`: a name used only once, a SUB, FUNCTION or label never used, a local
  variable that hides a `SHARED` one, and code that cannot be reached. Warnings never stop or change a build.
- **Unit tests of BASIC code.** The new `qb64rust test` runs the `SUB Test…` of each `*_test.bas` file, with
  assertions such as `AssertEqualInt` and `AssertEqualStr`. Each test runs in a process of its own and passes only
  when its SUB returned. Tests are for console-only code.
- **Formatting.** `qb64rust -y` lays a program out. The layout is the same as QB64pe's.
- **Debugging.** `qb64rust --debug` builds a program that the VS Code extension debugs by BASIC line.
- **A program that ends on a runtime error exits with code 1.** An error no handler takes (with
  `QB64PE_NOPROMPT=y`, or "no" at "Continue?") or a critical error such as a failed `_ASSERT` now gives exit code 1,
  so scripts and CI can see the failure; QB64pe's program exits 0 (`DIVERGENCES-QB64PE.md` D-012). A program that
  goes on after the error is unchanged.
- **New command-line options.** `qb64rust test --coverage` records line coverage of a test run.
  `qb64rust toolchain install --from-zip <file>` installs the C++ toolchain from a zip already downloaded, with the
  same SHA-256 check. `qb64rust --trace-values` builds a program that records each value stored in a variable.
  QB64pe's switches `-c`, `-e`, `-s` and `-p` are accepted (`-p` removes the libqb objects that builds wrote;
  `DIVERGENCES-QB64PE.md` D-058).
- **Forms QB64pe accepts, now accepted too:** `_BIT` and `_BIT * n` parameters of a SUB or FUNCTION (QB64pe 4.7.0
  fails its own C++ build for them; D-057), and a bare `RETURN` before `ELSE` in a one-line `IF`
  (`IF a = 0 THEN RETURN ELSE CALL s`).
- **Errors QB64pe gives, now given too:** a name of more than 40 characters, and `ON LOCAL ERROR GOTO` (BASIC PDS
  7.1). The second error says to use `ON ERROR GOTO` with the handler in the main module.
- **Fixes of QB64pe's behaviours, behind a switch.** A `qb64rust.toml` beside a program (or in a folder above it)
  turns named fixes on: `[fixes]` with `all = true`, and `<name> = false` to leave one off. Eight fixes so far:
  `RESUME NEXT` after an error in a block's condition goes on after the block, a `DIM` with no element is error 5,
  `STATIC` beside a shared dynamic array is the SUB's own, and four that make QB64pe's odd forms compile errors (a
  whole array `a()` as a value, `RESUME` or `RUN` in a SUB or FUNCTION) or service an error under `$CHECKING:OFF`
  in time, and one that makes a bit number outside 0 to 63 in `_SETBIT` and its kin error 5.
  `qb64rust --list-fixes` lists them; `--fixes on|off` and `--fix <name>=on|off` set them for one build.
  A program with no `qb64rust.toml` builds as before. The language server reads the same file and checks the open
  programs again when it changes.
- **Crashes and memory errors QB64pe has, fixed for every program**: a `DIM` with fewer than no elements, `STATIC`
  beside a shared array, a whole array used after `ERASE`, a `_MEM` block of an erased array, a `STRING * n`
  member passed to a C library, `RESUME` and `RUN` inside a SUB, and `_CAST` of a constant out of range
  (`DIVERGENCES-QB64PE.md`, D-040 to D-047).
- **Hangs and crashes in QB64pe's runtime, fixed for every program**: console `INPUT`, `LINE INPUT` and `INPUT$`
  at the end of a redirected input raise error 62 instead of waiting for ever, and `END` no longer waits for a key
  that cannot come; `BLOAD` and `BSAVE` past the block of conventional memory raise error 5; freeing a `_MEMNEW(0)`
  block no longer frees memory twice; `_STATUSCODE` of a handle never opened is error 52; a division by zero is
  trappable with `ON ERROR`, as in QuickBASIC; bit numbers of 64 or more give the same value as a constant and as a
  variable (`DIVERGENCES-QB64PE.md`, D-048 to D-053).

## 0.2.0

The first release of the compiler, inside the VS Code extension only (Windows x64).

- **QB64pe is still needed**: its C++ toolchain builds the program (tested with QB64pe 4.7.0).
- **The first build after installing takes longer** (about 40 seconds for a console program): it builds the
  QB64pe runtime library once.

## 0.1.0

No compiler yet: the VS Code extension alone, which built and ran programs with QB64pe.
