- Check QB64Rust on a Mac with Apple silicon, when someone with one can (OpenSpec change `m8-macos`, task 9.1).
  Neither that change nor a release waits for it (user, 2026-12-05). Who has the Mac is not decided yet. Claude
  then takes the answers in: each fault is fixed or gets a `SOMEDAY.md` row, and `DECISIONS.md` gets a row
  saying who checked macOS and when. Take the two macOS files of a release candidate:
  Claude names the run of `release-vsix.yml` whose artifacts hold them. For each step, report what is asked, and
  a screenshot or the exact message of anything that went wrong.
  1. Write down the Mac's model, its macOS version (Apple menu, "About This Mac") and whether the Xcode Command
     Line Tools were installed before you started (`xcode-select -p` in Terminal prints a folder if they were).
  2. In VS Code, install `qb64rust-darwin-arm64-<version>.vsix` with **Extensions: Install from VSIX…**. Report
     whether macOS showed any dialog (about an app from the internet, or a developer it cannot verify), and what
     it said.
  3. Run **QB64: New Project** in an empty folder, then **QB64: Build and Run**. Without the Command Line Tools:
     report the message, use its button, paste the command into Terminal, install, and build again. Report whether
     "Hello, world!" printed, and how long the first build took.
  4. Replace `main.bas` with a window program: `SCREEN 13`, `LINE (10, 10)-(100, 100), 4, BF`, `CIRCLE (160, 100),
     40, 14`, `SLEEP`. Build and run it. Report whether a window opened, its size on the screen, whether the
     drawing is sharp or blurred, and whether a key press closes it.
  5. Add `PLAY "T120 O3 L4 CDEFGAB"` before `SLEEP`. Report whether you hear the notes, and whether they play at
     an even speed.
  6. In a program that prints `INKEY$` in a loop (`DO: k$ = INKEY$: IF LEN(k$) THEN PRINT ASC(k$); LEN(k$)`, then
     `LOOP UNTIL k$ = CHR$(27)`), press a letter, Shift+letter, Option+letter, Command+letter and the arrow keys.
     Report what each prints, and whether Command+Q closes the program or the window.
  7. Set a breakpoint on a line of a program with a SUB, press F5, and step into the SUB with F11. Report whether
     it stops on your line, whether stepping goes line by line in the BASIC source, and whether "Locals" shows
     the SUB's variables with their values. Then divide an integer by zero (`x% = 1 \ 0`) with "BASIC runtime
     errors" on in the Breakpoints view, and report whether it stops there naming error 11.
  8. Download `qb64rust-macos-arm64-<version>.tar.gz` with Safari, and unpack it by double-clicking. In Terminal,
     in the unpacked folder, run `./qb64rust --version`. Report what macOS said. Then run the `xattr` line of
     `MANUAL.md` ("On macOS") on the folder, and `./qb64rust -x hello.bas` and `./hello` on a one-line program.
     Report whether both ran.
- Compile QB64pe.
- Compile QB64pe IDE.
- Add fast compile and REPL, do 5, Route A in interpreter-and-fast-runs.md