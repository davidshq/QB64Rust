# Rules: the version and the release at a merge into `main`

Part of the project rules. `CLAUDE.md` imports this file. These two rules belong to its working rule 7, which
covers what happens at each merge into `main`.

- **The version is asked about and set when a merge into `main` starts, before the merge itself** (user,
  2026-11-30). When the merge process begins, before `just merge`, Claude asks the user which version the
  merge brings. Then, without being asked again, Claude sets the version in `Cargo.toml`,
  `vscode\package.json` and `vscode\package-lock.json`, and
  refreshes `Cargo.lock` and `fuzz\Cargo.lock`. The "Unreleased" section of `CHANGELOG.md` and of
  `vscode\CHANGELOG.md` gets the version's heading. Then Claude says so, and the user stages. *Why:* on
  2026-11-30 the user decided on 0.4.0 and the merge into `main` was done, and `package.json` still said
  0.3.0, because the plan put the change at a later step and Claude waited (user: "you should be auto doing
  this", then "you need to ask about the version, it should occur when we are starting the merge process
  (before merge begins)").
- **A merge into `main` that brings a version ends in its release** (user, 2026-12-01). If the user
  answers "no new version" at the start, these steps are skipped. Otherwise they come in this order:
  1. **Release candidate, before `just merge`.** Once the version is committed and the branch pushed,
     Claude starts `release-vsix.yml` by hand on the branch (`gh workflow run release-vsix.yml --ref
     <branch>`). Started so, it publishes nothing and keeps the six files as the run's artifacts.
  2. **Check the six files.** Claude scans each for private paths (human rule 2) and runs
     `tools\licenses\check.py`. A fault is fixed on the branch, and the candidate is built again.
  3. **The clean-machine check**, only when packaging, installing or the toolchain download changed since
     the last release: on a Windows VM and a Linux VM with no QB64pe and no toolchain, install the `.vsix`
     and the compiler download, then build, run and debug a program. The user does the VS Code part.
     On macOS, which the project has no machine for, a person with a Mac on Apple silicon does the same
     (OpenSpec change `m8-macos`, design D9). When it is skipped, the release notes say so.
  4. **`just merge`, then the merge into `main`.**
  5. **The tag.** The user pushes `v<version>` on the commit that passed `just merge`, since
     `release-vsix.yml` does not repeat the integration tests on a tag. Pushing a tag publishes, so it
     stays the user's step.
  6. **Check the release.** Claude checks that the GitHub release has its six files and its notes.
  7. **The website.** Claude publishes `..\qb64rust-website` at the tag (`gh workflow run pages.yml -f
     qb64rust_ref=v<version>`, in that repo), so that the site describes what people download.