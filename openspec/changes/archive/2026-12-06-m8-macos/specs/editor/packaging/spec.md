# Spec Delta

## ADDED Requirements

### Requirement: The macOS package
A released `.vsix` SHALL target `darwin-arm64`. It SHALL hold what the other platforms' packages hold (spec
"Platform package contents"), with `bin/qb64rust` a Mach-O arm64 executable built in release mode. It SHALL
hold no `.exe` file and no C++ toolchain.

#### Scenario: The macOS package
- **WHEN** the extension from `qb64rust-darwin-arm64-<version>.vsix` is installed on a Mac with Apple silicon
- **THEN** its `bundle/bin/qb64rust` is a Mach-O arm64 executable that the language server starts

### Requirement: Toolchain offer on macOS
On macOS, when a build or a debug session finds no toolchain, the extension SHALL show a message that names
`xcode-select --install`, with a button that copies the command. It SHALL offer no download and SHALL NOT run
the command itself.

#### Scenario: A Mac without the Command Line Tools
- **WHEN** the user runs "Build and Run" on a Mac without the Xcode Command Line Tools
- **THEN** a message names `xcode-select --install`, and choosing its button puts the command on the clipboard

## MODIFIED Requirements

### Requirement: Release from a tag
Pushing a tag `v<version>`, where `<version>` equals the version in the extension's `package.json` and the
workspace version in `Cargo.toml`, SHALL build the binary on Windows, on Linux and on macOS. From each binary it
SHALL package that platform's `.vsix` and compiler download (spec `compiler/download`), check each against its
contents requirement, and attach all six to a GitHub release of that tag. A tag whose version differs from
either SHALL fail the release without publishing anything, as SHALL a failed check or build of any package.

The release's notes SHALL be the version's section of the compiler's `CHANGELOG.md`, at the repository's root,
followed by the version's section of the extension's `vscode\CHANGELOG.md`. A version without a section in either
file SHALL fail the release without publishing anything.

#### Scenario: Matching tag
- **WHEN** the tag `v0.2.0` is pushed, and `package.json` and `Cargo.toml` both say `0.2.0`
- **THEN** a release `v0.2.0` exists with `qb64rust-win32-x64-0.2.0.vsix` and
  `qb64rust-win-x64-0.2.0.zip` attached, and the `qb64rust.exe` in each is the same file

#### Scenario: Mismatched tag
- **WHEN** the tag `v0.2.1` is pushed and `package.json` says `0.2.0`
- **THEN** the workflow fails before packaging and no release is created

#### Scenario: A changelog lacks the version
- **WHEN** the tag `v0.4.0` is pushed, `vscode\CHANGELOG.md` has a section `## 0.4.0` and the root
  `CHANGELOG.md` has none
- **THEN** the workflow fails before building, naming the file, and no release is created

#### Scenario: The compiler's version differs
- **WHEN** the tag `v0.3.0` is pushed, `package.json` says `0.3.0` and `Cargo.toml` says `0.2.0`
- **THEN** the workflow fails before building, naming both versions, and no release is created

#### Scenario: The download fails its check
- **WHEN** the `.vsix` passes its check and the zip does not
- **THEN** no release is created and neither file is published

#### Scenario: Four packages
- **WHEN** the tag `v0.4.0` is pushed with matching versions
- **THEN** the release holds `qb64rust-win32-x64-0.4.0.vsix`, `qb64rust-linux-x64-0.4.0.vsix`,
  `qb64rust-win-x64-0.4.0.zip` and `qb64rust-linux-x64-0.4.0.tar.gz`, and the Linux `.vsix` and tar hold the same
  `qb64rust` file

#### Scenario: Six packages
- **WHEN** a tag is pushed with matching versions once macOS is a platform
- **THEN** the release holds the four files of "Four packages" for its version, and also
  `qb64rust-darwin-arm64-<version>.vsix` and `qb64rust-macos-arm64-<version>.tar.gz`, which hold the same
  `qb64rust` file

#### Scenario: The Linux build fails
- **WHEN** the Windows packages pass their checks and the Linux build fails
- **THEN** no release is created and nothing is published

#### Scenario: The macOS build fails
- **WHEN** the Windows and Linux packages pass their checks and the macOS build fails
- **THEN** no release is created and nothing is published
