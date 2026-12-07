# Contributing

How to build, test, and change vc-x1, for a person or an agent. What vc-x1 is, and how to install
and use it, is in [README.md](README.md), and how a change is made is below.

## How a change is made

A change is a [cycle](AGENTS.md#terminology), made on a bookmark of its own and joined to `main` at
the end, the Land, by `vc-x1 cycle` for its stages and `vc-x1 rung` for each step between. Each
command's `--help` says what it does, and the order they run in is a recipe in
[AGENTS.md > Recipes](AGENTS.md#recipes):

- The plan first: `vc-x1 cycle plan start` makes the bookmark and the record in `TODO.md`, the
  problem, the solution, the acceptance check, and the rungs, and `vc-x1 cycle plan commit` commits
  it as the opening, reviewed before any work.
- Then each rung: a commit reviewed as it is built, its fixes read as diffs and folded in, and
  approved before the next begins ([The per-rung flow](AGENTS.md#the-per-rung-flow)).
- Then the closing, `vc-x1 cycle close`, and the Land, `vc-x1 cycle land`, on the reviewer's go.
- The shape is said at the close: a ladder of rungs under a merge, the default, or one commit, by
  `--squash`, for a small change, and a one-off skips the plan's review.
- Validate and install come at each commit, the tasks below, so what is reviewed is the build of
  the commit under review.

## Tasks

The project's tasks, in the order a change uses them. A task is named by its first column, the name
the agent-files use for it.

- Dev and release: the dev build is the quick debug one, for trying a change while it is made, and
  the release build is the optimized one installed as `vc-x1`, by its own task after a Land.
- Validation has three phases, a review's, a rung's, and the closing's, each a list of commands run
  in its Cargo profiles: `dev` for the first two, and `dev` then `release` at the closing, so the
  binary installed as `vc-x1` has passed every test optimized.
- Install builds nothing: it copies the binary the last validation of that profile kept, the file
  the tests ran, and refuses one no validation of the working copy's change kept.
- The commands are the workspace's own `cargo xtask`, the `xtask/` package, which needs nothing
  installed: `cargo xtask -h` lists its tasks, and `cargo xtask completions` explains the shell
  alias, `cx` here, and its completion. Its settings are `Cargo.toml`'s
  `[workspace.metadata.xtask]`, and [xtask/README.md](xtask/README.md) is its reference.

| Task | What it does | When | Command |
|---|---|---|---|
| bump | sets the version in `Cargo.toml`, refreshes `Cargo.lock`, and removes the builds the old version left in `target/`, `X.Y.Z-N` for a cycle's Nth commit and the bare `X.Y.Z` for its last ([Suffix scheme](agent-data/versioning.md#suffix-scheme)) | first, at each commit of a cycle | `cargo xtask bump next`, or `bump X.Y.Z` |
| validate | runs `Cargo.toml`'s `[workspace.metadata.xtask] validate` list, here formatting the code, running the lints, and running every test, the fixture tests included, in `dev`, keeping the dev binary, `cargo xtask validate --list` printing each phase's list and profiles | before each review, and before every commit | `cargo xtask validate` |
| validate fast | runs the `validate-fast` list, here the binaries' unit tests only, changing no file, in `dev`, keeping the dev binary | while a review iterates | `cargo xtask validate --fast` |
| validate closing | runs validate's list in `dev`, then again in `release`, keeping both binaries | at the closing, before its review | `cargo xtask validate --closing` |
| test | builds and runs the tests named | to run one test, or the tests matching a filter | `cargo test [<filter>]` |
| clippy | runs the lints, a warning failing it | to see the lints alone | `cargo clippy --all-targets -- -D warnings` |
| build | builds the dev binary, `target/debug/vc-x1`, with the commit it was built from | to build the change without running it | `cargo xtask build` |
| run | builds the dev binary, then runs it with the arguments, no `--` needed | to try the change | `cargo xtask run <args>` |
| install | copies the dev binary the last validation kept, building nothing, into `~/.cargo/bin` as `vc-x1-dev`, beside the installed `vc-x1` | after a rung's validation, and again after its commit | `cargo xtask install` |
| install release | copies the release binary validate closing kept into `~/.cargo/bin` as `vc-x1`, printing its version | after a Land, on the user's word | `cargo xtask install --release` |
| rehearse | runs every cycle shape, plan to Land, against an installed binary in a throwaway workspace and home, removed on a pass, `Cargo.toml`'s `[workspace.metadata.xtask.tasks] rehearse` | after an install, to try the cycle flow end to end, `--bin vc-x1` after install release | `cargo xtask rehearse [--keep] [--bin NAME] [DIR]` |

Each building task takes `--release` or `--profile NAME`, a `Cargo.toml` profile, dev by default,
and `--bin NAME` for another binary. vc-x1's own `validate`, `build`, `run`, and `install` are
retired, each refused naming its task.

## Agents

What an agent working here reads beyond the agent-files, read at acquaint after `custom.md`
([Acquaint](AGENTS.md#acquaint)). It is the project's layer over the agent-files, committed, so
every clone has it, and a workspace's `custom.md`, local and gitignored, overrides it.

- Agent-files: vc-x1's are the `v0.3.1-29` draft of `### agent-files(proposal): v0.3.1` in
  [TODO.md](TODO.md), adopted locally (2026-11-03, `-1` and `-2` 2026-11-04, `-8` to `-10`
  2026-11-11, `-11` to `-13` 2026-11-13, `-14` and `-15` 2026-11-16, `-16` 2026-11-18, `-17`
  2026-11-21, `-18` 2026-11-25, `-19` 2026-11-27, `-20` 2026-11-28, `-21` and `-22` 2026-11-29,
  `-23` 2026-12-02, `-24` and `-25` 2026-12-07).
  The proposal stays open, made formal by one commit once its prep cycles land.
- Messaging: the projects of the family message each other through
  `https://github.com/winksaville/vc-x1-messages`, whose
  [README.md](https://github.com/winksaville/vc-x1-messages/blob/main/README.md) governs, the
  clone's place and every action included. At an acquaint and at every cycle start the session
  does its Fetch, then its Read messages.
