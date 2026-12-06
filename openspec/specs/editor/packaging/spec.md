# editor/packaging Specification

## Purpose

Describes the released extension package: what the Windows `.vsix` carries (the `qb64rust` binary, the copy of
libqb and their licences), how the extension finds and prepares what it carries, and how a release is made.

## Requirements

### Requirement: Platform package contents
The released `.vsix` files SHALL target `win32-x64` and `linux-x64`, one package each, and each SHALL hold the
`qb64rust` binary for its platform built in release mode (`bin\qb64rust.exe`, `bin/qb64rust`), the copy
of libqb (its `Makefile`, `internal\c` without built objects, `licenses` and `COPYING.txt`) with its `libqb.id`,
and a notice of the licences of the Rust crates linked into the binary. Neither SHALL hold the extension's TypeScript sources, its
tests or fixtures, or a C++ toolchain.

#### Scenario: Listing the package
- **WHEN** the files of the released `.vsix` are listed
- **THEN** they include the `qb64rust` executable, the copy's `internal\c\qbx.cpp` and `COPYING.txt`, `libqb.id`,
  and the crate licence notice, and include no `.ts` file, no `.o` file and no `c_compiler` folder

#### Scenario: The Linux package
- **WHEN** the extension from `qb64rust-linux-x64-<version>.vsix` is installed on Linux
- **THEN** its `bundle/bin/qb64rust` is an ELF executable that the language server starts, and the package holds
  no `.exe` file

### Requirement: Bundled binary lookup
The extension SHALL find the `qb64rust` binary in this order: the setting `qb64rust.path` when it is set, else the
binary carried in the extension, else `qb64rust` on `PATH`. The language server and a build SHALL use the binary
found this way.

#### Scenario: Nothing set
- **WHEN** the extension is installed from the `.vsix`, `qb64rust.path` is empty and no `qb64rust` is on `PATH`
- **THEN** the language server starts from the binary carried in the extension, and its status says so

#### Scenario: Setting wins over the bundled binary
- **WHEN** `qb64rust.path` names another existing `qb64rust` binary
- **THEN** that binary runs the language server and builds, not the bundled one

#### Scenario: Development install without a bundled binary
- **WHEN** the extension runs from its source folder, which carries no binary, and `qb64rust` is on `PATH`
- **THEN** the binary on `PATH` is used

### Requirement: libqb objects outside the extension folder
The extension SHALL NOT write into its own installation folder. Before the first build with `qb64rust`, it SHALL
copy the carried copy of libqb into its global storage, in a folder named by the extension's version and the
package's `bundle\libqb.id` (a hash of libqb's files written when the package is made, so that a package of the
same version with other files of libqb does not reuse an earlier copy), and SHALL
pass that folder to the compiler, so libqb's objects are built there. Copies left by other versions SHALL be
removed when the extension starts.

#### Scenario: First build after installing
- **WHEN** the user builds a program for the first time after installing version 0.2.0
- **THEN** a copy of libqb exists in the extension's global storage under a folder named for 0.2.0, the build's
  libqb objects are written there, and no file of the installation folder has changed

#### Scenario: Update removes the old copy
- **WHEN** version 0.2.1 starts and a copy for 0.2.0 exists in global storage
- **THEN** the 0.2.0 copy is removed

#### Scenario: Copy interrupted
- **WHEN** the copy into global storage was interrupted before it finished
- **THEN** the next build makes the copy again instead of using the partial one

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

### Requirement: Toolchain lookup in the extension
The extension SHALL take the C++ toolchain from the setting `qb64rust.toolchainPath` when it is set, else from what
`qb64rust toolchain path` reports when given the folder of the QB64pe found by `qb64rust.compilerPath` or `PATH`
(spec `compiler/toolchain`, "Toolchain lookup"). It SHALL pass the folder found to every build and debug session.

#### Scenario: QB64pe user
- **WHEN** no toolchain is installed and QB64pe is found
- **THEN** builds use QB64pe's toolchain and nothing is offered

#### Scenario: Setting wins
- **WHEN** `qb64rust.toolchainPath` names a toolchain folder and the toolchain is installed too
- **THEN** builds use the folder of the setting

### Requirement: Toolchain offer
When a build, a build task or a debug session on Windows needs the toolchain and none is found, the extension SHALL
ask the user before downloading anything. The question SHALL name the source, the download size and the disk
space, with the choices "Download" and "Not Now". The extension SHALL NOT download at start, in the background, or
for any choice but "Download". On Linux it SHALL offer no download: it SHALL show the message of `qb64rust
toolchain path`, which names the packages, with a button that copies the install command.

#### Scenario: User agrees
- **WHEN** the user builds with no toolchain and chooses "Download"
- **THEN** `qb64rust toolchain install` runs with a progress notification, and the build goes on when it succeeds

#### Scenario: User declines
- **WHEN** the user chooses "Not Now" or closes the question
- **THEN** nothing is downloaded, the build is cancelled with a message naming the command "QB64: Install the C++
  Toolchain" and the setting `qb64rust.toolchainPath`, and the next build asks again

#### Scenario: Install fails
- **WHEN** the download fails or its checksum differs
- **THEN** the error of `qb64rust toolchain install` is shown with a button to open the "QB64" output, and the
  build is cancelled

#### Scenario: A setting that names no toolchain
- **WHEN** `qb64rust.toolchainPath` names a folder that is not a toolchain, or the `qb64rust` binary is not found,
  and a build or a debug session needs the toolchain
- **THEN** no download is offered (an install would not change the result); the reason is shown with a button that
  opens the setting, and the language status reads "C++ toolchain not found" with that action instead of the install

#### Scenario: Install cancelled
- **WHEN** the user cancels the install's progress notification
- **THEN** the build is cancelled with a message saying nothing is installed and that what was downloaded is removed
  by the next install

#### Scenario: Start without a toolchain
- **WHEN** the extension starts and no toolchain is found
- **THEN** no question is asked and nothing is downloaded until a build or debug session needs it

#### Scenario: Linux without g++
- **WHEN** the user builds on Ubuntu with no `g++`
- **THEN** no download is offered, the message names the `apt-get install` line, a button copies it to the
  clipboard, and the build is cancelled

### Requirement: Install command
The command "QB64: Install the C++ Toolchain" (`qb64rust.installToolchain`) SHALL ask the same question and act
the same way, on demand; when the toolchain is already installed it SHALL say so and download nothing. On Linux it
SHALL run `qb64rust toolchain install` and show what it prints: that the system toolchain is present, or the
packages to install. It SHALL be unavailable in untrusted workspaces, as builds are.

#### Scenario: Installed already
- **WHEN** the user runs the command and the pinned toolchain is installed
- **THEN** a message names its folder and nothing is downloaded

#### Scenario: Untrusted workspace
- **WHEN** the workspace is not trusted and the user runs the command
- **THEN** a message explains that installing requires a trusted workspace and nothing runs

#### Scenario: The command on Linux
- **WHEN** the user runs the command on Linux with `g++` and the packages present
- **THEN** a message says the system toolchain is used, names its folder, and nothing is downloaded

### Requirement: Emscripten SDK lookup in the extension
The extension SHALL take the Emscripten SDK from the setting `qb64rust.emsdkPath` when it is set, else from
what `qb64rust toolchain path --target wasm` reports (spec `compiler/toolchain`, "The Emscripten SDK"). It
SHALL pass the folder found to every build for the wasm target.

#### Scenario: Setting wins
- **WHEN** `qb64rust.emsdkPath` names an SDK folder and the SDK is installed too
- **THEN** "Run in Browser" builds with the folder of the setting

#### Scenario: The installed SDK
- **WHEN** the setting is empty and the SDK is installed
- **THEN** "Run in Browser" builds with the installed SDK and nothing is offered

### Requirement: Emscripten SDK offer
When "Run in Browser" on Windows needs the SDK and none is found, the extension SHALL ask the user before
downloading anything. The question SHALL name the source, the download size and the disk space, with the
choices "Download" and "Not Now". The extension SHALL NOT download at start, in the background, or for any
choice but "Download". On Linux it SHALL offer no download and show the message of `qb64rust toolchain path
--target wasm`.

#### Scenario: User agrees
- **WHEN** the user runs "Run in Browser" with no SDK and chooses "Download"
- **THEN** `qb64rust toolchain install --target wasm` runs with a progress notification, and the build goes on
  when it succeeds

#### Scenario: User declines
- **WHEN** the user chooses "Not Now" or closes the question
- **THEN** nothing is downloaded, and a message names the command "QB64: Install the Emscripten SDK" and the
  setting `qb64rust.emsdkPath`

#### Scenario: Install fails
- **WHEN** the download fails or a checksum differs
- **THEN** the error of the install is shown with a button to open the "QB64" output, and nothing is built

#### Scenario: A setting that names no SDK
- **WHEN** `qb64rust.emsdkPath` names a folder that is not an SDK of the pinned release
- **THEN** no download is offered; the reason is shown with a button that opens the setting

#### Scenario: A desktop build
- **WHEN** the user runs Build, Run or Debug with no SDK installed
- **THEN** nothing about the SDK is asked

### Requirement: Emscripten SDK install command
The command "QB64: Install the Emscripten SDK" (`qb64rust.installEmsdk`) SHALL ask the same question and act
the same way, on demand; when the SDK is found it SHALL say so, name its folder and download nothing. It
SHALL be unavailable in untrusted workspaces, as builds are.

#### Scenario: Installed already
- **WHEN** the user runs the command and the pinned SDK is installed
- **THEN** a message names its folder and nothing is downloaded

#### Scenario: Untrusted workspace
- **WHEN** the workspace is not trusted and the user runs the command
- **THEN** a message explains that installing requires a trusted workspace and nothing runs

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
