## ADDED Requirements

### Requirement: The merge runs on GitHub's runners
A workflow SHALL run the steps of `check merge` at a commit of a pushed branch on GitHub's standard hosted
runners. It SHALL start only when started by hand, never on a push or a pull request. The Windows steps SHALL run
on a Windows runner and the Linux steps on an Ubuntu runner. The run SHALL fail when any step fails.

#### Scenario: A merge started for a branch
- **WHEN** the workflow is started for the branch `declare-with-value`, whose head is pushed
- **THEN** every step that `check merge --plan` lists runs on a runner, and the run ends as passed only if every
  step passed

#### Scenario: A push
- **WHEN** a commit is pushed to any branch
- **THEN** the workflow does not start

#### Scenario: A step fails
- **WHEN** `verification-whole` fails on the Windows runner
- **THEN** the steps that do not need it still run, the run ends as failed, and the failed step's log is in the
  artifact

### Requirement: The runner is a place of its own
`check` SHALL record a step run on GitHub's runner with the place `github`. A pass with that place SHALL stand
only for a later run on GitHub's runner, and a pass on the host or in the suites VM SHALL never stand for it.

#### Scenario: A local pass and a run on GitHub
- **WHEN** `corpus-whole` passed in the suites VM, and the workflow runs at the same commit
- **THEN** `corpus-whole` runs on the runner

#### Scenario: A second run on GitHub after a fix
- **WHEN** a run on GitHub passed `corpus-whole` and failed `upstream-whole`, a fix that changes no input of
  `corpus-whole` is pushed, and the workflow runs again with the earlier run's records restored
- **THEN** `corpus-whole` stands and `upstream-whole` runs

### Requirement: No VM on the runner
On GitHub's runner, the steps that run in the suites VM locally SHALL run on the runner itself, and the programs
marked `network:` SHALL run there. The Linux steps SHALL run on the Ubuntu runner without WSL.

#### Scenario: A network program
- **WHEN** `verification-whole` runs on the Windows runner
- **THEN** `s141_tcp_loopback` is built and run, not skipped

#### Scenario: A Linux suite
- **WHEN** `linux-verification` runs on the Ubuntu runner
- **THEN** the suite is judged by the Linux recordings, with the same runner arguments as in WSL

### Requirement: The workflow provides what the steps read from outside the repository
The workflow SHALL provide the QB64pe clone and `qb64pe.exe` at the reference commit, the pinned C++ toolchain,
the pinned Emscripten SDK, the community repositories at the commits of `heads.txt`, and Mesa's software OpenGL
at the version the test VMs use. Each download SHALL be of a pinned version. A step whose outside input is missing
SHALL fail, never pass or be skipped.

#### Scenario: The Emscripten SDK cannot be fetched
- **WHEN** the SDK's download fails
- **THEN** `wasm-slice` fails with that reason, and the run ends as failed

#### Scenario: A window program on the Windows runner
- **WHEN** a corpus program that opens a window runs on the Windows runner
- **THEN** it draws with Mesa's software OpenGL and is judged as in the suites VM

### Requirement: The run's results come back
The run SHALL keep as an artifact: each step's log, the step records, the coverage records of the three whole
suites, and a patch of every tracked file the merge's steps changed. A script on the development machine SHALL
fetch a run's artifact, put the records and the coverage records where a local merge writes them, and apply the
patch to the working tree without staging anything. The script SHALL refuse a patch that holds a path, host name
or account name of the runner.

#### Scenario: The merge changed the count blocks
- **WHEN** the run's `counts` step rewrites the count block of `tests\corpus\README.md`, and the script fetches
  the run
- **THEN** `tests\corpus\README.md` is changed in the working tree, and nothing is staged

#### Scenario: The merge changed nothing
- **WHEN** no tracked file changed in the run
- **THEN** the script says so and leaves the working tree as it was

#### Scenario: The working tree is at another commit
- **WHEN** the script fetches a run of a commit that is not the checkout's head
- **THEN** it refuses to apply the patch and names both commits

#### Scenario: The libqb narrowing after a merge on GitHub
- **WHEN** the script has fetched a passed run, and a file of libqb then changes
- **THEN** `check quick` narrows by the coverage records of that run

### Requirement: The caches persist between runs
The pass cache and the build cache SHALL be saved at the end of a run and restored at the start of the next. A
run that finds no saved cache SHALL run every program. The workflow SHALL take an input that runs the merge with
`--force`.

#### Scenario: No saved cache
- **WHEN** the workflow runs and GitHub holds no saved cache
- **THEN** every program is built and run, and the run's summary says that no cache was restored

#### Scenario: An uncached run asked for
- **WHEN** the workflow is started with the `force` input
- **THEN** `check merge --force` runs, and the date of the last uncached run is that run's
