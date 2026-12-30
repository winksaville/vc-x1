# Contributing

How to change, build, and test vc-x1, for a person or an agent. What vc-x1 is, and how to install
and use it, is in [README.md](README.md). Each command's reference is its `--help`, restated in
neither file. `## Tasks` and `## Agents` are named by the agent-files and keep their names.

- [How a change is made](#how-a-change-is-made)
- [Tasks](#tasks)
- [Agents](#agents)
- [Build and install](#build-and-install)
  - [The version a build carries](#the-version-a-build-carries)
  - [xtask's completions](#xtasks-completions)
- [Upgrading jj and the other crates](#upgrading-jj-and-the-other-crates)
- [Testing a candidate before its Land](#testing-a-candidate-before-its-land)
- [The rehearsal](#the-rehearsal)
- [Testing](#testing)
  - [Acceptance fixtures](#acceptance-fixtures)
  - [Test tempdir location](#test-tempdir-location)
  - [Preserving fixtures for debugging](#preserving-fixtures-for-debugging)
  - [Debugging: seeing debug! output from a test](#debugging-seeing-debug-output-from-a-test)
  - [A test workspace](#a-test-workspace)
  - [Testing push and squash --push](#testing-push-and-squash---push)
  - [Testing the ochid-trailer guard](#testing-the-ochid-trailer-guard)
- [Support](#support)
  - [gen-exmpl-1-3.sh](#gen-exmpl-1-3sh)
- [No process spawns](#no-process-spawns)
- [Thoughts for the future](#thoughts-for-the-future)

## How a change is made

A change is a [cycle](AGENTS.md#terminology), made on a bookmark of its own and joined to `main` at
the end, the Land, by `vc cycle` for its stages and `vc rung` for each step between. Each
command's `--help` says what it does, and the order they run in is a recipe in
[AGENTS.md > Recipes](AGENTS.md#recipes):

- The plan first: `vc cycle plan start` makes the bookmark and the record in `TODO.md`, the
  problem, the solution, the acceptance check, and the rungs, and `vc cycle plan commit` commits
  it as the opening, reviewed before any work.
- Then each rung: its diff read while it is the work `@`, so an editor lists the changed files,
  then committed, validated, installed, and tested, a fix read as its diff and folded in, and the
  rung approved before the next begins ([The per-rung flow](AGENTS.md#the-per-rung-flow)).
- Then the closing, `vc cycle close`, and the Land, `vc cycle land`, on the reviewer's go.
- The shape is said at the close: a ladder of rungs under a merge, the default, or one commit, by
  `--squash`, for a small change, and a one-off skips the plan's review.
- Validate and install come at each commit, the tasks below, so what is tested is the build of
  the commit under review.

## Tasks

The project's tasks, in the order a change uses them. A task is named by its first column, the name
the agent-files use for it.

- Dev and release: the dev build is the quick debug one, for trying a change while it is made, and
  the release build is the optimized one installed as `vc`, by its own task after a Land.
- Validation in full is run three times: in `@` before a diff is read, on the commit after it, and at
  the closing, in `dev`, and at the closing in `release` too, so the binary installed as `vc` has
  passed every test optimized. The smoke and the fast level are for a check while working.
- Install builds nothing: it copies the binary the last validation of that profile kept, the file
  the tests ran, and refuses one no validation of the working copy's change kept.
- The commands are the workspace's own `cargo xtask`, the `xtask/` package, which needs nothing
  installed: `cargo xtask -h` lists its tasks, and `cargo xtask completions` explains the shell
  alias, `cx` here, and its completion. Its settings are `Cargo.toml`'s
  `[workspace.metadata.xtask]`, and [xtask/README.md](xtask/README.md) is its reference.

| Task | What it does | When | Command |
|---|---|---|---|
| bump | sets the version in `Cargo.toml`, refreshes `Cargo.lock`, and removes the builds the old version left in `target/`, `X.Y.Z-N` for a cycle's Nth commit and the bare `X.Y.Z` for its last ([Suffix scheme](agent-data/versioning.md#suffix-scheme)) | first, at each commit of a cycle | `cargo xtask bump next`, or `bump X.Y.Z` |
| format | formats the code, the one task of a rung's that rewrites files | while the work goes on, validate running it too | `cargo fmt` |
| validate | runs xtask's full list, formatting the code, running the lints, and running every test, the fixture tests included, in `dev`, keeping the dev binary, `cargo xtask validate list` printing every level's commands | before a diff is read, a rung's or a fix's, and after each commit and each squash, before its test | `cargo xtask validate full` |
| validate smoke | runs `tests/smoke.rs`, a check that the binary starts and answers in under a second, changing no file, in `dev`, keeping the dev binary | at the end of a run of edits | `cargo xtask validate smoke` |
| validate fast | runs the smoke, then the binaries' unit tests, changing no file, in `dev`, keeping the dev binary | while the work goes on, to see that it still passes | `cargo xtask validate fast` |
| validate closing | runs validate's list in `dev`, then again in `release`, keeping both binaries | at the closing, before its review | `cargo xtask validate full`, then `cargo xtask validate full --release` |
| test | builds and runs the tests named | to run one test, or the tests matching a filter | `cargo test [<filter>]` |
| clippy | runs the lints, a warning failing it | to see the lints alone | `cargo clippy --all-targets -- -D warnings` |
| build | builds the dev binary, `target/debug/vc`, with the commit it was built from | to build the change without running it | `cargo xtask build` |
| run | builds the dev binary, then runs it with the arguments, no `--` needed | to try the change | `cargo xtask run <args>` |
| install | copies the dev binary the latest validation built, building nothing, into `~/.cargo/bin` as `vc-dev`, beside the installed `vc` | after the validation of a rung's commit, and of each squash | `cargo xtask install` |
| install review | builds the working copy now and installs it as `vc-dev`, untested, its version ending `.dirty` | before a diff is read, a rung's or a fix's, so the reviewer's `vc-dev` runs the diff's code | `cargo xtask install --build` |
| install release | copies the release binary validate closing kept into `~/.cargo/bin` as `vc`, printing its version | after a Land, on the user's word | `cargo xtask install --release` |
| rehearse | runs every cycle shape, plan to Land, and the README's cycle examples, against an installed binary in a throwaway workspace and home, removed on a pass, `Cargo.toml`'s `[workspace.metadata.xtask.tasks] rehearse` | after an install, to try the cycle flow end to end, `--bin vc` after install release | `cargo xtask rehearse [--keep] [--bin NAME] [DIR]` |
| clean | removes `target/`, every build and each binary a validation built, `Cargo.toml`'s `[workspace.metadata.xtask.tasks] clean` | when the disk or a stale build asks, a validate or an `install --build` then needed before an install | `cargo xtask clean` |

Each building task takes `--release` or `--profile NAME`, a `Cargo.toml` profile, dev by default,
and `--bin NAME` for another binary. vc-x1's own `validate`, `build`, `run`, and `install` are
retired, each refused naming its task.

## Agents

What an agent working here reads beyond the agent-files, read at acquaint after `custom.md`
([Acquaint](AGENTS.md#acquaint)). It is the project's layer over the agent-files, committed, so
every clone has it, and a workspace's `custom.md`, local and gitignored, overrides it.

- Agent-files: vc-x1's are `v0.3.5-4`, a draft, whose commands are `vc`, by **feat: the command is
  named vc** (2026-12-28). The version, and the lowest `vc` it needs, are in
  [agent-files.toml](agent-data/agent-files.toml), by **feat: small changes before the agent-files
  proposal** (2026-12-30). `v0.3.4` is the set proposed by **chore(agent-files): propose v0.3.4**.
  It needs `vc-x1` 0.87.19 or later, and holds what changed from **fix: what adopting v0.3.3 found**
  (2026-12-14) on. `v0.3.3` is the set proposed by **agent-files(proposal): v0.3.3** (2026-12-13), a
  cycle's bookend suffixes in parentheses. `v0.3.2` was bumped by **chore: retirements, help, and
  code spans** (2026-12-11), whose closing record lists what it changes from `v0.3.1`: the dev build
  installed before a review, a code span kept on one line, and `check markdown` named for
  `check anchors`. `v0.3.1` is the set proposed by **agent-files(proposal): v0.3.1** (2026-12-09),
  its drafts `v0.3.1-0` to `-34` adopted here as they were made, from 2026-11-03.
- Messaging: the projects of the family message each other through
  `https://github.com/winksaville/vc-x1-messages`, whose
  [README.md](https://github.com/winksaville/vc-x1-messages/blob/main/README.md) governs, the
  clone's place and every action included. At an acquaint and at every cycle start the session
  does its Fetch, then its Read messages.
- Smoke: an agent runs `cargo xtask validate smoke` at the end of a run of edits, before the diff
  is ready for review, a check of under a second that the binary starts and answers.

## Build and install

vc-x1 uses [cargo-xtask](https://github.com/matklad/cargo-xtask) for automation
of building, installing and testing. And it is a local rust package so no other code
needs to be installed. The cargo alias for xtask is defined in `.cargo/config.toml`, at the
root of the `vc-x1/` workspace:
```bash
$ cat ./.cargo/config.toml
# `cargo xtask <task>` runs the project's own tasks, the `xtask`
# package in this workspace: `cargo xtask bump next` for one.
[alias]
xtask = "run --quiet --package xtask --"
```

Then from within `vc-x1/` verify that `cargo xtask` works:
```bash
$ cargo xtask
The project's own tasks

Usage: cargo xtask <COMMAND>

Commands:
  version      Print the version in Cargo.toml
  bump         Set the version in Cargo.toml, refresh Cargo.lock, and remove the
               old builds
  completions  Print a bash function that completes `cargo xtask` and its
               aliases
  validate     Run a validation level: smoke, fast, or full
  build        Build a profile, dev by default
  run          Build a profile and run the workspace's binary, its arguments
               untouched
  install      Install the binary the latest validation built, dev by default
  help         Print this message or the help of the given subcommand(s)

Options:
  -h, --help  Print help
```

Here are some of the subcommands and options available use `cargo xtask <subcommand> -h`
or `cargo xtask <subcommand> --help` for event more detailed help:
[CONTRIBUTING.md](#tasks) some additional information.

```bash
cargo xtask validate smoke           # the quickest: tests/smoke.rs, in dev
cargo xtask validate fast            # while working: the smoke, then the unit tests, in dev
cargo xtask validate full            # a review's and a commit's: fmt, clippy, and every test, in dev
cargo xtask validate full --release  # the closing's second: the same, in release
cargo xtask validate list            # every level's commands as they will run
cargo xtask install                  # the dev binary the latest validation built, as ~/.cargo/bin/vc-dev
cargo xtask install --release        # the release binary, the same way, as ~/.cargo/bin/vc
cargo xtask install --dirty          # the dev binary validated with edits in @, as it is, the same name
cargo xtask install --build          # the dev binary built now, untested, as ~/.cargo/bin/vc-dev
cargo xtask run st -sb               # build the dev binary, then run `vc st -sb`
```

Also, you should install a short alias for `cargo xtask ..` such as cx:

```bash
alias cx='cargo xtask'
```

```sh
#!/bin/sh
exec cargo xtask "$@"
```

If you followed the instructions above to install the xtask completions `cx` is an alias and will
have the same completion capabilities as `cargo xtask`:

- Every build carries a commit-id, printed by `vc -V`, such as `vc 0.85.43+4f77cfabc002`: the
  commit under the working copy, `@-`, with `.dirty` after it when the working copy held edits,
  which are built too and which that commit does not hold. Committing them makes a new commit, so
  the validation is run again and its build installed. A build made by plain `cargo` carries git's
  `HEAD` commit instead, marked `.unknown`.
- A profile is Cargo's own, `dev` and `release` built in, `dev` by default and `--release` for the
  release one. A validation runs in the profile its `--release` or `--profile` names, and a pass
  keeps the binary its tests ran.
- Install builds nothing: it copies the binary the latest validation built, so what is installed is
  what was tested, and refuses one that is not of `@-` with a clean `@`. The installed name is
  the binary's for `release` and `<binary>-<profile>` for any other, so a cycle's dev build sits
  beside the landed `vc` and never replaces it, and the copy is renamed into place, so a running
  copy keeps the old code.
- `install --dirty` installs a build validated with edits in `@`, as it is, its version ending
  `.dirty`, when `@` still holds the same edits. It is for trying tested edits before they are
  committed, and a cycle's rungs use the plain `install`. `vc` itself, the release's name in
  `~/.cargo/bin`, never takes one: a dirty release build goes elsewhere by `--dir` or `--dst-name`,
  and the refusal prints the copy to make by hand.
- `install --build` builds and installs in one step, for when no validation built one, after a
  `cargo clean` say. The build is untested and the line printed says so, and a cycle's rungs use
  the plain `install`, so what a rung tests is what its validation passed.
- [xtask/README.md](xtask/README.md) is the reference: every task, the phases, and the settings.
- `cargo install --path . --locked` works too, a plain release install without the commit.

`target/debug/vc -V` names the exact rung, since the version-of-record carries the cycle's
suffix (`0.85.6-1`), and the binary banners the name it was invoked as (`argv[0]`), so a copy or a
symlink self-reports truthfully.

vc-x1's own `validate`, `build`, `run`, and `install`, which ran the `.vc-config.md` tables of
those names, were deprecated at 0.85.25 and are retired at 0.85.48: each is refused, naming its
`cargo xtask` task ([Retired: the task commands](README.md#retired-the-task-commands)).
Another Rust workspace gets the same tasks by `vc xtask copy` ([xtask](README.md#xtask)).

vc-x1 links jj-lib and refuses to run when the installed `jj`'s version disagrees with it
(override per invocation with `--allow-jj-mismatch`, and see `vc version`).

### The version a build carries

The version is the project's, and no stage writes it. A project that wants a rung's bump checked
names the file that holds its version and what the version's line starts with, and the command
that sets it, which [`rung next --ver`](README.md#rung) runs:

```toml
[version]
file = "Cargo.toml"
pattern = 'version = '
bump = "cargo xtask bump {ver}"
```

[`rung commit`](README.md#rung) and `cycle close` then refuse a commit
that changes no line of the file starting with the pattern, before anything is written, and
`--same-version` commits it as it is. The line is matched at its left margin, so a dependency's
`version = ` inside a table is not the version's. Without the keys nothing is checked, and a project
with no manifest names a file of its own.

This project's own bump is an xtask, outside `vc`: `cargo xtask bump next` adds one to the
version's suffix in `Cargo.toml`, `cargo xtask bump bare` drops the suffix for a close-out, and
`cargo xtask bump <VERSION>` sets it as written, each keeping the manifest's comments and layout
and refreshing `Cargo.lock`, the build being `--locked`. `cargo xtask version` prints it, and
`cargo xtask -h` lists the tasks.

### xtask's completions

The xtask completes its own tasks. `cargo xtask completions [NAME...]` prints a bash function
that holds no task names: on each tab it asks the xtask of the repo the shell is in, so one copy
serves every repo whose xtask answers clap's completion requests, and a repo with none completes
nothing.

```bash
cargo xtask completions cx > ~/.config/cargo-xtask-completion.bash  # once, cx a shell alias
source ~/.config/cargo-xtask-completion.bash                        # in the shell's startup file
cargo xtask b<TAB>      # bump
cx bump <TAB>           # next bare
```

`cargo xtask <TAB>` reaches the function through cargo's own bash completion, which hands a
subcommand it does not know to the completion registered for `cargo-<name>`, so it needs cargo's
script completing `cargo`, not another completer's, and bash-completion 2.12 or later. A `NAME`,
an alias for `cargo xtask`, is completed directly and needs neither. A request takes about 50
ms once the xtask is built, and the first after its source changes waits for the build.

## Upgrading jj and the other crates

vc-x1 links jj-lib and refuses to run beside a `jj` binary of any other version, so the two are
upgraded together, in one rung, and the other crates in a rung after it. jj-lib promises no stable
API, so an upgrade is a port, and it is a cycle of its own. `X.Y.Z` below is the jj version being
moved to.

- Read the release notes first: `https://github.com/jj-vcs/jj/releases`, each release between the
  two versions, its Breaking changes above all. They describe the `jj` command and not jj-lib's
  API, so they say what a script or a test calling `jj` meets, and the compiler says the rest.
- Find the versions jj-lib pins: `cargo info jj-lib@X.Y.Z` downloads it, and its manifest is
  `~/.cargo/registry/src/*/jj-lib-X.Y.Z/Cargo.toml`. `gix`, `rand`, and `jiff` in our `Cargo.toml`
  are set to the versions it names, never to their latest, since our types must be jj-lib's own:
  the lock-contention check in `src/jj/session.rs` downcasts to a gix type, and with two gix
  versions linked it compiles and never matches.
- Port: set `jj-lib` and `gix` in `Cargo.toml`, then `cargo check --all-targets` until it is
  clean. The model for a changed call is jj's own use of it, in
  `~/.cargo/registry/src/*/jj-cli-X.Y.Z/src/`, which the next step downloads.
- Build the new `jj` off the PATH: `cargo install --locked jj-cli@X.Y.Z --root tmp/jjX`, so
  `tmp/jjX/bin/jj` runs beside the installed one.
- Check the two versions read each other's repos, in a test workspace
  ([A test workspace](#a-test-workspace)): note `jj op log --limit 1`, make a commit with one `jj`,
  read and snapshot it with the other and with the installed `vc`, read that with the first,
  then `jj op restore <the operation noted>`.
- Upgrade the binary: `cargo install --locked jj-cli@X.Y.Z`, the exact version, since the gate
  compares all three numbers. From here until install release the plain `vc` takes
  `--allow-jj-mismatch` on every call, in every project on the machine.
- Validate: `cargo xtask validate full`. Before the binary is upgraded the unit tests can run,
  `cargo test --bins`, with one expected failure, the test that the gate passes against
  the installed `jj`. The CLI tests and the rehearsal run the built binary, which the gate stops
  until the versions match.
- Try the build before its commit: `cargo xtask install --build` installs the working copy's
  build as `vc-dev`, untested. Run it in the test workspace, reads first, `st -s b`, `show`,
  `sync --dry-run`, then writes in the work repo alone, a commit on a scratch bookmark, a squash,
  a bookmark renamed, and `jj op restore` puts the workspace back. Then `cargo xtask rehearse`,
  which runs every cycle shape, pushes included, in a throwaway workspace.
- Then the rung's commit, by `vc-dev`, and the flow's own validate and install.
- The other crates, in their own rung, two commands:
  - `cargo upgrade --incompatible --exclude gix`, from
    [cargo-edit](https://github.com/killercup/cargo-edit), raises each requirement in the
    manifests to its crate's latest release, `gix` left at jj-lib's. It touches `Cargo.lock` only
    under a requirement it raised, so with every requirement current it changes nothing.
  - `cargo update` then moves `Cargo.lock` to the latest release each requirement admits, and
    `cargo update --dry-run --verbose` after it lists nothing to lock, and `gix` as the one crate
    held back.
  - No `--locked` on either: it refuses any change to `Cargo.lock`, the change being made. It
    stays on every build and install, so what is built is what the lock file names.
  - A later patch release of jj-lib moves with `cargo update`, and the `jj` binary is then
    upgraded to it, the gate comparing all three numbers.
- Correct what names the old version: the README's prerequisites, jj's and Rust's, jj-lib's
  `rust-version` being the floor, the comments in `Cargo.toml` and `clippy.toml`, and the comment
  over `CLI_REVSET_ALIASES` in `src/jj/session.rs`, after comparing the aliases with jj-cli's
  `src/config/revsets.toml`.
- Check the Waiting entry **Sync's remote look stops spawning git** in `TODO.md`: whether the new
  jj-lib has a public query for a remote's refs.

What the 0.46 to 0.48 upgrade met is in the record of **chore: upgrade jj-lib and vc-x1 dep
crates**, found by `git log --grep`.

## Testing a candidate before its Land

Closing and landing as two invocations leaves a pause to test in. A Land only fast-forwards, so
the destination becomes the closing commit itself, its id and its tree, and the release build of
the committed source, installed off the PATH by `cargo xtask install --release --dir`, is the
binary that ships:

```bash
vc cycle close main -s b                # the closing, main unmoved
mkdir -p tmp/candidate                     # install --dir takes a directory that exists
cargo xtask install --release --dir tmp/candidate  # its release build, the plain name, off the PATH
tmp/candidate/vc -V                        # the closing's commit, clean
# ... the final testing, with tmp/candidate/vc ...
tmp/candidate/vc cycle land main -s b --dry-run      # the steps it would take
tmp/candidate/vc cycle land main -s b --push         # the tree tested, landed and published
cargo xtask install --release              # now on main, the same build under the plain name
cmp tmp/candidate/vc ~/.cargo/bin/vc        # the binary tested is the one installed
```

The plain `vc` on the PATH is left to what is on `main` until the Land, so whatever relies on it
never runs a candidate, and the candidate makes its own Land. A binary embeds its commit and
whether the tree was clean, no time, so the build after the fast-forward is the build tested.

## The rehearsal

`cargo xtask rehearse [--keep] [--bin NAME] [DIR]` runs the flow end to end, by
`scripts/cycle-rehearsal.sh`: it makes a throwaway dual workspace with local remotes and no cargo
project, in a fresh temporary directory by default, runs thirteen cycles through these subcommands,
single-step, ladder, squashed ladder, commits with no cycle, renames, a fix folded into a closing,
and a changed shape, plan to Land, checks what each command left, and tries each way back from a fault found
after a closing, naming the ones the tool refuses. It runs in a home of its own under the directory,
`HOME`, `XDG_CONFIG_HOME`, and `JJ_CONFIG`, your jj user carried in, so nothing outside it is
written. The directory is removed on a pass unless `--keep`, and kept on a failure. `--bin` names
the binary, `vc-dev` by default and `vc` after an install release.

Beside the cycles it runs the [Cycle examples](README.md#cycle-examples) of the README, as they are
written, each in a workspace of its own. `scripts/cycle-examples.sh [--bin NAME] [DIR]` runs them
alone, and its first comment says how it reads them:

- A new example needs nothing more when it starts on `main`. One that starts in the middle of a cycle
  gets a line in the script's `before`, by its heading.
- A command that has to fail has a comment that starts with `refused`.
- Each line of a `text` block has to be printed by the example.

## Testing

The repo ships two flavors of tests:

- **Unit tests**: `#[cfg(test)] mod tests { ... }` blocks inside `src/*.rs`. These call
  library code directly (no subprocess spawn) and run fastest. The dual / POR fixture tests under
  `src/init.rs::tests` build throwaway workspaces by invoking `init::init` as a function.
- **CLI subprocess integration tests**: files under `tests/`. These spawn the `vc` binary that
  Cargo built, and its absolute path lives in the `CARGO_BIN_EXE_vc-x1` env var that Cargo sets at
  compile time, which `env!("CARGO_BIN_EXE_vc-x1")` reads and bakes into the test binary as a string
  literal. Argument parsing, exit codes, and stdout/stderr are all exercised end-to-end. Each
  subprocess gets a `HOME` override so the user's real `~/.config/vc/` can't leak in or get
  clobbered.

Run everything with:

```bash
cargo test                 # unit + integration
cargo test --bins          # unit tests only, no binary spawned
cargo test --test cli_init # one integration test crate
```

A new command or subcommand needs a section in the README, under `## Commands`, and a line in its
table of contents. `cargo test --test cli_readme` fails until it has both.

### Acceptance fixtures

The lookup's tests run over pre-created dual workspaces with documented relationships, one per
name under the directory the work side's `[test] fixtures` key names, `.fixtures` here, inside
the workspace and gitignored. The fixture tests are `#[ignore]`, so `cargo test` passes on a bare
clone and `cargo test -- --include-ignored`, the full validation, runs them. A test whose fixture
is absent panics, naming the directory and the command that builds the fixture there, so a missing
fixture fails rather than passes.

- `dr-1`, `dr` for dual repo, is the simple one-to-one shape: a work repo and its agent repo at
  `.claude`, laid out as `vc clone` lays a dual workspace out, run through four cycles by
  the scripted agent in `support/fixtures/build-dr-1.py`. Its README lists every relationship
  and `relationships.json` beside it carries them for the tests. Its remotes are
  `github.com/winksaville/vc-x1-fixtures-dr-1-work` and `vc-x1-fixtures-dr-1-agent`.
- To build it: `python3 support/fixtures/build-dr-1.py .fixtures --local`, the command the
  panic names. `git clone` of the two remotes, then `jj git init --colocate` in each, is the
  other way. **dr-1 is built in Rust** in `TODO.md` retires the script.
- A one-work-to-many-agents fixture is a numbered sibling, `dr-2`.

### Test tempdir location

Both test layers create throwaway fixtures under a tempdir. The parent directory resolves in
priority order:

1. `$VC_X1_TEST_TMPDIR`: explicit env override.
2. `std::env::temp_dir()`: standard fallback (`$TMPDIR` on Unix, else `/tmp`).

Useful when you want tests on a tmpfs / SSD / project-local path without exporting `TMPDIR`
globally:

```bash
VC_X1_TEST_TMPDIR=/dev/shm/vc-x1 cargo test
```

Fixture directories are named `vc-x1-test-<tag>-<ts>-<n>` (unit) and
`vc-x1-cli-test-<tag>-<ts>-<n>` (CLI). RAII drop removes them on test exit, while SIGKILLs /
panics in `Drop` can leak, so search and clean manually:

```bash
find "${VC_X1_TEST_TMPDIR:-${TMPDIR:-/tmp}}" -maxdepth 1 \
     -name 'vc-x1-*test*' -mtime +1 -exec rm -rf {} +
```

A future enhancement (tracked in `TODO.md` at the repo root) extends the priority chain through
the project-local `.vc-config.md`.

### Preserving fixtures for debugging

When a test fails and you want to inspect the workspace it built, set `$VC_X1_TEST_KEEP`. The RAII
`Drop` impls (`Fixture`, `FixturePor`, `CliFixture`) skip `remove_dir_all` and print the preserved
path on stderr:

```bash
VC_X1_TEST_KEEP=1 cargo test -- --nocapture 2>&1 | grep TEST_KEEP
```

Two shell gotchas worth remembering:

- The preservation message goes to **stderr**, so a plain `cargo test | grep ...` won't see it. Use
  `2>&1 |` or write the full output to a file.
- `--nocapture` is needed to bypass libtest's stdout/stderr capture, and without it the messages get
  swallowed by the test runner's pretty-printer.

`VC_X1_TEST_KEEP` is a debugging knob: every fixture-creating test in the run leaks its tempdir
while it's set. Clean up with the `find` recipe above, or just `rm -rf` the announced paths.

### Debugging: seeing debug! output from a test

The crate logs through the `log` crate facade, but only the CLI installs a logger (`CliLogger::init`
at startup, driven by `-v`), so under `cargo test` every `debug!` call is a silent no-op. To watch
the debug output of one test, install the logger at the top of that test, temporarily:

```rust
// 1 = debug, 2 = trace; Some("path") also captures to a file
crate::logging::CliLogger::init(1, None);
```

and run just that test with capture disabled:

```bash
cargo test --bins <test-name-substring> -- --nocapture
```

For example, the index-lock retry test (`mutation_survives_transient_index_lock` in `src/jj.rs`)
then shows the backoff live on stderr:

```
git lockfile contended (attempt 1): Could not acquire lock for index file; retrying in 25ms
git lockfile contended (attempt 2): Could not acquire lock for index file; retrying in 50ms
git lockfile contended (attempt 3): Could not acquire lock for index file; retrying in 100ms
test jj::tests::mutation_survives_transient_index_lock ... ok
```

**The zero-setup variant.** For a quick one-off look, skip the logger entirely: drop a temporary
`println!` at the point of interest (right next to the `debug!` is natural) and run with
`--nocapture`. `println!` needs no logger, no level, no init line in the test:

```bash
cargo test --bins <test-name-substring> -- --nocapture
```

Same output, one line of setup. The trade-offs: it prints for every caller (no level to turn it
off), and unlike the test-local `init` line it sits in production code, where a forgotten one ships
chatter into every real CLI run's stdout. Remove it before committing, since `debug!` is the form
that stays.

Gotchas, in the order people hit them:

- `CliLogger::new(...)` alone does nothing: it only builds the value. `init` is what registers the
  global logger and raises `log::max_level`, and without both `debug!` stays a no-op.
- `--nocapture` is required, same as the fixture-preserving recipe above: debug lines go to stderr
  and libtest swallows them otherwise.
- `RUST_LOG` has no effect: `CliLogger` never reads env vars (that is env_logger's convention, not
  this logger's).
- Remove the `init` line when done. The logger is process-global, so left in place it makes every
  test in the binary chatty, and a second test calling `init` would panic: the global logger can be
  set only once per process.

### A test workspace

The tests and the rehearsal make their own throwaway workspaces, so nothing here needs one that
lasts. A developer may keep one all the same, outside the repo, made as a user's project is made
so it tests what a user gets, its remotes bare repos on disk so nothing leaves the machine:

```bash
vc-dev init ../tv0 --from . --local-remotes
```

The bare `--local-remotes` puts the remotes in the directory the user config names, `[default]
local-remotes` in `~/.config/vc/config.toml`, so every test workspace on the machine shares one
place for them, and `--local-remotes <DIR>` names another.

- Hand tests: the dev build is run in it, `vc-dev`, after a rung's install.
- Independent testing: a separate agent session is started in it. It acquaints from the
  workspace's own `AGENTS.md`, knowing nothing of how the change under test was built, and uses
  vc-x1 as a user would.
- Keeping it current: after a rung changes the agent-files, `vc-dev agent-files copy <vc> .`,
  run in the test workspace, takes the newer set, and `agent-files diff <vc-x1> .` says when the two
  are the same.

Its name and place are the developer's own, written in their `custom.md` and nowhere in the code or
the committed docs. A `TODO.md` entry that came from a test there cites the workspace by its name,
`tv0` in the entries so far, and states its problem in full, so nothing depends on the workspace
or on the notes kept beside it.

### Testing push and squash --push

Always test against a throwaway fixture, never the live workspace. Scaffold one with `vc init
<PATH> --local-remotes <DIR>` or `vc init <TARGET> --repo local=<PARENT>` (no
GitHub, no network), then run the complete flow end-to-end. Several test repos may share one DIR,
and a second clone
of one's remote stands in for another person. The
work repo uses plain `jj git push`, and the bot repo uses `vc squash --push` to squash trailing
writes and push in one shot.

`--repo local=<PARENT>` lays out:
```
<PARENT>/
  remote-work.git/     bare git remote for the work repo
  remote-bot.git/   bare git remote for the .claude bot repo
  <NAME>/              work repo (jj colocated, main tracks origin)
    .vc-config.md      work-dir=".", agent-dir=".claude"
    .gitignore         /target /.claude /.git /.jj /.claude/settings.local.json
    TODO.md zTOC.md    the cycle-record's skeletons
    .claude/           bot repo (jj colocated, main tracks origin)
      .vc-config.md    work-dir="..", agent-dir="."
      .gitignore       .git .jj /settings.local.json
```

```bash
parent=$(mktemp -u /tmp/vc-x1-test-XXXXXX)
vc init "$parent/work" --repo local="$parent"
work="$parent/work"
bot="$parent/work/.claude"

# 1. work repo: described commit -> advance main -> push
echo hello > "$work/hello.txt"
jj describe @ -R "$work" -m 'feat: add hello.txt'
jj bookmark set main -r @ -R "$work"
jj git push -R "$work"

# 2. bot repo: trailing writes -> squash --push (fold into @-, push)
echo notes > "$bot/notes.md"
vc squash --push -s a -R "$bot" --yes

# 3. cleanup when done (init also created a symlink under
#    ~/.claude/projects/ pointing at the fixture, remove it too)
rm -rf "$parent"
```

**Why `jj git push` for the work repo but `squash --push` for `.claude`?** The work repo's workflow is
a plain dev commit on `@-` that we push directly. The bot repo mirrors the bot's runtime pattern:
session writes land in `@` (above the last committed commit), and squash --push folds those trailing
writes into that commit just before pushing, so one atomic state goes upstream.

The fixture's bot `main` is already pushed, so folding into it is a forced push and the example
passes `--yes`. The run is synchronous, no background child, so what you see is the whole flow:
```
$ vc squash --push -s a -R "$bot" --yes
squash --push: squashing @ -> @-...
squash --push: pushing 'main' to origin...
squash --push: done
```

Preflight failures (bookmark missing, non-tracking remote, squash revset unresolved, conflicts, push
target lacks a description) exit with a non-zero status and a pointed error on stderr before
anything is rewritten.

### Testing the ochid-trailer guard

`squash --push` refuses to drop `ochid:` trailers: when the squash source's message carries trailers
the destination's message lacks, `--use-destination-message` would silently discard them and leave
the counterpart repo's cross-links dangling (the incident is recorded in [record finalize ochid-loss
bug (0.65.1)](./notes/chores/chores-13.md#docs-record-finalize-ochid-loss-bug-0651)). The guard runs
in preflight, before anything is rewritten.

`squash --push` always pushes, and the fixture's `main` is already published, so example 2's push asks
first in the current command, `--yes` answering, which the transcripts below predate. The examples run against a
throwaway init fixture (same shape as [Testing push and squash --push](#testing-push-and-squash---push))
using its bot repo:

```bash
parent=$(mktemp -u /tmp/vc-x1-guard-XXXXXX)
vc init "$parent/work" --repo local="$parent"
bot="$parent/work/.claude"

# example 1, refusal: journal described on @ WITH an ochid
# trailer; squash --push exits 1 naming the trailer
echo b >> "$bot/notes.md"
jj describe -R "$bot" -m 'new journal

ochid: /abc123abc123'
vc squash --push -s a -R "$bot"

# example 2, normal case: clear the description; the squash
# proceeds and the run pushes
jj describe -R "$bot" -m ''
vc squash --push -s a -R "$bot"

# cleanup (also remove the fixture's ~/.claude/projects symlink)
rm -rf "$parent"
```

Output captured from a real run, and these transcripts are regenerated with
[`support/gen-exmpl-1-3.sh`](support/README.md#gen-example-1---3-output). Example 1 is refused with
exit 1:

```
$ vc squash --push -s a -R "$bot"
error: refusing squash @ -> @-: the squash would drop ochid: trailers
the destination's message lacks:
  /abc123abc123
merge the messages by hand (`jj describe @- -R /tmp/vc-x1-guard-hmevVM/work/.claude`) or clear
the source's description, then retry
```

Example 2 with the description cleared squashes and pushes, exit 0:

```
$ vc squash --push -s a -R "$bot"
squash --push: squashing @ -> @-...
squash --push: pushing 'main' to origin...
squash --push: done
```

## Support

Helper scripts for maintaining this repo's docs and examples live in [`support/`](support/), and see
[support/README.md](support/README.md).

### gen-exmpl-1-3.sh

Regenerates the captured transcripts for [Testing the ochid-trailer
guard](#testing-the-ochid-trailer-guard) by running the two examples against a throwaway init
fixture and printing the `$ command` + output blocks ready to paste. Details: [Gen Example 1 - 3
output](support/README.md#gen-example-1---3-output).

## No process spawns

vc-x1 runs jj and git through the jj-lib and gix libraries, never by spawning the `jj` or `git`
binaries, with one temporary exception named below. The ban is enforced, and the exceptions are
not: there is no allowlist. What exists is
three things, and it pays to know which is which.

- **The ban is config.** `clippy.toml` lists `std::process::Command::new` under
  `disallowed-methods`, and `Cargo.toml` sets that lint to deny, so a bare call anywhere fails
  `cargo clippy`, which `cargo xtask validate full` runs.
- **An exception is an attribute.** Clippy has no way to list permitted sites, so the only grant
  is `#[allow(clippy::disallowed_methods)]` on the call itself, with a comment naming the entry
  it claims.
- **The register is prose.** The numbered comment at the top of `clippy.toml` names the
  kinds of spawn that are permitted and why: the `jj -V` version probe, init's
  `gh` calls, the test helpers and the CLI tests' launcher, the config's version bump, the user's
  editor, and sync's remote look, `git ls-remote` and a `git fetch` that moves no ref. The
  remote look is the one spawn of `git`, and is temporary: jj-lib has no query for the commits a
  remote's bookmarks are on, and the entry closes when it offers one. Nothing checks the
  register against the attributes. A site with an attribute and no
  entry passes the build and is a review finding.

To see every granted site:

```bash
rg '^\s*#.allow.*disallowed_methods' -A 1
```

jj-lib's own git children, the network legs of fetch, push and clone, are jj-lib's business and
no lint here sees them.

## Thoughts for the future

Forward-looking design discussion lives in [`notes/forks-multi-user.md`](notes/forks-multi-user.md):
forking the dual-repo workspace, multi-user collaboration, multi-line `ochid:` trailers, bot-repo
size and scaling thresholds, URL-shaped per-user repos for distributed projects. Treat as a design
reference, not a status doc, and most of what's there is forward-looking, not yet implemented.
