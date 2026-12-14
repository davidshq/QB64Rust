# Not doing

Ideas the user decided not to do. Each row says what the idea was, why it came up, and when it was turned
down.

| Idea | Why it came up | Decided |
|---|---|---|
| Support Windows 7, 8 and 8.1, and Windows 10 before 1803. The floor stays Windows 10 1803 | Rust, VS Code and `qb64rust toolchain install` (Windows' own `curl.exe` and `tar.exe`) each need at least that; `m6-toolchain`, 2026-10-26 | User, 2026-12-11: not interested |
| Zig's C++ compiler (`zig c++`, 0.17.1) as the downloaded Windows toolchain in place of llvm-mingw. Tried on 2026-12-11: it builds all of libqb and 12 verification programs passed. Against it: Zig has no `make` and no `objcopy` for Windows executables; it stamps the time into every executable, so builds are not reproducible; without `-O` it turns UBSan on, so signed overflow ends a program; its debug information is a `.pdb`, not the DWARF `lldb-dap` reads; and it was slower (libqb 58 s against 48 s, a window program 167 s against 118 s). Its gains: a 96 MiB download against about 190 MB, and stripped executables about 10% smaller | The Go, Rust and Zig comparison, 2026-11-12 (`..\language-history\notes\go-rust-zig-against-qb64rust.md`, 4.4) | User, 2026-12-11, after the trial |
| One number type in `next`, as Dartmouth BASIC had ("A number is a number is a number"), in place of `INTEGER`, `LONG`, `SINGLE`, `DOUBLE` and the rest. The numeric types stay | The evaluation of the studies against Kemeny and Kurtz's rules, 2026-12-14: in `next` every variable is declared, so a beginner picks a type at the first `DIM` | User, 2026-12-14: "We aren't going to do that" |
