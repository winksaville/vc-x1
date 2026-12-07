# vc-x1

- [Overview](#vc-x1)
- [Architecture](ARCHITECTURE.md)
- [Terminology](#terminology)
- [Build and install](#build-and-install)
- [Usage](#usage)
  - [Shell completion](#shell-completion)
  - [status](#status)
  - [agent-files](#agent-files)
  - [xtask](#xtask)
  - [check](#check)
  - [check desc](#check-desc)
  - [fix-desc](#fix-desc)
  - [check todo](#check-todo)
  - [fix-todo](#fix-todo)
  - [check anchors](#check-anchors)
  - [check config](#check-config)
  - [check agent](#check-agent)
  - [Deprecated: the task commands](#deprecated-the-task-commands)
  - [config](#config)
  - [clone](#clone)
  - [init](#init)
  - [symlink](#symlink)
  - [repo delete](#repo-delete)
  - [repo rename](#repo-rename)
  - [repo move](#repo-move)
  - [sync](#sync)
  - [squash-push](#squash-push)
  - [push](#push)
  - [Testing push + squash-push](#testing-push--squash-push)
  - [Testing the ochid-trailer guard](#testing-the-ochid-trailer-guard)
- [Cross-repo Linking with Git Trailers](#cross-repo-linking-with-git-trailers)
- [jj Tips for Git Users](#jj-tips-for-git-users)
- [The session lock](#the-session-lock)
- [Thoughts for the future](#thoughts-for-the-future)
- [Contributing](#contributing)
- [License](#license)

This is experiment 1 to explore creating a Vibe Coding (vc) environment. We will investigate ways of
using the dual jj-git repo concept, explored in
[hw-jjg-bot](https://github.com/winksaville/hw-jjg-bot.git) to initially make it easy to see how the
code base evolved. This is made possible by the fact that we have two repos one with the code and
one with the conversation with the bot.

I've chosen the jj-git environment because jj provides the concept that each commit has an immutable
changeID as well as the mutable commitID of git. The idea is that each commit made on repo A writes
the changeID in the commit message to repo B. Thus there is a cross reference between the two repos
and this will allow vc-x1 to show how the repo evolved and the entity (bot or human) can more
clearly understand **how** and most importantly **why** the code evolved.

The solution space is wide open, from trivial CLI, web or app based (mobile/non-mobile). In
addition, I could see this as an extension to existing programming editors like vscode and zed or
even creating our own IDE for vc.

See [Initial commit with dual jj-git
repos](./notes/chores/chores-01.md#initial-commit-with-dual-jj-git-repos) for how the initial commit
was created with the dual jj-git repos. After doing so and I then created this README.md file.

## Terminology

A vc-x1 workspace pairs two jj-git repos, and this README names their two sides **work** and
**bot**:

- **work repo**: the repo at the project root, holding the work product itself (source code, docs,
  the repo you would have anyway).
- **bot repo**: the `.claude` repo nested inside it, holding the bot's session data (the
  conversation that produced the work).
- **work** / **bot**: the two sides as roles, used wherever a command or doc needs to say which repo
  it means (e.g. push's `commit-work` / `commit-bot` stages).

A few naming conventions this project keeps, to avoid ambiguous jargon:

- **path** is reserved for a filesystem location, qualified as **relative** or **absolute** when it
  matters (e.g. `../other`, `/home/you/repo`).
- a configuration setting is a **config key**, e.g. `agent-session.col-width` (its TOML table and key
  joined by `.`), not a "path".
- a datum in a transcript's `--fields` inventory is a **field**, e.g. `message.content[].type`, its
  levels joined by `.`, with `[]` marking array elements.

## Build and install

To build and install `vc-x1`, use the workspace's own `cargo xtask`, the `xtask/` package, which
needs nothing installed. `cargo xtask -h` lists its tasks, and
[CONTRIBUTING.md](CONTRIBUTING.md#tasks) says when each is used:

```bash
cargo xtask validate --fast       # a review's: the unit tests, in dev
cargo xtask validate              # a rung's: fmt, clippy, and every test, in dev
cargo xtask validate --closing    # the closing's: the same, in dev, then in release
cargo xtask install               # the dev binary a validation kept, as ~/.cargo/bin/vc-x1-dev
cargo xtask install --release     # the release binary one kept, as ~/.cargo/bin/vc-x1
cargo xtask run st -sb            # build the dev binary, then run `vc-x1 st -sb`
```

`cx` is shorter to type, `cx install --release`, made by an alias in `~/.bashrc` or a script on the
`PATH`:

```bash
alias cx='cargo xtask'
```

```sh
#!/bin/sh
exec cargo xtask "$@"
```

`cargo xtask completions cx` prints the bash completion for `cargo xtask` and `cx`, installed once
by saving it and sourcing it from `~/.bashrc`:

```bash
cargo xtask completions cx > ~/.config/cargo-xtask-completion.bash
echo 'source ~/.config/cargo-xtask-completion.bash' >> ~/.bashrc
```

- Every build carries the jj change it was built from, so `vc-x1 -V` names it,
  `0.85.39-6+kmrqxyzwuvts`: the working copy's change when it holds edits, else its parent's. A
  commit keeps the working copy's change id, so committing rebuilds nothing, and the binary a
  validation tested before a commit is the one installed after it. A build made by plain `cargo`
  carries git's `HEAD` commit instead, marked `.unknown`.
- A profile is Cargo's own, `dev` and `release` built in, `dev` by default and `--release` for the
  release one. Each validation phase runs in the profiles `Cargo.toml` names, and a pass keeps the
  binary its tests ran.
- Install builds nothing: it copies the binary a validation kept, refusing when none of the
  working copy's change was kept, so what is installed is what was tested. The installed name is
  the binary's for `release` and `<binary>-<profile>` for any other, so a cycle's dev build sits
  beside the landed `vc-x1` and never replaces it, and the copy is renamed into place, so a running
  copy keeps the old code.
- [xtask/README.md](xtask/README.md) is the reference: every task, the phases, and the settings.
- `cargo install --path . --locked` works too, a plain release install without the commit.

`target/debug/vc-x1 -V` names the exact rung, since the version-of-record carries the cycle's
suffix (`0.85.6-1`), and the binary banners the name it was invoked as (`argv[0]`), so a copy or a
symlink self-reports truthfully.

vc-x1's own `validate`, `build`, `run`, and `install`, which ran the `.vc-config.md` tables of
those names, are deprecated since 0.85.25: each still runs, warning and naming its `cargo xtask`
task, and a later release refuses them
([Deprecated: the task commands](#deprecated-the-task-commands)).
Another Rust workspace gets the same tasks by `vc-x1 xtask copy` ([xtask](#xtask)).

vc-x1 links jj-lib and refuses to run when the installed `jj`'s version disagrees with it
(override per invocation with `--allow-jj-mismatch`, and see `vc-x1 version`).

## Usage

```
vc-x1 list [-r REVISION] [-n COMMITS]  # List commits in a jj repo
vc-x1 desc [-r REVISION] [-n COMMITS]  # Show full description of a commit
vc-x1 chid [-r REVISION] [-n COMMITS]  # Print changeID(s) for a revision
vc-x1 show [-r REVISION] [-n COMMITS]  # Show commit details and diff summary
vc-x1 status [-s SCOPE] [-R PATH]          # Working-copy status by scope, w|a|b|p, and the clean verdict (alias st)
vc-x1 lookup [-s S] FILE:LINE            # The other repo's window for a line in this one
vc-x1 agent-session FILE [OPTS]          # Display a session transcript as a conversation
vc-x1 check desc [OPTS]                   # Check commit descriptions' trailers
vc-x1 fix-desc [OPTS]                     # Fix commit descriptions (dry-run default)
vc-x1 check todo [--file F]               # Check todo-file entry numbering
vc-x1 fix-todo [--file F]                 # Renumber todo file (dry-run default)
vc-x1 check config [OPTS]                 # Check the config files against the schema
vc-x1 check anchors [OPTS]                # Check a markdown file's own links
vc-x1 check agent [OPTS]                  # Check the agent repo is published
vc-x1 config [OPTS]                       # Print the settable config keys
vc-x1 clone FROM [--name N] [OPTS]       # Clone a project, dual or with -s por plain
vc-x1 init T [OPTS]                        # Create a project, dual or with -s por plain
vc-x1 symlink [--target P] [OPTS]         # Create Claude Code project symlink
vc-x1 repo delete|rename|move ...         # Remove, rename, or move a workspace whole
vc-x1 sync [OPTS]                          # Fetch + sync a repo, or both, to its remote
vc-x1 squash-push [-s a] [--bookmark NAME]  # Squash @ into @-, advance a bookmark, push
vc-x1 commit --title T --body B            # Commit both working copies as a rung's pair
vc-x1 cycle plan start|commit, ladder|status|close|squash|land|push  # Run a cycle's stages
vc-x1 rung next|stop|commit|squash         # Start, leave, commit, or fold a fix into a rung
vc-x1 trailers update RANGE                # Rewrite a range's trailers to what is stamped today
vc-x1 squash [--title T --body B]          # Fold the working copies into the pair
vc-x1 merge TARGET FROM...                 # Add sources to a target's parents, keeping its change
vc-x1 bookmark create|move|rename|delete ...  # Make, move, rename, or delete a bookmark
vc-x1 push [BOOKMARK...] [-r REVSET]       # Send bookmarks to origin, or list what could be sent
vc-x1 version                              # Report vc-x1, agent-files, jj-lib, jj, and jj-data versions
vc-x1 agent-files version                  # Print the workspace's agent-files set version, bare
vc-x1 agent-files diff [--from A] [--to B]  # Name the set files that differ between two copies of the set
vc-x1 agent-files copy [--from S] [--to D]  # Make DST's set a copy of SRC's, uncommitted
vc-x1 agent-files size [--dir DIR]         # Count the set's lines, and slide the table that records them
vc-x1 xtask diff [--from S] [--to D]       # Name what a copy of xtask/ would change
vc-x1 xtask copy [--from S] [--to D]       # Copy xtask/ into a Rust workspace, or bring it up to date
vc-x1 --version                            # Print version, with the workspace's agent-files version
vc-x1 --help                           # Print help
```

### Flags mean the same everywhere

A word on the command line says what it is: a flag where its place could read two ways, a commit
beside a bookmark's name, as `push -r @-` beside `push feature`, and a positional where a command
acts on operands that read one way, `push <BOOKMARK>...`, `cycle land <TARGET>`, and `cycle close
[REV,...]`. The command line is
also what is reviewed before a write runs. The same names mean the same thing everywhere:

| Flag | Means |
|------|-------|
| `-s, --scope` | Which repos: `w\|work`, `a\|agent`, `b\|both`, or `p\|por` |
| `-R, --repo` | Where: a path in the workspace, or a plain repo |
| `-r, --revision` | A revision, as jj resolves it, `..` notation on the read commands |
| `-n, --commits` | How many commits a read command shows |
| `--bookmark` | A bookmark's name, the one to move or a new one to create |
| `--file`, `--dir` | A file or a directory a command reads |

A positional a command once took is kept hidden and refused, naming the flag that replaced it with
the value in place, so a stale doc or a habit is told its own fix:

```
$ vc-x1 list -s b @-
error: list: the positional is retired, a flag naming what the word is: `-r @-`
```

`init --por` and `clone --por` are refused the same way, naming `--scope por`.

### jj version gate

vc-x1 embeds jj-lib and writes the same repo data the installed `jj` reads, so every subcommand
refuses to run when the installed `jj`'s version differs from the embedded jj-lib's. The
`version` subcommand is the one exception: it reports the verdict instead of acting on it, and
withholds its `jj-data` lines on a mismatch. The rule and its rationale live in
[notes/jj-version-policy.md](notes/jj-version-policy.md).

**The `..` notation:** dots on the revision show which direction to list commits:

- `x..`: x at top, ancestors below (older commits)
- `..x`: descendants above (newer commits), x at bottom
- `..x..`: both directions, x in the middle

COMMITS is the total number of commits to show (x is always included). Without dots, `x` with a
count defaults to `x..` (ancestors). For `..x..`, the budget is split: ancestors get the extra on
odd counts.

```
vc-x1 list -r @              # just @ (1 commit)
vc-x1 list -r @.. -n 5       # @ + 4 ancestors (5 commits, @ at top)
vc-x1 list -r ..@ -n 3       # 2 descendants + @ (3 commits, @ at bottom)
vc-x1 list -r ..@.. -n 3     # 1 descendant, @, 1 ancestor (3 commits)
vc-x1 list -r ..@.. -n 4     # 1 descendant, @, 2 ancestors (4 commits)
```

### jj config and the new-file size limit

vc-x1 reads jj's config as `jj` does: the defaults, the user's (`~/.config/jj/config.toml`, or
`$JJ_CONFIG`), and the repo's own, which jj keeps under the user's config dir and `jj config set
--repo` writes.

A snapshot takes no new file over `snapshot.max-new-file-size`, 1 MiB by default. `jj` warns and
goes on without it, but in vc-x1 that is an error, at every subcommand that snapshots, push
included, before either repo commits, so nothing is committed without a word. The error
names each refused file and its size, and the fixes:

- add the file to `.gitignore`
- raise the limit for that repository only, `jj -R <repo> config set --repo
  snapshot.max-new-file-size <size>`
- in an agent-repo, whose files are its session transcripts, lift the limit there, `jj -R
  <agent-repo> config set --repo snapshot.max-new-file-size 0`, 0 meaning no limit

vc-x1 never sets the limit itself, since a repo's value overrides the one the user chose. A file
the limit refused stays out until one of these is done, and then the command is run again.

### What vc-x1 records in jj's op log

Every operation a vc-x1 command commits, in every repo it touches, carries one attribute, `args`,
the key jj itself keeps its command line in, so `jj op log` shows which program made each operation
and with what:

```
○  5b27bdf2dba6 @ default@ 1 minute ago, lasted 30 milliseconds
│  commit 53373a7ee89e3c3f5b5ef86de7d688f9731fae12
│  args: vc-x1-dev 0.85.16-2+c594f1c06ba1.dirty commit -s b --title 'feat: ...'
○  862268e5f481 wink@3900x default@ 48 minutes ago, lasted 25 milliseconds
│  snapshot working copy
│  args: jj diff --stat --no-pager
```

- The value is the banner's program and build, the change or commit it was built from, then the
  arguments.
- A commit's `--body` is left out, since the commit carries it, and its `--title` is kept. Any
  other value with a newline or over 100 characters is shown as its length, `<N chars>`.
- vc-x1 adds no view of its own: `jj op log` reads it, and `jj op restore` is the recovery by hand.

### Shell completion

vc-x1 provides tab completion for all subcommands and flags using claps
[unstable-dynamic](https://docs.rs/clap_complete/latest/clap_complete/env/struct.CompleteEnv.html)
only feature. It is a "simple" implementation and does not complete revsets, but an argument that
takes an existing bookmark completes its name: `push -b` and `-r`, the `bookmark` subcommands,
`commit --bookmark`, and the target of `cycle close` and `cycle land`. The names are the
work-repo's of the workspace the current directory is in, since a completion sees no `-s` or `-R`,
and a `push` value opening with `a#` completes the agent-repo's.

A new name, `bookmark create`'s and `rename`'s, completes the existing ones, since it is often one
of them edited, `push -b <NAME>=<REV>` completes the `<REV>` after the `=` from the same repo, and
`bookmark delete <NAME>@` completes `<NAME>@origin`, origin's bookmark alone, as does a revision
once an `@` is typed, the `<REV>` after `=` among them. bash cuts a word at
`=` and `@` before a completion runs, so vc-x1's bash registration passes the line up to the
cursor too, and vc-x1 completes the whole word, with nothing changed for any other command.

To enable it, add one of the following to your shell's startup file:

```bash
# bash (~/.bashrc)
source <(COMPLETE=bash vc-x1)

# zsh (~/.zshrc)
source <(COMPLETE=zsh vc-x1)

# fish (~/.config/fish/config.fish)
source (COMPLETE=fish vc-x1 | psub)
```

Completions are generated dynamically by the binary, so they stay in sync with the installed version
automatically.

### Revision and count

REVISION is `-r`/`--revision` and COMMITS is `-n`/`--commits`, with `..` on either side of the
revision opening that side to the count:

```
vc-x1 list -r x                # just x (1 commit)
vc-x1 list -r x -n 5           # x.. 5 -> x + 4 ancestors (5 commits)
vc-x1 list -r x.. -n 5         # same as above
vc-x1 list -r ..x -n 3         # 2 descendants + x (3 commits)
vc-x1 list -r ..x.. -n 3       # 1 descendant, x, 1 ancestor (3 commits)
vc-x1 list -r ..x.. -n 1       # just x (1 commit)
```

**Defaults:** with no arguments, REVISION is `@` and COMMITS is 1 (just the working copy).

The positionals these commands once took, `list x 5`, are refused, naming the flag form, `-r x -n
5`.

### Multi-repo queries

`-s`/`--scope` selects workspace sides by role keyword. `work` is the work repo, `agent` is the
`.claude` repo, `both` (or the spelled-out `work,agent`) is both. The workspace root is found by
walking up from cwd (the existing `find_workspace_root` rule).

```
vc-x1 chid -s work,bot          # both sides of the workspace
vc-x1 chid -s work              # just the work repo
vc-x1 chid -s agent             # just the bot repo
vc-x1 list -r @.. -n 3 -s work,bot  # works with chid / desc / list / show
```

`-R`/`--repo` takes a single path. Used alone it points at one jj repo (workspace lookup is
skipped), and combined with `-s` it overrides the workspace root for the role lookup:

```
vc-x1 chid -R .                  # single repo at .
vc-x1 chid -R .claude            # single repo at .claude
vc-x1 chid -R ../other -s work,bot   # both sides of ../other workspace
```

Defaults preserve prior behavior: no flag -> `[.]`, `-R foo` alone -> `[foo]`. When multiple repos
are resolved (any `-s` that names more than one role), output is labeled with bold `=== path ===`
headers by default. Control the label with `-l`/`--label` and `-L`/`--no-label`:

```
vc-x1 chid -s work,agent          # default label: === path ===
vc-x1 chid -s work,bot -l "---"   # custom label:  --- path ---
vc-x1 chid -s work,bot -L         # no label (raw output)
```

Examples:

```
$ vc-x1 chid -s work,bot
=== . ===
kwoyvposvsmv

=== .claude ===
zzpksklxyrnw

$ vc-x1 chid -s work,bot -L
kwoyvposvsmv
zzpksklxyrnw

$ vc-x1 list -r @.. -n 3 -s work,bot
=== . ===
kwoyvposvsmv eae175c3c1b5 (no description set)
pqxtxxpnsmot b0c46930a640 Reorganize notes (0.19.1)
ssokyszzwsxw eeb15bc6d839 Unify .. notation and CLI (0.19.0)

=== .claude ===
zzpksklxyrnw 2388185e42ee (no description set)
tzupykyyvnrp 81ce22e34d41 Reorganize notes (0.19.1)
slmkmroqtqtp 1c33ccaa567d Unify .. notation and CLI (0.19.0)

$ vc-x1 desc -r @- -s work,bot
=== . ===
pqxtxxpnsmot b0c46930a640 Reorganize notes: move older done items to done.md, update todos (0.19.1)

    Move completed items [1]-[13] and their references from todo.md to done.md.
    Replace completed jj-organization todo with new items.

    ochid: tzupykyyvnrp

=== .claude ===
tzupykyyvnrp 81ce22e34d41 Reorganize notes: move older done items to done.md, update todos (0.19.1)

    Session: reviewed and committed notes reorganization for 0.19.1.

    ochid: pqxtxxpnsmot

$ vc-x1 chid -s work,bot -l "---"
--- . ---
kwoyvposvsmv

--- .claude ---
zzpksklxyrnw
```

Most decoration strings work unquoted (`---`, `===`, `>>>`, `:::`, `+++`). Use single quotes for
strings containing shell metacharacters like `*`, `!`, `#`, `$`, or `~` (e.g. `-l '***'`). Double
quotes won't protect against `!` (bash history expansion).

With a single repo resolved, no label is printed, backward compatible with the no-flag default.
Multi-repo (`-s work,bot`) is supported for `chid`, `desc`, `list`, and `show`. `squash-push`
remains single-repo.

`-s` is keyword-only: `work`, `agent`, `work,agent`, `agent,work`. Path-based single-repo operation uses
`-R` (above).

### Write scopes

The write commands, and `status`, take `-s` as one of four scopes: `w|work` the work repo, `a|agent`
the agent repo, `b|both` the pair, and `p|por` a Plain Old Repo, one repo with no pair, the one
`-R` names. `-s` is optional, its default `b` when the command runs in either side of a dual
workspace and `p` anywhere else, a plain repo nested in a workspace's tree among them, so a default
never reaches past the repo it runs in, and the command says the scope it defaulted to. `merge` and
`bookmark`'s verbs default to `w` in a dual workspace, and `repo`'s commands take `b` alone. Each takes the scopes that make sense for it, refusing the others with
the reason.

Scopes: `w`=work, `a`=agent, `b`=both, `p`=por.

| Command | Scopes | Why the subset |
|---|---|---|
| `sync`, `squash`, `squash-push`, `push`, `status`, `bookmark` | `w a b p` | |
| `check desc` | `w a b` | a plain repo has no other repo to check its descriptions against |
| `commit` | `w a b p` | `a` refused with a REV, and on an agent `@` paired to a work commit |
| `cycle` | `w b p` | taken with `close`, `land`, and `push` and by no other stage, `w` refused with `land` and `push`, which could publish trailers naming agent commits left unpublished |
| `merge` | `w p` | the agent repo never holds a merge |
| `repo delete`, `rename`, `move` | `b` | each writes a dual workspace whole, `rename`'s side said by CURRENT, and a plain repo is read by vc-x1, not written; `-s` is hidden, one value telling the reader nothing |

The rule: a scope is valid when what it publishes names nothing it leaves unpublished. A commit made
by `commit -s b` carries an `ochid:` trailer naming its partner in the other repo, so publishing
one side of a pair alone can leave a trailer naming a commit origin does not have. The repo
commands act on the agent repo as a repo of its own and link nothing, so they take `a`. The cycle
commands, which make or publish a cycle's commits, refuse it or hem it in, since a cycle runs on
the work repo's bookmark and the agent repo has none.

### status

Working-copy status of the workspace's repos in one call, alias `st`, and the verdict At rest's
"clean" asks for. Each scoped repo prints under its label, `work` for the work repo and the agent
repo's directory name for the agent repo, in the shape `jj st` prints: the changed paths with
their letter (`M`, `A`, `D`, a rename showing as a `D` and an `A`), the `Working copy (@)` line,
and one `Parent commit (@-)` line per parent. One verdict line ends the output:

- `status: clean` when every scoped `@` is empty and has no description
- `status: dirty: <label> @ has changes, ...` naming each repo that is not, and why: `@ has
  changes` or `@ is described`, since an empty described `@` is an intent nothing has published

The scope is `-s`/`--scope`, the write commands' four, `w|work`, `a|agent`, `b|both`, or `p|por`,
`work` by default. `both` is the At rest check, both repos' `@` empty. `por` reports a plain repo
as itself, labeled `por`, resolved as the write commands resolve it, so it is refused on either
side of a workspace. Tab completion offers the four long names. The exit status is success either
way: the verdict is the line, not the code. The positional scope, `status both`, and the comma
forms `work,agent` and `agent,work` went in 0.85.7, so a scope reads the same on every command.

The workspace is `-R`/`--repo` when given, else found from the current directory. A plain jj repo
with no vc-x1 config answers for `work` as itself, and `agent` there is an error naming the
missing config. A plain repo nested inside a workspace's tree, a scratch repo under `tmp/`,
answers as itself too: the nearest jj repo wins unless it is one of the workspace's own sides, so
running from inside the agent repo still means the workspace.

```
vc-x1 status                    # the work repo, the default scope
vc-x1 st -s b                   # both repos and the At rest verdict
vc-x1 st -s a                   # the agent repo alone
vc-x1 st -s p -R ../scratch     # a plain repo, as itself
vc-x1 st -s b -R ../other       # ../other's workspace
```

```
work (/home/me/proj):
Working copy changes:
M TODO.md
Working copy  (@) : xxolwztqspnz 5e7322c164bb (no description set)
Parent commit (@-): plnxxqtpwqrs 48d678c8efb4 main | feat: the last landed cycle

.agent-session (/home/me/proj/.agent-session):
The working copy has no changes.
Working copy  (@) : kpuqynnomnxv 360bdc189b1c (empty) (no description set)
Parent commit (@-): vtkwkumoqlpx b424f97b1a2c main | feat: the last landed cycle

status: dirty: work @ has changes
```

### lookup

Show the lines in the other repo that a line in this one relates to. `vc-x1 lookup [-s SCOPE]
FILE:LINE` takes a line as an editor, a compiler, or grep prints it, places the file on one
side of the workspace, and resolves it to the window on the other side, work-to-transcript or
transcript-to-work. The requirements are in [What the lookup command
needs](notes/transcript-write.md#what-the-lookup-command-needs).

- `-s`/`--scope` is the side the line is on, `work` or `agent`. Omitted, it is inferred from the
  file's path. Named, a `FILE` that does not exist relative to the current directory is taken
  relative to that side's repo root, so a repo-relative path works from anywhere once the side is
  said. A named side the path disagrees with is an error, never a hint.
- `FILE:LINE` splits at its last colon, so a path holding a colon still parses, and the line must
  exist in the file on disk. The retired `--line` is refused naming the positional, and the older
  `SCOPE FILE:LINE` naming `-s`.
- The workspace is `-R`/`--repo` when given, else found from the file.
- `-r`/`--revision REV` reads the line from the file as of REV instead of from disk, for a line
  the working copy no longer holds, such as a cycle-record line the next opening deleted.

A work line prints the commit it arrived in, blamed at the working copy after a snapshot, and
that commit's partner by its `ochid:` trailer. When the line moved, the commit that first wrote
it and that commit's partner follow. A commit with no trailer prints its candidate partners, the
agent commits within `--tolerance` seconds of it, 60 by default, nearest first:

```
work TODO.md:21
    The first decision needs revising.
commit  kxpuoxoznwyn TODO.md:21 fix: the design note closing
written yuoqvtxvozko fix: the design note opening
partner vxkqvspultnv fix: the design note closing
written partner qxqzomnwkonk fix: the design note opening
```

An agent line, a session file's line, prints as the rendered transcript entry, then the agent
commit that appended it, blamed at the agent repo's working copy after a snapshot, and every work
commit that commit's `ochid:` trailers name, the work commits its push published. Each work
commit's diff is the window, printed as `FILE:START-END` regions with their removed and added
lines. When the line is a transcript write the window narrows to the files it wrote, one for a
`Write` or `Edit` and every changed file a `Bash` command names, and any other line is discussion
and takes the diff whole. A line not yet pushed says so:

```
agent 1d000000-0000-4000-8000-000000000002.jsonl:17
    1d000000-0000-4000-8000-000000000002.jsonl:17 2026-09-12 20:24:58Z tool Edit: .../dr-1/design.md
commit  upzpmzpyuqzo 1d000000-0000-4000-8000-000000000002.jsonl:17 fix: revise the first decision
partner ntuwppkqupwv fix: revise the first decision
write   design.md in ntuwppkqupwv
window  design.md:3-3
  - The first decision.
  + The first decision, revised and checked.
```

```
vc-x1 lookup TODO.md:53                   # the side inferred from the path
vc-x1 lookup -s agent --line e355f8b2.jsonl:1200  # repo-relative under the agent repo
vc-x1 lookup -s work --line TODO.md:53 -R ../proj # a workspace elsewhere
vc-x1 lookup TODO.md:11 -r main-          # the line as of a revision
```

### agent-files

The agent-files set is `AGENTS.md`, the files under `agent-data/`, and the project layer
`custom.md`, as [AGENTS.md](AGENTS.md#terminology) defines it. The group runs before the
workspace loads, so it answers in a plain repo too.

`diff` and `copy` take the set from the manifest of their `--from` side, its `file-set.toml`
([The file set](#the-file-set)): the verbatim entries, a directory's files at every depth, and
the optional ones with `-c`, each read at its own path on both sides. A starter is the
project's own and never compared or copied. A `--from` with no manifest is the built-in set
above, and one whose manifest does not parse is an error. Each says which list it read.

`agent-files version` prints the set version, the name of the `agent-data/agent-files-vX.Y.Z`
file with its prefix removed, bare, one per line when a bump left several, and fails outside a
workspace or in one without the file.

`agent-files diff [--from A] [--to B]` compares two copies of the set, one line per file, names only: `same`,
`differs`, `only in A`, or `only in B`, then `N of M differ`. It answers whether a re-sync is a
copy, and its exit status is non-zero when anything differs, as `diff`'s is. `custom.md` is
reported as the project layer and not compared unless `-c`/`--custom` compares it like the rest,
for a family whose project layers are meant to be identical, and `--no-custom` overrides a config
that says so.

`A` is `--from`, else the config's `agent-files.diff.dir`, else `family.template`, the config
values relative to the config file's directory. `B` is `--to`, else this workspace. So a bare
`diff` compares the payload against this workspace, `--from` alone compares that copy against
this workspace, and both compare any two copies from anywhere, no workspace needed. The header
line says where each came from, and a missing or non-directory operand is an error naming what to
set. The old `[A] [B]` positionals are refused, naming `--from` and `--to`.

`agent-files copy [--from SRC] [--to DST]` makes the set in `DST` a byte copy of the one in `SRC`: it copies
what differs or exists only in `SRC`, deletes what exists only in `DST` under `agent-data/`,
never touches `TODO.md`, and copies `custom.md` only with `-c`/`--custom`. The operands resolve
as `diff`'s do: `SRC` is `--from`, else `agent-files.copy.dir`, else `family.template`, and
`DST` is `--to`, else this workspace. So a bare `copy` re-syncs this workspace from the
payload, and both copy between any two directories, which is how a maintainer folds an
adopter's set into the payload. It prints its source and destination and each step first,
refuses a `DST` whose jj working copy already changes a set file, so the copy's changes are the
only ones there, and leaves the result uncommitted: `jj diff` there is the review, and the
commit is yours to make. A `DST` outside any jj repo gets no guard, and the run says so.

`agent-files size [--dir DIR]` counts the set's markdown, `AGENTS.md`, `custom.md`, and
`agent-data/*.md`, one line per file and a total. The version marker has no `.md` extension, so it
takes no row and no place in the file count, and being empty it would add nothing to the total
either. `agent-data/rationale.md` is counted: its number is shown in angle brackets and left out
of the total, being the rules' why rather than a rule, so a rule gaining a why does not read as
the set growing.

It then slides the per-file table in `notes/agent-files-size.md`, the one headed `| File |`: a new
leftmost column labelled by the set's version file goes in, the rightmost column goes out, and the
window keeps the width it had. A file new to the set takes its sorted slot with empty cells behind
it, one gone from the set keeps its remaining numbers until the window passes them, and the `total`
row stays last. It is dry-run by default, printing the table it would write, and `--no-dry-run`
applies it. `DIR` is `--dir`, else this workspace, `--file` names another notes file, and
`--label` names a column the version file cannot: write `--label=- v0.1.0` for a label opening on
a `-`. The `## Counts` table above is left alone, since its note is prose.

```
vc-x1 agent-files diff                             # the payload against this workspace
vc-x1 agent-files diff --from ../iiac-perf         # a peer's copy against this workspace
vc-x1 agent-files diff --from ../iiac-perf -c      # custom.md too
vc-x1 agent-files diff --from ../iiac-perf --to ../zc-ring-x1  # two peers, from anywhere
vc-x1 agent-files copy                             # re-sync this workspace from the payload
vc-x1 agent-files copy --from ../iiac-perf -c      # take a peer's set, custom.md included
vc-x1 agent-files copy --from ../iiac-perf --to ../vc-x1-template/work  # fold a peer's set into the payload
vc-x1 agent-files size                             # the count, and the slide it would make
vc-x1 agent-files size --no-dry-run                # slide the table
```

```
agent-files copy: from ../vc-x1-template/work (family.template) into /home/me/proj (this workspace)
copy   AGENTS.md
copy   agent-data/notes.md
delete agent-data/agent-files-v0.1.0
3 step(s) applied, left uncommitted for review
```

```
agent-files size: /home/me/proj (this workspace)
AGENTS.md                     384
custom.md                      12
agent-data/code.md             94
agent-data/rationale.md     <543>
agent-data/versioning.md      204
9 files, 1774 lines
notes/agent-files-size.md: column v0.2.6 in, column v0.2.3 out
| File | v0.2.6 | v0.2.5 | v0.2.4 |
|---|---:|---:|---:|
| AGENTS.md | 384 | 384 | 384 |
| total | 1774 | 1774 | 2315 |
re-run with --no-dry-run to apply
```

```
agent-files diff: ../vc-x1-template/work (family.template) against /home/me/proj (this workspace)
AGENTS.md                       differs
agent-data/agent-files-v0.1.0   only in /home/me/proj
agent-data/code.md              same
agent-data/notes.md             differs
custom.md                       project layer, not compared (-c compares it)
3 of 4 differ
```

### xtask

`vc-x1 xtask copy` puts a project's `xtask/`, its `cargo xtask` tasks, into a Rust workspace or
brings it up to date, as `agent-files copy` does the set, and `xtask diff` names what a copy would
change, exiting non-zero when that is anything. The source is `--from DIR`, a directory holding
`xtask/`, else `[xtask] dir`, and the target `--to DIR`, else this workspace.

```bash
vc-x1 xtask diff --from ../vc-x1           # what a copy would change here
vc-x1 xtask copy --from ../vc-x1 --dry-run # the plan, nothing written
vc-x1 xtask copy --from ../vc-x1           # copy, wire, and leave it uncommitted
```

- The workspace's own files are edited in place, each keeping its comments and layout: `xtask`
  added to the root `Cargo.toml`'s `[workspace] members`, a single package becoming a workspace
  of it and xtask, and the `cargo xtask` alias added to `.cargo/config.toml`. A directory with no
  `Cargo.toml`, a repo fresh from `vc-x1 init`, gets a workspace of xtask alone with a version for
  `bump`, and `.gitignore` gains `/target` when nothing ignores it.
- xtask's own version, `xtask/Cargo.toml`'s, decides: a newer source replaces the copy, deletions
  included, an older one is refused, and files that differ at the same version are a local
  change, refused, `--force` taking either.
- A project's own tasks are declared, not written into `xtask/`: a name and its commands in
  `Cargo.toml`'s `[workspace.metadata.xtask.tasks]`, `docs = [["cargo", "doc", "--no-deps"]]` run
  as `cargo xtask docs`, so `xtask/` stays a copy a newer one replaces.
- A specific version is a source tree at its commit, given as `--from`: `jj -R SRC workspace add
  -r REV DIR`, or `git -C SRC archive REV xtask | tar -x -C DIR`.
- A working copy that already changes `xtask/` is refused, so the copy's changes are the only ones
  there, and nothing is committed.

### agent-session

Display a Claude Code session transcript (`.claude/<uuid>.jsonl`) as a readable conversation. The
transcript format is undocumented and evolves, so parsing is tolerant: unknown entry types are
skipped and counted, and malformed lines (e.g. a live session's truncated last line) warn to
stderr and never
fail the run. `vc-x1 agent-session FILE` names the transcript as a positional, and the retired
`--file` is refused naming it.

For what the transcript format looks like (entries, entry types, the `.`/`[]` field notation) and an
example that walks a small sample through these commands, see
[notes/transcript-format.md](notes/transcript-format.md).

Output is composed of eight **items**, each independently toggleable:

| Item | Emits | Default |
|------|-------|---------|
| `summary` | trailing stats line (shown / hidden / skipped counts) | on |
| `headers` | `=== role 2026-07-17 04:17:09Z ===` turn headers (UTC) | on |
| `user` | typed user prompts | on |
| `assistant` | assistant reply text | on |
| `tool` | `[tool] Name: gist` call one-liners | on |
| `thinking` | `[thinking]` blocks | off |
| `results` | `[result]` / `[result:error]` lines (capped by `--result-lines`) | off |
| `meta` | meta user lines, `--- system ... ---` lines, sidechain entries | off |

Toggle with `--<item>` / `--no-<item>` (last one wins). `--all` / `--none` reset the base (every
item on / off) and then per-item flags adjust (`--no-all` and `--no-none` are aliases of `--none`
and `--all`). Bookkeeping line types (file-history snapshots, progress markers, ...) are never
rendered, and they're counted in the summary as "skipped".

Default items resolve git-style, most specific wins:

1. CLI `--<item>` / `--no-<item>` flags
2. the work side's `.vc-config.md`: `[agent-session].items`
3. user `~/.config/vc-x1/config.toml`: `[agent-session].items`
4. built-in: `headers,user,assistant,tool,summary`

```toml
# In ~/.config/vc-x1/config.toml (all your workspaces) or
# <workspace>/.vc-config.md (this workspace, committed):
[agent-session]
items = "headers,user,assistant,tool,summary"
```

```
# Default conversation view
vc-x1 agent-session .claude/<uuid>.jsonl

# Everything: thinking, tool results, meta/system too
vc-x1 agent-session --all F

# Prompts only: what was asked, nothing else
vc-x1 agent-session --none --user F

# Default view minus tool calls and headers
vc-x1 agent-session --no-tool --no-headers F

# Slices by source JSONL line (same unit in every view)
vc-x1 agent-session --lines 40 F      # first 40 source lines
vc-x1 agent-session --lines -15 F     # last 15 source lines
vc-x1 agent-session --lines 100,20 F  # 20 lines from Index 100
vc-x1 agent-session --lines 100,-20 F # 20 lines ending at Index 100
vc-x1 agent-session --lines 0 F       # stats summary only
```

| Flag | Description |
|------|-------------|
| `--<item>` / `--no-<item>` | Add / remove one of the eight items (last one wins) |
| `--all` / `--none` | Base: every item on / off (aliases `--no-none` / `--no-all`) |
| `--lines SPEC` | Slice by source JSONL line, 0-based Index (`N` first, `-N` last, `I,C` from I, `I,-C` ending at I, `0` = summary only), the same unit in every view |
| `--result-lines N` | Max lines shown per tool result [default: 10], `0` = unlimited. Resolves CLI > the work side's `.vc-config.md` `[agent-session].result-lines` > user config > built-in, same as `[agent-session].items` |

Cut points show an `... (N source lines skipped)` marker, and a sliced run's summary ends with
`--lines selected K of M source lines`, and its stats describe only the slice. Timestamps are
shown as UTC (`Z`) exactly when the source timestamp carries it, observed always, but the format is
undocumented, so anything else would pass through verbatim.

**Alternate views.** The transcript format is undocumented and evolves, so agent-session doubles as a
schema explorer. The parser keeps every field Anthropic writes while the typed layer consumes a
known subset, and the difference is the unexplored surface:

| Flag | View |
|------|------|
| `--fields` | Field inventory, grouped by each line's `type`: every field observed (e.g. `message.content[].type`, with `.` for nesting and `[]` for array elements) with its count, value kinds, and short samples |
| `--unknown` | Like `--fields`, but only fields the typed layer does not consume: the unmodeled / new surface |
| `--raw` | Pretty-printed source lines (unparseable lines pass through verbatim), no summary or markers |
| `--per-line` | With `--fields`/`--unknown` (implies `--fields`): one fields section per source line instead of aggregating |
| `--col-width N` | First column width in these views [default: 68], and longer field names overflow. Resolves CLI > the work side's `.vc-config.md` `[agent-session].col-width` > user config > built-in, same as `[agent-session].items` |

The default 68 aligns the type column for ~99% of observed field names, and only a tail of
`snapshot.trackedFileBackups.<absolute path>.*` keys, whose embedded absolute paths can be
arbitrarily long, overflow.

`--lines` uses the same source-line unit here, e.g. `--fields --lines 0,1` inventories just the
first line. `--fields`/`--unknown` ignore item flags, and `--raw` conflicts with them.

```
# What does this format actually contain today?
vc-x1 agent-session --fields F

# What don't we model yet / what did Anthropic add?
vc-x1 agent-session --unknown F

# Inspect one entry in full (source line 42)
vc-x1 agent-session --raw --lines 42,1 F

# Walk a region line by line, fields-table style
vc-x1 agent-session --per-line --lines 40,5 F
```

### check

`vc-x1 check <config|todo|desc|anchors|agent>`, each a read-only check of the workspace that exits
non-zero on a finding: its config files, a todo file's numbering, the commit descriptions'
trailers, a markdown file's own links, and the agent repo's at-rest state. `vc-x1 check -h` lists
them, and each has its own help. They were `validate-config`, `validate-todo`, `validate-desc`,
`validate-anchors`, and `validate-agent` before 0.85.25, names that still run, deprecated, each
warning with its new name, and that a later release refuses. The work's validation, its formatter,
lints, and tests, is the project's own task ([Build and install](#build-and-install)).

### check desc

Read-only scan of commit descriptions against the other repo. `-s`, `b` by default in a dual
workspace, says whose commits are checked: `w` the work repo's against the agent repo, `a` the reverse, `b` both
directions, one table per side under its label. `-R` is optional and says where, a path anywhere in
the workspace, the cwd without it. `-s p` is refused, a plain repo having no other repo. The other
repo is the workspace's other side, or `--other-repo` for one side. Reports status per commit:
`ok` (valid ochid), `lost` (ochid: lost), `none` (ochid: none), `err` (issues found), or `miss`
(no ochid trailer).

Every `ochid` on a commit is checked, in any form. An `orepo` is checked too, offline, from the two
repos and what they know of their remotes, and one naming the wrong repo is an `err` that [`trailers
update`](#trailers) repairs: it must name the other repo's `origin`. A work commit whose agent
partner is committed but not yet on a remote is a `note`, not an error, since that is normal before
a push. An older commit's `ocid` and `pcid` lines are not checked at all, since they name SHAs a
squash may change and the `ochid` is the link.

A commit with no `orepo` passes, an older or `--no-url-trailer` commit having none. It does not fetch
the URLs, so a private repo's link is not told apart from a broken one.

```
# Both directions, all ancestors of @ on each side
vc-x1 check desc -s b @..

# The work repo's commits against an explicit other repo
vc-x1 check desc -s w --other-repo .claude @..

# The agent repo's commits, a specific range
vc-x1 check desc -s a -r @.. -n 20
```

Use `--help` for the full status label legend.

### fix-desc

Fix commit descriptions against the other repo. Default is dry-run, so use `--no-dry-run` to write
changes. Reads other repo from `.vc-config.md` by default.

```
# Dry-run: show what would be fixed
vc-x1 fix-desc -r @..

# Actually fix
vc-x1 fix-desc -r @.. --no-dry-run

# Add missing ochid trailers by matching title
vc-x1 fix-desc -r @.. --add-missing

# Limit fixes
vc-x1 fix-desc -r @.. --no-dry-run -m 3

# Use a fallback for IDs not found in other repo
vc-x1 fix-desc -r @.. --fallback /.claude/lost
```

| Flag | Description |
|------|-------------|
| `--other-repo <PATH>` | Override other repo from .vc-config.md |
| `--no-dry-run` | Write fixes [default: dry-run] |
| `--add-missing` | Infer and add ochid for commits without one |
| `-m, --max-fixes <N>` | Stop fixing after N commits changed [default: all] |
| `--fallback <VALUE>` | Replacement for IDs not found in other repo |
| `--id-len <N>` | Expected changeID length [default: 12] |
| `--title <TEXT>` | Replace commit title at the same time |

Use `--help` for the full status label legend.

### check todo

Check that the `## Todo` and `## Bugs` sections of a todo file are numbered `1..N` in document
order, with continuation-line indent matching each entry's number-prefix width. Read-only, and exits
non-zero if any entry needs fixing.

```
# Check TODO.md (the default)
vc-x1 check todo

# Check a specific file
vc-x1 check todo --file path/to/todo.md
```

Each flagged entry prints its corrected first line and a `[line: ...]` tag: the entry's line number
and what is off (`was N`, `indent A -> B`). Use `fix-todo` to apply the fixes.

### fix-todo

Renumber a todo file's `## Todo` and `## Bugs` sections to `1..N` and normalize each entry's
continuation-line indent. Dry-run by default, printing each changed entry's corrected line so the
output is the result, and `--no-dry-run` writes the file in place.

```
# Dry-run: print the corrected lines
vc-x1 fix-todo

# Renumber the file in place
vc-x1 fix-todo --no-dry-run

# Operate on a specific file
vc-x1 fix-todo --file path/to/todo.md
```

| Flag | Description |
|------|-------------|
| `--no-dry-run` | Write the renumbered file in place [default: dry-run] |

### check anchors

Check a markdown record's own links, so a dead anchor is found by a command rather than by a
reader. Three checks, all within one file:

- every `](#slug)` link and `[N]: #slug` definition resolves to a heading in the same file
- every `[[N]]` citation has an `[N]:` definition, and every definition is cited, counting the
  `[text][N]` reference-link form a ladder rung uses for its own subsection
- no two headings slug to the same anchor, which markdown resolves silently, so every link to it
  reaches the first heading

Cross-file targets (`](other.md#slug)`) are counted but not resolved, since resolving one means
slugging another file. Read-only, and exits non-zero when anything is found.

Beside the checks a style count, never a failure: a link whose text began on an earlier line, a
`](` or `][` with no `[` of its own before it, which a search for the link's text misses. The rule
it counts is [Line widths](./agent-data/prose.md#line-widths)', a style to strive for, so the
summary says how many and `-v` names each.

```
# Every markdown record in the workspace
vc-x1 check anchors

# Specific files, which is also how the frozen history is checked,
# since notes/chores/ and notes/done.md are out of the default set
vc-x1 check anchors --file TODO.md --file notes/bugs.md

# -v adds per-file counts and each link that spans a line, -vv a
# line per site (every link with how it resolved, every heading
# with the slug it produced)
vc-x1 -vv check anchors TODO.md
```

The summary counts links rather than files, so a pass says how much it covered and the cross-file
tally names what it did not:

```
check anchors: 40 files, 220 link(s) checked, 8 failed, 220 cross-file skipped, 511 heading(s)
```

A failing target names the nearest heading in the file when one is close enough to be worth
naming, so the fix usually does not need the file opened.

The slug algorithm is the one [notes.md](./agent-data/notes.md#markdown-anchor-links) documents:
lowercase, drop every character that is not alphanumeric, a hyphen, or an underscore, and map each
remaining space to one hyphen. Adjacent spaces are not collapsed, so `a + b` becomes `a--b` while
`a: b` becomes `a-b`.

### check agent

Check the agent repo is in its expected at-rest state: `main` matching `main@origin`, with its remote
refs tracked. At rest the two always match, because the bookmark only moves inside a `push` /
`squash-push` run, which publishes it in the same invocation, so a mismatch means an earlier publish
was lost. Read-only and cheap (two `jj` lookups, no build steps), and exits non-zero on any
finding and fixes nothing. Resolve with `vc-x1 squash-push -s a`.

```
# Check ./.claude (run from the project root)
vc-x1 check agent

# Explicit bot-repo path
vc-x1 check agent -R path/to/.claude
```

| Flag | Description |
|------|-------------|
| `-R, --repo <PATH>` | Path to the bot repo [default: .claude] |

`vc-x1 squash-push` reports the condition and proceeds, since publishing is its job. `vc-x1 push` no
longer checks it: a bot repo that hasn't been squash-pushed yet isn't a broken state, and the next
push publishes it anyway.

### Deprecated: the task commands

`validate`, `build`, `run`, and `install` ran the work's tasks from `.vc-config.md`'s `[validate]`,
`[build]`, `[install]`, and `[profile.*]` tables. The tasks are the project's own since 0.85.25,
`cargo xtask <task>` in a Rust workspace with xtask, else what its
[CONTRIBUTING.md](CONTRIBUTING.md#tasks) names. Each command still runs, hidden from `vc-x1 -h`,
and warns first:

```text
warn: Deprecated `vc-x1 build`: use `cargo xtask build` or `cx build` instead
```

`vc-x1 check config` warns once for each of the four tables a config still holds, never failing on
it, and a later release refuses the commands and the tables, once every member of the family has
moved ([Workspace config tables](#workspace-config-tables)).

### config

Print the settable config keys for a target config file as an annotated, commented schema: for each
key its description, the command/context it's `used by`, its default (or a value marked `# example`
when there is no default), a `reference` url pointing at that key's documentation, and a commented
assignment line ready to paste in. The schema is generated at build time from the `vc-config.md`
prototype at the repo root (see
[vc-config.md (the schema prototype)](#vc-configmd-the-schema-prototype)), so it can't drift
from what the code actually reads.

- `[TARGET]`: `work`, `agent`, `work,agent` (default), or an explicit config-file path.
  - a keyword resolves against the surrounding workspace's config files and filters to that
    side's keys: `agent` prints the `[agent-session]` and `[repos]` keys the agent repo's config
    may hold, `work` adds `[family]` and `[xtask]`, and `work,agent` prints both sides, one
    block each, under a header naming the file it resolved to
  - anything else is taken as a path to a config file. A path carries no side information, so
    in print mode it gets the whole schema for every home (the user-tier keys included) with the
    path as a label, and the file is not opened. The user config (`~/.config/vc-x1/config.toml`)
    has no keyword and is reached only this way
  - the old `bot` keywords are rejected with the `agent` spelling as the fix-it (0.80.0)

Checking a config file against the schema is [`check config`](#check-config), a separate
subcommand since 0.80.6. `config` prints, `check config` checks, and the two take the same
`[TARGET]`.

A short sample of the printed schema (workspace home):

```
[agent-session]
# agent-session.col-width: Default --col-width: first-column width in the --fields / --unknown /
#   --per-line views
#   used by: agent-session --col-width
#   default: 68
#   reference: https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#agent-sessioncol-width
# col-width = 68

[repos]
# repos.work: The work repo's path, relative to this config file's directory ("." in the work repo,
#   ".." in the bot repo); the entry resolving to the config's own directory names the side
#   used by: find_workspace_root, side detection (structural; written by init)
#   default: (required; role-specific, see init)
#   reference: https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#reposwork
work = "."   # example
```

A key with no default (`default.account`, in the user home) instead renders a commented example
value:

```
# default.account: Account profile (an [account.<name>] section) to use when --account is absent
#   used by: --account (init and account-aware commands)
#   default: (none)
#   reference: https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#defaultaccount
# account = "work"   # example
```

```
# Print the workspace-settable keys, both sides
vc-x1 config

# Print only the work side's keys
vc-x1 config -s work

# Print the whole schema for one file (the user config has no
# keyword, reach it by path)
vc-x1 config --file ~/.config/vc-x1/config.toml

# Check a config file: see check config
vc-x1 check config
```

| Flag | Description |
|------|-------------|
| `-s, --scope <SCOPE>` | The side whose config: `work`, `agent`, or `work,agent` [default: work,agent] |
| `--file <PATH>` | A config file by path, the user config's one spelling, exclusive with `-s` |

The old `[TARGET]` positional is refused, naming `-s` for a side keyword and `--file` for a path.
`check config` takes the same two flags.

### check config

Check the workspace's config files. `config` prints the schema, and this checks a file against it,
which is why the two are separate subcommands. Four checks:

- every key is one `vc-config.md` declares for that side, so a typo, a key in the wrong section,
  or an unknown key is a finding, and a `str-list` key holding a plain string is one too
- the legacy `[workspace]` schema is rejected with a fix-it, and a dual workspace's two `[repos]`
  registries must resolve to the same pair
- the file's own `[[N]]` references and `#anchor` links resolve, and a `vc-config.md#<anchor>` link
  names a real key section. That last one is a schema lookup rather than a crawl of the other file,
  since build.rs derives those anchors from the key paths
- a side's config carries `repos.work`, the one key every instance config has. Not required of a
  path target, which carries no side information and may name the user config

```
# Both sides of the surrounding workspace
vc-x1 check config

# One side, or one explicit file
vc-x1 check config -s work
vc-x1 check config --file ../other/.vc-config.md

# -v adds per-file counts, -vv a line per site (every key, every
# link, every required key, with how each resolved)
vc-x1 -vv check config
```

The summary counts what was checked, so a pass says how much it covered rather than only that it
passed:

```
check config: 2 file(s), 9 key(s) and 18 link(s) checked, 2 required key(s), 0 problem(s) found
```

This is an opt-in strict check, since a normal config load ignores unknown keys for
forward-compatibility. A missing file is reported and skipped rather than failed, for a keyword
side the workspace lacks and, today, for a path as well, so a mistyped path checks clean (a Todo
tightens this). Was `config --validate` before 0.80.6, which now errors with this spelling as the
fix-it.

### vc-config.md (the schema prototype)

[vc-config.md](vc-config.md) at the repo root (no leading dot) is the single source of truth for
the settable-key schema above, and at the same time its long-form documentation. It is not a
config file: one `##` section per settable key holds that key's prose and, in a `toml` fence,
that key's metadata, and build.rs parses the file and generates the schema table plus the
built-in default constants the binary compiles against. One file drives every surface:

- the `config` subcommand's printed schema (above)
- the commented blocks `init` writes into a new workspace's instance config
- the built-in defaults themselves (e.g. `agent-session --col-width`'s 68), consumed from the
  generated constants, so behavior cannot disagree with documentation
- each key's `reference:` url, so a reader of any generated config can click through to that
  key's own section
- [vc-config-model.md](vc-config-model.md), a model config file carrying every table a workspace
  may hold with each key's default or a typical value. Generated rather than maintained, so
  "carries every key" holds by construction, and a test fails when the committed copy falls
  behind the schema

The file is read in the same format as an instance config: the `toml` fences, concatenated in
document order, form the TOML, and build.rs shares the filter (`src/md_fence.rs`) with the
loader. Prose between fences is documentation and never reaches a parser.

References are derived, not written: build.rs joins the single `[vc-config] reference-base` (the
bare repo url) with `/blob/HEAD/vc-config.md#` and each key's heading anchor, so links follow the
repo's default branch and no branch name is baked in, and the test suite fails if a key has no
matching heading. A per-key `reference` entry overrides the derivation for the odd key documented
elsewhere. A fork customizes both in one place: point `reference-base` at your repo and edit your
own copy of the file.

Editing the prototype is a source change like any other: edit, `cargo build`, and the change is live
(build.rs re-runs whenever the file changes). A malformed prototype, an unknown metadata entry, a
missing `doc`, a non-integer `usize` default, or a duplicate key path fails the build with a message
naming the offending table. A key's section looks like:

````markdown
## agent-session.col-width

First-column width in `agent-session`'s field-inventory views: `--fields`, `--unknown`, and
`--per-line`. The conversation view never consults it.

```toml
[agent-session.col-width]
homes = ["user", "workspace-code", "workspace-agent"]
kind = "usize"
doc = "Default --col-width: first-column width in the --fields / --unknown / --per-line views"
used-by = "agent-session --col-width"
default = 68
```
````

### Workspace config tables

A work-side `.vc-config.md` holds these tables, each optional but `[repos]`:

- `[repos]`: the two repos' local paths, written by `init`. The one table the agent repo's config
  carries too.
- `[remote]` (0.84.12): remote names rather than paths. Its one key, `agent-repo`, is the
  agent-repo's name on its remote, which `clone` reads before there is an agent-repo to ask.
  - Only the last URL segment is recorded. The owner and the host come from the work repo's own
    remote, so the two repos are siblings in one namespace.
  - An absent key means a name derived from `repos.agent`'s last component: a dot-led one is
    appended to the work repo's name (`.claude` gives `<name>.claude`), any other is used whole.
- `[family]` (0.80.0): the agent-file family this repo belongs to, which was prose in the project
  layer before.
- `[validate]` (0.80.0), `[build]` and `[install]` (0.85.7), and `[profile.<name>]` (0.85.15): the
  work's validation, build, and install, which vc-x1's `validate`, `build`, `run`, and `install`
  ran. Deprecated since 0.85.25, the tasks being the project's own `cargo xtask`: `check config`
  warns once for each table a config holds, never failing on it, and a later release refuses them
  ([Deprecated: the task commands](#deprecated-the-task-commands)).
- `[agent-files.diff]` and `[agent-files.copy]` (0.83.0): the defaults for the `agent-files`
  commands' `DIR` operand and `--custom` choice.
- `[xtask]` (0.85.25): `dir`, the default `--from` for `xtask copy` and `diff` ([xtask](#xtask)).

All but `[repos]` are work side only: `check config` reports them unknown in the agent repo's
config.

````markdown
```toml
[repos]
work = "."
agent = ".claude"                 # the agent repo's directory, relative to this file
```

```toml
[remote]
agent-repo = "vc-x1.claude"       # the agent repo's name on its remote
```

```toml
[family]
member = "vc-x1"                  # this repo's name in the family, and its messages record
template = "../vc-x1-template/work"  # the payload directory holding the pinned agent-files
messages = "../vc-x1-messages"    # the family's notification repo
```

```toml
[agent-files.diff]
dir = "../iiac-perf"              # default DIR for agent-files diff, else family.template
custom = true                     # compare custom.md too, as -c/--custom would

[agent-files.copy]
dir = "../vc-x1-template/work"    # default DIR for agent-files copy, else family.template
custom = false                    # never copy custom.md unless -c/--custom
```

```toml
[xtask]
dir = "../vc-x1"                  # default --from for xtask copy and diff
```
````

The `custom` keys are `bool` keys, a bare `true` or `false`: `check config` reports a quoted
or other value as a finding by shape, and the commands refuse a config that holds one. A `dir`
is relative to the config file's directory, and absent, the command falls back to
`family.template`. The flags win over the table for one run: `-c`/`--custom` turns custom.md
on, `--no-custom` turns it off, and a `DIR` operand replaces `dir`.

`check config` checks the tables' keys and shapes, and `config -s work` prints the schema with
every key's example:

```
vc-x1 check config                              # both sides
vc-x1 check config -s work                      # the work side only
vc-x1 check config -s agent                     # the agent side only
vc-x1 check config --file .claude/.vc-config.md # a specific file, checked against every home
vc-x1 config -s work                    # the work side's schema, [family], [agent-files.*], [xtask]
vc-x1 config -s agent                   # the agent side's schema
vc-x1 config --file .claude/.vc-config.md # the whole schema, labelled with the path
```

### clone

Clone an existing project, a dual workspace or, with `-s por`, a plain repo. It clones the work
repo, initializes `jj` in it, reads the work repo's `.vc-config.md` for where the agent repo goes
and what its remote calls it, clones that beside the work repo's remote, and creates the Claude
Code symlink.

```
# Clone using a full URL
vc-x1 clone git@github.com:owner/my-project.git
vc-x1 clone https://github.com/owner/my-project

# A slashed source with no path prefix (`owner/my-project`) is
# refused: it reads equally as a path and as the retired owner/name
# shorthand.

# Clone with a custom directory name
vc-x1 clone https://github.com/owner/my-project --name my-local-name

# A plain repo, no agent repo
vc-x1 clone https://github.com/owner/my-project -s por

# Preview without executing
vc-x1 clone https://github.com/owner/my-project --dry-run
```

| Flag | Description |
|------|-------------|
| `<FROM>` | The source to clone, a URL or a path, required |
| `--name <NAME>` | Destination directory name in the current directory [default: derived from FROM] |
| `-s, --scope <SCOPE>` | `both`, a dual workspace, or `por`, a plain repo [default: both] |
| `--dry-run` | Show what would be done without executing |
| `-v, --verbose` | Verbose output |

The retired `--from` is refused naming the positional FROM, the older `FROM NAME` naming `--name`,
and `--por` naming `--scope por`. Requires `jj` to be installed.

### init

Create a new project, a dual workspace by default: a work repo with its agent repo nested inside
it, at `.agent-session` unless `--agent-dir` names another directory. Both repos are initialized
with `git` and `jj`, configured with `.vc-config.md`, and pushed to GitHub. The work repo ignores
the agent repo's directory, and its config records where the agent repo is and what its remote
calls it, so `vc-x1 clone` fetches both. `-s por` creates a plain single repo instead, and a URL
target needs no user config, the way to a plain repo with none:

```
vc-x1 init git@github.com:owner/my-project.git -s por
```

The agent repo's remote name is the work repo's name plus `.agent-session`, beside the work repo
under the same owner:

- `--agent-suffix` replaces the suffix, and must begin with `.` or `-`.
- `--agent-repo` gives the whole name instead, and the two conflict.
- The directory and the remote name are chosen separately, so `--agent-dir` changes neither name.
- A workspace created before 0.84.12 records no remote name, which reads as `.claude`, the suffix
  init used then.

```
# Create public project in current directory (GitHub via gh)
vc-x1 init my-project

# A URL or a path target. A slashed target with no path prefix
# (`myorg/my-project`) is refused: it reads equally as a path and
# as the retired owner/name shorthand.
vc-x1 init https://github.com/myorg/my-project
vc-x1 init ~/projects/my-project
vc-x1 init ./sub/dir/my-project

# Create private repos
vc-x1 init my-project --private

# Local bare remotes instead of GitHub (offline; used by fixtures)
vc-x1 init my-project --repo local=/path/to/parent

# A throwaway test repo: the workspace at the target, its bare remotes in
# remotes/wt4.git and remotes/wt4.agent-session.git, and nothing leaves this machine
vc-x1 init ./wt4 --test-repo ./remotes

# Preview without executing
vc-x1 init my-project --dry-run

# Convert an existing plain directory into a dual workspace
vc-x1 init . --adopt

# Rehearse converting an existing repo, a clone or `cargo new`'s: its remotes in
# remotes/, the old origin kept as `upstream`, and nothing leaves this machine
vc-x1 init ./t1 --test-repo ./remotes --adopt --upstream

# Name the agent repo's directory and its remote
vc-x1 init my-project --agent-dir .sessions --agent-suffix -sessions
vc-x1 init my-project --agent-repo my-project.claude
```

| Flag | Description |
|------|-------------|
| `<TARGET>` | What to create: a URL, a path, or a bare NAME, the one positional, required |
| `--test-repo <REMOTES>` | Make the target a throwaway test repo, its remotes `<name>.git` and `<name>.agent-session.git` in REMOTES, so test repos share it |
| `--name <NAME>` | Repo directory name override (URL form only) |
| `--account <NAME>` | Pick `[account.<a>]` from user config |
| `--repo <CAT[=VAL]>` | Repo target, e.g. `local=<PARENT>` for local bare remotes |
| `-s, --scope <SCOPE>` | `both`, a dual workspace, or `por`, a plain single repo (no agent repo) [default: both] |
| `--adopt` | Convert an existing TARGET into a dual workspace (see below) |
| `--upstream [NAME]` | With `--test-repo` and `--adopt`, keep the old `origin` as NAME [default: upstream], removed otherwise |
| `--no-url-trailer` | Stamp `ochid:` alone, with no `orepo:` line |
| `--agent-dir <DIR>` | The agent repo's directory, one name [default: .agent-session] |
| `--agent-repo <NAME>` | The agent repo's whole remote name |
| `--agent-suffix <SUFFIX>` | The work repo's name plus this names the agent repo [default: .agent-session] |
| `--private` | Create private GitHub repos [default: public] |
| `--dry-run` | Show what would be done without executing |
| `--push-retries <N>` | Max push retries after repo creation [default: 5] |
| `--push-retry-delay <N>` | Seconds between push retries [default: 3] |
| `--config <none\|PATH>` | Override the canned config write, under the name the source's carrier calls for |
| `--from <SOURCE>` | Copy the file set of SOURCE, a directory, into the work repo before its first commit ([The file set](#the-file-set)) |
| `--file-set <PATH>` | The manifest `--from` copies by [default: SOURCE/file-set.toml] |
| `-c, --custom` | With `--from`, copy the set's optional files too, SOURCE's own `custom.md` for one |

init makes a bare workspace, the repos with only `.vc-config.md` and `.gitignore` in them, and the
work repo with the cycle-record's `TODO.md` and `zTOC.md` too, each a skeleton of the headings a
cycle's record is written into, so a first Todo can be written and [`cycle plan start`](#cycle) run with
no file made by hand. A record file an adopted directory or repo has is kept. What else goes in the
workspace is a file set's, copied by `--from`. `--use-template`, which copied template directories
in, is gone.

#### The file set

A file set is the files a project carries for a new workspace to start from, and its manifest,
`file-set.toml` at its root, is the one list of them. `init <TARGET> --from <SOURCE>` copies the
set of SOURCE, as its working copy holds it, into the work repo, as a step of its own after the
config and before the first commit, so the set is in that commit:

```toml
gitignore = ["/tmp", "/tmp-durable", "/custom.md"]

[[file]]
path = "AGENTS.md"
kind = "verbatim"

[[file]]
path = "agent-data/"
kind = "verbatim"

[[file]]
path = "CONTRIBUTING.md"
kind = "starter"
from = "scripts/vc-dr-apply-base/work/CONTRIBUTING.md"

[[file]]
path = "custom.md"
kind = "optional"
```

- `path` is where the entry is written, a file or a directory, a directory standing for every
  file beneath it at any depth.
- `kind` is what a copy does with it:
  - `verbatim` is written, replacing a different file there.
  - `starter` is written only when no file is there, `{name}` filled with the project's name, so
    its shape is the set's and its content the project's. `TODO.md` and `zTOC.md` are init's own,
    written first, so a starter of those names is kept out.
  - `optional` is left out, and with `-c`/`--custom` SOURCE's own file is written as it is, only
    when no file is there.
- `from` is where the entry's text is read in the set when that is not `path`, a starter's
  template.
- `gitignore` is the lines the work repo's `.gitignore` is given where it lacks them, so
  `custom.md` stays local.

A set that cannot be copied is refused before anything is made: a SOURCE that is no directory or
is the target, a manifest that does not parse, an unknown key or kind, a path that leaves the set,
and an entry the copy takes with no file in SOURCE. `--dry-run` lists the step, each file with its
kind and where it is read, and the `.gitignore` lines:

```
vc-x1 init ./hello --test-repo ./remotes --from ../vc-x1 --dry-run
vc-x1 init ./hello --test-repo ./remotes --from ../vc-x1 -c
```

#### A directory a Claude Code session was started in

A session started in a directory leaves a `.claude/` there, and makes
`~/.claude/projects/<mangled-path>`, the path init links to the agent repo, a real directory.

- A directory holding `.claude/` and nothing else is adopted with no `--adopt`, taken as empty.
- A plain directory adopted with a `.claude/` gets `/.claude` in the work repo's `.gitignore`, so
  nothing of it is in the first commit and all of it stays on disk.
- A real directory at the symlink path is refused in the preflight, with nothing made, where it
  once stopped init at its last step, after the push: exit the session, move the directory aside,
  and run init again.

**`--adopt`**. Without it an existing TARGET is refused, named by what it holds. With it, init
grows the target into a dual workspace:

- A plain directory, no repo: both repos are created around it, and everything in it that its
  `.gitignore` does not exclude is the work repo's first commit, whatever the file sizes. Files
  over jj's new-file size limit (1MiB by default) are listed, since jj would otherwise leave them
  out. A `.gitignore` it already has is kept and given the lines it lacks, the agent directory's
  and `/.claude/settings.local.json`.
- A repo, jj colocated with git or git alone, with no workspace config: a git-only repo is
  colocated with jj first, its history kept. Its history stays, and one commit,
  "Adopt as a dual-repo workspace", goes on top, carrying `.vc-config.md`, the `.gitignore` lines,
  and the `ochid:` trailer to the agent repo's first commit. With an `origin`, the agent repo's
  remote is derived beside it, `--repo` and `--account` are refused, and the work side pushes
  nothing: the commit is yours to land. An agent remote init cannot create, one on a host other
  than GitHub, must exist, and is checked before anything is written. With no origin, the remotes
  come from `--repo` as for a fresh init, and both are pushed. A working copy with uncommitted work
  is refused, and a git-only repo's colocation is then taken back. A repo with no commit yet, as
  `cargo new` leaves one, has its content committed, as a plain directory has.
- With `--test-repo`, any of these is adopted as a test repo: its remotes are REMOTES, and an
  `origin` it has, on GitHub, another host, or a path, is replaced, its history pushed to
  `REMOTES/<name>.git`. The old `origin` is removed, or kept by `--upstream [NAME]` to fetch from,
  a NAME the repo has already being refused.
- A single-repo workspace, one whose config declares `repos.work` alone, such as `init -s por`
  makes: adopted as the repo above, except that its config is edited in place. `agent =` goes into
  `[repos]` and `agent-repo =` under `[remote]`, and every other line, prose and comments
  included, stays as it was.
- A dual-repo workspace is refused, having nothing to grow.

`--adopt` is refused with `-s por`, and on a target that does not exist. `--target` is refused,
naming the positional, a second positional, the old `<TARGET> [NAME]`, is refused naming `--name`,
and `--por` is refused, naming `--scope por`.

Requires `gh` (authenticated) and `jj` to be installed (`gh` is skipped under `--repo local=...`).

### symlink

Create or verify the Claude Code project symlink. Claude Code stores session data in
`~/.claude/projects/<encoded-path>/`. This command creates a symlink from that location to the
workspace's agent-repo directory. The encoded path is the project's absolute path with every
character that is not an ASCII letter or digit replaced by `-`, so `/home/me/io_uring.x1` is
`-home-me-io-uring-x1`.

```
# Create symlink for current project (default target: the directory repos.agent names)
vc-x1 symlink

# Specify a different target
vc-x1 symlink --target /path/to/session-dir

# Replace existing symlink without prompting
vc-x1 symlink -y

# List contents after creation
vc-x1 symlink -l
```

| Flag | Description |
|------|-------------|
| `--symlink-dir <PATH>` | Override symlink parent [default: ~/.claude/projects] |
| `-l, --list` | List contents of symlinked directory after creation |
| `-y, --yes` | Replace existing symlink without prompting |

### repo delete

`vc-x1 repo` holds what is done to a workspace's repos as a whole, a noun and its verbs as `cycle`
and `rung` are: `delete`, [`rename`](#repo-rename), and [`move`](#repo-move).

Remove a workspace from this machine, the cleanup a test workspace made by `init --test-repo`
needs. The workspace is found by its `.vc-config.md`: PATH is its root, or the current directory is
inside it, and a PATH inside a workspace but not its root is refused.

```
# See what would go, removing nothing
vc-x1 repo delete --dry-run ~/tmp/my-test

# Remove it, its bare remotes included, without asking
vc-x1 repo delete --local-repos --yes ~/tmp/my-test
```

- What goes: the work-repo's directory, the agent-repo's when the config puts it outside, and the
  Claude Code symlink, `~/.claude/projects/<encoded root>`, when it points at the agent-repo. A
  symlink pointing elsewhere, or a directory Claude Code made there, is left and named.
- `--local-repos` adds the bare repos the two `origin`s are, when they are paths on this machine.
  A remote reached by a URL, GitHub's or any host's, is never touched, and `--local-repos` over one
  is refused.
- Work that is nowhere else stops it: without `--local-repos` the remote keeps what was pushed, so
  uncommitted changes in the work `@`, and commits no remote bookmark reaches, refuse, each named.
  With it nothing survives, so they are listed as lost. The agent `@` holds the session's data and
  is listed, never refused.
- The plan is printed first and asked about. `--yes` removes without asking, and with no terminal
  and no `--yes` the run is refused. After it, one line says the outcome, and `-v` prints each step
  as it runs.
- A dual workspace alone, so `-s` is hidden: `-s b` is taken, `-s w`, `-s a`, and `-s p` are
  refused with the reason, and a workspace with no agent repo is refused.
- The order is the symlink, the origins, an agent-repo outside, and the work-repo last, so a run
  that stops leaves the workspace findable and a second run removes the rest.
- Run from inside the workspace, it removes it and says the shell's directory went with it.

| Flag | Description |
|------|-------------|
| `--local-repos` | Also remove the bare repos the `origin`s are, paths on this machine |
| `--yes` | Remove without asking |
| `--dry-run` | Print the plan and remove nothing |
| `-v` | Print each step as it runs |

### repo rename

Give a workspace, or its agent side alone, a new name. CURRENT says which: the workspace's root, `.`
the one the current directory is in, renames the workspace, its agent following, and its agent
directory renames the agent side alone. The workspace is found as `repo delete` finds it.

```
# See what would change, changing nothing
vc-x1 repo rename --dry-run ~/tmp/my-test my-test2

# Rename it, its GitHub repos or bare remotes included, without asking
vc-x1 repo rename --yes ~/tmp/my-test my-test2

# Rename the agent directory, and its remote with it
vc-x1 repo rename --yes ~/tmp/my-test/.agent-session .agentsession

# Rename the work remote alone, the directory kept
vc-x1 repo rename ~/tmp/my-test --remote my-test.work
```

- Two names per side: NEW is the local name, a directory's, and the remote's name is derived from
  it unless `--remote NAME` names it. With `--remote`, NEW may be left off, and the remote is renamed
  alone, the directory and the symlink kept. Every name may be arbitrary, the two directories and
  the two remotes each set by NEW and `--remote` on its side.
- The names a rename is not given follow the base, the work directory's name: the work remote, the
  agent remote, and an agent directory outside the work-repo, each the base or the base plus a
  suffix, become NEW plus the same suffix, `my-test.agent-session` becoming
  `my-test2.agent-session`. A name that is neither is its own, kept and listed. On the agent side a
  dot-led directory is a suffix on the base, `.a` giving `my-test.a`, and any other is the whole
  name.
- An agent directory named in its remote's form, the base plus `.` and a suffix, is refused naming
  the dot-led form, unless `--remote` is given. A `.claude` agent directory, an older workspace's,
  is noted: Claude Code's `settings.json` and `settings.local.json` in it leave with the agent repo.
- What else follows: both `origin` URLs, the config's `[remote] agent-repo` and `[repos]` paths, on
  the agent side the work `.gitignore` line naming the directory, and the Claude Code symlink, made
  for the new root or re-pointed at the new agent directory.
- Former names: each `origin` URL a rename leaves is added to the work config's `[remote]
  work-former` or `agent-former`, and `check desc` reads an older commit's `orepo:` naming one as a
  former name, a note, so no published history is rewritten. `lookup` needs none of it, resolving
  by change id. A rename made before these keys, or outside vc-x1, is added to the list by hand.
- The remotes: a GitHub repo is renamed by `gh repo rename`, GitHub redirecting the old name, so
  URLs already in published history still resolve. A new name that is the repo's own redirect, left
  when it was renamed from it, is free to take back, and a redirect to another repo is refused. A
  bare repo on this machine is moved. A workspace with no `origin` skips the step, and any other
  remote is refused.
- The plan's first line names the directory and the remote, before and after. It is printed first
  and asked about, and after it one line says the outcome, `-v` printing each step as it runs.
- The edits are committed in the renamed workspace, `chore: rename the workspace to NEW`, or the
  agent directory, the work remote, or the agent remote, and pushed when there is an origin.
  `--local` commits and pushes nothing.
- What stops it, before anything changes: uncommitted work or commits no remote bookmark reaches, a
  new directory, bare repo, GitHub name, or symlink already taken, a name GitHub would change, and
  an `origin` it cannot rename. The family's names for the workspace are listed as kept.
- The order is the remotes first, so a refusal there leaves the machine as it was, then the URLs,
  the configs, the directories, and the symlink, then the commit. A run stopped after a GitHub
  rename is run again: the plan says which repo GitHub has under the new name already, and goes on.
- No Claude Code session should be running in the workspace: its transcript is written through the
  symlink a rename moves, so a session's own workspace is renamed after the session exits.
- A dual workspace alone, so `-s` is hidden: `-s b` is taken, `-s w`, `-s a`, and `-s p` are
  refused, CURRENT saying the side, and a workspace with no agent repo is refused.

| Flag | Description |
|------|-------------|
| `--remote <NAME>` | The remote's new name, when it is not the one NEW gives; without NEW, the remote alone |
| `--yes` | Rename without asking |
| `--local` | Commit the edits and push nothing |
| `--dry-run` | Print the plan and change nothing |
| `-v` | Print each step as it runs |

### repo move

Move a workspace into another directory, its name kept.

```
# Move it under ~/work, asking first
vc-x1 repo move ~/tmp/my-test ~/work
```

- What moves: the work-repo's directory, with the agent-repo inside it, and the Claude Code symlink,
  made for the new root. No remote is touched and no config changes.
- An `origin` that is a `./` or `../` path is rewritten as the path from the new place, and an
  absolute path or a URL is kept.
- What stops it: DIR missing or no directory, DIR inside the workspace, the workspace in DIR
  already or its name taken there, DIR on another filesystem, and an agent-repo outside the
  work-repo, which is moved by hand.
- A dual workspace alone, so `-s` is hidden: `-s b` is taken, `-s w`, `-s a`, and `-s p` are
  refused, and a workspace with no agent repo is refused. The flags are `rename`'s, `--local` and
  `--remote` aside.

### sync

Fetch and sync a set of repos to their remotes in one atomic operation: fetch, converge the
bookmark, reposition `@`. With no flags the repo set is `.`, the one repo `sync` is run in, whichever
side of a workspace that is. Name a side or both with `-s` / `--scope`, or point at a different
workspace root or single repo with `-R` / `--repo`. There are no modes: verify-then-act happens
inside a single invocation against one fetch snapshot (a separate check-then-apply pair of runs
would race the remote).

Sync is **safe by default**: before it fetches, it finds out what the fetch would do, and holds a
repo back only where that would tangle local work. A fetch is not a look. jj's `git fetch`:

- moves a tracked bookmark that is behind to the remote's
- leaves one that diverged conflicted
- when the remote rewrote a commit the clone has, as `squash-push` does from another clone,
  follows the rewrite and rebases `@` onto it, which can leave conflict markers in a file `@`
  had edited

So sync looks first, and fetches nothing to do it:

1. It asks the remote where each of its bookmarks is (`git ls-remote`) and compares with the
   last fetch.
2. For the bookmarks that moved, it downloads their commits into the git store with no ref
   moved, so jj sees nothing, and tells each move apart by ancestry: a **fast-forward** only
   added commits, a **rewrite** replaced some.
3. It checks the repo for **local work**: uncommitted changes in `@` (not asked of the agent
   repo, whose `@` holds the running session's writes), an `@-` that is not on the remote, or a
   bookmark with commits the remote does not have.

What it then does:

| The remote | The repo | Sync |
|------------|----------|------|
| has not moved | anything | nothing to fetch. Local work is noted and left untouched |
| only fast-forwarded | anything | fetches. A fast-forward replaces nothing, so local work is untouched |
| moved a bookmark | that bookmark has local commits of its own | **held back**: a fetch would leave it conflicted |
| rewrote or deleted a bookmark | holds local work | **held back**: a fetch would rebase the work onto the rewrite |
| rewrote a bookmark | holds no local work | fetches, and follows the rewrite |

Untouched is not brought up to date: an `@` with changes, or an unpushed bookmark, stays on the
old commit, and moving it onto the new one is the user's act.

A repo that is held back is **not fetched**. Sync prints why, syncs the other repos, and exits
non-zero naming it, so a `--quiet` caller learns it was not synced. Commit and push the work, or
pass `--force`, the go to sync the repo anyway. `--rebase` is the same flag under its earlier
name.

Per repo, a `sync` that fetches classifies the local bookmark, as it was before the fetch,
against its remote:

| State | Meaning | Action |
|------|---------|--------|
| up-to-date | local == remote | none |
| behind | local is ancestor of remote | `jj bookmark set <b> -r <b>@<remote>` |
| rewritten | the remote replaced the local commit (a forced push) | none, the fetch followed it |
| ahead | remote is ancestor of local | none (push is a separate step) |
| diverged | neither is ancestor | `jj rebase -b <local-head> -d <b>@<remote>`. `--force` only |
| no remote | bookmark has no `@<remote>` counterpart | none, skip |

The bookmark is read before the fetch because afterwards a repo that was behind reads as up to
date.

**`--dry-run`** does the same looking and stops there. It reports, per repo, where the synced
bookmark stands against the remote, the remote's other bookmarks that moved, the local work it
found, and a verdict, what a sync would do:

```
$ vc-x1 sync --dry-run
.: 'main' is behind origin by a fast-forward (local 1f2e8188b7a5, remote 0e62ea2401e5)
.: holds local work:
.:   bookmark topic has commits origin does not
.: a sync would follow origin and leave the local work untouched
```

| The verdict | When |
|-------------|------|
| a sync would have nothing to do | the remote has not moved |
| a sync would follow `<remote>` | the remote moved, and nothing holds the repo back |
| ... and leave the local work untouched | the same, where the repo holds local work |
| a sync would be held back | one of the two held-back rows above, with the reason listed |
| a sync would rebase `<b>` onto `<remote>` | diverged, with `--force` |

No bookmark, `@`, file, or remote-tracking ref (`<b>@<remote>`) changes, so it is safe in the
agent repo under a running session. What it does change: it makes the working-copy snapshot any
jj command makes, and it downloads the moved bookmarks' commits into the git store, where no
ref names them. They are the commits a fetch would bring. It exits 0 whenever the look itself
succeeded, whatever it found.

`--bookmark` names a **work-repo** bookmark only: the bot repo is a linear journal on `main` by
design, so its side of every step (tracking preflight, classify, act, reposition) always uses `main`
regardless of the flag.

After the bookmark action above, `sync` repositions `@` onto the freshly-synced bookmark as a final
pass, run after every repo syncs cleanly. The rule differs by repo (`@-` is the parent of `@`, `<b>`
is the synced `--bookmark`):

- **Work repo** (the workspace root):
  - `@` is clean (empty) and `<b>` sits ahead of `@-` on the same line -> `jj new <b>` starts a
    fresh `@` on the new tip (the old empty `@` is auto-abandoned).
  - `@` has changes -> left in place, on the old commit, and sync says so. With `--force` it is
    rebased: `jj rebase -b @ -d <b>`.
  - `@` already sits on `<b>`, or `<b>` isn't on `@-`'s line (diverged / `@` ahead) -> `@` is left
    untouched, with a note why.
- **Bot repo** (`.claude`): no-op when `@-` is already the `main` tip, so `@` keeps its change id
  and any live session writes stay in the working copy. When `main` moved, `jj new main` starts a
  fresh empty `@` on the new tip, and the prior `@` (e.g. `/exit`'s trailing session writes) is
  preserved as a sibling head. If `@-` isn't on `main`, `sync` errors rather than strand it.

On any failure during fetch/classify/act/reposition (conflicted rebase, subprocess error, anything)
`sync` **stops where the failing step stopped**. Nothing is auto-reverted, so the state can be
inspected as-is (jj's operation log holds everything, so nothing is lost by stopping). Before
acting, sync captures each repo's pre-sync `jj op` id in memory, and the failure report lists
every repo's op id. The undo is explicit, per repo: `jj op restore <op> -R <repo>`. Nothing
persists across
invocations: a snapshot that outlives its run is a stale target waiting to rewind unrelated work.
That is also why the former `revert` subcommand was removed at 0.78.3: it restored the persisted
snapshot with no guard against discarding operations recorded after the failed sync. A safer
revert would derive its target from the op log and refuse when unrelated operations sit in
between. Until such a design exists, `jj op log` + `jj op restore` is the recovery.

```
vc-x1 sync -s b                       # both repos of the dual workspace the cwd is in
vc-x1 sync -s b --dry-run             # look only: ask the remote, report, change nothing
vc-x1 sync -s b --force               # sync a repo sync would hold back, rebasing as needed
vc-x1 sync -s w                       # only the work repo
vc-x1 sync -s a                       # only the agent repo
vc-x1 sync -s p -R ../other           # ../other, a plain repo with no pair
vc-x1 sync -s b -R ../other           # the dual workspace ../other is in
```

**Repo set resolution.** `-s` says which repos and is required, `-R` says where and is optional,
the rule every write command follows, so a sync never guesses:

1. `-s w|a|b`: the sides of a dual workspace, resolved from the workspace `-R`, or the cwd, is in,
   by its root or either repo, through the root's `.vc-config.md` (`w` -> root, `a` -> the
   root-joined `agent` path, `b` -> both, work first). Outside a workspace it is an error naming
   `-s p`.
2. `-s p`: the repo `-R`, or the cwd, names, as itself. On either side of a dual workspace it is
   an error naming the side and its scope, since a plain operation on a side is half a workspace.
3. No `-s`: an error naming the four.

A named scope is cwd-portable: from the agent repo's directory, `vc-x1 sync -s b` walks up to the
workspace root and resolves both repos by absolute path.

| Flag | Description |
|------|-------------|
| `-s, --scope <SCOPE>` | `w|work`, `a|agent`, `b|both` of a dual workspace, or `p|por`, a plain repo [default: `b` in either side of a dual workspace, `p` elsewhere] |
| `-R, --repo <PATH>` | Where: a path in the workspace, or the plain repo [default: the cwd] |
| `-q, --quiet` | Suppress all output, exit code signals result (for scripts) |
| `--bookmark <NAME>` | Bookmark to sync in the work repo (bot repo always syncs `main`) [default: main] |
| `--remote <NAME>` | Remote to sync against [default: origin] |
| `--force` | Sync a repo sync would hold back: rebase a diverged bookmark onto its remote, and a non-empty work repo `@` onto the synced bookmark. `--rebase` is the same flag |
| `--dry-run` | Look only: report each repo's state, its local work, and what a sync would do, moving no bookmark, `@`, or remote-tracking ref |

**Output shape.** Sync collapses output based on what it finds:

- **All up-to-date**: one-line summary, `sync: N repos are up to date, nothing to sync`. Nothing
  else (no-op reposition lines are debug-level). Makes "sprinkle sync everywhere" genuinely cheap.
  Scope is bookmark-vs-remote tracking, `@` may have uncommitted working-copy changes, and sync
  intentionally doesn't speak to that (use `jj st` for working-copy state).
- **Anything else** (`behind` / `rewritten` / `ahead` / `diverged`): per-repo fetch + state
  lines, then the actions run.
- **Held back**: the reasons are listed, and there is no fetch line.
- **Nothing to fetch, with local work**: one line saying the remote has not moved, and the local
  work listed as left untouched.
- **`--dry-run`**: the one-line summary when every repo is level and holds no local work,
  otherwise per repo its state and the local work found.
- **`--quiet`**: no output at any level, and the exit code is the only signal. Intended for
  scripts that just need success/failure.

**Note on the `behind` case.** jj's `git fetch` already fast-forwards a tracked local bookmark when
it's a strict ancestor of the incoming remote. Sync reports `behind` all the same, since it
classifies from where the bookmark was before the fetch, and its own `bookmark set` then covers
untracked bookmarks and edge configs where auto-advance is disabled.

### squash-push

Squash `@` into `@-`, advance a bookmark, and push, capturing a repo's trailing working-copy writes
and publish them in one step. Folding into a commit already on the remote would rewrite published
history and force the push, so it asks first, and the `--yes` flag answers, while a fold into an
unpublished commit pushes as a fast-forward.

The primary use case is folding the bot repo's session tail: session data keeps landing in `@` after
the last commit (including the record of the push itself), and only the user, acting after the bot
goes quiet, can capture all of it. After a session in which the agent landed locally, the agent
repo's last commit is not yet published, so `vc-x1 squash-push -s a` folds the tail into it and
pushes a fast-forward, and both repos end clean. After a Land the agent already published, it
refuses, and the tail rides the next agent commit, the next cycle's opening. Zero ceremony by design:

`--bookmark` defaults to the bookmark of the line you are on, the nearest one at or above the squash
target. There is no literal default: on the agent repo the line's bookmark is `main`, and on a work
repo running a cycle it is the topic bookmark, so a bare run publishes the line you are working and
never advances `main`. Several candidates, or none, is an error asking you to name one, since a
wrong guess publishes something. A literal `main` default used to sit here, and on 2026-09-17 a bare
run on the work repo mid-cycle advanced `main` onto the cycle tip and pushed it, which is Land's
fast-forward step performed by accident.

Every run begins by asking whether it has work, and ends by saying what it left. A run with nothing
to do prints `<label>: clean` and exits 0 having touched nothing, so the command is safe to call
when you are unsure, and every other run prints that line again after the push. With work found it
acts without asking, which is what `squash-push.yes` defaults to, and `--ask` turns a confirmation
prompt on. The details of each are in the behavior notes below.

```
# The agent repo: squash @ -> @-, advance main, push, from anywhere in the workspace
vc-x1 squash-push -s a

# Both repos, work first: the fold-and-publish that asks nothing
vc-x1 squash-push -s b

# A plain repo with no pair, the current directory's
vc-x1 squash-push -s p

# Name the bookmark explicitly, with a custom squash pair, on the work repo
vc-x1 squash-push -s w --bookmark feature --squash @,@--

# Confirm before acting, overriding a configured squash-push.yes
vc-x1 squash-push -s a --ask

# Say what it found and what it would do, and change nothing
vc-x1 squash-push -s a --dry-run

# Amend a work-in-progress bookmark's published commit on purpose, a forced push
vc-x1 squash-push -s w --bookmark feature --yes
```

`-s` and `-R` are optional, as for every write command: `-s` says which repos, `b` by default in a
dual workspace and `p` elsewhere, `-R` says where, a path anywhere in the workspace for `w|a|b` or the plain repo itself for `p`, and the cwd
without it. See [Repo set resolution](#sync) under `sync`.

A run that folds into an unpublished commit, as after a local Land, pushes a fast-forward:

```
.claude: dirty: @ has changes. squash-push? [y/N] y
squash-push: squashing @ -> @-...
squash-push: setting bookmark 'main' to @-...
squash-push: pushing 'main' to origin...
squash-push: done
.claude: clean
```

```
# Nothing to do: no squash, no push, nothing touched
vc-x1 squash-push -s a
.claude: clean
```

Every at-rest run prints the verdict line before it acts as well as after, so a run that is about
to do something says what it found first:

```
vc-x1: dirty: bookmark behind the squash target
squash-push: @ is empty, skipping squash, still pushing
squash-push: setting bookmark 'topic' to @-...
squash-push: pushing 'topic' to origin...
squash-push: done
vc-x1: clean
```

| Flag | Description |
|------|-------------|
| `--bookmark <NAME>` | Bookmark to advance and push [default: the line's own, see above]. The old positional is refused, naming this flag |
| `-R, --repo <PATH>` | Path to jj repo [default: .] |
| `--squash [<SOURCE,TARGET>]` | Squash pair [default: @,@-] |
| `-y, --yes` | Act without asking, once the precheck found work, and confirm a forced push |
| `--ask` | Ask before acting, overriding a configured `squash-push.yes` |

Behavior notes:

- Runs synchronously, so a failure is a visible non-zero exit. (Replaces the `finalize`
  subcommand, whose detached background child could be killed silently at command exit.)
- A precheck asks whether the run has work, reading the verdict `status` computes (the working copy
  at rest, the bookmark at its origin) plus this command's own question of whether the bookmark has
  reached the squash target. A bookmark behind its target has a commit to publish even when it
  matches origin, which is why the third condition is there. Nothing to do prints `<label>: clean`
  and exits 0 having touched nothing, `<label>` being the repo's directory name since the command
  takes a path rather than a scope.
- Every other run prints the same line after the push, so the state it left is reported rather than
  looked up. That line is a report only: the agent repo's transcript grows while the push runs, so a
  correct push often reads `dirty: @ has changes` a moment later, and the exit code says whether the
  push completed, not what the after-check found.
- With work found, it asks before acting when asking is on. `squash-push.yes` sets the default and
  is `true`, so a bare run still acts without asking as it always has. `--ask` turns the prompt on
  for one run and `-y`/`--yes` turns it off, which is why `--ask` exists rather than a `--no-yes`: a
  boolean flag cannot turn a configured `true` back off. The key is read from the repo `-R` points
  at, so the two sides of a workspace may answer differently. With the prompt on, a non-tty run is
  an error naming `--yes` rather than a hang, the rule [`push --step`](#push) follows, and declining
  is an error too, so a scripted run learns it did not happen. A run the precheck found clean never
  reaches the prompt.
- With an empty `@` but work still to do, it skips the squash and still pushes.
- If the bookmark doesn't match `<bookmark>@origin` at start (an earlier publish was lost, see
  [check agent](#check-agent)), it says so and proceeds: publishing is its job.
- As [`push`](#push)'s `squash-push-bot` stage it says nothing and asks nothing. Every line above is
  addressed to a person, and mid-push there is neither a person to read them nor a settled state
  worth describing: the mismatch is normal there, since push's `bookmark-set` just moved the
  bookmark and this stage is what publishes it. The precheck's decision still applies, so a stage
  with nothing to do still does nothing.
- It asks before a forced push, before changing anything. When the squash would fold into a target
  already in `::<bookmark>@origin`, or `<bookmark>@origin` is not an ancestor of the target, the push
  would be forced, so it warns "squash-push: the push of '<bm>' is forced, since <why>" and asks
  "rewrite the published '<bm>@origin'? [y/N]". The `--yes` flag answers in advance, a configured
  `squash-push.yes` never does, and without a tty and `--yes` it is an error that changes nothing.
  As `vc-x1 push`'s stage it takes push's answer, and as a Land's it refuses. A bookmark with no
  remote yet is never asked about.
- Preflight refuses bad states before rewriting anything: unresolvable squash revsets, an
  ochid-dropping squash (see [Testing the ochid-trailer guard](#testing-the-ochid-trailer-guard)),
  conflicts, a missing / untracked / non-forward bookmark, an undescribed push target.

See [inline session push + squash-push
(0.69.0)](./notes/chores/chores-13.md#feat-inline-session-push--squash-push-0690) for design
details.

### commit

Commit the working copies as a rung's pair, one commit per repo of a dual workspace, each stamped
with the other's change id, and with `--push` publish it in the same invocation. The diff and the
description are reviewed before the commit, so what is pushed is what was reviewed, and a commit stays
on the machine unless `--push` asks, for a look at it by `vc-x1 show -s both @-` before `push`. Both change ids are
known before either commit is made, since a jj commit keeps the working copy's change id, so each
trailer is written once.

```
# The work half now, the body from a file, the agent half later by `commit -s a --covers`
vc-x1 commit -s w --title "feat: a rung" --body @tmp/body.md

# Both commits now, from anywhere in the workspace, each --body a paragraph, wrapped at 75
vc-x1 commit -s b --title "feat: a rung" --body "The problem." --body "Solution: the fix."

# A plain repo, the description with no trailer
vc-x1 commit -s p -R ../other --title "..." --body "..."

# A draft made by hand, the undescribed @-, described in place as the rung, its trailer stamped
vc-x1 commit -s b -r @- --title "feat: a rung" --body @tmp/body.md

```

`-r, --revision REV` is the commit the description is for: `@` by default, committed as the
working copy, else `@-` or any draft below it, described in place with no new commit and its
trailer stamped, so a commit made by hand becomes a rung's. The draft must be unpublished, no
remote bookmark reaching it, carry no trailer yet, since a pair's commit is re-described by
`squash --title --body`, and hold a change. `@` is left as it is, as `push` leaves new work, the
line's bookmark advances to the draft, and a draft below `@-` is kept local, since push publishes
`@-`. The positional it was is refused, naming `-r`.

A cycle's opening, rungs, closing, and Land are [`cycle`](#cycle)'s, which makes its commits by
this command's code, so `commit` is the plain commit of the pair, for work outside a cycle.
`--opening`, `--closing`, and `--land` are retired, each refused naming the stage that took its
place.

The line's bookmark advances to the work commit, locally: the nearest bookmark below the work
`@-`, as `push` resolves it, or the one `--bookmark` names. jj moves a bookmark with
its commit through a later squash or amend, so the advance holds through the review's fixes, and
the remote moves only at `push`. `--no-move` leaves the bookmark where it is, and a line with no
bookmark or several is refused before anything is made. The agent commit advances the agent-repo's
bookmark the same way, the nearest at or below the agent `@`, `main` in a cycle's commands.

Each `--body` is a paragraph, joined with a blank line, and the body is wrapped at 75 columns: a
paragraph or list item with a longer line is re-flowed, and a `#` line, code, and a word longer
than the width are kept. One `--body` holding newlines is taken as written, wrapped the same way,
and `@PATH` reads a value from a file.

`--dry-run` prints the descriptions it would write, trailers included, and commits nothing. `-s`
is required: `b` makes both commits now, `w` makes the work commit now, its trailer naming
the agent `@` all the same, and leaves the agent half to `commit -s a --covers` or the next `-s b`
commit, whose agent commit names every mutable work commit below that names its agent `@`, oldest
first, and its own last, `a` commits the
agent repo alone, unpaired, with no trailer, a fix-up that belongs to no rung, and `p` commits a
plain repo. An agent `@` that is a work commit's pending partner is
committed with a warning, its change id kept, so the work commit's trailer still resolves.

`-s a --covers <REVSET>` makes the agent commit that a cycle's rungs share: one `ochid:` per work
commit the revset names, oldest first, the revset taken as written in the work repo with no base
assumed. Every commit it names must name the agent `@` already, or nothing is made. Then `vc-x1
trailers update` stamps each rung's `orepo:` and the 12-character `ochid:` where an older form
stood, and `vc-x1 push -s b` publishes both. No trailer holds a SHA, so the links stay valid through a
rebase or a fold:

```
vc-x1 commit -s a --covers 'main..@-' --title "<cycle title>" --body "<body>"
vc-x1 trailers update 'main..@-'
vc-x1 push -s b
```

The commit is pushed in the same invocation, as `vc-x1 push` would after it: a pair by `push -s
b`, a plain repo by `push -s p`, and an agent commit by publishing the agent repo's `main`. The diff
and the description are reviewed before the commit, so what is pushed is what was reviewed.
A commit stays on the machine unless `--push` asks, for a look at it
before `vc-x1 push`, and `--local`, or its alias `--no-push`, says so outright. A commit with `--no-move` pushes only
with `--push`, since its bookmark was left where it was.
Both sides carry `orepo:` then `ochid:`, a work commit's `orepo:` naming the agent repo and an agent
commit's the work repo ([Cross-repo Linking](#cross-repo-linking-with-git-trailers)). Nothing is a
placeholder or waits for a push or a Land. `--no-url-trailer` leaves out `orepo:`, and with `-s p`,
whose commit has no trailers, it changes nothing.
`-R` is optional and says where. `--body` is the text, or `@PATH` to read it from a file, since a
body in commit-body form has markers and blank lines a shell quote mangles. The work repo's `@`
must hold a change, and with `b` the agent repo's `@`, the session's journal, is committed as it
stands. A failure after the first commit restores both repos from `jj op` snapshots.

### cycle

Run a cycle by its stages, each a subcommand, beside [`rung`](#rung)'s acts, which run each work
rung: `plan start` and `plan commit`, the plan a phase of its own and its commit the opening, then
`rung next`, `rung commit`, and `rung squash` for each work rung, then `close`, its shape a trapezoid, `--linear`,
or `--squash` one commit, then `land` and `push`, with `ladder` to rewrite the ladder and `status`
to say where the cycle stands. `squash` is `close --squash` as a stage of its own, and `ff` is the
fast-forward alone, the target moved to the closing and the cycle's bookmark deleted locally. A
later stage chains as a flag, so `cycle close main -s b --land --push` closes, lands, and publishes
in one invocation. `-s` is taken with `close`, `squash`, `land`, `ff`, and `push`, as on every
command that writes, `b` by default with an agent repo and `p` without, and the other stages take
none.

```bash
vc-x1 cycle plan start "feat: a cycle" --ver 0.86.0-0  # the bookmark, the record, the version
vc-x1 cycle plan start "feat: a cycle" --no-record     # the bookmark alone
vc-x1 cycle plan start "feat: a cycle" --dry-run       # say each edit, make none
vc-x1 cycle ladder                                      # the ladder, from the rung headings
vc-x1 cycle plan commit -s b                            # the plan committed, the opening
vc-x1 rung next --ver 0.86.0-1                          # start the first work rung
vc-x1 rung commit -s b --body "..."                     # a work rung's review commit
vc-x1 rung squash -s b                                  # a review's fix folded into it
vc-x1 cycle close main -s b                             # a trapezoid, main its first parent
vc-x1 cycle close --linear -s b                         # a plain closing on the ladder
vc-x1 cycle close --squash -s b --body "..."            # the cycle made one commit
vc-x1 cycle squash -s b --body "..."                    # the same, a stage of its own
vc-x1 cycle land main -s b                              # land the closed cycle, locally
vc-x1 cycle land main -s b --push                       # and publish it
vc-x1 cycle ff main -s b                                # the fast-forward alone, locally
vc-x1 cycle push -s b                                   # publish what the cycle's state calls for
vc-x1 cycle close main -s b --land --push               # close, land on main, publish
vc-x1 cycle land main -s b --merge                      # join a main that moved, then land
vc-x1 cycle status                                      # where the cycle stands, and what is next
vc-x1 cycle retitle "feat: a better title"              # rename the cycle in progress
```

`plan start` opens a cycle. It makes the bookmark on the work `@` first, so every edit of the cycle
is on its branch, and then writes the cycle's record into the working copy. The bookmark is the
slug of `--title`, the anchor a heading of the title gets: lowercase, `-` and `_` kept, each space
a `-`, everything else dropped, so `feat: no trunk, every target is named` names
`feat-no-trunk-every-target-is-named`. `--bookmark` names it instead. A name in use, locally or on
`origin`, is refused, since a new one would move or shadow it. `@` may hold edits, which become
the opening's, a `main` not where its `origin` was last fetched is a warning, the agent repo gets
no bookmark, being on `main` alone, and nothing is pushed. The record:

- In `TODO.md`, what `## Closed` holds is deleted, its intro kept, and the `## Todo` entry titled
  as `--title` is moved into an `## In Progress` scaffold: the title, the item headings, the
  entry's text under Problem, and the opening and closing rung subsections. No entry of that title
  is an empty scaffold, and says so.
- In `zTOC.md`, the ladder is replaced with the opening and the closing, neither marked.
- A workspace with no `TODO.md` or no `zTOC.md`, one made before `vc-x1 init` wrote them, gets the
  skeleton `init` writes first: `TODO.md` with `## Continuation notes`, `## In Progress`, `## Todo`,
  and `## Closed`, and `zTOC.md` with `## Ladder`. A file there is kept as it is.

Everything is planned before anything is made, so a cycle in progress, a `TODO.md` with no `## In
Progress`, and a name in use are each refused with the workspace as it was. `--no-record` and
`--bookmark` without `--title` get the bookmark alone, a branch that `rung commit` and `close`
will not take, since they read the cycle from its record. Nothing is committed or pushed. With
`--ver` the opening's version is set last, by the config's `[version] bump`, so the plan under
review carries it, and without it the version is the project's to bump by hand. A reference
definition only `## Closed` cited is left, for `check anchors` to name. `-R` is optional and says
where, a workspace or a plain repo.

`plan commit` commits the plan, the cycle's opening: the ladder is made from the rung headings and
rewritten into the commit, the opening `(current)` while it is reviewed, and the working copies
are committed under the
cycle title plus " opening", with `[opening] body` from the config, `{title}` the cycle title, or a
body naming the cycle and its record, a `--body` given taking its place. It is refused when the
plan is committed already. The opening is no rung `rung next` starts, and the first `rung next`
marks it `(done)`. `-s`, `--push`, and `--same-version` are as on [`rung commit`](#rung). A one-off skips it:
`plan start`, the work, and `close --squash`, which commits the work `@` as the cycle's one commit.

`ladder` makes the ladder in `zTOC.md` from the rung headings of the cycle in progress, the
`##### ` headings under `#### Rungs` in `TODO.md`, in their order. A rung is written once, as its
heading, and its line and its marker are made:

```
- 0 (done) [feat: a cycle opening](TODO.md#feat-a-cycle-opening)
- 1 (current) [feat: one rung](TODO.md#feat-one-rung)
- [feat: a cycle closing](TODO.md#feat-a-cycle-closing)
```

A rung is `(current)`, numbered by its position, from [`rung next`](#rung) until the next `rung
next`, its review commit made or not, and otherwise `(done)`, numbered too, when a commit of its
title is on the cycle's branch. Every other rung is its link alone. `ladder` keeps the marker it
finds and makes none, and a rung's commit keeps its rung `(current)`, since the commit is its
review, so no commit's tree claims work not yet begun or not yet approved. A single-step cycle, its one commit under the bare cycle
title, is one unlinked rung. The branch is the commits the cycle's bookmark reaches, and those
above it up to the work `@-`, that no other local bookmark reaches, so no destination is named.
The bookmark is the slug of the title in `## In Progress`, or `--bookmark`'s. `TODO.md` is the
ladder's source, so a cycle whose bookmark is not made yet still gets its ladder, no rung done,
and is refused only when the ladder there has a rung done, which it would lose.

The grammar is strict, and each of these is refused with nothing edited: a commit on the branch
whose title is no rung's, so an unplanned rung gets its heading before its commit, a rung written
twice, a ladder whose first rung is not the cycle title plus " opening" or whose last is not it plus
" closing", a single-step being the plan, one rung, and `close --squash`, and a line
of the ladder already there that is not a rung, a left-margin `- ` with a number and marker or
neither and a link whose slug is its title's. A done rung below one not done is a warning.
`--dry-run` prints the ladder and writes none.

`close` ends the cycle from the work `@`, which is on the cycle's tip, the bookmark on `@` or
`@-`, and its shape is said here and only here. The acceptance check is run first, by hand, and
again after.

| Form | The end |
|---|---|
| `close <TARGET>` | a trapezoid, the default: the closing a merge whose first parent is TARGET |
| `close --linear` | the closing a plain commit on `@`'s own parents |
| `close --squash --body ...` | the cycle one commit under the bare cycle title |

A bare `close` is refused, a target being named each time and never assumed.

- A trapezoid's or a linear closing is the cycle title plus " closing", with `[closing] body` from
  the config, or a body naming the cycle and its record when the key is absent. `--dead-end`
  titles it " dead-end closing". A `--title` or `--body` given is used as written. With no commit
  on the branch there is no opening to follow, and it is refused, naming `--squash`.
- The target is read where it is now, so one that moved is joined, and `--join REV,...` joins
  other heads, each a parent after `@`'s own, so a bushy tree closes in one merge.
- It carries the record: the ladder is rewritten, every rung done, and the `## In Progress` block
  moves to `## Closed`. Both files are put back and the repo restored when the commit is not made.
  `-s`, `--push`, and `--same-version` are as on [`rung commit`](#rung).

`--squash` makes the cycle one commit under the bare cycle title, its closing in it, whatever the
branch holds:

| Commits on the branch | What `--squash` does |
|---|---|
| none | the work `@` committed now as the one commit |
| the opening alone | `@` folded into the opening, which keeps its change id and trailer |
| the opening and work rungs | each rung squashed into the opening, then `@` folded in |
| a closed draft, not landed | its closing squashed in with the rungs, from an empty `@` on it |

- The agent side is re-pointed, not squashed: each agent commit naming a rung is rewritten first,
  its description alone, to name the one work commit, and that commit names every agent commit,
  so the agent-repo keeps its per-rung history and every `ochid:` still resolves.
- The ladder is rewritten to the one rung, `0 (done) <title>`, and the record moves to `## Closed`
  without its `#### Rungs`, since the one commit has none, a closed draft's record rewritten so in
  place.
- The commit holds the work, so `--body` is required, and `--default-body` is the waiver, the
  pointer at the record.
- Refused, nothing rewritten:
  - a work commit that a remote bookmark other than the cycle's reaches, its history published
  - without `--yes`, an agent commit `main@origin` reaches, whose rewrite makes the next agent
    push a forced one
  - a closed draft whose trapezoid's target moved since the cycle opened, the one commit then a
    tree no rung validated
- A rung only draft-pushed is rewritten, and the next push of the cycle's bookmark is forced,
  asked about then.
- `-s` is `b` or `p`, the agent side being rewritten with the work side. It takes no TARGET,
  `--linear`, `--join`, `--dead-end`, or `--title`, and `--land <TARGET>` and `--push` chain as on
  a trapezoid.
- It ends naming the validate and install to run again, `cargo xtask validate` and `cargo xtask
  install` where the workspace carries xtask, since the build was made from a change the squash
  folded away, and its version names a commit no longer on the branch.

`squash` is the same squash as a stage of its own, `cycle squash -s b --body ...`, the step a Land
may take in place of the close. It takes `--body`, `--default-body`, `--yes`, and
`--same-version`, and no flag for another step, `--land` and `--push` being `cycle land`'s and
`cycle push`'s.

`land <TARGET>` lands a closed cycle on the destination: the agent `@` is committed when the
cycle's commits name it, or when every rung is a pair the agent `main` is moved forward to the
partner of the cycle's last commit, the destination is fast-forwarded to that commit, an empty
work `@` off the landed line is put on it, and the cycle's bookmark is deleted, every check made
before anything moves. So both `main`s are where the publish leaves them, and the test or install
that follows runs what landed. An agent `main` already past the partner is left, one the partner
does not descend from is refused, and a work `@` holding work is left where it is and named. The
destination is any local bookmark, named each time and never assumed. The cycle is the one `##
Closed` holds, its bookmark the title's slug, or `--bookmark`'s, or the one local bookmark besides
the destination, and a cycle still in progress is refused, naming `cycle close`.

A Land is a fast-forward by default, so what lands is the tree the closing was tested as. A
destination only ahead of its `origin`, a Land made here and not yet published, is landed on, the
Land saying how many commits the next publish carries, so one push publishes both. One behind its
`origin` is refused naming `sync`, one diverged from it or absent there is refused naming its way
on, and one that moved after the cycle forked is refused naming the ways on:

- `--merge`, a merge at the Land: a commit whose parents are the destination and the cycle's last
  commit, made from an empty `@` on that commit, titled the cycle title plus " merge" unless
  `--title` and `--body` say otherwise, and then landed. Its tree is one no rung validated, which
  asking for it accepts. A conflicted merge is undone and refused, the resolving being by hand.
- The closing made again as a trapezoid, `cycle close <TARGET>`.
- A rebase, by `jj rebase`, every rung then validated again.

`close <TARGET> --land` lands the closing just made on its target, in the same invocation,
`--land <TARGET>` with `--linear` or `--squash`, its checks made
before the closing is, so a destination that cannot be landed on closes nothing. `--push`
publishes the destination, the work repo first, and deletes the cycle's bookmark on `origin`, and
it refuses a push that would be forced, which `push` and `squash-push` ask about. Without `--land`
it is the draft push of the cycle's bookmark, one that would be forced asked about, `--yes`
answering. Without `--push` the Land stays on the machine, and
`cycle push` publishes it later. The install after a Land is the project's own.

`ff <TARGET> [REV]` is the fast-forward of a Land and nothing else: the target moved to REV, the
closed cycle's closing by default, as [`bookmark move`](#bookmark) moves one, a move backward or
sideways refused, and the cycle's bookmark deleted locally, as `bookmark delete` deletes one. It
makes and rewrites no commit and pushes nothing, the bookmark's delete on `origin` being `push`'s.
Before anything moves it refuses a cycle in progress when REV is not given, a target that moved
after the cycle forked, naming the closing made again onto it, since a fast-forward makes no commit,
a conflicted commit in the range moved, and with `-s b` an agent `main` behind REV's partner,
naming the fix, since every agent commit moves it and the fast-forward moves the work target alone.

`push` is a stage of its own, publishing what the cycle's state calls for, so no push needs its
bookmark or its flags worked out:

- A cycle in progress, or closed and not landed, is a draft: its bookmark is pushed, with its pair
  when it is at the work `@-`. A draft push that would be forced, a pushed rung rewritten, a
  squash's among them, is asked about, `--force` allowing it.
- A cycle landed here: the target its landmark is on, the one such bookmark not where its
  `origin` is, is published, and the cycle's bookmark is deleted on `origin` when it is there. A
  target's push is never forced, and the agent `main`'s with it is asked about as a draft's is.
  Several such bookmarks are refused, naming them and `push -s w -r <target>`.
- Nothing to publish is said, and exits 0.

Every check is made before anything is sent, so a refusal leaves both repos as they were, and an
agent push that fails after the work-repo's says what went and what was left, with the command
that sends the rest, `push -s a main`, `--yes` added when it is forced. `-s` is `b` or `p`, the
workspace's by default, `w` alone being refused as it is for a Land.

The agent commit a Land makes carries the last commit's text and one `ochid:` per work commit
naming the agent `@`, oldest first, none when every rung is a pair or a `-s b` commit covered the
`-s w` rungs. The links the cycle's commits carry are landed as made, and a commit that still
links by an older `ocid:` or `pcid:` is restamped by [`trailers`](#trailers). A conflicted last
commit is not landed.

`--skip local|remote|both` keeps that side of the cycle's bookmark, and with no `--push` the
remote side is left whatever it says. The branch's other bookmarks are merged by the Land and left
as they are, each named after it, and `--delete-intermediate-bookmarks` deletes those strictly
between the destination and the cycle's last commit, a stack of cycles landing together. A
bookmark at the tip beside the cycle's is kept either way, since it may be one you put there.

Closing and landing as two invocations leaves a pause to test in. A Land only fast-forwards, so
the destination becomes the closing commit itself, its id and its tree, and the release build of
the committed source, installed off the PATH by `cargo xtask install --release --dir`, is the
binary that ships:

```bash
vc-x1 cycle close main -s b             # the closing, main unmoved
mkdir -p tmp/candidate                     # install --dir takes a directory that exists
cargo xtask install --release --dir tmp/candidate  # its release build, the plain name, off the PATH
tmp/candidate/vc-x1 -V                     # the closing's commit, clean
# ... the final testing, with tmp/candidate/vc-x1 ...
tmp/candidate/vc-x1 cycle land main -s b --dry-run   # the steps it would take
tmp/candidate/vc-x1 cycle land main -s b --push      # the tree tested, landed and published
cargo xtask install --release              # now on main, the same build under the plain name
cmp tmp/candidate/vc-x1 ~/.cargo/bin/vc-x1  # the binary tested is the one installed
```

The plain `vc-x1` on the PATH is left to what is on `main` until the Land, so whatever relies on it
never runs a candidate, and the candidate makes its own Land. A binary embeds its commit and
whether the tree was clean, no time, so the build after the fast-forward is the build tested.

`status` says where the cycle stands, and changes nothing:

```
cycle: feat: a cycle
bookmark: feat-a-cycle, on the work @-
commits: 2 on the branch, 1 not pushed
work @: holds changes
ladder:
  - 0 (done) feat: a cycle opening
  - 1 (done) feat: one rung
  - 2 (current) feat: a cycle closing
next: 'feat: a cycle closing' is started: `cycle close <TARGET> -s <SCOPE>` makes it a trapezoid, `--linear` a plain closing, or `cycle close --squash -s <SCOPE> --body ...` makes the cycle one commit
```

The ladder is the one the rung headings, the commits, and the rung marked `(current)` make, with a
note when `zTOC.md`'s differs, and `next` is the stage the cycle is at: the rung started and how
it is committed, the next rung by its title, `rung next` starting it, or the Land of a cycle
closed and not yet landed. What another stage would refuse, a
commit that is no rung's among them, is said and refuses nothing here.

`retitle` renames the cycle in progress. Its `### ` heading, and every anchor and bold reference to
it in `TODO.md` and `zTOC.md`, are rewritten to the new title, outside fenced code. The bookends'
headings are kept, since the opening is published under its title, and no stage derives a name
from the title: the opening and the closing are the first and the last heading under `#### Rungs`,
and the bookmark is found by the slugs of the titles the cycle was made under, else as the one
bookmark at or above its opening. `--rename-bookmark` renames the bookmark too, locally, to `NAME`
or the new title's slug, the old name staying on `origin` until deleted there. `--force` renames
the published names too, while the cycle is a draft: the opening is re-described to the new title,
its trailers kept, and the bookends' headings follow it, the next draft push then a forced one,
`cycle push --force`. It is refused when a bookmark on `origin` other than the cycle's reaches the
branch, and the agent commits keep their titles, the agent `main` being published. Before the
opening is committed, after `plan start`, nothing carries the title, so a retitle takes the
bookends' headings with no flag, and the bookmark too when it is the old title's slug. A rung is retitled
by editing its heading: the `(current)` marker follows it, and a committed rung takes the new
heading once its commit is re-described to it, `vc-x1 squash --title --body` for `@-`.

The version is the project's, and no stage writes it. A project that wants a rung's bump checked
names the file that holds its version and what the version's line starts with, and the command
that sets it, which [`rung next --ver`](#rung) runs:

```toml
[version]
file = "Cargo.toml"
pattern = 'version = '
bump = "cargo xtask bump {ver}"
```

`rung commit` and `cycle close`, and [`commit`](#commit) for a work commit, then refuse a commit
that changes no line of the file starting with the pattern, before anything is written, and
`--same-version` commits it as it is. The line is matched at its left margin, so a dependency's
`version = ` inside a table is not the version's. Without the keys nothing is checked, and a project
with no manifest names a file of its own.

This project's own bump is an xtask, outside `vc-x1`: `cargo xtask bump next` adds one to the
version's suffix in `Cargo.toml`, `cargo xtask bump bare` drops the suffix for a close-out, and
`cargo xtask bump <VERSION>` sets it as written, each keeping the manifest's comments and layout
and refreshing `Cargo.lock`, the build being `--locked`. `cargo xtask version` prints it, and
`cargo xtask -h` lists the tasks.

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

`cargo xtask rehearse [--keep] [--bin NAME] [DIR]` runs the flow end to end, by
`scripts/cycle-rehearsal.sh`: it makes a throwaway dual workspace with local remotes and no cargo
project, in a fresh temporary directory by default, runs eleven cycles through these subcommands,
single-step, ladder, squashed ladder, commits with no cycle, retitles, and a fix folded into a
closing, plan to Land, checks what each command left, and tries each way back from a fault found
after a closing, naming the ones the tool refuses. It runs in a home of its own under the directory,
`HOME`, `XDG_CONFIG_HOME`, and `JJ_CONFIG`, your jj user carried in, so nothing outside it is
written. The directory is removed on a pass unless `--keep`, and kept on a failure. `--bin` names
the binary, `vc-x1-dev` by default and `vc-x1` after an install release.

### rung

A rung's acts, each a subcommand, beside [`cycle`](#cycle)'s stages: a rung is started, its
review commit made, each fix of the review folded into it, and the draft push approves it, the next
`rung next` marking it done.

```bash
vc-x1 rung next --ver 0.86.0-1      # set the version, then mark the next rung (current)
vc-x1 rung stop                     # leave it: the marker cleared, the edits kept
vc-x1 rung commit -s b --body "..." # its review commit, the rung kept (current)
vc-x1 rung squash -s b              # fold a review's fix into the review commit
vc-x1 cycle push -s b               # approved: the draft push
```

The review is of the commit, not the working copy, so the build reviewed names it: a `cargo xtask`
build's version carries `@-`'s commit id, which each squash rewrites, and `cargo xtask install`
refuses a build made with edits in `@`. How a review iterates, each fix read as its diff before
`rung squash` folds it in, is the agent-files' [per-rung flow](AGENTS.md#the-per-rung-flow).

- `next` marks the first rung not done `(current)` in the working copy's `zTOC.md`, refused while
  a rung is current and when every rung is committed. With `--ver` it first runs the config's
  `[version] bump`, `{ver}` the version given, from the workspace root, so the dev build under
  review carries the rung's version, and a bump that fails marks nothing. Without `bump` in the
  config `--ver` is refused, and the version is bumped by hand. Before the plan's commit it is
  refused, naming `cycle plan commit`, and `cycle close --squash` for one commit.
- `stop` clears the marker, the work `@` left as it is.
- `commit` makes the current rung's review commit, its title the rung's, and the ladder it carries
  keeps the rung `(current)`. Refused with no rung current, naming `next`, on a rung committed
  already, naming `squash`, and on the closing, which `cycle close` makes.
- `squash` folds the working copies into the review commit, as [`squash`](#squash) does, the
  description kept, after checking that a rung is current and committed, that the work `@-` is its
  commit, titled as it and the cycle's bookmark on it, that it is not on `origin`, approved and
  pushed, since a fold would then force the next push, and with `-s b` that the pair is linked both
  ways, each `ochid:` naming the other half and each `orepo:` the other repo. A change in `@` to the
  version's line is warned of, the review keeping the version `rung next --ver` set. Any check that
  fails refuses it with nothing changed. The closing is a rung as the opening is: after `cycle
  close`, with no cycle in progress, a closed draft's closing at the work `@-`, its bookmark on it,
  takes a fold the same way, refused once it is on `origin` or the cycle is landed, when the
  session's tail goes into the next opening.

`commit` commits the working copies by the code [`commit`](#commit) runs, so a dual workspace gets
the pair, each half stamped with the other's change id, and a plain repo one commit with no
trailer.

- A work rung is committed under its heading under `#### Rungs`, and gives `--body`, the text or
  `@PATH`. The opening is the plan's, [`cycle plan commit`](#cycle)'s, and `rung next` refuses
  before it, naming that.
- The ladder is rewritten first, the rung kept current and those before it done, so `zTOC.md` at
  the commit shows the cycle as of it, and it is put back when the commit is not made.
- The cycle's bookmark is the one advanced, the slug of the title in `## In Progress` or
  `--bookmark`'s, so no other bookmark on the line moves.

`-s`, `b` by default with an agent repo and `p` without: `b` makes the pair, `w` the work half with
the agent half left to `push`, and `p` a plain repo's commit. A scope the workspace does not fit, `p` in a dual workspace or `b` in a
plain repo, is refused. `--push` publishes the rung on the cycle's bookmark, a draft push, and one that would
be forced, a pushed rung rewritten, is asked about, `--yes` answering. Refused
before the ladder is written: a rung committed already, which `rung squash` continues, an
empty work `@`, and a work rung with no body. `--dry-run` prints the descriptions and commits
nothing.

`cycle close` is refused while a rung other than the closing is current, so a rung is never
left in flight. `--bookmark` names the cycle's bookmark when it is not the title's slug, and `-R`
says where.

#### A multi-step

A cycle of several rungs, each reviewed as a local commit and approved by its draft push, then
closed as a trapezoid and landed:

```bash
vc-x1 sync -s b                                         # both repos up to date
vc-x1 cycle plan start "feat: a widget" --ver 0.86.0-0  # the bookmark, the record, the version
# write the plan in TODO.md: the problem, the solution, the acceptance check, and each work
# rung a ##### heading under #### Rungs, between the bookends
vc-x1 cycle ladder                                      # the ladder in zTOC.md, from the headings
vc-x1 cycle plan commit -s b                            # the opening, the plan under review
vc-x1 cycle push -s b                                   # approved: the opening's draft push

vc-x1 rung next --ver 0.86.0-1                          # the first rung, (current)
# do the work, and write what it changed under its ##### heading
vc-x1 rung commit -s b --body "Why." --body "Solution: how."  # its review commit
cargo xtask validate                                    # the build names the commit, @-'s
cargo xtask install                                     # the dev build under review
# review it, vc-x1 show -s b -r @-; each fix is read as its diff, jj diff, then
vc-x1 rung squash -s b                                  # folded into the review commit
cargo xtask validate                                    # a new commit, so a new version
cargo xtask install                                     # the build to test
vc-x1 rung squash -s b                                  # approved: the session's tail folded in
vc-x1 cycle push -s b                                   # and the draft pushed

vc-x1 rung next --ver 0.86.0-2                          # the first rung (done), the next current
# ... each rung as the first ...

vc-x1 cycle close main -s b                             # a trapezoid, main its first parent
vc-x1 cycle land main -s b --push                       # landed on main, and published
```

`rung stop` leaves a rung without committing it, the marker cleared and the edits kept, as when
other work must come first: a rung inserted ahead of it gets its `##### ` heading, `cycle
ladder` rewrites the ladder, and `rung next` then starts the first rung not done.

```bash
vc-x1 rung stop                                         # no rung current, the edits in @ kept
# insert the rung's ##### heading above it, and set the edits aside if they are not its
vc-x1 cycle ladder                                      # the ladder with the inserted rung
vc-x1 rung next --ver 0.86.0-3                          # the inserted rung, (current)
```

#### A single-step

A cycle of one commit is planned as any cycle, its plan's bookends and one work rung, and made one
commit by `cycle close --squash`:

```bash
vc-x1 cycle plan start "fix: a typo" --ver 0.86.1-0  # the bookends, as for any cycle
# one ##### heading under #### Rungs, between the bookends
vc-x1 cycle plan commit -s b                                 # the opening
vc-x1 rung next --ver 0.86.1-1                               # the one rung
vc-x1 rung commit -s b --body "The typo." --body "Solution: fixed."  # its review commit
vc-x1 cycle close --squash -s b --body "The typo." --body "Solution: fixed."  # the one commit
```

The one commit is under the bare cycle title, its record in `## Closed` without `#### Rungs` and
the ladder `0 (done) <title>`, and `cycle land` lands it. A one-off skips the rung: `plan start`,
the work, and `close --squash`. The ladder's grammar takes the bookends alone, so a plan of one
heading, the cycle title, is refused, naming this way.

#### Commits without a cycle

With no cycle in progress, `--title` commits the work `@` verbatim, with no record, onto the
bookmark on `@-`, which it advances, so a run of them iterates on one bookmark and lands once:

```bash
vc-x1 rung commit -s b --title "fix: a" --body "..." --bookmark  # fix-a made on @, committed
vc-x1 rung commit -s b --title "fix: b" --body "..."             # fix-a advanced
vc-x1 cycle land main -s b --push                                 # the run landed and published
vc-x1 rung commit -s b --title "fix: c" --body "..." --bookmark --land main --push  # in one
```

- With no `--bookmark` the commit takes the one bookmark on `@-`, refused with none, several, or
  `main`, development never done on a target.
- `--bookmark [NAME]`, the title's slug when bare, makes or moves one first:

  | NAME is | Then |
  |---|---|
  | absent | made on `@` |
  | on `@-` | used |
  | behind `@-` | moved forward, and said |
  | sideways or ahead of `@-` | asked, `[y/N]`, `--yes` answering, refused with no terminal |
  | `main`, or the `--land` target | refused |

- `TODO.md` and `zTOC.md` are left as they are and need not exist, a stale record cleared by hand
  in a commit of the run. `cycle land <TARGET>` lands the run, the one local bookmark besides the
  target.
- `--land <TARGET>` lands the commit in the same invocation, its checks made before the commit,
  and `--push` then publishes the target. It is refused on a ladder's rung, which `cycle close
  --land` lands.
- Every check is made before a bookmark is made or moved: an empty `@`, the version check when the
  config has `[version]`, and the Land's. With a cycle in progress `--title` is refused, a rung's
  title being the ladder's.

### trailers

Rewrite a range of work commits' trailers to what is stamped today ([Cross-repo
Linking](#cross-repo-linking-with-git-trailers)), only their descriptions changing, each tree checked
unchanged. `update` is its one verb so far. It is how a cycle or a test repo moves to a new
protocol, and a Land runs the same pass.

```bash
vc-x1 trailers update main..@- --dry-run   # print each description, a cycle's
vc-x1 trailers update main..@-             # rewrite them
vc-x1 trailers update ..@- --ignore-immutable  # a whole history, main@origin's included
```

Each `ochid:` becomes the 12-character change id, an older 8 or 32-character id or a SHA naming one
agent commit being expanded, with `orepo:` stamped above it and any `ocid:` and `pcid:` removed. No
trailer holds a SHA, so the range need not go oldest first and there is no cascade. A commit with no
`ochid:` has no partner to link and is only named in the summary. A trailer naming nothing that
resolves, a `lost` or an old short id, is left as it is, with no guessing. A trailer `vc-x1` does not
stamp is kept, below the ones it does. The range, RANGE, is required and taken as written, since no
base is assumed. The retired `trailers --update RANGE` and `--range` are refused naming `trailers
update RANGE`. A commit in jj's `immutable()`, `main@origin` among them, is refused without
`--ignore-immutable`, as jj refuses it, and a mutable one, a cycle's bookmark pushed for a backup
among them, is rewritten.

### squash

Continue a rung: fold the working copies into the pair `commit` made. A review's fix in the work
`@` folds into the work commit, and the journal into the agent commit, each keeping its change id,
so both trailers stay right without being touched.

```
vc-x1 squash -s b                                    # both sides
vc-x1 squash -s w                                    # the work side only, a draft too
vc-x1 squash -s w --ignore-immutable                 # a commit in jj's immutable(), main@origin's
vc-x1 squash -s b --title "feat: ..." --body @tmp/body.md   # and rewrite the descriptions
vc-x1 squash -s p -R ../other                        # a plain repo's @ into its @-
```

`-s` is `b` by default in a dual workspace and `p` elsewhere, and `-R` optional. The agent side goes
by where the partner stands: committed by
`commit -s b`, so the journal folds into it, or pending after `commit -s w`, so the journal already
is the partner and `commit -s a --covers` commits it. A published side goes by where it was
published:

- a draft, a published commit jj counts mutable, a cycle's bookmark pushed for a backup among them,
  is rewritten with a warning, since the cycle is not landed and the next push only moves its
  bookmark: pushing is not what makes a commit history
- a commit in jj's `immutable()`, `main@origin`, tags, and what your `immutable_heads()` adds, is
  history others have, refused without `--ignore-immutable`, as jj refuses it

A linked partner that is already published is left as it is, the journal staying in `@` for the next
agent commit and its description unchanged, so `--title` then rewrites the work commit alone. An
unpublished linked partner, a Land's agent commit included, takes the fold, since jj keeps the change
id of the commit folded into and the `ochid:` naming it still resolves.

A work `@-` with no trailer is not a pair's. `--title` with `--body` rewrites the descriptions and
keeps each trailer, the one sanctioned re-describe of a trailer-carrying commit, warned or refused
as a fold is. `--dry-run` prints what it would fold and re-describe, and changes nothing.

### merge

Add the sources named to one target commit's parents, after the ones it has, keeping the target's
own change, description, and change id, so its trailer stays right. The target's tree becomes the
merge of all its parents with its own change applied, `jj rebase -r <target> -o <p1> ... -o <s1>
...`. One target, empty or not, and N sources, with no assumption about where either lives: each
FROM is a revset of one or more commits, a bookmark, `main`, a change id, an earlier merge, a root,
added oldest first. Merging sources one at a time and all at once give the same tree.

```
vc-x1 merge @ A B                          # two lines of work into @
vc-x1 merge @ C                            # one more, after A and B
vc-x1 merge X 'bookmarks(glob:"f-*")'      # every bookmark matching, at once
vc-x1 merge @ main --dry-run               # say what it would do
vc-x1 merge -s p -R ../other @ main        # a plain repo
```

TARGET and one FROM or more are required positionals, and the retired `--target` and `--from` are
refused naming them. `-s` is `w` or `p`, since the agent repo never holds a merge, `w` by default in
a dual workspace and `p` elsewhere. A source that is already a parent is skipped, and a merge adding nothing changes
nothing. Removing a parent is not a merge: `jj undo` takes back the last one, and `jj rebase -r
<target> -o ...` sets any parents. Refused: a source that is the target or below it, a cycle, and
a target in jj's `immutable()`, under jj's aliases and yours, unless `--ignore-immutable`, as `jj`
refuses it. A rung pushed to its cycle bookmark is mutable to jj, and the push after its rewrite
takes approval like any other. Reported and allowed: a conflicted result, left as jj leaves it
with `jj resolve --list` named. A source that is an ancestor of another, `main` below the last
rung, is the no-fast-forward shape a closing is, so it is neither refused nor reported.

### bookmark

A bookmark's verbs, each a subcommand and each value a positional: `create`, `move`, `rename`, and
`delete`. `-s` is `w` by default in either side of a dual workspace, the work repo being where a
cycle's bookmarks live and the agent repo needing none, and `p` elsewhere. `-s p` takes the repo
from `-R`, required, as it is, with none of the workspace's checks, so it acts in either side of a
dual workspace or in any jj repo, and careful use is yours. Each verb is local, and only `--push`,
on `rename` and `delete`, reaches `origin`. `move-bookmark` and `delete-bookmark` are retired, each
refused naming its verb.

```bash
vc-x1 bookmark create feature                 # a new bookmark at @
vc-x1 bookmark create feature @-              # at @-, a revset of exactly one commit
vc-x1 bookmark move feature @-                # forward to the last commit
vc-x1 bookmark move main feature              # main to where feature is
vc-x1 bookmark move feature X --allow-backwards   # off its line
vc-x1 bookmark move main @- -s b --yes        # main in both repos
vc-x1 bookmark move main @- -s p -R ../other  # any repo, unchecked
vc-x1 bookmark rename old new                 # locally, a published old left on origin
vc-x1 bookmark rename old new --push          # and on origin, new pushed and old deleted there
vc-x1 bookmark delete feat-a-cycle            # locally, a published one left on origin
vc-x1 bookmark delete feat-a-cycle --push     # and on origin
vc-x1 bookmark delete old -s p -R ../other --dry-run  # print, delete nothing
```

- `create NAME [REV]` makes a new local bookmark at REV, `@` by default, as `jj bookmark create`
  does, and also one deleted locally that `origin` still tracks, which `jj bookmark create` refuses.
  A name in use is refused, `move` being for that. Nothing is pushed.
- `move NAME TARGET` points an existing local bookmark at one commit, `jj bookmark set NAME -r
  TARGET`, the repositioning a bookmark needs before it is pushed, since `push` only sets the line's
  bookmark to `@-`. The target is a revset of exactly one commit, a bookmark or a rev. A move
  backward or sideways, leaving commits off the bookmark's line, is refused unless
  `--allow-backwards`, as `jj` refuses it, and a bookmark already at the target is left as it is.
  Nothing is pushed.
- `rename OLD NEW` gives a local bookmark a new name at the commit it is at, as `jj bookmark rename`
  does, OLD missing or NEW in use refused. A published OLD stays on `origin` under its old name, and
  is said so, unless `--push`, which pushes NEW and then deletes OLD there, a publish taking its own
  approval.
- `delete NAME` deletes one bookmark locally, as `jj bookmark delete` does, a published one staying
  on `origin`, and said so. `--push` deletes it on `origin` too, the disposal a cycle's bookmark gets
  at Land: the remote goes first, so a failed push leaves the local bookmark, and a side already
  gone is no error, so a rerun finishes the job, and a bookmark whose local is gone has its remote
  deleted alone. The commits stay, and the line it ends with names the command that recreates it,
  `bookmark create NAME COMMIT -s p -R REPO`, which makes it although `origin` still tracks it,
  where `jj bookmark create` refuses. The retired `--skip` is refused naming the two forms.
- `move` and `rename` in the agent repo, `-s a` or `-s b`, take `--yes`, since the agent repo's
  `main` is otherwise set by push's agent half. With `-s b` each verb acts in both repos, the same
  name in each and the target resolved in each, every repo checked before any changes.

### push

Send bookmarks to `origin` from the commits they are on. Push makes no commit and rewrites none,
so what was in the repos when the push was asked for is what goes out, and neither repo need be
clean: the agent `@` never is, since a session writes its last lines after the agent's last
command, and they go into the next agent commit. Every command that pushes, a stage's `--push`
among them, sends through the same code once its own work is done.

```bash
vc-x1 push feat-x                 # feat-x where it is, and the agent-repo's main
vc-x1 push feat-x rel=@-          # and rel, put on @- first, made there when new
vc-x1 push -b feat-x,rel=@-       # the same, as -b's list
vc-x1 push -r @-                  # each bookmark on the work @-
vc-x1 push feat-x a#wip           # the agent-repo's wip in place of its main
vc-x1 push w#new=lone@origin      # a local name for a bookmark left on origin alone
vc-x1 push -s a main              # the agent-repo alone, its main
vc-x1 push -s p -R ../other main  # a plain repo
vc-x1 push                        # list what could be sent, and ask once
vc-x1 push --dry-run              # say what would be sent, send nothing
```

How a push is told what to send:

- `-b <NAME>` sends that bookmark from the commit it is on, and `-b <NAME>=<REV>` puts it on
  `<REV>` first, made there when the name is new, the one way a push moves a bookmark.
  Repeatable, and a comma-separated list. A positional is a `-b` value.
- `-r <REVSET>` sends every bookmark on those commits. Repeatable, and no list, since a revset may
  hold a comma.
- With `-s b`, the default in a workspace, a value is the work-repo's, or the agent-repo's when it
  opens with `a#`, `w#` naming the work-repo, and `work#` and `agent#` the long spellings. When no
  value names the agent-repo, it sends its `main`, and the push says so. With `-s w`, `-s a`, or
  `-s p` the scope names the repo, and a label is refused, the message giving the command without
  it.
- With none of them, a bare push lists what could be sent in each repo and asks one question,
  `--yes` answering. Offered are every tracked bookmark ahead of `origin`, and one never pushed
  that is at or below the working copy, said to be new there. One never pushed that is elsewhere,
  and one behind or diverged, is listed, not offered, and sent only when named. With nothing to
  offer it says so and succeeds, and with no terminal and no `--yes` it prints the list and fails,
  sending nothing.

What a push checks before anything is sent:

- Each bookmark exists and is tracked, and each commit going out has a description and no
  conflict, the checks `jj git push` makes and jj-lib leaves to its caller. An untracked
  `NAME@origin` is refused naming `jj bookmark track`.
- A push of both repos checks the links between them: each work commit going out names, in its
  `ochid:` trailer, agent commits that are on `origin` already or go out in the same push. When
  one does not, nothing is sent, and the message names `commit -s a --covers` when the agent commit
  is not made yet, or the command that sends the bookmark it is on.
- A bookmark's standing is new, up to date, ahead, behind, or diverged. Up to date sends nothing,
  and new and ahead are sent. Behind and diverged would be forced, and the push asks first, saying
  which and how many commits `origin` would lose, `--yes` answering. A `<NAME>=<REV>` that moves a
  bookmark back or sideways is asked about in the same question. A stage's draft push asks the
  same, and `commit --push` and a Land's push refuse one.

Rerunning is safe: a bookmark already where `origin` has it is up to date and sends nothing.
`--step` pauses between the work-repo's push and the agent-repo's.

| Flag | Description |
|------|-------------|
| `[BOOKMARK]...` | Bookmarks to send, each as `-b` takes it |
| `-b, --bookmark <BOOKMARK>` | Send this bookmark, `<NAME>` or `<NAME>=<REV>`, a repo label first with `-s b`; repeatable, a comma-separated list |
| `-r, --revision <REVSET>` | Send the bookmarks on these commits, a repo label first with `-s b`; repeatable |
| `-s, --scope <SCOPE>` | `b|both`, `w|work`, `a|agent`, or `p|por` [default: `b` in either side of a dual workspace, `p` elsewhere] |
| `-R, --repo <PATH>` | Where: a path in the workspace, or the plain repo [default: the cwd] |
| `--dry-run` | Say what would be sent, and send nothing |
| `--step` | Pause between the work-repo's push and the agent-repo's |
| `-y, --yes` | Answer yes: to a bare push's question, to a move that is not forward, and to `--step` |

[`squash-push`](#squash-push) is the one that folds the agent `@` into its last commit and pushes,
the user's after a session. The cycle that made push only publish is **feat: push only publishes**,
its record in `TODO.md`'s `## Closed` once it lands.

### Testing push + squash-push

Always test against a throwaway fixture, never the live workspace. Scaffold one with `vc-x1 init
<PATH> --test-repo <REMOTES>` or `vc-x1 init <TARGET> --repo local=<PARENT>` (no
GitHub, no network), then run the complete flow end-to-end. Several test repos may share one REMOTES,
and a second clone
of one's remote stands in for another person. The
work repo uses plain `jj git push`, and the bot repo uses `vc-x1 squash-push` to squash trailing
writes and push in one shot.

`--repo local=<PARENT>` lays out:
```
<PARENT>/
  remote-work.git/     bare git remote for the work repo
  remote-bot.git/   bare git remote for the .claude bot repo
  <NAME>/              work repo (jj colocated, main tracks origin)
    .vc-config.md      work=".", agent=".claude"
    .gitignore         /target /.claude /.git /.jj /.claude/settings.local.json
    TODO.md zTOC.md    the cycle-record's skeletons
    .claude/           bot repo (jj colocated, main tracks origin)
      .vc-config.md    work="..", agent="."
      .gitignore       .git .jj /settings.local.json
```

```bash
parent=$(mktemp -u /tmp/vc-x1-test-XXXXXX)
vc-x1 init "$parent/work" --repo local="$parent"
work="$parent/work"
bot="$parent/work/.claude"

# 1. work repo: described commit -> advance main -> push
echo hello > "$work/hello.txt"
jj describe @ -R "$work" -m 'feat: add hello.txt'
jj bookmark set main -r @ -R "$work"
jj git push -R "$work"

# 2. bot repo: trailing writes -> squash-push (fold into @-, push)
echo notes > "$bot/notes.md"
vc-x1 squash-push -s a -R "$bot" --yes

# 3. cleanup when done (init also created a symlink under
#    ~/.claude/projects/ pointing at the fixture, remove it too)
rm -rf "$parent"
```

**Why `jj git push` for the work repo but `squash-push` for `.claude`?** The work repo's workflow is
a plain dev commit on `@-` that we push directly. The bot repo mirrors the bot's runtime pattern:
session writes land in `@` (above the last committed commit), and squash-push folds those trailing
writes into that commit just before pushing, so one atomic state goes upstream.

The fixture's bot `main` is already pushed, so folding into it is a forced push and the example
passes `--yes`. The run is synchronous, no background child, so what you see is the whole flow:
```
$ vc-x1 squash-push -s a -R "$bot" --yes
squash-push: squashing @ -> @-...
squash-push: setting bookmark 'main' to @-...
squash-push: pushing 'main' to origin...
squash-push: done
```

Preflight failures (bookmark missing, non-tracking remote, squash revset unresolved, conflicts, push
target lacks a description) exit with a non-zero status and a pointed error on stderr before
anything is rewritten.

### Testing the ochid-trailer guard

`squash-push` refuses to drop `ochid:` trailers: when the squash source's message carries trailers
the destination's message lacks, `--use-destination-message` would silently discard them and leave
the counterpart repo's cross-links dangling (the incident is recorded in [record finalize ochid-loss
bug (0.65.1)](./notes/chores/chores-13.md#docs-record-finalize-ochid-loss-bug-0651)). The guard runs
in preflight, before anything is rewritten.

`squash-push` always pushes, and the fixture's `main` is already published, so example 2's push asks
first in the current command, `--yes` answering, which the transcripts below predate. The examples run against a
throwaway init fixture (same shape as [Testing push + squash-push](#testing-push--squash-push))
using its bot repo:

```bash
parent=$(mktemp -u /tmp/vc-x1-guard-XXXXXX)
vc-x1 init "$parent/work" --repo local="$parent"
bot="$parent/work/.claude"

# example 1, refusal: journal described on @ WITH an ochid
# trailer; squash-push exits 1 naming the trailer
echo b >> "$bot/notes.md"
jj describe -R "$bot" -m 'new journal

ochid: /abc123abc123'
vc-x1 squash-push -s a -R "$bot"

# example 2, normal case: clear the description; the squash
# proceeds and the run pushes
jj describe -R "$bot" -m ''
vc-x1 squash-push -s a -R "$bot"

# cleanup (also remove the fixture's ~/.claude/projects symlink)
rm -rf "$parent"
```

Output captured from a real run, and these transcripts are regenerated with
[`support/gen-exmpl-1-3.sh`](support/README.md#gen-example-1---3-output). Example 1 is refused with
exit 1:

```
$ vc-x1 squash-push -s a -R "$bot"
error: refusing squash @ -> @-: the squash would drop ochid: trailers
the destination's message lacks:
  /abc123abc123
merge the messages by hand (`jj describe @- -R /tmp/vc-x1-guard-hmevVM/work/.claude`) or clear
the source's description, then retry
```

Example 2 with the description cleared squashes and pushes, exit 0:

```
$ vc-x1 squash-push -s a -R "$bot"
squash-push: squashing @ -> @-...
squash-push: setting bookmark 'main' to @-...
squash-push: pushing 'main' to origin...
squash-push: done
```

## Cross-repo Linking with Git Trailers

Commits in each repo use [git trailers](https://git-scm.com/docs/git-interpret-trailers) to
cross-reference their counterpart in the other repo. The work repo holds the record, and an agent
commit carries only change ids:

```
# a work commit
orepo: https://github.com/winksaville/vc-x1.agent-session
ochid: qrxovvvqxnrq

# an agent commit
orepo: https://github.com/winksaville/vc-x1
ochid: xwvlonzwkzpo
```

- `orepo` (Other Repo) names the other repo, so a work commit's names the agent repo and an agent
  commit's names the work repo. It comes first and covers the `ochid:` lines after it, so an agent
  commit covering several work commits has one `orepo:` then one `ochid:` per work commit.
- `ochid` (Other Change ID) is the partner's jj change ID in the other repo, always that repo, so it
  carries no path. A change ID survives a rewrite, where a SHA does not, and it is what the tools
  resolve. An agent commit has one per work commit it covers.

No trailer holds a SHA, so a rebase, a squash, or a squash-push leaves every link valid, and there is
no placeholder and nothing for a push or a Land to set.

The URL comes from the repo's `origin`, normalized to https with any user, password, port, and `.git`
dropped, so ssh and https clones stamp the same value. A local `origin` links by `file:///<path>`, so
that path is in the commit message, and it stays there if the repo is later pushed elsewhere. With no
`origin` there is no `orepo:`. `--no-url-trailer` leaves out `orepo`. Other trailers are kept when a
commit is rewritten, below these, so `custom.md` may add its own.

Older history keeps its `ocid:` and `pcid:` lines, which named SHAs. Any restamp, by `vc-x1 trailers
--update`, a Land, or `cycle close` squashing into an opening, removes them and writes `orepo:`
instead.

Earlier forms stay valid: `ochid: /.claude/<id>` and `ochid: /<id>`, where `/` is the workspace root and
`/.claude` always means the agent repo, and `ochid: <repo-url>#<id>`. `check desc` reports a URL form
naming another repo, and `fix-desc` reports it without rewriting it, since a renamed repo would
otherwise have all its history rewritten. [`trailers update`](#trailers) moves commits to today's form.

For full details see:
- [Git trailer convention](./notes/chores/chores-01.md#git-trailer-convention)
  - [ochid (Other Change ID)](./notes/chores/chores-01.md#ochid-other-change-id)
  - [ChangeID path syntax](./notes/chores/chores-01.md#changeid-path-syntax)
  - [.vc-config.toml](./notes/chores/chores-01.md#vc-configtoml)

## jj Tips for Git Users

Coming from git, start with these. One home per fact, so this section points rather than
repeats:

- [agent-data/jj.md](agent-data/jj.md): the project's quick reference (command basics, the
  working-copy `@` model, revset addressing) plus the dual-repo linking rules. Pinned and
  human-readable, and `agent-data/` holds the universal rule files, not agent-only material.
- The [jj docs](https://docs.jj-vcs.dev/latest/) and
  [Steve Klabnik's Jujutsu tutorial](https://steveklabnik.github.io/jujutsu-tutorial/): the
  maintained tutorials, and generic jj pedagogy lives upstream, not in this repo.
- `jj-tips.md` in the template repository (path recorded in custom.md): the family's worked
  tutorial with terminal transcripts, e.g. why `jj log` shows fewer commits than `gitk --all`
  and how force-pushes look in jj.
- [Read a change in gitk at full context](agent-data/jj.md#read-a-change-in-gitk-at-full-context):
  what gitk's New version, Old version and Diff views each show once the context is raised past
  the longest file, and how to read a whole range that way.

## The session lock

An optional agent-files rule, off in this workspace since 2026-10-13: while an agent session runs
it holds an exclusive `flock` on `.agent-running` at the workspace root, so a second session
started in the same workspace stops at its acquaint instead of working beside the first. Without
it, two sessions in one workspace lose no data but leave a wrong record, and keeping to one
session per workspace is the user's job ([What two sessions do with no
lock](notes/session-lock.md#what-two-sessions-do-with-no-lock)). It needs Linux's `flock` tool:
macOS does not ship it and Windows has neither the tool nor the call.

The instruction an agent follows is the entry in
[agent-data/session-lock.md](agent-data/session-lock.md#the-instruction), the set's copy, and the
design, the tests, and why it was turned off are in [notes/session-lock.md](notes/session-lock.md).

### Turning it on

1. Copy the entry in [The instruction](agent-data/session-lock.md#the-instruction) into
   `custom.md > ## Project conventions and overrides`, first in its list.
2. Add `/.agent-running` to the work-repo's `.gitignore`.
3. Start a new agent session. An edit to the instruction reaches only the sessions started after
   it, so a running session goes on without the lock.

Turning it off is undoing both edits, and the next session starts without it.

### Checking that it works

- The session's acquaint begins with `flock -xn .agent-running true`, run alone, and the session
  says "Lock taken." once it has started its holder, `flock -xn .agent-running sleep infinity`,
  as a background command.
- From a shell at the workspace root while the session runs, `flock -xn .agent-running true;
  echo $?` prints `1`, the lock held, and `fuser -v .agent-running` names the holder, a `flock`
  and its `sleep`. With no session running the same probe prints `0`.
- A second session started in the workspace and told "acquaint" responds "Another session holds
  `.agent-running`, stopping." and runs no further command.
- When the first session exits, its holder exits with it, and the probe prints `0` again.

Two known faults, neither fixed ([Turning it on
again](notes/session-lock.md#turning-it-on-again)):

- A session that has forgotten it holds the lock probes again at a reacquaint, fails against its
  own holder, and stops as if another session held it.
- A session that is killed rather than ended can leave the sandbox's empty placeholder files on
  disk, the holder being a background command ([The sandbox's placeholder
  files](notes/session-lock.md#the-sandboxs-placeholder-files)).

## Testing

The repo ships two flavors of tests:

- **Unit tests**: `#[cfg(test)] mod tests { ... }` blocks inside `src/*.rs`. These call
  library code directly (no subprocess spawn) and run fastest. The dual / POR fixture tests under
  `src/init.rs::tests` build throwaway workspaces by invoking `init::init` as a function.
- **CLI subprocess integration tests**: files under `tests/`. These spawn the `vc-x1` binary that
  Cargo built, and its absolute path lives in the `CARGO_BIN_EXE_vc-x1` env var that Cargo sets at
  compile time, which `env!("CARGO_BIN_EXE_vc-x1")` reads and bakes into the test binary as a string
  literal. Argument parsing, exit codes, and stdout/stderr are all exercised end-to-end. Each
  subprocess gets a `HOME` override so the user's real `~/.config/vc-x1/` can't leak in or get
  clobbered.

Run everything with:

```bash
cargo test                 # unit + integration
cargo test --bins          # unit tests only, no binary spawned
cargo test --test cli_init # one integration test crate
```

### Acceptance fixtures

The lookup's tests run over pre-created dual workspaces with documented relationships, one per
name under the directory the work side's `[test] fixtures` key names, `.fixtures` here, inside
the workspace and gitignored. The fixture tests are `#[ignore]`, so `cargo test` passes on a bare
clone and `cargo test -- --include-ignored`, the full validation, runs them. A test whose fixture
is absent panics, naming the directory and the command that builds the fixture there, so a missing
fixture fails rather than passes.

- `dr-1`, `dr` for dual repo, is the simple one-to-one shape: a work repo and its agent repo at
  `.claude`, laid out as `vc-x1 clone` lays a dual workspace out, run through four cycles by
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

## Support

Helper scripts for maintaining this repo's docs and examples live in [`support/`](support/), and see
[support/README.md](support/README.md).

### gen-exmpl-1-3.sh

Regenerates the captured transcripts for [Testing the ochid-trailer
guard](#testing-the-ochid-trailer-guard) by running the two examples against a throwaway init
fixture and printing the `$ command` + output blocks ready to paste. Details: [Gen Example 1 - 3
output](support/README.md#gen-example-1---3-output).

## Thoughts for the future

Forward-looking design discussion lives in [`notes/forks-multi-user.md`](notes/forks-multi-user.md):
forking the dual-repo workspace, multi-user collaboration, multi-line `ochid:` trailers, bot-repo
size and scaling thresholds, URL-shaped per-user repos for distributed projects. Treat as a design
reference, not a status doc, and most of what's there is forward-looking, not yet implemented.

## Contributing

The project's tasks, how to build, test, and install it, are in
[CONTRIBUTING.md](CONTRIBUTING.md), with what an agent working here reads beyond the agent-files.

The tool's internal structure (module map, the CLI-args / ops-`Context`+`Params` split, the
subcommand model, and the two in-flight migrations) is described in
[ARCHITECTURE.md](ARCHITECTURE.md). Start there to orient.

The agent-facing cycle workflow (opening / commits / closing, the per-rung flow with `vc-x1
validate`, commit description shape, ochid trailers, pushing) is AGENTS.md's
[Cycle protocol](AGENTS.md#cycle-protocol).

Bot-facing conventions are canonical in [AGENTS.md](AGENTS.md) (hard rules + file map), its
`agent-data/` satellites, the project's layer [CONTRIBUTING.md](CONTRIBUTING.md), and a
workspace's local layer `custom.md`, gitignored:

- [Notes file conventions](agent-data/notes.md): Todo format, Reference numbering, Notes references
  (`[[N]]` citation style), Markdown anchor links, Retiring Done entries, and Chores conventions
  (section headers / Done entries exact-title rule, content rules, `Commits:` line format).
- [Prose form](agent-data/prose.md#prose-form): intro + bullets shape for long-lived prose (commit
  bodies, chores, doc comments).
- [Code conventions](agent-data/code.md): doc comments on every file / fn / method, `// OK: ...` on
  `unwrap*` calls.

Task tracking and release details: near-term tasks in [TODO.md](TODO.md), per-release details in
`notes/chores/chores-*.md`, and notes-specific formatting rules in
[notes/README.md](notes/README.md).

### No process spawns

vc-x1 runs jj and git through the jj-lib and gix libraries, never by spawning the `jj` or `git`
binaries, with one temporary exception named below. The ban is enforced, and the exceptions are
not: there is no allowlist. What exists is
three things, and it pays to know which is which.

- **The ban is config.** `clippy.toml` lists `std::process::Command::new` under
  `disallowed-methods`, and `Cargo.toml` sets that lint to deny, so a bare call anywhere fails
  `cargo clippy`, which `cargo xtask validate` runs.
- **An exception is an attribute.** Clippy has no way to list permitted sites, so the only grant
  is `#[allow(clippy::disallowed_methods)]` on the call itself, with a comment naming the entry
  it claims. Ten sites carry one today.
- **The register is prose.** The numbered comment at the top of `clippy.toml` names the five
  kinds of spawn that are permitted and why: the `jj -V` version probe, init's
  `gh` calls, the test helpers and the CLI tests' launcher, validate and build running the
  configured commands, and sync's remote look, `git ls-remote` and a `git fetch` that moves no ref. The
  last is the one spawn of `git`, and is temporary: jj-lib has no query for the commits a
  remote's bookmarks are on, and the entry closes when it offers one. Nothing checks the
  register against the attributes. A site with an attribute and no
  entry passes the build and is a review finding.

To see every granted site:

```bash
rg '^\s*#.allow.*disallowed_methods' -A 1
```

jj-lib's own git children, the network legs of fetch, push and clone, are jj-lib's business and
no lint here sees them.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or
  http://apache.org/licenses/LICENSE-2.0)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the
work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any
additional terms or conditions.
