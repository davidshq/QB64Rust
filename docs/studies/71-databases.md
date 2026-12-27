# 71. Databases: their history in BASIC, what others ship, and what QB64Rust should support

**Status:** open until the user answers §9. Written by Claude on 2026-12-20, at the user's request: "we need a
study on databases … which ones do we need to support? what do we currently have for db support? what do other
major languages do? should these be dependencies?"

The recommendations and the judgments are Claude's. The one ruling this study builds on is the user's: SQLite is
a package, not part of the standard library (`DECISIONS.md` 2026-12-17).

## 1. Short answer

- **What we have today is what QuickBASIC had:** record files (`OPEN … FOR RANDOM` with a `TYPE`), and
  `DECLARE LIBRARY` to call someone else's database library. There is no database module and no SQL (§3).
- **Support SQLite first, then nothing until a program asks.** SQLite covers what BASIC programs use a database
  for: a file of data beside the program. It is the one database that other languages ship (§5).
- **After SQLite, in this order when a program asks:** PostgreSQL, MySQL and MariaDB, ODBC on Windows, and a
  small reader and writer of dBASE's `.dbf` files. Paradox, Btrieve, FoxPro's own additions, Access files and
  PDS's ISAM are not worth building (§6).
- **Yes, every one is a dependency.** That follows the rule of 2026-12-17: what is large, hard to keep secure or
  built on other people's code is a package. No language compared ships a server's driver in its standard
  library, except Bun and the commercial BASICs (§5, §7).
- **The real work is not the database.** It is two things the package needs first: `[dependencies]` that can
  bring C code along, and a few language features (§7, §8).

## 2. The history: how programs kept data, from QuickBASIC on

### 2.1 Record files (1975 to about 1990)

Microsoft's BASICs had no database. A program kept its data in files it laid out itself:

- **Sequential files**: `PRINT #`, `WRITE #`, `INPUT #`. Read from the start, written whole.
- **Random files**: `OPEN … FOR RANDOM … LEN = n`, with every record the same length, read and written by
  number with `GET` and `PUT`. Before QuickBASIC 4 a record was laid out with `FIELD`, `LSET` and `MKI$`. From
  QuickBASIC 4 on it was a `TYPE`.
- **Indexes were written by hand**: a second file of keys and record numbers, kept sorted, or a search through
  the whole file. `LOCK` and `UNLOCK` let several programs on a network share a file.

One program of the community suite shows the habit: `lhg_baseball\util\PARKS.BAS` opens `PARKS.DBF` with
`FOR RANDOM … LEN = 240`. The name says "database", and the file is the program's own records.

### 2.2 The PC databases (1980 to about 1995)

These were products with a language of their own. A BASIC program reached their files through an add-on library.

| Product | Dates | What it left behind |
|---|---|---|
| dBASE | Written as Vulcan (1978); dBASE II from Ashton-Tate (1980); III (1984); IV (1988); Borland bought Ashton-Tate in September 1991 | The `.dbf` file, introduced with dBASE II. It is still written today: a shapefile's attribute table is a `.dbf` |
| FoxBASE, FoxPro | FoxBASE (1984), renamed FoxPro by 1989; Microsoft bought Fox Software in 1992; Visual FoxPro 3.0 (1995); 9.0 was the last, and its support ended on 2015-01-13 | A faster dBASE with the same file, plus its own memo and index files |
| Paradox | Ansa Software (1985); Borland completed its purchase of Ansa in September 1987; sold to Corel in 1997; last updated in 2009 | Its own `.db` files, which few tools read today |
| Btrieve | SoftCraft (1982); Novell bought it in 1987 | A record manager with indexes and no query language, called from a program. It had interface routines for Microsoft QuickBASIC and Turbo Basic. It is sold today as Actian Zen |

Sources: Wikipedia's pages "dBASE", ".dbf", "Visual FoxPro", "Paradox (database)", "Btrieve" and "Actian Zen";
TechTarget, "Visual FoxPro"; EDM2, "Btrieve". Sources differ on whether Ashton-Tate licensed Vulcan in 1980 or
1981. Clipper, the dBASE compiler, belongs here too; its dates were not checked.

### 2.3 Microsoft puts a database into BASIC (1989 to 1996)

- **ISAM in BASIC PDS 7 and Visual Basic for DOS.** A table is opened as `OPEN file$ FOR ISAM RecordType
  "TableName" AS #n`. The program picks an index with `SETINDEX`, finds a record with `SEEKEQ`, `SEEKGE` or
  `SEEKGT`, and reads it into a `TYPE` variable with `RETRIEVE`. There is no query language: it is the record
  file of §2.1 with indexes and transactions kept by the runtime. Our copy of PDS 7.1 has it
  (`..\pds71\install\ISAMDEM1.BAS`, `PROISAM.OBJ`, `ISAMPACK.LIB`), and Visual Basic for DOS shipped it too
  (`..\basic-renaissance\15-vbdos-features.md`).
- **ODBC 1.0, September 1992.** One C interface to any database that has a driver.
- **Visual Basic 3.0, May 1993.** It came with the Jet engine of Microsoft Access, objects to use it (DAO) and a
  data control that bound a form's fields to a table. This is the point where "BASIC" and "database program"
  became one thing for a decade (`..\language-history\chapters\07-objects-and-windows.md`).
- **ADO, October 1996**, one object layer over any source. ADO.NET followed with .NET; its date was not checked.

Sources: PDS 7 help files (fragglet.github.io, `bas7advr.hlp`); Wikipedia, "Open Database Connectivity" and
"ActiveX Data Objects"; Microsoft Learn, "Data Access API of the Day, part I".

### 2.4 SQL servers and SQLite (1995 to now)

The free SQL databases arrived: MySQL, PostgreSQL and, in 2000, SQLite (dates from general knowledge, not
checked). Languages answered with one interface and a driver per database: ODBC, Java's JDBC, Python's DB-API
(PEP 249), PHP's PDO, Go's `database/sql`.

SQLite is the direct heir of §2.1. It is a library inside the program, and the database is one file. Its own
site calls it the most widely deployed database engine, with copies in every smartphone
(<https://sqlite.org/mostdeployed.html>).

**What developers use now** (Stack Overflow Developer Survey 2025, all respondents, 26,083 answers,
<https://survey.stackoverflow.co/2025/technology/>):

| Database | Used by | Among those learning to code |
|---|---|---|
| PostgreSQL | 55.6% | 39.2% |
| MySQL | 40.5% | 47.7% |
| SQLite | 37.5% | 39.4% |
| Microsoft SQL Server | 30.1% | 16.2% |
| Redis | 28% | 12.1% |
| MongoDB | 24% | 28.5% |
| MariaDB | 22.5% | 20.3% |
| Microsoft Access | 4.8% | 8.7% |
| DuckDB | 3.3% | 2.8% |

dBASE, FoxPro and Paradox are not on the list.

## 3. What QB64Rust has today

| Need | What there is | What is missing |
|---|---|---|
| Records in a file | `OPEN … FOR RANDOM`, `GET`, `PUT`, `FIELD`, `LSET`, `MKI$` and `CVI`, `LOCK` and `UNLOCK` (`docs\reference\entries\open.md` and the pages beside it) | Indexes, searching, transactions: the program writes them |
| Data in memory | `LIST OF`, `MAP OF`, records, `REF TYPE` | Nothing that outlives the run |
| A whole file at once | `_READFILE$`, `_WRITEFILE` | – |
| Someone else's database library | `DECLARE LIBRARY` calls C from a header, a static library or a DLL | It cannot pass an array or a procedure to call back, and nothing runs when a handle goes out of scope (`studies\53` §2) |
| SQLite | Nothing of ours. `jakebullet70/QB64-SQLite` wraps `sqlite3.dll` with `DECLARE DYNAMIC LIBRARY`; it is in the community suite, and 2 of its 3 files are on `tests\community\pass.list` | A module; and the user must find and ship the DLL |
| A SQL server | Nothing. The QB64 wiki's "SQL Client" page declares `mysql.dll` by hand, and a forum thread calls `odbc32` the same way | – |
| PDS's ISAM | Nothing. `docs\todo\someday\quickbasic-and-pds.md` leaves it off: "large and rare" | – |
| The wasm target | A page's files live in the browser's IndexedDB (`docs\todo\someday\runtime-and-platforms.md`) | `DECLARE DYNAMIC LIBRARY` has no meaning there; a prebuilt `.a` or a header does (`docs\reference\chapters\wasm-target.md`) |

**No program we know needs ISAM.** A search of the community suite's clones for `FOR ISAM`, `SETINDEX` and
`SEEKEQ` found no ISAM table. The one `SETINDEX` is a call in `lhg_collegebb\util\TOM.BAS`; the others are
variables named `perfSetIndex`.

**What is already decided** (user, `DECISIONS.md` 2026-12-17): SQLite is a package of this project that a
program's project adds through `[dependencies]`. Its row is in `docs\todo\someday\language.md`, group `library`,
at P5, waiting until `[dependencies]` can bring C code along.

## 4. What a database is for, in a BASIC program

Three different needs hide behind "database support":

1. **Keep the program's own data**: scores, saved games, a tool's settings, a small business's customers. This
   is what RANDOM files did. SQLite does it with one file, and adds searching, sorting and safe writes.
2. **Talk to a server** that other programs also use: a web site's PostgreSQL, a company's SQL Server.
3. **Read an old file**: a `.dbf` from a dBASE or FoxPro program being replaced, or a shapefile's table.

Need 1 is by far the commonest for the programs this project sees: games, tools and ports of DOS programs. Need
2 belongs to a different kind of program. Need 3 is rare, and happens once per old system.

## 5. What other languages do

"Ships" means it comes with the language's normal installation, as in `studies\68` §2.

| Language | Ships | One interface for all databases | Server drivers |
|---|---|---|---|
| Python | `sqlite3`, since 2.5; `dbm` for key and value files | DB-API 2.0 (PEP 249): a written convention, not code | Packages |
| Go | No database | `database/sql`, with no driver in it | Packages, several in pure Go: `pgx` and `lib/pq` for PostgreSQL, `go-sql-driver/mysql` |
| Rust | None | None in `std` | Packages |
| C#, F#, Visual Basic .NET | The ADO.NET interfaces | ADO.NET | Packages. Microsoft's own SQLite provider, `Microsoft.Data.Sqlite`, is a package too |
| JavaScript | Node.js: `node:sqlite`, marked "release candidate". Bun: `bun:sqlite`, and `Bun.SQL` for PostgreSQL, MySQL, MariaDB and SQLite | Bun's `Bun.SQL` | Packages in Node.js; built in to Bun |
| Elixir, Erlang | Erlang's own stores, among them Mnesia, "a distributed key-value DBMS" | – | Packages |
| Clojure, Java | JDBC, with no driver | JDBC | Packages |
| PHP | PDO, and SQLite | PDO, with drivers for MySQL, PostgreSQL, SQLite, ODBC and others | With PHP, as extensions |
| FreeBASIC | Header files for SQLite, MySQL, MariaDB, PostgreSQL and GDBM, with examples; the libraries themselves are not included | None in FreeBASIC. A community library, the FreeBASIC Extended Library, has one: `Connection` and `Statement`, with `prepare`, `bind`, `execute`, `columnValue` and `finalize` | In that library: SQLite always, MySQL and PostgreSQL when its build asks for them |
| True BASIC | Gold edition only: `TBSQLLIB`, for MySQL and ODBC | – | – |
| Xojo | `SQLiteDatabase`, built in | Its `Database` class | `MySQLCommunityServer`, `PostgreSQLDatabase`, `ODBCDatabase` |
| PureBasic | SQLite; PostgreSQL, with its client library shipped; MySQL and MariaDB; ODBC | One set of functions for all: `OpenDatabase`, then SQL | Shipped |
| Gambas | `gb.db` | `gb.db` | Its parts `gb.db.mysql`, `gb.db.postgresql`, `gb.db.sqlite3`, `gb.db.odbc` |
| BlitzMax NG | Its organization's `database.mod`: `core`, `sqlite`, `postgresql`, `mariadb`, `odbc`, `duckdb` and an ORM | `core` | In `database.mod`. Whether a release includes it was not checked |

Sources, read on 2026-12-20: each language's own documentation (Python's `sqlite3` and "What's New in Python
2.5", Go's wiki page "SQL Database Drivers", Microsoft Learn on `Microsoft.Data.Sqlite`, the Node.js and Bun
API pages, Erlang's Mnesia page, PHP's "PDO Drivers", the Xojo, PureBasic and Gambas database pages, the
`bmx-ng/database.mod` repository), our clone `..\FreeBASIC\inc`, the FreeBASIC Extended Library's
`database.bi` and the `Makefile` of its `database` module
(<https://github.com/FreeBASIC-Extended-Library/fb-ext-lib>), and `studies\68` for True BASIC and JDBC. That
Rust, Elixir and Clojure use packages, that PHP ships SQLite itself, and that Visual Basic for Applications
reaches Access through Office's DAO and ADO, are from general knowledge and were not checked.

**What the table shows:**

1. **SQLite is the one database a language ships.** Python, Node.js, Bun, PHP, Xojo, PureBasic and Gambas ship
   it. None ships another embedded database.
2. **One interface, a driver per database.** Go, Python, .NET, Java, PHP, Xojo, PureBasic, Gambas and BlitzMax
   all have it. A program changes its `Open` line, not its queries' calls.
3. **Server drivers are packages** in every general language here but PHP and Bun. The BASICs that ship them
   (PureBasic, Xojo) are commercial products that sell a full box.
4. **Go's drivers are written in Go**, not bound to C. A driver that speaks the server's protocol needs no
   client library installed. PostgreSQL documents its protocol
   (<https://www.postgresql.org/docs/current/protocol.html>).
5. **None ships a reader for dBASE, FoxPro, Paradox or Btrieve files.** Those are packages by other people, or
   reached through an ODBC driver.
6. **FreeBASIC is where QB64 is today**: bindings and examples, and the user finds the library. Its community
   wrote the shared interface itself, in the FreeBASIC Extended Library.

## 6. Which databases to support

| Rank | Database | As what | Why |
|---|---|---|---|
| 1 | **SQLite** | A package, with SQLite's C code compiled into the program | Need 1 of §4. Public domain. One C file of about 238,000 lines (<https://sqlite.org/amalgamation.html>), so no DLL to find or ship, and the same on Windows, Linux, macOS and wasm. Already decided |
| 2 | **PostgreSQL** | A package, when a program asks | The most used database (§2.4). Its license is "similar to the BSD or MIT licenses" (<https://www.postgresql.org/about/licence/>) |
| 3 | **MySQL and MariaDB** | A package, when a program asks | Second most used, and the first among learners. MariaDB's C client is LGPL 2.1, so it is loaded as a DLL or replaced by a driver that speaks the protocol |
| 4 | **ODBC** | A small package for Windows, over the `odbc32.dll` that Windows has | One binding reaches SQL Server, Access, and any old format that still has a driver. Nothing to download |
| 5 | **`.dbf` files** | A small package written in BASIC | Need 3 of §4. The format is a header and fixed-length records, which `GET` and `PUT` already read. Tables only: no memo files, no index files |
| – | Paradox, Btrieve, FoxPro's index and memo files, Access files read directly | Not built | No program asks. Each is a closed format with few readers left. ODBC reaches Access, and dBASE-style tables are rank 5 |
| – | PDS's ISAM statements and its files | Not built | No program in the community suite uses them (§3), and it stays as `quickbasic-and-pds.md` has it. If a port ever needs the statements, they could be kept in a SQLite file; PDS's own file format would not be read |
| – | Redis, MongoDB, DuckDB, SQL Server's and Oracle's own protocols | Not built until a program asks | Servers of need 2. ODBC covers SQL Server on Windows |

Only rank 1 has work to plan now. Ranks 2 to 5 are an order to take requests in, not a schedule.

## 7. Should they be dependencies?

**Yes, all of them**, for the reasons the user's ruling of 2026-12-17 already gives:

- **Other people's code.** SQLite is 238,000 lines we do not write. A security fix in it must not wait for a
  compiler release.
- **Most programs do not need one.** A game that draws and plays sound should not carry a database.
- **Others do the same** (§5, point 3).

`[dependencies]` is built (release 0.10.0): a project pins a package's git commit, `qb64rust fetch` gets it, and
`IMPORT` finds a module at the top of its folder (`studies\50` §6.3). A raised pin brings a security fix. What a
database package still asks for:

1. **A dependency can bring C code**, compiled once and kept, as libqb's objects are. Today a module's
   `DECLARE LIBRARY` finds a header beside it, but nothing compiles a `.c` file. The change `project-dependencies`
   left this to a later change (its design, "Non-Goals").
2. **It builds on every target**, wasm included. `DECLARE DYNAMIC LIBRARY` cannot be the way, since wasm has no
   DLLs.
3. **A driver for a server needs a secure connection.** PostgreSQL's protocol lists SCRAM-SHA-256 for
   passwords, and a server on the internet wants TLS. libqb uses TLS only inside curl, for
   `_OPENCLIENT("HTTP:…")` (`libqb\internal\c\parts\network\http\build.mk`), so `_OPENCLIENT("TCP/IP:…")` gives a
   plain socket. A
   driver in BASIC therefore needs TLS in libqb first, or the package binds the server's C client. This is why
   ranks 2 and 3 are larger than they look, and why they wait.

So SQLite is the right test case for the design of a dependency's C part: it has C code, no network and no license
question.

## 8. What the package needs from the language

A sketch, to show the shape and where the language is short. The names are not a design.

```basic
IMPORT Sqlite

DIM db AS LONG = Sqlite.Open("scores.db")
Sqlite.Run db, "CREATE TABLE IF NOT EXISTS score (name TEXT, points INTEGER)"

DIM ins AS LONG = Sqlite.Prepare(db, "INSERT INTO score VALUES (?, ?)")
Sqlite.BindText ins, 1, "Ann"
Sqlite.BindLong ins, 2, 1200
Sqlite.Execute ins

DIM q AS LONG = Sqlite.Prepare(db, "SELECT name, points FROM score WHERE points > ?")
Sqlite.BindLong q, 1, 1000
DO WHILE Sqlite.NextRow(q)
    PRINT Sqlite.Text$(q, 1), Sqlite.Long(q, 2)
LOOP
Sqlite.Close db
```

This works with what `next` has. Three things would make it better:

| Gap | What it costs the module | Where it is |
|---|---|---|
| Values passed apart from the SQL, in one call: `db.Run sql, "Ann", 1200` | A `Bind` line per value, as above. The safe form must be the short form, or people will paste values into the SQL text | Needs a variable number of arguments of mixed types; no row yet |
| A row read into a `TYPE` by field name | `Sqlite.Text$(q, 1)` per column | The row "A record's fields by name" of `docs\todo\someday\language.md`, step 4 of the order decided on 2026-12-27 (`studies\48` §5). JSON needs it too |
| A handle that closes when it goes out of scope | A forgotten `Close` leaves the file locked | `studies\53` §2, "a value with a lifetime". `FINALLY`, planned in the OpenSpec change `try-finally`, gives the `Close` a place that also runs after an error |

Three more points are settled by what exists:

- **Errors.** The module raises an error with SQLite's own message, `ERROR 100, "no such table: score"`, and the
  caller takes it with `TRY … CATCH` (the extension `TRYCATCH`, release 0.11.0). No call returns a code to test.
- **Text.** SQLite stores UTF-8. A program's strings are code page 437 unless it turns UTF-8 on
  (`DECISIONS.md` 2026-12-06). The module converts with the functions `Text.Cp437ToUtf8$` and
  `Text.Utf8ToCp437$` already use, so a name with `é` comes back as it went in.
- **No value.** A column can hold SQL's `NULL`. The module needs a test for it (`Sqlite.IsNull(q, 1)`), since
  BASIC's numbers have no empty state.

## 9. Questions for the user

1. **The order of §6**: SQLite now; PostgreSQL, MySQL and MariaDB, ODBC and `.dbf` files only when a program
   asks; the rest not built. Accept it? *Recommended: yes.*
2. **PDS's ISAM stays left out?** *Recommended: yes.* It then moves from "left off on purpose" to a row of
   `NOT-DOING.md`.
3. **One interface for all databases from the start, or SQLite's own module first?** PureBasic, Xojo and Go
   have the one interface. *Recommended: SQLite's own module first, with function names that would fit a second
   database (`Open`, `Prepare`, `NextRow`, `Close`). The shared interface is designed when the second driver is
   asked for, from two real cases, not one.*
4. **Should "a dependency can bring C code" be planned as a change of its own**, with SQLite as its test case?
   `[dependencies]` was built without it. *Recommended: yes.* SQLite waits for it, and so do QB64_GJ_LIB's UX
   (`studies\50` §6.3) and raylib.

## 10. The panel's view

- **Pragmatic engineer:** one database, SQLite, covers nearly every program we see. Do not build an interface
  for five databases before the first exists. Ranks 2 to 5 are a list, not work.
- **QB64 engineer:** people here know RANDOM files and are afraid of SQL setup. The package wins if the first
  program is ten lines and needs no DLL. The `.dbf` package is the one old format people will really ask for,
  and it is small.
- **Compiler/languages engineer:** the module shows the same gaps as JSON and the C bindings: mixed arguments,
  records filled by name, handles with a lifetime. Build the plain form of §8 now and let
  those features improve it later. No new statements: PDS's ISAM put the database into the language's
  keywords, and that is what made it die with its product.
- **Rust engineer:** compile the amalgamation with the program's own toolchain and cache the object, as libqb's
  parts are cached. A program that does not import the module gets none of it (`AGENTS.md` rule 22).
- **Test engineer:** SQLite gives the same answers on every platform, so recorded outputs work as they do now.
  A server's driver needs a server in the suites VM; that cost stays for as long as the driver exists, and is
  a reason for ranks 2 and 3 to wait.
- **A security engineer**, added because databases are where injected text does its damage: the call that takes
  values apart from the SQL must be the easy one. And SQLite's version must be pinned in the lock file and easy
  to raise.
- **A newcomer from Python**, added because they are who expects a database: `import sqlite3` works with
  nothing installed. That is the bar. A server driver I would expect to install.

**Recommendation:** answer yes to the four questions of §9. Then the next step is not database work: it is the
design of a dependency's C part, with SQLite as the package that proves it.

## 11. Not checked

- The first years of MySQL, PostgreSQL, SQLite, Clipper and ADO.NET.
- The license of Oracle's MySQL client library; only MariaDB's was read.
- How much SQLite adds to a program's size, and how long the amalgamation takes to compile here.
- Whether SQLite built by Emscripten keeps its file safely in the page's IndexedDB storage.
- Whether a BlitzMax NG release includes `database.mod`.
- The 2 files of `qb64-sqlite` on the pass list compile; whether they run against a `sqlite3.dll` was not tried.
