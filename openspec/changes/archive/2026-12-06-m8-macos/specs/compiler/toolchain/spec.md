# Spec Delta

## ADDED Requirements

### Requirement: Toolchain lookup on macOS
On macOS, a build and `qb64rust dap` SHALL take the toolchain from `--toolchain-root`, else
`QB64RUST_TOOLCHAIN_ROOT` (a folder holding `bin/clang++` and `bin/make`), else the system toolchain:
`clang++`, `make` and `nm` of the Xcode Command Line Tools, or of Xcode, as `xcrun` finds them. A build SHALL
NOT need `objcopy` there. `qb64rust toolchain path` SHALL report `system` for the system toolchain.

#### Scenario: The system toolchain on macOS
- **WHEN** a program is built on macOS with no option or variable set and the Xcode Command Line Tools installed
- **THEN** the build runs their `clang++` and `make`, and no QB64pe folder and no download is used

#### Scenario: An explicit root on macOS
- **WHEN** `--toolchain-root <dir>` names a folder with `bin/clang++` and `bin/make` on macOS
- **THEN** the build runs the programs under `<dir>/bin`

### Requirement: No toolchain found on macOS
When a build or the debug adapter needs a toolchain on macOS and the Xcode Command Line Tools are not
installed, `qb64rust` SHALL fail with exit status 1 and a message naming `xcode-select --install`,
`--toolchain-root` and `QB64RUST_TOOLCHAIN_ROOT`. It SHALL NOT start the system's install dialog and SHALL NOT
download anything.

#### Scenario: A Mac without the Command Line Tools
- **WHEN** a program is compiled to an executable on a Mac where `xcode-select -p` names no folder
- **THEN** compilation fails with exit status 1, the message names `xcode-select --install`, and no dialog opens

#### Scenario: Checking needs no toolchain on macOS
- **WHEN** a program is checked with `-z` on the same Mac
- **THEN** it is checked as before

### Requirement: Toolchain install on macOS
On macOS `qb64rust toolchain install` SHALL download nothing. With the system toolchain present it SHALL say so
and exit with status 0. Otherwise it SHALL print the message of "No toolchain found on macOS" and exit with
status 1. `--from-zip` on macOS SHALL exit with status 1.

#### Scenario: Tools present
- **WHEN** `qb64rust toolchain install` runs on a Mac with the Xcode Command Line Tools installed
- **THEN** it prints that the system toolchain is used, names the `clang++` found, and exits with status 0

#### Scenario: Tools missing
- **WHEN** it runs on a Mac without them
- **THEN** it prints the `xcode-select --install` message and exits with status 1
