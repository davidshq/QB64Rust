# Spec Delta

## ADDED Requirements

### Requirement: The macOS download
Each release SHALL offer `qb64rust-macos-arm64-<version>.tar.gz`. It SHALL hold what the Linux archive holds
(spec "Download contents"), with a Mach-O arm64 `qb64rust` that has its execute permission. It SHALL hold no
C++ toolchain, no object files and no extension. The unpacked folder SHALL work with no step beyond the Xcode
Command Line Tools (spec `compiler/toolchain`, "Toolchain lookup on macOS").

#### Scenario: Listing the macOS download
- **WHEN** the files of `qb64rust-macos-arm64-0.5.0.tar.gz` are listed
- **THEN** each is under `qb64rust-0.5.0/`, they include `qb64rust` (mode with execute bits),
  `libqb/internal/c/qbx.cpp`, `libqb/COPYING.txt`, `LICENSE.txt`, `THIRD-PARTY-NOTICES.txt` and `MANUAL.md`,
  and none ends in `.o`, `.a` or `.exe`

#### Scenario: First use on macOS
- **WHEN** the tar is fetched with `curl` and unpacked with `tar -xzf` in the user's home on a Mac with the
  Xcode Command Line Tools, and `./qb64rust -x hello.bas` is run
- **THEN** `hello` is built, libqb's objects are built in the unpacked `libqb` folder, and `./hello` runs

### Requirement: The macOS download is not notarized
The macOS `qb64rust` SHALL carry the ad hoc signature the linker gives it and no Apple Developer ID signature.
`MANUAL.md` SHALL say that an archive downloaded with a browser is quarantined by macOS, and SHALL give the
command that lifts the quarantine from the unpacked folder.

#### Scenario: The manual names the step
- **WHEN** `MANUAL.md` of the macOS download is read
- **THEN** its install section for macOS gives the `xattr -dr com.apple.quarantine <folder>` command and says
  why it is needed

#### Scenario: The signature
- **WHEN** `codesign -dv qb64rust` runs on the released binary
- **THEN** it reports an ad hoc signature
