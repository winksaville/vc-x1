# Todo list

This file contains near term tasks with a short description and reference links to more details.
Its shape is [Todo format](agent-data/notes.md#todo-format).

The other files are listed in [zTOC.md](zTOC.md).

## Continuation notes

Where the agent was, for the agent that comes next. Ephemeral, never a record, read first at
acquaint, acted on, and reset to `_None._` by the reader.

- **feat: push only publishes** is closed, a trapezoid on `main`, and its Land is wink's go
  (2026-12-02). The next session checks: `main` at its closing, the bookmark
  `feat-push-only-publishes` gone locally and on `origin`, and the installed `vc-x1 -V` at the
  landed commit.
- Asked in that cycle and not answered: whether "sent" should be "pushed" throughout, and whether
  the cycle block's attribution marks return as dates alone. This cycle's Todo entries open
  `(<date>, from **<cycle>**)`, the name left out, and older entries keep theirs for a later sweep.
- Found in that cycle and left: the work-repo has a divergent change, `vznzonllovrk`,
  **agent-files(adoption): v0.2.0** of 2026-09-04, one copy on `main`, wink's to decide.
- Wink's hand-test workspace of that cycle, `~/tmp/tv0-38-4-d5a4`, with its symlink in
  `~/.claude/projects/` and bare repos in `~/tmp/remotes`, wink's to remove.
- The checkout `../vc-x1-messages` was found at a detached `b1af8df`, one behind its `origin/main`,
  and left as found.
- The messages: our `m-13-3`, `m-14-1`, and `m-15-1` were pushed. `m-15-1` owes a line giving the
  sha-link of **feat: a clone per member, the remote as the mutex**, which `main@origin` now holds,
  wink's to say when, and `m-13` is io-uring-x1's to close.
- The rename test workspaces, left for wink (2026-11-29): `~/tmp/t31-gh-pub2`, its directory
  `t31-gh-pub2`, its remotes `winksaville/t31-gh-pub2.work` and `t31-gh-pub2.agent-session`, its
  agent directory `.agent-session`. Its earlier renames predate the former keys, so `check desc`
  there flags their commits until the old URLs are added to `[remote] work-former` and
  `agent-former` by hand. Also `t31-gh-priv2` and `t31-gh-priv2.agentsession`, private, with
  `~/tmp/t31-gh-priv2`, and `~/tmp/t31-6-b` with its bare repos in `~/tmp/remotes`: `repo delete
  --local-repos --yes` removes the last, and the GitHub ones are `gh repo delete`'s.
- `zc-ring-x1`'s agent directory is still `.claude`, wink's to rename with `repo rename
  zc-ring-x1/.claude .agent-session`, no session open there. Its `.claude/settings.json` and
  `settings.local.json` leave with the agent repo, so a new `zc-ring-x1/.claude/` for them, and its
  `.gitignore` line, are wink's call, and `winksaville/zc-ring-x1.claude` is a former name to add.
- Toward **agent-files(proposal): v0.3.1** (wink, 2026-11-27, ordered 2026-11-29): the prep
  cycles first, each its own cycle under a Conventional title, then the proposal as one commit.
  They are the `## Todo` entries above the proposal's, in order, set by **chore: the Todo is
  ordered for agent-files v0.3.1**, and **feat: vc-x1 desc describes a pair in an editor** joined
  them, just above the proposal, at wink's word (2026-12-02).
- **feat: init copies a file set and finishes what it starts**'s closing was not reviewed before
  its commit, by wink's word, so his review of it, the `README.md` sections **The file set** and
  **A directory a Claude Code session was started in** among it, comes after the Land, and a fix
  is a cycle on top.
- Wink's hand test of that cycle, outside the agent's sandbox: `vc-x1-dev init ../hello`, with
  `--test-repo` and then to GitHub with `--private`, in a directory a Claude Code session was
  started in. The preflight refuses first, naming `~/.claude/projects/<mangled-path>`, and with
  that directory moved aside init needs no `--adopt` and commits nothing of `.claude/`.
- A scratch home for a rehearsal or an `init` in the agent's sandbox: `HOME` and `XDG_CONFIG_HOME`
  at a directory holding a jj user (`[user] name` and `email` in `.config/jj/config.toml`), so
  `init`'s symlink lands there: `HOME=<scratch>/home XDG_CONFIG_HOME=<scratch>/home/.config
  scripts/cycle-rehearsal.sh <scratch>/run`.
- Wink's test workspaces `~/tmp/tv-0-85-25-5-1ead2` and `~/tmp/tv0-85-26-9-37bc`, with their
  symlinks in `~/.claude/projects/` and bare repos in `~/tmp/remotes`, are **feat: the new cycle
  flow**'s hand test, wink's to run outside the agent's sandbox: `vc-x1-dev repo delete -s b
  --dry-run <dir>`, then `--local-repos --yes`. `~/tmp/t29-3-8c8d` is **feat: init copies a file
  set and finishes what it starts**'s, made at its `agent-files` rung's review.

## In Progress

A cycle's record has one home at a time, and while the cycle runs this is it. The block's shape is
the specimen in [cycle-model.md](agent-data/cycle-model.md), and the rules are in [The In Progress
block](agent-data/notes.md#the-in-progress-block).

_No cycle currently in progress._

## Waiting

Important work that cannot start yet. Each entry names what it waits on, in a form that can be
checked, and the rank it takes in `## Todo` once unblocked. Every opening checks each condition
and promotes what is met ([Opening](AGENTS.md#opening)).

- **vc-x1 refuses its deprecated tasks and check names.** (wink + agent, 2026-11-17, from **feat:
  the project's tasks move to cargo xtask**) `vc-x1 validate`, `build`, `run`, and `install`, the
  `validate-<what>` checks, and the `[validate]`, `[build]`, `[install]`, and `[profile.*]` tables
  are deprecated, each warning and still working. Refuse each, naming its replacement, delete the
  code behind the four commands, `validate.rs`, `build_cmd.rs`, `run_cmd.rs`, `install_cmd.rs`, and
  `command_list.rs`, and make the tables `check config` findings.
  - Waits on: every member of the family, iiac-perf, zc-ring-x1, io-uring-x1, and the template,
    replying in the thread that announced the move that it has migrated.
  - Place when unblocked: first.
- **Retire the frozen history: `notes/chores/` and `notes/done.md`.** (wink, 2026-08-27) They
  are frozen and no longer grow, and the agent-repo transcript plus git history hold what they
  hold. Delete both in one cycle, after a sweep turns every link into them (Todo entries, the
  backlog, rationale.md, the other members' messages) into a permalink at the SHA before the
  deletion.
  - Waits on: **`vc-x1 closed "<title>"`** landed, and the session viewer good enough to read
    a cycle's record from the transcript.
  - Place when unblocked: first.
- **Sync's remote look stops spawning git.** (wink + agent, 2026-10-09) Sync learns where a
  remote's bookmarks are by spawning `git ls-remote`, and downloads the commits of the ones that
  moved by spawning a `git fetch` that moves no ref, the sixth entry of the spawn register in
  `clippy.toml` and the one spawn of `git`. Replace `git_command` and its two callers in
  `src/jj/session.rs` with jj-lib's query, delete the `#[allow]`, and close the entry.
  - Waits on: jj-lib's public API offering that query. Neither 0.45.1 nor 0.46.0 has one:
    `rg -i 'ls.remote' src/` in the jj-lib source prints nothing, and its git subprocess layer is
    `pub(crate)`. An upstream feature request, once filed or found, is named here.
  - Place when unblocked: first, being one function.
- **lookup matches a line to its write by content.** (wink + agent, 2026-10-26) lookup resolves a
  line through blame to its commit and the commit's `ochid:` trailer to its agent partner, with
  the agent commits inside a time tolerance as candidates when there is no trailer. In one
  person's workspace the trailer is exact. In a shared repo it fails: a squash or rebase merge
  leaves blame on a commit no trailer names, and a trailer that survives may point into an
  agent-repo the reader cannot reach. Time fails too, many contributors' commits inside any
  tolerance.
  - The key that survives squash, rebase, and cherry-pick is the text: each transcript records
    what every Write and Edit put into a file, so a line is matched to the call that wrote it
    with no commit between. **dr1_every_committed_line_finds_its_transcript_write** checks a
    part of it. The layering: the trailer when it resolves, the content when it does not, time
    last.
  - What makes it hard: a line changed after the write, by a person or `cargo fmt`, needs a
    fuzzy match, a common line (`}`, `Ok(())`) needs its hunk for context, and every
    contributor's transcripts must be reachable and indexed, a privacy question as much as a
    technical one.
  - Waits on: **Cycles in a shared repo, by fork and pull request** opening, since the need
    arises there.
  - Place when unblocked: directly after it.

## Todo

Entries are in priority order, the first highest, and reprioritizing is moving an entry. Each is a
`###` heading, so a citation is a link to its anchor. Long-tail entries live in
[todo-backlog.md](notes/todo-backlog.md). Use the [Prose form](agent-data/prose.md#prose-form).
Deeper detail goes in a `notes/` design file (link via `[N]` ref).

### Land validates and installs before the main push

(wink, 2026-09-01) The first Land under the rule ran the full validation, with its install, after
the name restore and before the `main` push, rather than jj.md's step 4 after it, so the plain
binary came from the commit `main` was about to carry and the pre-push window with a stale `vc-x1`
closed. Write that order into Land, with the note that a single-step draft's validation installs
under the plain name and a later conversion to multi-step leaves that install behind until Land. A
convention change, paired with the entry above.

### fix: target/ stops growing a build directory per build state

(wink + agent, 2026-11-28, found when the disk filled at **feat: repo commands take the whole
workspace**'s first rung) `target/debug/build/vc-x1` held 2151 hashed directories, 33G of a 63G
`target/`, dating from 2026-11-13, and the root filesystem reached 100%, so a full validation
failed writing its log. One validation on a clean `target/` made 34 of them, 698M.

- We think the cause is `build.rs`'s `rerun-if-env-changed` on `XTASK_BUILD_COMMIT` and
  `XTASK_BUILD_STATE`: every commit and every edit changes one, the build-script units rebuild under
  a new hash, and cargo never removes the old ones, so each rung's bump, `.dirty`, and install adds
  a set.
- **Solution**, open: the provenance reaches the binary without changing a unit's hash, a file the
  build script reads rather than an env it reruns on, or an `include_str!` of one written by xtask,
  or xtask prunes the stale directories after a build.
- **Acceptance check**: ten builds across ten commits and dirty states leave the directory count
  under `target/debug/build/vc-x1` what one build leaves, and `vc-x1 -V` still names each build's
  commit and state.

### commit --no-advance becomes --no-move

(wink + agent, 2026-10-30, from **bookmark takes create, delete, and move**, folded into **feat:
every required argument is a positional**, which left this item) `commit --no-advance` keeps the
bookmark from moving to the new commit. It becomes `--no-move`, the word `bookmark move` uses, the
old flag refused naming it.

- `commit` alone takes it, so the change is `src/commit.rs`, its tests, and the README's `commit`
  section.

### The help lists subcommands and options in alphabetical order

(wink, 2026-10-22) `vc-x1 --help` lists the subcommands in the order of the `Commands` enum in
`src/main.rs`, which is the order they were added: `agent-files`, `version`, `chid`, ... `config`
after `squash-push`, `commit` after `push`. A reader looking for one scans the whole list.

- Alphabetical order keeps the pairs together, `build` and `build-dev`, `install` and
  `install-dev`, the `validate-*` commands, and `fix-desc` beside `fix-todo`, and parts the cycle's
  `commit`, `push`, and `squash`.
- The alternative is groups by purpose, reading, checking, building, the cycle's commands, which
  clap draws only with a heading per group.
- Options too (wink, 2026-11-28, raised to second): each command's `--help` lists its options in
  the order their fields are declared, so the same flag sits in a different place from one command
  to the next. Sorted by long name, `-h` and `-V` kept last as clap puts them, a flag is found where
  the alphabet says.
- We think clap sorts subcommands alphabetically with `next_display_order = None` on the `Cli`
  command, which leaves the enum's order alone, and options by `next_display_order = None` likewise,
  or `display_order` on each.

### A hyphenated subcommand becomes a command and a flag

(wink, 2026-11-04) Every hyphenated subcommand becomes `<cmd> --<option>`, wink's preference, so
`validate-config` is `validate --config`, and the `validate-*` commands are one `validate`. 0.80.6
went the other way, `config --validate` to `validate-config`, a mistake by wink's word.

- Today's: `validate-agent`, `validate-desc`, `validate-config`, `validate-anchors`,
  `validate-todo`, `fix-desc`, `fix-todo`, `squash-push`, `move-bookmark`, `delete-bookmark`,
  `agent-files`, and `agent-session`.
- `validate` runs the `[validate]` lists today, `--fast` choosing one, so the checks join it as
  flags beside that, and what bare `validate` runs is decided with **validate takes any profile**.
- `move-bookmark` and `delete-bookmark` are **feat: every required argument is a positional**'s,
  which folded in **bookmark takes create, delete, and move**, and
  `squash-push` and the two nouns, `agent-files` and `agent-session`, are asked about first.
- The old names go outright, as **Drop the retired flags, subcommands, and positionals** says.
- Every doc naming one changes with it, among them `agent-data/cycle-model.md` and `vc-config.md`,
  which still name `config --validate`, and the `wt5` agent took it from there (2026-11-03).

### feat: a command run as a step reports to its caller

(wink + agent, 2026-11-29, found by wink's `repo rename` of `t31-gh-pub2`'s agent side at **feat:
repo commands take the whole workspace**'s rung 4) A composite command's output is the output of
every command it runs: `repo rename` printed `commit agent: ...`, `push work: ...`, and
`squash-push: ...` lines beneath its own, since `commit`, `push`, and `squash-push` log at `info!`
as the commands they also are. `cycle close --land` and `cycle land` likely do the same.

- **Solution**, open: a command run as a step reports to its caller, its own lines at `debug!`
  (shown by `-v`) and its outcome returned, the caller printing one line for it. A quiet flag on the
  step's params, or a log level scoped to the call.
- **Principle**, to write where the code rules are: by default a command prints what changed and
  what is the user's to decide, and under `-v` how it did it. A failure names its step whatever the
  level.
- **Acceptance check**: `repo rename` and `cycle land` with no `-v` print their plan and one line
  per outcome, no nested command's lines; with `-v` they print as today.

### feat: status and list print @ and @- alike

(wink + agent, 2026-11-19, split from **feat: one cycle flow, plan, rungs, close** 2026-11-20)
`vc-x1 status` and `vc-x1 list` print the same commit differently, `status` the change and commit
ids and `list` the change id and ochid, at different lengths, and `list` reads `.` without `-s`
where `status` reads the work-repo, so neither confirms what the other shows. Likely a single-step
cycle.

- **Solution**: one commit line, the change id, commit id, ochid, bookmarks, and description, made
  by one formatter both commands call. `vc-x1 status` prints each repo's lines as `jj st` does, its
  short ids and spacing, its per-repo labels and verdict line kept. `vc-x1 list` prints as `jj log`
  does, the graph, author, and timestamp added, one section per repo under `-s b`. Both default
  `-s` to `work`, found by the workspace, and `list`'s `-n` to 2, so a bare `list` shows the `@`
  and `@-` a bare `status` shows.
- **Acceptance check**, in a fresh `vc-x1 init` workspace with the cycle's dev build:
  - `vc-x1 status -s w` and `jj st` print the same lines for the repo, and `vc-x1 list -s w -r
    <revset>` and `jj log -r <revset>` the same lines, each commit line with its ochid added after
    the commit id.
  - From the workspace root and from a subdirectory, a bare `vc-x1 list` shows the work-repo's `@`
    and `@-`, the two commits a bare `vc-x1 status` shows.
- **`status` and `list` agree**: both default `-s` to `work`, and a bare `list` shows `@` and `@-`,
  `-n 2`, the commits `status` shows. Their other options and the other commands' are left for
  later cycles.
- **Both show three ids**: each commit's change id, commit id, and ochid, jj's two and vc-x1's
  pairing, the ochid empty on an uncommitted `@`.
  - jj's two alone would drop the pairing, the one thing vc-x1 adds to a dual repo, and the change
    id and ochid alone would drop the commit id `jj st` shows.
- **One title** (wink, 2026-11-19): "print @ and @- alike", the point being consistency between
  the two commands, not likeness to jj.
- **The nearest bookmark, with its distance** (wink + agent, 2026-11-21): a commit line names the
  bookmarks on the commit, `main`, as today, and with none on it the nearest below, `main+N`, N
  commits down, the closest first, as a shell prompt's `(main+1)` does, and nothing when no
  bookmark is below. Mid-cycle the agent-repo, which carries no cycle bookmark, then reads
  `main+6` where it reads nothing today, and after a local Land a lagging agent `main` shows, as
  wink's test workspace showed it (**fix: a local Land moves the agent main in every case**).

### feat: a plain repo is read, a workspace is dual

(wink + agent, 2026-11-28, found by wink's `vc-x1-dev init por1 --scope por` at **feat: repo
commands take the whole workspace**'s rung 2) The single-repo workspace `init --scope por` makes, a
`.vc-config.md` with `[repos] work` alone, has no protocol behind it: the agent-files' core is the
dual-repo model, and its config's optional block offers `[squash-push]` and other tables that do not
apply. `-s p` reaches every writing command, which carries most of the 54 `RepoScope::Por` arms
across 29 files.

- **Solution**, wink's:
  - A plain repo is a jj repo with no `.vc-config.md` up the tree, and the read-only commands,
    `list`, `show`, `desc`, `chid`, and their kind, default to `p` there, as today, no `-s` needed.
  - `-s p` is the read-only commands' alone. In a dual workspace it reads the one repo as it is,
    the config ignored. A writing command refuses `-s p` and refuses a plain repo, the `repo`
    commands already doing so from **feat: repo commands take the whole workspace**, whose
    refusal the rest reuse.
  - A config with `[repos] work` alone is an error for every command but a read under `-s p`, its
    message naming the ways out, the config deleted or an agent repo added. `init --scope por` is
    retired.
  - The error is raised in one place, `default_repo_scope` and `configured_bot_dir`, where a config
    with no agent reads as `p` today.
- **Also**: init's optional block comments its table headers, so a table of commented keys is not
  an empty table, and init's summary names the work repo's directory, not its remote.
- **Open**: whether a command adds an agent repo to a single-repo workspace, the error's other way
  out. We think none does today.
- **One spelling**, from **One spelling for a workspace's two shapes** (wink + agent,
  2026-10-09), folded in by **chore: the Todo is ordered for agent-files v0.3.1**: the tree names
  the shape five ways, dual-repo, dual workspace, POR, single-repo workspace, and
  `is_work_only()`, which [One spelling per term](agent-data/prose.md#one-spelling-per-term)
  forbids. With a plain repo and a dual workspace the only shapes, the cycle picks one spelling
  for each and the code's names follow.
- **Acceptance check**: a read with no config defaults to `p` and runs; every writing command
  refuses `-s p` and a plain repo, naming why; a work-only config is refused by every command but a
  read under `-s p`; and `init --scope por` is refused as retired.

### The code says agent where it still says bot

(wink, 2026-09-21) 0.80.0 renamed the bot side to the agent side in the config and on the CLI, and
the code kept the old word: about 314 `bot_` and `Side::Bot` identifiers across `src`. A reader
meets both words for one repo, and output a user reads still carries the old one.

- Output first, since a user reads it:
  - `clone`'s summary prints `Bot repo:` (`src/clone.rs`).
  - `push`'s stages are `commit-bot` and `squash-push-bot`, and it prints `restored bot repo`.
  - `push` prints `.claude had no pending changes` whatever the agent repo's directory is, which is
    wrong as well as old.
  - `fix-desc` says `no bot side`.
- Then the identifiers: `Side::Bot`, `is_bot_dir`, `write_bot_config`, `bot_dir` and its kin, and
  the `bot_session` and `validate_bot` modules.
- Out of scope: the old-config code in `src/legacy_vc_config.rs`, whose `bot` spellings are the old
  names it rejects, and the `--scope bot` rejection, which names the old value on purpose.
- `create_dual` in `src/init.rs` was renamed by **feat: init defaults to .agent-session**, as the
  first function its rung rewrote.

### docs: each command's -s help names the scopes it takes

(wink + agent, 2026-10-26) Every command's `--scope` help writes the scopes out, `w|work`,
`a|agent`, `b|both`, `p|por`, and clap then repeats the long names as `[possible values: ...]`,
since the parser declares them for completion. A command taking a subset reads worse:
`validate-desc` lists four, says "`p` refused", and clap prints three. `delete-bookmark --skip`
names its two values and clap repeats them. Found at **feat: vc-x1 land**, whose `land` and
`merge` `-s` help it fixed, `-h` naming only the scopes taken and `--help` why the others are
refused.

- The README's `### Write scopes` table, written by **feat: vc-x1 land**'s docs rung, is the list
  the help is checked against.
- `hide_possible_values` on every `--scope` and on `delete-bookmark --skip`, the help text the one
  list, being the one with the short forms.
- `validate-desc`'s `-h` names `w|work`, `a|agent`, or `b|both`, and `--help` says why `p` is
  refused, in `land`'s and `merge`'s form.
- `tests/cli_complete.rs` still offers each command's scopes, since the values are hidden from
  help alone.
- Whether the `bookmark` commands' default of `-s w` should change, a `push` defaulting to `-s b`
  and a `bookmark delete` to `-s w` though the two are used together. Since **feat: push only
  publishes** a push names each bookmark's repo, the work-repo's when no label says, so a name is
  no longer made in both, and what is left is whether the two defaults should agree. Moved here
  from **feat: bookmark delete can delete on the remote alone**, which that cycle finished.

### feat: the bookmark is made first

(wink + agent, 2026-11-19, split from **feat: one cycle flow, plan, rungs, close** 2026-11-20) A
cycle's bookmark is made by `cycle --open`, which also names it from the title and moves the
title's `## Todo` entry, so a bookmark cannot be made before the title is known, and the habit of a
bookmark first, which keeps a commit or push from reaching a shared line, `main` or a release
branch, has no command of its own. `cycle --status` finds the bookmark by the title's slug alone,
so one named by `--bookmark` is not found. The stage names below are the ones **feat: one cycle
flow, plan, rungs, close** lands, `--open` becoming `cycle plan`.

- **Solution**: `vc-x1 bookmark` with the subcommands `create`, `delete`, `rename`, `move`, and
  `list`, `create` with no name making a provisional `cycle-<ts>`, so a bookmark is the first thing
  made, before any title. `cycle plan` inherits the bookmark it finds on `@`, refusing one that
  tracks a remote, and records its name, which a bare `cycle status` reads. The agent-files say the
  bookmark is made first, provisional while its name is unsettled, and why: no shared line is
  written by accident.
- **Acceptance check**, in a fresh `vc-x1 init` workspace with the cycle's dev build:
  - `vc-x1 bookmark create -s w` makes `cycle-<ts>` on `@`, and `cycle plan --title "<title>"`
    inherits it, writing its name into the record, and a bare `cycle status` names it.
  - `vc-x1 bookmark rename -s w cycle-<ts> <name>` moves the bookmark and the record's name, and a
    bare `cycle status` names `<name>`.
  - `cycle plan` refuses on an `@` carrying two local bookmarks, naming both, and on one carrying a
    bookmark that tracks a remote, `main` moved onto it.
- **`cycle plan [TODO]` picks the Todo it plans** (wink + agent, 2026-11-21, from **feat: one cycle
  flow, plan, rungs, close**): a new workspace starts with an empty `TODO.md`, its first Todo is
  written, and `cycle plan` names the entry to plan, its heading the cycle title.
  - Bare, no argument, the top `## Todo` entry, the list being in priority order.
  - A number, an offset into `## Todo`, `1` the top.
  - Anything else, consecutive words of a title, whole words and case ignored, so `cycle plan
    "squash refuses"` finds **feat: squash-push refuses an agent push that names unpublished
    work**. More than one match, or none, is refused, listing the candidates with their offsets.
  - Each is confirmed with the user, the entry's title shown, unless `--yes`, which the agent
    passes only with the user's approval, as for `push --yes`. Without a tty and without `--yes`
    it is refused, nothing made.
  - `--title` stays for a cycle with no entry, the empty scaffold, and is refused beside `TODO`.
  - `vc-x1 todo list [START] [-n COUNT]` prints the `## Todo` entries numbered, a line each, the
    offset and the title, so the number seen is the number `cycle plan` takes (wink + agent,
    2026-11-21). A command of its own rather than `cycle plan --list` (wink), since listing the
    Todos is no stage of a cycle and is wanted outside one.
    - `START` is the first offset listed, each line keeping its own number, `1` by default, and
      one past the end lists nothing and says so. `-n, --count` is how many, `-n` as on `list`
      and `status`, every entry by default, 155 today, so `todo list -n 3` is entries 1 to 3 and
      `todo list 4 -n 3` entries 4 to 6. `--count` and not `--number`, which every line and
      `START` already are (wink, 2026-11-21). No `-s`, the command reading the work-repo's `TODO.md`
      alone and `-s` being the scope everywhere else, and `-R` says which workspace.
    - It is made from `TODO.md` each time and nothing is stored: reading the file takes about a
      millisecond of a 53 ms `cycle ladder`, so a cache keyed on the file's time would cost more
      than it saves. What it saves is the agent's reading, the whole of `TODO.md` some 90k
      tokens.
- **Rungs, provisional**:
  - **feat: vc-x1 bookmark and its subcommands**, `delete-bookmark` and `move-bookmark` replaced.
  - **feat: cycle plan inherits the bookmark on @**, the record's name read by every stage, and
    the scaffold no longer claiming a `## Todo` entry when there was none.
  - **docs: the bookmark is made first**, Opening, Cycles run on a bookmark and its why, jj.md's
    Create, and `cycle-model.md`'s Who writes what.
- **A `bookmark` command, not a provisional `--open`**: making a bookmark is its own command, and
  `cycle plan` inherits it.
  - The state-recording Todo's design, `--open` without `--title`, a `### (untitled)` heading, and a
    later rename, kept the bookmark inside the cycle machinery, so the habit could not run without
    a cycle.
  - It follows jj's `jj bookmark`, so the names are the ones its users know, and it replaces
    `delete-bookmark` and `move-bookmark`.
- **A generated name is renamed by hand alone**: `create` with no name makes `cycle-<ts>`, `<ts>`
  UTC to the second in ISO 8601's basic form, and nothing renames it automatically.
  - The tool never renames a bookmark on its own, so no stage's output depends on whether a name
    was given or generated, and the record needs no `provisional` flag.
  - The cost accepted: a forgotten `cycle-<ts>` keeps its name until someone renames it.
  - `cycle plan` without an inherited bookmark or `--bookmark` makes `cycle-<ts>` too, or the
    title's slug as today, to be decided (wink suggested `cycle-<ts>`, 2026-11-20).
- **`rename` rewrites the record**: renaming the cycle's own bookmark rewrites the name the record
  holds, so a bare `cycle status` still finds it. `bookmark` knows the record for that one name
  and nothing else.
- **`rename` and `delete` of a pushed bookmark push**: free while local, and with an `origin`
  bookmark each is a push and takes approval.
- **A noun and its verbs** (wink, 2026-11-23): `bookmark create|delete|...` has the shape `repo
  delete` has, and `cycle` and `rung` have, so the hyphenated `delete-bookmark` and
  `move-bookmark` it replaces are the last verbs first.
- **No `set`**: jj's `set` is create or move, which is the move of a shared line the habit guards
  against. `list` is cheap and pairs with the `status` and `list` cleanup.
- **Scope**: `-s w` and `-s p`, `a` and `b` refused, since the agent-repo is a linear journal and
  carries no bookmark.
- **What `cycle plan` inherits**:
  - With `--bookmark <NAME>`, that bookmark when it is on `@`, else it is created.
  - Without it, the one local bookmark on `@`, a new one made when there is none, and refused
    over two or more, naming each.
  - Never a bookmark that tracks a remote, so a trunk moved onto `@` is refused rather than adopted.
- **The record holds the bookmark**: a `toml` block under the `###` cycle heading, `bookmark =
  "<name>"`, a subset of the state-recording Todo's cycle block, which that cycle extends rather
  than replaces.
- **No `--retitle` and no `(untitled)`**: with the bookmark made first, `cycle plan` runs once the
  title is known, so neither is needed.

### docs: code.md states vc-x1's command shape

(wink + agent, 2026-11-29) vc-x1 is the agents' primary tool, so its usage model is the
agent-files' at one remove, and wink wants it consistent and simple. `agent-data/code.md` holds no
rule for a command's shape: the draft's "Every argument is a flag" is gone and nothing replaced it,
so a new command is shaped by taste.

- **Solution**, open: a short section in `code.md`, each item the convention a cycle of this
  proposal makes true, citing it:
  - A required value is a positional when practical, from **feat: every required argument is a
    positional**.
  - A command is a noun and its verbs, no hyphenated name, from **A hyphenated subcommand becomes
    a command and a flag**.
  - Subcommands and options are listed alphabetically, from **The help lists subcommands and
    options in alphabetical order**.
  - A command prints what changed and what is the user's to decide, and `-v` how, from **feat: a
    command run as a step reports to its caller**.
  - A verb does one thing, a push only publishes, from **feat: push only publishes**.
  - A retired spelling is refused naming its replacement, until **Drop the retired flags,
    subcommands, and positionals**.
- **Open**: `commit --title --body`, kept two flags by wink (2026-11-28), looked at again as the
  convention is written, positionals if practical (wink, 2026-11-29).
- **Open**: an optional value's form. `check anchors` and `check todo` take their file as
  `--file`, refusing the retired positional, so the section says when an optional value is a flag
  and when a positional, found at **chore: the Todo is ordered for agent-files v0.3.1**.
- **Acceptance check**: the section exists, each item cites its cycle, and a command that departs
  from it is named there with why.

### feat: land is the landing, and cycle finish is the whole sequence

(wink + agent, 2026-11-29, at **fix: a local Land leaves both repos on the target**'s work `@`
rung) To land is to make the commits at the cycle's bookmark part of the target, by a merge or a
fast-forward, wink's definition. The Terminology stretches "Land" over the four steps sync,
integrate, publish, and install, so the word names pushing and installing too, and phrases like "a
Land made here" and "the Land's agent commit" mean a commit, a sequence, or the act, by context.
`land.rs` named the cycle's tip `target`, where the Terminology's target is the bookmark, renamed
`tip` in that rung.

- **Solution**, open: one word per step.
  - close: the cycle's last commit, a trapezoid's merge commit on the cycle's line, the target not
    moved, `cycle close <target>`.
  - land: the target moved to contain the cycle's commits, by fast-forward or `--merge`, `cycle land
    <target>`.
  - publish: the push of the target, both repos, `cycle push`.
  - finish: the whole sequence, sync, land, publish, and install, `cycle finish <target>`, wink's
    word (2026-11-29), "complete" already meaning shell completion and a pair's completion in
    vc-x1.
- The Terminology entry "Land" splits into land and finish, and each use of "Land" in the
  agent-files and the README is read for which it means, the act, the sequence, or the commit,
  the last becoming the landed commit or the landmark.
- **Open**: whether `cycle finish` runs the install the config names or stops and names it, as
  `cycle land` does today, the install being the project's task; and whether `cycle close --land`
  becomes `--finish` or stays the landing alone.
- **Acceptance check**: `cycle finish <target> -s b` syncs, lands, publishes, and installs or names
  the install, the Terminology defines land and finish apart, and no "Land" in the agent-files
  means a commit.

### agent-files(proposal): vc-x1 is the interface, jj the engine

(wink + agent, 2026-10-28) The rule **jj, not git** says version-control operations use jj, but in
a cycle the user does not and should not use jj. vc-x1 carries the model jj does not know, the
pair, the scope, the opening and closing, the trailers, and Land, with jj-lib as its engine.

- The rule becomes: in a cycle, version-control operations use vc-x1, and a reach for raw jj is a
  vc-x1 gap, filed as a Todo rather than written into the protocol as a workaround.
- Already said in parts: v0.3.1's **Warn rather than refuse** names raw jj as what "the tool exists
  to retire", and its re-describe rule retires `jj describe`. The bookmark moves by `jj git push`
  are what is left.
- Open: whether read-only jj, `jj log`, `jj st`, and `jj op log` for recovery, stays allowed as
  inspection and the escape hatch. The agent's suggestion is that it does.
- Part of **agent-files(proposal): v0.3.1** (wink, 2026-11-29), where it was its own proposal
  after it (wink, 2026-10-28), since vc-x1's usage model, consistent and simple, is the
  agent-files' at one remove.

### feat: a workspace made by init --from is a set

(wink + agent, 2026-11-25, from **feat: init copies a file set and finishes what it starts**) A workspace
made by `init --from <SOURCE>` holds the set's files and not the set: no `file-set.toml`, and none
of the templates its starters were read from, `scripts/vc-dr-apply-base/work/` in vc-x1. So it
cannot be the `--from` of another `init`, and `agent-files diff` and `copy` from it fall back to
the built-in list, where an adopter is meant to carry a copy of the set a new repo can start from.

- **Solution**, open: the manifest and the templates are part of what is copied, the manifest
  listing itself and its templates as verbatim, the templates then needing a home that is the
  set's and not vc-x1's `scripts/`, `agent-data/` or a directory of their own.
- **Acceptance check**: a workspace made by `init --from <vc-x1>` is the `--from` of a second
  `init`, the second workspace's verbatim files and starters identical to the first's as made,
  and `agent-files diff` between the two reads the manifest and names no difference.
- The built-in list in `agent_files::SetPaths` goes once every copy of the set carries a
  manifest.
- Bears on **Initialization leaves no bad link**, whose skeleton this makes part of the set, and
  on how much of `vc-dr-apply.sh` is left.

### refactor: xtask copy lists its files by file_set

(wink + agent, 2026-11-25, from **feat: init copies a file set and finishes what it starts**)
`xtask copy` walks `xtask/` by `xtask_cmd::files`, a list of files under a root made by code of its
own, where `file_set` now declares, resolves, compares, and copies such a list.

- **Solution**: `xtask/` is one verbatim directory entry, resolved and compared by `file_set`, the
  `Cargo.toml` member, the cargo alias, and the version comparison staying `xtask copy`'s own.
- **Acceptance check**: `xtask_cmd::files` is gone, and `xtask copy`'s tests pass unchanged.
- If xtask's own package comes to need the module, `file_set` moves into a crate of the workspace
  first.

### fix: a new workspace's manifest warns of an unused version

(wink + agent, 2026-11-23, from **feat: one cycle flow, plan, rungs, close**) `vc-x1 xtask copy`
into a directory with no `Cargo.toml` writes `NEW_MANIFEST` (`src/xtask_cmd/wiring.rs`), a
workspace of xtask alone whose `[workspace.package] version` is the version-of-record for packages
to come, xtask keeping its own. Until a member takes it by `version.workspace = true`, cargo 1.100
warns `unused field version in workspace.package` on every `cargo xtask`. Harmless, the version
read right, and the test reads stdout alone for it.

- **Solution**, open, each tried in a scratch workspace or not:
  - `[workspace.lints.cargo] unused_workspace_package_fields = "allow"` silences it, tried, and
    cargo then warns `missing_lints_inheritance` on every member without `[lints]`, xtask's
    manifest, copied verbatim, among them.
  - The version-of-record moves out of `[workspace.package]`, to `[workspace.metadata.xtask]` for
    one, which cargo does not check, `version` and `bump` reading and writing it there. Not tried.
  - No version until a package is added, `version` and `bump` refusing in a bare workspace.
- **Acceptance check**: `cargo xtask version` in a workspace `xtask copy` made from a bare
  directory prints the version and no warning, on cargo 1.100.

### feat: custom.md is committed or ignored, the user's choice

(wink, 2026-11-18, decided at the acquaint of 2026-11-27, an entry 2026-11-29) A prep cycle of
**agent-files(proposal): v0.3.1**, whose bullet on `custom.md` holds the rule: optional, read
first, and overriding, committed to share it with every clone or ignored to keep it private.
`AGENTS.md > custom.md` calls it one machine's today, and vc-x1's own is gitignored.

- **Solution**: the rule says what `custom.md` does and not how it is tracked, the suggestion beside
  it, and vc-x1 commits its own, its `.gitignore` line gone, what it holds read again first for
  what is one person's or one machine's.
- **Acceptance check**: `AGENTS.md > custom.md` and its rationale say committed or ignored,
  vc-x1's `custom.md` is tracked, and `agent-files copy` copies it only with `-c`.

### Dry runs interleave: commit, push, and sync

(wink + agent, 2026-10-26) `commit`, `push`, `sync`, and `squash-push` each run their dry run as a
branch of its own, an `if dry` that says the steps apart from the code that does them, so a check
or a step added to the real run is missed by the dry run unless someone remembers it. Found in
`land::run` while moving it out of `commit` in **feat: vc-x1 land**, whose dry run skipped the
conflict check, and fixed there.

- Each brought to the form `land::run` has: every check in both modes, and each step its line and
  then the step behind `if !dry`, no early return. A step that depends on a result a dry run does
  not make says it from the planned value and calls nothing.
- Takes **commit's dry run reports the push as the advance leaves it** with it, the same fault.

### commit's dry run reports the push as the advance leaves it

(agent, 2026-10-25) `commit --dry-run` plans the bookmark advance, then runs push's dry run, which
reads the bookmark where it is, since the dry run moved nothing, so a commit that advances a
bookmark reports publishing it at its old commit. Found at the acceptance check of **feat: vc-x1
commit takes a revision**, where the fixture's cycle bookmark was reported at the opening rather
than the draft.

- Push's dry run takes the target the advance would leave, or commit's dry run says the push
  without asking push.

### agent-files(proposal): dry runs interleave

(wink + agent, 2026-10-26) The dry-run form, wink's call over plan-then-run (2026-10-26), is a
convention of this codebase written nowhere, so a new command's dry run is shaped by taste. A
proposal adds it to `agent-data/code.md`:

- Checks never depend on the dry run, so it refuses what the real run refuses.
- Each change to a repo or remote sits under its own line, `if !dry { ... }`, so a step added
  brings its dry-run line, and no `if dry { ...; return }` precedes the steps.
- Why interleaving rather than a plan of steps run or printed: `sync` and `commit` decide later
  steps from earlier results, which a plan made up front would have to simulate, and one form
  everywhere outweighs a neater one in `land` alone.

### feat: wip carries a session to another machine

(2026-11-30, from **feat: push only publishes**) Work stopped mid-rung stays on the
machine it was done on: the work `@` is uncommitted, and the session is in the agent `@`. So a
session cannot be continued on another machine, a laptop the next day, without a commit that is no
rung's, and inside a cycle every commit is a rung's.

- The work `@` is pushed under a scratch name, `wip-<cycle>` or the like, and the cycle's bookmark
  stays where it is. The working copy is a commit already, so none is made and no rung's push is
  forced by it.
  - Weighed and left was `commit -s b --title "wip: <date>" --push`: it puts a commit that is no
    rung on the ladder, which has to be made the working copy again, and the next rung's push is
    then forced.
  - It is nearly `push -b wip-<cycle>=@`, which **feat: push only publishes** adds. The gap
    is the commit checks, which refuse a commit with no description, so a wip push describes `@`
    or is let past that one.
- The agent `@` is committed and its `main` pushed with it, since the session's files are in the
  agent-repo, where `~/.claude/projects/<mangled-path>` points.
  - The user runs it after `/exit`, not the agent, as At rest says of `squash-push`: Claude Code
    writes after the agent's last command, so an agent's push never holds its own last turn.
- The other machine resumes: a sync of both repos, the scratch commit made the working copy
  again, the same change, and the symlink made, then `claude -r`. The scratch name is deleted when
  the rung commits.
  - We think `claude -r` finds the session when the workspace is at another path there, the
    symlink giving that path's name the same files. A hand test on two machines confirms it.
  - Not carried are an ignored `custom.md`, `tmp/`, the hooks, and the dev build, each said by
    the resume.
- A shape to weigh: `vc-x1 wip -s b` for the first two and `vc-x1 wip --resume` for the third.

### feat: a bookmark is named per side

(2026-12-01, from **feat: push only publishes**) That cycle made `commit` and `push`
treat the work-repo and the agent-repo the same way: each moves or sends the nearest bookmark, or
one that is named. Two gaps are left.

- With `-s b`, `commit --bookmark <NAME>` names the work-repo's bookmark, and nothing names the
  agent-repo's.
- The agent-repo's `main` is still written into the code. A `rung commit` passes it by name, a
  Land moves it onto the partner of the work-repo's newest commit, `squash-push` sets it on `@-`
  and pushes it, and `sync` brings it up to date.

The proposal has two parts.

- A bookmark's name may say its side: `--bookmark work#xxx,agent#yyy`.
  - It is one idea for every option that names a bookmark, `commit --bookmark` and `push -b`
    among them, and not a special form of one option.
  - The side words are the ones `-s` accepts, so there is one spelling to learn.
  - It may be repeated, `--bookmark work#xxx --bookmark agent#yyy`, as `push -b` may.
  - The side is a repo label, marked by `#` as `push -b` marks it, since `=` is the commit's
    and a colon reads two ways in a revset. The whole form is `[<side>#]<NAME>[=<REV>]`, so
    `-b work#feat-x=@-` is the work-repo's bookmark `feat-x`, put on `@-`.
  - The cycle **feat: push only publishes** made the push half: `push -b` takes the side, and
    under `-s b` requires it. What is left is `commit --bookmark` and the defaults below. With a
    default for each side, a side that is not named could take its default and not be refused.
- The file `.vc-config.md` holds a default bookmark for each side.
  - The order is: the command line, then what a cycle's command knows, then the config, then the
    built-in default.
  - The value is a bookmark's name, or `NearestBookmark`, which means the nearest bookmark below
    the commit. The shipped file writes both keys out, `work = "NearestBookmark"` and
    `agent = "main"`, under `[bookmark]`.
  - The word is a legal bookmark name, so a bookmark really called `NearestBookmark` cannot be
    named this way. It is simple and an unlikely name for a bookmark, and we accept that.
    The docs say so where the value is described.
  - We weighed a word git refuses as a name, which no bookmark could be. A leading colon gave
    `agent::NearestBookmark` on the command line, a leading dot was too easy to miss, and `<` and
    `>` need quotes in a shell and are legal in a name besides.
  - A missing key means the built-in default, `main` for the agent-repo and the nearest for the
    work-repo. So a config file written before this change behaves as it did, and "leave the key
    out" could not also mean the nearest for the agent-repo, which is why the value exists.
  - The command line takes it too, `--bookmark agent:NearestBookmark`, so one command can
    override a default of `main` without an edit of the config.
  - The option `--no-advance` is unchanged. It moves no bookmark, which is a third thing, and it
    has no config value.
  - The agent-repo's default is `main`. So the name leaves the code, and each command above reads
    it from the config. A user who keeps the agent-repo's history on another bookmark changes one
    line.
  - With a default set, a bookmark the user makes above `main` in the agent-repo is no longer
    moved by a plain `commit`.
  - The work-repo's key is shipped as `NearestBookmark` and no name. A cycle's bookmark changes
    each cycle, and `AGENTS.md > ## Terminology` says a target is stored nowhere and never
    assumed.
  - A new key reaches `init`, `scripts/vc-dr-apply.sh`, the docs, and each adopter's config file.

### feat: a fix is squashed into an earlier work commit, which names each agent commit

(2026-12-02, from **feat: push only publishes**) A fix found after a rung is committed and pushed
belongs in that rung's work commit, but folding it in is several steps by hand, and the links
come out one-way.

- Today: the edits in review are set aside on a local bookmark, the fix is made on a new `@` over
  the rung's commit, `vc-x1 squash -s w` folds it in, and the set-aside commit is taken back. A
  fix for a commit below `@-` has no command at all.
- The agent side: the rung's agent commit is on the agent-repo's `main@origin`, immutable, so
  `squash` leaves it and the session's journal rides the next agent commit. `commit -s a --covers`
  makes an agent commit naming the work commit, but nothing adds its `ochid:` to the work
  commit, and a trailer is never written by hand.
- The proposal: one command squashes the work `@` into a named earlier work commit, `@-` by
  default, rebasing what is above it, and makes the journal its own agent commit, whose change
  the work commit's trailer then names beside the first, the 1:M shape `cycle close --squash`
  already leaves.
- A pushed work commit rewritten makes the next draft push a forced one, asked about as any is.

### agent-files(proposal): a term is defined once, at a line's start

(2026-11-30, from **feat: push only publishes**) `REV` and `REVSET` were used in the
help, the README, and the agent-files and defined in none of them, and a search for either found
uses alone. The agent-files have a form for a definition, a line opening with the term and a colon,
as `AGENTS.md > ## Terminology` writes "Cycle: ...", and no rule that says so, so a term is defined
by whoever thinks of it.

- The rule goes in `agent-data/prose.md`, beside "One spelling per term": a term is defined once,
  in the form `Term: definition` at the start of a line, so `rg '^Term:'` finds the definition and
  a plain search its uses.
- Weighed and left were markers of their own, `Term;`, `Term;;`, and `Term:;`. The prose form bans
  the semicolon, and the colon at a line's start already marks a definition.
- The protocol's terms stay in `AGENTS.md > ## Terminology`, and a term of another subject is
  defined in the file of that subject, as `REV` and `REVSET` are in `agent-data/jj.md`.
- A sweep finds the terms used and not defined, the option values of the help among them, and
  defines each or names the definition it leans on.
- Three words found in **feat: push only publishes** are replaced, not defined, since each is a
  second name for something that has one: "fold", a squash of the working copy into its parent,
  "journal", the agent-repo's working copy and the session's files in it, and "restamp", a
  rewrite of a description to update its `ochid:` trailer. That cycle replaced "fold" in
  `src/squash.rs` alone, so the code, the help, `README.md`, and `agent-data/jj.md` still hold
  all three, some in messages the tool prints.

### fix: cycle ladder takes a committed rung's new title

(wink + agent, 2026-11-25, from **feat: the new cycle flow**) `cycle ladder` refuses while a
committed rung's title is being reworked, its heading under `#### Rungs` no longer the title of the
commit on the branch, so a retitle needs `zTOC.md`'s ladder edited by hand.

- **Solution**, open: the ladder is made from the headings while a rework is under way, the rung
  whose commit no heading names reported and not refused, or the refusal names the way through.
- **Acceptance check**: a local rung's heading retitled, `cycle ladder` rewrites the ladder with the
  new title, and the rung's commit, re-described to it, is `(done)`.

### feat: rename refuses while a session writes the workspace

(wink + agent, 2026-11-28, at **feat: repo commands take the whole workspace**'s rung 3 review)
Claude Code appends each session's transcript through
`~/.claude/projects/<mangled-path>`, and a rename moves what that path reaches.

- We think a whole-workspace rename under a live session loses or splits it: the mangled name
  changes, the old symlink is removed, the rest of the transcript goes to a fresh directory under
  the old name, the rename's commit misses that tail, and the session's own directory is gone.
- We think an agent-side rename under one is likely fine: the symlink keeps its path and an open
  file survives a move on one filesystem, the risk a write between the move and the re-point.
- **First**, an experiment, so the guard is designed from facts: a session in a throwaway
  workspace, renamed whole and agent-side from another shell, and where its next lines land.
- **Solution**, open: `rename`, and `move` with it, refuses while a transcript under the agent
  directory changed in the last minute or so, a heuristic, `--force` its override and `--yes` not;
  or the session lock, [session-lock.md](agent-data/session-lock.md), when it is adopted.
- Until then the rule is a person's: close every session in a workspace before renaming it.

### feat: vc-x1 desc describes a pair in an editor

(2026-12-02, from **feat: push only publishes**) A title wrong after a commit, `def.txt` where
`ghi.txt` was meant, has no easy fix in a dual workspace. `jj desc` opens the editor on one repo's
commit, so the agent partner keeps the old title, and the trailers are text in the editor that one
slip deletes, a link lost that `vc-x1 fix-desc` repairs after. `vc-x1 squash --title --body`
rewrites both and keeps the trailers, but it squashes the working copies too and has the whole body
retyped on the command line. wink fixed a hand test's title by `jj desc`, and asked for this.

- **Solution**, open: `vc-x1 desc [-r REV]` opens `$EDITOR` on the work commit's title and body,
  `@-` by default, the trailers kept out of the text edited, and writes what is saved to the work
  commit and to its partner, the one its `ochid:` names, each restamped with its own trailers.
  Nothing else changes: no squash, no bookmark moved.
  - `--title` and `--body`, repeatable as paragraphs, for no editor, and the body wrapped at 75
    columns as every `--body` is.
  - `-s w` or `-s a` describes one side alone, and `-s p` a plain repo's commit.
- A published commit goes as `squash` does: a draft is rewritten with a warning, the next push of
  its bookmark forced, and one in jj's `immutable()` is refused without `--ignore-immutable`.
- Shapes other than 1:1 need deciding. An agent commit covering several work commits, `commit -s a
  --covers`'s, has a title of its own, so a work commit's new title may not be its. We think the
  partner takes the edit only when it names this work commit alone, and is otherwise left with a
  note.
- Whether `squash --title --body` keeps its re-describe once `desc` exists, a squash being one act
  and a description another, is the cycle's to weigh. `commit -r REV`, which describes a draft with
  no trailer yet, stays.

### agent-files(proposal): v0.3.1

(wink + agent, 2026-10-18, restructured 2026-10-20) Small rule fixes learned by running v0.3.0,
dead-end cycles defined, and the end of every rung and of Land reshaped, so that what the user
reviews is what is published. Follows **feat: vc-x1 commit, install, and run-dev**, whose commands
the rules below name. Each change is a `####` heading holding what is done, and its `#####` holds
why.

Adopted locally as the draft `v0.3.1-0`, vc-x1's agent-files since **chore: vc-x1 adopts the
agent-files v0.3.1-0 draft** (2026-11-03), and `v0.3.1-1` since **chore: vc-x1 adopts the
agent-files v0.3.1-1 draft** (2026-11-04), which wrote in what came after the first draft: **New
repos start from an adopter's rules**, **At rest leaves the tail for the next push**,
**Every unpublished rung's ocid is real before it is published**, **The user decides when each side
commits and publishes**, **Step 8 names the bookends**, and **The user chooses the dev build**.
`v0.3.1-2`, since **feat: the cycle record returns to TODO.md, indexed by zTOC.md, v0.3.1-2 draft**
(2026-11-04), adds **The record stays in TODO.md, and zTOC.md indexes it**, and **feat: vc-dr-apply
takes the active version and offers language skeletons** makes the working copy the default source
in **New repos start from an adopter's rules**, and **feat: the ladder lives in zTOC.md alone** adds
**The ladder lives in zTOC.md alone**, the one draft spanning those rungs by wink's call
(2026-11-04). The entry stays the proposal.

Gathered for the formal proposal (wink + agent, 2026-11-18), the draft at `v0.3.1-15`: the cycle
after **feat: the project's tasks move to cargo xtask** proposes `v0.3.1` to the family, bare, its
version the set's, and writes into this entry, each as a `####` change with its why:

- From **feat: the project's tasks move to cargo xtask**, its docs rung's `v0.3.1-16`: the tasks
  named by `CONTRIBUTING.md` and cited by name, `check` in place of `validate-*`, the review's
  word saying what follows the commit, the body's pointer as the heading's own line, nested
  subcommands allowed with `cycle`'s stages flags for chaining, and `zTOC.md`'s TOC linking the
  todo list.
- From **feat: one cycle flow, plan, rungs, close**, its docs rung's `v0.3.1-17`:
  - The stages as subcommands, `cycle plan start|commit`, `close`, `squash`, `land`, `push`,
    `status`, and `ladder`, beside `rung next|stop|commit`.
  - The plan a phase of its own.
  - `(current)` the working copy's alone.
  - `--ver` running the config's bump at a step's start.
  - The shape said by the ending stage, the rules **Shape named, count checked** and **A ladder
    lands as a trapezoid, never squashed** become **One commit or a ladder**, a squashed ladder's
    agent side re-pointed.
  - "Every argument is a flag" gone, a positional allowed where it reads one way.
- **agent-files(proposal): dry runs interleave**, the dry-run convention into `code.md`.
- **agent-files(proposal): vc-x1 is the interface, jj the engine**, the rule **jj, not git**
  becoming vc-x1 in a cycle, a reach for raw jj a vc-x1 gap.
- **A cycle should dogfood its own changes continuously**, every rung running `vc-x1-dev`.
  - Made by **fix: a local Land leaves both repos on the target**'s rung **docs: a cycle runs its
    own dev build** (wink, 2026-11-29), strongly recommended rather than required, the entry
    retired there.
- `custom.md` is committed or ignored, the user's choice (wink, 2026-11-18): optional, read first,
  and overriding, the rule saying what it does and not how it is tracked, with a suggestion and no
  requirement, commit it to share it with every clone, ignore it to keep it private, and a
  committed one published with the repo, so what is one person's or one machine's stays out of it
  or the file stays ignored. The family commits it, said in the proposal's thread and each
  member's `CONTRIBUTING.md > ## Agents`, not the set. Nothing copies it unless asked, `-c`, as
  `agent-files copy` already does, and vc-x1 commits its own.
- The set's manifest, "the" list of agent-files (wink, 2026-11-18): the set declares itself as
  data that travels with it, `file-set.toml` at the set's root (wink, 2026-11-21), each entry a
  path and a kind. A verbatim file, the kind named so by wink (2026-11-21) where it was "set", is
  kept identical, diffed, and replaced on copy, `AGENTS.md` and `agent-data/`. A starter is
  written only when absent, `{name}` filled, never replaced, its shape the set's and its content
  the project's, `TODO.md`, `zTOC.md`, `CONTRIBUTING.md`, `notes/`, and `LICENSE-*`, the skeleton
  `vc-dr-apply` writes today. An optional file is copied only when asked, `custom.md`.
  `agent-files copy` and `diff` read the source's manifest, a project's config only narrowing it,
  so the set is defined once, where `AGENTS.md`'s Terminology, `agent_files.rs`, and the script
  each restate it today.
  - Designed and made by **feat: init copies a file set and finishes what it starts** (wink,
    2026-11-21), the cycle before this one, which this proposal then carries.

`init --from DIR` and the manifest are **feat: init copies a file set and finishes what it
starts**'s, the cycle before. Left for the cycle after: `xtask copy` in the same command, retiring
`vc-dr-apply.sh`, with the agent repo's starters, which want a side in the manifest, from
**Initialization leaves no bad link**.
Left for a later proposal: **Durable messaging between projects**, the family's protocol and not
the set's, and **The family leaves the committed config**, **init and clone take --custom**, and
**Every repo's .gitignore ignores .claude**, each shaped by those.

Decided at the acquaint of 2026-11-27 (wink):

- The proposal is one commit, the bare `v0.3.1` and this entry's `####` changes with their whys,
  and every rule change it carries lands first as a cycle of its own, under a Conventional title,
  each bumping the draft. So a prep entry titled `agent-files(proposal): ...` takes its
  Conventional title when its cycle opens, as **feat: a link stays on one line** did.
- `custom.md` is committed: the bullet above holds, and vc-x1's own, gitignored today, is
  committed by a prep cycle, `AGENTS.md > custom.md` no longer calling it one machine's.

Decided at **chore: the Todo is ordered for agent-files v0.3.1** (wink, 2026-11-29):

- The prep cycles are the `## Todo` entries above this one, in their order, the proposal's commit
  following the last of them.
- vc-x1 is the primary tool, so its usage model, consistent and simple, is the agent-files' at one
  remove, and a cycle that only changes vc-x1's commands is a prep cycle too.
- **Drop the retired flags, subcommands, and positionals** stays after the proposal.
- vc-x1 is the default and jj is used when needed: **agent-files(proposal): vc-x1 is the
  interface, jj the engine** is a prep cycle of this proposal, its open question answered, raw jj
  allowed where vc-x1 has no command.

#### Never rename

- The package keeps its plain name throughout a cycle: Opening step 6 and Land step 1 go, and
  `versioning.md` Dev artifact name is rewritten around the `[install]` table and the dev root.
- Land step 4 becomes `vc-x1 build`, a `vc-x1 run -- -V` smoke check, and `vc-x1 install`.
- Fast and full then differ only by `-- --include-ignored`, the fourteen `dr1_*` tests, and are
  identical once **dr-1 is built in Rust** drops their `#[ignore]`. What fast becomes is decided
  then.

##### Why: never rename

The rename's restore at Land changes the closing after its review, by a squash into a pushed
commit, and Land step 4 names no command.

#### A local commit pair before every push

- Per-rung flow steps 8 and 9 merge, since `commit` pushes what it commits: on the description
  review's go, `vc-x1 commit -s b --title --body` makes the pair and publishes it. With `--no-push`,
  or `[commit] push = false`, it keeps the pair local for a look at the commit itself, description
  and diff together, by `vc-x1 show -s both @-` or gitk, and `vc-x1 push -s b` publishes it after.
  A fix is edited and folded by `vc-x1 squash -s b`, a description fix by `squash -s b --title
  --body`.
- A commit made by hand, a draft below `@` with no description, is described in place by `vc-x1
  commit -s b -r REV --title --body`, its trailer stamped and its partner made, never by `jj
  describe`, and `--bookmark` moves the cycle's bookmark onto it past any nearer one.
- Step 6's work review stays ahead of it.
- Committing vs pushing is rewritten, `vc-x1 commit` committing both repos, `squash` continuing
  a rung, and `vc-x1 push` publishing, and `jj.md`'s vc-x1 push section follows.
- Re-describing: the rule becomes never by hand and never on a published commit, since the pair
  carries trailers from the start and `squash --title --body` is the sanctioned re-describe.

##### Why: a local commit pair

The last closing's review came after its push, so a change meant a remote rewrite and a
squash-push in both repos. Made as a pair, both trailers are known at commit and push carries no
description, so the reviewed commit is the published one. The work review stays first so a
description is not rewritten while the work still moves.

#### The scope flags in the rules

- **feat: every required argument is a positional** (2026-11-28) made `-s` optional with a
  default, the agent-files still naming it on every invocation, and each required value a
  positional, the bookmark verbs and `trailers update` among them, so the items below stand as the
  invocations' history, the forms they name now refused. Its landmark's `## Closed` holds the
  decisions.
- Every `vc-x1` invocation in the agent-files carries its scope: `sync -s b` at the sync points,
  `commit -s b`, `squash -s b`, `push -s b` in the per-rung flow, and `squash-push -s a` for the
  user's squash-push, replacing `--scope=both` and `-R <agent-dir>`.
- Every argument is a flag, no positional: `commit -r REV`, `push -r REV --bookmark NAME`, and
  `squash-push --bookmark NAME`. The rule itself goes in **feat: one cycle flow, plan, rungs,
  close** (wink, 2026-11-21), these commands' flags staying. Step 9's `vc-x1 commit -s b --title
  --body`, At rest's `squash-push -s a`, and `jj.md`'s vc-x1 push section's opening were brought
  current in this copy by **feat: push, commit, and squash-push take flags only**, the invocations
  alone, the Committing vs pushing rewrite still this proposal's.
- The rest of the commands too, by **feat: the other commands take flags only**: `versioning.md`'s
  adoption names `agent-files copy --from` and `diff --from`, and `hooks.sh`'s guard test names
  `install --dev`, `build-dev`, `install-dev`, and `run-dev` being `build`, `install`, and `run`
  with `--dev` now. A rule that says `install-dev` says `install --dev`.
- And then by profile, by **feat: build, install, and run take --profile**: `--dev` retired to
  `--profile dev`, so `hooks.sh`'s guard test names `install --profile dev`, and a rule that says
  `install-dev` or `install --dev` says `install --profile dev`. The `[build]` and `[install]` keys a
  rule might name are `commands`, `dir`, and the `[profile.<name>]` tables.

##### Why: the scope flags

`-s` is required on the write commands and `sync` once **feat: vc-x1 commit, install, and run-dev**
lands, so the rules' invocations must carry it or fail.

#### The closing is a trapezoid or linear, and converts

- A multi-step cycle closes as a trapezoid by default or as linear on request, the closing commit
  carrying the shape, so nothing is reshaped at Land.
  - `vc-x1 commit --closing <BM|REV>`, naming the cycle's tip, onto the trunk, `--land`'s bookmark
    or `[cycle] trunk`, `main` when absent, makes the closing in the shape `--shape
    <trapezoid|linear>` names, else the `.vc-config.md` key `[cycle] closing-shape`, else
    trapezoid, and prints which decided.
  - Trapezoid is the merge of the trunk and the ladder's tip. Linear is a plain commit on the
    ladder, so the trunk carries one commit per rung, the shape the rules called keep separate,
    renamed.
  - The key is the project's preference, so each adopter sets its own, and one that sets nothing
    keeps the trapezoid.
  - Either converts to the other while the closing is a draft, before Land, by re-parenting the
    same closing: its change id, trailer, and, with the trunk unmoved, its tree are kept.
- Land is sync, then `commit --closing <BM|REV> --land [TRUNK]`, the fast-forward and the push,
  then `vc-x1 install`. To test the closing before it is published, it is made without `--land`,
  its release build, the candidate, installed off the PATH by `vc-x1 install --dir <DIR>` and
  tested by its path, and the candidate lands it, `<DIR>/vc-x1 land -s b --onto <TRUNK>`, and
  installs itself, `<DIR>/vc-x1 install`. The fast-forward lands the tree tested, so `cmp
  <DIR>/vc-x1` with the installed binary finds no difference, and the plain `vc-x1` is replaced
  only by what is on the trunk. The bookmark deleted is the one `--closing` names, or for a revision its
  current or nearest parent bookmark above the trunk, several refused with the list, and the
  branch's other bookmarks are left and named as merged. The trapezoid recipe goes,
  Close-out step 5 keeps the user's choice, the key its default, and carries it out by the flag,
  and `jj.md` Close-out shapes names the two shapes and why squash is not a shape.

- The shape's name: with one rung the figure is a triangle, wink's observation (2026-10-20), so
  "trapezoid" names one case. The tool calls the operation `merge` and the result the merge
  close-out, and the rules' text could follow. `commit --closing` merges into the trunk as it is
  now, a bookmark read where it points, so a `main` that moved during the cycle no longer stops Land
  for a rebase. A linear closing cannot join a moved trunk without rewriting the reviewed ladder, so
  its Land refuses one.

##### Why: a trapezoid by default, linear on request

The trapezoid keeps every rung reachable while `git log --first-parent` reads one commit per cycle,
and it joins a moved trunk. Some prefer a straight history, which linear gives, and the choice is
made at the closing, so the shape is in the commit that was reviewed rather than a reshape at Land
made after it. Converting is cheap while the closing is a draft, so the choice is never final
before Land.

#### A cycle's shape is its branch's commit count

- [Cycle shape](AGENTS.md#cycle-shape)'s "A ladder that shrinks to one rung still closes as a
  ladder" goes: a branch with one commit above the trunk, the opening alone, is a single-step cycle,
  and `commit --closing <BM|REV>` finalizes that commit in place, the bare cycle title replacing the
  opening's, while more commits get the closing commit. Every closing names its tip, by the cycle's
  bookmark or a revision, `@-` the common one, and the count reads the branch, so there is no bare
  form, and `--dead-end` always makes the closing commit.
- Any commit on any line closes: a tip that is not `@-` is closed by a detour, `@` moving onto it
  and returning after, and the commits above it stay as they are.
- A parent wrong after the fact is fixed with `vc-x1 reparent`, never by closing again.
- Every cycle starts with `commit --opening`, a single-step cycle included: its bookmark is created
  and pushed at the trunk, and its one commit begins as the opening, the work squashed into it. So
  Opening step 2, the bookmark's creation and publication by `jj git push`, is `commit --opening`'s,
  and the step names it.
- The closing's title and body may be left out: the cycle title is read from the opening, and the
  body comes from `.vc-config.md`'s `[closing] body`.

##### Why: the commit count

The tool tells the shapes apart by counting, with no title to read, and a cycle need not decide its
shape before its first commit: it is single-step until a second commit makes it a ladder.

#### A commit body is two plain paragraphs

- The problem, then the solution opening "Solution:", ending with the pointer to the record where
  it is at that commit, "See details in TODO.md.", no bullets, and the rung subsection the full
  account: the entry **A commit body is an intro and a pointer to the record** in `## Todo`, its
  rule, specimens, and
  subsection change. The bookends stay pointers, "Opens the cycle ..." and "Closes the cycle ...",
  with the same pointer after them.

##### Why: two paragraphs

A `git log` reader gets what was wrong and what was done in two sentences, and the breakdown is
written once, in the record, rather than twice.

#### Ladder labels from `[0]`

- `notes.md` and the `cycle-model.md` specimen number the ladder's reference labels from `[0]`.

##### Why: labels from zero

Each label then equals its rung's version suffix.

#### A rung may run the acceptance check

- Close-out step 1 says a rung may run it and the closing records the result.

##### Why: a rung may run it

Some checks run only mid-ladder, as in **fix: a missing fixture fails instead of passing**.

#### Dead-end cycles defined

- A cycle abandoned after its opening pushed still closes and lands. Its closing, titled with the
  cycle title plus " dead-end closing", keeps what is worth keeping, reverts the rest, and records
  what was tried, why it stopped, and what replaces it, then lands as a trapezoid like any closing.
- The title cap does not bind the suffix (wink, 2026-10-20).
- In `AGENTS.md` Close-out, `jj.md` Close-out shapes, and `prose.md`'s bookend titles.
- Open: whether a dead end's Land releases its bare version or reverts to the last release.
- First run: **test: the tests build the dr-1 fixture**, closed 2026-10-20.

##### Why: dead ends land

The cycle's agent-repo commits are on `main` and their `ochid:` trailers name its work-repo rungs,
so dropping the bookmark would leave them naming nothing, and landing keeps every rung reachable.

#### Only push publishes

- A bare `vc-x1 commit`, with or without `--land`, and `vc-x1 land`, which is exactly like it, are
  local and need no approval. `vc-x1 push`, exactly like `commit --push`, publishes and needs approval
  unless `--yes`, wink's (2026-10-30). `squash-push` publishes too.
- `[commit] push` goes, so no workspace setting changes what a bare `commit` does.
- `land --push` and `commit --land --push` publish in one step, as `commit --push` does, and delete
  the published bookmark on `origin`, built in **feat: improve trailers**.
- Open: the approval's mechanism. We think it is the Bash hook sending what publishes to the
  permission prompt, since an agent can type `--yes` as easily as anything else. And a bare Land's
  deletion of a published bookmark, which is itself publishing, so `land` deletes the local one and
  `delete-bookmark` the remote one today, wink's preference being that `push` does.

##### Why: only push publishes

A local commit can be reworked and a push cannot easily be taken back, so the safe act is the one
done by doing nothing, and publishing has one place to gate.

#### A cycle stays local until its Land

On trial, from **feat: improve trailers**, wink's (2026-10-30), and the cycle of record if
that cycle's Land works. A new cycle type, for every cycle and not that one alone.

- Every commit is the work half alone, made and kept local: `commit -s w`, the opening's bookmark
  created and not pushed. The agent `@` is neither committed nor pushed before the Land, so
  its change id holds for the whole cycle.
- The work review stays on every commit. The description review goes, wink's (2026-10-30), since a
  local description can still be changed before the Land. Approval per push reduces to one go, the
  Land's.
- The Land commits the agent `@` first, one `ochid:` per work commit, sets each work commit's `ocid:`
  to its SHA and each `pcid:` to its parent's new SHA, trees unchanged, all on the machine. `push -s b --bookmark <TRUNK>` then pushes
  the agent repo first and the work repo after. It folds nothing into the agent commit, so the SHA
  every `ocid:` names holds, and what arrives after it rides the next cycle's agent commit.
- Each rung's `ochid:` is the same agent change, so it stays right when the Land commits it, and only
  `ocid:` and `pcid:` are written then.
- No `squash-push -s a`: At rest's item 2 goes, and "clean" means the work `@` is empty, the agent's
  `@` being the session's data and no finding, as [Acquaint](AGENTS.md#acquaint) says.
- A single-step cycle is the same with one commit.
- A rung that changes the code ends with `vc-x1 install --profile dev`, after validate, wink's
  (2026-10-30), so the next rung runs the code just reviewed.
- The sections it rewrites: Opening step 2, the per-rung flow's step 9, Committing vs pushing, At
  rest, Before any push, and Land. It replaces **A local commit pair before every push** above, a
  rung no longer making a pair, and Every cycle starts with `commit --opening` holds with the
  bookmark local.
- Open:
  - One machine: a local cycle cannot move between machines or survive a lost disk. We think an
    explicit backup push of the work bookmark answers it, and that runs into the rule that what is
    published names nothing unpublished, and into the Land rewriting those commits.
  - Shared repos: **Cycles in a shared repo, by fork and pull request** needs a branch pushed before
    anything lands, so stamping and publishing are separate steps of the Land.
  - One large agent commit: a cycle's whole transcript in one commit nears the limit **fix: snapshot
    fails on a file the size limit refused** dealt with, and `lookup` gets less precise per rung.
  - The published form: publishing per rung stays for a cycle someone wants visible while it runs,
    so this is the default and not the only form.

##### Why: local until the Land

The Land is where the decision is, so one approval belongs there. Nothing published can name a rung,
so reshaping a ladder costs nothing, and the agent commit made first lets every commit link to it, a
SHA included. The first cycle run this way changed its ladder several times at no cost.

#### Work commits link by URL

From **feat: improve trailers**, wink's (2026-11-01). In [ochid
trailers](agent-data/jj.md#cross-repo-linking-ochid-trailers), and **No hand-written trailers** with
it, which now names `vc-x1 commit`:

- `ochid: <chid>` is the partner's change id in the other repo, a bare id on both sides. Published
  `/<chid>`, `/.claude/<chid>`, and `<repo-url>#<chid>` stay valid.
- A work commit also links by URL: `ocid: <agent-repo-url>/commit/<sha>` the agent commit, and `pcid:
  <work-repo-url>/commit/<parent-sha>` each parent, one line per parent in parent order, the trunk first
  on a trapezoid. An agent commit carries `ochid:` alone, so the work-repo is the root of the record.
- The URL is from `origin`, normalized to https, or `file:///<path>` for a local one. `--no-url-trailer`
  leaves the links out.
- The agent commit is made first. `commit -s b` then stamps its real SHA, and `commit -s w` stamps
  `.../commit/xxxx` until a push or a Land makes it. Nothing folds into a commit an `ocid:` names, so `squash` and `push`
  leave it, and the journal rides the next agent commit.
- The count is per agent commit, one `ochid:` per work commit it covers, so a local cycle's Land makes
  one agent commit naming them all.
- A trailer `vc-x1` does not stamp is kept on a rewrite, so `custom.md` may add its own.
- `vc-x1 trailers update` moves a range of commits to today's form, and a Land refreshes the links
  by the same pass.

##### Why: work commits link by URL

An `ochid:` always means the other repo, so a label or URL in it told a tool nothing, and a change id
survives a rewrite where a URL can go stale. Keeping the URLs on the work commit makes the work-repo
the durable root: lose the agent-repo and only context goes. A commit cannot hold its own SHA, so a
parent's is what names the work-repo at a real commit, and it still says where a forked commit came
from.

#### A local cycle's record may be reworked

- [Cycle-record](AGENTS.md#cycle-record) gains: while a cycle's work commits are local and its agent
  `@` is neither committed nor pushed, an earlier commit's record may be reworked. By default it is
  unnecessary, a later rung revising the record, and it is permissible when the error is significant,
  a word left to the judgment of whoever is reading, with no test fixed, wink's (2026-10-30).
- A reworked commit's tree is validated again, since no validation saw it.
- Once published, Never amended and Re-describing hold as they do. No backfill keeps its own subject,
  that a rung carries no `[[N]]` placeholder, no SHA, and no version.

##### Why: reworking is permitted and not expected

Nothing published names a local commit, so a rework breaks no link. Each commit's ladder is the plan
as it stood then, and seeing it change has value, so reworking stays the exception.

#### Warn rather than refuse

- Open, asked and unanswered (2026-10-24): wink's principle "warn rather than refuse", for a check
  whose failure may be a legitimate shape rather than a mistake, possibly a rule in
  `agent-data/code.md` beside the unwrap alert.
- Its uses so far, in `commit`: a title ending " closing" without `--closing` is warned about, a
  draft below `@-` and a closing with no bookmark are kept local with a line saying why, and a
  closing is never refused for an empty `@`.

##### Why: warn rather than refuse

We think a refusal of a legitimate shape sends the user to raw `jj`, which the tool exists to
retire, where a warning names what was done and leaves it reviewable before the push.

#### Continuation notes go in the closing

- Close-out step 7's notes are written before the closing commit, which carries them, so the
  work-repo is clean from the Land on and At rest's "both `@` empty" holds at the restart. A fact
  known only after the Land is not written: the note names what the next session checks, `main`
  at the closing, the bookmarks gone, the installed version's commit, and machine-local evidence,
  a `cmp` or the Land's output, lives in the agent-repo, published by the user's `squash-push -s
  a` after `/exit`. Provisional, on trial from **feat: vc-x1 land**.

##### Why: notes in the closing

Notes written after the Land have no clean home: a commit after it puts a non-cycle commit on the
trunk after the hard stop, and a squash into the closing rewrites the landmark just landed and
verified. The cost, notes written before the Land they describe, suits a close-out.

#### The exit-status rule is one form, and hooks guard it

- Working practices' Exit status becomes one form, the command under test bare and last, `set -o
  pipefail` first when piped, and the Rules index lists it and One command per invocation.
- The set carries its Claude Code hooks, `agent-data/bash-guard.sh`, `bash-allow.sh`, and
  `inhibit-sleep.sh`, with `agent-data/hooks.sh check|install|test`. Acquaint gains a step 2,
  Hooks, the check, the install the user's.
- `bash-allow.sh` names this family's commands and `inhibit-sleep.sh` needs systemd, so an adopter
  may carry other hooks, and `hooks.sh`'s lists are its own. From **feat: a hook enforces the
  shell rules**.

##### Why: hooks guard the rule

The rule was broken through a whole session with nothing failing, and a deny at the moment of the
slip is the one fix that does not rely on remembering it.

#### Land is the sequence, and `vc-x1 land` its integrate step

- Land stays the rules' word for the whole sequence that makes a cycle permanent: sync, integrate,
  install. `vc-x1 land` names the command alone, its integrate step: `--onto` fast-forwarded and
  pushed and the cycle's bookmark deleted, with no sync and no install. A rule writes "Land" for the
  sequence and `vc-x1 land` for the command, and never one for the other.
- Land is onto the trunk, `[cycle] trunk`, `main` when absent, where the rules now assume `main`:
  Terminology, Sync's "Land syncs", Close-out step 6, and `jj.md`'s Land.
- `vc-x1 land --onto` a bookmark that is not the trunk, a stack of cycles landing together, is the
  command and not the sequence: nothing is installed, and the cycle is permanent only when it
  reaches the trunk.

##### Why: two names for two things

`vc-x1 land` integrates onto any `--onto` and leaves the install to `vc-x1 install`, while the rules'
Land also installs and assumes `main`, so a reader of either takes the word to mean what the other
does. Installing only from the trunk keeps the rule above, that the plain `vc-x1` is replaced only
by what is on the trunk.

#### Scratch files have a durable sibling

Wink's (2026-11-02). Where a thing goes is decided by whether it can be reproduced:

- `tmp/`: disposable, cleared at any time.
- `tmp-durable/`, gitignored beside it: what we would rather not lose and can reproduce, the index of
  **lookup builds an index that correlates the two repos** being the example.
- `notes/`: what must last, committed and pushed. It holds no pointer into `tmp-durable/`.
- Code set aside: a jj commit with a local bookmark, so either of us can address it, never a patch
  file. Unplanned work's "sets those edits aside as a patch" changes to this, and the bookmark is not
  pushed.
- Working practices' Scratch files says so, and the set's `.gitignore` guidance gains the line.

##### Why: a durable sibling

`rm ./tmp/*`, wink's cleanup, took two set-aside patches a continuation note still named, we think on
2026-10-30, and another took three trial scripts on 2026-11-02. A commit survives a cleanup and rebases
with the work, where a patch's context moves. An index costs a rebuild to lose, so it stays out of
`tmp/`, and being reproducible it needs no commit.

#### New repos start from an adopter's rules

- This cycle writes `scripts/vc-dr-apply.sh`, which applies vc-x1's set and skeletons to a bare
  dual workspace, **vc-dr-apply.sh applies vc-x1's rules to a dual workspace**, and the
  Terminology's "template repository is still to come" becomes that: a new repo starts from an
  adopter's set.
- The source is the adopter's working copy by default, what it has not committed included, and
  `--landed` takes its trunk's, wink's (2026-11-04) in `v0.3.1-2`, where `-1` said committed and
  landed.
- Its acceptance check includes making the repo exploring the io_uring interface with the script,
  from vc-x1's `main` after the Land, so the first repo made from v0.3.1 is its test.

##### Why: an adopter's rules

vc-x1 carries the set already, so a template repo is a second copy to keep in step. The working
copy by default, since the rules being worked on are what a test repo is made to try, and `wt6`
got `v0.3.0` from `main` when `v0.3.1-2` was the one in use, wink's finding (2026-11-04).

#### At rest leaves the tail for the next push

- Once a work commit's `ocid:` names the agent commit's SHA, that commit is frozen: squashing the
  session's tail into it changes its SHA, and every `ocid:` naming it dangles. So At rest's second
  step, the user's `vc-x1 squash-push -s a`, goes. What the transcript gains after the final push,
  the push's tool result, the "Published", a recap, stays in the agent `@`, and the next push commits
  it as a commit of its own.
- push's agent half never folds the journal into a commit a work commit's `ocid:` names.

##### Why: the tail stays

A squash after the push rewrites the commit the links point at, wink's finding (2026-11-03).

#### Every unpublished rung's ocid is real before it is published

- `vc-x1 push -s b` commits the agent `@` and pushes it, then rewrites every unpublished work commit's
  `ocid:` to that commit's SHA and its `pcid:` to its parent's, oldest first, each tree checked
  unchanged, as `vc-x1 trailers update` does, and then publishes the bookmark, one command doing all
  of it. It replaces "each agent commit's SHA is carried by exactly one work commit, the last it
  names" in the cycle **feat: close, land, and push compose with testing**.
- `v0.3.1-1` writes it as the three commands that do it today, `commit -s a --covers`, `trailers
  --update`, and `push -s b`, and one command doing all three, its own name and not an overloaded
  `push`, wink's preference (2026-11-03), as proposed and not built.

##### Why: every link resolves

A rung left at `xxxx` links nothing, and rewriting commits no one else has, their trees unchanged,
costs only their SHAs, wink's (2026-11-03).

#### The user decides when each side commits and publishes

- **A cycle stays local until its Land** becomes the default and not a rule: the user decides when
  the agent side is committed and when either side is published, at any rung, for a backup, a move
  between machines, or someone else to see it, and every push still takes its own approval.
- Any mix of work and agent commits is valid, N:M, wink's (2026-11-02), 1:1 and N:1 the common ones:
  `commit -s b` makes a 1:1 pair, `commit -s w` rungs then `commit -s a --covers <REVSET>` or the Land
  make N:1, and several agent commits naming one work commit make 1:M. The rule is the links, not the
  ratio: a work commit's `ochid:` names each agent change it pairs with, an agent commit's names each
  work commit it covers, and an agent commit whose SHA an `ocid:` names is never folded into.
- Its "no `squash-push -s a` or `commit -s b` before the Land" goes, and "approval per push reduces
  to one go, the Land's" with it.

##### Why: the user decides

The user is always in control, wink's (2026-11-03): the per-rung pairs came first, the local cycle
after, and neither is the only shape, so the rules say what each shape needs rather than choosing one.

#### Step 8 names the bookends

- The per-rung flow's step 8 names `--opening` for the opening and `--closing <BM|REV>` for the
  closing beside the plain `commit -s w`.

##### Why: the bookends

The `wt5` agent opened and closed by the step without tripping, wink's finding (2026-11-03), but a
step that names one form leaves the other two to be found elsewhere.

#### The user chooses the dev build

- `versioning.md`'s **Run your own build** becomes **Which build runs**: when the dev build is newer
  than the plain name, the session asks whether to run it, and otherwise runs the plain name.

##### Why: the user chooses

A dev build left from an earlier cycle is older than the plain name installed at its Land, and
running it by rule runs stale code, wink's (2026-11-04). In the agent-files rather than `custom.md`,
since a default is simpler than an exception.

#### The record stays in TODO.md, and zTOC.md indexes it

- The trial's files retire, [Retired record files](notes/README.md#retired-record-files), and the
  cycle-record and continuation notes stay in `TODO.md`, as the agent-files said all along.
- `zTOC.md` is new, in [zTOC format](agent-data/notes.md#ztoc-format), which `notes.md` adds. The
  Terminology, the Cycle-record's Life, and the Close-out name it, and `vc-dr-apply.sh` ships its
  skeleton.
- In `TODO.md` the ladder's references were `[0]` to `[49]` and the rest started at `[50]`, which
  **The ladder lives in zTOC.md alone** made moot, its references leaving `TODO.md`.
- `vc-x1 commit --closing` moves the block within `TODO.md` and resets the ladder, with no
  `[record]` table.

##### Why: one record file and an index

Why the trial's files retire is in their entry, wink's (2026-11-04). A default is simpler than a
table naming files, and a ladder that owns its numbers moves without renumbering.

#### The ladder lives in zTOC.md alone

- The ladder, each rung with its marker, is `zTOC.md`'s one copy, linking across to the rung
  subsections, which a `#### Rungs` heading holds in the In Progress block, in [The In Progress
  block](agent-data/notes.md#the-in-progress-block) and [zTOC
  format](agent-data/notes.md#ztoc-format).
- Its links are inline, `- N (marker) [<title>](TODO.md#<slug>)`, the version suffix and the marker
  first so they read down their columns, wink's (2026-11-04), and it is one list with no `#
  References` beside it, and **Ladder labels from `[0]`** no longer applies.
- The per-rung flow marks and flips it there, the opening writes it in place of the last cycle's,
  the closing keeps it so the landmark holds it, and acquaint reports from it. `vc-x1 commit
  --closing` no longer touches `zTOC.md`.

##### Why: one ladder that can be clicked through

Two copies kept in step by hand drift, and zed's markdown preview follows a link to another file but
not one within the same file, so only `zTOC.md`'s could be followed, wink's (2026-11-04).

#### The project's layer is CONTRIBUTING.md

- `AGENTS.md` gains `## CONTRIBUTING.md` and its rule: a committed `CONTRIBUTING.md`, required
  beside `TODO.md` and `zTOC.md`, holds the project's tasks, `## Tasks`, and what its agents read,
  `## Agents`, read at acquaint after `custom.md`, which overrides it. The two headings are fixed,
  so the agent-files link them, and `vc-dr-apply`'s base skeleton starts one. Added in the draft `v0.3.1-15` by **docs:
  CONTRIBUTING.md names the project's tasks**.

##### Why: what every clone needs is committed

`custom.md` is gitignored, so what a project asked of every session was lost on a fresh clone, a
session on fwlaptop unable to send a message (wink, 2026-11-16), and the agent-files cannot name one
project's commands.

#### Not in it

Each run on its own:

- A rung inserted before pushed rungs: a `jj.md` recipe, once **lookup is tested on a reordered
  ladder** has its results.

### docs: a repeatable option's help opens by saying so

(2026-12-02, from **feat: push only publishes**) clap prints an option that may be given more
than once as `--body <STR|@PATH>`, with no `...`, since in its first column `<STR>...` means one
`--body` taking several values. So the help says it in the description, and vc-x1 says it at the
end and in different words: push's `-b` ends "Repeatable, and a comma-separated list", its `-r`
"Repeatable", and `--body` "Repeated, each a paragraph" in one command and "repeated a paragraph
each" in the others. wink read `rung commit -h` and missed it, the word far from the column read.

- **Solution**: every option that may repeat opens its description with the same phrase, next to
  the first column: "Repeatable:" for one value each time, and "Repeatable, or a comma-separated
  list:" where the value also splits at commas, `-b` and push's positional among them, so both
  ways are said where the eye is.
- The sweep finds them by their `Vec` field or `ArgAction::Append`, and a comma by
  `value_delimiter = ','`, and a test over `Cli::command()` keeps it: an option that repeats opens
  with the phrase, and one with a delimiter says comma.
- `--body`'s phrase is "Repeatable, each a paragraph:", the paragraph being what a repeat means
  there.

### Drop the retired flags, subcommands, and positionals

(wink + agent, 2026-11-03) A retired spelling is kept as a hidden argument so it is refused naming
its replacement, and clap's completion offers a hidden argument once its prefix matches nothing
visible: `vc-x1-dev init --use<TAB>` completed the retired `--use-template`. vc-x1 has no users but
wink, so a fix-it no longer pays for the argument carrying it, and every one goes, after
**agent-files(proposal): v0.3.1**, wink's call. `--use-template` went this way in **feat: init drops
--use-template**.

- Flags: `init --por`, `build --dev`, `install --dev`, `run --dev`, and `config --validate`.
- Subcommands: `bot-session`, `validate-bot`, `build-dev`, `install-dev`, and `run-dev`.
- Positionals: the hidden `RETIRED` one in `init`, `clone`, `squash-push`, `commit`,
  `symlink`, `lookup`, `config`, `validate-anchors`, `validate-desc`, `fix-desc`, `validate-todo`,
  `fix-todo`, `agent-session`, and `agent-files copy`, `diff`, and `size`, and the rev and count
  pair `list`, `desc`, `chid`, and `show` share through `options_flags/common_args.rs`, with
  `options_flags/retired_positional.rs` once nothing calls it.
- The `bot` value of `--scope`, refused as `agent`'s old name.
- Each goes with its refusal, its tests, and what the help and README say of it, and a typed one
  gets clap's "unexpected argument".
- Not retired, so they stay: `agent-session`'s `--no-<item>` negations, hidden to keep its help
  short, and the `--scope` values a command does not take, hidden per command.

### feat: lookup says what it searched

(wink + agent, 2026-11-21, from **feat: one cycle flow, plan, rungs, close**) `vc-x1 lookup --line
abc.txt:1`, in a fresh `init` workspace whose `abc.txt` was written by hand and committed by `rung
commit -s w --title`, printed `partner nopttlrpxvmp` and `write none found: no Write, Edit, or Bash
call on abc.txt carries the line`. The partner was the agent `@`, not committed and empty, and the
message reads the same whether the partner holds no session data or holds sessions that never
wrote the line, so the reader cannot weigh it.

- **Solution**: `lookup` says what it searched, facts alone: the partner's state, `partner
  nopttlrpxvmp (the agent @, not committed yet)`, and for no write `write none found: the partner
  holds no session data`, or `write none found: N entries searched, no Write, Edit, or Bash call on
  abc.txt carries the line`.
- **Acceptance check**: in a workspace made by `init --test-repo`, a line written by hand and
  committed `-s w`, `-s b`, and `-s w` then `commit -s a --covers` gets each of the three forms
  as its partner stands, and a line an agent session wrote still gets its window and write.
- **No claim of authorship** (wink, 2026-11-21): even a partner with no session data does not show
  the line was not an agent's, which may have run in another workspace, by a script it ran, or by
  a tool outside Claude Code, so `lookup` never says who wrote a line, only what it found.
- **A later session in the same partner**: committed by `-s a` or the push after the work commit,
  the partner may hold sessions that ran after it, and a write of the same text there is marked
  `(after the window, a later amend)` today, flagged and not the line's origin. Whether to say so
  more plainly is open.

### feat: a cycle is taken up on another machine by one command

(wink + agent, 2026-11-21, from **feat: one cycle flow, plan, rungs, close**) A cycle draft-pushed
from one machine is continued on another by hand, and the steps are easy to forget: after `vc-x1
sync -s b` the cycle's bookmark is on the remote alone, the work `@` is on `main`, and `cycle
status` and `sync --bookmark` are refused until `jj bookmark track <bookmark> --remote=origin` and
`jj new <bookmark>` are typed, the dev build installed after them. This cycle's closing was taken
up that way, wink asking the agent for the commands. A fresh `vc-x1 clone` leaves the same state.

- **Solution**, provisional: one command, on `sync` or `clone` or of its own, tracks the cycle's
  remote bookmark, puts the work `@` on its tip, and says the dev build is the install task's to
  make, the agent `main` already carrying the session.
- **Acceptance check**, provisional: a cycle draft-pushed from one workspace is taken up in a
  second, synced or freshly cloned, by the one command, and `cycle status` there names the
  bookmark on the work `@-`, its ladder, and the next rung.
- **Which cycle**, open: the remote may hold several draft bookmarks, so the command takes the
  bookmark's name, or lists the remote bookmarks `main@origin` does not reach when given none.
- **`sync` says so**, open: a bare `sync -s b` reports both repos up to date while a draft
  bookmark waits untracked, and it could name each one.
- **A parked head is durable and continues on any machine** is the same need for work not yet
  committed, its `continue` fetching a `wip/` ref, and **clone takes -b for the work-repo's
  bookmark** the same for a clone. The three may be one cycle.

### feat: a clone per member, the remote as the mutex

(wink + agent, 2026-11-27, from zc-ring-x1's `m-15`, accepted at `m-15-1`) Every member shares
one clone of the messages repo, `../vc-x1-messages`, whose ids are allocated under the `owner`
mutex, so a member needs that sibling directory, a session that dies holding the mutex needs a
human, and no second machine can take part.

- **Solution**, provisional, `m-15-0`'s: each member clones the messages repo into its workspace
  at `.family-messages`, and the remote allocates the ids. A write fetches, moves to the remote's
  `main`, reads messages, appends, commits, and pushes, and a rejected push drops the commit and
  writes again. `owner` and the shared clone retire, a version bump of the protocol.
- **Acceptance check**, provisional: two workspaces' clones write a line to one thread at once,
  one push refused, and the retry lands both lines numbered in order with no conflict.
- **Open**, from `m-15-0`: a `vc-x1` subcommand for the loop, whether `vc-x1 init` makes the clone,
  git or jj-colocated, and each write a push, so each member's `custom.md` needs a standing
  permission for them.
- The body: `../vc-x1-messages/open/m-15-0.md`. A line in `m-15` gives this entry's sha-link once
  it is pushed.

### feat: squash-push refuses an agent push that names unpublished work

(wink + agent, 2026-11-19) `vc-x1-dev squash-push -s a`, run after a session whose opening pair
was local, pushed the agent `main` with a commit whose `ochid:` named a work commit no pushed ref
reached, a dangling link on the remote, undone by `jj op restore` and a push of `main` back. `-s a`
was At rest's user form before `-s b` replaced it, so the habit is the old rule's.

- `squash-push` and `push`, with `-s a`, refuse an agent push carrying an `ochid:` that names a work
  commit no remote ref reaches, naming each, and say `-s b` pushes the work side first.
- `--yes` pushes anyway, the user's choice, as for a forced push ([Before any
  push](AGENTS.md#before-any-push)).
- The same check is what **feat: a cycle's state is recorded, and every end is durable** calls an
  end not durable, so the two share the test of whether a work commit is reachable from a pushed
  ref.

### Initialization leaves no bad link

(wink + agent, 2026-11-16, from **docs: CONTRIBUTING.md names the project's tasks**) A workspace an
initialization makes should have no bad link, and where one cannot be avoided it says what fixes
it, never leaving the reader a broken link to find. The information a link points at travels with
the agent-files, so the fix is to ship it, not to drop the link.

- **One mechanism** (wink, 2026-11-16). Three set a workspace up today: `vc-x1 init`, `--adopt`
  included, makes the repos and copies no agent-files, `scripts/vc-dr-apply.sh` copies the set,
  the base skeleton, and a language skeleton, and `vc-x1 agent-files copy` copies the set between
  adopters. Two ways to start a workspace is acceptable for now, and not for long: `init` takes
  on what `vc-dr-apply` does and the script retires. Whether `agent-files copy` folds in too is
  settled then.
  - Its building blocks (wink + agent, 2026-11-18): `vc-x1 agent-files copy --from` and `vc-x1
    xtask copy --from` each work in a repo fresh from `init`, the second making it a workspace of
    xtask alone, so `init --from DIR` is those two and the base skeleton, `TODO.md`, `zTOC.md`,
    `CONTRIBUTING.md`, `notes/`, and `LICENSE-*`, with the agent repo's `README.md` and
    `memory/MEMORY.md`, which only the script writes today. A flag on either copy for the other
    was set aside: each set has its own version, `diff`, and update, and the one command belongs
    to `init`. `xtask copy` is the first of the script's jobs moved into Rust, `--lang rust`
    calling it, from **feat: the project's tasks move to cargo xtask**.
- **`init --from DIR` and its manifest are the next cycle's** (wink, 2026-11-21): **feat: init
  copies a file set**, the top `## Todo` entry, holds them and the decisions made for them, and
  this entry keeps what that cycle leaves.
- The manifest moved into `agent-files(proposal): v0.3.1` (wink, 2026-11-18): the set declared
  as data with set, starter, and optional kinds, the starters being the skeleton below, so this
  entry keeps `init --from DIR` on top of it, the script's retirement, and the cross-file link
  check.
- **The skeleton is part of the agent-files.** `TODO.md`, `zTOC.md`, `CONTRIBUTING.md`, and
  `notes/`'s `README.md`, `bugs.md`, and `todo-backlog.md` are required and shaped by the
  agent-files, their content each project's, and they live in `scripts/vc-dr-apply-base/` beside
  the script. They move into the set's tree, named as required with their shape, so a copy of the
  agent-files carries what their links point at, and `agent-files diff` checks the shape, not
  the content.
- **Links are checked across files.** `vc-x1 validate-anchors` checks a file's links to itself and
  skips the rest. It learns to follow a link into another file and to its anchor, and an
  initialization runs it on what it made. A link it cannot satisfy, `custom.md`'s, local and
  gitignored, for one, is reported with what fixes it.
  - The rung's hand check, a script, found 40 bad cross-file links of 646 in vc-x1's own tree. The
    starter files' 14 are relative to the workspace they are written into, so bad only where they
    sit. The frozen history's 15, `notes/done.md` and `notes/chores/`, retire under **Retire the
    frozen history**. The live 11 are anchors renamed since: `README.md:2500` and
    `notes/todo-backlog.md:54`'s `#at-rest-push-stop-squash-push`, `TODO.md`'s
    `jj.md#vc-x1-push-what-it-does-and-does-not-do`, and the rest in `notes/todo-backlog.md`,
    `notes/refactor-20260716.md`, `notes/transcript-format.md`, and
    `notes/design-cli/por-dual-parity-audit.md`. The script's slug is GitHub's rule by hand, so a
    few may be its own mistake.
- **The language skeletons are too narrow.** `--lang NAME` offers four, wink has used none, every
  project so far Rust and a test or toy, and what a real project starts from is likely more than a
  directory of files: cloning a template repo, or a project's own skeleton. Open, to be settled
  when a real project needs it.

### Durable messaging between projects

(wink, 2026-11-16) The family's members message through a shared git repo, `../vc-x1-messages`, and
a repo is a poor carrier for it. A clone of vc-x1 on fwlaptop had no `custom.md`, which is
gitignored, so its session never learned the protocol and could not send. Messaging has nothing to
do with repo management either, so neither `.vc-config.md`'s `[family]` nor `custom.md` is its home.

- What the repo costs:
  - One clone on one machine: thread and line ids are minted under that clone's `owner` mutex, so a
    second clone can mint the same ones, caught only by a rejected push (its README's What is not
    here).
  - Every member needs the repo cloned at the path its config names, and the instructions to use
    it, before it can read or send.
  - A line is final only once pushed, and the commit and push are hand steps, so lines sit
    uncommitted in one working copy, `m-12` to `m-14` today.
  - Nothing new is seen without a fetch, and nothing tells the addressed member.
- What is wanted: a message, once sent, is durable and visible from every machine and every
  member's session with no per-machine setup beyond credentials. Its id is one no two senders can
  both mint, and the pending query, what is addressed to a member and not yet answered, is kept.
- Candidates, to weigh, we think:
  - Member-scoped ids in the repo, `m-<member>-<n>`, the change its README names, keeping the repo
    and dropping the mutex.
  - A hosted tracker, a family repo's GitHub issues or discussions, read and written by `gh`, the
    server allocating ids and keeping the history, at the cost of a network dependency and the
    content living on GitHub.
  - Claude Code's own messaging between sessions, which reaches live sessions on one machine and is
    not durable, so a notifier at most.
- The instructions to take part live in a committed file, so a fresh clone has them.
- The direction (wink, 2026-11-18): no shared local repo. Every member keeps its own clone in its
  workspace's `tmp-durable/messages`, so it scales to any number of members and machines, and the
  protocol, the messages repo's `README.md`, changes to fit, proposed in a thread and taken up by
  each member.
  - Member-owned files and ids: a member writes only its own files, a thread
    `threads/<member>-<n>` and its own lines in each thread, `m-<tid>/<member>.md`, appended, a
    reader merging them by time. No two members write one file, so a rebase never conflicts, an
    id is final when written, and the `owner` mutex and the "No second machine" limit go.
  - Sync is plain git on the member's clone: Fetch a `git pull --rebase`, Publish a commit and a
    push, a rejected push pulled, rebased, and pushed again.
  - The clone needs no history, `git clone --depth 1`, since a session reads the current tree and
    a rebase needs only its own base, the history staying on the remote. Plain git, not jj, its
    shallow support being the older.
  - `tmp-durable/` is gitignored, reproducible by a clone, and kept, so the clone is never
    snapshotted by jj and a missing one is cloned again. Its path is a convention, not a config
    key, and the remote's URL is in `CONTRIBUTING.md > ## Agents`, committed, so a fresh clone of
    the work-repo has both, as this entry asks, and **The family leaves the committed config** loses
    `[family] messages`.
  - The Fetch then touches the member's own clone alone, so its standing permission in
    `custom.md` is no longer needed and `custom.md` keeps only what is local.
  - Migration: each member pushes what it has, clones into `tmp-durable/`, keeps the ids already
    minted, and mints member-scoped ones from then on.

### cycle --commit writes the body's pointer

(wink + agent, 2026-11-18, from **feat: the project's tasks move to cargo xtask**) A commit body
ends in a two-line paragraph, "See details in TODO.md:" and then a searchable line, the section's
heading exactly as written in `TODO.md`.

```text
See details in TODO.md:
##### <rung title>
```

`### <cycle title>` in place of the rung's for a bookend and a single-step cycle. `cycle --commit`
and `--close` know both titles, so the pointer is typed by hand where the tool could write it.

- Either the tool appends the two lines when `--body` lacks them, or `check desc` reports a body
  whose last paragraph is not the pointer or whose heading is no line of that commit's `TODO.md`.
  The fixed shape makes both a whole-paragraph act, never an edit of the prose. The first removes
  the typing, the second also catches an old body, the quoted form of the cycle that made this.
- A body is the agent's and the trailers the tool's, so a tool that writes into the body is a line
  crossed, and which side of it the pointer is on is the deliberation's first question.

### validate-desc shows a note as part of its row

(wink + agent, 2026-11-10) `validate-desc` prints a note, a remark on a commit whose verdict is
still `ok`, as a row of its own before the verdict, keyed by the same change id, so one commit reads
as two: `note qrsqqzlyzzsm the agent commit rnnmsmxwtzol is not on a remote yet` above `ok
qrsqqzlyzzsm feat: no trunk, every target is named`. Notes are common now that a rung commits as a
pair locally, its agent partner unpushed until a push.

- A note belongs to its row. A succinct mark is wanted, a `*` on the verdict or the like, TBD, with
  the text said once below the table or under `-v`. Another option is there is a column of "other"
  information that could be several characters wide with single character info. 
- The two kinds: an agent partner committed and not yet on a remote, and an older 8 or 32 character
  `ochid:` naming one commit. README's status list names neither, the second documented only in
  the code, and both are written up there.
- Add a cid column next to the chid we have now

### feat: a cycle's state is recorded, and every end is durable

(wink + agent, 2026-11-15 and 16, from the dead-end **fix: a cycle commit marks no rung current**,
io-uring-x1's `m-13`, and zc-ring-x1's `m-14`) The cycle protocol's next form, folding the three
entries the dead-end filed, **feat: a rung's state is recorded in TODO.md**, **feat: a closing names
its shape, and its target once**, and **feat: a dead-end lands on a target or a tag**. vc-x1 infers
a cycle's commits from bookmark reachability, so a set-aside bookmark corrupted the ladder and the
commit count twice. `cycle --commit` writes the next rung `(current)`, a prediction. And a cycle
stopped early has no durable end, its agent commits' `ochid:` trailers left naming work commits no
pushed ref keeps. One cycle, its rungs below, wink's "we'll see how it goes".

- **The principle.** The repo holds what happened, and `TODO.md` holds where the cycle is going and
  which commit each finished rung is. Every stage checks that the two agree, and a disagreement
  stops it, neither side assumed right.
  - The one inference that goes is the branch revset: the cycle's commits are the change ids its
    record holds, each confirmed by the repo.
  - `zTOC.md`'s ladder is generated from the record by every cycle command, never edited by hand.
  - A session resumes from the record and the repo, never from a note: a cold acquaint knows where a
    cycle stands with nothing written for it by hand (wink, 2026-11-16).
- **The record.** A fenced `toml` block follows the `###` cycle heading, and one follows each
  `#####` rung heading once the rung has started.
  - The cycle block: `bookmark`, the cycle's one bookmark, `provisional = true` while that name is
    vc-x1's placeholder, and `state`, `done` or `dead-end`, added by the closing.
  - The rung block: `state`, one of `current`, `done`, or `dead-end`, `change`, the work commit's
    full change id for `done` and `dead-end`, and `agent-at`, the agent `@`'s commit id when the
    rung started, a commit id since it changes with every snapshot.
  - `current` and `agent-at` live in the working copy alone, `--commit` replacing them, so a commit
    holds `state` and `change` only.
  - No number is stored, the ladder numbering by position.
- **The invariants**, checked by every stage before it writes:
  - Order: the opening, the `done` and `dead-end` rungs in commit order, at most one `current`, the
    rungs not started, and the closing. No rung is inserted above a done one.
  - Resolves: each `change` is one visible commit, not divergent, titled as its heading.
  - Chain: each rung's commit is the next one's parent, the last being `@-`, the tip.
  - Nothing unrecorded: `opening::@- ~ <recorded>` is empty. A hand `jj commit` in the chain is
    refused, naming the fix, and local-ladder intermediates are reported as not yet collapsed,
    `--commit` waiting for them.
  - Done is frozen (wink): a `done` or `dead-end` rung's heading and block match its own commit's,
    never deleted or changed, the prose under them editable, and vc-x1 refuses to continue until
    one changed is restored. Done rungs are not renamed, unpublished ones included.
  - Generated: `zTOC.md`'s ladder is the one the committed record or the working copy's makes, any
    other a hand edit, refused, the fix being an edit of `TODO.md`.
  - Bookmark: the cycle's bookmark is on the tip, and a move is reported.
  - Heads: vc-x1 commits on the cycle's chain alone, and `--status` reports a head forking off it.
    `--close` refuses while a work commit an agent commit names is reachable from neither the
    closing nor a pushed ref, joining it by `--close <REV,...>` or tagging it clearing that.
- **Starting a cycle.** `--open` needs nothing, and over a cycle in progress it makes nothing and
  prints the ways to end it.
  - Without `--title` the heading is the placeholder `### (untitled)`, editable until the opening
    commits, whose `--commit` refuses the placeholder. The opening's heading is then frozen and the
    closing pairs with it, the `###` heading still free to drift.
  - Without `--bookmark` the bookmark is provisional, `cycle-<ts>`, `<ts>` UTC to the second in ISO
    8601's basic form, and renamed to the title's slug when the opening commits. A name the user
    gave is never renamed.
  - `--bookmark-rename <new>` renames the cycle's bookmark on any stage, the record with it, free
    before a draft push and a push after one, its approval asked.
  - `--bookmark` on the later stages, which today names the cycle, goes, the record holding it.
- **The rung lifecycle.** A rung is any work or experiment, with the agent's help or without.
  `--rung-start` and `--rung-stop` edit `TODO.md` and `zTOC.md` in the work `@` and make no commit,
  so a rung in flight shows in the ladder.
  - `--rung-start` marks a rung `current` and records `agent-at`: the first rung not started, or
    `--title`'s, moved up to be next with its subsection. `--title X --insert` adds a heading as the
    next rung, so a ladder is built as it goes. Refused while a rung is current.
  - `--rung-stop` returns the current rung to not started, its edits left alone.
  - `--commit` commits the current rung or `--title`'s, writing `done` and `@`'s change id, and is
    refused with no rung in flight and no `--title`.
  - `--commit --dead-end` commits a rung given up, its attempt kept in history, then inserts and
    starts `revert: <rung title>`, `@` restored to the parent's tree but for the record and the
    version file, so the revert is its own reviewed commit.
  - The quick path: `--open`, `--commit --title "..."` for the opening, then for each rung
    `--rung-start --insert --title "..."`, the work, and `--commit`.
  - Landed in part by **feat: one cycle flow, plan, rungs, close** (2026-11-21): `rung next`,
    `rung stop`, and `rung commit`, `(current)` the working copy's alone, which is `m-13`'s fix,
    and the plan started and committed by `cycle plan start|commit`. Left here: `agent-at`
    recorded, `--title` and `--insert` choosing the rung, and the dead-end commit.
- **Scopes and pairing.** `-s u`, unpaired, joins `b`, `w`, `a`, and `p`, taken by `commit`,
  `squash`, `cycle --commit`, and `cycle --close`.
  - `u` is the work-repo of a dual workspace committed with no trailer and never covered. `p` is a
    plain repo, with no agent-repo, and stays refused on a dual workspace's sides. In a line: `p`
    says there is no agent-repo here, `u` that there is one and this commit does not involve it.
  - The scope is chosen at the commit, by what happened: `-s b` when the agent helped, `-s u` when
    it did not, and `-s w` for the N:1 case. `-s u` warns when the agent `@` differs from the
    rung's `agent-at`, a session having written during the rung.
  - The Land commits the agent `@` for the work commits with a forward `ochid:` alone, so a cycle of
    unpaired commits makes no agent commit.
  - The durability obligation starts at a paired commit: a work commit an agent commit names stays
    reachable from a pushed ref, landed, kept as a `dead-end` rung of a landed or tagged cycle, or
    tagged. An unpaired commit, or an experiment never committed, is kept or dropped freely.
- **The closing.** The shape is declared at the closing.
  - `--close --multi-step` takes `--trapezoid [<target>]` or `--linear`, and a bare one is refused.
    `--trapezoid` takes its target from `--land <target>` when it has none, `--trapezoid A --land B`
    is refused, and `--linear` takes none. The conflicting flags are refused as they are parsed.
  - The shape is checked against the count of the recorded commits.
  - A done closing is refused while a work rung is current or not started: commit it, dead-end it,
    or delete it, a rung not started always deletable.
  - A dead-end closing, `--close --multi-step --dead-end [--revert]`, leaves the rungs not started
    in the record unmarked, refuses a current one, and renames the closing heading `<cycle title>
    dead-end closing` before its commit, so the ladder names the commit's title. `--revert`
    restores the opening's parent tree but for the record and the version file, which still moves
    forward.
- **How a cycle ends.** Durable is reachable from a pushed ref, a remote keeping no commit without
  one, and a tag is the ref for a dead-end not landed.

| # | How the cycle ends | Durable by | The next cycle begins | `--yes` |
|---|---|---|---|---|
| 1 | `--close --multi-step [--dead-end] --trapezoid\|--linear --land <target> [--push]` | the target, and its version tag | `--open` | no |
| 2 | `--close --multi-step --dead-end --tag [<name>] [--push]` | the dead-end tag | `--open --from <target>` | no |
| 3 | `--close --multi-step --dead-end --no-tag` | nothing, until a tag is pushed | `--open --from <target>` | yes |
| 4 | nothing committed | nothing needed | `--open` | no |
| 5 | outside the tool: `jj abandon`, a bookmark deleted | none | anything | cannot ask |

- **The tags.**
  - The version tag, `m-14`'s ask: `--land <target>` tags the commit the target moves to
    `v<version>`, read by `[version]`'s `file` and `pattern`, `[land] tag = "v{version}"` setting
    the form. `--no-tag` skips it, a tag at the same commit is a no-op, one at another commit is
    refused naming both, and a workspace with no `[version]` gets none, said. A landed dead-end is
    tagged too, its version having moved forward.
  - Tags are lightweight, made by jj-lib with no git spawn, the tagged commit's title saying what it
    is.
  - The dead-end tag is named `dead-end-<ts>`, `<name>`, or `<name>-<ts>`, `<ts>` UTC to the
    millisecond in ISO 8601's basic form, `20261116T215837.123Z`, since a ref holds no `:`. A name
    taken, locally or on the remote, is refused. `--tag-dead-end <rev> [<name>]` tags a closed
    dead-end after the fact, row 3 becoming row 2.
  - A work-repo push carries the local tags `origin` lacks, listed in its plan and `--dry-run`, tags
    first, a clash stopping it. The work-repo alone is tagged, agent commits being on the agent
    `main`.
- **After a dead-end.**
  - `--push` is the publish, as on every stage, so a dead-end is reviewed locally first.
  - `--open --from <target>` follows an unlanded dead-end. It prints the dead-end's version and
    refuses an opening whose version is not above it, so no `X.Y.Z-N` is built twice. It brings
    forward the dead-end closing's `## Continuation notes`, `## Todo`, and `## Waiting` when the
    target is where the dead-end opened, and is refused otherwise, those carried by hand.
  - An agent push names the agent commits whose `ochid:` resolves to nothing on the remote, from row
    3 or 5, and pushes anyway: the agent-repo stays whole, and the session is found from the
    work-repo by time.
- **Reports.** `--status` reads the record: the ladder, the rung in flight, the commits not pushed,
  each failing invariant with its fix, the forked heads, and a dead-end not durable, the last two
  also reported by the acquaint repo check and `--open`. Every new flag completes its values by
  `clap_complete`'s dynamic completers: the targets, the rungs not started, the default tag name,
  and the dead-ends not tagged.
- **Resuming** (wink + agent, 2026-11-16, from **docs: CONTRIBUTING.md names the project's
  tasks**, whose cold restart would have needed a continuation note to resume). The agent-files
  state how a session picks a cycle up, so what a note said becomes a rule and the record.
  - The acquaint's repo check counts uncommitted work on a cycle's bookmark, with a `current` rung
    or a cycle with no commit, as that rung in flight, not a finding.
  - A rung with work in the `@` resumes at the per-rung flow's validate and then "please review".
    Asking again is cheap and always right, so how far a review got is not recorded, and an
    interrupted iteration loses only the conversation, which the agent-repo keeps.
  - We think a cycle with no commit and no work rung shows the one unlinked rung a single-step
    closing would make, so a cold reader is not told of an opening that may never be committed.
  - The continuation notes shrink to the loose ends outside any cycle, a message to answer or a
    check a Land leaves the next session, and what a Todo entry or a parked head can hold moves
    there, so the section may come to read `_None._` between sessions.
- **Migration.** A cycle in progress whose record has no blocks is migrated once, by the first stage
  that runs, its done rungs' blocks taken from the old branch revset, the inference's last use, and
  an ambiguous one refused. This cycle migrates itself once the recorded-state rung's dev build
  takes over.
- **The agent-files**, to `v0.3.1-16`: `AGENTS.md`'s Acquaint, Cycle-record, Cycle shape,
  Unplanned work, the per-rung flow, Committing vs pushing, Close-out and its continuation notes,
  and the rules index, `jj.md`'s Land and push, `notes.md`'s Todo format's continuation notes, In
  Progress block, and zTOC format, and `cycle-model.md`'s specimens, a dead-end rung,
  an unpaired rung, and an unlanded dead-end among them.
- **The rungs**, provisional, between the opening and the closing:
  - `feat: a rung's state is recorded in TODO.md`
  - `feat: rung next takes --title and --insert, and records agent-at`, the rest of the rung
    lifecycle, `rung next|stop|commit` landed by **feat: one cycle flow, plan, rungs, close**
  - `feat: -s u commits the work-repo unpaired`
  - `feat: the cycle's bookmark is provisional, renamed by --bookmark-rename`
  - `feat: a closing names its shape, and its target once`
  - `feat: a dead-end rung and a dead-end cycle revert`
  - `feat: land tags the version, and a dead-end lands on a target or a tag`
  - `feat: open over a cycle in progress, and open --from`
  - `feat: reports name forked heads and dead-ends not durable`
  - `docs: the agent-files record a cycle's state`
- **Considered and not taken:**
  - `zTOC.toml` or `zTOC.json` as the record, wink's first thought, a second source beside
    `TODO.md`.
  - Cutting the branch only at bookmarks not descending from the opening, still an inference.
  - Storing rung numbers, which shift on every insert.
  - `cycle --start`, reading too like `--open`, and `rung start`, a positional verb.
  - `--commit` taking the first rung not started, a guessed rung being the bug this removes.
  - Always a trapezoid, each rung's commit the merge (wink's thought): it rewrites the previous
    rung at every commit, and a closing with `--land` lands at any rung without that.
  - `-s p` meaning unpaired in a dual workspace, which loses the refusal that catches `p` in the
    wrong place, and the scope defaulted from `CLAUDECODE`, which says who typed the command, not
    whether the agent helped.
  - `--open` closing a cycle in progress as a dead-end, too easy, wink's, and the next cycle stacked
    on the dead-end, which lands it unasked.
  - `--push-dead-end`, wink's lean, `--push` kept so a dead-end is reviewed before it is published.
  - Annotated tags, which jj-lib does not make, so a git spawn against `clippy.toml`'s register.
- **Carried and left out.**
  - A block per rung is a trial, wink's "see how the noise feels".
  - The dead-end's rungs 1 and 2 hold the `(done)`-only ladder and its tests to take back, and its
    closing rung says what today's dead-end path taught. `m-13` and `m-14` are told when it lands.
  - Out of it, each its own entry: **feat: a short form for ending a cycle**, **feat: a cycle takes
    an added bookmark**, and **A parked head is durable and continues on any machine**.

### feat: agent-files-size should exclude custom.md

From ~/tmp/t85-22 while testing multi-step:
- Please leave custom.md out of the agent-files size count. It's local to one workspace and
  gitignored, not part of the shared set, so counting it mixes one machine's overrides into a
  number meant to track the set. Two places: the counting rule in notes/agent-files-size.md
  ("wc -l over AGENTS.md, custom.md, and agent-data/*.md") and `vc-x1 agent-files size`, which
  lists custom.md in its count.

### feat: `vc-x1 config` says run the retired `--validate`

From ~/tmp/t85-22 while testing multi-step:
- The schema header `vc-x1 config` prints still says "run `vc-x1 config --validate`",
  which was retired at 0.80.6 in favour of `vc-x1 validate-config`, but actually
  `config --validate` is more correct with our current style where we want to retire
  hyphenated commands.

### A parked head is durable and continues on any machine

(wink + agent, 2026-11-10, 15, and 16) A cycle's work sometimes waits off its chain, a rung's edits
set aside for an unplanned rung, or a cycle stopped for the night. Each is a head beside the
cycle's, a bushiness with a cost, worth it once the head is durable, on the remote, and continued on
this machine or another. Merged from **feat: cycle sets a rung's edits aside and takes them back**
and **Work in progress is durable and continues on any machine** (wink, 2026-11-16).

- **The set-aside** (wink + agent, 2026-11-15, from **fix: a cycle commit marks no rung current**).
  Unplanned work sets the next rung's edits aside as a jj commit with a local bookmark, and that
  cycle did it by hand: `jj restore` of the version files, `jj commit`, `jj bookmark create`, and
  `jj new` on the cycle's tip, with a `jj rebase` and a bookmark delete to take them back. The hand
  bookmark is what found the branch revset's bug, so the tool should own the steps.
  - `cycle --set-aside` saves the working copy as a commit under a local bookmark, leaves the
    version and record files out so the return cannot conflict on them, and puts `@` back on the
    cycle's tip.
  - `cycle --take-back` rebases it onto the new tip and deletes the bookmark.
  - The names follow the stage flags and are to be settled at the opening.
- **Work in progress** (wink, 2026-11-10). A cycle stopped for the night was made durable by a work
  and an agent commit titled `wip`, pushed, and removing them took two abandons and two backward
  pushes by `jj`, since `vc-x1 push` would fold the agent `@` into the last rung's agent commit. A
  scheme is wanted that makes work in progress durable, on the remote, and easy to continue on this
  machine or another, then leaves no trace in the cycle's history once the rung it belongs to is
  committed.
  - We think a separate ref, a `wip/<bookmark>` on the remote holding both `@`s, is the shape: the
    cycle's bookmark and the agent `main` never move for it, and a `continue` fetches it into `@`.
  - What the other machine's session reads is part of it: the continuation notes ride in the work
    `@` and the transcript in the agent `@`.
- **One mechanism**: name, push, fetch, take back. A parked head changes, rebased when taken back,
  so its ref is a remote bookmark, durable until deleted, not a tag, named for its cycle,
  `aside/<cycle bookmark>` or `wip/<cycle bookmark>`, and its take-back deletes it locally and on
  the remote, a push. No agent commit names a parked head until it lands through a rung.
- Once **feat: a cycle's state is recorded, and every end is durable** lands, a hand set-aside no
  longer cuts the cycle's branch, and its `--status` reports a parked head as parked, not forked.

### feat: a cycle takes an added bookmark

(wink + agent, 2026-11-16, from **feat: a cycle's state is recorded, and every end is durable**)
`--bookmark <new>` would add a bookmark beside the cycle's own, which `--bookmark-rename` renames.
Left out of that cycle: each added bookmark invites a head off the cycle's chain, a head an agent
commit names must be made durable, and the record's change ids already address every rung. When a
need appears, it settles whether an added bookmark stays where it is made or advances, whether a
draft push carries it, and whether the Land deletes it.

### feat: a short form for ending a cycle

(wink + agent, 2026-11-16, from **fix: a cycle commit marks no rung current**) Ending a cycle takes
many flags, `--close --multi-step --dead-end --trapezoid --land main --push` for one. Once the long
forms have been used, a short form is weighed: presets in vc-x1, each expanding to one way of ending
a cycle and printing the long form it ran, so every adopter has them, or a `cargo xtask`.

### close, land, and push compose with testing, to re-deliberate

(wink + agent, 2026-11-02, moved here 2026-11-05) The plan of the cycle that opened as **feat:
close, land, and push compose with testing** and closed as **feat: test repos, vc-dr-apply, and the
v0.3.1-(0,1,2) agent-files**, whose landmark `df633e81` holds it whole: that cycle built what the
plan needs and left its rungs below unstarted. Wink's call (2026-11-05): it goes first and is
re-deliberated before any of it runs, since it was laddered before **The Land is one command,
agent-files v0.3.1-3**, **commit's --body is optional**, and **vc-x1 do runs a recipe of vc-x1
commands**, which overlap it, the last proposing stage flags and recipes for what its three steps
compose.

#### Its problem

(wink + agent, 2026-11-02) Closing a cycle should be obvious, and to the user's liking, and `vc-x1`
should help them do it properly. It does not:

- A local cycle's closing holds `ocid: .../xxxx` until `vc-x1 land` commits the agent `@`, and that
  rewrites all of the cycle's commits, 12 last time, so what was tested is not by SHA what lands.
- The way through took five steps, which wink called a non-starter, and the one-command answer
  gives up the test pause.
- `land` needs the agent repo, so a work-only land, a merge or rebase, or a share for others to test
  drags in a permanent link it does not need.
- Nothing says where a cycle stands or what may come next.
- The commands are already separate, so that is not the problem, wink's (2026-11-02). They do not
  compose: the user wants to test between any two of them, passively by `validate`, and actively by
  you, me, and others running a build named by `profile.<name>.suffix`. Today that is by hand and on
  the real repos, and full `validate` runs `cargo fmt`, which can dirty the `@` the next step needs
  empty.

#### Its solution

Provisional. Three steps, each doing one thing, that compose with testing:

- Every step leaves a state that can be tested, nothing half-done.
- A step may repeat, so the user can test, tweak, and close again.
- Testing does not disturb the cycle or block the next step.
- Each tester's binary says what it is, its suffix the build and its version the commit.
- Exit codes can be trusted, so the steps and the tests chain in a plain shell, and `vc-x1` does not
  run the tests itself.

The steps:

- close makes the cycle's final shape, single-step or a trapezoid, local, with `--scope` defaulting
  to work. It may be run again, and the agent and the user keep iterating on it.
- land merges or fast-forwards onto any bookmark, local, and it may repeat. `--scope` defaults to
  work, and it takes any scope that applies.
- push to any other bookmark shares the work for backup or testing, with `xxxx` still in it. Push to
  a release bookmark with `-s b` seals: it commits the agent `@`, fills the `ocid:`, refreshes any
  stale `pcid:`, checks each tree unchanged, and publishes the agent repo first.
- A release bookmark is one the user treats as permanent: `[release] bookmarks`, or `main` and
  `master` when that key is absent. Work alone with an unsealed agent commit is an error there,
  unless `--yes`.

The links follow one general rule, for any mix of work and agent commits:

- `ochid:` is one line per related commit, on either side.
- Every `ocid:` is the SHA of an agent commit the same commit's `ochid:` lines name, matched by
  resolving it and not by line order.
- A work commit's `ocid:` is real only when its agent commit was made before it, wink's
  (2026-11-02), and otherwise stays `xxxx`. So most are `xxxx`, rungs included and on a release
  bookmark, and are never rewritten. In an N:1 cycle only the closing has a real one, the seal
  committing the agent repo before the closing's final form. In 1:1 pairs every commit has a real
  one.
- Each agent commit's SHA is carried by exactly one work commit, the last it names.

#### Its acceptance check

By `vc-x1-dev`, on repos made by `init --test-repo <path>/<repo-name>`, in a table-driven test:

- An N:1 cycle: close leaves every `ocid:` at `xxxx`. A tweak and a second close work. `land` with
  no `--scope` leaves the agent repo alone, and a push to any other bookmark keeps `xxxx`, at any
  scope.
- A push to a release bookmark with `-s b` commits the agent `@`, fills only the closing's `ocid:`,
  leaves every rung's `xxxx` and SHA unchanged and the closing's tree identical, and pushes the
  agent repo first. Pushed to a second release bookmark, the commits are already sealed and nothing
  changes.
- A push to a release bookmark of work alone, with an agent commit no commit carries the SHA of, is
  an error naming `-s b` and `--yes`, and with `--yes` it publishes and warns. An unsealed closing
  naming another agent `@` is refused, and a release bookmark that moved is refused before anything
  is committed.
- The release bookmarks: with no key, `main` and `master`, so an old config works, and with
  `[release] bookmarks`, that list alone, a project's `main` then being an ordinary bookmark.
- A test between any two steps, `validate` or a suffixed build, changes nothing the next step
  depends on, and the next step runs.
- Two clones of one local remote give a moved trunk and another's commits, with no network.
- 1:1 pairs carry a real `ocid:` on every commit and never `xxxx`.
- `validate-desc` and `lookup` accept 1:1, N:1, 1:M, N:M, and mixed, and this repo's `main`, where
  every rung of **feat: improve trailers** carries an `ocid:`, reports what it reports today.
- close, land, and push each end by printing where the cycle stands and what may come next.
- `vc-x1 validate` passes.

#### Its deliberation

- Close makes no agent commit, wink's (2026-11-02), reversing the agent's proposal: the agent and
  the user iterate after close, the conversation belongs in the cycle's own agent commit, and rework
  stays free since nothing on the agent side names a rung yet.
- The seal is the push to a release bookmark, wink's (2026-11-02), reversing the agent's
  land-as-seal: land may be a merge or a rebase on any bookmark, and sharing to test needs no
  permanent link. Only the release line is permanent.
  - The cost: no test at the final SHA before the release, only at an identical tree, and the
    binary's embedded SHA differs. A tester's SHA for the closing never reaches `main`, the rungs'
    do.
  - It bends **Only push publishes**, one push rewriting before it publishes, so it says so plainly
    and `--dry-run` shows every rewrite.
  - We think sealing is callable on its own too, since a pull request's merge is GitHub's and runs
    no `vc-x1 push`. It is built as a step of its own, whether or not it gets a flag now.
- `ocid:` is real only when the agent commit came first, wink's (2026-11-02), so a rung's stays
  `xxxx` rather than being absent or rewritten, and the commit that carries an agent commit's SHA is
  the last it names, wink's and the agent's, generalizing closing-only. A reader goes from a rung to
  its agent commit by `ochid:`. Wink's "next commit" is the fallback once the last is on the release
  line, a one-way link. Rejected as the norm: on a closing, "next" is the next cycle's opening, so
  `main`'s landmark would have no link to its conversation.
- Any mix is valid, wink's (2026-11-02): N:M, so readers and validators accept all of it and stop
  requiring links to be mutual. Writers stay at 1:1 and N:1 here, as **commit writes every mix of
  work and agent commits** files, and the agent's mid-cycle commit is **An agent commit mid-cycle
  backs up the transcript**.
- `--scope` defaults to work, always, wink's (2026-11-02), and any scope that applies may be named.
  - It reverses **commit works at every scope, and --local keeps it on the machine**'s `--land`
    requiring `--scope`, since a work-only land moves no agent commit.
  - This cycle does it for close, land, and push, and the rest of the commands stay with that entry.
- The tests run outside `vc-x1`, wink's and the agent's (2026-11-02): composing is the steps' job
  and a shell's, and `validate takes any profile` stays its own Todo.
- The agent repo may have branches someday, merged at a final Land, wink's heads-up (2026-11-02), so
  nothing here assumes the agent repo is linear, and the readers rely on the trailers alone.
- `xxxx` is an error only on a release bookmark, wink's (2026-11-02): it is fine on a test branch
  and probably a mistake on `main`, so the user defines the set, with `main` and `master` hard-coded
  for existing configs.
  - The key is `[release] bookmarks`, the agent's: a property of the repo and not a cycle, and the
    rules say bookmark. `[cycle] trunk` stays, where a cycle lands by default and not what is
    protected.
  - A key that is present replaces the two names rather than adding to them, the agent's: otherwise
    a project developing on `main` and releasing on `stable` could never take `main` off.
  - The check is per agent commit, the agent's: rungs keep `xxxx`, so a search for it would refuse
    every push. Each group of commits naming one agent commit needs one real `ocid:`.
  - Other commands read the same set, `trailers update`'s refusal first, which names the trunk
    today.
  - `--yes` is no human check, an agent typing it as easily, so the agent passes it only when wink
    says so for that push. **Only push publishes** has the mechanism as open.
  - It catches a mistake made through `vc-x1` and no more: a raw `jj git push` or a pull request's
    merge goes around it, and branch protection is the tool for that.
- `vc-x1 close` is a subcommand, the agent's, to confirm: it pairs with `land` and `push`, and
  `commit --closing` shares its code.

#### Its rungs

The rungs as laddered, not started, in their order.

##### feat: the readers take any mix of ochid and ocid

The readers and validators assume one `ochid:` on a work commit and a link both ways. They learn the
general rule first, so no build writes a form it cannot read.

##### feat: ocid is real only when the agent commit came first

A Land rewrites every rung to fill its `ocid:`. It stops, so a rung's stays `xxxx` and only the
commit carrying the agent commit's SHA is written, and `validate-desc` accepts `xxxx` on the others.

##### fix: commit --closing reads the nearest opening and keeps the cycle's base

The two folded `commit --closing` Todos, wink asking if they are one cycle and the answer yes. A
stack's closing reads its own opening, and its first parent is the opening's parent when that
descends from the trunk. We think it refuses when a cycle below is not closed, which answers wink's
question on dangers.

##### feat: land takes @- and the work scope by default

`land` requires `--scope`, refuses work alone, and finds its source from every bookmark. Its
`--scope` defaults to work, leaving the agent repo alone, any scope that applies may be named, and
it takes the folded Todo's `@-` default.

##### feat: a push to a release bookmark seals the cycle

Nothing makes the link permanent once `land` stops. `[release] bookmarks` names the set, in
`vc-config.md` and the generated model too. A push to one with `-s b` commits the agent `@`, fills
the `ocid:`, checks each tree unchanged, and publishes, and it refuses a bookmark that moved and an
`xxxx` naming another agent `@`. Work alone leaving an agent commit unsealed is an error unless
`--yes`.

##### fix: testing leaves a cycle able to continue

A test between the steps can leave the next one refused, full `validate`'s `cargo fmt` dirtying the
`@` that `land` needs empty. A test changes nothing the next step depends on, or the step says what
it found and how to go on.

##### feat: close, land, and push say where the cycle stands

Nothing says what state a cycle is in. Each command ends by printing it and what may come next, and
refuses what may not, and `vc-x1 close` arrives.

##### docs: the rules and README name the three steps

The README and **agent-files(proposal): v0.3.1**: **A cycle stays local until its Land**, **Land is
the sequence, and `vc-x1 land` its integrate step**, **Only push publishes**, and **Work commits
link by URL** are rewritten, and the Terminology gets a word for what makes a cycle permanent, we
think "release". The rules themselves change in that proposal's cycle.

#### The Todos it folds

##### commit --closing reads the nearest opening's title

(wink 2026-11-1: this these 2 `commit --closing` should be one cycle?)

(wink + agent, 2026-10-26) Without `--title`, `commit --closing` takes the cycle title from the
opening above the trunk, and with cycles stacked on one line it reads the oldest: the closing of
**feat: vc-x1 land** came out as **feat: vc-x1 commit takes a revision closing**, the stack's first
cycle, and was made with `--title`.

- The opening read is the nearest below the tip, the cycle's own, so a stack closes its top cycle.
- A test closes a stack of two cycles without `--title`.

##### commit --closing merges onto the cycle's base when it was opened above the trunk

(wink 2026-11-1: this seem convient, but not sure the why,when,downsides,dangers)

(wink + agent, 2026-10-26) `commit --closing` merges the trunk with the tip, so a cycle opened
above the trunk, on an unlanded series as **feat: vc-x1 land** was, gets a closing whose first
parent is the trunk, and the cycles below it leave `main`'s first parents for the second parent's
ladder. That closing was re-parented by hand onto the fix commit its opening sat on.

- The first parent is the opening's parent, where the cycle's bookmark was created, when that
  descends from the trunk, and the trunk otherwise, so `git log --first-parent` reads one commit
  per cycle.
- A test closes a cycle opened above an unlanded one and checks both parents.

##### land lands @- by default

(wink + agent, 2026-10-29) `land`'s `--source` defaults to "the one local bookmark besides
`--onto`", which depends on every bookmark in the repo and fails once there are two. The rest of
vc-x1 works from the line's `@-`, `push` moving its bookmark there and `commit --closing` naming it.

- `--source` left out is `@-`, with the work `@` empty: what lands is then the tree validation ran
  on, and nothing uncommitted is left behind. `commit --closing` without `--land` leaves exactly
  this, the closing at `@-` and an empty `@`.
- A non-empty work `@` is refused, naming `--source`, rather than warned about, since a land is
  pushed and permanent on the trunk. A merge `@`, whose `@-` is ambiguous, is refused too.
- The empty check is the work-repo's alone: the agent `@` holds the session and is never empty.
- An explicit `--source` lands what it names, with no check of `@`.
- The cycle's bookmark is found from `@-` as today: its own, else its nearest parent's above
  `--onto`, several refused with the list.
- The help: `--source <BM|REV>`, "The cycle's last commit, a bookmark or a revision [default: @-,
  with @ empty]".

### The Land is one command, agent-files v0.3.1-3

(wink + agent, 2026-11-04) The Land of **feat: test repos, vc-dr-apply, and the v0.3.1-(0,1,2)
agent-files** took three commands, `land`, `push -s b --bookmark main`, and `delete-bookmark`, where
`land -s b --onto main --push` does all three, and its close-out four more, `commit --closing`,
`commit -s a --covers`, `trailers update`, and `push -s b`, where `commit --closing ... --land
--push` does them and the Land too. The agent followed `jj.md`'s numbered Land list, which names
`land --push` only as "steps 2 and 3 as one" and not its deleting the topic on `origin`. The
agent-files draft `v0.3.1-3`, wink's call.

- `jj.md`'s Land section leads with the one-command forms: `commit --closing <BM|REV> --land --push`
  to land at the closing, and `land -s b --onto <trunk> --push` to land later, each publishing the
  agent repo first and deleting the cycle's bookmark on `origin`. The numbered steps stay as what
  they do.
- The install is part of the Land, after its push, so At rest's hard stop follows the install and
  not the push: today the two disagree, `jj.md` putting the install last and At rest stopping at the
  final push.
- `land`'s hint for a topic still on `origin` names `--push` first, `delete-bookmark` after.

### commit's --body is optional

(wink + agent, 2026-11-04) `commit` refuses a commit with no `--body`, "--title and --body are
required without --closing", and refuses `--body ""` as blank, so a title-only commit, ordinary in
git and enough for a one-line fix or a test repo's rung, cannot be made. The body's form is a rule
of the agent-files, Commit description, and the tool enforcing it makes every user carry the
agent's convention.

- No `--body` commits the title alone and warns that the body is missing.
- `--body ""` commits the title alone with no warning, the empty body asked for.
- The closing's defaults are unchanged: the opening's title, and `[closing] body` or the opening's
  body.
- The change is `description`'s match and the blank check in `src/commit.rs`, and
  `scope_title_and_body_are_required` becomes a test of the three cases.

### vc-x1 do runs a recipe of vc-x1 commands

(wink + agent, 2026-11-04, reworked 2026-11-05) commit, close, trailers, land, push, and install are
operations, and today they compose only where a flag was wired for it: `commit --push`, `commit
--closing --land --push`, and `land --push` work, while `commit --land` without `--closing`, `commit
--push NAME`, and a `land` with no `--onto` do not, so which forms work is a matter of history. A
chain typed on one line, `commit ... + push + land`, was weighed and set aside, wink's call after
sleeping on it: it is error-prone, shell completion cannot follow its operations' different flags,
and a long line is cumbersome to type and to edit. Two ways in replace it, on one model of the
operations.

- The model: each operation is a step from a state to the next, with a precondition, so any order is
  free where the state is valid for the step. A step's outcome is valid, refused, or a nop, nothing
  for it to do: `commit` with an empty `@`, `push` with nothing new, `land` with the trunk at the
  source already. A nop is reported and the run goes on, and `--strict` makes it an error. Whether a
  plain `commit` keeps today's "nothing to commit" refusal or only `--strict` does is open, and we
  think the command alone and the step in a recipe behave the same.
- Stage flags: a command takes its later stages as flags in a fixed order, commit, close, land,
  push, install, `commit -s b --title ... --body ... --close --land --push`, every combination
  working and checked by the state, not only the pairings wired today. One command and one flag set,
  so completion works, and a nop stage is skipped.
- Recipes: `.vc-config.md`'s `[recipes]` names lists of `vc-x1` invocations, read as `[validate]`
  reads its lists, split on whitespace with no shell, globs, or pipes, each line a command that
  could be typed and completed alone. `vc-x1 do NAME` runs one, stopping at the first failure and
  naming the line. `{title}`-style placeholders are filled by `--set title="..."`, as
  `vc-dr-apply.sh` fills `{name}`, after the split, so a value with spaces stays one argument.

```toml
[recipes]
land = [
  "vc-x1 commit -s b --closing @- --land --push",
  "vc-x1 install",
]
```

- A recipe's lines each plan themselves, so a refusal on a later line comes after the earlier ones
  ran. `do` refuses a recipe with a line that does not publish after one that does, and on a failure
  names the `jj op restore` point taken before its first line. We think planning the whole recipe
  against a model of the state, before anything moves, comes later, the runner calling `vc-x1` lines
  in-process.
- `[validate]` is a recipe too, so the two may share the runner.
- One report at the end says where the cycle stands, the carried rung **feat: close, land, and push
  say where the cycle stands**.
- The existing combined flags become stage flags, or retire. It subsumes the composing rungs of
  **close, land, and push compose with testing, to re-deliberate**, **feat: land takes @- and the
  work scope by default**, **feat: a push to a release bookmark seals the cycle**, and **fix:
  testing leaves a cycle able to continue**, and the one-command half of **The Land is one command,
  agent-files v0.3.1-3**, and **A hyphenated subcommand becomes a command and a flag** names its
  verbs, `close` for `commit --closing`.

### commit works at every scope, and --local keeps it on the machine

(wink 2026-11-01, I want to discuss have most/all vc-x1 command not require `--scope` and default
to `--scope work` if not "dangerous".)

(wink + agent, 2026-10-30) Wink's desire: every variation of `vc-x1 commit` works at every scope,
and a dangerous combination is an error unless `--yes` is given, what is dangerous still to be
decided. Found trying a cycle held local, every commit by `commit -s w --no-push` with one agent
commit made at the Land. Folds in **commit and land take the same scopes**, which planned to drop
`commit -s a`, the opposite.

- `--local` and `--no-push` mean nothing leaves the machine, the default since **feat: ochid trailers
  are URLs**, where a bare `commit` stays local and `--push` publishes.
- `--scope` is optional and defaults to `work`, `por` in a plain repo, wink's (2026-10-30), since
  `-s w --local` is a plain repo's commit with a link back, and a plain `vc-x1 commit` is then a
  rung. This holds for `--opening`, `--closing`, and `--push`, and `vc-x1 push`, the same as `commit
  --push`.
- `--land` requires `--scope`, and `vc-x1 land` the same, dropping its default of `both`, wink's
  (2026-10-30): a Land has a new destination, so it is assumed dangerous for now.
  - Reversed by wink (2026-11-02), `--scope` defaulting to work, always. **feat: close,  land, and push
    compose with testing** does it for close, land, and push, and the rest stay here.
- A pushed work commit whose `ochid:` names an unpushed agent commit is not dangerous, wink's
  (2026-10-30). The link is dead until the agent side is pushed, which is obvious to the user. The
  commit is still work, to modify, squash, fork, or merge, and `--push` makes it durable while it
  stays fluid. Whether a Land's result is durable is the user's to decide.
- `--closing --squash` folds a ladder into one commit with the bare cycle title, no " opening" and no
  " closing", a single-step cycle by its commit count. Considered, not decided, wink + agent
  (2026-10-30). We think it refuses a merge in the range, a bottom title with no " opening" and no
  `--title`, `-s a`, and any range whose commits carry different `ochid:` values, a `--local -s b`
  ladder among them, since its rungs each have an agent commit. Whether a pushed range refuses is
  open, since a pushed commit is still fluid by the entry above.
- A matrix of command against scope, each cell what it does or why it refuses, in the README's `###
  Write scopes` table and checked by a table-driven test, so a new flag leaves no gap. Goes with
  **docs: each command's -s help names the scopes it takes**, which checks the help against that
  table. Today, by trial on 0.85.17, the `-s a` refusals read from the code and `land`'s help:
  - `b` and `w` take a rung, `--opening`, `--closing`, and `--closing --land`, and `-s w` with
    `--land` or a push publishes both repos.
  - `a` takes a rung, unpaired, and refuses both bookends.
  - `p` takes all of them in a plain repo, and refuses everything in a dual workspace.
  - `land` takes `b` and `p`, and refuses `w` and `a`.
- `-s p` in a dual workspace: `p` stays "no partner", so it works there as an explicit opt-out with
  no trailer. A trailer would make it `-s w --local`, which exists, and a plain repo has no agent
  repo to name.
- A Land is local since **feat: improve trailers**, `--push` publishing it, and a later
  `vc-x1 push -s b` does the same. Open: the name of `--land`'s target beside `--bookmark <BM|REV>`,
  and `push` deleting a published cycle's bookmark on `origin`, which a bare Land leaves there.
- `--closing` at `-s a` does what `--closing -s b` does on the agent side, wink's (2026-10-30): a
  regular commit, no trapezoid, the merge being the work-repo's. We think `--opening` at `-s a` is
  the same, with no bookmark. Open: its title with no opening to read it from in the agent-repo,
  and its trailer, since `-s b`'s names the work closing and `-s a` makes none, today's `-s a`
  commit being unpaired.
- `--yes` passes the danger guard and nothing else. The description review stays the agent's, in
  conversation, at [The per-rung flow](AGENTS.md#the-per-rung-flow) step 8, with no gate in the tool,
  so `--yes` does not excuse it and a waiver is the user's to say. `push`'s `--yes` passes its
  `--step` gates, so that one is reconciled or renamed, and **squash-push shows what it takes, and
  push follows jj** retires `squash --yes`, so the two entries agree first.
- Candidates for dangerous, to be decided:
  - landing a trailer that names an unpublished agent commit, a work-only Land
  - landing a range with a trailer naming an agent change that no longer exists
  - rewriting a commit on the trunk's remote, which `squash` already guards
  - `-s p` in a dual workspace, giving up the rung's link to the transcript.
- The worst danger found is outside `commit`: `squash-push -s a --yes` between `-s w` rungs folds
  the agent `@` the earlier trailers name, so they dangle, and commit and land both still succeed.
  Only `validate-desc` over the range reports it, `[not found]`. A check at the Land or in
  `squash-push` closes it, and until then a cycle held local runs no `squash-push -s a`.
- From the folded entry:
  - the rule that a scope is valid when what it publishes names nothing it leaves unpublished,
    which binds publishing and not committing, so every local cell can work
  - `merge` keeps `w` and `p`, a trapezoid being the work-repo's
  - the repo commands keep `a`: `sync`, `squash`, `squash-push`, `push`, `status`, `move-bookmark`,
    `delete-bookmark`, and `validate-desc` act on the agent-repo as a repo of its own and link
    nothing.
- Open: a held-local cycle's agent commit names only the closing, so the transcript reaches the
  rungs only through their own trailers. **vc-x1 push: record uncovered work commits (N:1
  work<->agent)** plans one `ochid:` line per commit. We think `lookup` from a rung gets the whole
  cycle's agent commit, not yet tried.

### init defaults to --local

(wink, 2026-10-30) `vc-x1 init` makes the workspace on the machine and creates and publishes nothing
unless `--push` asks, as `commit` does in **Only push publishes**. Today it creates the remotes and
pushes, public on GitHub unless `--private`, so a bare `init` publishes a repo.

- `--push` is what creates the remotes and publishes, and the approval it needs is the rest of that
  section's. `--private` and `--push-retries` take effect with it.
- Publishing later needs a way: a workspace with no `origin` has nothing for `vc-x1 push` to push to,
  so `push`, or a command of its own, creates the remotes.
- The trailers: `init`'s cross-links then have no URL to stamp, so they take the path form **feat:
  ochid trailers are URLs** defines, `/.agent-session/<chid>`, and they stay valid after a remote
  appears, the URL being checked only on a URL form.
- The name: `--repo local` is already a category, a local directory of bare repos, which is a remote
  of a kind and not this `--local`, so one of the two is renamed or explained. `clone` is to be
  checked for the same default.
  - **feat: close, land, and push compose with testing** makes `init --test-repo <path>/<repo-name>`,
    with local bare remotes, so that name is not taken by `--local`. What a bare `init` does stays here.

### squash-push shows what it takes, and push follows jj

(wink + agent, 2026-10-28) The rules for rewriting what is published, from the opening that became
**feat: undo takes back the last vc-x1 run**. `squash` refuses folding into a commit on the trunk's
remote without `--yes`, a guard on a local act that undo takes back, while `squash-push -s b` folds a
work `@` it expects empty without showing it, and pushes it. The mistake that matters is a command
taking more than was meant and publishing it unseen, not a bookmark moving sideways. After the undo
cycle and before **squash takes --include**, wink's order (2026-10-28).

- Local acts are not refused, since undo takes them back: squash's trunk refusal becomes its
  existing rewrite warning, and its `--yes` retires as `--dev` did, hidden and refused, freeing it
  for **squash takes --include**.
- A command shows what it takes when that is more than the routine: `squash-push -s b` at rest
  expects an empty work `@`, and a non-empty one is listed, each file with `+n -m`, and asked for,
  `squash --include`'s approval. `squash-push.yes` skips the routine case alone, the agent tail or
  an empty work side.
- Pushes are force-with-lease and nothing more: a backward or sideways move goes, undo reversing
  it, and the lease stops a push over a remote someone else moved. No bookmark is special to vc-x1,
  and a shared repo's guard on its trunk is the server's, GitHub's branch protection refusing a
  force push from every client.
- The agent-repo stays clean in one command, `squash-push -s a` folding the tail into its published
  tip, a local rewrite and a leased push.
- Push's flags are a subset of `jj git push`'s where they overlap, with its meanings: `--remote`,
  defaulting to `git.push`, else `origin`, else the only remote, `-b/--bookmark`, `-r`,
  `--named <NAME>=<REV>` for a new bookmark, and `--dry-run`. vc-x1 adds the scope and the pair,
  the trailers, and moving the line's bookmark to `@-`. What jj does is information, not a
  requirement (wink, 2026-10-28).
- Push's help and module doc say what each scope publishes: the pair only for `-s b`, since `-s a`,
  `-s w`, and `-s p` each publish one repo.
- Open: the trunk a closing merges onto and `--land` lands on, `[cycle] trunk` else `main` today.
  The candidates are jj's `trunk()`, the latest of `main`, `master`, and `trunk` on `origin` or
  `upstream` unless a repo overrides it, and the remote's default branch, `origin`'s `HEAD`, the key
  retired either way.
- **push --from --to moves a bookmark and publishes it** may fold in.

### A bookmark set to where it is commits no operation

(agent, 2026-10-29) `Session::bookmark_set` commits a transaction whether or not the bookmark moves,
so a `commit -s b` leaves two identical "point bookmark ... to commit ..." operations, the commit's
advance and push's, 3 s apart. Found in `jj op log` at the rung **feat: op lists each run and its
operations** of **feat: undo takes back the last vc-x1 run**.

- A transaction with no change is dropped rather than committed, `repo_mut().has_changes()`, in
  `bookmark_set` or in `finish_tx` for every caller.
- Each wasted operation is one more line in the op log and one more step an undo walks back.

### The run record misses workspace init

(agent, 2026-10-29) A `clone` run's first operation in each repo, jj-lib's `add workspace
'default'`, carries no run record, since it is made before vc-x1 opens a transaction. The record is
set at four places, `Session::start_tx` and the snapshot and the two git imports, and workspace
init is a fifth. Seen in a fresh `vc-x1-dev clone`, whose other three operations per repo carry
the run.

- Tag it, or treat the operation before a run's first as the run's base, which is what an undo
  restores to either way.
- `init` makes the same operation and is the other case to check.

### vc-x1 stamps no user, host, or workspace on its operations

(agent, 2026-10-29) In `jj op log` raw jj's operations read `wink@3900x default@` and vc-x1's read
`@`, with no user or host, and its snapshots carry no workspace either. In this work-repo 543
operations are raw jj's, 427 vc-x1's with a workspace, and 389 vc-x1's without.

- Set the user and host through jj-lib's settings, as jj-cli does, so vc-x1's operations read as
  jj's own, the run record saying which run made them.
- The snapshot path sets the workspace as the transactions do.
- A missing stamp tells vc-x1's operations from raw jj's today, and is how a stable vc-x1's
  untagged ones were recognized. The run record replaces that test.
- The op log is local to `.jj` and never pushed, so these stamps and the run record stay in the
  clone that made them: a fresh `vc-x1-dev clone` of this pair begins both op logs at the clone,
  none of the original's operations carried. Commits carry their change ids, `c594f1c0`,
  `c1e9e653`, and `de2e9af7` identical in both, so `ochid:` trailers resolve in a clone (confirmed
  2026-10-29).

### Partner::Landed is any linked partner, and push says a Land made it

(wink + agent, 2026-11-03) Found by the test repo `~/tmp/wt5`: `push -s b` after a plain `commit -s b`
printed "publish main at the partner @- qltqpvvvmryo, which a Land made". `pair::partner` takes any
agent commit naming several work commits, or partnering one that carries an `ocid:`, as `Landed`, and
since the URL trailers every `commit -s b` pair carries one, as will `commit -s a --covers`. The
behavior is right, the agent commit published as it is and the journal left in `@`, since a fold
changes the SHA the `ocid:` names, and the name and the message are left from when only a Land made
such a commit.

- `Partner::Landed` becomes a name for what it is, `Linked` perhaps, and the message says "whose SHA
  the work commit links, leaving the journal in @".
- `Partner::Committed`'s doc says what reaches it now, a pair made with `--no-url-trailer` alone.

### push names a local remote it cannot write

(wink + agent, 2026-11-03) Found by `~/tmp/wt5` with the Claude Code sandbox on: the agent half's push
to the bare repo `~/tmp/remotes/wt5.agent-session.git` was refused with git's "unpacker error", the
sandbox not letting the session write there. Nothing was published, the agent half failing first, but
the message does not say why. Push, on a refused push to a path remote, names the path and says the
write was refused, permissions or a sandbox the likely cause.

### The skeleton's first Todo makes validation run

(wink + agent, 2026-11-03) Found by `~/tmp/wt5`: its first push came before **Configure this
workspace** added `[validate]`, so validation could not run, and the agent said so and pushed on
wink's go, a bend of [Before any push](AGENTS.md#before-any-push) that went unrecorded. The skeleton in
`scripts/vc-dr-apply-base/work/TODO.md` gives a `[validate]` that runs, `full = ["true"]` and `fast =
["true"]` until the project has checks, or `vc-dr-apply.sh` appends it, so a new workspace validates
from its first commit.

- `vc-dr-apply.sh --lang NAME` appends one since **feat: the cycle record returns to TODO.md,
  indexed by zTOC.md, v0.3.1-2 draft** (2026-11-04), `--lang none` the doc checks alone, so what is
  left is an apply with no `--lang`.

### status and validate-desc count the working copies as findings

(wink + agent, 2026-11-03) Found by the test repo `~/tmp/wt5` after its first pair was pushed, both
repos otherwise right:

- `vc-x1-dev st -sb` ends "status: dirty: .agent-session @ has changes", where the rules say clean
  is the work `@` empty, the agent's `@` being the session's data and no finding
  ([Acquaint](AGENTS.md#acquaint), [At rest](AGENTS.md#at-rest)). The verdict says clean, the agent
  `@` named as the session's data.
- `vc-x1-dev validate-desc -sb` reports "1 missing (of 3 total)" on each side, the one being `@`,
  which never has a description. The working copy is left out of the count, or listed as the working
  copy and not as missing.
- The summary counts the links still to be made, wink's (2026-11-03): "N temp", the work commits
  whose `ocid:` is the placeholder `xxxx`, right while their partner is the uncommitted agent `@`. In
  vc-x1 before its backup, six rungs carried it and the summary read "4 valid" with nothing saying
  their links waited on the agent commit.

### lookup builds an index that correlates the two repos

(wink + agent, 2026-11-02) The hypothesis, wink's: with an index, one agent commit per cycle and one
per rung make no difference to correlating the two repos, so `lookup` builds the index in
`<path>/agent-repo-indexes/`, and it is tested with no UI. A lookup from a transcript line today
returns every work commit its agent commit names, 12 commits and 6,372 lines of output for line 1200
of `520a2a50-1afc-4282-a824-bc78c27b7cc5.jsonl`.

- What it maps: transcript spans to work commits, not agent commits to work commits.
- The evidence, strongest first:
  - the trailers, when they resolve
  - the commit calls in the transcript, for rung boundaries
  - the content each `Write` and `Edit` put into a file, matched against each commit's lines
  - time, last, since a Land rewrites committer time and we think only author time holds
- What it is: durable and rebuildable, wink's (2026-11-02). It survives a cleanup, since we think a
  rebuild is costly, and it is never the source of truth, so losing it costs only the rebuild.
  Transcripts only grow, so we think it updates incrementally.
- Disposable is the first implementation, not a principle, wink's (2026-11-05): the obvious step
  from where we are, kept in `tmp-durable/` because it is expensive to build. A purpose-built
  database is something we will probably need, and what it holds as its own, anchored comments being
  authored rather than derived, decides what is the source of truth. The trial of Zed's Delta, in
  **An interactive app for the todo and the cycle-record**, informs it.
- Staleness: it records what it was built from, so a stale entry is noticed and rebuilt, never served.
- Where it lives: `tmp-durable/agent-repo-indexes/`, the agent's, to confirm, so `<path>` is
  `tmp-durable`. Anything inside the agent-repo's tree gets committed with the session, so not there.
  A workspace's own directory rather than a per-user cache, since each index belongs to one workspace.
- What a rebuild costs is measured by this entry's test, as is the index's size.
- The rung boundaries are not a plain search. All 12 of **feat: improve trailers**'s commit calls are
  in its transcript, among dry runs, retries, a removed first closing at line 3897, an opening under
  its old title, and one inside a compound command at line 4145. A commit run outside the session,
  as that cycle's `land --push` was, is not in the transcript at all.
- The test, on real cycles:
  - A cycle committed per rung is the ground truth: build its index with its trailers ignored and
    compare each span's work commit with what the trailer says, **feat: build, install, and run take
    --profile** one candidate.
  - **feat: improve trailers**, one agent commit for 12 work commits, then gets the same queries, and
    each answer is checked against its rung's diff.
  - A count of wrong, ambiguous, and missing answers is the result, and it says whether the
    hypothesis holds.
- Outside the hypothesis: an index does not change what one agent commit means for durability, since
  a cycle's transcript and rungs still sit on one machine until the Land.
- What it unblocks: the TUI or GUI, wink's thinking (2026-11-02), at least two windows, the work and
  the agent, each linear and correlated by this index, with links that cross where the conversation's
  order and the commits' order differ. Related:
  - **lookup matches a line to its write by content** in `## Waiting`, whose matching is the third
    layer here, its fuzzy matching and privacy questions still open
  - **lookup --history steps a region through the commits that changed it**
  - **Chores retire into a session index (post-viewer)**

### An agent commit mid-cycle backs up the transcript

(wink + agent, 2026-11-02) A local cycle's transcript sits on one machine until the agent commit, and
pushing the work bookmark backs up only the rungs. Any mix of work and agent commits is now valid, so
the agent repo can be committed and pushed mid-cycle, each commit one more group of the relation.

- `land` and the seal stop assuming one agent `@` for a cycle.
- A rung a published agent commit names may later be squashed or dropped, and that commit keeps naming
  a change that is gone. `validate-desc` already reports such an id as `lost`, and when that is
  accepted and when it is a fault is to be decided.
- We think it is a flag on `commit -s a`, or a command of its own, and it needs the approval any push
  takes.

### What a session writes after its final push, sandbox on and off

(wink + agent, 2026-11-04) After the final push the transcript keeps growing, and those lines ride
the next cycle's agent commit, as **At rest leaves the tail for the next push** has it. What is at
stake is what the last agent commit does not hold, and whether any of it is lost. The hypothesis was
that Claude Code's sandbox off writes less after going quiet and at `/exit`. Two samples, about the
same:

- `~/tmp/wt5`, sandbox on: 15 lines after the push, 4 more at `/exit`.
- vc-x1's session `40cfc16f`, sandbox off: 15 lines after going quiet, 3 more at `/exit`, 18 in all.

The samples are in `tmp-durable/session-tail-2026-11-03/`: the `jj diff --stat` runs, the 18-line
tail, and the first 20 lines of the next session, `129195c1`.

- Compare the two tails line by line: which records they are, and whether the next session's first
  lines repeat any of them.
- Decide what, if anything, is lost when the agent repo is not committed after `/exit`.

### The agent repo's size

(wink + agent, 2026-11-02) Size has been an ongoing problem with jj, wink's, and something will probably
have to be done. Measured the same day:

- This agent repo's `.git` is 931 MB, and **feat: improve trailers**'s one session file is 11.6 MB.
- One short `acquaint` session in a test repo wrote 542 KB, so jj's default 1 MiB limit on a new file is
  close from the start. Wink's config turns that limit off, and an adopter's does not. `lookup`, the
  index, and the transcript record all want the whole file, so trimming it is not free.
- A run on the default limit, in a test repo by `init --test-repo`, shows when it is hit.

### commit writes every mix of work and agent commits

(wink + agent, 2026-11-02) **feat: close, land, and push compose with testing** teaches the readers and
validators any N:M mix and leaves `commit` writing 1:1 pairs and N:1 cycles. A work commit naming
several agent commits needs a way to be written, for a rung that outlives an agent commit.

- A link added after a work commit is on the release line can only be one-way, the agent commit naming
  the work commit, since that commit is no longer edited. The fallback for carrying the agent commit's
  SHA is then the next work commit.

### cycle --open takes a Todo entry by number or name

(wink, 2026-11-13) `cycle --open --title` moves the `## Todo` entry whose `###` heading is the
title exactly, and with any other title writes an empty scaffold and leaves the entry where it is.
Found testing in `~/tmp/t17`, where an entry was meant and its heading had to be retyped.

- We think `--todo <N|TEXT>` picks it: a number is its position in `## Todo`, 1 the top, and text
  matches a heading case-insensitively, by prefix and then anywhere, several matches refused with
  their numbers.
- The heading becomes the cycle title, so `--title` is then optional, and given with `--todo` it
  renames, the entry's text moving under the new title. That serves a heading that is no
  Conventional Commit or is over 50 characters, as this cycle's own entry was.
- `--dry-run` names the entry found, and `cycle --open --todo <tab>` completes the headings, read
  from `TODO.md` by the dynamic completion `vc-x1` has.
- `--open` with neither `--todo` nor `--title` stays an error, no entry taken by default.

### The completion script calls the name it was typed as

(wink + agent, 2026-11-12) `vc-x1 cy<tab>` completed to `cycle` with the installed `vc-x1` at
0.85.21, which has no such command. The bash scripts `COMPLETE=bash vc-x1` and `COMPLETE=bash
vc-x1-dev` print define one function, `_clap_complete_vc_x1`, named for the package, and each
hard-codes the binary it calls, `"vc-x1"` or `"vc-x1-dev"`. Sourced one after the other, the
second replaces the first, so both names complete by whichever build was sourced last.

- wink's `.bashrc` works around it with a `sed` on each script, the call rewritten to
  `"${words[0]}"`, the name typed. The fix is that the script needs no `sed`.
- We think either does it: the function named for the binary it was invoked as, as `main.rs`
  already sets the bin name, so two builds define two functions, or the script calling
  `"${words[0]}"` itself. The second also serves a copy under a third name.
- `run_cmd::forward_completion` and `tests/cli_complete.rs` are where completion is handled and
  tested. The other shells' scripts are to check for the same collision.
- Found in **feat: improve vc-x1 cycle flow**, which is not its cause: any two builds whose
  commands differ show it.

### lookup takes seven seconds for one line

(wink + agent, 2026-11-12) `vc-x1 lookup --line src/cycle.rs:1` takes 7.3 s in a release build
and 1 m 11 s in the dev build, `vc-x1-dev`, which is unoptimized, the same code in both. Profiled
in the release build, 2994 samples, the time is in three places, none of them the answer's own
work:

- About 45% is building a substring searcher, `memchr`'s `twoway::Finder::new` and
  `build_forward_with_ranker`. It is blame's reach back, `reach_back` in `src/lookup/blame.rs`,
  whose revset is `roots(diff_lines(substring:"<the line>") & ::<commit>)`: jj-lib diffs every
  ancestor, 708 commits here, and its substring match builds the searcher again for every line
  of every diff. Reading those commits is another 5%, in `zlib`'s inflate.
  - We think a pattern compiled once, `regex:` with the line escaped, removes most of it, and a
    file argument to `diff_lines` narrows the diffs read, at the cost of a line that moved
    between files. The rebuild per line is jj-lib's, and worth reporting there.
- About 20% is the timeline, `Timeline::load` in `src/lookup/window.rs`, which reads and parses
  every `.jsonl` at the agent-repo's root on every run: 251 files, 610 MB, 252 thousand lines
  here, each line a full `serde_json::Value`. It grows with every session.
  - We think it loads only the sessions at or after the window's first, parses only the fields
    it places an entry by, or keeps an index in `tmp-durable/`, which the scratch-file rule
    already names as the place for one.
- Under a second, as a trace timed it, is freeing the parsed timeline after the answer is
  printed, which an exit without the drop saves.

How it was measured, to measure again: `perf record -e cpu-clock:u --call-graph dwarf,16384
--user-callchains -F 499 -o tmp/perf.data <binary> lookup --line src/cycle.rs:1`, then `perf
report -i tmp/perf.data --no-children --sort symbol --stdio`. With `perf_event_paranoid` at 2 a
plain `-g` is refused, since it asks for the kernel's call chains too, and `--user-callchains` is
what it needs. The release binary carries no debug info, so the callers were read from the
source and not from the chains. Found in **feat: improve vc-x1 cycle flow**, which did not
change `lookup`.

### vc-x1 list shows the graph as jj log does

(wink, 2026-11-13) `vc-x1 list` prints one line per commit, its change id, its partner's change
id from the `ochid:` trailer, and its title, newest first. Reading a workspace's state, as in the
test of `~/tmp/wt-21-6` that day, took `jj log -r 'all()'` instead, since only it shows what
`list` leaves out:

- The graph: the lines, a merge's two parents, a trapezoid's figure, and which commits are
  immutable.
- The bookmarks with their remote state, `main*` for a local `main` ahead of `origin` and
  `main@origin` where the remote is, which is what showed that `wt-21-6`'s `main` was unpublished.
- Author, time, and commit id, and `(empty)`.

`list` keeps what `jj log` lacks, the partner's change id, and should keep the two repos side by
side under `-s both`.

- We think the graph is jj-lib's: jj's own `jj log` draws it with the `renderdag` crate jj-cli
  uses, so `list` would take the same, or a template, the partner column added to it.
- `-r` takes a revision with its own `..` notation, and `-r '::@'` is an error, the `::` doubled
  into `::::@`, so `-r 'all()'` may be refused the same way. Its revset handling is to check first.
- Its default is `@` and the commits below it to `-n`. `all()`, or the cycle's branch with
  `main`, may be the better default for reading a workspace's state.
- Found in **feat: improve vc-x1 cycle flow**'s testing, not caused by it.

### validate-anchors misses a citation after a wrapped code span

`vc-config-model.md` cites `[[30]]` right after a code span that wraps across two lines, `cargo`
and `test`, and `vc-x1 validate-anchors` reports `[30]` as defined and never cited, on `main` too
(2026-11-11). We think the code spans are blanked a line at a time, so the span's second half
opens one that swallows the citation. The model is generated, so either the check or the wrap
changes. Found by **feat: improve vc-x1 cycle flow**.

### validate-desc -r takes a revset without a word, and clone leaves a symlink

(wink + agent, 2026-11-10) Found at the closing of **chore: complete vc-x1, ready for vc-x2**, and
carried by **feat: improve vc-x1 cycle flow**, whose ladder left them out.

- `validate-desc -r '::main'` scans one commit, `main`, without a word, a revset form the flag's
  help does not promise. `-r main -n 5000` scans the history.
- `clone` into a scratch directory leaves a Claude Code symlink for it in `~/.claude/projects`,
  removed by hand.

### Two cycles in flight conflict in the record and the version

(wink + agent, 2026-11-11) Every cycle edits `TODO.md`, `zTOC.md`, and the version in `Cargo.toml`,
so two cycles in flight conflict in all three at any merge or rebase, whatever the code did. One
cycle at a time has hidden it, and **Parallel cycles** and **vc-x2: cycle --rebase moves a cycle
onto a destination that moved** both meet it. Found in **feat: improve vc-x1 cycle flow**.

- We think the record wants a file per cycle, or a home outside the shared files, and the version
  a scheme two cycles can each advance.

### feat: add a capability in vc-x1 to insert rung with -sw|a|b|p

(wink + agent, 2026-11-11) A rung found to belong earlier in a local ladder can only be appended:
`cycle --commit` commits the work `@` at the tip. An insert puts a rung between two that are made,
in the work-repo, the agent-repo, or both, and it is the first of three ways to reshape a local
ladder, with **A rung is removed from a local ladder** and **A local ladder's rungs are
reordered**. None is built. They wait for one exhaustive experiment, run on a throwaway workspace
as `scripts/cycle-rehearsal.sh` makes one, to find the gotchas before a flag is designed. Raised
in **feat: improve vc-x1 cycle flow**, whose own late rung was appended and not inserted.

What is known going in:

- Work-repo: `jj new --insert-after <rung>` makes the node and rebases the commits above it,
  which keep their change ids, so every `ochid:` naming them stays right.
  - The commits above conflict in what every rung edits: the version's line, `Cargo.lock`,
    `zTOC.md`, and `TODO.md`. It is **Two cycles in flight conflict in the record and the
    version** met inside one cycle.
  - `cycle --commit` cannot commit the inserted rung, since the cycle's bookmark is above it and
    the bookmark advanced must be at or below the commit. `commit -r <rev> --no-advance` stamps a
    commit made by hand, the way that works today.
  - Each rung above is a tree no validation saw, so each is validated again.
- Agent-repo: the node goes in first, so the session's record of the work accrues in it.
  - The agent `@` is the live session. Moving it checks out an older tree, which rewrites the
    transcript file on disk while the harness appends to it. Untried.
  - One session is one transcript file, so a node inserted during a session appends to the file
    the commits above also append to, and they conflict. We think one session per rung, the
    node inserted and the agent restarted, makes it clean, a new session writing a new file.
  - `jj commit` on an `@` that is not the head leaves the new `@` beside the commits above, so it
    is put back on the tip after.
  - The Land reads the agent `@-` in places, and has not been tried with an agent `@` mid-line.
- The scopes: `w` and `p` insert a work rung, `b` the pair, and `a` an agent node alone, a side
  conversation. It may be about an earlier rung, linked by `--covers`, or off topic, with no
  `ochid:`. The link is by change id, so an agent commit appended at the tip is already tied to
  its rung, and the experiment decides whether `a` needs an insert at all.
- Not dangerous: while the commits above are local an insert only rebases them, and `jj undo`
  takes it back. We think it follows `squash`, warning of a published draft and refusing one in
  jj's `immutable()`, and takes no `--yes`, which is the approval of a forced push.

### A rung is removed from a local ladder

(wink + agent, 2026-11-11) A rung that should not have been made is removed by `jj abandon` by
hand, with its heading and its ladder line. A remove does the three together. It is the
dangerous one of the three reshapes, since it discards work where an insert and a reorder move
it. Part of the experiment in **feat: add a capability in vc-x1 to insert rung with -sw|a|b|p**.

- We think it is dry-run by default, as `fix-desc` and `fix-todo` are, showing what it would
  drop and dropping it only when told, and that it takes no `--yes`.
- The agent side: the journal is never deleted, so the rung's agent commit stays, its `ochid:`
  naming a commit that is gone. What its trailer then says is to decide, `trailers` knowing a
  `lost` state already.
- A published rung's removal is a forced push, under the approval any push takes.

### A local ladder's rungs are reordered

(wink + agent, 2026-11-11) Two rungs committed in the wrong order are swapped by `jj rebase` by
hand, and the ladder then disagrees with the record until the headings are moved too. A reorder
moves the commits and the headings together and makes the ladder again. Part of the experiment
in **feat: add a capability in vc-x1 to insert rung with -sw|a|b|p**.

- It meets the insert's conflicts, in the version's line and the record, at every rung moved.
- The agent-repo's order is the order things happened in, so we think a reorder is the
  work-repo's alone, the pairs still linked by change id.

### vc-x2: cycle --rebase moves a cycle onto a destination that moved

(wink + agent, 2026-11-11) A cycle whose destination moved is joined by a merge, at the closing or
at the Land, or rebased, and vc-x1 leaves the rebase to `jj rebase` by hand, decided in **feat:
improve vc-x1 cycle flow**. We think it is one mode, `cycle --rebase <DEST>`, usable at any point
before the Land, so it serves a cycle brought up to date mid-way and a linear close alike, the two
chaining as `cycle --rebase <DEST> --close`.

- It refuses a cycle whose bookmark was pushed unless the user asks, a forced push following.
- It stops at a conflict and reports it, and says the rebased commits are new and not tested.
- The `ochid:` trailers are change ids, which a rebase keeps, so the agent-repo needs no rewrite.
- Every rung edits `TODO.md`, `zTOC.md`, and the version, so a rebase onto a destination where
  another cycle landed may conflict at each rung, whatever the code did.

### vc-x2: the agent-repo stays on main, agent branches set aside

(wink + agent, 2026-11-10) A decision for vc-x2 to inherit, not work. Only the work-repo has a
cycle bookmark, the agent `main` moving with every push. A cycle bookmark in the agent-repo too,
landed with `--onto main`, would make the two sides alike in `push`, `squash`, and `land`, and it
was weighed and set aside, wink's call: the agent-repo stays on `main`.

- The agent `@` holds the live transcript, so it cannot follow the work-repo between branches: a
  move rewrites the files on disk, truncating the live `.jsonl` to the other branch's copy, or,
  with the files kept, carries one branch's lines into the other's commits. A session works on more
  than one branch, so a rule of one branch per session is not feasible.
- Two branches appending to one `.jsonl` conflict at merge, though every line differs, both being
  inserts at the file's end, and separate files merge clean, a test of 2026-11-10. A resumed session
  appends to its original file. The resolution is always both sides by each entry's time, git's
  `merge=union`, which we think jj does not honour, so an auto-merge is feasible, and it was not
  enough, the live file being the obstacle.
- On `main` alone the agent `@` never moves, every agent commit lands on one line in time order,
  nothing is merged, and the `ochid:` trailers pair the repos by change id, so an agent commit needs
  no branch to be found from its work commit.
- One session per workspace stays a rule, not enforced,
  [session-lock.md](agent-data/session-lock.md) the tried `flock` should that change.

### Build config moves to an xtask

(wink + agent, 2026-11-03) vc-x1 does two things. It manages a dual repo, toward its real goal of
showing why and how the work was made, and it validates, builds, installs, and runs. The second half
lives in `.vc-config.md` as `[validate]`, `[build]`, `[install]`, and `[profile.*]`, and `[test]
fixtures` is vc-x1's own test suite's setting, none of which a dual repo needs. We think they got
there because vc-x1 tests itself, the tool that commits being the tool that changes, which most
adopters are not.

- The build half becomes a `cargo xtask`, a binary crate in the workspace run through the alias
  `xtask = "run --package xtask --"`: `cargo xtask validate [--fast]`, `build`, `install`, and
  `run`, with what the tables say today as its code. It builds and installs vc-x1 without being
  vc-x1, so nothing replaces itself.
- `.vc-config.md` keeps hooks: the command that validates and its fast form, and the one Land runs to
  install, each named by the project, `cargo xtask validate` here and `just check` or `make test` for
  an adopter in another language. vc-x1 runs the hook and records that it passed, which is provenance,
  and is the half of **push refuses when no full validate passed on the current tree** that stays in
  vc-x1.
- `[profile.dev] suffix`: `main` moves into the library behind two thin binaries,
  `src/bin/vc-x1.rs` and `src/bin/vc-x1-dev.rs`, so `cargo install --path . --bin vc-x1-dev --debug`
  puts the dev build beside the release. Whether cargo's install replaces a running binary as safely
  as today's `cp` then `mv` is to be checked.
- `[test] fixtures` becomes a constant or an environment variable in `src/test_helpers.rs`.
- Not `build.rs`: it runs before the crate compiles, so it cannot see the binary it would install, a
  cargo it spawns waits on the build's lock on `target/`, and an install from it is a side effect
  outside `OUT_DIR`. It keeps the version stamp, and could add `-dev` to it, its `PROFILE` naming only
  `debug` or `release`.
- Not a separate product binary: a `vc-build` or `cargo-vcx` competes with `just`, `make`, and
  `cargo-make`, and an adopter outside Rust uses its own. It can be extracted later, if several Rust
  adopters want the same flow.
- What it retires or rewrites: **validate takes any profile** and **install has a role and a
  profile**, which reshape the tables this removes, the flag that copies the language tables, agreed
  for the next `init` rung, and the tables **vc-x1 config and init write a simple config** has `init`
  show. **The vc-config program: finish the surface, then shrink it** shrinks by them. The schema in
  `vc-config.md` is compiled in, so `validate-config` and every workspace's `.vc-config.md` change
  with it, only wink's today.

### vc-dr-apply.sh applies vc-x1's rules to a dual workspace

(wink + agent, 2026-11-03) `vc-x1 init` makes a bare dual workspace and stops: the two repos and
their remotes, on GitHub or local and bare with `--test-repo`, `.vc-config.md` with `[repos]` and
`[remote]`, the `~/.claude/projects` symlink, and the first commit. What goes in it is not vc-x1's
problem. A script fills it, `scripts/vc-dr-apply.sh [--from <vc-x1>] [--rev <rev>] [<workspace>]`,
written in the cycle of **agent-files(proposal): v0.3.1**, wink's call, and vc-x1 is its source, the
adopter whose rules a new repo starts from, its working copy's by default and `--landed` its
trunk's. The first use is the repo exploring the
io_uring interface.

- One script for both uses, since they differ only in the `init` before it, which the script never
  runs. A new project is `vc-x1 init --target foo`, then the script on `foo`. Converting an existing
  repo is `vc-x1 init --target . --adopt`, then the script on `.`.
- It lives in vc-x1, a tool shipped beside it and not part of the binary, and moves to a repo of its
  own if it grows or becomes an app. "Apply" names what it does to the workspace's files, and the
  `vc-dr-` prefix still reads once it is on the PATH.
- What a new repo takes, little of it copied:
  - Copied from vc-x1 at the commit: the set, `AGENTS.md` and `agent-data/`, and the generic files,
    `LICENSE-*` on both sides and the agent repo's `memory/MEMORY.md`.
  - Written from skeletons in the source's `scripts/vc-dr-apply-base/`, so they are reviewed
    like the rules:
    - `TODO.md` in [Todo format](agent-data/notes.md#todo-format), since vc-x1's holds its own
      records.
    - `custom.md`, since vc-x1's is gitignored and local.
    - The agent repo's `README.md`, named for the new repo, since vc-x1's says `vc-x1.claude` and
      "bot repo".
  - `.gitignore` lines, the generic ones alone, `/tmp`, `/tmp-durable`, and `/custom.md`, never
    vc-x1's `/target` or `/.fixtures`.
  - `.vc-config.md` is `init`'s, never copied.
- From a commit, never the working tree: `vc-x1 agent-files copy` reads its source's working tree,
  which in a cycle changing the rules holds them half changed. The script reads vc-x1 at `--rev`,
  `main` by default, `git -C <vc-x1> archive <sha> AGENTS.md agent-data` and `git show <sha>:<file>`,
  with the ref resolved to a SHA first, and the commit that takes the applied files records "vc-x1 at
  `<sha>`" in each repo, provenance of the project's start, so a later look at what the rules changed
  since is a diff from that SHA. `--from` defaults to the vc-x1 the script sits in.
- Overwriting, the hazard of a convert, guarded in order of strength:
  - A clean start: the script refuses unless both repos' `@` are empty, so every write is a diff and
    `jj restore` undoes them all. The backstop the rest keep from being needed.
  - A staging directory under `tmp/`, never an extraction into the workspace. A staged entry that is
    absolute, holds `..`, or is a symlink is refused, and so is a write through a symlink in the
    workspace.
  - A plan before any write: each path the script would write is new, identical, or differs, a file
    meeting a directory included, judged by what is on disk, so an untracked or ignored file counts.
    New is written, identical skipped.
  - All or nothing: any path that differs writes nothing, prints the plan, and exits nonzero. Nothing
    is ever half applied. `--dry-run` prints the plan and stops.
  - Each way past a difference is explicit: `--keep-existing` skips them, `--beside` writes
    `<file>.vc-dr` beside each for a hand merge, and `--overwrite <path>` takes one named file at a
    time. No blanket `--force`.
  - One automatic merge, `.gitignore`, which takes the lines it lacks, a union of lines being the one
    merge that loses nothing. `README.md`, `LICENSE-*`, `AGENTS.md`, `CLAUDE.md`, and `TODO.md`, the
    likely collisions in a convert, are never merged, `TODO.md` least of all, since the agent-files
    require their own shape of it.
  - No commit: the script ends by printing each repo's `jj diff --stat` and the `vc-x1 commit` to run
    after review.
- `init --adopt` already holds to the same rule, checked in **feat: init drops --use-template**: an
  existing `.gitignore` is given only the lines it lacks, and nothing else is written.
- A shell script, not an xtask: it is language-neutral, as the repos it fills need not be Rust.
- Deferred: applying a whole template repo, every committed file of its work side and a fixed
  manifest of its agent side, from a local path or by GitHub's tarball and contents endpoints, until
  wink wants a template beyond the rules. The design is in this entry's history at **feat: init
  --test-repo makes a test repo**.
- Not a separate app yet: one earns its place by updating a project that drifted from its source, as
  `copier` does with a three-way merge, where `cargo-generate` only creates. vc-x1 already updates
  the rules by `agent-files diff` and `copy` and the messages repo.
- What `init` owes the script: it never prompts, it does one thing, and `[project] name` makes the
  project name one key rather than a `sed`.
- What it retires: the template repos beside vc-x1, `vc-x1-template`, `vc-x1-template-2`,
  `vc-x1-work-repo-template`, `vc-x1-bot-repo-template`, and `vc-x1-codex-template`, each on wink's
  go after checking which siblings name it, and `[family] template`, today the default source of
  `agent-files copy` and `diff`, which needs another default.

### validate takes any profile

(wink, 2026-11-02) The user tests between close, land, and push, and that test may be `validate` under
any profile, where `[validate]` has only `full` and `fast`, neither tied to a profile. Wink's model of
the other half: install under any profile, named by `profile.<name>.suffix`. That is the opposite of
**install has a role and a profile**, which moves `suffix` out of `[profile.*]`, so that entry is to be
retired or rewritten.

### The exit code says what failed

(wink, 2026-10-30) `vc-x1 <...>`'s exit code should indicate what failed as precisely as possible.
Today nearly every failure exits 1 by the runner's Ok-or-1 mapping, clap's usage errors 2, and only
`agent-files diff` returns a code of its own.

- A documented table, stable once published, with an error type that carries its code, so a command
  returns one by what happened and not by a string. The message stays the explanation, and the code
  is for what acts on the result: a script, a hook, an actor's reply, an agent.
- What the code most needs to say, a first cut:
  - which step of a composed command failed, so `land -s b` says the agent closing, the work closing,
    the agent push, or the work push, and a retry knows what was done
  - refused before anything moved, as against failed partway
  - a guard `--yes` would pass, as against an error it would not
  - a push rejected by a lease, as against the network.
- The shape, wink's (2026-10-30): read in hex, the upper digit is the stage, broader, and the lower
  digit the type, narrower.
  - The upper digit runs 0 to 7, since the shell owns 0x7E and up: 126, 127, and 128 plus a signal.
    So a set top bit always means killed, never one of ours.
  - Stage 0 is before anything moved, so `refused` needs no type of its own and today's 1 and clap's
    2 keep their meanings. Stages are a command's own, `land -s b`'s being the agent closing, the
    work closing, the agent push, the work push, and so on, and each is documented with it.
  - Types are global, the same digit meaning the same thing in every command: a guard `--yes` would
    pass, a rejected lease, the network, a conflict. A lower digit of 0 is unspecified.
- Open: **status prints a verdict per repo and exits with a bit per side** uses 1, 2, and 3 for a
  verdict, which collides with stage 0's types, so one of the two moves. Eight stages may be short
  for a long composed command.

### install has a role and a profile

(wink + agent, 2026-10-30) `[profile.dev]` holds both how a binary is built and what it is installed
as, so `vc-x1-dev` reads as the `dev` profile. Wink's model: they are two choices. The profile is how
it is compiled, `target/<profile>/<name>`, the name from `Cargo.toml`. The role is what it is: bare
`vc-x1` the released version and `vc-x1-dev` the development version, either from any profile.
`build` and `run` take a profile alone, and `install` alone has a role. Historically the install was
`cargo install --path . --locked`, sometimes with `--root` and a copy, before profiles existed.

A proposal, the agent's, wink's to try (2026-10-30):

- `[role.released]`, `default-profile = "release"`, and `[role.development]`, `suffix = "-dev"` and
  `default-profile = "dev"`. `suffix` leaves `[profile.*]`, and `[install] commands` says
  `{role.suffix}`.
- `install --as released|development`, the default the running binary's role by its name, so
  `vc-x1-dev install` stays development, and `--profile` overrides the role's default.
- A released install refuses a dirty build, a commit not on `main`, and a suffixed version unless
  `--force`, where today it only reports them. A development install reports them.
- The copy stays configured: `[install] commands` holds `cp {profile.bin}` and `mv`, or a project may
  list `cargo install --path . --locked --profile {profile.cargo} --root <dir>` and copy from
  `<dir>/bin`, which needs no path rule and, by cargo's help, shares the workspace's target directory.
  `bin` stays either way, since `run` needs it and `[build] commands` is not cargo-specific.
- A config with `suffix` under a profile is refused naming the move, or read as the role's for a
  while. Open.

### desc takes a title, body, and trailers

(wink + agent, 2026-10-30) Overwriting a commit's description takes three commands and leaves gaps:
`squash --title --body` on `@-` alone, needing both and folding `@`, `fix-desc --title` with no body
and only on a commit whose `ochid:` has an issue, and a hand-run `jj describe` for a trailer or a title. Wink's: `vc-x1 desc` gains optional `--title`, `--body`,
`--ochid`, and `--ocid`, in any combination, what is left out kept. With none it reads as it does
today. The agent's, to be agreed:

- A write requires `-r`, one commit in one repo, so a default of `@` or a range writes nothing by
  accident, and `-s both` is refused, each repo's trailers being its own.
- `--ochid` repeats and replaces every `ochid:` line, since a Land's agent commit carries several, and
  `--ocid ""` removes the line.
- Only the description changes, nothing folds, and the tree is checked unchanged.
- A published commit is refused unless `--yes`, and `--dry-run` prints the result.
- `squash --title --body` and `fix-desc --title` then retire, and `commit -r`'s refusal names `desc`.

### abandon and revert set a mistake aside

(wink + agent, 2026-10-29) The dead end of **feat: undo takes back the last vc-x1 run**: what the
agent made, or a trailer names, is never deleted, so a mistake is set aside going forward rather
than taken back.

- Abandon: a line's tail is kept under a permanent `dead-end-<id>` bookmark, pushed so every
  `ochid:` still resolves, the cycle's bookmark moved back to the chosen commit with a leased push,
  and a `commit -s b` on top saying what was dropped and why. The `<id>` sorts by time.
- Revert: a change in the middle is taken back by a new commit at the tip applying its inverse,
  never by removing it and rebasing what followed, which rewrites published commits into trees no
  validation saw.
- Draft lines only: nothing on the trunk's remote is abandoned or reverted by these, the trunk
  fixed forward by a new cycle, and a bad release marked rather than renamed.
- The agent-repo is never rewound while the agent runs. After `/exit` a rewind is possible, and it
  truncates the transcript, so it is a deliberate act, never a side effect.
- Work only a person touched and nothing references is theirs, raw `jj undo` included.
- Open: the name, `dead-end-<id>` beside the dead-end closing's own term, the `<id>`'s form, and
  whether abandon discards when nothing references the tail.
- **squash-push shows what it takes, and push follows jj** leaned on undo, its "local acts are not
  refused, since undo takes them back", and is to be reread against this.

### vc-x1 is an actor

(wink + agent, 2026-10-30) `vc-x1` becomes a service the user installs, and a client sends it
asynchronous messages. From **feat: improve trailers**, where a Land is to run after the agent
goes quiet, so the transcript it commits is whole: first as a detached process, wink's technique
from the olden days, and then as a message to the actor.

- Its lifetime is the user's: the service is installed, started, and restarted by them, systemd or
  the like, and no agent manages it.
- One actor handles one message at a time, so writes through it queue rather than collide. Raw `jj`
  never goes through it, so that stays a rule.
- A reply is the outcome, so "land finished or failed" has a defined form and place. A reply does not
  wake the agent, since waking it writes to the transcript the Land is waiting to go quiet.
- The client:
  - no service running fails at once and says so, rather than queueing a message nothing reads
  - client and service compare versions and report a mismatch, since a Land installs a new binary
    and a running service keeps the old code until restarted
  - the Land stays an ordinary function, so it runs in the foreground with no service.
- Authority: any local process can send a message, so the user's go still comes through the agent and
  the rules.
- What a finished Land can start, by another message:
  - an agent that checks `main` in both repos, the deleted bookmarks, and the installed version,
    read-only and outside the dual-repo protocol
  - a restart of the agent for the next step, automating [Close-out](AGENTS.md#close-out) step 7,
    which begins with an acquaint and inherits no approval, so a restart is no unattended chain of
    pushes.
- Open: the transport, we think a file mailbox in a gitignored directory, which survives a crash and
  works on every platform **vc-x1 runs on Windows and macOS** names.

### squash takes --include

(wink + agent, 2026-10-24, from **squash takes paths**, reshaped 2026-10-28) `squash -s w` folds all
of the work `@` into `@-`, so folding one file's change while `@` holds the next rung's edits means
`jj squash <path>` typed, or the edits parked first. Filed from the live testing of **feat: vc-x1
closing and land**. After **feat: undo takes back the last vc-x1 run**, which its testing uses, and
**squash-push shows what it takes, and push follows jj**, which frees `--yes`, wink's order
(2026-10-28). The rest of the selection is **squash and commit take --exclude**.

- Selection: `--include <path>`, repeatable, a file or everything under a directory, absolute or
  relative to the current directory. What is not included stays in `@`.
- A path's repo is the innermost repo of the pair holding it, so one list may mix work and agent
  files.
  - The repo must agree with `-s`, a mismatch refused naming the scope that takes it.
  - A path in neither repo is refused. Content not yet in the tree comes in first by **import
    brings content into the tree**.
- A path matching nothing in `@` is warned about, by name, which catches a typo.
- Approval by default: squash lists what folds and what stays, grouped by repo, each file with its
  status and `+n -m`, and asks. `--yes` folds without asking.
  - The mechanism is squash-push's: `--ask` and `--yes`, a config default, `squash.yes` false where
    `squash-push.yes` is true, a non-terminal stdin and a declined prompt each an error.
  - With no terminal, nothing changes and the exit names `--yes`, so the agent shows the list and
    reruns on the user's go. A code of its own for "needs approval", apart from a failure, is open.
  - The approval is of paths, not content. The agent `@` grows with the session between the list
    and the rerun, so the folded list is printed again after the fold.
- A squash without `--include` folds all of `@` without asking, as today.
- Open: the folded `@-` is a tree no validation ran on, since validation runs on the working copy.
  Until a revision can be validated, a fold by paths before a push needs `@-` checked.

### sync says one repo when the work @ is dirty

(agent, 2026-10-25) `vc-x1 sync -s b` with uncommitted changes in the work `@` prints the work
repo's lines and then "1 repo is up to date, nothing to sync", the agent repo unmentioned, where
`--dry-run` at the same state reports both. Seen at the Land of **feat: vc-x1 closing and land**
and reproduced at the opening sync of **feat: vc-x1 commit takes a revision**. Whether the agent
repo was checked and only its line dropped, or was skipped, is the first thing to find.

### squash and commit take --exclude

(wink + agent, 2026-10-28) The rest of the selection, after **squash takes --include**: `commit` has
the same gap in `jj commit <paths>`, and a fold of everything but the next rung's files is often the
shorter list.

- Selection: everything in `@`, narrowed by `--include` when given, less `--exclude`, exclude
  winning, with `--include`'s path forms, repo routing, and approval.
- `commit` takes `--include` and `--exclude` too, the flags shared in `options_flags`, so the rung's
  files are committed and the rest left in `@`.
- Globs, opt-in, as jj's `glob:`, so a plain path never surprises.
- Output: text, one file per line, by default, and JSON by a general flag, `--json` or `--format
  json`, with a versioned schema, for every command rather than squash alone.
- Paths select whole files: a file holding both the fix and the next rung's edits cannot be split.

### push --from --to moves a bookmark and publishes it

(wink + agent, 2026-10-28) Publishing a bookmark somewhere other than the line's `@-` is two
commands, `move-bookmark --bookmark NAME --target REV` and then `push -r REV --bookmark NAME`, and
push's `-r` and `--bookmark` read as a revision and a name rather than a move. Filed at the
opening of **feat: undo takes back the last vc-x1 run**, while it was still the push cycle.

- `push --from <BM|REV> --to <BM|REV>`: `--from` names the bookmark to move, by name or by the
  commit it is at, the line's nearest when left out, and `--to` where it goes, a revision or another
  bookmark's commit, `@-` when left out. "Or some such": the names are open.
- Forward unless `--rewrite`, as every push.
- Whether it replaces `-r` and `--bookmark`, and whether `move-bookmark` stays as the local half,
  is open.

### import brings content into the tree

(wink + agent, 2026-10-28) Code from an unrelated source, a path outside the pair or a URL, has no
command: it is copied in by hand, and nothing records where it came from or which version it was.

- `--import <path|URL>` with a destination writes it into `@`, and `--include` then takes it into a
  commit like any file in the tree, so a fold never fetches. Its home, a command of its own or a
  flag on `commit` and `squash`, is open.
- Pinned: a git source records the commit SHA it got, any other source a content hash, never a
  moving branch.
- Provenance: an `imported-from: <url>@<sha>` trailer, so `git log --grep imported-from` finds every
  import, and a later check can re-fetch and verify it.
- Trust: content from a URL is untrusted, so the approval list shows sizes and marks binaries, and
  licensing is a human's question.
- Sources: a plain file over https first, then a git URL with a ref and a subpath, through jj-lib
  with no `git` spawn, then tarballs and crates.
- Re-import after local edits is a three-way merge against the last import, the problem git subtree
  and Copybara solve. A first form refuses to overwrite a locally edited file.
- Precedent: `agent-files copy --from` already imports files from the template repo.

### Parallel cycles

(wink + agent, 2026-10-28) The model runs one cycle at a time, and the work must scale to several
changes at once, as Anthropic's Scion does for its agents. A design entry, its findings for a
`notes/` file.

- Sources: [Redesigning source
  control](https://www.anthropic.com/research/redesigning-source-control), [The Pulse on
  Scion](https://blog.pragmaticengineer.com/the-pulse-anthropic-builds-its-own-source-control-system/),
  and the prototypes [CarterT27/scion](https://github.com/CarterT27/scion) and
  [tinyhumansai/openscion](https://github.com/tinyhumansai/openscion).
- What carries over from Scion:
  - making a change never touches a ref, and landing is a rebase onto the trunk as it is now and a
    compare-and-swap on the ref, retried, with no global lock
  - conflicts are expected and fixed after the merge, and humans review intent rather than every
    line
  - v0.3.1's `commit --closing` already merges onto the trunk as it is.
- What assumes one cycle, each a design point:
  - the working copy, one `@` per repo: a jj workspace per cycle, each on its bookmark
  - the record, one `## In Progress` and one `## Closed` in `TODO.md`: a record file per cycle
  - the version, bumped at each opening, so two cycles claim the same next one: assigned at Land
  - the agent-repo, one session's journal per `@` with trailers pairing commits: a workspace or a
    directory per session
  - the build and install, one `target/` and one `vc-x1-dev`: per workspace, a profile per cycle
  - the messages repo's single-clone mutex, its README's "No second machine": member-scoped ids.
- The human gates come first: per-push approval and the hard stop are what make the protocol
  trusted now, and the decision is which of them move to Land or to a review of a cycle's intent.
  We think the rest is mechanical.

### An interactive app for the todo and the cycle-record

(wink, 2026-11-04) `TODO.md` and `zTOC.md` are read in an editor's markdown preview, and zed's
cannot follow a link within the same file, which is why the ladder moved to `zTOC.md`. An
interactive app over them would show a cycle's ladder beside its rung subsections, and the Todos by
rank, and follow every link, for whoever reads the record, agent or person, wink's hope that it is
easier for everyone.

- It reads what is there: `TODO.md` in [Todo format](agent-data/notes.md#todo-format) and `zTOC.md`
  in [zTOC format](agent-data/notes.md#ztoc-format), so it needs no new store.
- We think it starts as a viewer, and that editing, reprioritizing a Todo or marking a rung, comes
  after, since the agent-files say who writes what and when.
- With it, `zTOC.md` may no longer be needed, its index being the app's view.
- It shows the history too, wink's goal (2026-11-05): a cycle's ladder, its rungs, and each work
  commit beside its agent session through the `ochid:` links, which no jj viewer reads.
- Zed is not where it lives: its extension API, WASM, has languages, themes, slash commands, and
  context servers but no UI panels, wink's reading (2026-11-05). We think the routes are a TUI,
  ratatui in zed's terminal panel or any terminal, and a language server for `TODO.md` and `zTOC.md`
  giving go-to-definition and hover on anchors, which follows the same-file links the preview
  cannot.
- Try Zed's Delta before building, wink's find (2026-11-05): https://zed.dev/blog/introducing-delta,
  private beta 2026-08-12 and public beta 2026-09-16. Its goal is vc-x1's, code kept with the
  conversations that made it, and its means the opposite: DeltaDB, a database replicated in real
  time, capturing every edit between commits, where vc-x1 links each commit to an agent-repo commit
  by `ochid:`. The git repo stays plain for those who never open it, transcripts stay whole, and it
  syncs Claude Code sessions. What it has and vc-x1 has not: the history view, multiplayer, and
  comments anchored to lines, diffs, plan steps, and thinking blocks that follow the code as it
  changes. What vc-x1 has: history that is plain git, on any host and offline, and the protocol,
  cycles, approvals, and agent-files. Whether DeltaDB can be self-hosted is unchecked. We think
  vc-x1 keeps the record and the protocol, and Delta or our own viewer is a window onto it, which a
  trial on a test repo like `t1` decides. We think an anchor of a change id and a line, which jj
  keeps through a rewrite, gets part of the way to anchored comments.
- Anthropic's Scion, the inspiration of [Parallel cycles](#parallel-cycles), whose sources it
  shares: changesets in a write-ahead log with content-addressed blobs, refs moved by a
  compare-and-swap on a Spanner row, and reviewers examining a change's intent rather than every
  line. Wink suspects its database couples the conversation and the work more tightly, anchored
  comments one example, and `Redesigning source control` names no stored conversation and no
  anchored comment (read 2026-11-05).

### Error messages fit the terminal

(wink, 2026-10-22) An error is one line however long it is, so a terminal wraps it wherever it
runs out, mid-word and mid-path. Found by `vc-x1 build` in iiac-perf, which has no `[build]`
table, at 0.85.7-6:

```text
error: build: /home/wink/data/prgs/rust/iiac-perf/.vc-config.md: no `build.release` table. Add one, a TOML array with one command per element (see `vc-x1 config work`)
```

That line is 167 characters. It is a general problem: errors across the code are built by
`format!` as one sentence, the file, the fault, and the remedy together.

- A shape: the fault on the first line, and the file, the remedy, and the reference each on an
  indented line below it, so the first line says what went wrong and fits.
- Or the logger wraps an error at the terminal's width, indenting the continuation, which fixes
  every message at once and changes none. The two compose.
- The tests that match an error's text, `contains` on a phrase, keep passing under either, since
  neither changes the words.
- The logger's wrap is done, in **feat: errors and warnings wrap to the terminal** of **feat:
  improve vc-x1 cycle flow** (2026-11-13). The shape is what is left.

### Any config string references any key

(wink + agent, 2026-10-22) The install lists take `{build.release-bin}` and
`{install.release-dir}`, or the `dev` pair, filled with the values resolved for the run, and no
other string in the config takes a placeholder. Raised at the review of the rung **feat: vc-x1
install-dev puts the dev build on the PATH**, in the cycle **feat: vc-x1 install stages, deploys,
and runs builds**: if some strings may reference keys, any string should, and any key should be
referable, so `[repos]`, `[remote]`, and `[family]` are not left out. The install lists are a
subset of the rule, so nothing written for them changes.

- One meaning everywhere: a `{key}` is the key's resolved value, a path absolute and `~` expanded,
  any other value its own text. A resolved path is a valid value for a path key, so
  `dev-dir = "{install.release-dir}"` works, and resolving it again changes nothing.
- A flag is an override of its key: `install --dir tmp/bin` sets `install.release-dir` for the run
  before references are filled, so a list and a plain value naming the key see the same value.
- Which keys are paths: a `path` kind in the schema, so the loader knows what to resolve. Each
  reader resolves its own today.
- One pass in the loader: references are filled once at load, so every command reads finished
  values. A cycle (`a = "{b}"`, `b = "{a}"`) and an unknown name are errors naming the keys, and a
  brace that is not a placeholder, `{}` or `{a b}`, stays literal, as in the install lists.
- Scope: a reference stays inside its own file, the workspace config or the user config, which
  keep separate homes for their keys.
- Every reader sees filled values at once, `repos`, `family`, and `agent-session` among them, so
  it is a change to config loading and wants its own cycle.
- With it, the schema could mark the command lists `kind = "command-list"` beside `path`, so
  `config --validate` checks a list's placeholders without running it.

### Improve init and add rename and delete subcommands

(wink + agent, 2026-10-11) A workspace's name is written into six places, and nothing renames or
removes them together: the work-repo's directory, the agent-repo's directory when it is not
nested, the two repos on the remote, each repo's `origin` URL, the `.vc-config.{toml|md}` of both
sides, and the Claude Code symlink. And `init` makes a workspace it cannot always finish, or that
Claude Code does not find.

- The order is wink's: `init` is fixed first, then `vc-x1 delete`, then `vc-x1 rename`. Each is a
  cycle of its own.
- The `init` work is more than one cycle, wink's order: the path over 200 characters, then the
  name GitHub would change, the order the two parts below are in. The first part, the agent
  template `--use-template` looked for, retired with the flag (2026-11-03).
- Delete is ahead of rename: its "find every part of a workspace from its config" is what rename
  reuses, and it gives `init` the cleanup it lacks.
- The parts are `####` headings, where [Todo format](agent-data/notes.md#todo-format) asks for
  bullets with a bold title, since a heading is an anchor a link can name.
- Delete leans on two entries far down this list: the clean verdict of [status prints a verdict
  per repo and exits with a bit per
  side](#status-prints-a-verdict-per-repo-and-exits-with-a-bit-per-side), and [status reports the
  commits no bookmark reaches](#status-reports-the-commits-no-bookmark-reaches). Whether they move
  up ahead of it, or delete's cycle builds the verdict as its first rung, is open.
- One experiment wants wink starting a fresh Claude Code session, the symlink's below.

#### symlink names a path over 200 characters as Claude Code does

(2026-10-09) Claude Code cuts a project name longer than 200 characters to 200 and appends `-` and
a base-36 hash of the path, and `encode_path` returns the uncut name, so `vc-x1 symlink` makes a
link Claude Code never reads for such a path. Found in the installed Claude Code (2.1.295) during
the cycle "fix: symlink names a project as Claude Code does", which left it out: the hash function
has to be copied exactly, and no path met so far is near 200.

Whether the hash has to match bit for bit is not known, and the opening tests it before any code is
written. On a scratch project whose full path is over 200 characters, wink starting a fresh Claude
Code session there for each pass:

- No link: the name Claude Code creates under `~/.claude/projects` is the ground truth, and a test
  vector for the hash if one is needed.
- The link as `vc-x1 symlink` makes it today, the uncut name: expected to be ignored, Claude Code
  creating its own directory beside it as it did for the `io_uring` project, whose link was wrong
  within the first 200 characters.
- A link made by hand, the first 200 characters and a made-up suffix: used or ignored, and this
  pass decides the design.
  - Used: the fix is the cut and a fixed suffix, with no hash to copy.
  - Ignored: the hash is reproduced exactly, and the first pass's name is its test.

We think the third pass may be used: Claude Code's hash is recalled, not read this session, as
differing between its native and Node installs, with a match on the first 200 characters as the
fallback.

#### init refuses a name GitHub would change

(wink + agent, 2026-10-09) GitHub allows letters, digits, `.`, `-`, and `_` in a repo name and
turns any other character into `-` without saying so. `init` asks for the repo under the name as
typed and pushes to the URL built from that name, which does not exist when GitHub changed it:

```
$ vc-x1 init test_underscore=equal+plus-dash__two-unscores
vc-x1 0.84.18
...
Step 8: Set main on the agent repo's initial commit, create GitHub repo winksaville/test_underscore=equal+plus-dash__two-unscores.agent-session --public, and push to https://github.com/winksaville/test_underscore=equal+plus-dash__two-unscores.agent-session.git
error: failed after 5 attempts: Git process failed: External git program failed:
fatal: repository 'https://github.com/winksaville/test_underscore=equal+plus-dash__two-unscores.agent-session.git/' not found
```

GitHub had created `test_underscore-equal-plus-dash__two-unscores.agent-session`, so the run left
an empty public repo there and a local workspace with no remote.

- Preflight refuses such a name when the target provisions a GitHub repo, and says what GitHub
  would make of it. `github_slug` already refuses a name ending in `.git`, and this check sits
  beside it.
- No silent rename: taking GitHub's version of the name would work, and the directory and the
  remote would then carry different names nobody chose.
- A local-only name is left alone, since the name is a fine directory.
- The check is written: `repo::rename::github_name_problem`, made by **feat: repo rename renames a
  workspace**, which says what GitHub would make of a name, and init's preflight calls it.
- A push that fails with "not found" is not retried, as the five attempts here were.
- `init` has no undo, so a late failure leaves the earlier steps' work behind. The preflight check
  avoids this case and not the general one, which is its own entry if it is wanted.

#### delete removes a workspace from this machine

- It removes the directories and the symlink, and leaves the remote alone. A repo on the remote
  is deleted by hand, but for a local bare repo, a test repo, removed when asked (wink,
  2026-11-21), moved ahead as **feat: vc-x1 delete removes a workspace**.
- Its prompt lists what goes and the commits that are nowhere else.
- What stops it is below.

#### rename renames a workspace, its remote included

- Done by **feat: repo rename renames a workspace** (2026-11-28), `repo rename` and `repo move`
  beside `repo delete`, found by `git log --grep` on its title.

#### What stops delete and rename

- An agent running in the workspace is not looked for. No lock is asked for, the session's being
  off and the one `vc-x1` was to take for a run not added ([vc-x1 takes a lock of its own for a
  run that writes](notes/todo-backlog.md#vc-x1-takes-a-lock-of-its-own-for-a-run-that-writes)).
- Uncommitted work, or unpushed work on a bookmark, refuses. This is the status verdict, called
  and not written again. The agent-repo's `@` is clean only after the session exits and a
  `squash-push`.
- Two findings warn and need a yes, `--yes` on the command line or `Y` at the prompt, an agent
  with no terminal using the flag as it does for push:
  - Commits no bookmark reaches.
  - A half-made workspace, a repo with no remote at all, as an `init` that failed before
    publishing leaves. Everything in it is unpushed, and it is the cleanup delete is wanted for.
- We think the two warnings are delete's alone: such commits move with the directory in a rename.

### Every repo's .gitignore ignores .claude, and settings stay out of agent-repos

(wink + agent, 2026-10-21) The sandbox Claude Code runs commands in blocks writes to the project's
`.claude/settings.json`, `skills`, `hooks`, and more by mounting `/dev/null` over each, and for a
name that does not exist it first creates an empty read-only file on the host to mount over, seen
from outside as files that come and go during a sandboxed command. jj inside the sandbox skips
them as devices, but a `jj` run outside meanwhile, or after a sandboxed command died, would
snapshot them as new files. vc-x1 shows them since its work repo ignores only
`/.claude/settings.local.json`, narrowed when the agent-repo moved to `.agent-session`, where
`/.claude` had been ignored whole. `.agent-session/.claude` exists too, made by a session run from
inside the agent-repo, with `.cc-writes`.

The rule, wink's calls (2026-10-21):

- Every repo has a `.gitignore` with `/.claude`, the work repo, the agent-repo, a single repo.
  Nothing under vc-x1's `.claude/` is tracked, so nothing is lost, and `!/.claude/settings.json`
  restores one shared file if ever wanted. It reverses init's narrow ignore, whose comment kept
  the rest of `.claude/` visible to `jj st`, since the placeholders make that a hazard.
- An agent-repo also ignores the four names whose meaning is stable, `/settings.json`,
  `/settings.local.json`, `/.cc-writes`, and `/.claude`, which matter when the agent-repo is itself
  named `.claude` and Claude Code's settings sit at its root, and match nothing otherwise.
  - Not the sandbox's other protected names, `agents`, `hooks`, `skills`, and the rest: they are
    not ours to list and changed on 2026-10-21, so their placeholders may still show briefly.
  - Not an allowlist of session data: Anthropic can rename a session directory at any time, and
    an allowlist would then drop the session data silently, where an ignore list fails toward a
    visible extra file.
- `.git` and `.jj` leave every template: tested 2026-10-21 with a scratch jj repo and no ignore
  file, jj skips `.git` and `.jj` at any depth and a nested jj repo, and git never tracks its own
  `.git` while a colocated `.jj/` carries its own `.gitignore`. The agent-repo's directory stays in
  the work repo's, `/.agent-session`, since git lists a nested repo and `git add -A` would add it
  as an embedded repo.
- A project `settings.json` is not kept: wink's user settings, `~/.claude/settings.json`, carry the
  common grants, and the sandbox's auto-allow and auto mode cover the rest, so a project-specific
  grant goes in that project's `settings.local.json`.
- The agent-repo's name stays free, `.claude` included: iiac-perf and zc-ring-x1 keep theirs as the
  live test of that layout, no rename.

The work:

- In vc-x1: `/.claude` in the work repo's `.gitignore` replacing `/.claude/settings.local.json`,
  the four names in `.agent-session/.gitignore`, and `.git` and `.jj` dropped from both.
- In `vc-x1 init`: the work-repo, agent-repo, and single-repo templates the same, with tests,
  one of them an agent-repo named `.claude`.
- A message to iiac-perf and zc-ring-x1 once vc-x1 lands it: add `/.claude` and the four names to
  their agent-repo's `.gitignore`, iiac-perf's being new, delete the tracked `settings.json`, and
  untrack `settings.local.json`, both pushed with the session history today. Their own agents do
  it, a repo with a live agent not being this session's to write.
- Place: a cycle of its own, and the message after it lands. It was planned as a rung of **feat:
  vc-x1 install stages, deploys, and runs builds** and left that ladder at the review of its
  `install-dev` rung, wink's call (2026-10-22).

### Shell completion installs itself and asks the binary typed

(wink + agent, 2026-10-21) Completion takes a line in the shell's startup file today,
`source <(COMPLETE=bash vc-x1)`, which the README asks for, and the script that line sources
asks one fixed binary, the one named when it was generated. So a second copy cannot answer for
itself: wink's `~/.bashrc` sourced the script for `vc-x1`, `tmp/dev/bin/vc-x1`, and
`tmp/rel/bin/vc-x1`, each binding the same function to the same name, the last winning, so
`./tmp/dev/bin/vc-x1 commit -s <tab>` was answered by the staged release, built before the
command's parser, and completed nothing. Found at the status rung of **feat: vc-x1 install
stages, deploys, and runs builds**. The relative paths also worked only in a shell started in the
workspace. Needing to edit a startup file at all is the larger fault, in wink's words a terrible
story.

- The script asks the binary typed: where it runs `"vc-x1" -- "${words[@]}"`, it runs
  `"${words[0]}"`, the command word as typed, so `./tmp/dev/bin/vc-x1` asks the dev build,
  `tmp/rel/bin/vc-x1` the staged release, and `vc-x1` the one on the PATH. Bash already finds the
  binding for any path ending in `vc-x1`, so one binding covers every copy. The workaround in use
  meanwhile is that edit made by `sed` on the sourced script, tested by a simulated completion.
- No startup-file edit: bash-completion loads a command's completion on first use from
  `~/.local/share/bash-completion/completions/<name>`, where this machine already keeps `rustup`'s
  and `copilot`'s, so vc-x1 writes its script there. zsh has its `fpath` directories and fish
  `~/.config/fish/completions/vc-x1.fish`, the same idea per shell.
  - Written by `vc-x1 install`, the deploy at Land, beside the binary it puts on the PATH, and by
    a command of its own for a hand install, a name to choose then, `vc-x1 completions` or a flag
    on `install`.
  - Since the script asks the binary typed and generates nothing itself, it never goes stale, and
    rewriting it at each install is only for a script whose form changes.
- The README's Shell completion section follows: the startup-file line becomes the fallback for a
  shell without bash-completion.
- vc-x1 prints its own script: clap_complete 4.6.9's `CompleteEnv::completer` overrides the
  binary the script calls but shell-quotes the value, so `${words[0]}` would be written literal
  and never expand, and its default is `args_os()[0]` when the script was generated, the baked-in
  binary. Cobra's scripts, `kubectl` and `gh` among them, call the command word typed, so the
  design is common and only clap's default differs. The binary still answers every completion,
  the script being only the shell's call into it, which is what makes per-copy answers right.
- No mainstream shell asks the binary typed without a per-command registration: bash, zsh, fish,
  and elvish bind completion by command name, and nushell's one global external completer could
  call the typed binary for any command speaking a protocol, at the price of a shell change.

### A config file says what and its constraints, and the why is in the cycle record

(wink + agent, 2026-10-21) `.vc-config.md`'s prose around each table carries history: who decided
and when, measurements, and earlier trials, as `[validate] fast`'s "wink's call 2026-10-20" with
its 8 s timings and the 2026-09-21 trial, `[validate] full`'s "wink's call 2026-10-21", and
`[build] dev`'s timings and the case for a debug build. Each cycle adds its own, so the file grows
without end and the facts a reader comes for get harder to find. Found at the install rung of
**feat: vc-x1 install stages, deploys, and runs builds**.

The rule, wink's call (2026-10-21):

- A config file states what each key does and its constraints. A constraint stated with its
  reason stays, such as "owned by the work side because it builds the artifact", since the reason
  is what tells a reader the limit is real.
- The constraints that make things fail when broken matter most, and belong beside the key:
  `[build] release-bin` and `dev-bin` must name where the build's commands leave the binary,
  since vc-x1 never works it out. A wrong `release-bin` fails `build` when nothing is there, and
  when a stale binary is there `install` copies it. A wrong `dev-bin` has
  `run-dev` run a stale binary or none.
- The why, who decided, when, the measurements and the trials, is in the cycle record,
  `TODO.md > ## In Progress` while the cycle runs and its `## Closed` in the landmark's tree after.

The work:

- `.vc-config.md`: drop the history from the three places above, keeping what and the
  constraints, and add the `release-bin` and `dev-bin` constraint. Each dropped fact is first
  checked to be in its cycle's record, cited there by the landmark, and one that is not is
  written into a `notes/` file rather than lost.
- `vc-config.md`, the key reference, and the `.vc-config.md` that `vc-x1 init` writes, read the
  same way.
- A sentence in the agent-files saying a config file carries what and constraints and the why
  lives in the cycle record, tried in the local copy and proposed. It may fold into
  **agent-files(proposal): v0.3.1**.

### dr-1 is built in Rust

(wink + agent, 2026-10-20) A fresh clone's full test run fails all fourteen `dr1_*` tests, each
with the same panic, because the `dr-1` fixture ([fixture-dr-1.md](notes/fixture-dr-1.md)) is
built only by `support/fixtures/build-dr-1.py`. That needs `python3`, a dependency the project does
not otherwise have, and drives the installed `vc-x1` rather than the code under test. The fix:
the tests build the fixture in Rust, and the Python builder goes.

- Useful history: **test: the tests build the dr-1 fixture** tried this as one cycle and closed as
  a dead end. Its dead-end closing commit, the landmark on `main`, holds the record in
  [`zCLOSED.md`](notes/README.md#zclosedmd): the problem, the plan as filed, and the deliberation behind it, among them the jj
  CLI kept for the record, a test-only jj settings override per thread, an unseeded build, and a
  failed build stopping the run with one banner. The agent-repo's transcript of that cycle holds
  its unpushed plan rung, the port mapped against the Python builder.
- Suggested plan, bottom-up, each layer tested before the next starts, as rungs of one cycle or as
  cycles of their own, decided when this opens:
  - The transcript writer: the fixture's clock and session-file writer, the user, assistant,
    tool-call, and tool-result lines in the transcripts' shape, as test-only code under
    `#[cfg(test)]`. Checked by a test that writes one line of each kind, and by a throwaway
    comparison with a session file from the Python builder.
  - jj settings pinned per thread in tests: a test-only override of one thread's jj settings, and
    a `jj_ok` that sets a spawned jj's environment, so a commit made in-process or by the CLI
    takes a chosen time and committer and is not signed. A test may not write the process's
    environment, and in-process jj-lib otherwise reads the developer's jj config, signing key
    included. Checked by a test of each that reads the commit back.
  - The agent runs its first cycle: the scripted agent, its writes, edits, Bash lines, and pushes
    with their windows, and the fast-forward land, run through the fixture's first cycle alone,
    calling the crate's own init and push in-process. Checked against the same cycle from the
    Python builder.
  - The whole fixture: the other cycles and the record. A test checks it is whole: both repos
    load, the nine pushes are in `relationships.json`, and each push's two change ids resolve.
  - The tests build their fixture: the fixture helper builds it once per test process and stops
    the run with one banner when the build fails, the fourteen `dr1_*` tests lose their
    `#[ignore]`, and the Python builder goes, with the `[test] fixtures` key, `.fixtures/`, the
    README's stale fixture section, and `tests/cli_fixture_builder.rs`, which guards the Python
    builder only until then (**fix: the fixture builder drives commit**).
- Acceptance: in a fresh `vc-x1 clone` with `python3` off the PATH, `cargo test` runs the
  fourteen `dr1_*` tests, none ignored, and they pass, and a forced build failure prints the
  banner once and stops.

### lookup is tested on a reordered ladder

(wink + agent, 2026-10-18) The cycle **fix: a missing fixture fails instead of passing** inserted
a rung between its plan rung and its pushed fix and tests rungs by moving the bookmark back and
rebasing the two onto the new rung, then amended their `Cargo.toml` versions. The agent-repo's
history stays linear in time while the work-repo's ladder is out of time order, so three
hypotheses to test soon, on this ladder, before it lands and the specimen is gone:

- The `ochid:` pairing holds, since the trailers are change ids and a rebase keeps them, so
  `lookup` pairs each rung with its agent-repo commit as it did before. A rebased rung is a
  rewritten partner with a predecessor, the shape dr-1's amend case covers, and the two amended
  rungs have two predecessors each, which it does not.
- Timestamps split: jj keeps the author time across a rebase and resets the committer time, so
  the new rung, a parent, is authored after its children. Author time still matches the agent-repo
  and the transcript writes. Whichever of author time, committer time, and topological order
  `lookup` leans on when it builds windows and candidates is what the dr-1 window tests, run
  against this workspace, will show. We think author time holds and a parent-before-child
  assumption breaks.
- A line changed by the version amendments has no transcript write, since the rewrite happened
  outside a push, so `lookup` should report it as such and not attribute it to a neighbor.

Before the reorder, in UTC, each work-repo rung then its agent-repo pair, as
`change commit author/committer`:

- opening: `lzvovkulykur ebefe3b22dd4 04:29:53/04:31:17`, pair `nlkoltkttsqo 1fbb8b1e2d1d 04:28:39`
- plan: `stqtnqmlpnws 422abade5eed 04:33:27/04:33:28`, pair `qltllyttorvo d89842b60354 04:33:28`
- fix: `oskrwppmyouv 46e59c49aebb 04:35:44/04:35:44`, pair `nwyysysuknzr 7bf5994495a0 04:35:44`
- tests: `tqspunzumpru 58f3bbe9ebd4 04:38:16/04:38:16`, pair `qqoupsuztovt 88b87b336121 04:38:16`
- all on 2026-10-19 UTC, the evening of 2026-10-18 local.

After the reorder, the same form, `author/committer` both 2026-10-19 UTC:

- opening: `lzvovkulykur ebefe3b22dd4 04:29:53/04:31:17`, unchanged
- plan: `stqtnqmlpnws 422abade5eed 04:33:27/04:33:28`, unchanged
- fixture workspace, the inserted `-2`: `sznlvtzvxsvt 86a51e4eeb4e 05:49:42/05:57:28`, pair
  `umkkskkrtstp 056959ed929a 05:44:33`, the pair authored before the work commit, since the
  session's writes began before the rung's push
- fix, now `-3`: `oskrwppmyouv d9e0159de298 04:35:44/05:58:33`, same change id, the pair unchanged
- tests, now `-4`: `tqspunzumpru e80abb4352c0 04:38:16/05:58:53`, same change id, the pair unchanged
- So the inserted parent is authored after both children, the rebased two keep their author times
  and carry committer times from the rebase, and each was rewritten twice, the rebase and the
  version amendment, so each has two predecessors.
- Acceptance: the `dr1_*` tests, pointed at this workspace and its `.claude` as the fixture, with
  a relationships file written from the pairs above, pass or fail per hypothesis, and each result
  is recorded.

### The family leaves the committed config

(wink + agent, 2026-10-17) `.vc-config.md`'s `[family]` table names this repo's member name and two
sibling paths, `template` and `messages`, which hold only where the repos sit on this machine, and
`agent-files diff` and `copy` fall back to `family.template`. With the family local, its shared
`custom.md` layer tells the agent where the template and the messages repo are, and the tool needs
no family at all.

- `[family]` leaves `.vc-config.md`, `vc-config.md`, and the schema, and the code reading it goes,
  `agent-files diff` and `copy` taking their directory from the argument or `[agent-files.*] dir`.
- `vc-x1 agent-files` stops treating `custom.md` as part of the set, as v0.3.0's text does: `size`
  counts it when present, a local file in the set's total, and `diff` and `copy` compare and copy
  it under `-c` and `agent-files.diff.custom`.
- The entries that find the messages repo through `[family] messages`, [sync fetches the messages
  repo too](#sync-fetches-the-messages-repo-too) and [feat: vc-x1 msg, the messages protocol as
  code](#feat-vc-x1-msg-the-messages-protocol-as-code), are revisited, since that key goes.
- The family itself moves to `../vc-x1-family`, its own repo beside the members, outside this one.
- The cycle **feat: the family directory** (2026-10-16) moved the family into vc-x1 as `family/`,
  the opposite direction, and its bookmark was abandoned unlanded (2026-10-17). Its two unrelated
  changes, the touched files' prose losing its semicolons and `[validate] fast` becoming
  `cargo test --bins`, are redone when wanted.

### init and clone take --custom

(wink + agent, 2026-10-17) With `custom.md` uncommitted, a fresh `init` or `clone` has none, and its
first session starts without the family's layer.

- `--custom <path>` copies the file at `<path>` into the new workspace as `custom.md`.
- We think a member's `custom.md` is mostly a pointer into the family's shared layer, so a copy
  rarely drifts, and an `update` subcommand that copies it again waits for a case that needs it.
- Follows the cycle **agent-files(proposal): v0.3.0**, which made `custom.md` optional.

### The CLI smoke tests need no jj repo

(wink + agent, 2026-10-18) Three tests in `tests/cli_smoke.rs`,
`cli_version_gate_stops_every_subcommand`, `cli_vv_reports_then_runs_the_subcommand`, and
`cli_ambient_banner_is_stderr_only`, run `vc-x1` in the source tree, so they need it to be a jj
repo. A plain `git clone` and `cargo test` fails them with `There is no Jujutsu repo in .`, found
by the cycle **chore: custom.md is untracked and gitignored** in a copy of the tree.

- The tests run `vc-x1` in a jj repo of their own, a temporary one, never the source tree.
- Beside the cycle **fix: a missing fixture fails instead of passing**, both making a stranger's
  `cargo test` true.

### vc-x1 clone of a local jj workspace tracks no main

(wink + agent, 2026-10-18) `vc-x1 clone /path/to/vc-x1 <name>` fails with `bookmark 'main' has
non-tracking remote 'main@origin'`, found by the cycle **chore: custom.md is untracked and
gitignored**. The source is a colocated jj workspace, whose git `HEAD` is detached, so the clone
has no default branch and jj tracks none of the remote bookmarks. `clone_one` in `src/clone.rs`
then fails `verify_tracking(target_dir, "main")`. The help lists local paths as sources.

- A clone tracks `main@origin` when the source has a `main`, whatever its `HEAD`.
- The half-made clone is left behind, `.git` and `.jj` alone, and a rerun refuses since the
  directory exists. The fix decides whether a failed clone removes it.

### init, clone, and the others take --bookmark

(wink + agent, 2026-10-18) `vc-x1 clone` always lands on `main`, so checking a cycle's bookmark
from a fresh clone takes a `jj new <bookmark>@origin` after it, and `init` has the same `main`
built in.

- `clone --bookmark <name>` tracks `<name>@origin` and puts the working copy on it.
- `init --bookmark <name>` names the bookmark the new workspace starts on.
- The other subcommands that assume `main` are surveyed, and those that would take a bookmark
  name it the same way, `--bookmark`, as `sync` already does.
- We think the agent-repo stays on its `main`, having no cycle bookmark.

### Fixtures are named by their source

(wink + agent, 2026-10-17) `[test] fixtures` names a directory on this machine,
`../vc-x1-fixtures`, in a committed file. The `dr-1` fixture is built reproducibly by
`support/fixtures/build-dr-1.py` and published as `vc-x1-fixtures-dr-1-work` and `-agent` on
GitHub, so where it comes from is the portable fact, and where it sits is not.

- The committed config names each fixture by its source, a name and a clone URL, pinned to a
  commit.
- A fixture is fetched into a fixed, gitignored directory in the workspace, `.fixtures/<name>` say,
  set by convention, never by config. The cycle **fix: a missing fixture fails instead of passing**
  made `.fixtures/` that directory, still named by `[test] fixtures` until the source-named config
  replaces the key.
- A `vc-x1 fixtures` subcommand clones the listed fixtures there, as `vc-x1 clone` lays a dual
  workspace out, so any repo can declare fixtures and vc-x1 fetches them.
- Built for vc-x1's need first, the config's shape general enough for another repo to use
  unchanged.

### Tests leave a per-repo config entry under the user's config dir

(wink + agent, 2026-10-15) jj keeps a repo's config under the user's config dir,
`~/.config/jj/repos/<config-id>/`, and creates the entry the first time a command touches the
repo, so every test fixture repo a `jj` child or `vc-x1 init` touches leaves one behind, never
removed. A full `vc-x1 validate` adds 19, and 16,965 had built up by 2026-10-15, removed then at
wink's go. Found in the cycle `fix: a snapshot failing is reported to the user and in Result`.

- The fix: tests give jj a config dir under the test's temporary root, on the spawned child's
  environment and in the in-process sessions alike, never the test process's own environment,
  per `fix: no test sets HOME`.
- The measure: the entry count under `~/.config/jj/repos` is unchanged by a full validation.
- Until it lands, `jj config gc` removes the entries for repos that are gone, asking first
  ([Garbage collection](https://docs.jj-vcs.dev/latest/design/secure-config/#garbage-collection)).

### The set's session-lock file says a killed holder leaves files behind

(wink + agent, 2026-10-14) [agent-data/session-lock.md](agent-data/session-lock.md#what-is-known)
says the session's background commands end when the session does, and so the lock is never
stale. What it does not say: a holder ended that way skips the sandbox's cleanup, and leaves an
empty read-only file on disk for every path the sandbox protects, `.git/config.lock` among them
([session-lock.md](notes/session-lock.md#the-sandboxs-placeholder-files)). An adopter turning the
lock on should know. An `agent-files` proposal cycle, being a change to the set.

- The same cycle fixes [The instruction](agent-data/session-lock.md#the-instruction)'s on and off
  steps (wink + agent, 2026-10-15). Turning on replaces "the entry that says the lock is off",
  and turning off puts that entry back, but an adopter need not carry the entry, and vc-x1 has not
  since the cycle `docs: the session lock moves to the README`. Turning on is adding the entry,
  and off is taking it out.

### push --amend folds a stage into the pushed work commit

(wink + agent, 2026-10-11) A later stage of a cycle, its closing most often, adds to the work
commit already pushed, and `vc-x1 push` can only make a new commit on each side. So the one
work-repo commit needs to reference several agent-repo commits. Today that is done by hand:
a `jj squash`, a `jj describe` with a trailer written by hand, and then the push.

- The work-repo side: `push --amend` squashes the working copy into the target commit, the top
  commit of the bookmark, where a plain push would make a new commit of it.
  - The target keeps its change id and gets a new commit id, so the bookmark is rewritten and
    pushed.
  - The title and body are optional. Given, they replace the target's, if left out the target
    keeps its own.
  - The target's current `ochid:` trailers are kept as is and the new one is added at the bottom
    of the list, so the list is oldest first.
- The agent-repo side: a new commit with the same title and body as the work-repo commit. Its
  `ochid:` trailer names the work-repo commit, and its own change id is the last `ochid:` on
  that commit.
- Approval: it rewrites a published commit, so it takes the approval any push takes and is
  refused on a bookmark that has landed.

### validate-desc and fix-desc read every ochid trailer

(wink + agent, 2026-10-11) A work commit that names two agent-repo commits carries two `ochid:`
trailers, and the two checkers read the last one alone, read from the code on that date.

- `vc-x1 validate-desc` checks the last trailer, so a first trailer that resolves to nothing
  passes.
- `vc-x1 fix-desc` reads the last trailer, and when it repairs with a resolved id it rewrites
  every `ochid:` line to that one id, which would make two trailers one.
- The `list` and `show` columns print the last trailer alone.
- Reading all of them already: the partner search of `lookup`, and the guard `squash-push` has
  against dropping a trailer.
- Each trailer is checked and repaired as its own, and a commit is reported once with every
  finding.
- It follows the entry above, as a cycle of its own.
- It overlaps [vc-x1 push: record uncovered work commits (N:1
  work<->agent)](#vc-x1-push-record-uncovered-work-commits-n1-work-agent).

### validate-anchors has four known issues

(wink + agent, 2026-10-13) `vc-x1 validate-anchors` over the whole work-repo exits 1 on three
problems, two of them false, and it skips every cross-file link, so it is not in
`.vc-config.md`'s `[validate]` table and a rung's broken link fails nothing. The issues are one
entry, each a bullet, and we think each a rung of one cycle that ends with the command in the
table.

- The whole-repo run at 0.84.26, 47 files, 260 links checked, 275 cross-file skipped, 3 failed:
  - `notes/design-cli/por-dual-parity-audit.md:489`, a duplicate `#summary` that no link names,
    the third issue below
  - `notes/design-cli/por-dual-parity-audit.md:1194`, `[1]` defined but never cited, the second
    issue below
  - `vc-config-model.md:121`, `[17]` defined but never cited, the second issue below.
- **validate-anchors keeps a heading's code-span text when it slugs.** (wink + agent, 2026-10-11)
  A heading holding a code span is slugged as though the span's text were absent, so a correct
  link to it is reported as broken and the "did you mean" line offers the slug that breaks it. It
  is bugs 15 and 19 in [bugs.md](notes/bugs.md).
  - The case: ``### Support POR workspaces in `push` `` is `#support-por-workspaces-in-push` on
    GitHub, and the command computes `#support-por-workspaces-in`.
    - It was live in this file until 2026-10-13, when the heading lost its backticks, wink's
      edit, and the link was changed to match. That stepped around the fault and fixed nothing.
    - A scratch file with that heading and its link still fails at 0.84.26, as does ``## A in
      `mid` word`` with `#a-in-mid-word`.
  - The fix is bug 19's: strip the backticks and keep the span's text.
  - Bugs 15 and 19 are one fault found twice, and one retires into the other.
  - `vc-x1 validate-anchors TODO.md` runs to zero today because no link here names a heading
    holding a code span, eleven headings having one.
- **validate-anchors finds a citation that follows a wrapped code span.** (wink + agent,
  2026-10-13) A code span that wraps onto a second line hides a `[[N]]` citation after it on that
  line, so the definition is reported as defined but never cited.
  - The live cases are the two in the run above: `vc-config-model.md:97` cites `[[17]]` after
    the tail of a span opened on line 96, and `por-dual-parity-audit.md:9` cites `[[1]]` the
    same way.
  - A scratch file fails at 0.84.26 with the span wrapped and passes with it on one line.
  - The cause, we think, not read from the code: backticks are paired one line at a time, so the
    wrapped span's closing backtick reads as an opening one and the rest of the line is taken
    for code.
  - `vc-config-model.md` is generated, so until the fix its wrap is the generator's to avoid.
- **validate-anchors warns on a duplicate anchor only when a link names it.** (wink + agent,
  2026-10-11) Two headings that slug alike are reported as a duplicate anchor whether or not
  anything links to either, and a duplicate is a fault only for a link, which reaches the first
  heading alone.
  - A duplicated anchor is reported when a link in the checked files names it, and the report
    says which heading the link reaches.
  - An unlinked duplicate is counted in the summary and not reported as a problem.
  - The live case is the `#summary` in the run above. An earlier one, four duplicates in
    `zDOING.md` with two cycle blocks in one file, went when that layout was left for a file per
    block on 2026-10-11.
  - Weighed and left: making a block's item headings bold labels, which have no anchor, and
    which an editor's outline then no longer shows.
- **validate-anchors resolves a cross-file link.** (iiac-perf, 2026-09-02, widened wink + agent,
  2026-09-22) A cross-file markdown link is never checked. The command recognizes a
  `](other.md#slug)` target and a `[N]: path#slug` definition, counts them, and skips them, so a
  link to a file that is not there, or to a heading that file does not have, passes.
  - `validate-config` resolves one target, a `vc-config.md#<anchor>` fragment, against the
    schema, and nothing else does more.
  - The concrete case: zc-ring-x1's `.vc-config.md` links `vc-config.md` and
    `vc-config-test.md`, neither in that repo, and `validate-config` (0.82.0) on a copy reports
    six problems with neither missing file among them.
  - A fresh adopter sees the gap as the report's tally: uis-x1, 86 links checked and 132
    cross-file skipped, so most of what its records link is unverified.
  - The fix resolves the target instead of skipping it. The file half is a path relative to the
    file holding the link, and the fragment half is a heading in that file, slugged by the rule
    the same-file check already applies, so it needs no new machinery, only the other file's
    headings.
    - File: fail a target whose file does not exist, with the path as the linking file resolved
      it.
    - Fragment: fail a target whose file exists and has no heading slugging to the fragment,
      naming the nearest heading as the same-file check does.
    - Root-absolute paths, the `/notes/<file>.md` form most of this repo's `[N]:` definitions
      still carry, resolve against the workspace root, the directory holding `.vc-config.md`,
      which is how GitHub reads them. A target the check could not place is still counted as
      skipped, and the summary says so.
    - A target outside the workspace, `../vc-x1-messages/...` from a sibling, resolves when the
      file is there and counts as skipped when it is not, since a sibling's presence is the
      machine's, not the record's.
    - Only `.md` targets are resolved. A URL, an `.rs` path, or a `.txt` stays skipped.
    - `validate-config` keeps its schema lookup for `vc-config.md#<anchor>`, since the schema is
      the authority on those anchors and the file may not be in the adopter's tree.
    - The report's cross-file tally becomes two numbers, resolved and skipped, so a pass says
      what it covered.
  - It unblocks **Reference defs: go file-relative, with anchors** in the backlog rather than
    waiting on it: the sweep to file-relative paths becomes a change the check verifies, and the
    backlog entry loses its "after validate-anchors grows the cross-file check" sequencing.
  - Reported by iiac-perf's message **2026-09-02T17:26:18.543Z Cross-file links go unchecked** in
    `../vc-x1-messages`, which asks for a reply naming it and linking where this landed, so the
    reply goes out once this entry's cycle is pushed.

### TODO.md is renamed zTODO.md

(wink + agent, 2026-10-09) `zTOC.md` is named so it sorts last, and `TODO.md` beside it
is not. Under `ls` in `en_US.UTF-8` the two are entries apart,
and in byte order, as git, jj, and GitHub sort, they are at opposite ends of the root's files.

- With `TODO.md` renamed `zTODO.md` the pair is adjacent and last in both orders. The pair
  `_DOING.md` and `_TODO.md` is adjacent in byte order only, since that locale ignores the
  underscore.
- Every adopter carries a `TODO.md`, so the rename is an `agent-files` proposal the family takes at
  a re-sync, and the template payload's skeleton is renamed at convergence.
- About 120 mentions outside `notes/chores/` name the file in this repo, and `TODO_FILE` in
  `src/todo_helpers.rs` is the default the `validate-todo` and `fix-todo` commands read.
  - A fallback to `TODO.md` when only that exists keeps an adopter on the new binary working
    before its re-sync.
- The price is the name itself: `TODO.md` is recognised on sight and `zTODO.md` is not.

### sync fetches the messages repo too

(wink + agent, 2026-10-15) `custom.md`'s messaging entry has a session fetch `../vc-x1-messages`
by hand, at an acquaint and at every cycle start, because `vc-x1 sync` knows only the workspace's
two repos. Those are exactly the moments [Sync](AGENTS.md#sync) already runs, and the workspace
config names the repo, `[family] messages`, so `sync` could fetch it beside the two.

- `sync` fetches the `[family] messages` repo when the config names one, and reports it like the
  others. `--dry-run` fetches too, since a fetch moves no local bookmark, so the acquaint look
  stays read-only.
  - The messages repo is a jj repo colocated with git, so the fetch is
    `jj git fetch --ignore-working-copy`, the form its README's Fetch action names, since a bare
    jj command snapshots the working copy, and that is a write.
- `custom.md`'s Fetch sub-bullet shrinks to reading what is pending, the fetch being `sync`'s, a
  change to the project layer in the same cycle.
- The README's guards stay the session's: `sync` only fetches, and a fetch takes no ownership.

### sync --undo takes back the last sync

(wink + agent, 2026-10-11) A sync that was forced with `--force` and is regretted, or that stopped
part-way on a conflict, has no easy way back. `vc-x1 sync --undo` would put a repo back the way
the last sync found it: its bookmarks, `@`, its files, and what jj believes the remote holds.

Deferred from the cycle **feat: sync is safe by default**, where it was a rung and was dropped
before any code was written. That cycle made the routine sync safe by itself, so undo serves the
forced sync alone, and its design turned out to hold more than the cycle had room for.

The complications, the plain version:

- jj's own undo is not enough. `jj op restore` puts jj's records back and leaves git's own note
  of where the remote is at the new value. jj then believes it has already seen the remote's
  change and never follows it again, so the repo says "up to date" when it is not.
  - A real undo puts git's note back as well, so the next sync sees the remote's move and does
    its work again.
  - This part was written and tested once, as `restore_as_found` with its tests, and the code is
    gone: it was a draft under `tmp/`, which is not committed, and was deleted 2026-10-11. It is
    rewritten from this description when the entry is picked up.
- Undo has to know where the last sync began. The plan is for sync to label each jj operation it
  makes, and for undo to read jj's operation log back to the latest labelled one.
  - Nothing is saved in a file of our own. A saved snapshot that went stale is what had the old
    `revert` command removed at 0.78.3.
  - Every step of a sync then has to run through one place that adds the label. Today moving
    `@` at the end of a sync does not.
- Work done after the sync must not be thrown away. If anything but plain saves of the working
  copy came after it, a commit, a bookmark move, another sync, an earlier undo, then going back
  would discard that work. Undo refuses and lists what is in the way.
- The conversation is the hard case. In the agent-repo a running session writes its transcript
  all the time, and putting files back to an earlier state would wipe the lines written since.
  - So undo carries later writes forward: it works out what changed since the sync and puts
    that on top of the restored state.
  - A file the sync never touched is then not rewritten at all, which is what keeps a live
    transcript safe.
  - A file that both the sync and later work changed has no clean answer, and undo refuses
    before it changes anything.
- A second undo in a row refuses, the first being work done after the sync.

Not yet decided, wink's to say:

- Whether "only saves of the working copy may follow" is the right rule for refusing, or an
  `--undo --force` should exist. Past that point `jj op restore` may be the honest tool.
- Whether later writes are carried forward as above, or undo refuses whenever any file changed
  since. Refusing is simpler and makes undo nearly unusable in the agent-repo during a session.
- Whether each repo is undone by itself from its own log, or both repos of one sync run go back
  together or not at all.

Smaller parts of the design:

- `--undo --dry-run` says what an undo would do, or why it would refuse, and changes nothing.
- A sync that changed something ends by naming `vc-x1 sync --undo`, and so does the report of one
  that stopped part-way, in place of the bare `jj op restore` it prints today.
- The scope is `-R` and `--scope`, as a sync takes them.
- What jj-lib offers was checked at 0.45.1: attributes on an operation, a marker on a snapshot
  operation, and a three-way merge of trees.

### A commit body is an intro and a pointer to the record

(wink + agent, 2026-10-11) A commit body grows long, a continuing problem in wink's words, and
the cause is that [Commit-body form](agent-data/prose.md#commit-body-form) asks it for the
problem and solution breakdown the cycle-record already holds: the specimen body of a work rung
and the specimen of that rung's subsection are nearly the same text. The body for the cycle
**docs: update single-step cycle add zCLOSED.md** was drafted at 34 lines and pushed at six.

- The body is two plain paragraphs, wink's sharpening (2026-10-20): the first the problem, the
  second the solution, opening "Solution:", each a sentence or two, and no `*` or `-` bullets.
  The solution paragraph ends with the pointer. First used by the rung **feat: vc-x1 squash
  folds work into the pair** of **feat: vc-x1 commit, install, and run-dev**, ahead of the rule.
- The `*` and `-` breakdown stays where it is already written, the record, and leaves the body.
- The pointer is one fixed sentence ending the solution paragraph, so it is greppable: "See
  details in TODO.md.", "See details in zCLOSED.md." while the record was on trial there, wink's
  wording (2026-10-21), replacing the longer "Details in the cycle's record, zCLOSED.md at its
  closing commit, under this title." `## Closed` is replaced at every closing and at `HEAD`
  usually describes another cycle, so the sentence means the file at the cycle's closing commit, which `git log --grep` on the title finds. The rung's
  subsection is headed by the commit's exact title.
- In use ahead of the rule from the build rung of **feat: vc-x1 install stages, deploys, and runs
  builds** on, a bend of Commit-body form recorded in that cycle's deliberation.
- The rung subsection becomes the full account: the facets and their solutions in `*` and `-`
  form, which [The In Progress block](agent-data/notes.md#the-in-progress-block) says is never a
  restatement of the body, now that the body carries none. **A commit body carries a legend for
  its markers** then applies to the record, not the log, and may retire.
- A bookend's body is this form already.
- The cost: the log alone no longer explains a commit, and the record has to hold everything the
  body did.
- In **agent-files(proposal): v0.3.1**: the rule in `prose.md`, the specimens in
  `commit-model.md`, and the rung subsection in `notes.md` change together, and bodies already
  published keep their form. It was to be part of `agent-files(proposal): v0.2.8` (wink,
  2026-10-11), which landed as the sync rules alone (2026-10-13).

### A commit body carries a legend for its markers

(wink, 2026-10-09) A commit body's `*` is a problem the commit addresses and each `-` under it a
solution, by [Commit-body form](agent-data/prose.md#commit-body-form). The rule is in the
agent-files, which a reader of `git log` or of GitHub never sees, so to them the body is a nested
list and the pairing goes unread. Noticed reading the body of "feat: sync --dry-run looks and
changes nothing".

- One line, after the intro paragraph and before the first `*`, a blank line either side:
  ``Legend: `*` is a problem this commit addresses, `-` is a solution to it.``
- A bookend body has no list and carries no legend.
- An `agent-files` proposal: the rule in `prose.md` and the specimen in `commit-model.md` change
  together, and bodies already published keep the form they shipped with.
- Overtaken if [A commit body is an intro and a pointer to the
  record](#a-commit-body-is-an-intro-and-a-pointer-to-the-record) is adopted: a body with no
  markers needs no legend.

### The docs and the code say .claude where they mean the agent-repo directory

(wink, 2026-10-09) The agent-repo's directory is whatever `repos.agent` names, `.agent-session` by
default, and `.claude` is still written as if it were the name: 57 mentions in `README.md` and
about 170 lines in `src/`, counted and not yet read one by one. Surfaced at the review of the cycle
"fix: symlink names a project as Claude Code does", which fixed only the README's `symlink`
paragraph. A multi-step cycle, one rung per group:

- Prose: the README and `vc-config.md` text. `~/.claude/projects` and Claude Code's own `.claude`
  are correct as written and stay.
- User-visible strings: help text and log lines, push's `.claude (...)` heading and status's
  `.claude` label among them, print the configured directory rather than a literal.
- Fallbacks: `symlink` and `validate-bot` fall back to `.claude` when no config resolves, and
  whether that becomes `.agent-session` or an error is a decision.
- The ochid label: goes to **Work commits link by URL**.
- Tests and fixtures: `.claude` as an arbitrary directory name is harmless and mostly stays.
- Overlap: [The code says agent where it still says
  bot](#the-code-says-agent-where-it-still-says-bot) and [repos.agent becomes repos.agent-dir, and
  a command brings a config up to
  date](#reposagent-becomes-reposagent-dir-and-a-command-brings-a-config-up-to-date) touch the same
  lines, so the three are ordered or folded into one program before any opens.

### Every command finds the repos from the configs, and none assumes nesting

(wink + agent, 2026-10-09) The two roots are meant to be found from a `.vc-config.*` and the paths
in it, the agent-repo sitting anywhere. The lookup already does that: the walk up takes the nearest
config's `repos.work` as the work root, `repos.agent` may be relative or absolute, and a directory
is the agent side when the config resolves to it. Read from the code, and never run against a
workspace whose agent-repo is outside the work-repo. What still assumes nesting or a name:

- `init` cannot create the layout: `--agent-dir` takes one name inside the project, so a non-nested
  workspace is made by moving the agent-repo and editing both configs by hand.
- `symlink` and `validate-bot` fall back to a literal `.claude` when no config resolves, and
  `validate-anchors` skips a fixed list of directories that holds `.claude` and not what
  `repos.agent` names. These overlap [The docs and the code say .claude where they mean the
  agent-repo
  directory](#the-docs-and-the-code-say-claude-where-they-mean-the-agent-repo-directory).
- No test runs the commands against a non-nested workspace, so the first rung is a fixture with
  the agent-repo beside the work-repo and each command run from both roots, which turns "read from
  the code" into a result and finds what this list missed.
- `clone` and the generated `.gitignore`, which names the agent directory inside the work-repo,
  are not yet read for the assumption.

### vc-config.md states that a settable key's leaf is its flag's long name

(wink + agent, 2026-10-09) A settable key's leaf is its flag's long name, in nine pairs
(`--account`, `--debug`, `--repo`, `--result-lines`, `--col-width`, `--custom` twice, `--yes`, and
the `[DIR]` operand), with no exception among the keys that have a flag. The rule is written
nowhere, which is how `remote.agent-name` came to be proposed and corrected. One line in the
"Shape:" prose of `vc-config.md` states it.

### A squash-push test reads the live repo's bookmarks

(wink, 2026-09-20) `squash_push::tests::the_default_is_to_act_without_asking` resolves a bare
`squash-push`'s default bookmark against the vc-x1 repo the tests run in, not a fixture. At a
cycle's opening the topic bookmark sits on `main`'s commit, the resolution refuses the two-bookmark
tie, and the test fails until the cycle's first push moves the bookmark off `main`. The test should
resolve against a fixture, or check only the `yes` default without resolving a bookmark. A
`trunk()` tie-break would also clear it, but a test should not depend on the live repo's state
either way.

- The tie-break, from **Scope is a flag on every command, and push resolves its own bookmarks**,
  retired by **chore: the Todo is ordered for agent-files v0.3.1**: dropping candidates that are
  `trunk()` when others remain reads as "the trunk sitting coincidentally at your commit is not
  your line", and leaves a genuine tie of two topic bookmarks still refused.

### Commit titles carry no scope, the declared types aside

(wink, 2026-09-17) [Conventional commit scopes](agent-data/prose.md#conventional-commit-scopes)
asks a title's scope for a component name, and [Conventional-commit
shape](agent-data/prose.md#conventional-commit-shape-ladder--commit) offers `feat(push): ...` as
its example. A scope on a plain type repeats what the description already says, and a cycle is
collected by the greppable stem its titles share rather than by the scope. The slot earns its place
only in a declared type, where it carries the declaration's own vocabulary, today
`agent-files(proposal)` and `agent-files(adoption)`. The change: a plain type carries no scope, a
declared type keeps its, and the shape section's example loses one. `prose.md` is a universal file,
so this runs as an `agent-files(proposal)` cycle that bumps the set version.

### lookup marks a write's own lines, labels each line number, and flags a renamed partner

(wink, 2026-09-12) Found trying **feat: vc-x1 lookup for dual repos** by hand before its Land.
`lookup agent` on a transcript write narrows the work window to the files the call wrote, and
that is too wide: session line 846 of `2b15dd23` wrote TODO.md and notes/bugs.md, and the window
printed nine regions, 188 added lines, while the call's own text carries about 67 of them. Most
regions were written partly by that call and partly by other calls in the same rung, so dropping
whole regions removes only two of nine.

Met again (wink + agent, 2026-11-03): `lookup --line src/init.rs:105 -r 4a827490` found
`vorzlzzx src/init.rs:90` and the write at `222bc372-8990-4566-b73e-25023e62a7aa.jsonl:1150`, and
the inverse, `lookup --line <that jsonl>:1150 -r tqtrxzvx` in the agent repo, printed every hunk of
`vorzlzzx` in the two files the call wrote, with no `>` on the lines it wrote. The two numbers, 105
and 90, are one line in two commits, the snapshot read and the commit that wrote it, and the output
named neither, so they read as a disagreement.

- Both directions answer in the commit where the write happened, so they round-trip: the forward
  lookup's `commit vorzlzzx src/init.rs:90` is what the inverse marks, never the line at today's
  snapshot.
- Mark the call's own lines: among the partner commit's hunks, the added lines the call's text
  carries, a heredoc body, a Write's content, an Edit's new string, print with `>` in place of `+`,
  and every other hunk stays, so the whole change is in view and the call's part of it is marked.
  This replaces narrowing by dropping, whose two-of-nine result is above.
- Label every line number with its commit: `work src/init.rs:105 at lpkmkxrk`, and on the commit
  row, `vorzlzzx src/init.rs:90`, the line where it was written.
- Optional `--work-rev <rev>` on the inverse: where the marked lines are at that revision, by blame
  there, a line still blamed on the partner commit with the same text being the same line, and which
  were changed or removed since.
- A renamed partner: `lookup TODO.md:100` printed a commit and its partner with different titles,
  "fix: clone says the right dir and stops on a rejected config" and "fix: clone's dry run and
  warning name the right files", though each trailer names the other. A push gives both the same
  title, so one side was re-described after its push. Print one line saying so when the titles
  differ, so the pair does not read as a wrong link.

### lookup --history steps a region through the commits that changed it

(wink, 2026-09-12) The time dimension of a lookup: from a line, step older and newer through the
commits that changed its region, each step showing the region there, its partner, and the
transcript write, as `git log -L` does for one side. The interactive form, clicking a line and
arrowing through time, is the session viewer's, the one the `## Waiting` entry names, so vc-x1
computes the chain and the viewer draws it.

- Two axes. The work axis is the region's commit history. The agent axis is the session timeline,
  stepping between writes to the same file or between push windows, and is the easier, since the
  timeline and windows exist.
- Older: blame names the last commit to touch the lines, and mapping the range through that
  commit's line diff gives the region in its parent, repeated to the region's first appearance.
  The reach back covers a moved line.
- Newer: a commit can have several descendants, and a trapezoid is that shape. Follow the line
  that reaches `main`, with a ladder's rungs a detour to step into.
- An amended step can show its predecessor, the first reader for the partner module's evolution
  walk.
- Shape: `lookup --history FILE:LINE` prints the chain oldest first, commit, range, partner, and
  write per step, with a JSON form for the viewer. Each step uses the line narrowing of the entry
  above. The `dr-1` fixture has a line edited across two cycles, a real move, and an amend to test
  it over.

### feat: vc-x1 msg, the messages protocol as code

(wink, 2026-09-11) The README's write actions run by hand, take, edit, release, commit, and the
title rule has a gap the hand cannot close: a commit that closes a thread and also carries lines
in other threads, or closes two threads, has no title under v0.3.2, since the close form names
one thread. The title is a convenience, not a store, so the gap costs a skim of `git log`, but
the answer is the subcommand the messages-rules note names under Further out: `vc-x1 msg`, with
open, reply, done, close, pending, and status, the repo found through `[family] messages` in
`.vc-config.md`, so the id allocation, the guards, the pending query, and the commit are code
and the by-hand steps go. We think a tool commits at each release, so a commit carries what one
take wrote and a batch never crosses threads. Found at **chore: update vc-x1-messages to
v0.3.2**, asking what a batch across threads is titled, and **chore: update vc-x1-messages to
v0.3.3** answered it, the ids of the threads the commit touches, so the tool titles by that rule
and its own question is whether it commits at each release. Its own cycle, multi-step, and next.

### sync clones a declared but absent agent-repo

(wink, 2026-09-06) A dual clone that stops because the cloned config declares no agent side
leaves a POR, and today the recovery after fixing the field is a by-hand clone of the derived
`.claude` remote into the directory the field names, then `vc-x1 symlink`. Sync already resolves
its repo set from the config on disk, so a declared `repos.agent` whose directory does not exist
is a fourth state beside up-to-date, behind, ahead and diverged, "absent", whose act is the
second half of `clone_dual`: a colocated clone from the work remote's derived URL, then the
symlink. The config need not be committed, since sync reads the file, so the user fixes the
field, runs `vc-x1 sync .`, and the agent that then starts has both sides and commits the fix
as a cycle. Two guards: the work repo must have a remote to derive from, a clear error otherwise,
and "absent" means the directory is missing, not present and not a repo, since a stray
directory at that name is the user's. When this lands, the clone error's second line says "then
`vc-x1 sync .`" instead of leaving the clone to the hand. The scenario is a new vc-x1 meeting an
old repo, and #18 in [bugs.md](notes/bugs.md) is where it was found.

### clone takes --agent for the agent-repo's source

(iiac-perf, 2026-09-06) The clone's local location now follows the cloned config, and what is
still fixed by convention is the remote: `derive_bot_url` appends `.claude` to the work-repo's
source, so clone can only fetch an agent-repo that sits in the same namespace under the same
owner. That is the piece the multi-contributor case breaks, since a second contributor's
agent-repo lives under their own owner, and the URL cannot come from the work-repo's config for
the reason the design note gives. The general shape is a second source, `vc-x1 clone <work-url>
--agent <url>`, with the derivation as the default when the flag is absent: one flag, and the
onboarding path from the note, cloning someone else's work-repo with your own agent-repo, is one
command. After the sync entry above, since sync cloning an absent agent-repo needs the same URL
and decides where it is stored, a flag or a per-user config.

### clone from a path refuses a dirty source

(wink, 2026-09-06) A clone fetches the source's bookmarks and checks out `main`, never the
source's working copy, which is right for a URL and a surprise for a path: the user is looking
at the directory, edits `.vc-config.md` there, clones, and gets the old key, with the tool
blamed. Found running the #18 fixture. For a path source, a working copy with changes is an
error, not a warning, since the path form is rare and deliberate, the cost is one commit, and
`jj git clone` is there for anyone who wants the draft left behind. The message names what
would be checked out and where it sits against `@-`, so the user knows whether committing is
enough or `main` must move too:

```
error: ../src/work has uncommitted changes, and a clone checks out main at bc7a4366, which is @-.
Commit and move main, or use jj git clone to check out main as it is.
```

with "two commits behind @-" when they differ. A clean working copy with `main` behind `@-` is
a feature bookmark in progress and is not refused.

Rides with this cycle, from iiac-perf's review of the landed clone fix: a test that a config
declaring the agent-repo outside the work-repo's tree, `../name.claude`, clones there, since the
resolution already follows the config but the symlink then points outside the target directory
and nothing exercises it.

### clone takes -b for the work-repo's bookmark

(wink, 2026-09-06) `jj git clone -b` picks which fetched bookmark the working copy sits on, and
vc-x1 clone always picks `main`. Reviewing a cycle branch on another machine, which is how the
stale binary on `7600x` was found, wants the branch checked out. `-b <bookmark>` on the work
side, `main` by default, the agent side pinned to `main` as always, since it is a linear
journal. The cloned config is then read from the chosen bookmark's tree, which is right: a
branch that renamed the agent directory clones to the renamed one. The other `jj git clone`
flags stay out: `--depth` breaks the `ochid:` cross-links, which need history on both sides,
and `--remote`, `--tag` and `--object-hash` are not choices a workspace should differ on. The
dirty-source error above names the chosen bookmark in place of `main`.

### push refuses when no full validate passed on the current tree

(wink, 2026-09-03) Two rules in [Before any push](AGENTS.md#before-any-push) have no check and both
fail in silence: that validation ran and passed after the last edit, and that the full run, the one
that installs, is what a review is owed. This cycle broke the second for three rungs. The installed
`vc-x1-dev` reported the opening's `0.83.1-0` while the manifest had reached `0.83.1-4`, and nothing
said so until wink ran `vc-x1-dev -V` by hand. A doc-only rung makes it likeliest, since `--fast`
looks sufficient there and the install looks like waste.

- The proposal: a successful full `vc-x1 validate` writes a stamp holding the working copy's tree
  identity and the manifest version, and `vc-x1 push` refuses when the current tree does not match
  it. The message names the version gap, which is the legible form of the failure.
- The artifact needs no inspection: `cargo install --path . --locked` is the last element of
  `[validate] full`, so a full run that passed on this tree installed by construction. Recording
  that the run passed is stronger than checking what it installed, and it carries to an adopter
  whose artifact has no `-V` and no cargo.
- Rejected, `~/.cargo/.crates2.json` (wink, 2026-09-03): it holds the name, version, and source path
  such a check would want, and it is a cargo internal. It succeeded the `[v1]` `.crates.toml`, which
  cargo still writes beside it, so the format has churned once already, and the newer file carries
  no version marker of its own, so the next change misparses rather than announces itself.
- Rejected, the running binary's own version: the flow invokes `vc-x1 push`, the stable binary an
  earlier Land installed from this same path, whose name and version differ from a mid-cycle
  manifest's every time. The check would need a paired rule that the flow runs `vc-x1-dev`, and an
  escape hatch for a dev build too broken to push itself.
- The counter-evidence, and why this is an entry and not a decision (wink, 2026-09-03): a tracking
  file has burned us here before, in [bugs.md](notes/bugs.md) item 8, where `push` adopted a stale
  `.vc-x1/push-state.toml` from an earlier invocation, resumed at its final stage, squashed a new
  session's transcript into an already-published bot commit, and force-pushed it sideways, leaving
  permanent residue in iiac-perf's repo. Whoever takes this weighs that first. A stamp holds facts
  that are compared rather than stages that are resumed, which is the smaller thing, and the same
  hazard still applies: a stamp that cannot be trusted has to fail closed and demand a validate.
- wink's reading (2026-09-03): the root problem may be that the instructions are too complex, in
  which case a gate patches over the complexity and the cheaper fix is fewer or clearer rules. [The
  per-rung flow](AGENTS.md#the-per-rung-flow) step 5 is one clause requiring the full run and one
  granting `--fast` for iteration, and the grant is the half that got read.
- Pairs with **Land validates and installs before the main push**, the same install-currency
  question at the other end of a cycle.

### At rest names vc-x1 status as the verdict's printer

(wink, 2026-09-02) AGENTS.md's At rest defines "clean" as both `@` empty and names no command
that answers it. The **feat: the status and agent-files commands** cycle gives the word a home,
`vc-x1 status`, and the one-line pointer in At rest is an agent-file change, so it runs as its
own cycle after that one lands, with the two close-out entries above if they are ready.

### The cycle-record's items are an intro and bullets, and a pronoun names its noun

(wink, 2026-09-03) A cycle-record's Problem came out as three sentences with thirteen commas, a
wall of prose, with an "it" whose referent was four words from a different "its". The Prose form
already asks for a short intro and bullets and names the cycle-record as a surface, but the
specimen every block copies shows paragraphs, so the paragraph wins. Fix and unify four places
in one `agent-files` proposal cycle:

- cycle-model.md: rewrite the specimen's Problem, Solution, and Acceptance check as an intro
  sentence and bullets, the shape the **docs: check the transcript join on two landed trapezoids**
  opening settled on, since "copy the shape, not the words" is the specimen's own instruction.
- notes.md, The In Progress block: each item is in the Prose form, an intro sentence that states
  the claim and bullets that carry the detail, and the acceptance check is one runnable check per
  bullet. Replaces "a sentence or two".
- prose.md, a pronoun rule beside Semicolons: a pronoun whose referent is not the sentence's
  subject is replaced by its noun, and two referents in one sentence are both named.
- prose.md, a density heuristic a reader can run: a sentence with more than three commas, or a
  paragraph with more than three sentences of detail, becomes an intro and bullets.
- prose.md, a term rule: use the Terminology section's term when one exists, since the family
  shares words across projects and "records" already means iiac-perf's `--records` option to its
  owner, where the cycle-record was meant.
- AGENTS.md and jj.md, "Land" as a proper noun: the Terminology entry and jj.md's heading make a
  verb into a name, and a reader is left to guess whether it means the push or the arrival on
  `main`. Say "land on `main`", or on whichever bookmark, wherever the name is used, and retire the
  entry.

Evidence, 2026-09-20: rung 2 of **feat: init adopts an existing tree** took four review rounds on
its `Ladder details`, and every round found a record-prose defect rather than a code one. The `*`
facets stated answers where problems go, "the name" left its referent a paragraph away, the text
assumed the reader knew `.vc-config.md` and the markdown-as-config carrier, and "this workspace
records" gave a workspace agency it has not got.

### repos.agent becomes repos.agent-dir, and a command brings a config up to date

(wink, 2026-09-02, 2026-09-21) Two changes that need each other: a key rename every adopter must
apply, and a command that applies it.

- `repos.agent` becomes `repos.agent-dir`. It holds the agent-repo's directory while `[remote]
  agent-repo` holds its name on the remote, and the flag that sets the directory is `--agent-dir`.
  A key's leaf is its flag's long name everywhere else.
  - Breaking, unlike the `[remote]` key: every adopter's config carries `repos.agent`, and
    workspace-root discovery reads it. The old key is rejected with a fix-it, as `repos.bot` was
    at 0.80.0 (`reject_old_agent_keys` in `src/legacy_vc_config.rs`), never read as an alias.
- A command brings a config up to date, and the fix-it names it. Today `vc-x1 config` prints and
  validates, and a workspace whose config predates a change learns of it only by reading the model.
  - It renames every old key found, across both sides' config files, from one old-to-new table that
    also carries `repos.bot`.
  - It adds the model's tables and keys the file lacks, as commented lines with their default or
    example, and leaves what the file holds untouched.
  - It edits in place and keeps the prose: in a `.vc-config.md` only the key lines inside the `toml`
    fences change, and prose that still names an old key is reported rather than rewritten.
  - A dry run by default, as `fix-desc` and `fix-todo` are, and the result is reviewed in the
    working copy.
  - First use: this repo's `.vc-config.md`, which the **feat: the status and agent-files commands**
    cycle left without the `[agent-files.*]` tables on purpose.
- The name is undecided. iiac-perf has `update-config FILE`, which does the same job by
  regenerating the file from its template, keeping the values and losing the prose, and fails on a
  key it no longer knows rather than renaming it. The same spelling across the family would be
  nice, not required. The candidates are `update-config`, `config --update`, and `config update`
  under **Nest the validate and fix commands**.

### --repo takes a URL, and a separate flag takes the path for local remotes

(wink, 2026-09-21) `--repo local=<dir>` reads as the local work repo, where it names the directory
init creates the bare origins in, standing in for GitHub. The two categories of one flag also
overlap, since `remote=` takes a path prefix too, meaning bare repos someone else created. Split
them by what they take:

- `--repo <url>` names a remote on a server, a URL and never a path.
- A separate flag, `--repo-local <path>` or `--repo-test <path>`, the name for this cycle to settle,
  takes a path and only a path, and init creates the bare repos there. The two conflict.
- Init creates the path when it is missing. Today a missing one fails with jj's "Could not open
  data at", and only at the publish step, after an adopt has already committed the work repo, so
  preflight checks it before anything is written.
- The bares are named after the project, `<path>/<name>.git` and `<path>/<name>.agent-session.git`,
  not the fixed `remote-work.git`, so one path holds several projects' remotes as one GitHub account
  holds several repos. The fixtures and `tests/cli_sync.rs` are built on the fixed names.
- The user config's account keys, `repo.default` and `repo.category.<cat>`, were shaped for one
  flag with categories (0.41.1-4). Two flags want a key each, named by their long names, and the
  old keys rejected with a fix-it, which is work for [repos.agent becomes repos.agent-dir, and a
  command brings a config up to
  date](#reposagent-becomes-reposagent-dir-and-a-command-brings-a-config-up-to-date).
- `local=` and `remote=` as category values are rejected with a fix-it, not kept as aliases.

### The opening deletes the closed block's reference definitions with it

(wink, 2026-09-04) A closed block's ladder links its rungs as `- [<title>][N]`, and the `[N]:
#<slug>` definitions live outside the block, in the file's `# References`, pointing at its
rung subsections. The opening's "delete whatever `## Closed` holds" takes the block
and leaves the definitions, so every opening since the ladder form arrived left dead definitions
behind, seven at the `agent-files(adoption): v0.2.0` opening. Nothing said so, because
`validate-anchors` is not in `.vc-config.md`'s `[validate]` table. Two edits: [The In Progress
block](agent-data/notes.md#the-in-progress-block) says the definitions go with the block at the
next opening, and `validate-anchors` joins the validate table once its three known failures are
fixed, so a dead definition fails the push that made it.

### Global -R anchors the workspace for every command

(wink, 2026-09-01) `vc-x1 version -R vc-x1` and `vc-x1 -V -R vc-x1` from a parent directory are
refused, since `-R` is not global: seven subcommands declare their own, with their own defaults
and meanings, and the workspace root finder is anchored on the cwd. One global `-R <path>` on the
root command, as jj has it, anchors the root search for every subcommand, `version`, `-V`, and
the `agent-files` group included, so the report and the banner follow it, and the per-subcommand
flags retire or become its aliases. CLI-surface consolidation, paired with the nesting entry
below.

### status prints a verdict per repo and exits with a bit per side

(wink, 2026-09-03) `vc-x1 status` prints each scoped repo's `jj st` block and a summary line,
more than the At rest check needs. The redesign: the default output is one line per scoped repo,
`<label>: clean` or `<label>: dirty: <why>`, the why being the `@ has changes` and `@ is
described` the verdict already names, and the global `-v` restores today's blocks. What `-vv`
adds is left open until a use shows up. The exit code is a bit per side, `work` 1 and
`.agent-session` 2, so `both` exits 0 clean, 1, 2, or 3, and the code means the same repo
whatever the scope, since the scope is one keyword and `both` runs work then agent. Errors exit
outside 0 to 3, so `$?` is never ambiguous, which means the command returns its own exit code
rather than the runner's Ok-or-1 mapping, as `agent-files diff` does. The per-repo verdict is
exposed as a function, since **Enhance squash-push** calls it for its precheck and after-check,
and it carries the bookmark's publish state beside the working-copy verdict, since that entry's
"clean" needs both. The docs follow: the command's help, the README's status section, and the
At rest pointer entry above, whose wording describes the output.

### status reports the commits no bookmark reaches

(wink, 2026-10-11) A commit that no bookmark reaches, local or remote, is shown by no vc-x1
command: `status` reports `@` alone, and `sync --dry-run` leaves such commits out by design, since
no sync moves them. They are found today by a jj revset typed by hand. Have `vc-x1 status` report
them for each scoped repo, as information.

- The heads alone: `visible_heads() ~ ::(bookmarks() | remote_bookmarks()) ~ @`.
- Every such commit: `mutable() ~ ::(bookmarks() | remote_bookmarks()) ~ @`.
- Which of the two is reported, or both, the second perhaps behind `-v`, is open.
- They are information and not a fault: they change neither the verdict nor the exit code of
  [status prints a verdict per repo and exits with a bit per
  side](#status-prints-a-verdict-per-repo-and-exits-with-a-bit-per-side).
- The work-repo holds three at this writing, `2fbd6c40`, `b34cb7b3`, and `7694fce7`, the heads of
  remote bookmarks deleted during the cycle **feat: sync is safe by default**, left in place as a
  case to try it on.

### Write up who owns a config file's prose

(2026-08-28) The cycle **feat: finish the vc-config surface** reversed half the 2026-08-10
ownership model and left the reversal in its closed record, where it is found only by knowing which
cycle produced it. The rule now is that a fence interior and the prose around it are both the
workspace's own, and the tool checks a config file rather than regenerating it, because a renderer
owning every adopter's prose would cost each adopter the ability to explain its own config. That is
a rule about what the tool does rather than a record of what was done, so it wants its own topic
file ([notes/README.md](notes/README.md)), say `notes/config-ownership.md`.

- Ranked first (wink, 2026-08-28). History holds the reversal either way, and the risk it guards
  against is a regenerating config surface being proposed again before the rule is findable.
- The retired **feat: add config --refresh** and the `--output` question still open in **Fix
  `vc-x1 config`'s rendering** are the two places the reversal changed a plan, so the file should
  name them.

### `validate`: enforce the record shapes the agent-files ask for

(2026-08-25) The shapes the agent-files state in prose are missed at the point of action and
invisible on reread, so each checkable one becomes a validate element and `vc-x1 push` refuses what
fails. First set:
- every ladder rung title is `<type>(<scope>)?: <desc>` with a type from the conventional-commit set
  or a project-declared type per [Project-declared
  types](agent-data/prose.md#project-declared-types) (nine untyped rungs went unnoticed through
  five rereads on 2026-08-25)
- a `--body` is an intro paragraph then `*` facets each with at least one `-` under it, or the intro
  alone for a bookend
- an unfilled `[[N]]` whose commit is on `main` (the backlog entry **`validate`: fail on an unfilled
  `[[N]]` on `main`** folds in here)
- every Todo and backlog entry is a `###` heading, its title unique within its file
- every `](path#anchor)` and `[N]: path#anchor` in the agent-files resolves against the headings
  (the check that found two dead links on 2026-08-27, run by hand)
- `TODO.md` has the pinned shape: `## Continuation notes`, `## In Progress`, `## Closed`, `##
  Waiting`, `## Todo`, `## Ideas`, `## Bugs`, `# References`, in that order, and the In Progress
  block per cycle-model.md (2026-08-27)
- `## Todo` entries are `###` headings, no numbered entries anywhere in the file, and
  `validate-todo` / `fix-todo` retire, the numbered form they served being gone (2026-08-27)
- a per-file punctuation baseline, since a byte scan cannot be the check: the rule forbids
  *authoring* the four characters rather than their presence, and transcribed tool output and
  published commit titles keep theirs, so record a per-file count and fail when one rises (carried
  2026-08-28 from the retired backlog entry **Add `validate-repo` subcommand**, and it supersedes
  the chores-15 note asking the checker to read its character set from one place, which assumed a
  checkable zero)
- wrapper-level tests for `validate-desc` / `fix-desc` ride along: the analyze cores are covered,
  the wrappers (file I/O, output, exit codes) are not

### The vc-config program: finish the surface, then shrink it

The markdown carrier landed and the rest of the config subcommand's work was spread across six
entries. They share one surface, one schema and one set of tests, so they run as one program rather
than six rankings. Sub-entries keep their bold titles, so a citation by title still resolves.
- **Fix `vc-x1 config`'s rendering: print once, and write with `--output`.** (wink, 2026-08-21) Bare
  `vc-x1 config` prints the schema once per side of the default `work,agent` target, and since every
  remaining key has both workspace homes the two blocks are identical apart from the header, so the
  reader sees the same ~40 lines twice. In a workspace with no agent side the second block is still
  printed, under the `<root>/<agent-dir>/...` fallback hint, for a side that does not exist.
  - print the schema once by default, grouped per side only when the sides' key sets differ (they
    will again once `[family]` and `[validate]` land as `workspace-code`-only)
  - add `--output <scope>:<path>[,<scope>:<path>]` or some such, writing each side's rendering to a
    file instead of stdout, so a side's config can be (re)generated in place. This overlaps `config
    --refresh` in "Finish the vc-config surface" and should be designed with it, one verb or two
  - skip a side the workspace does not have, rather than rendering its fallback hint
  - accept a directory as a path target (wink, 2026-08-21): `config --validate .claude` or
    `../iiac-perf` resolves through the carrier lookup (`config_md::vc_config_path`) to that side's
    config file, the both-carriers error included, and the report labels the side by the directory.
    Today a path target must name the file itself
  - an explicit path must exist (wink, 2026-08-21). Today `config xyz` prints the whole schema for
    "any home" with the path as a label and never opens it, and `config --validate xyz` reports the
    file "not found, skipping" and passes with zero problems, so a typo'd path validates clean. The
    skip is right for a keyword side the workspace lacks, wrong for a path the user typed: error by
    name, and say which file was read
  - the rendered hints still say `.vc-config.toml` (the `VC_CONFIG_FILE` constant), and the md
    carrier rename is the "regenerate configs in md format" rung's

- **`config --toml`: print the TOML a markdown carrier yields** (iiac-perf + bot, 2026-08-12). The
  md carrier costs a config file the toml-aware editors and formatters a `.toml` gets, and nothing
  answers "what do these fences actually concatenate to?", which is also the question a parse
  diagnostic raises. Outside the "docs: freshen vc-config and config subcmd" ladder, whose
  acceptance items do not need it, but ranked here because a format's debugger is worth most while
  the format is new.
  - run the `md_fence` filter over the target file and print the result verbatim, blanks included,
    so the printed line numbers are the source's and a diagnostic's line lands
  - **not `--resolved`**, iiac-perf's word: this subcommand already spends "resolved" on
    effective-after-layering (the `[repos]` resolved-agreement invariant, `resolved_hint`'s
    which-carrier-exists answer), and this is the far end of that, one file's raw extraction before
    any parse or layering
  - it has no existing surface to join: `config` with no flag prints the *schema*, not a workspace's
    values, so nothing today shows a config file's own contents at all
  - decide there: the name (`--toml`, `--as-toml`, `--fences`), and whether it composes with
    `--validate` or excludes it

- **Drop the global config and the account notion.** vc-x1 loads a user-level
  `~/.config/vc-x1/config.toml` whose whole remaining job, once the unread keys go, is expanding an
  `init` shorthand that the `owner/name` and path target forms already cover without it (wink,
  2026-08-11: he passes the full url in practice and a local name only when testing). A config tier
  nothing needs is the same rot as the fossil `[push]` block, so it goes, and the schema drops from
  eleven keys to five.
  - out: `src/config.rs` entire (loader, `UserConfig`, the account map, the `--account` ->
    `[default].account` resolution chain), the `--account` flag, `Context.user_config` and its disk
    read at every subcommand entry, `Home::User`
  - out of the schema: `default.account`, `default.debug` (parsed, logged, never consumed),
    `repo.default`, `repo.category.<cat>`, and both `account.<name>.*` families
  - what remains is five keys in two files: `[repos]` on both sides, `[bot-session]` on the work
    side
  - `homes` becomes `files` with values naming the two sides only, so "user" leaves the vocabulary
    and stops colliding with `account` (wink: a human reading "user" and "account" connects them,
    and here they were unrelated axes)
  - removing `--account` breaks an invocation, so it errors by name and points at this entry's
    record rather than reporting an unknown flag
  - decided 2026-08-21 (wink): `init` takes a URL or a path, nothing else. No bare name, since a
    bare name has no host-neutral meaning and delegating it to `gh` would make the convenience
    GitHub-only. No user tier of any kind: identity is jj's config, credentials are git's helpers (a
    GitLab token in the helper makes `vc-x1 clone` work unchanged), and the remote is the URL. The
    `owner/name` shorthand goes too, since it hardcodes an ssh remote. bugs.md #10 (a pre-created
    GitHub repo rejected at preflight) rides this entry
  - provisioning stays host-keyed from the URL: `gh` for github.com as today, and a `glab repo
    create` arm for gitlab.com is the next one worth adding. Measured 2026-08-21: an authenticated
    push to a nonexistent gitlab.com path is refused ("could not be found or you don't have
    permission"), so push-to-create is not something init can lean on (we think a token with `api`
    scope might allow it, but an instance setting and a token scope are not a foundation). Until an
    arm exists, non-GitHub hosts pre-create both remotes
  - the account model is worth resurrecting if a second repo host ever matters: a backlog entry
    names the cycle that removed it and lets the diff carry the design, rather than restating it in
    prose that can rot
  - runs after the vc-config cycle on purpose: `--refresh --check` makes a schema shrink mechanical,
    so this is the first real customer of the machinery that cycle builds

- **Tiered exit status for `config --validate`** (wink, 2026-08-12). Today every failure is
  `ExitCode::FAILURE`: a misspelled key and a config the tool could not read exit alike, so a caller
  can branch on "clean or not" and nothing finer. Proposed: **0** all tables and keys known and
  their values reasonable, **1** unknown or otherwise non-fatal findings, **2** a fatal situation.
  The convention is grep's and diff's, so it needs no teaching.
  - the fatal cases already exist and are the subject of bugs.md's **`config --validate` reports "I
    gave up" as a finding** (#9): malformed TOML, an unclosed fence, a side holding both carriers, a
    legacy `[workspace]` schema. Every one of them means the check could not be performed rather
    than that it failed
  - **sequenced after that bug**, which draws the "found something" / "could not check" distinction
    as a local fix. Once drawn, the exit status is a rendering of it, and doing the tiering first
    would mean inventing the classification twice
  - the cost is not in `config`: `main` maps every subcommand error to `ExitCode::FAILURE`
    (`main.rs:477`, `:507`, `:514`), so a distinct code needs the error path every subcommand
    shares. Cheapest to take while that path is open for another reason
  - tier 0's "values reasonable" describes a capability that does not exist: `key_known` compares
    key paths only and no value is ever inspected. Read tier 0 as "keys known" at the start, and
    value checks land later as ordinary tier-1 findings
  - decide there: whether `--refresh --check`'s difference exit joins this scheme (a difference is a
    finding, not a fatal) or keeps its own

- **config: extract flag-backed key descriptions from Clap.** `config`'s key descriptions live in
  `config_schema.rs` (`doc`/`used_by`). For the handful of keys that map 1:1 to a CLI flag
  (`bot-session.col-width` <-> `--col-width`, `--result-lines`), the description could instead be
  pulled from the Clap arg's help via `Cli::command()` introspection, so `vc-x1 config` and `--help`
  share one source and can't disagree.
  - Only ~2 keys map cleanly (most are config-only, flag-sets, or value-providers), so it's a
    partial source and the schema stays authoritative for the rest.
  - Defaults still come from the schema/consts (the args dropped `default_value_t`, so Clap no
    longer holds them).
  - Output format is unchanged, only the text source, so no rework of the 0.71.0-9 rendering.

- **init distributes vc-config.md, reference-base at the member.** (wink + agent, 2026-08-10, folded
  in from the backlog 2026-08-28) `vc-x1 init` seeds a new member with a copy of `vc-config.md` from
  the template payload and stamps `[vc-config] reference-base` with the member's own repo url, so
  every generated doc-reference web link in the member's `.vc-config.md` lands on a copy the member
  owns.
  - the copy is a pinned family file: a member's edits diff against the payload and are its doc
    proposals, folded back at convergence
  - folded here because **chore: regenerate configs in md format** already teaches init to emit
    `.vc-config.md` from the generated model and already owns `reference-base` as the key that
    survives a refresh, so the two are the same code one rung apart

- **Config provenance names the schema, not just the binary.** (iiac-perf + agent, 2026-08-12,
  folded in from the backlog 2026-08-28) The schema is generated at build time from `vc-config.md`,
  so an installed binary validates against its build's prototype rather than the workspace's, and a
  key added after that build is reported unknown with the config blamed. Member repos run a binary
  built from this one, so the exposure is the family's.
  - provenance already prints, keyed to the binary: `--validate` opens with the version banner and
    `print_schema` with its "settable config keys (from ...)" line, so this is one field on two
    lines that already exist rather than a new flag
  - the gap is that a version identifies the *build*, while the question behind an unknown-key
    complaint is whether that build's `vc-config.md` equals the workspace's. A content hash of the
    prototype, baked by build.rs beside the schema and printed next to the version, answers it
    exactly
  - not covered by **Tiered exit status for `config --validate`**, which was asked and is worth
    recording: an unknown key is tier 1 whether it is a typo or a stale binary, so the exit status
    is the same either way. That entry carries severity (could the check run at all) and this one
    attribution (whose fault the unknown key is), and only the second tells a reader whether to fix
    a spelling or to rebuild
  - decide there: a hash or a schema version. A hash is free, exact, and unreadable, while a version
    is readable and someone has to remember to bump it
  - folded here because build.rs is already open at **chore: regenerate configs in md format**,
    which generates the model from the same prototype

### validate-repo-data

Golden ids for a fixture repo, so a jj-lib bump that moves the on-disk data fails loudly instead of
building green. The gate at `0.78.0-4` refuses on a version mismatch precisely because we cannot
tell whether the data moved. This is the check that could eventually tell us, and the route to
relaxing the gate's coarseness. See [the
policy](notes/jj-version-policy.md#how-this-could-be-relaxed). Two modes over one fixture and one id
extractor:

- **Ratchet**, in `cargo test`. Record ids under the current jj-lib, commit them, and let the *next*
  bump re-run them. Zero standing cost, catches drift the moment we take a new version.
- **Live pair**, a `support/` script, not a `#[test]`, so `cargo test` never pays for it. Build a
  probe binary twice, against N-1 and N, run both over the same fixture, diff the reported ids.
  Generate a throwaway manifest in a temp dir for each version rather than adding a crate to our
  lock.
- **Trigger the live pair on the jj-lib bump, not on our release cycle.** Our cycles run faster than
  jj's releases, so per-cycle mostly re-compares the same pair. The bump is when the answer can
  change, and it is also when the answer is most useful: "should we take 0.44?" is a question the
  probe can answer *before* we commit to the bump.
- The probe needs only the storage-facing API: load a workspace, read operation / view / commit /
  change ids, create a commit. That is jj-lib's stable surface. The 0.43 break that motivated this
  whole cycle (`use_glob_by_default` leaving `RevsetParseContext`) was in revset *parsing*, which
  the probe never touches, so keeping it compiling against N-1 should stay cheap.
- **What it does not cover.** It compares two versions *on our fixture*. A change touching a path
  the fixture does not exercise reports "same" and is wrong. A sample, like `jj -V` is a sample, so
  say so where it is documented rather than letting it read as proof.
- **Watch operation ids and view ids first.** Those are jj's own content-addressed op-store hashes,
  so they move if hashing, serialization, or a stored field's meaning moves. Commit SHAs are gix's,
  computed from commit content, so they mostly pin git rather than jj and are the weaker signal.
- **Change ids are goldenable, and are the best canary in the set.** Three cases:
  - a commit authored in jj gets a random chid (`JJRng::new_change_id`)
  - a git commit carrying a `change-id` extra header keeps the original
  - a git commit without one gets a *deterministic* chid, the commit id's bytes `4..20` reversed and
    bit-reversed (`git_backend.rs`, `synthetic_change_id_from_git_commit_id`)
  Build the fixture by importing git commits and every chid is reproducible with no seeding at all.
- That function's doc says "the exact algorithm for the computation should not be relied upon", so
  jj reserves the right to change it. That is a documented instance of the schema-invisible drift
  the gate exists for, and this test is what would catch it: the algorithm moving changes every
  synthetic chid at once.
- **Determinism for the rest.** Operation ids embed timestamps and commit ids embed author and
  committer time, so those still need a pinned clock. Random chids, if the fixture needs any, are
  pinned by the `debug.randomness-seed` config key (`settings.rs`), which arrives through
  `StackedConfig` and so is reachable from jj-lib without going near the CLI.
- **A committed fixture, not this repo.** Using vc-x1's own repo as the guinea pig was the original
  sketch, but its history grows every commit, so the goldens would churn and stop meaning anything.
  A small fixture stays stable and fast, but this repo can still be a manual proving ground.
- Read-only commands get the complementary assertion: hash every file under `.jj/` before and after,
  and record which ones are genuinely inert. That is the measurement the policy names as the way to
  narrow the gate from "every subcommand" to something smaller, backed by evidence.

### refactor: trapezoid-push + body-intro validation

`vc-x1 trapezoid-push`, a **subcommand** rather than a flag on `push` (decided 2026-07-28),
publishes a close-out as a non-fast-forward merge, and body-intro validation rides as the first
rung. See [trapezoid close-out](notes/refactor-20260716.md#stage-trapezoid-close-out) and [push
body-intro validation](notes/refactor-20260716.md#stage-push-body-intro-validation). After jj-lib,
so the reshape is built in-process.
- `push` keeps a stateable invariant: it never produces a merge. A mode flag that rewires the stage
  sequence would cost that.
- Shared implementation, not a second copy: the common pipeline (preflight, both gates, message,
  commit-work, commit-bot, bookmark-set, push-work, bot squash) moves into its own module that both
  subcommands call, with the reshape as the one inserted step. The stateless-push cycle shrinks that
  pipeline first, which is what makes the extraction cheap.
- A backend `trait` (jj today, git or another VCS later) is the natural next abstraction if a second
  backend ever appears. Worth converting these concepts to traits then, not now: we are committed to
  jj, and a one-implementation trait buys nothing but indirection.
- The last stage of the retired jj facade refactor program (its as-built ladder is in
  [refactor-20260716.md](notes/refactor-20260716.md#as-built-trunk-ladder-program-retired-2026-08-18)).
  Parked state at the 2026-08-18 retirement: the published `trapezoid-push-vc-x1` bookmark holds a
  stale opening commit forked off `0.78.2`, with `support-trapezoid-commits` its support line.
  Rebase or restart is decided at pickup.
- At its merge: reconcile with the 0.78.3 single-name convention (chores-16). The branch manifest
  still says package `vc-x1-dev`, which under the convention is a legitimate dev name for its rungs,
  and the merge commit's manifest says `vc-x1`. custom.md's resolution keeps the branch's filled
  copy, with the version-bump line's `cargo update -p` phrased against the manifest's current name,
  and gains the open/close rename step beside the version bump (custom.md on `main` is the bare
  skeleton, so neither has a home until that merge).

### The validate family: umbrella, runner, and `validate-work`

(wink + agent, 2026-08-21) The 0.80.0 cycle shipped bare `vc-x1 validate` running the `[validate]`
table, beside `validate-agent`, `validate-desc`, and `validate-todo`, which are at-rest checks of
repo state. Read as a family the bare name looks like their parent and is not: it runs cargo while
its siblings check bookmarks and records. Supersedes "A committed cycle-check runner" (resolved by
`vc-x1 validate`, whose "not a vc-x1 subcommand" line was decided the other way at that cycle: the
commands live in config, so the tool assumes nothing about the medium) and absorbs the backlog's
"Add `validate-repo` subcommand", retired into this entry 2026-08-28, whose "runs all" is this
umbrella under a name that no longer fits the family.
- rename the runner to `validate-artifact` (`--fast` kept), `validate` rejecting the old meaning the
  way `bot-session` does, and the per-rung flow saying `validate-artifact` per rung and plain
  `validate` at close-out
- with the rename, tighten jj.md's Land step 4: it names the act ("promote the artifact from
  `main`") but no command, so a raw `cargo install` was improvised there (2026-08-31). The step
  should name the runner, whose full table ends in the install, so the config stays the single
  source of the commands and the landed tree is re-proved at the commit being promoted. A
  set-level edit, so it rides the next agent-files proposal
- add `validate-work`: the work side at rest, the cycle bookmark tracked and at origin,
  `validate-config` clean, mostly the push preflight exposed read-only
- landed early, 2026-08-28: `validate-config` is out of `config --validate` and into this family,
  with the old flag rejected by name. What is left here is the runner rename and the umbrella
- bare `validate` runs everything that applies to the workspace (artifact, work, agent, desc, todo),
  each reported by name, exit status the worst of them, a side the workspace lacks skipped by name
- the `[validate]` config key stays as it is: it is the artifact's validation, and the umbrella
  reads it
- implementation, carried from the retired entry: promote `verify_state_sanity` /
  `verify_completion_sanity` from `push.rs` to `common.rs`, which is the surface `validate-work`
  reads the push preflight through, and the sketch is [the validate-repo
  design](notes/chores/chores-06.md#vc-x1-validate-repo-command-design)
- two of that entry's items did not survive it: the chores-to-commit consistency check, whose
  `Commits:` lines retired with the chores record form, and the exit code as a count of failed
  checks, which the umbrella's "the worst of them" above replaces

### `squash-push --title` / `--body`

`squash-push` amends content only: it folds the working copy into the last commit and force-updates
the remote, but the commit keeps its existing message. Fixing a published commit's *message* is
therefore two steps (`jj describe -r @-`, then `squash-push`). Accepting `--title` / `--body` makes
it one.
- No new risk: squash-push already rewrites a published commit and force-updates the remote. This
  only changes which part of the commit it edits.
- **ochid handling: tell, don't force.** A user-supplied body drops the `ochid:` trailer unless it
  repeats it, which silently breaks the cross-repo link. vc-x1 should *not* inject the trailer
  (unlike `push`, which authors the message and stamps it, but here the user authors it and the tool
  shouldn't rewrite their text). It should error when the new message loses a trailer the commit
  had, naming what would be lost, with an explicit override flag for the case where dropping it is
  intended.
- The content-side guard is the precedent: squash-push already refuses a squash that would drop
  source-only trailers (the 0.65.1 ochid-loss incident). Same check, new input.
- **The guard has a hole the flags would close.** Today the two-step workaround routes around the
  very check that protects the trailer: `squash-push` guards the squash path, `jj describe` guards
  nothing, so the workaround is strictly less safe than the feature. Hit at the 0.77.2 amend
  (2026-07-29), where fixing that commit's own close-out bookkeeping meant editing content *and*
  message, and the trailer survived only by hand-copying it. `vc-x1 fix-desc` can repair a dropped
  ochid by title match, so the failure is recoverable, not silent-forever.
- Amending a just-pushed commit is a real workflow, not a rare one: the cycle-record cites no SHA by
  design, so a rewrite costs nothing. Message fixes naturally cluster there, which is exactly where
  the two-step shape bites.

### sync follow-up: extract `move-bookmark` command

The "put the bookmark / `@` where it belongs" step at the end of sync (reposition logic) is useful
standalone (e.g. the t1B scenario where `main` is right but `@` isn't on it) and deserves an
honestly-named command instead of a mode.
- `vc-x1 move-bookmark` (name open): no fetch, and move `@` (and optionally the bookmark) onto a
  target under the same safety rules as sync's reposition step.
- Sync's final step becomes a call to the same logic.
- Follow-up to the 0.67.0 single-mode sync cycle.

### sync follow-up: retire `--check`, revisit push's auto-rollback

The first half of this entry (push shelling out to `vc-x1 sync --check`, which was racy and not
actually read-only) is done: 0.77.0-3 deleted preflight outright, taking the shell-out and its PATH
dependency with it. What survives:
- Remove sync's deprecated hidden `--check` alias. Nothing invokes it now except
  `tests/cli_sync.rs`'s alias test, so this became actionable the moment preflight went.
- Push's commit-stage rollback auto-runs `jj op restore`, which hides the evidence of what failed.
  This cycle deliberately kept it, since an in-process snapshot taken moments earlier is knowledge,
  not a guess, and both index-lock failures during 0.77.0 cost nothing because of it. Revisit only
  with a concrete case where the hidden evidence mattered.

### vc-x1 push: record uncovered work commits (N:1 work<->agent)

Today push assumes 1:1 symmetric WC commits with shared title/body. The interop / adoption scenario
breaks that: the work side is worked single-repo style (commit + `jj git push` / `git push`, no
`vc-x1 push` in the loop), so no agent pairings exist. One agent commit then records every work
commit not yet covered by a prior `ochid:`, via a multi-line `ochid:` per the design in [[50]].
- Out of scope: the trapezoid close-out, handled natively by the in-progress "feat: push merge
  close-out (trapezoid)" cycle, whose N-ochid stamping also covers a cycle held local and published
  all at once. This Todo is only the no-agent-pairings interop case, and the stamping step's
  multi-line `ochid:` emit is shared groundwork.
- Teach push to:
  - detect the shape (work WC empty, uncovered commits at the bookmark)
  - skip `commit-work`
  - compose a `.claude`-specific message
  - emit one `ochid:` line per uncovered commit
- Open: computing "uncovered", likely a revset from the work bookmark back to the newest commit
  referenced by the agent journal's ochids.

### Run validate-agent at every vc-x1 invocation (config-gated)

The check is one jj spawn (`jj bookmark list main --all-remotes`), cheap enough to run at every
execution, noted 2026-07-15 as a "could, not should". Design points:
- locate the agent-repo (`<cwd>/.claude` or config, which shares the lookup with the refactor
  program's [facade-owns-topology stage](notes/refactor-20260716.md#stage-facade-owns-topology)) and
  silently skip when absent
- severity knob in `.vc-config.md` (`warn|error|off`): unrelated commands (`desc`) warn at most,
  while push / squash-push / validate-agent already have their own handling from 0.69.0-3

### CLI reference lives in `--help`, and README owns concepts

Each command is described in three places (clap's `long_about`, a README section with a flag table,
and sometimes AGENTS.md) and only the flag *descriptions* self-sync, because those come from the
field doc comments. Every hand-written block drifts silently: 0.69.0-4 found the init section
documenting retired `--owner` / `--dir` / `--repo-local`, and 0.77.0-3 found push's `long_about`
still advertising a state machine that had just been deleted. The fix is removing the duplication,
not auditing it on a schedule.
- `--help` becomes the reference: what a command does, its stages, its flags, its invariants. It
  ships with the binary, so it always matches the binary being run.
- README keeps workflows and concepts (the dual-repo model, the cycle, testing recipes, worked
  examples) and points at `--help` instead of restating flag tables. Delete the tables. That is the
  drift source. The `## Usage` block is the same species: its trailing `#` comments have drifted
  into three columns (40, 43, 44) as commands were added, because the alignment is hand-maintained
  and invisible. Left unaligned at 0.77.2 deliberately, since this entry deletes the block.
- Clap reflows prose and collapses bullets unless a field carries `verbatim_doc_comment`, so help
  owns the reference, not the explanations. `long_about` does preserve explicit newlines (0.77.0-3's
  push stage list renders as an aligned two-column list).
- Optional enforcement, cheapest first:
  - assert README has no flag-table rows
  - snapshot-test `--help` output so unintended changes surface in review
  - generate the reference from clap and assert the committed file matches. The third rhymes with
    "config: extract flag-backed key descriptions from Clap", the same single-sourcing shape.
- Sweep each section against `vc-x1 <cmd> -h`.
- Consider regenerating transcripts via support scripts (the gen-exmpl pattern) so examples stay
  reproducible.

### Stale `/.vc-x1` gitignore line: report it, maybe revert

The 0.78.3 residue. Existing workspaces keep their `/.vc-x1` `.gitignore` line: never edit the
user's file automatically. Report that the line is no longer needed and leave the removal to them
(which surface runs the check is TBD, and `config --validate` and the proposed `validate-work` are
the candidates). Separately, any `revert` reintroduction first needs the op-log-derived design:
identifiable sync operations, target the parent of the run's earliest op, preview and confirm,
refuse on intervening non-sync operations. Background in
[chores-16](notes/chores/chores-16.md#refactor-drop-sync-state-and-remove-revert).

### `vc-x1 validate --full`: accept the default by name

(wink, 2026-08-21) `full` is the `[validate]` table `vc-x1 validate` runs and `--fast` names the
other, so `--full` should be accepted too, unnecessary but allowed, so a reader of a command sees
which table ran.

### `vc-x1 closed "<title>"`: print a landed cycle's block

(2026-08-27) A landed cycle's record is its `## Closed` block in the landmark commit's `TODO.md`,
and reading it back is two awkward commands (`git log --first-parent main --grep`, then `git show
<sha>:TODO.md`). One verb that finds the landmark by title and prints the block.

### docs: no single-owner assumption in the agent-files

(wink, 2026-08-27) The rules assume the user owns the trunk: Land fast-forwards `main` and deletes
the bookmark, and "`main` advances only when the finished cycle lands on it" states it as a rule.
Everything else, the per-rung flow, approval per push, the cycle-record, the bookmark per cycle,
holds whether the bookmark ends in a local merge or a review request to another owner. Rewrite Land
as "hand the bookmark to the trunk's owner" with two endings: the owner is the user (today's
sequence) or someone else (push the bookmark, open the review request, close the cycle as a `##
Waiting` entry on the merge, delete the bookmark once merged, the long-lived case in jj.md). The
close-out shape then follows the owner's merge policy. Also drop any wording that assumes a single
user, so the agent-files fit anyone's repo as well as wink's. With it, rename the `[family]` config
table and its `family.member` key (2026-08-27: the words left the agent-files' prose for set /
adopter / maintainer, and the key is the last holder), a schema change with the usual fix-it
rejection of the old spelling.

### Probe a full re-describe of a landed ladder, or retire the question

(wink, 2026-09-03) Deferred from the **docs: check the transcript join on two landed trapezoids**
cycle, where it was a rung and was dropped at the amend probe's review. The case is a re-describe
of every rung of a pushed ladder, titles and bodies only, with the bookmark renamed and the line
force-published: the heaviest rewrite the work-to-transcript lookup can meet.

- Its four predictions were written before the deferral: every `ochid:` trailer still resolves,
  since change ids do not move, every work committer time moves to the redo so the push-call key
  fails for every rung, every rung's title diverges from its partner's, since agent-repo commits
  on `main` are not rewritten, and the transcript writes stay in their old time-windows.
- Rank it low or retire it: the proposal cycle's opening was re-described after its push and
  evidences all four at one rung, and the amend probe evidences the committer-time half again. The
  open question is only whether eight rungs behave as one did.
- If it runs, it wants a cycle whose ladder is expendable, not a cycle about to land. Re-describing
  pushed commits, renaming a bookmark, and force-publishing just before Land was judged the wrong
  risk for a confirmation.

### push checks the description's widths

(wink + agent, 2026-10-19) `vc-x1 push` takes `--title` and `--body` as given, so a description
that skipped the description review ships whatever it holds. **chore: next time starts with the
settings.local.json Todo** (`qwsqmksw`, on `main` through `vprsqqml`) carries an unwrapped body,
each paragraph one line, and a 57-character title, past the 50-character cap. It is published, an
agent-repo trailer names it, and it stays as it is.

- The proposal: `push` refuses a title over the cap and a body line over the body width, both
  from [Line widths](agent-data/prose.md#line-widths), naming the line and its width.
- A long line that reads better long, an URL or a literal report row, needs a way through, a flag
  or an allowance for lines without spaces.
- The widths live in prose.md, their one home, so the check reads them from there or the two
  copies must be kept in step.

### vc-x1 runs on Windows and macOS

(wink + agent, 2026-10-22, macOS and the hooks added 2026-10-27) vc-x1 is built and run on Linux,
and wink recalls no run on macOS (2026-10-27), so it is untested there. Weighed at the review of
the rung **feat: vc-x1 install-dev puts the dev build on the PATH**, in the cycle **feat: vc-x1
install stages, deploys, and runs builds**, when the install lists were written with `cp` and
`mv`. On Windows the binary is `vc-x1.exe`, run as `vc-x1`, and what follows from that is
unwritten.

- macOS: the build, `vc-x1 validate`, and a cycle run there first, and what fails is named here.
  We think the Unix code paths carry over, `symlink` and the install lists included.
- The hooks, landed by **feat: a hook enforces the shell rules**, were written and tested on Linux
  alone, and the set carries them to every adopter:
  - `inhibit-sleep.sh` needs `systemd-inhibit` and `setsid`, so on macOS, and on Windows outside
    WSL, it fails at every prompt, turn end, and subagent. A hook exiting other than 0 or 2 is a
    non-blocking error, so nothing is stopped, but `hooks.sh install` registers it
    unconditionally. Register it only where `systemd-inhibit` exists, or ship a `caffeinate -i`
    form for macOS.
  - `bash-guard.sh`, `bash-allow.sh`, and `hooks.sh` need `bash` and `jq`. We think they run on
    macOS's bash 3.2 and BSD grep, and `jq` may be missing there. `hooks.sh` checks for `jq` first
    and says so plainly.
  - Native Windows: which shell Claude Code runs a hook's command with is unchecked. WSL behaves
    as Linux.
- The binaries: cargo leaves `target/release/vc-x1.exe`, so `[build] release-bin` and `dev-bin`
  name the `.exe`, or vc-x1 adds `std::env::consts::EXE_SUFFIX` itself, a decision.
- The `-dev` name goes before the extension, `vc-x1-dev.exe`. `dest_name` in
  `src/install_cmd.rs` appends it to the whole file name, `vc-x1.exe-dev`, which Windows will not
  run.
- The built-in copy: a running `.exe` cannot be replaced in place, even by a rename over it, so
  the copy renames the running one aside and moves the new one in.
- The install lists: `cp` and `mv` exist on Windows only where something installed them, Git for
  Windows or MSYS2, and `copy` and `move` are `cmd.exe` builtins, not programs a list can run. A
  portable form, a `{cp}` placeholder, would be additive, since an unknown placeholder is an error
  today, and it resolves to a real program, perhaps vc-x1's own copy.
- The code: `symlink` is `#[cfg(unix)]`, and `install_cmd`'s tests use `std::os::unix`
  unconditionally, so the crate's tests do not build on Windows.

### vc-x1 config and init write a simple config

(wink + agent, 2026-10-22) `vc-x1 config work` names the workspace's file and then prints the
schema, every key commented at its default or example, so it never shows what the file says, and
its form is the old TOML carrier's, `#` lines under bare `[table]` headers, which a `.vc-config.md`
cannot take without a fence around it. Each key is six lines, its doc, `used by`, `default`, its
reference url, the line itself, and a blank, 187 lines at 0.85.7-6, most of them `default:
(none)` and urls. `vc-x1 init` writes `[repos]` and `[remote]` and only the keys with a default,
commented, so a new workspace has no `[validate]`, `[build]`, or `[install]` to start from.
Found at the review of the rung **feat: vc-x1 install-dev puts the dev build on the PATH**, in
the cycle **feat: vc-x1 install stages, deploys, and runs builds**.

- The simple form is iiac-perf's `.vc-config.md`: a short intro, then per table one line of prose
  saying what it is for and a `toml` fence holding its values, no per-key bullets, defaults lines,
  or urls. The documentation stays in `vc-config.md`, where the schema keeps it.
- `vc-x1 config work` prints the workspace's config in effect in that form: the tables and the
  values the file sets, a key at its default marked so, and a key a command needs but the file
  lacks named with the command, `build.release` needed by `build`.
- `vc-x1 config --model` prints every table in the same form with its default or example, for
  copying from. `vc-config-model.md` is the same text, so its generator, `#[cfg(test)] mod model`
  in `src/config_md.rs` today, ships with the binary.
- `--toml` prints either in pure TOML, for a `.vc-config.toml`: the same tables and values, each
  table's line of prose as a `#` comment above it.
- `vc-x1 init` writes the simple form, from the same renderer, with `[repos]` and `[remote]` active
  and the tables it cannot fill, `[validate]`, `[build]`, and `[install]` among them, shown with
  their examples to edit. Whether those are commented or left out with a pointer to `config
  --model` is a decision, since a commented table in a fence reads as configuration.
- The current output, the six lines per key, goes. `config --validate` is unchanged.

### Cycles in a shared repo, by fork and pull request

(wink + agent, 2026-10-26) The cycle assumes its author lands on the trunk and is the one writer
of the files every cycle edits. In a shared repo, work is pushed to a fork and reaches upstream's
`main` by a pull request a maintainer merges, so neither holds. Raised while opening **feat: vc-x1
land**.

- Land splits in two: the handoff, the bookmark pushed to the fork and the pull request opened,
  and the cleanup after the merge, `main` synced from upstream, the bookmark deleted locally and on
  the fork, and the install.
- The project allows merge commits only. GitHub's merge commit is the trapezoid, upstream `main`
  its first parent and the ladder its second, the commits untouched so every `ochid:` trailer
  holds, and it may serve as the closing. Squash merging discards the change ids, which the rules
  forbid, and we think rebase merging drops jj's change-id header, leaving the trailers dangling.
- The trunk takes a remote as well as a name, a key such as `[cycle] trunk-remote = "upstream"`,
  read by sync and by `land`'s at-origin check, since `main` follows upstream and the work goes to
  `origin`.
- The files every cycle edits, the version in `Cargo.toml`, `TODO.md`, and `zTOC.md`, conflict
  between any two pull requests. The version is set at release or merge, the cycle's record lives in the pull request or the contributor's agent-repo, and `TODO.md` is
  the maintainer's, changed by proposals.
- The agent-repo stays each contributor's own, never in the pull request, so a trailer in upstream
  may point where a reader cannot follow, and the pull request's record stands alone.
- lookup's half of this is in `## Waiting`: **lookup matches a line to its write by content**.

### feat: vc-x1 repairs and reshapes without jj

(wink + agent, 2026-10-23) Cut from **feat: vc-x1 closing and land** at its closing rung's review,
the ladder having grown to sixteen rungs: that cycle keeps the path from opening to Land with no
`jj` typed, and the repairs and alternative paths it planned are this cycle, each a step the
agent-files still do with raw `jj`. Each was a rung there, named and with its intent, and its
deliberation moved here whole.

- **feat: commit --closing takes a shape, from the flag or the config**: Taken by **vc-x1's cycle
  flow is in good shape**, `--trapezoid <T>` or linear without it. A project default and converting
  a draft closing between the shapes remain here.
- **feat: the closing can be taken back**: A closing made without `--land` and found wrong is undone
  by hand in two repos, so one invocation takes it back, the work side by its operation and the
  agent side's content moved back into `@`.
  - Done by hand in **feat: vc-x1 delete removes a workspace** (2026-11-23), for a rung wink asked
    for at the closing's review: `jj new <rung before>`, `jj abandon <work closing>`, the cycle's
    bookmark made again on the rung before, which the abandon had deleted, and `jj squash --from
    <agent closing> --into @` in the agent-repo, then `jj describe -r @ -m ""` for the description
    the fold carried. The closing's record, finalized, is re-applied from the abandoned commit by
    its id. In a dual workspace this is the only way to put a rung before a closing that stands,
    the agent-repo being linear.
- **feat: vc-x1 reshapes a draft bookmark**: Reshaping a cycle's bookmark while it is a draft is an
  amend and a force-push typed by hand, so `vc-x1` does both, refusing a bookmark already landed or
  one another branch is stacked on.
- **feat: vc-x1 reparent edits a commit's parents**: A commit's parents are edited by `merge`, which
  only adds, and by a raw `jj rebase -r` to remove or replace one, so `vc-x1 reparent --target
  <REV>` takes `--add`, `--remove`, or `--set`, on any committed node, its description, change id,
  and trailer kept.
- **feat: vc-x1 re-describes a pair and keeps its trailers**: A coordinated re-describe, as a
  single-step cycle turning multi-step needs, is a `jj describe` in each repo that must keep the
  `ochid:` trailer, so `vc-x1` re-describes both commits of a pair at once and keeps their trailers.
- **feat: vc-x1 runs a local ladder**: A local ladder is `jj commit` for each intermediate and a
  hand collapse into the rung, so `vc-x1` makes the intermediates and collapses them, validating
  each with `validate --fast`.
- **feat: vc-x1 sets a rung's edits aside**: A rung inserted while the working copy holds the next
  rung's edits sets them aside as a patch by hand and restores them after its push, so `vc-x1` sets
  them aside and brings them back.

#### Deliberation carried over

- The closing's shape, trapezoid or linear, wink's calls (2026-10-23): for those who prefer a
  straight history, a linear closing is a plain commit on the ladder, and `--land` fast-forwards
  `REV` to it, the agent-files' keep separate under a clearer name.
  - `--shape <trapezoid|linear>` chooses it, one valued flag rather than `--linear` and
    `--trapezoid`, which could both be given, or abbreviations such as `--clse-lin`, which read as
    typos. The flag's word and the config key's are the same.
  - `[cycle] closing-shape`, `"trapezoid"` or `"linear"`, is the project's default, a preference
    that belongs in the committed `.vc-config.md` with `[validate]` and `[build]`, since adopters
    choose differently. Absent, it is trapezoid, so an adopter who sets nothing sees no change.
  - The flag, then the key, then trapezoid, and `commit` prints which decided. Close-out step 5
    still has the user choose, the key only making the usual answer the default, and a stated
    preference is not the assumption about the current branch that `--closing <REV>` removed.
  - Either converts to the other while the closing is a draft, before Land, by re-parenting the
    same closing, which keeps its change id and trailer, and with the trunk unmoved its tree too,
    `REV` being in the ladder's ancestry. After Land a conversion would rewrite the trunk, so it is
    refused.
  - A linear closing cannot join a trunk that moved: the ladder would need a rebase, a rewrite of
    published commits into a tree no validation saw. `--land` already refuses a moved trunk, so
    the refusal is the whole answer, and the way out is the reshape rung's command, then a
    validation, then the closing. A rebase inside a linear closing would be the hidden multi-step
    operation the cycle removes.
  - The v0.3.1 proposal said keep separate goes, and its section **The closing is a trapezoid or
    linear, and converts** now keeps it as the linear shape and names the flag and the key, edited
    at the closing rung's review when this rung was added, so the proposal leads the flag by one
    rung.
  - Its own rung after the closing's shapes, since `--land` lands both.
- `vc-x1 reparent`, wink's call at the closing rung's review (2026-10-23): parent fix-ups get their
  own command, since `merge` is the wrong verb for removing one.
  - `--target <REV>`, any committed node, with `--add`, `--remove`, or `--set`, one jj-lib rebase
    of it onto its new parent list, its descendants rebased, the list printed before and after,
    and a failure restored from a snapshot. `merge`'s guards carry over: no cycle, no parent at or
    below the target, `--ignore-immutable` for a jj-immutable one.
  - `--remove` changes the tree: the target keeps its own diff, and what the removed parent brought
    is gone from it, so it prints what was dropped. The last parent is never removed, `--set`
    being the way to replace it, and a conflicted result is reported and left.
  - `merge` stays as the short form of `--add`, its tests and `commit --closing`'s use of its
    primitive unchanged, and may retire into `reparent` later.
- The closing's undo, the Todo's lean, for a closing made without `--land`, a flag
  or a sibling command settled at its rung. A Land's undo, after its push, waits for a real mistake.

### A tool rewrites a repo's history to the current trailers

(wink + agent, 2026-11-01) Every commit on `main` in both repos could be rewritten to the trailer
protocol of the day, from **feat: improve trailers**, and a renamed repo's stale URLs corrected
the same way. Whether to run it on `main` is decided after a trial on a clone.

- It works because a rebase or re-describe keeps a change id and changes a SHA, so `ochid:` holds and
  `ocid:` and `pcid:` are recomputed. The agent repo goes first, since its commits name work commits by
  change id alone, then the work repo oldest first, with the new agent SHAs and parents' SHAs.
- One jj-lib transaction, since a commit at a time rebases every descendant each time. Trees checked
  unchanged, a SHA map written, a dry run, and run from outside any session, the agent-repo never being
  rewound while one writes to it.
- To try on a clone first: whether a fresh clone keeps the change ids of old commits, which we think
  depends on a stored change-id header.
- What it costs on `main`: a force-push of both repos, every clone and fork broken, and every old SHA
  citation stale. Bodies can be remapped, and `notes/`, the closed records, and the transcripts cannot without
  changing trees, `notes/chores/` being frozen. It also goes against the rule that published trailers
  are never rewritten, so a run needs that rule changed.
- Committer dates are kept, since `lookup` finds an untrailered partner by them, and signatures are
  lost.
- A `lost`, `none`, or unresolvable trailer gets no `ocid:` and is left as it is, with no guessing:
  `fix-desc` proposes one agent commit for all of `0.62.0-*`'s 8-character ids, which looks wrong.
- The engine is the one a cycle's trailers are updated by, the range being what differs.

### vc-x1 moves into a virtual workspace

(wink + agent, 2026-11-17, from **feat: the project's tasks move to cargo xtask**) vc-x1's root
`Cargo.toml` is both the vc-x1 package and the workspace, a root package in Cargo's terms, so
`src/`, `tests/`, and `build.rs` sit at the top beside `xtask/`, the docs, and the agent-files. A
virtual workspace, a root `Cargo.toml` of `[workspace]` alone, would put vc-x1 in a member
directory of its own, the root holding only what is the workspace's.

- First, whether jj's annotate follows renames. `lookup` resolves a line through blame, and we
  think annotate does not follow a rename, so every moved line would blame to the move and
  `lookup` lose its history across it. That answer decides whether the move is worth its cost.
- What moves with it: `build.rs` reads `vc-config.md` and `Cargo.lock` from its own directory on
  purpose, the lock never found by a walk, so both are moved or found another way. The `[test]
  fixtures` path, the CLI tests' paths, and the `src/...` links in the README, `notes/`, and the
  agent-files change, the frozen history's staying as they are.
- The root package's keys find new homes: `default-run` becomes `[workspace.metadata.xtask]
  default-bin`, and the version-of-record `[workspace.package] version`, which `cargo xtask`
  already reads.
- A root package beside member crates is a common shape, cargo's own repository and ripgrep among
  its users, so this is tidiness, not a fix.

### xtask install works on Windows

(wink + agent, 2026-11-17, from **feat: the project's tasks move to cargo xtask**) `cargo xtask
install` copies the binary to a `.new` file and renames it over the old one, which a running copy
survives on Linux and macOS. Windows refuses to overwrite or rename over a running `.exe`, so an
install while the old binary runs fails there.

- The known way: rename the old `foo.exe` aside to `foo.exe.old`, which Windows allows of a running
  binary, move the new one in, and delete the `.old` at the next install.
- It wants a Windows machine to test it, and none is at hand.

### xtask completions for shells other than bash

(wink + agent, 2026-11-17, from **feat: the project's tasks move to cargo xtask**) `cargo xtask
completions` prints a bash function, clap's registration script calling `cargo xtask` in place of
one binary. clap's engine already answers zsh, fish, elvish, and PowerShell, so each shell wants its
own registration script and a test, and `completions` a `--shell` choosing one.

### check anchors passes on vc-x1's own tree

(wink + agent, 2026-11-18, from **feat: the project's tasks move to cargo xtask**) `vc-x1 check
anchors` fails on this workspace with 4 problems, none from that cycle, and no validation runs it,
so nothing noticed.

- `.fixtures/dr-1/TODO.md:7`, a duplicate `#todo` heading. `.fixtures/` is gitignored, a test's
  leftover, so the fix is likely that `check anchors` skips what the repo ignores, not an edit.
- `notes/design-cli/por-dual-parity-audit.md`: a duplicate `#summary` at 489, first at 295, and
  `[1]` at 1194 defined but never cited.
- `vc-config-model.md:194`: `[30]` defined but never cited.
- Once it passes, whether `[workspace.metadata.xtask] validate` runs it, so it stays passing.

## Ideas

Items not yet solid enough for `## Todo` (or surfaced during close-out / end-of-day before they are
fully formed). Triaged at the next opening: promote to `## Todo` / `notes/todo-backlog.md`, fold
into a picked-up cycle, or drop.

### Several agents work in one workspace

(wink, 2026-10-12) More than one agent session working together in one workspace. Nothing refuses
it since the session lock, `.agent-running`, was turned off 2026-10-13, and nothing makes it work
either. It could be useful where the sessions work on separate projects that share a workspace.

- A first try, the same day, two sessions in a scratch workspace with no lock: nothing either
  wrote was lost, and the record came out wrong, titles, trailers, and one failed push
  ([session-lock.md](notes/session-lock.md)).
- The sessions share one `@` and a push takes the working copy whole, so one session's edits
  land in the other's commit. We think it wants a jj workspace for each session, or a push that
  takes the paths it is given.
- Until then one session per workspace is the user's to keep, and a second agent gets a second
  clone.

### Tool-results land in the agent-repo, tmp/ for the non-durable

(wink, 2026-08-31) The harness persists oversized command output to
`<session>/tool-results/*.txt`, which resolves through the projects symlink into
`./.agent-session`, so those blobs are committed and pushed with the session record at the next
squash-push (session `07191fe5`'s is already tracked). The agent can use, or be directed to use,
repo-local `tmp/` (gitignored) by redirecting chatty commands (`cmd > tmp/<name>.log 2>&1`) when
the output does not need to be durable: both parties inspect the same file and the agent-repo's
history stays lean. Open choices: pin the redirect practice as a `custom.md` line, and whether
the agent-repo should gitignore `*/tool-results/` at the cost of transcript references dangling.

### `vc` as a code+conversation provenance tool (grander ambition)

Today `vc-x1` manages a dual repo (code + `.claude`) cross-linked by `ochid:`. The larger aim is to
*surface* that link: view history with the conversation and the code side by side, giving
provenance, the *why* of a change, not just the *what*. The dual-repo + `ochid` design is already
the substrate, and the cross-links make code<->conversation navigable, so the viewer is UI over an
already-solved data link.
- Build direction: keep resolution/assembly in `vc`, an editor-agnostic Rust engine/lib extending
  the `show` / `chid` / `desc` family ("given a commit, resolve its ochid and assemble the paired
  diff + conversation slice"), and the editor add-on is a thin presentation layer over it.
- Front-end leans a Zed add-on (Rust, preferred), maybe VSCode / other. Verify Zed's extension API
  can host a rich side-by-side panel before committing, and an editor-agnostic core hedges the bet.
- `vc-x2`? A rewrite is unwarranted: the audit's Commonality pass found the architecture sound (por
  is bolted on where an existing good pattern wasn't applied), so equalize incrementally. "vc-x2"
  only makes sense if the viewer changes the *core* architecture (an index / daemon / data model).
  Separate engine-rewrite (no) from product-reposition (open).
- Possible artifact: a top-level `notes/design-cli/vision.md` framing the direction, with the parity
  and conversion docs as sub-designs.

### Restructure the design-cli parity docs (target 0.63.0)

`por-dual-parity-audit.md` (~1200 lines) fuses a *frozen* audit (the `## 1`-`## 8` snapshot
evidence) with a *living* design (axes, decisions, matrix, gap list). The "audit" name undersells it
and the halves have different lifecycles. And `por-dual-parity.md` (the stub) overlaps on parity but
uniquely holds the `por <-> dual` conversion design.
- Split the audit doc into a frozen audit snapshot + a living design doc (names TBD, and could
  reclaim `por-dual-parity.md` for the design).
- Refocus the stub to conversion-only and rename (e.g. `por-dual-conversion.md`), and drop its
  redundant parity half.
- Repoint refs (`todo.md` `[1]` + the `por -> dual` Todo, `copying.md`, the audit's internal anchors
  + Reading guide) and validate. `chores-10/11/12` mentions are historical and stay.
- Promote the Gap-list items to anchored `#### Gap N: <title>` sub-headings so cross-cycle citations
  can deep-link a specific gap (markdown anchors headings, not list items). Trade-off: stable
  anchors, but the ordinal lives in the heading text (manual renumber on reorder), fine for a
  consumed backlog. The 3 `Gap #N` links in the `0.62.0` close-out chores narrative resolve only to
  the section until this lands.
- Deferred from the 0.62.0 close-out: close-out is bookkeeping-only, and the split is substantive,
  anchor-heavy work warranting its own cycle.

### Chores retire into a session index (post-viewer)

Once the provenance viewer ("`vc` as a code+conversation provenance tool" above) can present a
commit's session and code side by side, the hand-written chores narrative is a distillation of a
conversation the agent-repo already records verbatim, so the DRY argument that removed edit lists
from chores (git owns the mechanics) then applies to the narrative too (the session owns it). Chores
collapses to an index into the session.
- The `ochid:` trailer links a work commit to a session *commit*, and the index adds within-session
  granularity: which conversation span produced the commit, where the design argument happened. We
  think it can be generated (the transcript records when pushes happen), making it drift-proof where
  hand-written chores never were.
- What survives: the curated design layer (the refactor-20260716.md pattern). Sessions are an
  immutable journal, good as record and poor to cite into, so live design references keep pointing
  at curated docs, not per-cycle narrative sections.
- The template side already points this way: chores files are not seeded, and a new project's
  history is its own commits + agent session from day one.

### A workspace anchor, so `[repos]` is shareable

(wink, 2026-09-04) `[repos]` values resolve against the config file's own directory, which is why
the two sides' blocks must differ in every entry, and why a `.vc-config.md` copied between repos
carries values that are wrong in its new home. Define `workspace` as the offset from a config to
the workspace root and anchor `[repos] work` and `[repos] agent` to that instead, so the table is
shareable and only the one `workspace` line is per-clone. It also collapses two rules into one:
root-finding (the nearest config's `[repos] work`) and side detection (the entry resolving to its
own directory) are separate traversals over the same three values today, and four defects in
**agent-files(proposal): v0.2.2** came from prose describing that pair and confusing it.

- `workspace` must be readable with no other knowledge, since it is what tells a reader which side
  it is on, so it cannot depend on side detection. We think that means it replaces `[repos] work`
  rather than sitting beside it, keeping both being a way to keep both rules under new names.
- Ship it with a `[repos] work` fallback as a migration window, converting all three family repos
  in the same cycle, and delete the fallback in a second one. A fallback left standing makes three
  rules where there were two, which is the surface the change exists to shrink.
- The gain is not identical configs: a file has to know where it sits, so one line always differs.
  The gain is that it is one named line and the rest of the table is shared.
- Related: [Work commits link by URL](#work-commits-link-by-url). An anchored `[repos]` would let a
  trailer prefix be derived rather than the constant it is now.

## Closed

The last cycle's finished record, moved here whole by its closing commit and deleted by the next
opening ([Cycle-record](AGENTS.md#cycle-record)).

### feat: push only publishes

#### Problem

(wink + agent, 2026-11-10, rewritten 2026-11-30 and 2026-12-01) The command `vc-x1 push` does more
than send commits to the remote. Before it sends anything it changes both repos:

- In the agent-repo it commits the working copy, which holds the session's files, as the agent
  half of a pair. When that agent commit exists already, it squashes the working copy into it.
- In the work-repo it rewrites the description of `@-` to update its `ochid:` trailer.
- In the work-repo it also moves the bookmark onto `@-`, or creates the bookmark there.
- It refuses to run when the work `@` holds changes, or when `@-` has no trailer.

So what reaches the remote is not what was in the repos when the push was asked for, and the word
"push" does not tell a user what the command will change.

#### Solution

A push sends bookmarks to the remote, `origin`, from the commits they are already on, and it
changes no commit. It works on one repo or on both, chosen by `-s`, and it uses jj-lib and never
runs the `jj` program.

The words this block uses:

- Partner: the commit in the other repo that a commit's `ochid:` trailer names. A work commit's
  partner is an agent commit, and an agent commit's partner is a work commit.
- Selector: an option that says which bookmarks to push, `-b` or `-r`.
- Tracked: said of a bookmark that has been pushed or fetched, so jj knows which bookmark on the
  remote it matches.
- Up to date, ahead, behind, diverged: where a local bookmark is against the remote's, the words
  `vc-x1 sync` and Acquaint already use. A push of one that is ahead adds commits to the remote,
  and a push of one that is behind or diverged would remove commits from it.

What a push changes on this machine:

- It makes no commit and it rewrites no commit. It does not commit or squash the agent-repo's
  working copy, and it does not touch a trailer.
- It moves or creates a bookmark only when asked to, with `-b <NAME>=<REV>`. That puts the
  bookmark `<NAME>` on the commit `<REV>`, creating it when the name is new, and then pushes it.
- Neither repo has to be clean. The agent-repo never is, because Claude Code writes the session's
  last lines after the agent's last command. Those lines go into the next agent commit, or the user
  may `squash-push` after stopping the agent if they so choose.

How a user says what to push:

- With `-b <NAME>`, the bookmark of that name, sent from the commit it is on.
- With `-b <NAME>=<REV>`, the bookmark of that name, put on `<REV>` first, as above.
- The `-b` option may be repeated, and it takes a comma-separated list, so `-s w -b main,rel=abc123`
  sends `main` where it is and puts `rel` on `abc123`.
- A positional is a `-b` value, so `-s w main rel=abc123` is the same push.
- With `-r <REVSET>`, every bookmark that sits on one of those commits.
- With `-s b`, the default in a workspace, each `-b` and each `-r` may open with a repo label:
  `w#` is the work-repo and `a#` the agent-repo, and `work#` and `agent#` are the long
  spellings. One with no label is the work-repo's. When no value names the agent-repo, it sends
  its `main`, and the push says so. So `-b feat-x` sends the work-repo's `feat-x` and the
  agent-repo's `main`, `-b rel=@-` puts `rel` on the work-repo's `@-`, `-r @-` sends each
  bookmark on the work-repo's `@-`, and `-b feat-x,a#wip` sends the agent-repo's `wip` in place
  of its `main`.
  - Push adds no other bookmark. When the links need one that was not named, the push is
    refused and the message gives the command to type.
- With `-s w`, `-s a`, or `-s p` the scope says the repo, so neither option takes a label, and
  one is refused, the message giving the command without it.
- With none of them, a bare `vc-x1 push`, the command lists what could be pushed in each repo and
  asks one yes-or-no question. The option `--yes` answers it. So the rule is: push everything and
  confirm, or say what to push.
  - The question offers every tracked bookmark that is ahead. It also offers a bookmark that
    was never pushed when it is at or below the working copy, and the list says it is new on
    the remote. One "y" sends all of them.
  - The list also shows, as not offered, each bookmark that was never pushed and is somewhere
    else, and each that is behind or diverged. Those are sent only when named with `-b`.
  - When there is nothing to offer, it says so and exits with success.
  - When there is no terminal to ask on and no `--yes`, it prints the list and fails, naming `-b`,
    and sends nothing.

What a push checks before it sends:

- Each commit going out has a description and no conflict. The `jj git push` command makes these
  checks itself, and jj-lib leaves them to its caller, so we make them.
- A bookmark named by the user that is ahead, or not yet on the remote, is pushed. One that is
  up to date is reported as such. One that is behind or diverged is asked about first, and
  `--yes` answers.
- A push of both repos, `-s b`, checks the links between them. Each work commit going out must
  name, in its `ochid:` trailer, agent commits that are on the remote already or are going out in
  this same push. Otherwise the push is refused, and nothing is sent.
  - When the agent commit does not exist yet, the message names `commit -s a --covers`.
  - When it exists on a bookmark this push does not send, the message names that bookmark and
    gives the command that sends it too, `vc-x1 push -b w#feat-x,a#main` for one.
  - The check names no bookmark of its own, `main` included.

What changes outside the `push` command:

- One new Rust function, `push_bookmarks` in `src/push.rs`, implements the push. The command
  `vc-x1 push` reads its options, calls that function, and does nothing else.
- Every other command that pushes calls the same function. The commands `cycle push` and
  `squash-push`, and the `--push` option of `commit`, `rung commit`, `cycle plan commit`, `cycle
  close`, and `cycle land`, each do their own work first, put their bookmarks in place, and then
  call it.
- The `commit` command moves a bookmark onto the new commit it makes, whether or not it pushes,
  and the same way in both repos. This holds for `commit -s w`, `-s a`, and `-s b`.
  - In each repo it moves the nearest bookmark below the new commit, found by walking down
    through its parents. In the agent-repo that is `main`, unless the user made another above it.
  - It refuses, in either repo, when it finds no bookmark, or several on the same commit. The
    options `--bookmark <NAME>` and `--no-advance` answer it, as they do today in the work-repo.
  - The cycle's commands do not guess. A `rung commit` names the cycle's bookmark in the
    work-repo, as it does today, and names `main` in the agent-repo, since the cycle protocol
    keeps the agent-repo's history on `main`.
  - An example: the cycle's bookmark is on commit B, and `commit -s w` makes commit C on top of
    B. Afterward the bookmark is on C.
  - So when a push comes later, each bookmark is already on the newest commit, and the pair's
    links need nothing moved.
- The agent-files are updated to match. At rest's "clean" comes to mean the work `@` alone, and
  the text that says push squashes the agent's working copy is removed.

What the cycle built beside the push, each from a hand test of wink's on the way, the rungs
holding the detail:

- Completion of every argument that takes a bookmark, a repo label read first, a new name from
  the existing ones, the `<REV>` after an `=`, and `NAME@origin` once an `@` is typed, by
  `src/complete.rs`, and in bash for the whole word, `=` and `@` included, by vc-x1's own bash
  registration with nothing changed for other commands.
- A push's standing tells behind from diverged, with the commits a forced push would drop, and a
  move that is not forward is asked about once.
- `bookmark rename OLD NEW --push` finishes a rename made locally, and `bookmark delete
  NAME@origin --push` deletes on `origin` alone.
- A commit body is given as `--body` paragraphs and wrapped at 75 columns by every command that
  takes one, and `rung commit` adds the pointer to the rung's record. The seven rungs' bodies sent
  unwrapped were re-wrapped in both repos, a bend of two rules by wink's word for those commits.

#### Acceptance check

Each of these is run with the dev build, and all five pass:

- The test **push_changes_no_commit** passes. It puts changes in the work `@` and in the agent
  `@`, runs `push -s b -b w#<name>,a#main`, and then checks three things. Every local bookmark, and `@-` in
  both repos, is on the commit id it had before. Each `@` has the change id it had before and
  still holds its changes. Only the bookmarks on the remote moved.
- The script `scripts/cycle-rehearsal.sh` passes, so every command that pushes still sends what
  it sent before.
- The help, `vc-x1-dev push -h`, shows `-b <BOOKMARK>` and `-r <REVSET>`, and its text for `-b`
  gives the forms `<NAME>`, `<NAME>=<REV>`, and the labels `w#` and `a#`, which the text for `-r`
  gives too. A `-b` with `=<REV>` is
  the only form that moves or creates a bookmark.
- A bare `vc-x1-dev push -s b --dry-run`, run when a rung is committed and not yet pushed, lists
  the cycle's bookmark and the agent-repo's `main` as offered, and sends nothing.
- This cycle's own rungs, from **feat: push sends bookmarks and changes no commit** on, are
  draft-pushed by `vc-x1-dev`, and after each one the agent `@` still holds the session's last
  lines, not squashed away.

Result, at the closing, 2026-12-02, with the dev build `0.85.38`: all five pass. The test passes,
the rehearsal's 90 checks pass, `push -h` gives every form and both labels for `-b` and `-r`, a
bare `push -s b --dry-run` after an opening committed and not pushed offers the cycle's bookmark,
new on origin, and the agent `main`, ahead by one, and sends nothing, and the agent `@` holds the
session's lines after the last draft push. The first run of the third item failed, `w#` named in
the long help alone, and the rung **fix: push's -b and -r help name w#** fixed it before the
closing.

#### Deliberation

The decisions made, each with its reasons.

- The commands that push are changed before push itself is.
  - Six callers depend on push to put bookmarks in place for them, among them `commit --push`,
    `cycle push`, and `cycle land --push`. The one move none of them made for itself was setting
    the agent-repo's `main` on the partner.
  - So the first work rung makes each caller set its own bookmarks. While push still sets them
    too, the second setting does nothing, and every rung in between passes validation.
- The command keeps its name, `vc-x1 push`. We weighed `repo push` and `bookmark push`.
  - A push will send more than bookmarks. A tag made at a Land is already asked for. So
    `bookmark push` is too narrow a name.
  - The `repo` commands act on a workspace as a directory, to rename or delete it, so a push
    does not belong among them.
  - The name matches `jj git push`, so a jj user finds the command where they expect it. Its
    options differ in places, each recorded below.
  - Our rule that a required argument is a positional asks for none here, because no selector is
    required.
- With `-s b`, each `-b` and each `-r` must specify the repo.
  - The plan's first form had the agent-repo always push `main`, whatever was named. That was a
    special case no other command has.
  - The rung **feat: push says what to send, or lists and asks** looked each `-b` up in every
    repo of the scope. Two things came of it. A `push -b bm1=@-` made `bm1` in both repos, `@-`
    being a commit in each, and nobody wants a new bookmark in the agent-repo in the general
    case. A `push -b feat-x` sent nothing of the agent-repo, which has no `feat-x`, so the check
    of the links refused it until the user typed `-b feat-x,main`.
  - We weighed three rules to mend it: a name is looked up in each repo, a name to be made is
    made in the work-repo alone, and the agent-repo's bookmark is added when the links need it.
    Each was reasonable and together they were hard to predict.
  - We weighed one rule in their place: with `-s b`, what is named is the work-repo's, and the
    agent-repo sends what those commits need. It is simpler, and it makes `-s b` mean something
    it means in no other command.
  - We weighed two options, `--work-bookmark` and `--agent-bookmark`. They leave open what a
    plain `--bookmark` means under `-s b`.
  - So the repo is written with the name as a repo label, `w#<NAME>` or `a#<NAME>`. Nothing is
    looked up in a repo the user did not mean, and nothing is made there.
  - The label's words are the ones `-s` accepts, `w` or `work` and `a` or `agent`.
  - Under `-s b` a value with no label is the work-repo's, and the agent-repo sends its `main`
    when no value names it. The label was first required on every value, and wink's first try
    of it, `push --bookmark feat-abc` refused and `--bookmark w#feat-abc,a#main` sent, showed
    the cost: the agent side is `main` nearly always, and every cycle command already names it
    so. The push prints `a#main, the agent-repo's default`, so what it adds is seen.
  - Push adds no other bookmark. When the links need one that was not named, `a#wip` named in
    place of `main` for one, the push is refused and the message gives the whole command to
    type.
  - The default is the fixed `main`. A default per side in `.vc-config.md` is the Todo entry
    **feat: a bookmark is named per side**'s.
  - A `-r <REVSET>` says its side too. We weighed leaving it alone, since it only selects
    bookmarks that exist and makes none, and a revset such as `@-` names a commit in each repo.
    One rule for both options is easier to hold than a rule for one of them.
  - The scope decides whether a label is taken: under `-s b` it may open a value, and under
    `-s w`, `-s a`, or `-s p` it is refused, since the scope names the repo.
  - The mark was first a colon, which git refuses in a bookmark's name, but a revset has colons
    of its own: `w::@` read two ways, the label `w:` or the range from a bookmark `w`, and the
    code needed a rule to tell them apart. We weighed dropping the label from `-r` and having `-r`
    refuse `-s b`, which made a push the one command where `-s b` and `-r` do not go together.
  - The mark is `#`. jj's revset grammar refuses it outside quotes, so no revset opens with a
    label, and `w#w::@` and `w#::@` need no rule. Of the others weighed, `-` and `_` are a
    name's own characters and `w-` is a revset, the parent of `w`, and jj reads `*` in a name too.
  - git allows `#` in a bookmark's name, so under `-s w` a bookmark named `w#x` cannot be named
    by `-b`, a cost too rare to weigh.
  - The mark is fixed, not a `.vc-config.md` setting. vc-x1 links jj-lib, so only a vc-x1
    release brings a new revset grammar, and the test **no_revset_opens_with_a_repo_label**
    fails that release's validation when `#` gains a meaning. A setting would let a command
    written in one workspace fail in another.
  - The cost is that each repo's `@-` takes two options, `-r @- -r a#@-`. A `-r` takes no
    comma-separated list, since a revset may hold a comma.
  - This is the push half of the Todo entry **feat: a bookmark is named per side**. That entry
    keeps `commit --bookmark` and the defaults in `.vc-config.md`.
- A bare push lists and asks.
  - The plan's first form copied the default of `jj git push`: send the one bookmark found
    among the working copy and its ancestors, and refuse when there is more than one.
  - Two repos hold more bookmarks than a rule can guess among. The work-repo has `main`, the
    cycle's bookmark, and perhaps a release's. The agent-repo has `main` and whatever the user
    made. Showing the list and asking guesses nothing.
  - When a cycle has been landed locally, both its bookmark and `main` are ahead. The list shows
    them as two lines, so the user sees that "y" publishes the Land. The first form refused here.
  - Not every bookmark is offered, as the `--all` option of `jj git push` would. Code set aside
    is kept on a local bookmark that was never pushed, and one "y" must not publish it.
  - The plan's earlier form offered tracked bookmarks alone, the `--tracked` option of `jj git
    push`. That refused the most ordinary first step, a bookmark made for a cycle and pushed, so
    it changed.
  - What tells a cycle's new bookmark from code set aside is where it is. A cycle's is on the
    commits being worked on, at or below the working copy. Code set aside was parked and left,
    so it is not below the working copy.
  - So a bookmark never pushed is offered when it is at or below the working copy, and the list
    says it is new on the remote. One that is elsewhere is listed as not offered, so nothing is
    hidden.
  - The cost is that a marker the user puts on the commits being worked on is offered as a new
    name. It is shown before the question, and the default answer is no.
  - We weighed offering a new name only when it sends no commit. That answers a bookmark made
    on a clean repo and nothing more, and the first push of a cycle that has commits would
    still need its name typed.
  - A bookmark that is behind or diverged is never offered. So a bare push can never remove
    commits from the remote.
  - The list is built for every repo of the scope, and a push of both repos checks its links, before
    the one question is asked.
  - The list also says how many commits sit between the working copy and the
    nearest bookmark below it. No bookmark is on them, so nothing in the list can send them.
  - An agent says what it pushes, with `-b` or with a command's `--push`. An agent that ran a
    bare push with `--yes` would be answering a list the user never saw. An agent shows the list
    with `--dry-run`.
- "Nothing local changes", the plan's first wording, was wrong in two ways.
  - A `-b <NAME>=<REV>` moves or creates a bookmark.
  - Every jj command first records the working copy's files as a commit, which jj calls a
    snapshot. A push does too, so after a push `@` may be a new commit id for the same change. We
    keep the snapshot, because without it a push of a bookmark on the working copy could send stale
    content. The acceptance test therefore compares `@` by change id, not commit id.
  - The claim is now "a push makes no commit and rewrites none".
- A bookmark is moved or created only by `-b <NAME>=<REV>`, and `-r` stays a selector (wink,
  2026-12-01).
  - Naming a commit and pushing it is a common thing to want. Today's push does it as a side
    effect of `--bookmark`, creating the name or moving it onto `@-`.
  - The rule is one sentence: a name alone is sent from where it is, and a name with `=<REV>` is
    put there first. The part that changes something is visible in what was typed.
  - Inside, `=<REV>` is two steps: the function the `bookmark` commands use, and then
    `push_bookmarks`. So `push_bookmarks` itself never moves a bookmark.
  - When `<NAME>` is not in use, it is created on `<REV>`.
  - When `<NAME>` is in use, it is moved to `<REV>`. A move forward needs no question. A move
    that leaves the bookmark behind or diverged is asked about together with its push, in one
    question, and `--yes` answers. When the answer is no, nothing moves and nothing is sent.
  - The plan's earlier form was `--named <NAME>=<REV>`, an option of `jj git push`. There it only
    creates, and a name in use is refused. Ours also moves, and jj's spelling on a different
    behavior invites a wrong assumption, so we use our own.
  - It departs from `jj git push`, where `-b` only selects. What jj does is information to us and
    not a requirement.
  - We weighed `-b <NAME> -r <REV>` for the same act. An option that means two different things
    depending on what else is typed is easy to misread.
  - A `-r` that names a commit with no bookmark on it is refused, and the message names
    `-b <NAME>=<REV>`.
  - The `<REV>` is looked up in the one repo the bookmark is in, which the scope says, or with
    `-s b` the side written before the name.
  - A bookmark with `=` in its name cannot be named by `-b`. We accept that.
  - The option `commit --bookmark` shares the grammar and refuses `=<REV>`, saying that a commit
    moves the bookmark onto the commit it makes.
  - Left out for now are these options of `jj git push`: `-c`, `--all`, `--tracked`,
    `--deleted`, and the `--allow-*` family. Each can be added when a case asks for it.
  - Tags are left to the work on the tag a Land makes. The letter `-t` is kept free for it.
- One Rust function does the sending, `push_bookmarks`, and the check of a pair's links is
  outside it.
  - It is named for what it sends. A push sends no commit on its own: it puts a name on a commit
    at the remote, and the commits needed travel with it.
  - We weighed `publish`. In `AGENTS.md > ## Terminology` that word means the Land's push of the
    target, and this function makes draft pushes too.
  - We weighed `push_refs`, a ref being git's word for any name on a commit. It promises tags,
    which the function cannot send yet. The tag work adds a `push_tags` or renames this one.
  - The function holds the checks on each commit, the comparison with the remote, the question
    about a move that is not forward, and the call to jj-lib. Today `squash-push` and several
    other commands each call jj-lib themselves, each with its own way of detecting such a move.
  - So `--push` means the same thing on every command: do this command's work, then call the
    function.
  - The check of a pair's links is in the push of both repos, since a push of one repo has no
    links to check.
  - It reads every commit going out, not only the newest. A `rung commit -s w` writes the change
    id of the agent-repo's working copy into its trailer. A later `commit -s a --covers` commits
    that working copy under the same change id. So work commits covered that way pass, and work
    commits with no agent commit are refused before anything is sent.
  - This check replaces two things push does today to make the links hold: rewriting the
    trailer, and committing the agent-repo's working copy as the partner.
- The `commit` command treats the two repos the same way: it moves the
  nearest bookmark onto the commit it makes, pushed or not.
  - Before this cycle the repos differed twice. The agent-repo's bookmark moved only with
    `--push`, and it was `main` by name where the work-repo's was the nearest.
  - The first difference breaks a push made later. After several `rung commit -s w`, then
    `commit -s a --covers` without `--push`, the agent-repo's bookmark is still below the new
    agent commit. A push of both repos would be refused, and its message would name the command
    just run.
  - The second difference is a special case, and this cycle already removed one like it, the
    agent-repo always pushing `main` whatever was named. The rung **refactor: a stage places
    bookmarks before a push** wrote `main` by name into `set_agent_main`, and the next rung
    changes it to the nearest.
  - The cost is the one the work-repo has today. A bookmark the user makes above `main` in the
    agent-repo is the nearest, so a plain `commit` moves it and leaves `main` behind. The answer
    is the same too, `--bookmark <NAME>` or `--no-advance`.
  - With `-s b`, `--bookmark <NAME>` names the work-repo's bookmark, as it does today, and the
    agent-repo's is the nearest. With `-s a` it names the agent-repo's.
  - The names belong to the cycle's commands, in both repos: the cycle's bookmark in the
    work-repo and `main` in the agent-repo. So a marker the user makes in the agent-repo does not
    disturb a cycle.
  - The check of a pair's links names no bookmark for the same reason. What it requires is that
    the agent commits a work commit names are on the remote, or going out in the same push.
  - We weighed naming both in one option, `--bookmark work#xxx,agent#yyy`, with a default for
    each side in `.vc-config.md`. It is left to the Todo entry **feat: a
    bookmark is named per side**, since it is `commit`'s option and a new config key, and this
    cycle is about `push`.
  - Three commands still say `main` for the agent-repo by name: a Land, `squash-push`, and
    `sync`. They are outside this cycle. That Todo entry moves the name into `.vc-config.md`,
    where each of them, and `rung commit`, reads it.
  - Until then the name stays in one constant in `src/pair.rs`, so the later change is made in
    one place.
  - All of this is made in **feat: push sends bookmarks and changes no commit**, where the check
    of a pair's links is written.
- A move that is not forward is asked about, which is today's rule for a forced push and not a
  new one.
  - Today the code knows one case, "the remote's commit is not an ancestor of ours". The cycle
    tells behind and diverged apart, and the question says which it is and how many commits the
    remote would lose.
  - A draft push made by a cycle's command still asks, and a Land's push still refuses.
  - No bookmark is treated specially, `main` included, because a cycle's target is stored
    nowhere.
  - We think jj-lib's push only succeeds when the remote is where we last saw it, so a backward
    push cannot remove commits that nobody here has fetched. A test confirms it.
- The option's value says how many commits it takes: `<REV>` exactly one, `<REVSET>` any number.
  - Both are written in jj's one revision language, and the only difference is the count. A
    revset is any set of commits: none, one, a run such as `main..@-`, or several that are apart,
    such as `abc | xyz`.
  - Push's `-r` selects the bookmarks on several commits, so it is `-r <REVSET>`. The `=<REV>`
    of `-b` puts one bookmark on one commit, so it is a `<REV>`.
  - Neither word is defined anywhere in the repo. The docs rung defines both in
    `agent-data/jj.md > jj basics`. Each definition is a line that opens with the term and a
    colon, the form `AGENTS.md > ## Terminology` uses, so `rg '^REVSET:'` finds it.
  - The docs rung also rewrites the help of `commit --covers`, the one place `<REVSET>` is used
    today. It is hard to read, and the refusal of a push of both repos sends a reader to it.
  - The general rule, that every term is defined once in that form, is left to the Todo entry
    **agent-files(proposal): a term is defined once, at a line's start**, because it calls for a
    search of all the terms not yet defined.
- Smaller decisions:
  - Renaming `squash-push` to `squash --push` is left to the Todo entry **A hyphenated
    subcommand becomes a command and a flag**. In this cycle `squash-push` only changes to call
    `push_bookmarks`.
  - The `--step` option stays. It pauses between the work-repo's push and the agent-repo's.
  - The original Todo entry asked for a measurement of whether the agent should publish by
    `push` or by `squash-push`. It is dropped, because the question was about what push squashes,
    and push no longer squashes anything.
  - The agent-files change takes the local draft's next suffix, `v0.3.1-23`, in the docs rung,
    with the matching line in `CONTRIBUTING.md`, as earlier cycles did.
  - The version advances by a patch, the default, although the command's behavior changes.

#### Rungs

The rung subsections, in the ladder's order. The ladder itself is in `zTOC.md > ## Ladder`.

##### feat: push only publishes opening

The cycle's first commit, carrying its plan: the bookmark, the last cycle's record deleted, and the
Todo entry moved into this block.

##### refactor: a stage places bookmarks before a push

Before this rung, a command that pushed a pair depended on push to move the agent-repo's `main`
onto the partner. After it, each such command moves `main` itself before it calls push, so push's
own move finds nothing to do. This prepares for the next rung, which removes push's move.

* The commands already moved the work bookmark themselves, so the agent-repo's `main` was the
  only move still left to push.
  - A `commit` moves the work bookmark onto the new commit. The commands `rung commit` and `cycle
    close --squash` set it on `@-`. A Land sets its target and the agent-repo's `main`.
* A pair's commit, `commit -s b` or `rung commit -s b`, now moves the agent-repo's `main` onto
  the agent commit it makes, with `--push` or without.
  - So a rung committed without a push is complete, and a push made later has nothing to move.
  - The function `set_agent_main` in `src/pair.rs` does it. It moves `main` onto a given agent
    commit, and does nothing when `main` is there already.
* The command `cycle push` moves it too, before it pushes, for a pair made before this rung.
  - It calls `place_agent_main`, also in `src/pair.rs`, which finds the partner of the work `@-`
    and passes it to `set_agent_main`.
* When the partner is not committed yet, nothing moves.
  - That is the case after `commit -s w --push`. In this rung push still commits the agent-repo's
    working copy as the partner. The next rung replaces that with the check of a pair's links.
* The order changed: the agent-repo's `main` now moves before the work-repo is pushed, and push
  used to move it after.
  - If the work-repo's push is refused, the agent-repo's `main` is left ahead of the remote on
    this machine. The next push, or the Land, finds it already in place.

##### feat: push sends bookmarks and changes no commit

Today `vc-x1 push` does four things besides sending a bookmark to the remote:

- It commits the agent-repo's working copy, the session's files, as the agent half of a pair.
- When that agent commit exists already, it squashes the working copy into it.
- It rewrites the description of the work commit to update its `ochid:` trailer.
- It moves the work bookmark onto `@-`, or creates it there.

This rung removes all four, and the refusals that protected them, such as the refusal of a work
`@` that holds changes. What is left is one function, `push_bookmarks`, that sends a bookmark
from the commit it is already on.

So that nothing is lost, the rung adds three things:

- The function checks that each commit going out has a description and no conflict.
- A push of both repos checks that each work commit going out names agent commits that are on
  the remote already, or are going out in the same push, and refuses otherwise.
- The `commit` command moves the nearest bookmark onto the agent commit it makes, with `--push`
  or without, as it does in the work-repo. Last rung's `set_agent_main`, which names `main`, is
  changed to do this, and `rung commit` passes `main` by name.

The command `squash-push`, and every command with `--push`, is changed to call `push_bookmarks`.
The options of `push` stay as they are in this rung, and the next rung changes them.

What the rung changed:

* The sending is in `src/push.rs`, in three functions.
  - The function `push_bookmarks` takes a list of bookmarks, each with its repo. It checks every
    one first, then sends each. A bookmark that is up to date is reported and skipped.
  - The function `push_pair` is a push of both repos: the check of the links, then
    `push_bookmarks` for the work bookmark and the agent bookmark, the work-repo first.
  - The function `check_links` is that check. Its message says, for each broken link, which of
    three cases it is: the agent commit is not made yet, it is on no bookmark, or it is on a
    bookmark this push does not send.
  - A work commit with no `ochid:` trailer names no agent commit, so it passes the check.
* The `push` command now only chooses the bookmark in each repo and calls those functions.
  - With no option it is the nearest bookmark at or below `@-`, in each repo.
  - With `-s b`, `--bookmark` and `-r` name the work-repo's bookmark, and the agent-repo sends
    its nearest. With `-s a` they name the agent-repo's, where `-s a -r` was refused before.
  - A `--bookmark` that names no bookmark is refused, naming `vc-x1 bookmark create`. Until the
    next rung adds `-b <NAME>=<REV>`, a push cannot make a new name.
  - The refusals of a work `@` that holds changes and of a `@-` with no trailer are gone.
* The `commit` command moves the agent-repo's bookmark as it moves the work-repo's.
  - A plain `commit -s b` or `-s a` moves the nearest bookmark at or below the agent `@`, and
    refuses when there is none or several. The `--no-advance` option moves none.
  - With `-s a`, `--bookmark <NAME>` names the agent-repo's bookmark.
  - A cycle's commands pass `main` for the agent-repo, through a new field of the commit's
    parameters. The function is now `set_agent_bookmark`, and takes the name.
* What `--push` sends follows what the commit made.
  - A `commit -s b --push` is a push of both repos.
  - A `commit -s w --push` sends the work-repo alone. Before, push committed the agent-repo's
    working copy to complete the pair.
  - A `commit -s a --push` sends the agent-repo's bookmark.
* Three commands changed with it.
  - A Land's push sends the target and the agent-repo's `main` as the Land placed them. It no
    longer squashes the agent-repo's working copy into the Land's agent commit.
  - The command `cycle push` sends both repos for a draft and for a Land, where it sent the
    work-repo alone for a bookmark not on `@-`.
  - The command `squash-push` still squashes and moves its bookmark itself, and asks about a
    forced push before the squash. Only its last step, the sending, is `push_bookmarks`, which
    is told the question was asked, so a forced push is warned of once.
  - Its parameter `at_rest` is removed. It marked a run made as a step of the old push, which
    silenced its lines, and nothing runs it that way now.
* In `src/squash.rs` the word "fold" is replaced by "squash", the enum value
  `AgentStep::Fold` now `AgentStep::Squash`, and the command's own messages with it.
  - A fold was a squash of the working copy into its parent, so the second word named nothing
    of its own. The other files still say "fold", and the Todo entry **agent-files(proposal): a
    term is defined once, at a line's start** replaces it everywhere.
* Removed with the old push: the function `jj::diff_stat`, which only the old push's final check
  used, and that final check.
* The tests of `src/push/` are rewritten, the acceptance test **push_changes_no_commit** among
  them. The script `scripts/cycle-rehearsal.sh` passes with this build, 90 checks.

##### feat: push says what to send, or lists and asks

Today `--bookmark <NAME>` names one bookmark, and `-r <REV>` names the commit to move it to. This
rung changes what the options mean:

- With `-b <NAME>`, the bookmark is pushed from the commit it is on.
- With `-b <NAME>=<REV>`, the bookmark is created on `<REV>`, or moved there, and then pushed.
- The `-b` option may be repeated, and it takes a comma-separated list.
- With `-r <REVSET>`, the bookmarks that sit on those commits are pushed. It no longer moves
  anything.
- With none of them, a bare `push` lists every tracked bookmark that is ahead, and every new one
  at or below the working copy, and asks once whether to send them. Beside them it lists the
  bookmarks it does not offer.

Each is looked up in every repo of the scope, and everything is checked before anything is sent.

What the rung changed:

* The `push` command reads `-b` and `-r` as lists, and its parameters hold them as written.
  - A `-b` value is split at its commas, and each part at its first `=`.
  - The help shows the value as `<NAME>|<NAME>=<REV>`. The plan wrote `<NAME>[=<REV>]`, which
    the argument parser cannot print, since it puts one pair of brackets round a value's name.
* What is named is looked up in each repo of the scope, by the function `select`.
  - A name or a revset that one repo lacks is said and skipped there. One that no repo has is
    refused.
  - So `push -s b -b feat-x` sends the work-repo's `feat-x` alone, the agent-repo having none.
    The check of the links then refuses it when its commits name agent commits not yet on the
    remote, and `-b feat-x,main` sends both.
* A `-b <NAME>=<REV>` is planned first and carried out last.
  - The plan says where the bookmark is, where it goes, and whether that is forward. The checks
    and the question use the commit it goes to, so they run before anything moves.
  - A move that is not forward, and a push that is forced, are asked about in one question. A
    no, or no terminal to ask at, leaves the bookmark where it was.
  - The bookmark is moved, or made, just before it is sent.
* A bare push is the function `offer`.
  - It prints, for each repo, each bookmark that is not up to date: offered, or not offered and
    why, with the `-b` to type. It also prints how many commits below the working copy are on
    no bookmark.
  - A bookmark never pushed is offered when it is at or below the working copy, its line
    saying "new on origin", and is not offered when it is elsewhere.
  - What it offers goes through the same checks as a named push, the links among them, and
    then the one question. In a dry run it lists and stops.
  - With `--yes` it sends what is offered. With no terminal and no `--yes` it fails after the
    list, and nothing is sent.
* The option `commit --bookmark` refuses a value with `=`, saying a commit moves the bookmark
  onto the commit it makes.
* The script `scripts/cycle-rehearsal.sh` changed in one line. Its draft push of a local cycle
  was a bare `push -s b`, which now asks, so it passes `--yes`, having no terminal. The push
  offers the cycle's bookmark, new on the remote, and the agent-repo's `main`. It passes with
  this build, 90 checks.

##### feat: a push of both names each bookmark's repo

After the rung before this one, two things about a push of both repos, `-s b`, are wrong.

- A `push -b bm1=@-` makes `bm1` in the agent-repo as well as the work-repo, because `@-` names
  a commit in each.
- A `push -b feat-x` sends the work-repo's `feat-x` and nothing of the agent-repo, so the check
  of the links refuses it, and its message does not say what to type.

This rung changes both:

- With `-s b`, a `-b` may open with a repo label: `w#<NAME>` or `a#<NAME>`, with `=<REV>` after
  either, and `work#` and `agent#` as the long spellings. Each `-r` does the same way,
  `w#<REVSET>` or `a#<REVSET>`. One with no label is the work-repo's.
- With `-s b`, the agent-repo sends its `main` when no value names the agent-repo, and the push
  says so.
- With `-s w`, `-s a`, or `-s p`, the scope names the repo, and a label is refused, the message
  giving the command without it.
- Push adds no other bookmark. When the links need one that was not named, the refusal gives
  the whole command, `vc-x1 push -b w#feat-x,a#wip,a#main` for one.
- The help shows `-b <BOOKMARK>` and `-r <REVSET>`, and the text of each gives its forms. The
  text of `-s` says that under `b` a value is the work-repo's, or the agent-repo's with `a#`,
  its `main` the default.
- The script `scripts/cycle-rehearsal.sh` is unchanged, since it runs a bare push.

What was built:

* The function `select` in `src/push.rs` looks each `-b` and each `-r` up in one repo.
  - A new function, `sided`, gives the repo an option means and the option's value with its
    label taken off, the scope deciding whether a label is taken, and a value with no label
    under `-s b` the work-repo's. A new function, `split_side`, reads the label from the list
    `LABELS`.
  - Under `-s b`, when no value names the agent-repo, `select` adds its `main`, the constant
    `AGENT_BOOKMARK`, and says so.
  - A name or a revset that its repo does not have is refused. Before, it was skipped in that
    repo and looked for in the other.
  - In a plain repo, `-s p`, a label is refused, since a plain repo has none.
* The function `check_links` takes the command to print when a fault names an agent bookmark
  that is not sent.
  - The `push` command passes what was typed with that bookmark added, so the refusal ends
    with a line such as `vc-x1 push -b w#feat-x,a#wip,a#main` sends 'main' too.
  - The commands that push a pair themselves, `cycle push` among them, pass none.
* The help of `-b` shows `<BOOKMARK>` and gives its forms in the text, and the help of `-r` and
  of `-s` say that under `-s b` a value is the work-repo's, or the agent-repo's with `a#`, its
  `main` the default.
* The test **a_push_of_both_names_each_bookmarks_repo** covers the refusals, a label under
  `-s w` among them, a `-b` and a `-r` with no label sending the work-repo's and the agent's
  `main`, the command the link check prints when another agent bookmark is named, a new name
  made in the work-repo alone, and a `-r` with a label.
  - The test **a_label_opens_a_name_or_a_revset** covers `split_side`, `w#w::@` among its cases.
  - The test **no_revset_opens_with_a_repo_label** asks jj-lib's revset parser that no revset
    opens with a label, the guard on the mark.
  - The test **push_por_sends_the_bookmark** refuses a label in a plain repo.
  - Three tests that pushed `main` in both repos by one name now name each side.
* The script `scripts/cycle-rehearsal.sh` passes with this build, 90 checks.

##### feat: bookmark names complete

Every argument that takes a bookmark's name completes it in the shell, through the dynamic
completion `clap_complete` already gives vc-x1, and none does today. Widened from push alone on
wink's word, after his hand test found `bookmark delete` not completing.

- One completer serves them all: `push -b` and `-r`, the `bookmark` subcommands `create`,
  `delete`, `mv`, and `rename`, `commit --bookmark`, and the target of `cycle land` and `cycle
  close`.
- A push value with no label completes the work-repo's bookmarks, and one opening with `w#` or
  `a#` completes that repo's, the label kept. After a comma in `-b`, the next name completes.
- The workspace is found from the current directory, since a completion runs before the options
  are parsed. On any error nothing is offered.

What was built:

* A new module, `src/complete.rs`, holds two completers, and its module doc is the map of where
  vc-x1's completion comes from: clap from the arguments' definitions for subcommands, flags,
  fixed values, and paths, this module for computed values, and `run_cmd::forward_completion`
  for `run`'s words. An attribute stays on its argument, and a second kind of completer makes the
  module a directory, a file per kind.
* The two completers:
  - `bookmark_names` offers the local bookmarks that open with what was typed: the work-repo's
    of the workspace the current directory is in, from either repo or a directory below, or a
    plain repo's.
  - `labeled_bookmark_names`, for `push -b` and `-r`, reads a repo label first with `push`'s own
    `split_side`, offers the repo it names, and keeps the label on each name.
  - A directory in no repo, or a repo that cannot be read, offers nothing.
* Each argument that takes an existing bookmark adds one: `push -b` and `-r`, `bookmark delete`,
  `move`'s name and target, `rename`'s old name, `create`'s revision, `commit --bookmark`, and the
  target of `cycle close` and `cycle land`. A new name, `create`'s and `rename`'s, completes
  nothing.
* `clap_complete` splits a `-b` list at its commas itself, so `-b wb-one,a#ab` completes to
  `wb-one,a#ab-one`.
* The README's **Shell completion** says what completes and from which repo.
* The test **bookmark_names_are_the_repos_a_label_names** covers the completers, and
  **bookmark_arguments_complete** in `tests/cli_complete.rs` asks the binary as the shell does,
  for each argument.

##### feat: push asks before a move that is not forward

Today the code detects a forced push as one case: the remote's commit is not an ancestor of the
local one. This rung tells the four cases apart, ahead, up to date, behind, and diverged:

- A bookmark that is up to date is reported, and the command exits with success.
- A bookmark that is behind or diverged is asked about by name, and the question says how many
  commits the remote would lose. This applies to a bookmark named with `-b` and to a move made by
  `-b <NAME>=<REV>`.
- In a bare push's list, each bookmark that is not offered is marked as behind or as diverged.

What was built:

* The `Standing` of a bookmark in `src/push.rs` has five cases where it had four: new, up to
  date, ahead, behind, and diverged. Behind and diverged replace the one forced case, and each
  carries the count of commits the push would drop from origin's bookmark.
  - Behind: the commit sent is an ancestor of origin's. Diverged: neither is the other's.
  - The count is the commits of origin's bookmark and its ancestors that the commit sent lacks.
* The question before a push that is not a forward move says which case it is and the count, as
  `'main' has diverged from origin, and the push would drop 1 commit only main@origin holds`.
  - A move by `-b <NAME>=<REV>` that is not forward says whether it moves the bookmark back or
    sideways, and how many commits it leaves behind it.
  - The question names the bookmark and gives the reason once, as `push 'add-files-2' although
    it would move back from daaec1447484 to 27d646155d62, leaving 1 commit behind it? [y/N]`, so
    a yes is to that push. The warning that printed the same reason before it is gone.
  - A refusal, with no terminal or on a no, gives the same reason and names the repo, and a dry
    run's line gives the reason too.
* A forced push's line says how many commits it drops, and a bookmark up to date is reported and
  the push succeeds, as before.
* A bare push's list marks a bookmark it does not offer as behind origin by a count, or as
  diverged with the counts to send and only on origin.
* The test **a_bookmarks_standing_tells_behind_from_diverged** builds each case and checks the
  standing and its count, and **a_named_bookmark_up_to_date_succeeds** pushes a bookmark with
  nothing to send. The tests of a move back and of a rewritten commit check the new wording.

##### feat: completion covers new names and =<REV>

Two gaps wink's hand tests of **feat: bookmark names complete** found:

- A new name is often an existing one edited, so the arguments that take a new bookmark name
  complete the existing names too, from the same completer as the others: `bookmark rename`'s
  `NEW` and `bookmark create`'s `NAME`. A name in use is still refused by each command.
- `push -b <NAME>=<REV>` completes the `<REV>` after the `=` with the bookmark names of the repo
  the label names, the text before the `=` kept, so `w#add-files-2=ma` completes to
  `w#add-files-2=main`.
  - bash breaks words at `=` by default, so we think clap's bash script hands the parts over
    apart and nothing completes. The rung checks it in a real bash, and the README's **Shell
    completion** gives the line that fixes it, `COMP_WORDBREAKS=${COMP_WORDBREAKS//=}`, if so.

What was built:

* `bookmark rename`'s `NEW` and `bookmark create`'s `NAME` add the completer `bookmark_names`, so
  each offers the existing names.
* `labeled_bookmark_names` in `src/complete.rs` reads an `=` after the label: the `<REV>` after
  it completes from the bookmark names of the repo the label names, and what was typed before
  it, `w#new=` for one, is kept on each name.
* bash, checked in a real interactive bash through a pseudo-terminal: `push -b fe` completes,
  `push -b w#new=fe` rings the bell and completes nothing, and with `=` taken out of
  `COMP_WORDBREAKS` it completes to `w#new=feat-push-only-publishes`. So the README's **Shell
  completion** gives that line as an optional one for bash, since it changes how bash completes
  every command after an `=`, and says zsh and fish need nothing. It is no setting of vc-x1's,
  since bash's word breaks are the user's.
* The test **bookmark_names_are_the_repos_a_label_names** covers the `=` cases, and
  **bookmark_arguments_complete** adds `rename`'s and `create`'s new names and three `-b`
  values with `=`, one after a comma. The tests ask by fish's protocol, which does not break at
  `=`, so the bash check is not in the suite.

##### feat: push takes bookmarks as positionals

`push` takes its bookmarks as positionals as well as by `-b`, so `vc-x1 push add-files other` is
`vc-x1 push -b add-files,other`, as `bookmark delete NAME` takes its name.

- Each positional is a `-b` value, `[w#|a#]<NAME>[=<REV>]`, commas allowed, any number of them,
  and they join the `-b` values. They complete as `-b` does.
- The positional retired when it meant a bookmark or a revision, which read two ways. One that
  means a bookmark alone reads one way, and a revision given is refused as a `-b` one is, naming
  `-r`. `-r` stays a flag.
- The refusal of the retired positional goes, and the Todo entry **Drop the retired flags,
  subcommands, and positionals** loses push's.
- From wink, 2026-12-02.

What was built:

* `PushArgs` in `src/push.rs` takes any number of positional values, `BOOKMARK`, each a
  comma-separated list, and `PushParams` puts them before the `-b` values, so the rest of push
  sees one list and every rule of `-b` holds for them.
  - The hidden `RETIRED` positional and its refusal, `retired_refusal`, are gone. A revision given
    as a positional, `push @-`, is refused as a `-b` one is, `'@-' is a revision ..., not a
    bookmark name`, naming `-r @-`.
  - The positional completes with `labeled_bookmark_names`, as `-b` does, `=<REV>` included.
  - The help shows `[BOOKMARK]...`, and the text of `-b` says a positional is the same.
* The README's example of a retired positional is `list -s b @-` in place of `push -s b @-`.
* The test **positionals_are_bookmarks** replaces the retired positional's, and
  **bookmark_arguments_complete** adds three positional cases.

##### fix: rename and delete finish the remote half

`bookmark rename OLD NEW` without `--push` says that a published `OLD` "stays on origin under its
old name, `--push` renaming it there", but once the local rename is done, `rename OLD NEW --push`
is refused, `OLD` being no local bookmark. wink's hand test, 2026-12-02, found it, and the way
on was `bookmark delete OLD --push` and a push of `NEW`.

- A rerun finishes the job, as `bookmark delete`'s does: with `OLD` gone locally, `NEW` there, and
  `OLD` on origin, `rename OLD NEW --push` pushes `NEW` and deletes `OLD` on origin, in the order
  and with the refusals a whole rename has.
- The hint names the whole command, `vc-x1 bookmark rename OLD NEW --push`.
- `bookmark delete NAME@origin --push`, jj's name for origin's bookmark, deletes it on origin alone
  and keeps the local one, and without `--push` it is refused, deleting on origin being a push.
  Today it reads as a bookmark of that whole name and nothing is deleted, wink typing it twice at
  the hand tests. It is the form the Todo entry **feat: bookmark delete can delete on the remote
  alone** weighed first, so the entry is done by this rung and goes.

What was built:

* `rename` in `src/bookmark/rename.rs` plans each repo's rename as before, and one more case:
  `OLD` gone locally, `NEW` there, and `OLD` on origin is the local rename made already.
  - With `--push` it renames on origin alone, pushing `NEW` and then deleting `OLD` there, by a
    new function, `push_renamed`, which the whole rename now uses for its origin half too.
  - Without `--push` it is refused, naming `vc-x1 bookmark rename OLD NEW --push`.
  - The line after a local rename of a published `OLD` names the same command.
* `bookmark delete` reads `NAME@origin` as origin's `NAME` alone.
  - With `--push` it deletes on origin and keeps the local bookmark, saying a push of it would
    bring it back. When origin has no such bookmark it says so and does nothing.
  - Without `--push` it is refused, deleting on origin being a push, naming the command with
    `--push`.
* The Todo entry **feat: bookmark delete can delete on the remote alone** is gone. Its one open
  question, whether the `bookmark` commands' default of `-s w` should agree with `push`'s `-s b`,
  moved to **docs: each command's -s help names the scopes it takes**, which it named as its home.
* `bookmark delete`'s name completes with a completer of its own, `delete_bookmark_names` in
  `src/complete.rs`: with no `@` typed the local names and the names on origin alone, which
  `--push` deletes there, and once an `@` is typed `NAME@origin` for each name on origin. From
  wink, `bookmark delete add-files0@<TAB>` completing nothing.
  - bash breaks words at `@` as at `=`, and checked in a real bash it offers hostnames,
    `@localhost`, in place of asking vc-x1. With both out of `COMP_WORDBREAKS` it completes
    `main@origin`, and the README's optional bash line takes out both, saying what it costs:
    a path after `--opt=` in a command with no completion of its own, and a hostname after
    `user@`. The rung **feat: vc-x1's bash completion keeps = and @ in the word** removes the need.
* The test **a_bookmark_is_renamed_locally_and_on_origin_with_push** adds the rerun, refused
  without `--push` and finishing with it, and **the_cli_is_local_unless_push** adds `NAME@origin`,
  refused without `--push`, deleting on origin alone with it, and nothing to do the second time.
  **bookmark_names_are_the_repos_a_label_names** and **bookmark_arguments_complete** add the
  delete completer's cases.

##### feat: vc-x1's bash completion keeps = and @ in the word

bash cuts the word under the cursor at `=` and `@`, among others, before any completion runs, so
`push -b NAME=<REV>` and `bookmark delete NAME@origin` complete in bash only with both taken out of
`COMP_WORDBREAKS`, which changes every command's completion in that shell.

- vc-x1 prints its own bash registration, in place of `clap_complete`'s stock one, which rebuilds
  the word under the cursor from `COMP_LINE` and `COMP_POINT`, asks vc-x1 with it whole, and trims
  each answer back to the part after the last break character, as bash-completion's
  `__ltrim_colon_completions` does for `:`. Nothing outside vc-x1 changes.
- The README's optional `COMP_WORDBREAKS` line goes.
- A test drives a real bash through a pseudo-terminal, as the hand checks of **feat: completion
  covers new names and =<REV>** and **fix: rename and delete finish the remote half** did, skipped
  where there is no bash.
- From wink, 2026-12-02.
- A revision completes origin's bookmarks too, once an `@` is typed, as `NAME@origin`: `push`'s
  `<REV>` after an `=` and its `-r`, `bookmark create`'s `REV`, and `bookmark move`'s `TARGET`. So
  `push w#new=add-files0@<TAB>` completes, giving a bookmark left on origin alone a local one. From
  wink, 2026-12-02, added to this rung.

What was built:

* `src/complete/bash.rs`, a `Bash` of vc-x1's own, `clap_complete`'s `EnvCompleter`, which `main`
  gives `CompleteEnv` in the place of clap's, the other shells clap's still.
  - Its registration is clap's, with two variables more: the line up to the cursor,
    `${COMP_LINE:0:COMP_POINT}`, and bash's word under the cursor, `$2`, the text an answer
    replaces. A probe in a real bash found `COMP_LINE` the current command alone, after a pipe or
    a `;`, and `$2` not always the last of `COMP_WORDS`: for `b@or` it is `@or`.
  - Its answer splits the line with `shlex`, a new dependency, already in the lock through
    `clap_complete`, so the last word is whole, asks clap's engine with the words, and trims
    each candidate of what comes before bash's word. A line that does not split, an open quote,
    or a last word that does not end with bash's, gets clap's answer.
  - `run`'s completion forward removes the two variables, which describe `run`'s line and not the
    words it forwards, so the binary it asks answers from the words.
* The README's optional `COMP_WORDBREAKS` line is gone, and its text says vc-x1 completes the whole
  word.
* The register entry 4 in `clippy.toml`, the test helpers' interop checks, names the real bash test
  and its probes as `Command::new` sites.
* Tests: **the_registration_passes_the_line_and_bashs_word** checks clap's registration still holds
  the line the variables go before, and that they are the only lines added.
  **the_word_under_the_cursor_is_whole** covers `@`, `@or`, `=`, a space, a plain word, an open
  quote, and a word that is not bash's. **bash_completes_a_word_it_cuts** types into an interactive
  bash with bash's word breaks, through util-linux `script`, and finds `main@origin ` and
  `w#new=wb-one `, skipped where there is no bash or no util-linux `script`. With the registration
  made clap's again, it fails.
* A revision completes `NAME@origin` once an `@` is typed, by `revisions_in` in
  `src/complete.rs`, which `bookmark delete`'s `NAME@` shares. Two completers are new, `revisions`
  for `bookmark create`'s `REV` and `bookmark move`'s `TARGET`, and `labeled_revisions` for
  `push -r`. `push`'s names keep `labeled_bookmark_names`, a name to push being a local one, and
  the `<REV>` after its `=` is completed as a revision. The unit test, the CLI test, and the real
  bash test, with `push w#new=main@`, add the cases.
* Checked by hand in a scratch workspace, its origin a local directory, what the push does with a
  bookmark on origin alone. Deleted locally, origin's still tracked, `push w#new=lone@origin` makes
  `new` and sends it as new, and `push lone=lone@origin` makes the local `lone` again, up to date
  with origin, nothing sent. Untracked, `push lone2=lone2@origin` is refused before anything is
  made, naming jj's `jj bookmark track lone2 --remote=origin`.

##### feat: a commit body is given by paragraphs and wrapped

The bodies of seven rungs, **feat: a push of both names each bookmark's repo** through **feat:
vc-x1's bash completion keeps = and @ in the word**, and of their agent partners, went out with
each paragraph one line of 300 and more columns, where a body wraps at 75, and nothing in the
commit commands looks. wink found it 2026-12-02, the last four first and the three before them in
gitk after, and the rung is inserted here.

- A body is wrapped to 75 columns in the one place every `--body` passes through. A paragraph of
  prose with a line over 75 is re-flowed, and so is a list item, under its text. A line opening
  with `#`, an indented line not under a list item, and a code fence are left as they are, as is
  a word longer than 75 on a line of its own.
  The trailers, stamped after the body, are never touched. A body changed is said, and
  `--dry-run` shows it.
- `--body` is repeatable, each value a paragraph, joined with a blank line, so a body is typed
  without a newline in the shell. One `--body` holding newlines works as before. An escape such as
  `\n` is not read, since a body may mean one literally.
- `rung commit` writes the pointer, `See details in TODO.md:` and the rung's heading, when the body
  does not end with it, so a rung's body is its problem and its solution.
- The fourteen commits are then re-wrapped by this rung's wrap, each by `jj describe` with its
  trailers copied byte for byte, which bends **No re-describe without coordinating** and **No
  hand-written trailers**, by wink's word, 2026-12-02, for these fourteen commits alone. The change
  ids the `ochid:` trailers name are kept, the commit ids change, and the next draft push of both
  repos is forced, asked for on its own.

What was built:

* `wrap_body` and `read_bodies` in `src/desc_helpers.rs`, beside `read_body`.
  - `read_bodies` reads each `--body` value as `read_body` does, a value or an `@PATH` file,
    joins them as paragraphs, and wraps the result, saying so when the wrap changed it. One value
    is taken as given, newlines and all.
  - `wrap_body` re-flows a run of prose lines when one is over 75 columns and keeps a run within
    the width as written, so a writer's own breaks stand. A list item, `- `, `* `, `+ `, or
    `N. `, is re-flowed with its continuation indented under its text. A `#` line, an indented
    line not under an item, and a code fence and what it holds are kept.
* `--body` is repeatable on the six commands that take it: `commit`, `rung commit`, `cycle plan
  commit`, `cycle close`, `cycle land --merge`, and `squash`, each reading it through
  `read_bodies`.
* `rung commit` adds a work rung's pointer, by `with_rung_pointer` in `src/cycle.rs`, when the body
  does not end with the rung's heading. The opening keeps its own pointer, to the cycle's heading.
* The fourteen commits were re-wrapped by a script filling each long paragraph by the same greedy
  rule, checked to keep the title, the trailers, and every word in order, the last four pairs
  first and the three before them once wink found them in gitk. The work side's seven are drafts,
  and the agent side's seven are on the agent `main` that origin has, so their `jj describe` took
  `--ignore-immutable`. The change ids are kept, every pair of the cycle is within 75 columns and
  its `ochid:` resolves both ways, and both bookmarks are ahead of origin, the next draft push
  forced.
* Found beside it, and older: the work-repo has a divergent change, `vznzonllovrk`,
  **agent-files(adoption): v0.2.0** of 2026-09-04, one copy on `main`. The re-wrap did not make it.
* Tests: **a_body_wraps_its_prose_at_75** and **bodies_are_paragraphs** in `desc_helpers`, and
  **a_work_rung_is_committed_under_its_heading** gives two `--body` paragraphs and finds the pointer
  added.

##### docs: push is described as it now works

The agent-files, `README.md`, and the help still describe a push that commits, squashes, and
moves bookmarks. This rung makes them describe the push the cycle built:

- At rest's "clean" comes to mean the work `@` alone.
- A rule is added that an agent says what it pushes, and does not run a bare push with `--yes`.
- The terms `REV` and `REVSET` are defined in `agent-data/jj.md`.
- The help of `commit --covers` is rewritten to say what it covers, with an example.
- The agent-files draft takes its next suffix.

What was built:

* `AGENTS.md`: "clean" at rest is the work `@` alone, the agent `@` holding the session's tail
  until the next agent commit or the user's squash-push takes it. **Before any push** gains a
  rule, the agent names what it pushes and never answers a bare push with `--yes`, which the Rules
  index's **Approval per push** names too, and a local cycle's draft push names its bookmark.
* `agent-data/jj.md`: what `commit` and push do says a push only sends, how it is told what, that a
  rerun is safe because an up-to-date bookmark sends nothing, and that a body is paragraphs,
  wrapped. The Land's publish step is `push -s b <target>`, with no fold. **Revsets** defines a
  bookmark's name and `NAME@origin` as revisions, and `REV` and `REVSET` as vc-x1's help uses
  them.
* `agent-data/rationale.md`: the why of the new rule, and of "clean" being the work `@` alone.
* The agent-files record is `agent-files-v0.3.1-23`, and `CONTRIBUTING.md` says so.
* `push`'s long help, in `src/main.rs`, describes the push the cycle built, with examples, in place
  of the pair it published and the journal it folded. `commit --covers`' help says when it is used,
  with `commit -s a --covers 'main..@-'` for an example.
* `README.md`: the `### push` section is rewritten, its examples, how a push is told what to send,
  what it checks, and its flags. The command summary, the note on flags and positionals, and the
  `commit` and `squash` sections lose the push that committed the agent half, `commit -s a
  --covers` named in its place, and `commit`'s example gives two `--body` paragraphs.
* `squash`'s long help said a pending partner and a published partner's journal were "left for
  push", found by wink at the hand test. It now says what happens to each, as the module doc
  does, and the test **a_published_partner_is_left_as_it_is** is renamed from its `_for_push`.

##### fix: push's -b and -r help name w#

The acceptance check's third item, at the closing, found `push -h` naming `a#` for `-b` and `-r`
and not `w#`, which the long help alone gave, and `-b` not saying `<NAME>=<REV>` is the one form
that moves or makes a bookmark. wink chose a rung before the closing, 2026-12-02.

- `-b`'s help names `w#<NAME>` beside `a#<NAME>` and says `<NAME>=<REV>` is the one form that
  moves or makes a bookmark, and `-r`'s names `w#<REVSET>` beside `a#<REVSET>`.
- The help test asserts both.

What was built:

* `PushArgs` in `src/push.rs`: `-b`'s help says `<NAME>=<REV>` is the one form that moves or makes
  a bookmark and names `w#<NAME>`, saying a value is the work-repo's, beside `a#<NAME>`, and
  `-r`'s names `w#<REVSET>` beside `a#<REVSET>`.
* **the_help_shows_the_forms_and_the_sides** asserts the three phrases.

##### feat: push only publishes closing

Closing out the cycle.

What was built:

* The acceptance check, run first and passing, its result under **Acceptance check**.
* The Solution gains what the cycle built beside the push, and the record is otherwise its
  provisional form, which the rungs kept current.
* `notes/agent-files-size.md` gains this cycle's row and the column `v0.3.1-23`, 2119 lines.
* The continuation notes are reset, the acquaint's reset done here, each item acted on, kept, or
  dropped: the in-flight cycle's items are done, and what the next session checks is named.
* The version is the bare `0.85.38`.
* The long help of `rung commit`, `commit`, and `cycle close` says each `--body` is a paragraph,
  wrapped at 75, `rung commit`'s adding the pointer and an example, after wink's look at `rung
  commit -h`. `rung commit`'s text, broken mid-sentence at `-s`, is rejoined. The Todo entry
  **docs: a repeatable option's help opens by saying so** came of the same look.

# References

[50]: /notes/forks-multi-user.md
