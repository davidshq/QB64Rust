# 68. What other languages' standard libraries include

Written 2026-12-17, at the user's request: "lets review all the languages we've been looking at and what their
standard libraries include and work on creating a matrix of what languages have what features and which are best".

It covers every language named in `docs\rules\panel.md` rule 4. `studies\52` §2 compared only Python, Go and Rust.
The user accepted the order of §6 and added regular expressions to the list on 2026-12-17 (`DECISIONS.md`). The
judgments in §4 are Claude's. It stays active until the modules of §6 are built.

## 1. Short answer

- **Most standard libraries have the same core**: collections, sorting, string helpers, whole-file reading,
  file paths, and running a command and reading its output. QB64Rust cannot read a command's output, and has only
  parts of sorting, string helpers and paths (§3).
- **JSON and SHA-256 come next.** 17 of the 27 libraries compared ship each. QB64Rust has neither.
- **Best overall: Python for breadth, Go for design.** Among the BASICs, Visual Basic .NET has the fullest
  library, and Xojo comes next (§4).
- **Copy Go's size and shapes, not Python's size.** Python, Ruby and Go have all had to remove or replace parts of
  their libraries (§5).

## 2. How to read the tables

| Cell | Meaning |
|---|---|
| A name | It ships with the language, under this name |
| `part:` | Something ships, but it covers only part of the need |
| `pkg:` | The language's own team publishes it as a package to add |
| – | The library's own index does not list it |
| ? | Not settled from the pages read |

"Ships with the language" includes what its normal installation brings: Node.js for JavaScript, Foundation for
Swift, the Java library for Clojure, Erlang's applications for Elixir, and Ruby's bundled gems. Packages by other
people are not counted, however common.

Three languages are not columns of their own:
- **F# and Visual Basic .NET** use the .NET library, so the .NET column is theirs. `FSharp.Core` adds immutable
  lists, sets and maps, and `sprintf`. Visual Basic adds its own functions, such as `Split`.
- **TypeScript** uses JavaScript's.

**Carbon** is left out. It has almost no library yet: its `core` folder holds a prelude and an `io` file. Its README
calls the language "not ready for use".

**True BASIC**'s column is its largest edition, Gold 6, from its manual. Its website is closed. Sockets and
databases come only with that edition.

## 3. The matrix

### 3.1 QB64Rust and the BASICs

| Feature | QB64Rust | FreeBASIC | VBA | Xojo | True BASIC |
|---|---|---|---|---|---|
| Lists and maps | `LIST OF`, `MAP OF` | – | `Collection`, `Dictionary` | Arrays, `Dictionary` | – |
| Sets | – | – | – | – | – |
| Queues, priority queues | – | – | – | – | – |
| Sorting | part: `list.Sort`, not arrays | – | – | `Sort`, `SortWith` | `SORTN`, `SORTS`, `CPSORTN` |
| Split, join, replace | part: `INSTR`, `MID$`, `_TRIM$` | part: `INSTR`, `MID`, `TRIM` | `Split`, `Join`, `Replace` | `Split`, `ReplaceAll` | `EXPLODE`, `REPSTR$` |
| Values formatted into a string | `$"{n} items"` | `FORMAT` | `Format` | `Format` | `USING$` |
| Regular expressions | – | – | – | `RegEx` | – |
| Dates: parts, arithmetic, parsing | part: `DATE$`, `TIME$`, `TIMER` | `DATEADD`, `DATEVALUE` | `DateAdd`, `DateValue` | `DateTime` | part: `DATE$`, `NICEDATE$` |
| Time zones | – | – | – | `TimeZone` | – |
| File paths: name, folder, extension | part: `_FULLPATH$` | – | – | `FolderItem` | – |
| A whole file at once | `_READFILE$`, `_WRITEFILE` | part: `GET` on a binary file | part: `Input` | `ReadAll` | part: `READ #n, BYTES` |
| Run a command, capture its output | part: `SHELL`, exit code only | `OPEN PIPE` | part: `Shell`, task ID only | `Shell` | part: `CHAIN "!…"`, no output |
| Arguments by name | part: `COMMAND$` | part: `COMMAND` | part: `Command` | part: `args()` | part: `PROGRAM` parameters |
| JSON | – | – | – | `JSONItem` | – |
| CSV | part: `INPUT #`, `WRITE #` | part: `INPUT #`, `WRITE #` | part: `Input #`, `Write #` | – | part: `INPUT #n` |
| XML | – | – | – | XML classes | – |
| Settings files | – | – | part: `GetSetting` | – | – |
| SHA-256 | – (`_MD5$`, `_CRC32`) | – | – | `Crypto` | – |
| UUID | – | – | – | ? | – |
| gzip or zlib | `_DEFLATE$`, `_INFLATE$` | – | – | ? | – |
| ZIP archives | – | – | – | `FolderItem.Zip` | – |
| Big integers | – | – | – | – | – |
| Exact decimals | – | – | part: `Currency` | part: `Currency` | – |
| HTTP client | `_OPENCLIENT("HTTP:…")` | – | – | `URLConnection` | – |
| HTTP server | part: `_OPENHOST`, TCP only | – | – | part: `ServerSocket`, TCP only | part: `TS_LISTEN`, TCP only |
| SQLite | – | – | – | `SQLiteDatabase` | part: `TBSQLLIB`, for MySQL and ODBC |
| Logging | `_LOGINFO` | – | – | `System.Log` | – |
| Unit tests | `qb64rust test` | – | – | ? | – |
| Threads or tasks | – | `THREADCREATE` | – | `Thread` | – |
| Windows or drawing | Graphics, dialogs | Graphics | Forms, `MsgBox` | Full form designer | Graphics, `TRUECTRL` |

### 3.2 The first tier

| Feature | Python | Go | Rust | JavaScript (Node.js) | .NET (C#, F#, VB) | Elixir (with Erlang) | Clojure (with Java) |
|---|---|---|---|---|---|---|---|
| Lists and maps | `list`, `dict` | Slices, `map` | `Vec`, `HashMap` | `Array`, `Map` | `List`, `Dictionary` | `List`, `Map` | Vectors, maps |
| Sets | `set` | – | `HashSet` | `Set` | `HashSet` | `MapSet` | `clojure.set` |
| Queues, priority queues | `deque`, `heapq` | `container/list`, `heap` | `VecDeque`, `BinaryHeap` | – | `Queue`, `PriorityQueue` | part: `queue` | `java.util` |
| Sorting | `sorted` | `slices`, `sort` | `sort` | `sort` | `Array.Sort`, LINQ | `Enum.sort` | `sort` |
| Split, join, replace | `str` | `strings` | `str` | `String` | `String` | `String` | `clojure.string` |
| Values formatted into a string | f-strings, `format` | `fmt` | `format!` | Template strings | `$"…"`, `sprintf` | `#{…}` | `format` |
| Regular expressions | `re` | `regexp` | – | `RegExp` | `Regex` | `Regex` | `re-find` |
| Dates: parts, arithmetic, parsing | `datetime` | `time` | – (`SystemTime` only) | `Date`, `Temporal` | `DateTime` | `Date`, `DateTime` | `java.time` |
| Time zones | `zoneinfo` | `time/tzdata` | – | `Temporal`, `Intl` | `TimeZoneInfo` | part: UTC, others need a package | `java.time` |
| File paths: name, folder, extension | `pathlib` | `path/filepath` | `std::path` | `path` | `Path` | `Path` | `java.nio.file` |
| A whole file at once | `read_text` | `os.ReadFile` | `fs::read_to_string` | `readFile` | `File.ReadAllText` | `File.read` | `slurp` |
| Run a command, capture its output | `subprocess.run` | `os/exec` | `Command` | `child_process` | `Process` | `System.cmd` | `clojure.java.process` |
| Arguments by name | `argparse` | `flag` | part: `env::args` | `util.parseArgs` | pkg: System.CommandLine | `OptionParser` | pkg: tools.cli |
| JSON | `json` | `encoding/json` | – | `JSON` | `System.Text.Json` | `JSON` | pkg: data.json |
| CSV | `csv` | `encoding/csv` | – | – | part: `TextFieldParser`, reads only | – | pkg: data.csv |
| XML | `xml` | `encoding/xml` | – | – | `System.Xml` | `xmerl` | `clojure.xml` |
| Settings files | `configparser`, `tomllib` | – | – | part: `.env` files | pkg: Configuration.Ini | – | part: `Properties`, EDN |
| SHA-256 | `hashlib` | `crypto/sha256` | – | `crypto` | `SHA256` | `crypto` | `MessageDigest` |
| UUID | `uuid` | `uuid` | – | `crypto.randomUUID` | `Guid` | – | `java.util.UUID` |
| gzip or zlib | `gzip`, `zlib` | `compress/gzip` | – | `zlib` | `GZipStream` | `zlib` | `java.util.zip` |
| ZIP archives | `zipfile` | `archive/zip` | – | – | `ZipFile` | `zip` | `java.util.zip` |
| Big integers | `int` | `math/big` | – | `BigInt` | `BigInteger` | Integers have no limit | `BigInt` |
| Exact decimals | `decimal` | – | – | – | `decimal` | – | `BigDecimal` |
| HTTP client | `urllib.request` | `net/http` | – | `fetch`, `http` | `HttpClient` | `httpc` | `java.net.http` |
| HTTP server | `http.server` | `net/http` | – | `http` | part: `HttpListener`, not advised | `httpd` | `jdk.httpserver` |
| SQLite | `sqlite3` | part: `database/sql`, no driver | – | `node:sqlite`, release candidate | pkg: Microsoft.Data.Sqlite | – | part: JDBC, no driver |
| Logging | `logging` | `log/slog` | – | part: `console` | pkg: Extensions.Logging | `Logger` | `java.util.logging` |
| Unit tests | `unittest` | `testing` | `#[test]` | `node:test` | pkg: MSTest | `ExUnit` | `clojure.test` |
| Threads or tasks | `threading`, `asyncio` | Goroutines, `sync` | `std::thread` | `worker_threads` | `Task` | Processes, `Task` | `future`, agents |
| Windows or drawing | `tkinter`, `turtle` | – (`image` only) | – | – | part: Windows only | `wx` | `java.desktop` |

### 3.3 The second tier

| Feature | Swift | Dart | Julia | Ruby | Kotlin | Zig | Mojo | Nim |
|---|---|---|---|---|---|---|---|---|
| Lists and maps | `Array`, `Dictionary` | `List`, `Map` | `Vector`, `Dict` | `Array`, `Hash` | `List`, `Map` | `array_list`, `hash_map` | `List`, `Dict` | `seq`, `tables` |
| Sets | `Set` | `Set` | `Set` | `Set` | `Set` | part: `BufSet`, `bit_set` | `Set` | `sets` |
| Queues, priority queues | – | part: `Queue` | – | part: `Queue` | part: `ArrayDeque` | `deque`, `priority_queue` | `deque`, `binary_heap` | `deques`, `heapqueue` |
| Sorting | `sort` | `sort` | `sort` | `sort` | `sorted` | `sort` | `sort` | `algorithm` |
| Split, join, replace | `String` | `String` | `split`, `join` | `String` | `kotlin.text` | `mem` | `String` | `strutils` |
| Values formatted into a string | `\(…)` | `$name` | `Printf` | `format` | `$name` | `fmt` | `format` | `strformat` |
| Regular expressions | `Regex` | `RegExp` | `r"…"` | `Regexp` | `Regex` | – | – | `re` |
| Dates: parts, arithmetic, parsing | `Date`, `Calendar` | `DateTime` | `Dates` | `Date`, `Time` | pkg: kotlinx-datetime | part: `time.epoch` | – | `times` |
| Time zones | `TimeZone` | part: local and UTC | – | part: local and offsets | pkg: kotlinx-datetime | part: `tz` reads the files | – | part: local and UTC |
| File paths: name, folder, extension | `URL` | pkg: path | `Filesystem` | `Pathname` | part: on Java only | `fs.path` | `pathlib` | `paths` |
| A whole file at once | `String(contentsOf:)` | `readAsString` | `read` | `File.read` | part: on Java only | `readFileAlloc` | `pathlib` | `readFile` |
| Run a command, capture its output | `Process` | `Process.run` | ``read(`cmd`)`` | `Open3` | part: on Java only | `process.run` | `subprocess.run` | `execCmdEx` |
| Arguments by name | pkg: swift-argument-parser | pkg: args | part: `ARGS` | `OptionParser` | – | part: `process.Args` | part: `sys.argv` | `parseopt` |
| JSON | `JSONDecoder` | `dart:convert` | – | `json` | pkg: kotlinx.serialization | `json` | – | `json` |
| CSV | – | – | part: `DelimitedFiles` | `csv` | – | – | – | `parsecsv` |
| XML | `FoundationXML` | – | – | `rexml` | part: on Java only | – | – | `xmlparser` |
| Settings files | part: property lists | – | `TOML` | `yaml` | – | part: `zon`, its own format | – | `parsecfg` |
| SHA-256 | pkg: swift-crypto | pkg: crypto | `SHA` | `Digest` | part: on Java only | `crypto` | – | – |
| UUID | `UUID` | – | `UUIDs` | `SecureRandom.uuid` | `kotlin.uuid` | – | – | – |
| gzip or zlib | – | `GZipCodec` | – | `zlib` | part: on Java only | `compress.flate` | – | – |
| ZIP archives | – | – | – | – | part: on Java only | `zip` | – | – |
| Big integers | – | `BigInt` | `BigInt` | `Integer` | part: on Java only | `math.big` | – | – |
| Exact decimals | `Decimal` | – | – | `bigdecimal` | part: on Java only | – | – | – |
| HTTP client | `URLSession` | `HttpClient` | part: `Downloads` | `Net::HTTP` | part: on Java only | `http.Client` | – | `httpclient` |
| HTTP server | – | `HttpServer` | – | – | part: on Java only | `http.Server` | – | `asynchttpserver` |
| SQLite | – | – | – | – | – | – | – | – |
| Logging | – | part: `dart:developer` | `Logging` | `logger` | part: on Java only | `log` | `logger` | `logging` |
| Unit tests | XCTest, Swift Testing | pkg: test | `Test` | `minitest` | `kotlin.test` | `testing` | `testing` | `unittest` |
| Threads or tasks | `Task` | Isolates | `Threads` | `Thread` | part: coroutine basics | `Thread` | part: `algorithm` | `typedthreads` |
| Windows or drawing | – | – | – | – | – | – | – | – |

### 3.4 The third list

| Feature | Gleam | Odin | MoonBit | Unison | Roc | V | Pony | Crystal |
|---|---|---|---|---|---|---|---|---|
| Lists and maps | `list`, `dict` | Dynamic arrays, `map` | `array`, `hashmap` | `List`, `Map` | `List`, `Dict` | Arrays, maps | `Array`, `Map` | `Array`, `Hash` |
| Sets | `set` | part: `bit_set` | `hashset` | `Set` | `Set` | `datatypes` | `collections` | `Set` |
| Queues, priority queues | – | `queue`, `priority_queue` | `queue`, `priority_queue` | ? | – | `datatypes` | part: `collections` | part: `Deque` |
| Sorting | `list.sort` | `slice.sort` | `sort` | `List.sort` | `Sort` | `sort` | `Sort` | `sort` |
| Split, join, replace | `string` | `strings` | `string` | `Text` | `Str` | `strings` | `String` | `String` |
| Values formatted into a string | – | `fmt` | `\{…}` | ? | `${…}` | `${…}` | `format` | `#{…}` |
| Regular expressions | pkg: gleam_regexp | `text/regex` | `re"…"` | part: `Pattern` | – | `regex` | `iregex` | `Regex` |
| Dates: parts, arithmetic, parsing | pkg: gleam_time | `time/datetime` | – | `OffsetDateTime` | – | `time` | `PosixDate` | `Time` |
| Time zones | pkg: gleam_time, offsets | `time/timezone` | – | part: offsets | – | part: `tzdata` | – | `Time::Location` |
| File paths: name, folder, extension | – | `path/filepath` | `path` | `FilePath` | – | `os` | `files` | `Path` |
| A whole file at once | – | `read_entire_file` | `async/fs` | `readFileUtf8` | – | `os.read_file` | `files` | `File.read` |
| Run a command, capture its output | – | `process_exec` | `async/process` | `IO.Process` | – | `os` | `process` | `Process.capture` |
| Arguments by name | – | `flags` | `argparse` | part: `getArgs` | – | `flag`, `cli` | `cli` | `OptionParser` |
| JSON | pkg: gleam_json | `encoding/json` | `json` | pkg: @unison/json | `Json` | `json2` | `json` | `JSON` |
| CSV | – | `encoding/csv` | `encoding/csv` | – | – | `encoding.csv` | – | `CSV` |
| XML | – | `encoding/xml` | – | – | – | `encoding.xml` | – | `XML` |
| Settings files | – | `encoding/ini` | – | – | – | `ini`, `toml` | `ini` | `INI`, `YAML` |
| SHA-256 | pkg: gleam_crypto | `crypto/sha2` | `crypto/sha256` | `Sha2_256` | `Crypto.SHA256` | `crypto.sha256` | `crypto` | `Digest::SHA256` |
| UUID | – | `encoding/uuid` | – | `Uuid` | – | `uuid` | – | `UUID` |
| gzip or zlib | – | `compress/gzip` | `compress` | `Bytes.gzip` | – | `compress.gzip` | – | `Compress::Gzip` |
| ZIP archives | – | `archive/zip` | `archive/zip` | – | – | `compress.szip` | – | `Compress::Zip` |
| Big integers | – | `math/big` | `bigint` | `Natural`, `Integer` | – | `math.big` | – | `BigInt` |
| Exact decimals | – | – | – | `Decimal` | `Dec` | `math.decimal` | – | `BigDecimal` |
| HTTP client | – | – | `async/http` | pkg: @unison/http | – | `net.http` | `http_client` | `HTTP::Client` |
| HTTP server | – | `http/server` | ? | pkg: @unison/http | – | `net.http`, `veb` | – | `HTTP::Server` |
| SQLite | – | – | – | – | – | `db.sqlite` | – | pkg: a shard |
| Logging | – | `log` | – | ? | – | `log` | – | `Log` |
| Unit tests | pkg: gleeunit | `testing` | `test` | `test` | `expect` | `testing` | `pony_test` | `Spec` |
| Threads or tasks | pkg: gleam_erlang | `thread` | `async` | `IO.concurrent` | – | `sync`, `coroutines` | Actors | Fibers |
| Windows or drawing | – | `vendor`: raylib, SDL | – | – | – | `gg`, `ui` | – | – |

Two of these are small on purpose. **Roc** has no files, network or processes in its library: each program names a
"platform" that gives it those, such as `basic-cli`. **Gleam** leaves nearly everything to packages its team
publishes one by one.

### 3.5 How common each feature is

Counted from the tables above: 27 columns, with the .NET languages as one and Elixir with Erlang as one.
QB64Rust is not counted. "Ships" is a cell with a name, so `part:` and `pkg:` are apart.

| Feature | Ships | Part | Package | QB64Rust |
|---|---|---|---|---|
| Split, join, replace | 26 | 1 | 0 | Part |
| Lists and maps | 25 | 0 | 0 | Yes |
| Sorting | 25 | 0 | 0 | Part |
| Values formatted into a string | 25 | 0 | 0 | Yes |
| Run a command, capture its output | 22 | 3 | 0 | Part |
| A whole file at once | 21 | 4 | 0 | Yes |
| Threads or tasks | 21 | 2 | 1 | No |
| Sets | 20 | 2 | 0 | No |
| File paths | 20 | 1 | 1 | Part |
| Unit tests | 20 | 0 | 3 | Yes |
| Dates | 19 | 2 | 2 | Part |
| Regular expressions | 18 | 1 | 1 | No |
| JSON | 17 | 0 | 4 | No |
| SHA-256 | 17 | 1 | 3 | No |
| HTTP client | 16 | 2 | 1 | Yes |
| Big integers | 15 | 1 | 0 | No |
| gzip or zlib | 14 | 1 | 0 | Yes |
| UUID | 13 | 0 | 0 | No |
| Logging | 13 | 3 | 1 | Yes |
| XML | 12 | 1 | 0 | No |
| Arguments by name | 11 | 9 | 4 | Part |
| Queues, priority queues | 11 | 6 | 0 | No |
| HTTP server | 11 | 4 | 1 | Part |
| ZIP archives | 11 | 1 | 0 | No |
| Time zones | 9 | 7 | 2 | No |
| Exact decimals | 9 | 3 | 0 | No |
| Windows or drawing | 9 | 1 | 0 | Yes |
| CSV | 8 | 5 | 1 | Part |
| Settings files | 8 | 5 | 1 | No |
| SQLite | 4 | 3 | 2 | No |

The languages that ship the most of the 30: Python 30, V 29, Crystal 27, Odin 26, Go and Clojure 25, Ruby 24,
Elixir 23, JavaScript and .NET 22. The fewest: Gleam and True BASIC 4, FreeBASIC and VBA 5, Kotlin 8 (it has Java's
library when it runs on Java). QB64Rust ships 8 and has part of 8 more. The count says how much is there, not how good it is.

## 4. Which are best

These are Claude's judgments from the indexes and the pages read. Nothing was tested by writing programs.

### Overall

| Place | Language | Why |
|---|---|---|
| Broadest | Python | It is the only one here with SQLite, a window toolkit, turtle graphics, JSON, CSV, XML and an argument parser all shipped and stable |
| Best design | Go | One plain package per job, the same shapes everywhere, and few packages. HTTP client and server are both in `net/http` |
| Best from a small project | Crystal | JSON, YAML, INI, CSV, XML, HTTP both ways, ZIP, decimals, logging and tests. Only SQLite and drawing are missing |
| Best of the BASICs | Visual Basic .NET, then Xojo | Visual Basic has all of .NET, plus BASIC's familiar functions. Xojo has JSON, regular expressions, SHA-256, SQLite and HTTP, and is commercial |
| Most in the box | V | It has nearly every row of §3, and also dozens of specialized modules. It is at version 0.5.3 |
| Small on purpose | Rust, Gleam, Roc | Rust has no JSON, dates or regular expressions, and its random numbers are still experimental. Its users add packages for these |

### By area, for what `studies\52` §2 wants

| Area | Model to copy | Why |
|---|---|---|
| Run a command | Python `subprocess.run`, .NET 11 `Process.RunAndCaptureText` | One call that waits, then gives the output, the error output and the exit code in one record |
| JSON | Go, Crystal | Both fill a record straight from the text, and also offer a value of any shape |
| Dates | JavaScript's `Temporal` | Separate types for a date, a time and a moment, so a birthday has no time zone |
| String helpers | Go `strings` | Short plain names: `Split`, `Join`, `Replace`, `Contains`, `Fields` |
| Arguments by name | Go `flag` | Small: each option is one call with a name, a default and a help text. Python's `argparse` does more and is larger |
| File paths | Go `path/filepath` | Functions on ordinary strings. Python's `pathlib` needs objects, which BASIC has not |
| Sorting | Xojo `SortWith`, True BASIC `CPSORTN` | `SortWith` sorts one array and reorders others to match. `CPSORTN` leaves the array alone and fills a second one with the sorted order. Most languages take a comparison function instead, which BASIC cannot pass |
| SHA-256 | Python `hashlib` | Text in, hexadecimal out, in one line |
| Dates and text in a BASIC | Visual Basic | `Split`, `Join`, `Replace`, `DateAdd`, `DateDiff`: names BASIC users already know |

## 5. What the others learned

- **A shipped mistake stays.** Go promises never to break a program, so it fixed its random numbers by adding
  `math/rand/v2` beside the old package. JSON now has `encoding/json/v2` in the same way.
- **What is shipped has to be maintained.** Python lists its removed modules, among them `cgi`, `crypt` and
  `imghdr`. Ruby 3.0 removed its web server, WEBrick.
- **Ruby found a middle way.** Parts such as `csv` and `logger` come with Ruby but are versioned as packages of
  their own.
- **A command should be a list of words, not one string.** V has deprecated `os.execute` because a command string
  "can allow shell injection". Our process function should take the program and its arguments apart.
- **Weak servers get disowned.** Microsoft's page for `HttpListener` says not to use it. An HTTP server is easy to
  ship and hard to keep safe.
- **True BASIC is the closest to our plan.** Kemeny and Kurtz's own BASIC ships modules written in BASIC, named
  by subject: `StrLib`, `SortLib`, `MathLib`, `HexLib`, `ExecLib`. `StrLib` alone has about 55 routines, from
  `EXPLODE` to `ROMAN$`. The names are short, but hard to guess: `REPCHAR$`, `REPSTR$` and `REPMIX$` differ only
  in what they match. One `Replace` with options is easier to find.
- **JSON keeps moving into the standard library.** Elixir added it in 1.18. Java is trying it out: JEP 540 puts
  it in JDK 28 as an incubating part.

## 6. What this says for QB64Rust

Three groups follow from §3.5, for the items QB64Rust lacks or has in part. The user chose this order
(`DECISIONS.md` 2026-12-17). Groups 1 and 2 are ten numbered rows of `docs\todo\someday\language.md`, group
`library`.

1. **Shipped by 20 or more of the 27, so first:** run a command and capture its output; string helpers (split,
   join, replace); file paths; sorting for arrays; sets.
2. **Shipped by 17 to 19, so next:** JSON, SHA-256, dates, regular expressions. Arguments by name belong here too:
   11 ship them, and 4 more have a package from the language's team.
3. **Shipped by 15 or fewer, so when a program asks:** big integers, UUID, XML, queues, ZIP archives, time zones,
   exact decimals, CSV, settings files.

Threads are in 21 of the 27, but they are a question for the language and the runtime, not for a module.

**What it says about the list of `studies\52` §2:**
- **Regular expressions were missing from it** and are added (user). 18 of the 27 ship them.
- **INI files are right as "maybe".** Only 8 of the 27 ship a reader for settings files, and they read
  different formats: INI, TOML, YAML.

**Packages, not standard modules** (user, `DECISIONS.md` 2026-12-17): an HTTP server, whose risk is §5's, and
SQLite, which is other people's C code. Both come someday, through a project's `[dependencies]`.

### The panel's view

- **Pragmatic engineer:** group 1 is small and each item helps at once. Start with the process function.
- **QB64 engineer:** use Visual Basic's names where it has them. `Split` and `DateAdd` need no explaining.
- **Compiler/languages engineer:** JSON is best with records filled by the compiler. Ship reading and writing a
  value of any shape first, and leave a place for records.
- **Rust engineer:** regular expressions are our own engine in BASIC (user, `DECISIONS.md` 2026-12-17), so its
  speed is measured first. Programs that do not use it must not pay for it (`AGENTS.md` rule 22).
- **Test engineer:** JSON and SHA-256 have published test data, which replaces the missing oracle. Dates need the
  most care.
- **A newcomer from Python or JavaScript**, added because the library is mostly for them: JSON and string helpers
  are what I look for first.

**Recommendation:** groups 1 and 2, in that order, with Go's shapes and Visual Basic's names.

## 7. Questions for the user

None is open. The two questions are in `archive\68-standard-libraries-compared-completed.md`; their answers are in §6.

## 8. Sources

All read on 2026-12-17 (`docs\rules\sources.md` rule 17). Names of everyday functions that the indexes do not spell
out, such as `sorted` in Python or `slurp` in Clojure, are from general knowledge.

| Language | Version | Pages |
|---|---|---|
| Python | 3.15.3 | [Library index](https://docs.python.org/3/library/index.html), [removed modules](https://docs.python.org/3/library/removed.html) |
| Go | 1.27.5 | [Standard packages](https://pkg.go.dev/std), [`math/rand/v2`](https://go.dev/blog/randv2) |
| Rust | 1.100.1 | [`std`](https://doc.rust-lang.org/std/index.html), [`std::random`](https://doc.rust-lang.org/std/random/index.html) |
| JavaScript | Node.js 26.15.1 | [Node.js API](https://nodejs.org/api/index.html), [MDN's built-in objects](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects) |
| .NET | 11 | [Library overview](https://learn.microsoft.com/en-us/dotnet/standard/class-library-overview), [new in .NET 11](https://learn.microsoft.com/en-us/dotnet/core/whats-new/dotnet-11/libraries), [`HttpListener`](https://learn.microsoft.com/en-us/dotnet/api/system.net.httplistener), [FSharp.Core](https://fsharp.github.io/fsharp-core-docs/) |
| Elixir, Erlang | 1.20.5, OTP 29.2 | [Elixir](https://hexdocs.pm/elixir/api-reference.html), [Erlang's stdlib](https://www.erlang.org/doc/apps/stdlib/api-reference.html) |
| Clojure, Java | 1.12.4, 26 | [Clojure API](https://clojure.github.io/clojure/), [Java API](https://docs.oracle.com/en/java/javase/26/docs/api/index.html), [JEP 540](https://openjdk.org/jeps/8344154) |
| Swift | 6.4 | [swift-foundation](https://github.com/swiftlang/swift-foundation), [swift-corelibs-foundation](https://github.com/swiftlang/swift-corelibs-foundation) |
| Dart | – | [Core libraries](https://dart.dev/libraries), [`dart:io`](https://api.dart.dev/dart-io/) |
| Julia | 1.13.5 | [Documentation](https://docs.julialang.org/en/v1/) |
| Ruby | 4.1 (development) | [Standard library](https://docs.ruby-lang.org/en/master/standard_library_md.html), [news of 3.0](https://docs.ruby-lang.org/en/master/NEWS/NEWS-3_0_0_md.html) |
| Kotlin | – | [Standard library](https://kotlinlang.org/api/core/kotlin-stdlib/) |
| Zig | `master` | [`lib/std`](https://github.com/ziglang/zig/tree/master/lib/std) |
| Mojo | 1.3.0 | [Standard library](https://docs.modular.com/mojo/lib/) |
| Nim | 2.4.4 | [Standard library](https://nim-lang.org/docs/lib.html). Its index still lists SQLite and SHA-1, but their pages are now in the packages `db_connector` and `checksums` |
| FreeBASIC | – | [Keywords by function](https://www.freebasic.net/wiki/CatPgFunctIndex), [`OPEN PIPE`](https://www.freebasic.net/wiki/KeyPgOpenPipe) |
| VBA | – | [Functions](https://learn.microsoft.com/en-us/office/vba/language/reference/functions-visual-basic-for-applications), [`Shell`](https://learn.microsoft.com/en-us/office/vba/language/reference/user-interface-help/shell-function) |
| Xojo | 2026r4 | [API](https://documentation.xojo.com/api/index.html) |
| True BASIC | Gold 6, 2010 | [Gold Edition Reference Guide](http://web.archive.org/web/20241117235859/https://static1.squarespace.com/static/6106bc50a9b49620421dcebd/t/61115ce7781f731a47755c0c/1628527853475/Gold+Edition+v6+Manual.pdf), mainly chapters 22 to 26 and Appendix I. Also archived: the [version 5.1 manual](https://archive.org/details/truebasic_v51_manual) of 1997 |
| Gleam | stdlib 1.3.2 | [gleam_stdlib](https://hexdocs.pm/gleam_stdlib/) |
| Odin | – | [Core library](https://pkg.odin-lang.org/core/), [vendor](https://pkg.odin-lang.org/vendor/) |
| MoonBit | `main` | [core](https://github.com/moonbitlang/core), [language](https://docs.moonbitlang.com/en/latest/language/fundamentals.html) |
| Unison | – | [Unison Share](https://share.unison-lang.org/@unison/base), through its search |
| Roc | – | [Builtins](https://www.roc-lang.org/builtins/), [platforms](https://www.roc-lang.org/platforms) |
| V | 0.5.3 | [vlib](https://modules.vlang.io/), [`os`](https://modules.vlang.io/os.html) |
| Pony | – | [Standard library](https://stdlib.ponylang.io/) |
| Crystal | 1.22.3 | [API](https://crystal-lang.org/api/latest/) |
| Carbon | `trunk` | [core](https://github.com/carbon-language/carbon-lang/tree/trunk/core) |
| QB64Rust | this branch | `docs\reference\` |
