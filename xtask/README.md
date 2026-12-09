# xtask

A Rust workspace's own tasks, run as `cargo xtask <task>`: bump the version, validate, build, run,
and install. The code names nothing of the workspace it is in, so this directory is the same in
every workspace that carries it, and each workspace's choices are settings in its root
`Cargo.toml`. `vc-x1 xtask copy` puts it into a workspace or brings it up to date, and `vc-x1
xtask diff` says what a copy would change.

`cargo xtask` is an alias in `.cargo/config.toml`, so xtask needs nothing installed. `cargo xtask
-h` lists the tasks, and `cargo xtask <task> -h` says what each does.

## Tasks

| Task | What it does |
|---|---|
| `version` | prints the workspace's version |
| `bump next`, `bump X.Y.Z` | sets the version in `Cargo.toml`, refreshes `Cargo.lock`, and removes the builds the old version left in `target/` |
| `validate --fast` | the review's validation: the fast list, in the review's profiles |
| `validate` | a rung's validation: the full list, in the rung's profiles |
| `validate --closing` | the closing's validation: the full list, in the closing's profiles |
| `validate --list` | prints each phase's profiles and commands as they will run, and where each comes from |
| `build` | builds a profile, `dev` by default |
| `run <args>` | builds `dev`, then runs the binary with the arguments |
| `install` | copies the binary a validation kept onto the `PATH`, building nothing, or with `--build` one built now, untested |
| `completions` | prints the shell completion for `cargo xtask` and an alias of it |

A task that builds or installs takes `--release` or `--profile NAME`, and `--bin NAME` for a binary
other than the workspace's default. A name in `[workspace.metadata.xtask.tasks]` is a task too.

## Validation

`validate` runs a list of commands in order, stopping at the first failure. Which list, and in
which Cargo profiles, is the phase's, from the workspace's `Cargo.toml`
`[workspace.metadata.xtask]`, and `validate --list` prints each phase's as it will run, each marked
from the manifest or the fallback below, running nothing:

| Phase | Command | List | Profiles by default |
|---|---|---|---|
| review | `validate --fast` | `validate-fast`, else `cargo test --bins` | `dev` |
| rung | `validate` | `validate`, else fmt, clippy, and `cargo test` | `dev` |
| closing | `validate --closing` | `validate`, the same list | `dev`, then `release` |

- The list runs once per profile, a profile's pass whole before the next's. A cargo command that
  builds, `test`, `clippy`, `build`, and the like, is given `--profile`, and one that builds
  nothing, `cargo fmt`, runs once.
- An unoptimized profile keeps the overflow checks and `debug_assert!`, and an optimized one tests
  what is installed, so the closing runs both by default.
- A pass builds each profile, reusing what the tests built, and keeps each binary the tests ran in
  `target/xtask/validated/<profile>/<bin>`, recording its hash and the jj change it was built from
  in `target/xtask/validated.json`.
- Where the workspace sets `version-check`, a rung's and the closing's validation first refuse a
  change to `xtask/`, since the landed `trunk()`, that does not raise xtask's own version.

## Install

`install` copies the binary a validation kept into cargo's bin directory, `$CARGO_HOME/bin` or
`~/.cargo/bin`, and builds nothing, so the file placed is the one the tests ran.

- It copies when the kept file's hash is still the recorded one and it was built clean from `@-`,
  `@` empty then and now, and refuses otherwise, naming what to run. An edit after the validation
  leaves `@` dirty, which is refused, so the build placed is the commit its version names.
- `dev` is the default, so the plain name is replaced only by `install --release`.
- The name is `install-names`' for the profile, else the binary's for `release` and
  `<bin>-<profile>` for any other, so a dev build sits beside the release.
- The copy is a temporary file renamed into place, so a running copy of the old binary keeps
  running, and the installed binary's `-V` is printed.
- `install --build` builds the profile now, as `build` does, and copies that binary, reading and
  writing no record. It is the way on when no validation kept a build, after a `cargo clean` say,
  and the line it prints says the build is untested. Edits in `@` are built too, the version then
  ending `.dirty`. A refusal of the plain `install` names it beside the validation to run.

## The build's provenance

Every task that runs cargo passes `XTASK_BUILD_COMMIT`, the commit id of `@-`, and
`XTASK_BUILD_STATE`, `clean` when `@` is empty and `dirty` when it holds edits. A `build.rs` may
compile them into a banner, `<version>+<commit>`, rerunning when they change. A squash rewrites
`@-`, so each build of a review names the commit it was made from, and `install` refuses a dirty
build, whose version would name a commit not holding what was built, `install --build` placing
one marked `.dirty`. With no jj repo nothing is
passed.

## Settings

`[workspace.metadata.xtask]` in the root `Cargo.toml`, every key optional:

```toml
[workspace.metadata.xtask]
default-bin = "app"              # the binary a task takes when --bin names none
version-check = true             # where xtask is developed, refuse an unraised change to xtask/
validate = [                     # the rung's and the closing's list
  ["cargo", "fmt"],
  ["cargo", "clippy", "--all-targets", "--", "-D", "warnings"],
  ["cargo", "test"],
]
validate-fast = [                # the review's list
  ["cargo", "test", "--bins"],
]

[workspace.metadata.xtask.profiles]
review = ["dev"]
rung = ["dev"]
closing = ["dev", "release"]

[workspace.metadata.xtask.install-names]
dev = "{bin}-dev"                # `{bin}` is the binary's name
release = "{bin}"

[workspace.metadata.xtask.tasks]
docs = [["cargo", "doc", "--no-deps"]]
```

- A command is an array of words, the first the program, `"cargo"` the cargo running the task. It
  runs with no shell, from the workspace root.
- `dev` and `release` are Cargo's built-in profiles. Any other profile named here is declared in
  the root `Cargo.toml` as `[profile.<name>]`, which is also where a change to `dev` or `release`
  goes, a package's own included.
- The default binary is `--bin`, else `default-bin`, else the root package's `default-run`, else
  the workspace's one binary.

## Its own version

`[package] version` in `xtask/Cargo.toml` is xtask's, never the workspace's. A copy compares it:
a newer source replaces the copy, an older one is refused, and files that differ at the same
version are a local change, refused. So it is raised whenever a file in `xtask/` changes, once per
landed change, the patch for a fix and the minor for a feature, which `version-check` enforces
where xtask is developed.
