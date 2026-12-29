---
name: qb64rust
description: Write, check, fix, build and test BASIC programs for the QB64Rust compiler (.bas, .bi and .bm files, qb64rust.toml). Use for any BASIC code in a project that builds with qb64rust, including code that began as QBasic, QuickBASIC or QB64.
---

# QB64Rust

QB64Rust compiles the BASIC of QB64 Phoenix Edition (QB64pe) and adds a modern language to it. Do not write it from
memory of QBasic or QB64: the forms below differ, and the compiler is the judge.

## 1. Find the edition

Look for `qb64rust.toml` in the program's folder, then in the folders above it.

- `edition = "next"` under `[project]`: the modern language. Sections 3 and 4 hold.
- `edition = "qb64pe"`, no `edition` key or no such file: the language of QB64pe 4.7.0. Each file turns on what it
  wants of section 3 with a line at its top, such as `$EXTENSIONS:COLLECTIONS`. `qb64rust --list-extensions` names
  them all. Section 4 does not hold.

Do not change a project's edition unless you are asked to.

## 2. Check after every change

```text
qb64rust --check game.bas            print the errors, as file:line:column; writes no file
qb64rust --check -w game.bas         the warnings about likely mistakes too
qb64rust game.bas -o game.exe        build the program
qb64rust test                        run the test SUBs of the *_test.bas files
```

- The exit code is 0 when the program is right, and 1 when it has errors.
- Check the program's main file, not a file it includes.
- An error that starts "not supported yet" names something this compiler cannot do yet. Write it another way.
- Run a program only when it has `$CONSOLE:ONLY` and asks for no input. Any other opens a window or waits. End it with
  `SYSTEM`, since `END` waits for a key.
- Set the environment variable `QB64PE_NOPROMPT=y` for each run. A run-time error then goes to stderr and ends the
  program with exit code 1. Without it, the error opens a message box and waits for a person.

## 3. The modern forms

Each block is a whole program of the edition `next`.

Declare every variable with a type. `DIM` may give the first value, and a `FOR` may declare its variable:

```basic
DIM total AS LONG = 5
FOR i AS LONG = 1 TO 3
    total += i
NEXT
PRINT $"{total} points"
```

Lists and maps. Items stand in square brackets, and a list counts from 0. Ask `Has` before you read a key that may be
missing, since reading it is an error:

```basic
DIM names AS LIST OF STRING = ["Cy", "Ann"]
DIM ages AS MAP OF STRING TO LONG
names.Add("Bob")
names.Sort()
ages["Ann"] = 30
IF ages.Has("Ann") THEN PRINT ages["Ann"]
FOR EACH who AS STRING IN names
    PRINT who
NEXT
FOR EACH k AS STRING IN ages
    PRINT k; ages[k]
NEXT
PRINT names.Count; names[0]
```

A list or a map is a value: `b = a` copies it. For records that two names share, look up `REF TYPE`.

Procedures. A SUB is called with parentheses. Every argument is a copy, unless `BYREF` stands at the parameter and at
the call. `RETURN` gives a result:

```basic
DIM score AS LONG
Bump(BYREF score, 2)
PRINT score; Twice(score)

SUB Bump (BYREF n AS LONG, amount AS LONG)
    n += amount
END SUB

FUNCTION Twice (n AS LONG) RETURNS LONG
    RETURN n * 2
END FUNCTION
```

Errors:

```basic
DIM title AS STRING
TRY
    OPEN "game.txt" FOR INPUT AS #1
    LINE INPUT #1, title
CATCH
    PRINT "Not read: "; _ERRORMESSAGE$
FINALLY
    CLOSE #1
END TRY
```

An array that changes size is declared with `()`:

```basic
DIM board(9) AS LONG
DIM moves() AS LONG
REDIM moves(20)
REDIM _PRESERVE moves(40)
PRINT UBOUND(board); UBOUND(moves)
```

## 4. Old habits that are errors in `next`

| Do not write | Write |
|---|---|
| `x = 5` with no `DIM` | `DIM x AS LONG = 5` |
| `DIM a, b AS LONG` | `DIM a AS LONG, b AS LONG` |
| `Show 3, 4` for a SUB of the program | `Show(3, 4)`. Built-in statements stay as they are: `LOCATE 1, 2` |
| `FUNCTION Half (x AS LONG)` | `FUNCTION Half (x AS LONG) RETURNS LONG` |
| `DECLARE SUB Show (n AS LONG)` | Leave it out. `DECLARE LIBRARY` stays |
| `ON ERROR GOTO`, `RESUME` | A `TRY` block |
| `GOSUB` | A SUB |
| `DEFINT A-Z` | A type in each `DIM` |
| `n = a / b` with `n` a LONG | `n = a \ b` or `n = CLNG(a / b)` |
| `c = _RGB32(255, 0, 0)` with `c` a LONG | `DIM c AS _UNSIGNED LONG` |
| A `DIM` in a loop or an `IF`, and the name used below it | The `DIM` above the block |

A whole number that does not fit its type is a run-time error there, not a wrapped value.

## 5. Look a word up before you use it

The language reference has a page for each word and a chapter for each subject. Read a word's page before you use the
word for the first time in a project.

The pages are Markdown files under https://raw.githubusercontent.com/davidshq/QB64Rust/main/docs/reference/:

- `README.md`: the list of every word and chapter.
- `entries/<word>.md`: one word, in lower case, with `-str` for a `$` at its end and `meta-` for one at its start:
  `entries/map.md`, `entries/_tostr-str.md`, `entries/meta-extensions.md`.
- `chapters/<subject>.md`: `collections`, `procedures`, `modules`, `error-handling`, `numeric-semantics`, `editions`.
- `coming-from-qb64pe.md`: what differs from QB64pe.

For a person, the same pages are at https://davidshq.github.io/qb64rust-website/docs/.

QB64pe's wiki describes QB64pe. It knows nothing of sections 3 and 4.
