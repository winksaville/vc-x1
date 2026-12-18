# Todo list

This file contains near term tasks with a short description and reference links to more details.
Its shape is [Todo format](agent-data/notes.md#todo-format).

The other files are listed in [zTOC.md](zTOC.md).

- [Continuation notes](#continuation-notes)
- [In Progress](#in-progress)
- [Waiting](#waiting)
- [Todo](#todo)
- [Ideas](#ideas)
- [Closed](#closed)

## Continuation notes

Where the agent was, for the agent that comes next. Ephemeral, never a record, read first at
acquaint, acted on, and reset to `_None._` by the reader.

_None._

## In Progress

A cycle's record has one home at a time, and while the cycle runs this is it. The block's shape is
the specimen in [cycle-model.md](agent-data/cycle-model.md), and the rules are in [The In Progress
block](agent-data/notes.md#the-in-progress-block).

_No cycle currently in progress._

## Waiting

Important work that cannot start yet. Each entry names what it waits on, in a form that can be
checked, and the rank it takes in `## Todo` once unblocked. Every opening checks each condition
and promotes what is met ([Opening](AGENTS.md#opening)).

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
  - Waits on: jj-lib's public API offering that query. None of 0.45.1, 0.46.0, and 0.48.0 has
    one: `rg -i 'ls.remote' src/` in the jj-lib source prints nothing, in 0.48.0 over `jj-core`
    and `jj-git-backend` too, and its git subprocess layer is `pub(crate)`. An upstream feature request, once filed or found, is named here.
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

- **iiac-perf and zc-ring-x1 adopt v0.3.4 and `xtask/`.** (wink + agent, 2026-12-14, replacing the
  entry that held the installed `vc-x1` at 0.85.47, overtaken when a later one was installed) Each
  one's `AGENTS.md` tells its agent to run `vc-x1 validate`, which the installed `vc-x1` refuses,
  naming `cargo xtask validate full`, and neither has an `xtask/`, so that task is not there either.
  Until each adopts, its agent runs the `cargo` commands its `.vc-config.md > [validate]` lists. The
  steps are the README's **Updating other repos**, and each is that repo's agent's to run.
  - Waits on: each one's `.vc-config.md` holding none of `[validate]`, `[build]`, `[install]`, and
    `[profile.*]`, and its agent-files naming no `vc-x1 validate` or `install`, as `grep` finds
    them.
  - Place when unblocked: none of its own, it unblocks **Drop the retired task commands**.

## Todo

Entries are in priority order, the first highest, and reprioritizing is moving an entry. Each is a
`###` heading, so a citation is a link to its anchor. Long-tail entries live in
[todo-backlog.md](notes/todo-backlog.md). Use the [Prose form](agent-data/prose.md#prose-form).
Deeper detail goes in a `notes/` design file (link via `[N]` ref).

### The cycles before agent-files v0.3.4 is proposed

(wink + agent, 2026-12-18) The set here is `v0.3.4`, bumped by **fix: what adopting v0.3.3 found**
and never proposed, so the next proposal is of `v0.3.4`, and the set keeps that number until then.
It is proposed once the cycles below have landed, so an adopter takes the config change and the
agent-files in one visit. Each cycle is the entry of its title, the entries following this one in
the same order. The order and the cycles may change as the work goes.

- **fix: a cycle's commits are counted from its opening commit**: first, since the long ladders
  ahead will set work aside again, and until it lands that work gets no bookmark.
- **feat: vc-x1 new REV puts the working copy on a commit**: with `rung stop --set-aside NAME`, the
  same need.
- **feat: bookmark list says each bookmark's standing and role**: added by wink (2026-12-18),
  `bookmark` having create, delete, move, and rename and no list. Small and independent, and the
  proposal's acquaint repo check can then name it.
- **Every command finds the repos from the configs, and none assumes nesting**: before the config
  work, so its non-nested fixture is there when the root search changes to find a versioned
  config. After **vc-x1-config** instead, the fixture is written once, against the final names,
  and the root search changes with no non-nested test.
- **test: xtask's validate fast is run in a real project of each kind**: before the first library,
  as the refactor's entry asks.
- **The loader library**: `md_fence`, then the config's loader, schema, conversions, and checks,
  as library packages, the part of **refactor: vc-x1 is built of library packages, md_fence
  first** this run needs and no more. No behaviour changes, so the tests as they are check it.
- **config survey**: the second cycle of **feat: config is a program of its own, and a config's
  version is in its name**, on the library, its files copied from the `config-corpus` commit. It
  makes the fixture directory of every old form, which the next cycle uses.
- **vc-x1-config**: the third, the second program and the versioned file names. The riskiest of the
  run: two binaries are installed together, so `xtask install` and `xtask copy` change, and the
  root search, `init`, and `vc-dr-apply.sh` name the rule and not one file. The second program is
  decided (wink, 2026-12-18), so the size it saves is measured for the record and gates nothing.
- **feat: agent-files names the copy a project follows**: after the config cycles, so
  `agent-files.source` is added once, in the schema's new home. Earlier is possible, the key then
  moved with the schema.
- **docs: plain English becomes a rule** and **docs: convert the doc comments to plain English**:
  after the code has moved into packages, so no comment is converted and then moved. One area is
  converted as the trial, the rule is settled from it, and the other areas follow, before the
  proposal or after it, since they change no agent-file.
- **chore(agent-files): propose v0.3.4**: last.

The loader library, `config survey`, and `vc-x1-config` are three cycles and not one ladder, so each
lands and is used before the next begins. iiac-perf and zc-ring-x1 stay as the Waiting entry
**iiac-perf and zc-ring-x1 adopt v0.3.4 and `xtask/`** has them until the proposal.

### fix: a cycle's commits are counted from its opening commit

(wink + agent, 2026-12-18) vc-x1 works out a cycle's commits as every ancestor of the cycle's
bookmark, less every ancestor of any other local bookmark. **feat: breaking config changes** fixed
one case, in its rung **fix: a bookmark on a child commit leaves the cycle's commits counted**: a
second bookmark on a descendant of the cycle's last commit. One case is left:

- Work is set aside on a child of one of the cycle's commits, with a bookmark on it, and the cycle
  then makes another commit. The set-aside commit is now no ancestor and no descendant of the
  cycle's last commit, and every earlier commit of the cycle is its ancestor, so they are removed.
  In that cycle the count fell from 11 to 1.
- The graph cannot tell that bookmark from a `main` that moved on after the cycle began. Each is on
  a commit that is no ancestor and no descendant of the cycle's last.

The fix, to design:

- Count from the cycle's opening commit, the one titled with the cycle's title and " (opening)",
  which the record names: the commits that are descendants of the opening and ancestors of the
  cycle's bookmark. No other bookmark is read.
- The cases to settle: a cycle whose opening is not yet committed, a one-off with no opening, a
  closed trapezoid, whose merge commit has the target's commits as ancestors, and a cycle retitled
  after its opening was pushed.
- Until then, work set aside during a cycle gets no bookmark before the Land, its ids in the
  continuation notes.

### feat: vc-x1 new REV puts the working copy on a commit

(wink + agent, 2026-12-18) Setting a rung's work aside, at the end of **feat: breaking config
changes**, took a raw `jj new feat-breaking-config-changes` to put an empty work `@` back on the
cycle's tip, since vc-x1 has no verb for it, and the rule makes a raw jj write a vc-x1 gap.

- `vc-x1 new REV` makes an empty working copy on REV, in the work repo, `-s` as elsewhere. The
  agent `@` is the session's and stays where it is.
- On the way: `commit -s w`, making the set-aside commit, advanced the cycle's bookmark onto it, so
  `bookmark move --allow-backwards` took it back. A commit made to set work aside moves no cycle
  bookmark, by a flag, or by `rung stop --set-aside NAME`, which commits the work `@`, bookmarks it,
  and puts an empty `@` on the cycle's tip in one step.

### feat: bookmark list says each bookmark's standing and role

(From **feat: cycle ff is the step, land the sequence**, wink, 2026-12-06.) `bookmark` makes,
moves, renames, and deletes, and has no verb to read with, so a look is `jj bookmark list` in each
repo, which says neither whether a push would add commits or be forced nor what a bookmark is to
the cycle.

- **Solution**, open: `vc-x1 bookmark list`, a line per bookmark, its name, short change id,
  standing, and commit title, an optional name or glob positional, and `--all` taking in the
  bookmarks on `origin` alone, as `bookmark delete --push` leaves to clean up.
  - **Both repos**: `-s b` lists the work-repo's and the agent-repo's, grouped by repo.
  - **Standing**: against `origin`, as `push.rs` computes it, New, UpToDate, Ahead, Behind(n), or
    Diverged(n), so whether a push adds commits or is forced is seen before it is tried.
  - **Role**: the open cycle's draft bookmark, a target holding landed work not yet published, the
    `push -s w -r <target>` case, and one on `origin` alone.
  - **The default scope**, open: most commands default to `-s b`, `SCOPE_DEFAULT`, and the
    `bookmark` verbs and `status` to `-s w`, so whether a reading verb follows `bookmark`'s or
    `b`'s is decided here, a built-in default, with the default's inconsistency in **feat: the help
    lists in alphabetical order and names each command's scopes**. A default a repo or a user
    configures is **feat: a command's defaults are configured per repo and per user**, after the
    proposal, its prototype this command's `-s`.
- **The proposal**: ranked above **agent-files(proposal): v0.3.1** at wink's word (2026-12-06), so
  the proposal's acquaint repo check names `vc-x1 bookmark list -s b` for "not up to date" and "work
  off `main`", a vc-x1 command in place of a look in each repo.
- **doctor**: **feat: vc-x1 doctor finds and converts outdated forms** finds a bookmark under an old
  slug by this list and a filter.

### Every command finds the repos from the configs, and none assumes nesting

(wink + agent, 2026-10-09) The two roots are meant to be found from a `.vc-config.*` and the paths
in it, the agent-repo sitting anywhere. The lookup already does that: the walk up takes the nearest
config's `repos.work-dir` as the work root, `repos.agent-dir` may be relative or absolute, and a
directory is the agent side when the config resolves to it. Run by hand on 2026-12-12 against a
scratch workspace `p` with its agent-repo beside it, `../p-agent` and `../p` in the two configs:
`check config`, `sync`, `rung commit`, `show`, and `cycle land --push` work, `sync` and
`check config` from the agent-repo too, and `repo rename` and `repo delete` plan the right changes,
dry runs alone. What still assumes nesting or a name:

- `symlink`, and `clone` through it, link to a directory that is not there:
  `default_bot_target` in `src/symlink.rs` keeps the last component of `repos.agent-dir`, so
  `../p-agent` is linked as `p/p-agent`, and a session there would not reach the agent-repo. First.
- `clone --name q` makes the work-repo `q` while the agent-repo's config says `../p`, so the
  agent-repo finds no work-repo. `check config` reports it from the work-repo, and from the
  agent-repo reads 0 files and reports 0 problems, which it should not.
- `init` cannot create the layout: `--agent-dir` takes one name inside the project, so a non-nested
  workspace is made by moving the agent-repo and editing both configs by hand.
- `symlink` and `validate-bot` fall back to a literal `.claude` when no config resolves, and
  `validate-anchors` skips a fixed list of directories that holds `.claude` and not what
  `repos.agent-dir` names. These overlap [The docs and the code say .claude where they mean the
  agent-repo
  directory](#the-docs-and-the-code-say-claude-where-they-mean-the-agent-repo-directory).
- No test runs the commands against a non-nested workspace, so the cycle adds a fixture with the
  agent-repo beside the work-repo and each command run from both roots, which finds what this list
  missed.
- The generated `.gitignore`, which names the agent directory inside the work-repo, is not yet read
  for the assumption.

### test: xtask's validate fast is run in a real project of each kind

(wink + agent, 2026-12-14, from **fix: validate fast runs a library's tests**) The fast level's
default holds `--lib` only where there is a library, and the test of that reads made-up
`cargo metadata` output. The real thing, a project with a library and one with a binary alone, each
given a copy of `xtask/` and run, was done once by hand.

- **Solution**: a test makes the two projects, copies `xtask/` into each by `vc-x1 xtask copy`, and
  runs `cargo xtask validate fast` there, checking which tests ran.
- It builds `xtask` in each, so it is slow and belongs in the full level alone.

### refactor: vc-x1 is built of library packages, md_fence first

(wink, 2026-12-14) The workspace gains a few library packages and `vc-x1` is the binary that uses
them, config and markdown parsing, the `jj` layer, and the commands on top for example, so what may
call what is stated rather than open.

- **Solution**, provisional: start with `src/md_fence.rs` alone, as a cycle of its own, to see what
  a split costs. `build.rs` and the binary share that file's source by `#[path]` today, and each
  would depend on the package instead.
- For it: the boundaries, `validate fast` testing `--lib` here every day, and We think faster
  rebuilds, to be measured.
- Against it: the compiler warns of no unused public code in a library, so each keeps its public
  part small.
- `xtask` uses none of them, since it is copied into other projects on its own.
- With a library here, the case without one is no longer run here, so **test: xtask's validate fast
  is run in a real project of each kind** comes first or with it.
- The direction (wink, 2026-12-14): each command is its own library package, its arguments and its
  work together, and the one `vc-x1` binary links them all, so a command is added as a package
  and one command calls another as a function, with no process spawned.
  - Not a binary per command, as `git-foo` and `cargo-foo` are: commands call each other,
    `cycle close` committing and `cycle land` syncing and pushing, and separate binaries would
    spawn for each, could stand at different versions, and would each load the repo again.
  - Under the commands, the packages that could leave the project some day know nothing of cycles
    or the config: the `jj` layer the likeliest, then the config and its markdown carrier.
  - After `md_fence`, one self-contained command, `agent-files` for one, shows what a command
    package looks like.

### feat: config is a program of its own, and a config's version is in its name

(wink + agent, 2026-12-18) **feat: breaking config changes** reads an old config in memory, with a
warning, so every `vc-x1` carries each old form, `config_renames.rs`, and the config docs and history
compiled in. An old `vc-x1` cannot read a workspace whose config a newer one changed, so two
versions cannot share a workspace.

- `vc-x1 config ...` runs `vc-x1-config`, the copy beside its own executable, never one from
  `PATH`, so the two are always one version. Both are `[[bin]]` targets of one package, installed
  together, `vc-x1-dev` running `vc-x1-config-dev`, and a missing one is refused, saying to
  reinstall.
- `vc-x1-config` holds the five verbs, the key docs and history from `vc-config.md`, and every old
  form, converted by a chain of steps, one version to the next. The window of
  **vc-x1's config compatibility**, in `agent-data/code.md`, applies to the chain alone.
- `vc-x1` reads its own form and refuses any other, naming `vc-x1 config merge` as the fix. The
  loader is a library both share, so the form is defined once, a part of
  **refactor: vc-x1 is built of library packages, md_fence first**. `init` runs `vc-x1-config
  default`.
- A config's version is in its name, `.vc-config-v<version>.md`, the text between `.vc-config-` and
  `.md`, so a prerelease, `0.87.7-9`, reads whole. The version is vc-x1's at the last change to the
  form, so a new file is rare. A plain `.vc-config.md` is the oldest.
- A `vc-x1` reads the newest file at or below its own version, so an old `vc-x1` and a new one share a
  workspace, each reading its own file. A newer file is warned of, naming the update.
- `config merge` writes the new file beside the old one, refusing one that exists, so nothing is
  overwritten and going back is deleting it. `config check` names the files it passes over, so an
  edit to the wrong one is seen, and which can go once no old `vc-x1` needs them.
- `--config PATH`, and `VC_X1_CONFIG`, name the file, its directory the workspace root, for trying a
  config before it replaces the old one, for scripts, and for tests.
- `scripts/config-corpus.sh` is replaced by `config survey DIR [--skip PATH]...`, in Rust, on the
  shared loader: it calls the loader and `config check`'s checks, reading only, so a file's form,
  side, and findings come from vc-x1's own code, not from its printed text, and a fixture directory
  of every form tests it. It is a verb of `vc-x1-config`, not a program of its own, since a third
  program is a third install for a command run a few times a year.
- The script, which works, and the record of its first run are in the local commit
  `wxymzymrxwwt`, `0cc043578c12`, a child of rung 9's commit, never pushed, set aside when **feat:
  breaking config changes** closed without them. Its bookmark, `config-corpus`, was deleted for
  that closing, since it hid the cycle's commits, and made again after the Land. The continuation
  notes in its `notes/config-corpus.md` say what it holds and how to take it up, its files copied,
  never the commit rebased.
- The order: the library first, by **refactor: vc-x1 is built of library packages, md_fence
  first**, the loader, the schema, the conversions, and the checks a crate, then `config survey` on
  it, then `vc-x1-config` and the versioned files. Each is a cycle of its own, as **The cycles
  before agent-files v0.3.4 is proposed** orders them.
- Decided (wink, 2026-12-18): the second program is made. The size it saves is measured for the
  record, the docs and history compiled in likely most of it. The root search, `vc-dr-apply.sh`,
  and the links to `.vc-config.md` name the rule instead of one file.

### feat: agent-files names the copy a project follows

(wink + agent, 2026-12-17, from **fix: agent-files diff and copy take positionals**, which made
`agent-files diff A B` and `copy SRC DST` take both directories every run.) A default for the
directory, if one is wanted again, is better as one key than as the two the rung removed,
`agent-files.diff.dir` and `.copy.dir`, which named the same thing: the copy of the set a project
takes its agent-files from. `vc-x1 init --from` names it too.

- One key, `agent-files.source`, read by `diff`, `copy`, and perhaps `init`, allowed in the user
  config and in a workspace's, the workspace's winning. Not `template` or `master-copy`: there is
  no template repository, only adopters, and the name says which one a project follows.
- Named sources, as `repo.category.<cat>` names remotes: the user config maps a name to a path,
  `agent-files.sources.rust = "~/data/prgs/rust/vc-x1"`, and a project commits the name,
  `agent-files.source = "rust"`, so the committed value is the same on every machine and each
  machine says where its copy is. A literal path still works. A leading `~` is expanded.
- Per language: a C project and a Rust project follow different sources because parts of the set
  are a language's, `code.md` and the hooks allowing `cargo`. A set split into a universal part and
  a part per language would let one source serve them all, a larger change for its own entry.
- With a source, one operand needs a rule for which side it fills. The one considered: the side
  with no default, so `diff ../x` inside a workspace compares `../x` against it, and outside one
  `diff io-uring-x1` compares the source against `io-uring-x1`.
- Which other keys belong in the user config too, a preference rather than a fact about one repo,
  is the same question: `opening.body` and `closing.body` likely, `squash-push.yes`, `version.*` as
  a generic default, and `xtask.dir`, whose example `../vc-x1` is checked.

### docs: plain English becomes a rule

(wink + agent, 2026-12-16) Prose form in `agent-data/prose.md` sets the shape of long-lived text,
an intro and then bullets, one fact per bullet, no semicolons. It says nothing about tone. Following
the shape, the agent packs clauses together with commas and leaves verbs out, so a doc comment like
`table_known`'s read "a key the file sets is under it, so the key checks speak for it, or a schema
key for this side is". The rule applies the shape and is still hard to read.

- The rule is in place as an experiment since **feat: vc-x1-template is removed**: [Plain
  English](agent-data/prose.md#plain-english) under Prose form, so the two do not pull against each
  other, scoped to file and doc comments, the text read by people new to the code, and named in the
  `AGENTS.md` Rules index beside Prose style.
- It is tried through **docs: convert the doc comments to plain English**, its definition adjusted
  by what its first area finds, and then proposed in **chore(agent-files): propose v0.3.4**.
- The Plain synopsis rule stays for conversation.
- Later cycles may widen the rule to the README, the agent-files, `TODO.md`, and commit bodies,
  each after a look at the rules that already shape it.
- First trial: the three doc comments rewritten at **feat: vc-x1-template is removed**, `table_known`,
  the unknown-table bullet of `validate_file`, and `validate_reports_unknown_tables`.

### docs: convert the doc comments to plain English

(wink + agent, 2026-12-16) Existing file and doc comments are in the packed style that **docs: plain
English becomes a rule** replaces. New text follows the rule from the day it lands, and the old text
is converted here.

- One cycle per area, so each diff stays small enough to read: `src/check/` and `src/config_*`
  first, where the most recent text is, then the rest of `src/`, `xtask/`, and `build.rs`.
- Doc-only, so a rung is reviewed by reading its diff, with no behaviour to test.
- The rewriting is mechanical enough for a subagent given the rule's definition, with wink
  reviewing each rung's diff.
- The first area is the rule's trial and comes before the rule's cycle, which settles the
  definition from it. The other areas wait for that cycle, so they follow the definition that
  landed.

### chore(agent-files): propose v0.3.4

(wink, 2026-12-16, as **agent-files(proposal): v0.3.5, adopted by the other adopters**, renumbered
and retitled 2026-12-18) The last cycle of **The cycles before agent-files v0.3.4 is proposed**: it
proposes every agent-files change made since `v0.3.3`, and each adopter takes them, its own cycle
**chore(agent-files): adopt v0.3.4**.

- What it carries from **feat: breaking config changes**: `jj.md` and `code.md` without the
  template pointers, `jj.md`'s `gitk` paragraph, the `repos.work-dir` and `repos.agent-dir` names,
  and `code.md`'s config compatibility rule. The cycles of the run add theirs, the Plain English
  rule and the versioned config's name among them.
- The number is not bumped, since `v0.3.4` was never proposed. It named the set `main` held on
  2026-12-14. We think no adopter took that one, to be checked at the opening.
- The `vc-x1` the set needs rises from 0.87.5 to the release that holds the run, so install release
  comes before the proposal is sent.
- Each adopter also updates its config, by `config check` and `config merge`, in the same visit, and
  the proposal's message carries the steps.
- Starts when the run's other cycles have landed on `main`.

### feat: a workspace is restored from its agent-repo

(wink, 2026-12-12) Someone clones an agent-repo alone, and wants the workspace. Today `sync` there
takes it for a plain repo and says it is up to date, and `check config` reads no file and finds no
problem. The work-repo is fetched and the two are put back as they were laid out.

- The agent-repo's config names the work-repo on its remote, `[remote] work-repo`, the mirror of
  `agent-repo` in the work-repo's: each config names the repo that may not be there yet. `init`
  writes it, `repo rename` keeps it current, and `check config` compares it as it does `agent-repo`.
  - The work-repo's own config holds no such key, `clone` being handed that URL.
  - An agent commit's `orepo:` holds the work-repo's URL as of that commit, so it is out of date
    after a rename. It may serve an agent-repo made before the key.
- The work-repo is cloned into the directory the agent-repo is in, then the two are moved to where
  they belong (wink, 2026-12-12). The layout is the original one, nested or side by side, never a
  choice made here.
- The two `[repos]` tables say the layout, and must agree: from the work-repo `repos.agent-dir`
  leads to the agent-repo, and from there `repos.work-dir` leads back. When they do not, nothing is
  moved, and both repos are left where they are with the two values reported.
- Side by side, `../p` and `../p-agent`: each config gives the other repo's directory name, so a
  directory cloned under another name is renamed.
- Nested, `..` and `.agent-session`: the work-repo's place is the directory above the agent-repo,
  which holds other things, so the agent-repo is what moves, into the new work-repo. No config says
  the work-repo's directory name, so it takes its name on the remote.
- What stops it, before anything is moved: a destination that exists, and an absolute path in either
  table, which says one machine's layout.
- The moves are planned and printed first, and uncommitted work in the agent-repo moves with it. The
  symlink is made last.
- Open: which command does it, `clone` given an agent-repo's URL, `sync` in a lone agent-repo, or
  both over one function. `sync` at the least says the work-repo is absent and what to run.
- With [sync clones a declared but absent
  agent-repo](#sync-clones-a-declared-but-absent-agent-repo), the other direction, and after
  [Every command finds the repos from the configs, and none assumes
  nesting](#every-command-finds-the-repos-from-the-configs-and-none-assumes-nesting).

### feat: a new Rust project's first steps are said

(wink + agent, 2026-12-12, from making hello-world dual workspaces, `t1` to `t3`.) Making one by
hand met three things nothing explained: `cargo init` refused after `vc-x1 xtask copy`, a first
`cargo xtask run` that took 3 seconds and showed 0.07, and an `xtask` in `~/.cargo/bin` that acts on
another workspace.

- The first build is seen: the alias is `cargo run --quiet --package xtask --`, so xtask and its
  dependencies build in silence. `xtask copy` ends by building xtask with cargo's output shown.
  - The alias keeps `--quiet`, or every `cargo xtask` prints cargo's lines. So the first one after a
    `cargo clean` stays silent, the cost accepted unless wink would rather drop it.
- The order is said: with no `Cargo.toml`, `xtask copy` makes one, a workspace of xtask alone, and
  `cargo init` then refuses the directory. When it makes one it says there is no package yet, and
  names `cargo new <name>` for a member, or `cargo init` before the copy for a package at the root.
- The README shows a Rust hello-world from start to finish, the order that worked:

  ```
  vc-x1 init t2 --from vc-x1 --local-remotes
  cd t2
  cargo init --bin
  vc-x1 xtask copy --from ../vc-x1
  cargo xtask run
  ```

- An installed xtask refuses to run: it finds its workspace by the path it was compiled in, `root`
  in `xtask/src/util.rs`, so one placed by `cargo install --path xtask` and typed in `t3` acts on
  vc-x1, `xtask bump next` changing vc-x1's version. One was found, 0.3.1 from 2026-12-08, and
  removed.
  - It refuses unless started by `cargo xtask`, saying why. How it tells is to decide: `CARGO`,
    which cargo sets for what it runs, or the current directory being inside its workspace.
  - xtask's version is raised with it.
- `cargo init` appends to `.gitignore` a block holding only a commented-out `#/target`, since `init`
  ignores `/target` already (t1, 2026-12-13, `m-17-1`). The README says it may be deleted, or the
  steps avoid it.
- The example's `init` line takes `--custom`, so the new project has a `custom.md` with the
  messaging entry and can message from its start (t1, 2026-12-13, `m-17-1`).

### docs: install review places the validated build

(agent, 2026-12-11, from **feat: install places a validated dirty dev build**.) The per-rung flow
runs validate fast and then install review, `cargo xtask install --build`, so the build the
reviewer runs is built again and said to be untested, though the tests just passed on the same
edits. `install --dirty` places that very build.

- Decide whether `CONTRIBUTING.md > ## Tasks`' install review becomes `cargo xtask install --dirty`.
  The task's "untested" goes with it, and `--build` stays for when nothing was validated.
- The cost: an edit between the two, a record's word among them, refuses it and asks for validate
  fast again.
- `AGENTS.md` names the task and not the command, so no agent-file changes.

### Drop the retired task commands

(wink + agent, 2026-11-03, cut to the task commands 2026-12-10 by **chore: retirements, help, and
code spans**, which dropped every other retired argument.) `validate`, `build`, `install`, `run`,
and their `-dev` forms, retired at 0.85.48, are kept as hidden subcommands so each is refused
naming its `cargo xtask` task, which is what a member that types `vc-x1 validate` reads while it
migrates. They go once the last members have migrated, the Waiting entry **iiac-perf and zc-ring-x1
adopt v0.3.4 and `xtask/`** its condition.

- `rg -n 'RetiredArgs|retired_task' src`: the seven variants in `src/main.rs`, `retired`,
  `retired_task`, `check::RetiredArgs`, and their test.
- With them their refusals, and what the README and `CONTRIBUTING.md` say, the README's **Retired:
  the task commands** section among them, a typed one then getting clap's "unrecognized
  subcommand".

### fix: bookmark move's refusal no longer matches jj

(wink + agent, 2026-12-09, from **chore: upgrade jj-lib and vc-x1 dep crates**.) `vc-x1 bookmark
move` refuses a move backwards or sideways unless `--allow-backwards`, "as jj refuses it", and
from 0.48 jj does not: `jj bookmark set` and `move` make the move with a warning, and
`--allow-backwards` is a deprecated flag that does nothing.

- Decide whether vc-x1 follows jj and warns, or keeps its refusal as its own rule.
- Either way the words "as jj refuses it" go, from the help in `src/bookmark.rs` and
  `src/bookmark/mv.rs`, `README.md`, `agent-data/jj.md`, and `agent-data/rationale.md`, the last
  two a change to the agent-files.
- The tests and `scripts/cycle-rehearsal.sh` pass `--allow-backwards` to `jj` in eight places,
  each dropped before jj removes the flag.

### fix: the record reads a fence by its length

(agent, 2026-12-11, from planning **feat: init writes the config a table at a time**.) `prose_lines`
in `src/cycle/record.rs` flips in or out of a fence at any line starting with three backticks, so a
four-backtick fence showing a `toml` one is read as closed at the inner fence, and a `# key = value`
in it as a heading ending the section: `cycle ladder` refused a record whose `#### Rungs` was there,
"has no `#### Rungs` heading to read its rungs from".

- `src/md_fence.rs` has `fence_open` and `fence_closes`, which read a fence by its character and its
  length, and `check markdown` uses them. The record does too, and its test holds a nested fence.
- The way past until then is an indented code block.

### Each refusal has a named way past, or is meant to have none

(wink + agent, 2026-12-09, from **feat: repo delete --force deletes a workspace holding unpushed
work**.) `repo delete` refused a workspace holding unpushed work and its way past was a flag
meaning something else, found only by reading the help. Sweep each command's refusals: each either
names the flag that overrides it, in the refusal's own words, or is meant to have none, and `--yes`
answers a question and overrides nothing.

### A title's anchor is the same in Zed and on GitHub

(wink + agent, 2026-12-09, from **feat: repo delete by force, and the remotes alone**.) The ladder
in `zTOC.md` links each rung to its heading in `TODO.md` by GitHub's anchor, where a title's ` --`
is three hyphens, `delete---force`. Zed makes it one, `delete-force`, so the link of a title
naming a flag misses in Zed, where the ladder is read while a cycle runs, and the form Zed takes
misses on GitHub. It must work in Zed (wink, 2026-12-09).

- Measured (2026-12-09) in `github.com/winksaville/test-hypens`, three headings each linked with
  one, two, and three hyphens before `force`, from the same file and from another, the two alike.
  The hyphens of the link that lands:

  | Heading ends | GitHub | Zed |
  |---|---|---|
  | ` --force` | 3 | 1 |
  | ` -force` | 2 | 2 |
  | ` force` | 1 | 1 |

  So the two differ over `--` alone, and one hyphen is safe. We think Zed's markdown parser reads
  `--` as a dash, smart punctuation, and the dash is dropped from the anchor as punctuation is,
  untested for `---` and for a `--` inside backticks.
- `cycle plan start`, `cycle retitle`, and `cycle ladder` warn of, or refuse, a title or rung
  heading that holds `--`, naming the word.
- `check markdown` skips every cross-file link, the ladder's 8 among them, so a ladder link that
  misses is never found. It checks them.
- `cycle ladder` and `cycle retitle` refuse a ladder line whose anchor was edited by hand, "a
  rung's grammar does not fit", and the way on is to put the line back. The refusal says so.
- Decide whether titles avoiding `--` is enough, a rule in `agent-data/prose.md`, or the anchor's
  form is the config's to choose.

### feat: init creates a project's repos by a configured command

(wink + agent, 2026-12-08, from **agent-files(proposal): v0.3.1**) `init` creates a project's
remotes only on GitHub, by `gh repo create`, and `repo rename` renames them only there. On any
other host the user creates the two empty repos first, `<name>` and `<name>.agent-session`, and
gives `init` the one URL, which works today and the README says.

- An account in the user config names the command that creates a repo, its owner and name filled
  in, run once for each of the two names: `gh repo create` for GitHub, the default, `glab repo
  create` for GitLab, `tea` or `fj` for a Forgejo or Gitea host. As `[version] bump` is the
  project's own command, so each host's CLI keeps its own sign-in and vc-x1 holds no token.
- `repo rename` takes a configured command the same way, or stays GitHub's and says so.
- GitLab creates a project on a push to a path that does not exist, so it may need no command:
  tried against gitlab.com first.
- Weighed and left: a GitHub library in place of `gh`, since the calls are three and the sign-in is
  what `gh` does, a library needing a token the user makes and vc-x1 keeps, and a provisioner per
  host in the code.

### feat: vc-x1 runs when no jj is installed

(wink + agent, 2026-12-08, from **agent-files(proposal): v0.3.1**) vc-x1 runs `jj` in one place,
`jj -V` before every command, to compare the installed jj with its jj-lib, and refuses to run when
that fails, so someone who only uses vc-x1 must install jj at the one matching version, where git
and Rust would do. With no jj installed there is no CLI to write the repo in another format.

- A `jj` that cannot be run is a warning, or silence, and a `jj` of another version is refused as
  now. `notes/jj-version-policy.md` holds the rule and is revised with it.
- The README's What to install first then lists jj as optional, for reading the repos.
- To weigh: a user who installs jj later, at any version, is refused then, with the reason.

### docs: the README names each command and its --help

(wink + agent, 2026-12-07, from **docs: a cycle is a list of commands, each linked to its
definition**) The README is about 2,800 lines after that cycle cut its `cycle` and `rung` sections
to an overview, and much of the rest restates `--help`: `sync`, `squash-push`, `check`, `agent-files`,
`init`, `config`, `push`, and the others. The contributor's material having moved to
`CONTRIBUTING.md` in **agent-files(proposal): v0.3.1**, the command help is the one definition, in three levels, and the docs hold the
overview and the why.

- `vc-x1 --help`: what vc-x1 is, the two repos in a paragraph, and the commands grouped, repos,
  cycle, checks, history, a line each.
- `vc-x1 <command> --help`: what the group is for, its subcommands, and how they fit, `cycle`'s
  stages in order with a pointer to the recipes. Several are thin today, so this level is the most
  work.
- `vc-x1 <command> <subcommand> --help`: the full definition, as `cycle`'s and `rung`'s are.
- `-h` the short list and `--help` the overview and the what, as clap divides them, and a README
  example moved into its command's help as an examples section, `after_long_help`, beside the
  definition.
- The README: what vc-x1 is and why, the concepts that span commands, the Terminology, the two
  repos, trailers, and the session lock, the install, and a map of the commands, a line each and
  `--help` for the rest, since it is all a reader on GitHub sees before installing.
  `CONTRIBUTING.md` the why of working here. The cycle's why is `agent-data/rationale.md`'s, linked,
  not restated.
- A test that every command and subcommand has a non-empty `--help` overview, beside the one that
  every command the docs name exists, so `--help` is never a dead end and no command lands without
  one.
- A rung per command group: the README's prose compared with the help, a detail only the README has
  moved into the help, then the prose replaced by its map line.
- Its 51 uses of bot for the agent side, `.claude` its directory, made the agent-repo with it, as
  the Terminology already says.
- What it loses, help having no links and wrapping at 80 columns, is met by the README holding
  what spans commands, and a browsable page can be generated from the help later if one is wanted.

### docs: independent testing in a test workspace is written down

(wink + agent, 2026-12-08, from **agent-files(proposal): v0.3.1**) `CONTRIBUTING.md > Testing > A
test workspace` says how one is made and that a separate agent session tests in it, and not how
that testing runs, which is wink's practice in `tv0` and written nowhere a second developer reads.

- What the tester session is told at its start, and what it is not told.
- Who writes the findings, where, and in what form, `findings-vc-x1.md` and the bugs file beside
  `tv0` today, each item marked "(vc-x1 status: ...)": the mark's values and who sets it.
- How a finding becomes a `## Todo` entry here, and how its fix is checked there.
- In `CONTRIBUTING.md`, or a `notes/` file it links when it is longer than a section.

### feat: zTOC.md lists the Todo and Waiting entries

(wink + agent, 2026-12-08, from **agent-files(proposal): v0.3.1**) `TODO.md` is over 5,000 lines
and its `## Todo` about 170 entries, whose order is their priority, so the plan cannot be seen at a
glance. `TODO.md` has a table of its six sections, static, and a list of its entries changes with
every Todo filed, retired, retitled, or moved, so a hand-kept one drifts as the ladder did.

- The tool writes the titles under `## Todo` and `## Waiting` into `zTOC.md`, each a link, in the
  file's order, from the `###` headings and Waiting's bold leads, as `cycle ladder` writes the
  ladder from the rung headings.
- In `zTOC.md`, not at the top of `TODO.md`: the acquaint slice is `TODO.md`'s first 60 lines, kept
  for the continuation notes and the start of In Progress.
- `## Closed` and `## Ideas` are not listed, Closed being replaced at every closing.
- To settle: whether the cycle's commands alone refresh it, each already rewriting `zTOC.md`, or a
  command also does, for a `TODO.md` edited by hand between cycles, and whether `check todo`
  reports a list that is out of date.
- [zTOC format](agent-data/notes.md#ztoc-format) gains the section.

### feat: xtask is quiet by default, and -v says more

(wink + agent, 2026-12-08, from **feat: xtask install --build installs a build no validation
kept**) A passing `cargo xtask validate` prints every test's line, a few thousand, and the lines
that matter, xtask's own `validate: ...` ones, are the last three. A quiet default and `-v`, `-vv`
for more were asked for.

- **Solution**, open: by default a task prints its own lines and what failed, `-v` adds each
  command's output as it runs, today's behaviour, and `-vv` adds xtask's reasoning, the provenance
  read and the record compared.
- **Not trivial**: xtask runs the commands the workspace lists and names none of them, so it cannot
  pass cargo a `-q`. Quiet means capturing a command's output and printing it only on a failure,
  which loses cargo's progress and its colours unless a terminal is faked or the colour forced.
- **Open**: whether a long quiet build shows any progress, and whether an agent's validation,
  which keeps the output in a file, runs with `-v`.

### fix: a cycle's bookmark name keeps its scope apart

(agent, 2026-12-14, from **fix: what adopting v0.3.3 found**) `cycle plan start` makes a bookmark
from the title by dropping the parentheses of a scope, so `chore(agent-files): adopt v0.3.4` names
`choreagent-files-adopt-v034` and `feat(push): x` names `featpush-x`.

- **Solution**: a scope's parentheses become dashes, `chore-agent-files-adopt-v034`.
- A bookmark already made keeps its name, since only `plan start` makes one.

### Review the init closing and hand-test init

(wink, 2026-11-21, a continuation note until 2026-12-07) **feat: init copies a file set and
finishes what it starts**'s closing was committed unreviewed, by wink's word, so its review comes
after its Land, a fix being a cycle on top.

- The review: the closing, the `README.md` sections **The file set** and **A directory a Claude
  Code session was started in** among it.
- The hand test, wink's, outside the agent's sandbox: `vc-x1-dev init ../hello`, with
  `--test-repo` and then to GitHub with `--private`, in a directory a Claude Code session was
  started in. The preflight refuses first, naming `~/.claude/projects/<mangled-path>`, and with
  that directory moved aside init needs no `--adopt` and commits nothing of `.claude/`.

### A command is a noun and its verbs

(wink, 2026-12-14, and the entry it replaces, which made `fix-desc` a command and a flag) Most
groups are a noun and its verbs, `agent-files`, `bookmark`, `cycle`, `rung`, `repo`, `xtask`, and
`trailers`, and `check` is a verb and its nouns, so what is done to one thing is spread over
commands: `desc`, `check desc`, and `fix-desc`.

- **Solution**, provisional: a command on the workspace as a whole is a plain verb, and any other
  is a noun and its verbs:
  - `desc show|check|fix`, from `desc`, `check desc`, and `fix-desc`
  - `todo check|fix`, from `check todo` and `fix-todo`
  - `markdown check`, from `check markdown`
  - `agent-repo check`, from `check agent`, which checks that the agent-repo is published
- **Unchanged**: the plain verbs, `commit`, `push`, `sync`, `status`, `list`, `show`, `init`, and
  `clone` among them, which `git` and `jj` users know, and `agent-files` and `agent-session`, whose
  hyphen is the noun's own.
- **Open**:
  - Whether a bare `vc-x1 check` runs every check, since `check --help` is the one list of them
    today.
  - What `squash-push` becomes, its name two verbs.
  - What a bare `desc` does, a command with no verb today.
  - `commit --title --body`, kept two flags, looked at again, positionals if practical, and an
    optional value's form, `check todo` taking its file as `--file` and `check markdown` its paths
    as positionals since **fix: check markdown reads the tracked files**.
- An old name goes outright, a typed one getting clap's error, the rule since **chore:
  retirements, help, and code spans**.
- Every doc naming one changes with it, among them `agent-data/cycle-model.md`, `agent-data/jj.md`,
  and `vc-config.md`, which still names `config --validate`, so the agent-files change too.
- **code.md** (from **docs: code.md states vc-x1's command shape**, its docs written by
  the cycles it cited): the cycle adds to `agent-data/code.md`'s **vc-x1's command shape**,
  started by **chore: retirements, help, and code spans**: a command is a noun and its verbs, no
  hyphenated name, and a required value is a positional when practical, from **feat: every
  required argument is a positional**. A command that departs from it is named there with why, and
  the section says when an optional value is a flag and when a positional.
- **`config`** is done by **feat: breaking config changes**, as `config
  current`, `default`, `merge`, `show`, and `check`, a bare `config` refused, their paths positionals.
- **`--file` elsewhere** (wink, 2026-12-15): `check todo`, `fix-todo`, and `agent-files size` take a
  file as `--file`, each a positional where practical when its command is renamed.
- **When**: before many more projects adopt the set, since each one learns the names again.

### Do bookmark's and push's scope defaults agree

(From **feat: bookmark delete can delete on the remote alone**, then the help-order entry, kept
open by **chore: retirements, help, and code spans**.) The `bookmark` commands default to `-s w`
and `push` to `-s b`, though the two are used together. Since **feat: push only publishes** a push
names each bookmark's repo, the work-repo's when no label says, so a name is no longer made in
both, and what is left is whether the two defaults should agree.

### feat: a command run as a step reports to its caller

(Found by a `repo rename` of `t31-gh-pub2`'s agent side at **feat: repo commands take the whole
workspace**'s rung 4) A composite command's output is the output of every command it runs: `repo
rename` printed `commit agent: ...`, `push work: ...`, and `squash-push: ...` lines beneath its own,
since `commit`, `push`, and `squash-push` log at `info!` as the commands they also are. `cycle close
--land` and `cycle land` likely do the same.

- **Solution**, open: a command run as a step reports to its caller, its own lines at `debug!`
  (shown by `-v`) and its outcome returned, the caller printing one line for it. A quiet flag on the
  step's params, or a log level scoped to the call.
- **Principle**, written into `agent-data/code.md` by the cycle: by default a command prints what
  changed and what is the user's to decide, and under `-v` how it did it. A failure names its step
  whatever the level.
- **Acceptance check**: `repo rename` and `cycle land` with no `-v` print their plan and one line
  per outcome, no nested command's lines; with `-v` they print as today.

### feat: status and list print @ and @- alike

(Split from **feat: one cycle flow, plan, rungs, close**.) `vc-x1 status` and `vc-x1 list` print the
same commit differently, `status` the change and commit ids and `list` the change id and ochid, at
different lengths, and `list` reads `.` without `-s` where `status` reads the work-repo, so neither
confirms what the other shows. Likely a single-step cycle.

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
- **One title**: "print @ and @- alike", the point being consistency between the two commands, not
  likeness to jj.
- **The nearest bookmark, with its distance**: a commit line names the bookmarks on the commit,
  `main`, as today, and with none on it the nearest below, `main+N`, N commits down, the closest
  first, as a shell prompt's `(main+1)` does, and nothing when no bookmark is below. Mid-cycle the
  agent-repo, which carries no cycle bookmark, then reads `main+6` where it reads nothing today, and
  after a local Land a lagging agent `main` shows, as a test workspace showed it (**fix: a local
  Land moves the agent main in every case**).

### feat: a plain repo is read, a workspace is dual

(Found by `vc-x1-dev init por1 --scope por` at **feat: repo commands take the whole workspace**'s
rung 2) The single-repo workspace `init --scope por` makes, a `.vc-config.md` with
`[repos] work-dir` alone, has no protocol behind it: the agent-files' core is the dual-repo model,
and its config's optional block offers `[squash-push]` and other tables that do not apply. `-s p`
reaches every writing command, which carries most of the 54 `RepoScope::Por` arms across 29 files.

- **Solution**:
  - A plain repo is a jj repo with no `.vc-config.md` up the tree, and the read-only commands,
    `list`, `show`, `desc`, `chid`, and their kind, default to `p` there, as today, no `-s` needed.
  - `-s p` is the read-only commands' alone. In a dual workspace it reads the one repo as it is,
    the config ignored. A writing command refuses `-s p` and refuses a plain repo, the `repo`
    commands already doing so from **feat: repo commands take the whole workspace**, whose
    refusal the rest reuse.
  - A config with `[repos] work-dir` alone is an error for every command but a read under `-s p`,
    its message naming the ways out, the config deleted or an agent repo added. `init --scope por`
    is retired.
  - The error is raised in one place, `default_repo_scope` and `configured_bot_dir`, where a config
    with no agent reads as `p` today.
- **Also**: init's optional block comments its table headers, so a table of commented keys is not
  an empty table, and init's summary names the work repo's directory, not its remote.
- **Open**: whether a command adds an agent repo to a single-repo workspace, the error's other way
  out. We think none does today.
- **One spelling**, from **One spelling for a workspace's two shapes**, folded in by **chore: the
  Todo is ordered for agent-files v0.3.1**: the tree names the shape five ways, dual-repo, dual
  workspace, POR, single-repo workspace, and `is_work_only()`, which
  [One spelling per term](agent-data/prose.md#one-spelling-per-term) forbids. With a plain repo and
  a dual workspace the only shapes, the cycle picks one spelling for each and the code's names
  follow.
- **Acceptance check**: a read with no config defaults to `p` and runs; every writing command
  refuses `-s p` and a plain repo, naming why; a work-only config is refused by every command but a
  read under `-s p`; and `init --scope por` is refused as retired.

### The code says agent where it still says bot

0.80.0 renamed the bot side to the agent side in the config and on the CLI, and the code kept the
old word: about 314 `bot_` and `Side::Bot` identifiers across `src`. A reader meets both words for
one repo, and output a user reads still carries the old one.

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

### feat: the bookmark is made first

(From the closing of **feat: a cycle or a rung is retitled**, 2026-12-07.) A cycle's bookmark is now
found without a stored name, by the slugs of the titles the cycle was made under, then, for a cycle
in progress, as the one bookmark at or above its opening, so a name given at `plan start` is found
once the opening is made. The record's stored name below is weighed against that at this entry's
opening.

(Split from **feat: one cycle flow, plan, rungs, close**.) A cycle's bookmark is made by `cycle
--open`, which also names it from the title and moves the title's `## Todo` entry, so a bookmark
cannot be made before the title is known, and the habit of a bookmark first, which keeps a commit or
push from reaching a shared line, `main` or a release branch, has no command of its own. `cycle
--status` finds the bookmark by the title's slug alone, so one named by `--bookmark` is not found.
The stage names below are the ones **feat: one cycle flow, plan, rungs, close** lands, `--open`
becoming `cycle plan`.

- **Landed already**: `vc-x1 bookmark` with `create`, `delete`, `move`, and `rename`, replacing
  `delete-bookmark` and `move-bookmark`. What is left, `cycle plan` inheriting the bookmark on `@`,
  `cycle plan [TODO]`, `todo list`, and of `bookmark` its `list` and a `create` with no name, is
  checked against it at the opening, and the rungs below are revised to it.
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
- **`cycle plan [TODO]` picks the Todo it plans** (from **feat: one cycle flow, plan, rungs,
  close**): a new workspace starts with an empty `TODO.md`, its first Todo is written, and `cycle
  plan` names the entry to plan, its heading the cycle title.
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
    offset and the title, so the number seen is the number `cycle plan` takes. A command of its own
    rather than `cycle plan --list`, since listing the Todos is no stage of a cycle and is wanted
    outside one.
    - `START` is the first offset listed, each line keeping its own number, `1` by default, and
      one past the end lists nothing and says so. `-n, --count` is how many, `-n` as on `list`
      and `status`, every entry by default, 155 today, so `todo list -n 3` is entries 1 to 3 and
      `todo list 4 -n 3` entries 4 to 6. `--count` and not `--number`, which every line and
      `START` already are. No `-s`, the command reading the work-repo's `TODO.md`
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
    title's slug as today, to be decided, `cycle-<ts>` suggested.
- **`rename` rewrites the record**: renaming the cycle's own bookmark rewrites the name the record
  holds, so a bare `cycle status` still finds it. `bookmark` knows the record for that one name
  and nothing else.
- **`rename` and `delete` of a pushed bookmark push**: free while local, and with an `origin`
  bookmark each is a push and takes approval.
- **A noun and its verbs**: `bookmark create|delete|...` has the shape `repo delete` has, and
  `cycle` and `rung` have, so the hyphenated `delete-bookmark` and `move-bookmark` it replaces are
  the last verbs first.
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

### feat: a workspace made by init --from is a set, and vc-dr-apply retires

(From **feat: init copies a file set and finishes what it starts** and **feat: validate by phase,
install apart from Land**, joined as each entry said they might be.) A workspace starts
one way, `init --from` and `xtask copy`, and what it gets is the set, which it can pass on.

- **A workspace made by init --from is a set**: a workspace made by `init --from <SOURCE>` holds the
  set's files and not the set: no `file-set.toml`, and none of the templates its starters were read
  from, `scripts/vc-dr-apply-base/work/` in vc-x1. So it cannot be the `--from` of another `init`,
  and `agent-files diff` and `copy` from it fall back to the built-in list, where an adopter is
  meant to carry a copy of the set a new repo can start from.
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
- **Retire vc-dr-apply and its skeletons**: two ways still start a workspace.
  `scripts/vc-dr-apply.sh` applies the set, the base skeleton, and a language skeleton to a
  workspace `vc-x1 init` made, and `init --from` now copies the set and its starters by
  `file-set.toml`, with `vc-x1 xtask copy` giving a Rust workspace its tasks. The script and the
  language skeletons are kept for nothing `init` and `xtask copy` do not do, and the agent-files
  still teach the script.
  - **Solution**, provisional: delete `scripts/vc-dr-apply.sh` and `scripts/vc-dr-apply-lang/`, and
    rewrite what names them to name `init --from` and `xtask copy`.
    - The rust skeleton's job is `xtask copy`'s. The python, c-cpp, and none skeletons were never
      used, every project so far Rust, as **Initialization leaves no bad link** records.
    - What the language skeleton alone does, filling `CONTRIBUTING.md > ## Tasks` with the
      language's commands, is settled here: by `xtask copy` or `xtask/README.md` for Rust, and by
      hand for any other.
    - `scripts/vc-dr-apply-base/work/` stays live, the starters `file-set.toml` reads with `from`,
      so it is renamed or moved, not deleted, its home being the sub-entry above's to decide.
    - Check first that `init --from` writes the agent repo's `README.md` and `memory/MEMORY.md`,
      which the script alone wrote at 2026-11-18.
  - **Where it is named**: AGENTS.md's Terminology (Set) and Changing the agent-files, the
    CONTRIBUTING.md section's "`vc-dr-apply` starts one", `agent-data/notes.md` twice,
    `agent-data/rationale.md`, the base `TODO.md` template, and `README.md`'s file-set example.
    An agent-files change, so its closing adds a size row, and it goes to the adopters as a
    proposal.
  - **Acceptance check**: neither the script nor `vc-dr-apply-lang/` exists, no file outside the
    frozen history names them, and a workspace made by `init --from <vc-x1>` then `xtask copy`
    validates.
  - Takes over the script's retirement from **Initialization leaves no bad link**, and the language
    skeletons' narrowness noted there.

### feat: a bookmark is named per side

(From **feat: push only publishes**.) That cycle made `commit` and `push` treat the work-repo and
the agent-repo the same way: each moves or sends the nearest bookmark, or one that is named. Two
gaps are left.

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
  - The option `--no-move` is unchanged. It moves no bookmark, which is a third thing, and it
    has no config value.
  - The agent-repo's default is `main`. So the name leaves the code, and each command above reads
    it from the config. A user who keeps the agent-repo's history on another bookmark changes one
    line.
  - With a default set, a bookmark the user makes above `main` in the agent-repo is no longer
    moved by a plain `commit`.
  - The work-repo's key is shipped as `NearestBookmark` and no name. A cycle's bookmark changes
    each cycle, and `AGENTS.md > ## Terminology` says a target is stored nowhere and never
    assumed.
  - A new key reaches `init`, the docs, and each adopter's config file, `scripts/vc-dr-apply.sh`
    retired by then.

### feat: wip carries a session to another machine

(From **feat: push only publishes**.) Work stopped mid-rung stays on the machine it was done on: the
work `@` is uncommitted, and the session is in the agent `@`. So a session cannot be continued on
another machine, a laptop the next day, without a commit that is no rung's, and inside a cycle every
commit is a rung's.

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

### feat: an earlier commit is reworked as a pair, by desc and squash

(From **feat: push only publishes**.) Each rewrites a work commit below `@` and the agent commit its
`ochid:` names, the one its description alone, the other a fix squashed into it, so they share the
trailer rewrite and the 1:M shape `cycle close --squash` leaves.

- **vc-x1 desc describes a pair in an editor**: a title wrong after a commit, `def.txt` where
  `ghi.txt` was meant, has no easy fix in a dual workspace. `jj desc` opens the editor on one repo's
  commit, so the agent partner keeps the old title, and the trailers are text in the editor that one
  slip deletes, a link lost that `vc-x1 fix-desc` repairs after. `vc-x1 squash --title --body`
  rewrites both and keeps the trailers, but it squashes the working copies too and has the whole
  body retyped on the command line. A hand test's title was fixed by `jj desc`.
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
- **A fix is squashed into an earlier work commit, which names each agent commit**: a fix found
  after a rung is committed and pushed belongs in that rung's work commit, but folding it in is
  several steps by hand, and the links come out one-way.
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
- **The name**: `vc-x1 desc` shows a commit's full description today, so `desc` takes over that
  command, showing when given nothing to change, or the describe is named otherwise, the cycle's to
  decide.
- **Terms**, from **agent-files(proposal): a term is defined once, at a line's start**, now in
  **agent-files(proposal): v0.3.1**: these rungs replace "fold", "journal", and "restamp" in the
  code, the help, `README.md`, and `agent-data/jj.md` with the names they stand for, and define
  `REV` and `REVSET` in `agent-data/jj.md`.
- **vc-x1 as the interface**: `jj desc` is the raw-jj reach this retires.
- **A general squash**: `vc-x1 squash --from REV --into REV`, `@` into `@-` by default as today, the
  pair kept, the destination's change id kept so every `ochid:` naming it resolves, the journal an
  agent commit its trailer names, 1:M. `cycle squash`, made by **feat: cycle ff is the step, land
  the sequence**, is this squash with the cycle's bookkeeping, and moves onto it once it is made.

### fix: dry runs interleave in commit, push, and sync

`commit`, `push`, `sync`, and `squash-push` each run their dry run as a branch of its own, an `if
dry` that says the steps apart from the code that does them, so a check or a step added to the real
run is missed by the dry run unless someone remembers it. Found in `land::run` while moving it out
of `commit` in **feat: vc-x1 land**, whose dry run skipped the conflict check, and fixed there.

- Each brought to the form `land::run` has: every check in both modes, and each step its line and
  then the step behind `if !dry`, no early return. A step that depends on a result a dry run does
  not make says it from the planned value and calls nothing.
- **commit's dry run reports the push as the advance leaves it**: `commit --dry-run` plans the
  bookmark advance, then runs push's dry run, which reads the bookmark where it is, since the dry
  run moved nothing, so a commit that advances a bookmark reports publishing it at its old commit.
  Found at the acceptance check of **feat: vc-x1 commit takes a revision**, where the fixture's
  cycle bookmark was reported at the opening rather than the draft.
  - Push's dry run takes the target the advance would leave, or commit's dry run says the push
    without asking push.
- **The rule**, from **agent-files(proposal): dry runs interleave**: the dry-run form, chosen over
  plan-then-run, is a convention of this codebase written nowhere, so a new command's dry run is
  shaped by taste. This cycle's rung adds it to `agent-data/code.md`:
  - Checks never depend on the dry run, so it refuses what the real run refuses.
  - Each change to a repo or remote sits under its own line, `if !dry { ... }`, so a step added
    brings its dry-run line, and no `if dry { ...; return }` precedes the steps.
  - Why interleaving rather than a plan of steps run or printed: `sync` and `commit` decide later
    steps from earlier results, which a plan made up front would have to simulate, and one form
    everywhere outweighs a neater one in `land` alone.

### refactor: xtask copy lists its files by file_set

(From **feat: init copies a file set and finishes what it starts**.) `xtask copy` walks `xtask/` by
`xtask_cmd::files`, a list of files under a root made by code of its own, where `file_set` now
declares, resolves, compares, and copies such a list.

- **Solution**: `xtask/` is one verbatim directory entry, resolved and compared by `file_set`, the
  `Cargo.toml` member, the cargo alias, and the version comparison staying `xtask copy`'s own.
- **Acceptance check**: `xtask_cmd::files` is gone, and `xtask copy`'s tests pass unchanged.
- If xtask's own package comes to need the module, `file_set` moves into a crate of the workspace
  first.

### feat: custom.md is committed or ignored, the user's choice

A prep cycle of **agent-files(proposal): v0.3.1**, whose bullet on `custom.md` holds the rule:
optional, read first, and overriding, committed to share it with every clone or ignored to keep it
private. `AGENTS.md > custom.md` calls it one machine's today, and vc-x1's own is gitignored.

- **Solution**: the rule says what `custom.md` does and not how it is tracked, the suggestion beside
  it, and vc-x1 commits its own, its `.gitignore` line gone, what it holds read again first for
  what is one person's or one machine's.
- **Acceptance check**: `AGENTS.md > custom.md` and its rationale say committed or ignored,
  vc-x1's `custom.md` is tracked, and `agent-files copy` copies it only with `-c`.

### feat: a command's defaults are configured per repo and per user

(From **feat: cycle ff is the step, land the sequence**, wink, 2026-12-06, split from **feat:
bookmark list says each bookmark's standing and role**.) A command's defaults are built in, and
they disagree, most commands `-s b` and the `bookmark` verbs and `status` `-s w`, with no way for a
repo or a user to set their own.

- **Solution**, open: prototyped on `bookmark list`'s `-s`, its resolver written to serve every
  command, then rolled out, taking in the default-scope question of **feat: the help lists in
  alphabetical order and names each command's scopes**. `bookmark list` is new, so the prototype
  changes no existing behavior.
  - **Layers**: as git's config, each over the one before: the built-in default, the repo's in a
    committed `[defaults]` table of `.vc-config.md` keyed by command path, `"bookmark list" = {
    scope = "b" }`, the user's in a file not committed, and the command line. `custom.md` is prose
    for agents, not the tool's config.
  - **The built-in defaults stay per command**: one universal default does not fit, since `status`
    defaults to `w` because the agent-repo's `@` always holds the session's data, so `-s b` would
    always read dirty. Each built-in is simple, an exception says why, and configuration is for
    taste, not correctness.
  - **An allowlist**: scope and output format, perhaps `--dry-run`, and never `--force`, `--yes`, or
    `--push`, since a configured approval defeats the per-push approval.
  - **Said where it came from**: a configured default makes a command mean different things in
    different repos, so the command prints the source of a defaulted value, "`-s b` (from
    .vc-config.md)", and the agent-files keep the agent naming the scope anyway, configuration
    being the user's at the keyboard.
  - **Implementation**: clap's defaults are fixed at build, so a configurable flag is an
    `Option<T>` a resolver fills after parsing, the command line, then the user, then the repo,
    then the built-in, one key per command path and flag. The help says "[default: w,
    configurable]", since the effective default in it means reading the config before clap builds
    the help.
  - **The documentation's base**: a `docs.base` key, a repo and a user layer over the built-in
    `[vc-config] reference-base`, for a fork, a mirror, or a machine with no network pointing at a
    local checkout, the docs being vc-x1's, so the user's layer is the likely one. The help's links
    carry a `{docs}` placeholder a startup pass fills across the command tree, the same early read
    of the config the defaults need, since clap's help is fixed at build. From **feat: a rung is
    reviewed as a local commit, its version naming it**, which linked `cycle` and `rung`'s help to
    the README (wink, 2026-12-06).

### docs: every help defines its terms and links the documentation

(From **feat: cycle ff is the step, land the sequence**, wink, 2026-12-06.) A help assumes its
reader knows the protocol: `rung help` and `cycle help` named neither a rung nor a cycle until
**feat: a rung is reviewed as a local commit, its version naming it** defined both and linked the
README, and the rest still use ladder, opening, closing, Land, target, draft push, and trapezoid
undefined. The reader is assumed to have read nothing.

- **Solution**, open:
  - **Defined where used**: each command's `--help` opens by saying what its subject is, in a
    sentence that stands alone, and ends with a `See:` line, the README section that documents it,
    built from `VC_X1_REFERENCE_BASE`, the `[vc-config] reference-base` `build.rs` exports.
  - **A glossary**: one list of the terms, `vc-x1 help terms` or a hidden subcommand, since clap has
    no help topics, matching the agent-files' Terminology and each help pointing at it.
  - **The links checked**: a test that each help link's anchor is a heading of the file it names,
    by `check markdown`'s slug, so a renamed heading fails the build rather than a reader's click.
  - **Which version**: a link to `blob/HEAD` can describe a newer tool than the one installed. A
    release could link its tag, and a dev build, whose review commit is not pushed, `HEAD`.
  - The base is overridable by **feat: a command's defaults are configured per repo and per
    user**'s `docs.base`.
  - **Clickable already**: a terminal that finds a `https://` in its text makes it a link, so a
    `See:` line is followed with a Ctrl+click, no escape needed (wink, 2026-12-06). OSC 8 hyperlinks
    would show short text, `README > rung`, over the url, but a terminal without them prints the
    bare text or stray escapes, so they want a check of the terminal first, plain urls the fallback.
  - **Links in errors and hints**: a refusal or a hint that rests on a rule of the protocol links
    the section that states it, the README's or the agent-files', so the why is a click away.

### feat: a plan is written by commands, plan start --commit and rung add

(From **feat: cycle ff is the step, land the sequence**, wink, 2026-12-06, reading the README's
**A single-step**.) A plan is written by editing `TODO.md`: the record's items under the cycle,
and each rung's `##### ` heading under `#### Rungs` with its intent, so even a single-step needs
an editor between `plan start` and `plan commit`.

- **Solution**, open:
  - **`plan start --commit`**: the opening committed in the same invocation, a later stage chained
    as a flag as `close --land --push` is, `-s` its scope. The agent-files let the user commit the
    setup first, and with the items below given as flags the opening holds a plan, not a scaffold.
  - **`plan start`'s items**: `--problem`, `--solution`, `--acceptance`, and perhaps
    `--deliberation`, each repeatable a paragraph each, `@PATH` reading a file, filling the
    record's items in place of the scaffold's text.
  - **`rung add "<title>" [--before|--after <rung>]`**: writes the rung's `##### ` heading under
    `#### Rungs`, before the closing by default, with its intent, and rewrites the ladder. Named
    under `rung`, the noun with its verbs, since a rung is added mid-cycle too, the agent-files'
    **Unplanned work**, not only at the plan. It writes a heading for a rung not yet made, and is
    not **feat: add a capability in vc-x1 to insert rung with -sw|a|b|p**, which inserts a
    committed rung into history.
  - **`--paragraph`**: a visible alias of `--body` wherever `--body` is, `commit`, `rung commit`,
    `cycle close`, `cycle squash`, `squash`, and `plan commit`, since repeated `--body` is a
    paragraph each and the name says neither, and `rung add`'s own name for its intent, `--body`
    its alias. Whether `--body` retires is decided after `--paragraph` has run a while.
- A single-step, then, with no editor:

  ```
  vc-x1 cycle plan start "fix: a typo" --ver 0.86.1-0 --problem "..." --solution "..." \
    --acceptance "..."
  vc-x1 rung add "fix: the typo in the README" --paragraph "Its intent."
  vc-x1 cycle plan commit -s b
  ```

### feat: reparent gives a commit its parents

(From **feat: cycle ff is the step, land the sequence**, a hand test of `cycle squash`.) A closed
trapezoid not yet landed cannot be re-targeted without raw jj, since `vc-x1 merge` only appends
parents.

- **Solution**, open: `vc-x1 reparent [-r REV] <PARENT>...`, REV `@-` by default, given the parents
  in order, the first its first parent, so a trapezoid re-targeted is `vc-x1 reparent <target>
  <tip>`, both repos' trailers kept, as the rework Todo's `desc` and `squash` keep them.
- A target that moved need not be re-targeted when it is an ancestor of the opening's parent: `cycle
  squash` converted such a trapezoid as it was.

### feat: a land is undone by one command

(From **feat: cycle ff is the step, land the sequence**, a hand test of `cycle land`.) The undo a
Land prints restores its last act alone, the cycle's bookmark, while a Land is three: the target
moved, the bookmark deleted, and on the agent side a commit made and its `main` moved when the
cycle's commits name it. Undoing the test's Land took the hint and a `bookmark move main <commit>
--allow-backwards` by hand.

- **Solution**, open: one printed undo, or `cycle land --undo` or `cycle unland <target>`, restoring
  every "before" the Land knows, refused, or asked about as a rewrite, once the Land is published.
  Not `jj op restore`, which in the agent-repo also rolls back the session data written since.
- jj (0.46) has the undo: `jj op revert <op>` inverts one past operation on top of the current
  state, any one, reporting a conflict when a later operation touched the same bookmark, so the
  "until something changes" check is built in. vc-x1's part: a Land made one jj transaction per
  repo, described `vc-x1 cycle land <target>`, or its operation ids recorded and the revert
  printed, and the revert run in both repos' operation logs together under `-s b`.
- Tried: a Land onto a published throwaway target was two work-repo operations, the target moved
  and the bookmark deleted, and two `jj op revert`s, newest first, undid it whole, the bookmark
  back and tracked on `origin`, where `jj bookmark create` refused, and the target level with its
  `@origin`. That Land made no agent commit, every rung a pair, so the agent-repo side of a revert
  is untried.
- An alternative with no stored state: a compare-and-swap, the undo carrying the values it expects,
  the target at the landed commit, the bookmark absent, the agent `main` at the Land's commit, and
  running only while they hold.

### docs: TARGET is named for where it goes

(From **feat: cycle ff is the step, land the sequence**, a hand test of `cycle land`.) "Target"
means opposite things: in `bookmark move NAME TARGET` it is where the bookmark goes, and in `cycle
land TARGET` and `cycle close TARGET` it is the bookmark that moves, the way the Terminology
defines it.

- **Solution**, open: one meaning throughout, the Terminology's term renamed, `ONTO` or `DEST`, or
  `bookmark move`'s argument renamed, or the help worded around "onto", the agent-files and the
  help changed together.

### docs: sent is pushed

(From **feat: commit --no-advance becomes --no-move**, wink's yes 2026-12-05.) The help, the
messages, and the agent-files say "sent" for what a push does in places and "pushed" in others.
Every "sent" and "unsent" meaning a push becomes "pushed" and "unpushed", frozen history and the
messages repo's notes copies aside.

- **Acceptance check**: `rg -w -i 'sent|unsent'` over `src/`, `agent-data/`, `README.md`, and
  `notes/` outside the frozen history finds no use meaning a push.

### docs: an agent commit is an agent-repo commit

(From **feat: cycle ff is the step, land the sequence**, wink, 2026-12-05.) "Agent commit" reads as
a commit the agent made, where it means a commit in the agent-repo, whoever ran the command, and
"work commit" likewise a commit in the work-repo. Which entity makes a commit does not matter, so
the term should not suggest it.

- **Solution**, open: "agent-repo commit" and "work-repo commit" throughout, or the Terminology
  defining the short forms once by their repo, the agent-files, the README, the help, and the
  code's messages changed together.

### fix: a moved test repo's remotes are updated

(From **feat: cycle ff is the step, land the sequence**, wink, 2026-12-05.) A test repo made by
`init --local-remotes [DIR]`, `--test-repo <REMOTES>` until 0.86.0, names its local remotes by path in each repo's `.git/config`,
`[remote "origin"] url`. A workspace moved by `vc-x1 repo move` is fine, its symlink updated and
its remotes where they were, but the remotes themselves have no move of their own: moved by `mv`,
every workspace naming them keeps the old path, and its fetches and pushes fail.

- **Solution**: `repo move` moves the local remotes too (wink, 2026-12-09, on moving the test
  workspace's remotes out of its old parent, which took `mv` and an edit of both configs). An
  option naming the remotes' new directory, `--local-remotes [DIR]` as `init` spells it, the bare
  form taking the user config's `[default] local-remotes`, moves the bare repos the two `origin`s
  name and points each `origin` at its new path, both repos, in the plan printed first and run on
  the user's word. The remotes move with the workspace or alone, the workspace staying where it
  is.
- **Shared remotes**: several test repos may share one DIR, so a move of the directory leaves every
  other workspace naming it with a dead `origin`. The move takes this workspace's two bare repos
  and leaves the rest, or refuses and names the other workspaces, to be decided.
- **Trailers**: each commit's `orepo:` is stamped from the `origin` url, so a local remote's is
  its absolute path, and the commits made before the move name a path that no longer exists.
  `repo rename` records the URL it leaves in `[remote] work-former` or `agent-former`, and
  `check desc` then gives a former name a note and not an error. A move of the remotes records it
  the same way. Remotes already moved by hand, `tv0`'s twice, need their old URLs added by hand.
- **A found dead origin**: an `origin` url naming a path that does not exist, the remotes moved by
  `mv`, may be a case of **feat: vc-x1 doctor finds and converts outdated forms**.

### feat: clone and repo copy take local remotes, two clones sharing them safely

(wink + agent, 2026-12-10, a hole noticed while thinking of a `vc-x1 repo copy`, neither command
needed yet.) `init --local-remotes [DIR]` lays a workspace's remotes out as bare repos on this
machine, `<name>.git` and `<name>.agent-session.git`, and nothing makes a second workspace from
them: `clone` takes a path, one repo's, and `repo copy` does not exist. Either one makes two
workspaces of one pair, so two entities, agents or humans, write the same remotes at once.

- **Solution**, open: `clone --local-remotes [DIR] <NAME>` clones the pair `init` laid out in DIR,
  the bare form taking the user config's `[default] local-remotes`, and `repo copy` makes a second
  workspace of an existing one, its remotes the same. Neither is written until the points below
  are settled.
- **What git already guards**: a bare repo on disk has the remote's concurrency control, as GitHub
  has. A ref is moved under its lock file, `refs/heads/main.lock`, made by an exclusive create, so
  one writer holds it and the other fails at once, and the holder checks the ref still has the
  value the pusher expected before renaming the new one in. The check makes it a compare-and-swap,
  the second of two pushes refused and never overwriting the first. The lock is per ref, not per
  repo: pushes to different bookmarks go together, and readers are never blocked. Objects take no
  lock, named by content and written by rename.
- **The lease**: we think jj's push sends the remote position it last fetched as the expected old
  value, git's `--force-with-lease`, so a forced push over a bookmark someone else moved is
  refused. Confirmed first, as **feat: a forced push is asked for by --force, and a protected
  bookmark refuses it** asks.
- **The agent-repo's one writer**: the real hazard, and the same with GitHub remotes, a local
  remote only making the second clone cheap. The agent `main` is linear and rewritten routinely,
  `squash-push -s a` forcing it, and the lease protects only a clone that has not fetched the
  other's work: a clone that syncs, takes in the other's agent commit, then squash-pushes from an
  `@-` without it passes the lease and drops that commit. Each clone gets its own agent-repo or
  agent bookmark, the 1:M shape of the `dr-2` fixture, or a shared agent `main` is refused, to be
  decided with `notes/forks-multi-user.md`.
- **No server-side guard**: a bare repo on disk has no branch protection. An `update` hook in it
  refusing a non-fast-forward or a delete of `main` and `release/*`, installed by `init
  --local-remotes`, is the local form of the protected bookmarks, where
  `receive.denyNonFastForwards` would refuse the draft bookmarks' forced pushes too.
- **Limits**: several bookmarks pushed at once are not all-or-nothing unless the push is atomic. A
  crash can leave a stale `main.lock` that refuses every push to `main` until it is removed. The
  exclusive create is reliable on a local disk and may not be on NFS or a synced folder, a limit to
  document. Several humans on one machine need `core.sharedRepository=group` on the bare repos.

### feat: a forced push is asked for by --force, and a protected bookmark refuses it

(From **feat: cycle ff is the step, land the sequence**, wink, 2026-12-06.) A push only adds
commits, and a forced one drops commits from `origin`, which the user must know they are doing.
`--yes` names how a question is answered, not what it does, and answers unrelated questions: a
forced push on `push`, `cycle push`, `rung commit --push`, and `cycle close --push`, the rewrite of
agent commits `main@origin` reaches on `close --squash`, and `push`'s list of what to send. A forced
push is needed, since mistakes happen, but on a target, `main` or a release branch, it should
rarely if ever be done: a public repo's contributions land as a fast-forward or a merge, and a bad
commit there is undone by a revert, never by a rewrite.

- **Solution**, open:
  - **`--force`**: a forced push is made by `--force` alone, as git names it, refused without it,
    the refusal saying what is lost, and `--yes` kept for the questions that drop nothing, its
    forced meaning deprecated with a warning naming `--force`. Whether the prompt at a terminal
    stays is decided here. `cycle push` has `--force` already, from **fix: cycle push takes
    --force and checks before it sends**, and the rest follow it.
  - **The consequences said**: the refusal lists each commit `origin` would drop, its id and title,
    and whether it is held locally. We think jj's push refuses a remote bookmark that moved since
    it was last fetched, git's `--force-with-lease`, so every commit dropped is one we hold: this
    is confirmed first.
  - **An undo**: a forced push puts a backup bookmark on the commit it moved from, local or pushed,
    and prints the undo, the push of that commit back, itself refused when `origin` moved since.
    jj's operation log holds it already on this machine until a `jj util gc`, so the bookmark is
    for another clone or after one. The agent `main` is forced after every `squash-push`, so the
    backups need a policy: work-repo bookmarks alone, the last N, or deleted at the next Land.
  - **Protected bookmarks**: a configured set, `main` and `release/*` for one, that `--force` does
    not touch, the refusal naming a revert, a deliberate override kept for an emergency. The
    host's branch protection is the guard that holds for everyone, since vc-x1 cannot stop a raw
    `git push --force`, so `init` recommends it for a public repo, or a check reports it.
  - **The agent-files**: an agent never forces a protected bookmark, and forces a draft only on the
    user's word, as now.
- Where force is legitimate: a cycle's draft bookmark before its Land, the agent-repo, and a fork.
  A Land's publish already never forces, and **fix: cycle push takes --force and checks before it
  sends** splits a draft's push, which may force, from a target's, which does not.

### fix: a bookmark's slug collapses a run of dashes

(From tv0's findings 4, testing **feat: cycle ff is the step, land the sequence**, 2026-12-06.) A
cycle's bookmark is its title's slug, `anchor_slug`, the heading-anchor algorithm, so a title with
`--` in it, `test: vc-x1 cycle push --force`, gives `test-vc-x1-cycle-push---force`.

- **Solution**, open: a bookmark slug of its own that collapses a run of dashes to one and trims
  them at the ends, the anchor slug kept for the links, which must match the renderer's. Every
  place that derives the cycle's bookmark from the title, a dozen, calls the one function, so a
  name made and a name looked up agree. No lookup knows the old slug: the fix lands with no
  affected cycle open, one being closed or renamed first, and a later one is converted by **feat:
  vc-x1 doctor finds and converts outdated forms**, a failed lookup naming it.

### feat: vc-x1 doctor finds and converts outdated forms

(From **feat: cycle ff is the step, land the sequence**, wink, 2026-12-06.) A form the tool
retires, a slug, a remote's path, a record's shape, is left behind in the few workspaces made
before, and a lookup that knew every old form would carry the fallback forever.

- **Solution**, open: `vc-x1 doctor` reports what in the workspace is outdated, and `--fix`
  converts it, a push it needs named for the user to run, as any push takes approval. It runs on
  demand, not at every startup: acquaint runs it with the repo check, and a lookup that fails names
  it. Only it knows the old forms. Its first cases:
  - A cycle's bookmark under the old slug, from **fix: a bookmark's slug collapses a run of
    dashes**, renamed locally and, when draft-pushed, on `origin` by the push it names.
  - A remote's moved path, from **fix: a moved test repo's remotes are updated**: an `origin` url
    naming a path that does not exist, and where it now is.
  - Later: an agent-files version behind the adopter's, a record of an older shape, a
    `.vc-config.md` missing a key a newer version expects.

### feat: cycle land is the sequence of steps

(From **feat: cycle ff is the step, land the sequence**, its last rung, deferred at wink's word,
2026-12-07, "a todo that we implement only after gaining more experience".) The steps exist, `cycle
close`, `vc-x1 sync`, `cycle ff`, and `cycle push`, each a command, and `cycle land` is still
`land::run`, which interleaves them with writes of its own. The cycles after it land by running the
steps by hand, each noting in this entry what the sequence needed that the steps did not give, so
`cycle land` is written from what was seen. Its design is that cycle's Solution and Deliberation, in
its landmark's `TODO.md > ## Closed`: `git log --grep "feat: cycle ff is the step, land the
sequence"`.

- **Open, from the rung's start** (2026-12-07):
  - `--merge` retired, a moved target's way on the closing made again or a rebase, so `AGENTS.md`'s
    Close-out step 8 and `land_checks`' refusal stop naming it.
  - `trailers::update` dropped from the Land, the trailers landed as made, settled in **fix: the
    close, not the land, makes the agent-repo commit** and to be confirmed against what the Land
    still rewrites.
  - `cycle close --ff` in place of `--land`, `--land` then a retired flag naming it, or beside it.
  - "Stopping local": without `--push` the Land ends after the ff and the tidy, printing the `next:`
    list, and with it publishes.
- **The rung as planned**:

  `cycle land` is built on the steps, close or squash, sync, ff, and push, each the function its own
  command calls. `cycle close <target>` takes `--ff`, `--push`, `--title`, `--body`, and `--sync`
  where it is written, and `cycle land <target>` is it with a sync first and the ff, the close
  skipped when done, then the tidy, stopping local and naming the install. `land::run`'s other
  writes and `--merge` go, and the Terminology's Land becomes the sequence, the step the
  fast-forward. A closed draft converted by `cycle squash` warns that the record's prose may still
  describe the shape before the conversion, a trapezoid and its target, the edits that would correct
  it in the same step being **feat: a closed draft's conversion takes edits in @**'s. From the hand
  test of `cycle land`:

  - A local Land fast-forwards a target that is not on `origin`, the published check being the
    push's, `--push`'s alone, where today it refuses "is not on origin, so a Land has nothing
    published to fast-forward from". Found again in tv0 by vc-x1-dev 0.85.41-5 on `bug5-target`
    (findings 1, 2026-12-06), where the refusal's first suggestion, `cycle push -s b` "when it is a
    Land made here", reads oddly before any Land is made: a refusal kept for `--push` says why.
  - `-h` names both ends: the target fast-forwarded to the cycle's bookmark, the slug of the title
    in `TODO.md > ## Closed` or `--bookmark NAME`, which is then deleted, and points at `--dry-run`,
    which prints the resolved source. The source may be given, `cycle land <target> [REV]`, as
    `cycle ff` takes it.
  - The install hint is read from `CONTRIBUTING.md > ## Tasks`, and left out when the project has no
    install task, where today it names `cargo xtask install --release` in every project. `cycle
    close --squash`'s "run `cargo xtask validate`, then `cargo xtask install`, again" is read the
    same way: tv0, whose one member is `xtask`, has neither (findings 3, 2026-12-06).
  - The Land ends with a labelled list in place of commands in sentences, the undo given in the
    workspace's scope, `-s w` in a dual one, not `-s p -R <path>`, and the cleanup saying it removes
    the bookmark from `origin` too, so the undo's "locally" reads against it:

    ```
    next:
      publish:  vc-x1 cycle push -s b
      cleanup:  vc-x1 bookmark delete <bookmark> -s w --push
      undo:     vc-x1 bookmark create <bookmark> <commit> -s w
    ```

### fix: bash-guard catches an accidental whole-output command

(From a look at the session logs, wink, 2026-12-06.) A session's jsonl holds every Bash output
twice, the message and its `toolUseResult`, so an unbounded output is paid for twice. In
`5b72d153` (9.1 MB), two bare `cargo xtask validate --fast` runs logged 62,564 bytes each against
about 1.8 KB for a tailed one, and whole-file reads, `cat`, a wide `sed -n`, or several reads
bundled into one command, were the largest controllable share, `sed -n` alone 670 KB. The
Long-output rule already asks for `tee tmp/last.log | tail -25`, and `bash-guard.sh` misses both
slips, since it denies only a `cargo` or `vc-x1` command piped into `tail` without `pipefail`. About
half the file is the harness's own records, prompt snapshots and api-request entries, which no rule
reaches.

- **Solution**, open: `bash-guard.sh` denies a bare `cargo xtask validate`, `cargo test`, or
  `cargo build`, its message giving the tee-and-tail form, and denies or warns on a `cat` of a file
  over a size threshold, its message naming the Read tool's slice or `sed -n` of a range. We think a
  warning is enough for the reads, since a whole small file is often what is wanted.

### feat: a cycle continues on the branch of a closed draft

(From **feat: cycle ff is the step, land the sequence**, a hand test of `cycle squash`.) `cycle plan
start --bookmark <NAME>` refuses a bookmark that exists, "open moves none", so a cycle cannot
continue on the branch of a cycle closed and not landed, and the refusal is by design.

- **Solution**, open: a new opening taken on the closed draft's bookmark, which settles where the
  opening sits, on the closing or beside it, which bookmark lands, and whether the two cycles land
  as one or in order.

### fix: sync names the repos its summary counts

(From **feat: cycle ff is the step, land the sequence**, a hand test of `cycle squash`.) `sync -s b`
with work in the work `@` and `origin` unmoved settles the work repo, leaving it untouched under a
line easy to miss, and then says "1 repo is up to date, nothing to sync" of the agent repo alone, so
it reads as the agent repo skipped. `--dry-run` reported both. tv0 met it again with a clean work
`@` and a local bookmark ahead of `origin`, "local work left untouched: bookmark ... has commits
origin does not" then "1 repo is up to date, nothing to sync", so any local work that settles a
repo does it, not a dirty `@` alone (`m-16-0`, finding 3, 2026-12-07).

- **Solution**: the summary names each repo and says the settled one was left as it is, the counts
  then matching the repos the scope names.

### feat: a closed draft's conversion takes edits in @

(From **feat: cycle ff is the step, land the sequence**, a hand test of `cycle squash`.) `cycle
squash` and `cycle close --squash` convert a closed draft from an empty `@`, so the record, whose
prose still describes the shape before the conversion, a trapezoid and its target, cannot be
corrected in the same step. The land rung's warning says so, and this takes the edits: the work `@`
folded into the one commit, its edits limited to the record or not.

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
  on what `vc-dr-apply` does and the script retires, now **feat: a workspace made by init --from is a set, and
  vc-dr-apply retires**. Whether `agent-files copy` folds in too is settled then.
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
- Weighed again at **feat: cycle ff is the step, land the sequence**'s opening, a command line of
  steps as a series of positionals, `vc-x1 cycle close main ff push`: a token that is a stage name
  starts the next step, each step's options scoped to it and parsed as the stage alone, the order
  checked against the Land's and refused when out of it, the target given once, and tab completion
  offering the stages that may come next, so a Land is one positional and tabs. Form A, stages as
  flags, was kept there, and this is the series' record.
- One report at the end says where the cycle stands, the carried rung **feat: close, land, and push
  say where the cycle stands**.
- The existing combined flags become stage flags, or retire. It subsumes the composing rungs of
  **close, land, and push compose with testing, to re-deliberate**, **feat: land takes @- and the
  work scope by default**, **feat: a push to a release bookmark seals the cycle**, and **fix:
  testing leaves a cycle able to continue**, and the one-command half of **The Land is one command,
  agent-files v0.3.1-3**, and **A command is a noun and its verbs** names its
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
    the bookmark advanced must be at or below the commit. `commit -r <rev> --no-move` stamps a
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
  go after checking which siblings name it. vc-x1 names none of them since **feat: vc-x1-template
  is removed**, and `[family] template` left at **feat: the family leaves the committed config**,
  `agent-files copy` and `diff` taking a DIR or `[agent-files.*] dir`.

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

### init and clone take --custom

(wink + agent, 2026-10-17) With `custom.md` uncommitted, a fresh `init` or `clone` has none, and its
first session starts without the family's layer.

- `--custom <path>` copies the file at `<path>` into the new workspace as `custom.md`.
- We think a member's `custom.md` is mostly a pointer into the family's shared layer, so a copy
  rarely drifts, and an `update` subcommand that copies it again waits for a case that needs it.
- Follows the cycle **agent-files(proposal): v0.3.0**, which made `custom.md` optional.

### The CLI smoke tests need no jj repo

(wink + agent, 2026-10-18) Three tests in `tests/smoke.rs`, `cli_smoke.rs` until 0.87.1,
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

### check markdown has two known issues, and no validation runs it

(wink + agent, 2026-10-13) `vc-x1 check markdown`, `check anchors` until 0.87.1, over the whole
work-repo reports a duplicate anchor no link names, and it skips every cross-file link, so it is in
no validation and a rung's broken link fails nothing. The issues are one entry, each a bullet. Two
more, a heading's code span slugged without its text and a citation hidden after a wrapped code
span, were fixed by **fix: check anchors pairs a wrapped code span** (2026-12-10).

- **No validation runs it** (wink + agent, 2026-11-18, from **feat: the project's tasks move to
  cargo xtask**). It failed here with 4 problems and nothing noticed. It passes since **docs: a code
  span stays on one line** (2026-12-11). Open: whether the validation in `./Cargo.toml` runs it, so
  it stays passing.
- A duplicate `#summary` that no link names, in `notes/design-cli/por-dual-parity-audit.md`, the
  first issue below, was the live case at 0.87.1-5, and passes since the second was renamed.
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
- (2026-12-16) `[family]` left the config at **feat: the family leaves the committed config**, and
  `[family] messages` with it, so the repo is found as [Durable messaging between
  projects](#durable-messaging-between-projects) has it, its URL in `CONTRIBUTING.md > ## Agents`
  and its clone in `tmp-durable/`.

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

(wink, 2026-10-09) The agent-repo's directory is whatever `repos.agent-dir` names, `.agent-session`
by default, and `.claude` is still written as if it were the name: 57 mentions in `README.md` and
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
  bot](#the-code-says-agent-where-it-still-says-bot) and
  [feat: the repos keys are work-dir and agent-dir](#feat-the-repos-keys-are-work-dir-and-agent-dir) touch the same
  lines, so the three are ordered or folded into one program before any opens.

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

### Commit titles carry no scope, the set's own aside

(wink, 2026-09-17, reworded 2026-12-14)
[Conventional commit scopes](agent-data/prose.md#conventional-commit-scopes) asks a title's scope
for a component name, and
[Conventional-commit shape](agent-data/prose.md#conventional-commit-shape-ladder--commit) offers
`feat(push): ...` as its example. A scope repeats what the description already says, and a cycle is
collected by the greppable stem its titles share rather than by the scope. The slot earns its place
only where it collects a recurring thread, today the set's own titles,
`chore(agent-files): adopt vX.Y.Z` and `chore(agent-files): propose vX.Y.Z`. The change: other
titles carry no scope, and the shape section's example loses one. `prose.md` is a universal file,
so this runs as a `chore(agent-files): propose vX.Y.Z` cycle that bumps the set version.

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

- (2026-12-16) `[family]` left the config at **feat: the family leaves the committed config**, and
  `[family] messages` with it, so the repo is found as [Durable messaging between
  projects](#durable-messaging-between-projects) has it, its URL in `CONTRIBUTING.md > ## Agents`
  and its clone in `tmp-durable/`.

### sync clones a declared but absent agent-repo

(wink, 2026-09-06) A dual clone that stops because the cloned config declares no agent side
leaves a POR, and today the recovery after fixing the field is a by-hand clone of the derived
`.claude` remote into the directory the field names, then `vc-x1 symlink`. Sync already resolves
its repo set from the config on disk, so a declared `repos.agent-dir` whose directory does not exist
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
  old keys rejected with a fix-it, with a line in `vc-config.md`'s `## History`.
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

The markdown carrier landed and the rest of the config subcommand's work was spread across several
entries. They share one surface, one schema and one set of tests, so they run as one program rather
than several rankings. Sub-entries keep their bold titles, so a citation by title still resolves.
What `vc-x1 config` prints is an entry of its own, [vc-x1 config and init write a simple
config](#vc-x1-config-and-init-write-a-simple-config).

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
user, so the agent-files fit anyone's repo as well as wink's.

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

(wink + agent, 2026-10-22) What is left of it is showing the values in effect, `--toml`, and whether
the simple form is still wanted. The cycle **feat: every config listing shares one renderer** gave
`init`, the model, and `vc-x1 config` one form, an entry per table, every key in it, and ships the
renderer in the binary (2026-12-13). The rest is as written at 0.85.7-6:

`vc-x1 config work` names the workspace's file and then prints the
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
- The current output, the six lines per key, goes. `check config` is unchanged.
- **One side's file at a time, and one that can be kept** (io-uring-x1, 2026-12-14, `m-17-4`, and
  wink, 2026-08-21). Bare `vc-x1 config` prints both repos' files in one output, which saved as one
  file defines `[repos]` twice, with two values. Each also opens by naming this machine's path and
  saying that settings made since are not shown, a line to edit out of a file that is kept.
  `-s work` and `-s agent` print one each, the way until then.
  - **Solution**, open: the default is one side, or both are written by an `--output` to a file
    each, and the opening line goes to stderr or is left out of what is written.
- **A path given must exist** (wink, 2026-08-21, confirmed 2026-12-14 at 0.87.5). Done for `config
  check`, `config current`, and `config merge` by **feat: breaking config changes**, a missing path a
  finding or an error.
  - A path that is a directory, `.agent-session` or `../iiac-perf`, resolved to that side's config
    file by `config_md::vc_config_path`. Today it fails with "Is a directory".
- **`--toml` of a file prints what its fences hold** (iiac-perf + agent, 2026-08-12). Done as
  `config current -k toml` by **feat: breaking config changes**. Nothing
  answers "what do these fences concatenate to?", the question a parse error raises. The `md_fence`
  filter runs over the file and its result is printed verbatim, blanks included, so a line number in
  an error is the source's. It is one file's text before any parse, where `--toml` above is the
  config in effect, so the two need two names, and neither is "resolved", which this command already
  uses for the layered values.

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

### feat: validation defaults of your own, for every project

(wink + agent, 2026-12-11, from **chore: retirements, help, and code spans**.) A developer may want
validation lists of their own across their projects, set once. A user-level file, `xtask`'s own,
say `~/.config/xtask/config.toml` or under `$XDG_CONFIG_HOME`, holds `validate-smoke`,
`validate-fast`, and `validate-full` in the defaults file's syntax, between xtask's built-in
defaults and the project's `Cargo.toml`, the project winning, since its lists are its gate.

- `cargo xtask validate list` names each level's source: built-in, the personal file, or
  `Cargo.toml`, so a run that differs between two people says why.
- The cost: a project that sets no list validates differently for each person, so one whose
  validation gates its Land pins its lists in `Cargo.toml`.
- It is xtask's file, not vc-x1's config, since xtask runs where vc-x1 is not.

### feat: a passive merge can comment out keys set to their default

(wink + agent, 2026-12-16) A config written with active defaults sets nearly every key, so after
`config.defaults` is made `passive` a `config merge` keeps every one set, since it keeps all a file
sets, and the file follows vc-x1's defaults again only when each line is commented by hand, from
`config show`'s default file in the three-way view. Found trying **feat: breaking config changes**'s
passive mode on this workspace.

- An option on `merge` and `show`, its name open (wink proposed `--override default|master`, and
  `--unpin-defaults` or a third mode, `--defaults passive-strict`, were weighed), under which a
  passive merge writes a key the file sets to exactly its current default commented, as if unset.
- A key set to any other value stays set, a choice. The cost: a key set to its default on purpose is
  commented too, which the option says it accepts.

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
carries values that are wrong in its new home. Define `workspace` as the offset from a config to the
workspace root and anchor `[repos] work-dir` and `[repos] agent-dir` to that instead, so the table
is shareable and only the one `workspace` line is per-clone. It also collapses two rules into one:
root-finding (the nearest config's `[repos] work-dir`) and side detection (the entry resolving to
its own directory) are separate traversals over the same three values today, and four defects in
**agent-files(proposal): v0.2.2** came from prose describing that pair and confusing it.

- `workspace` must be readable with no other knowledge, since it is what tells a reader which side
  it is on, so it cannot depend on side detection. We think that means it replaces
  `[repos] work-dir` rather than sitting beside it, keeping both being a way to keep both rules
  under new names.
- Ship it with a `[repos] work-dir` fallback as a migration window, converting all three family
  repos in the same cycle, and delete the fallback in a second one. A fallback left standing makes
  three rules where there were two, which is the surface the change exists to shrink.
- The gain is not identical configs: a file has to know where it sits, so one line always differs.
  The gain is that it is one named line and the rest of the table is shared.
- Related: `orepo:`, [Cross-repo linking](agent-data/jj.md#cross-repo-linking-ochid-trailers). An anchored `[repos]` would let a
  trailer prefix be derived rather than the constant it is now.

## Closed

The last cycle's finished record, moved here whole by its closing commit and deleted by the next
opening ([Cycle-record](AGENTS.md#cycle-record)).

### feat: breaking config changes

#### Problem

A config that predates a change to vc-x1 is brought up to date by hand, from what `vc-x1 check
config` reports or the model says, and the family's four members' configs hold 2 to 9 problems
each (2026-12-12). Two breaking changes are wanted besides, `[family]` leaving the config and the
`repos` keys renamed, and each would be a third and fourth round of hand edits in every member. Two
smaller config faults sit beside them: nothing checks `[remote] agent-repo`, and `agent-files diff`
and `copy` take as flags the directory they cannot run without, while their help shows it as an
operand.

#### Solution

One cycle carries the breaking changes, so each member updates once, against one version, by hand,
from what `config check` reports and `config merge` prints.

- `config` is a noun and its verbs, `config current` printing the files, `config default` a config
  at its defaults, `config merge` a config over them, `config show` all three, and `config check`
  from `check config`, the old names gone.
- `config check` compares the agent-repo's URL, as `clone` makes it, with the agent-repo's
  `origin`.
- `[family]` leaves the config, the schema, and the code that reads it, and `agent-files diff` and
  `copy` then take both directories as positionals every run, `--from` and `--to` gone.
- Every config vc-x1 writes ends with a `## History` section, compiled into the binary, that says
  what each version added, renamed, or removed, and `config check` names the command that prints it.
- `repos.work` and `repos.agent` become `repos.work-dir` and `repos.agent-dir`, and the old names
  are still read, with a warning, for 10 minor versions or a year, whichever is longer. A
  `[workspace]` config, the form before 0.76.0, is read the same way, as `[repos]`.
- A table vc-x1 does not know is reported, as a key is, and `vc-x1-template`, which no adopter
  starts from, is gone from the code and docs.
- Beside the cycle's subject: a second bookmark on a descendant of a cycle's last commit no longer
  makes vc-x1 count no commits in the cycle, found setting work aside at the end.

#### Acceptance check

- A copy of a family member's stale config, updated by hand from `config check` and `config merge`
  alone, with no other document read, leaves `config check` reporting no problem.
- A workspace whose two configs use `repos.work` and `repos.agent` runs every command, `clone` of it
  included, with one warning a file naming the new keys, and `config check` reports each old name.
- A config with `[family]` gets unknown-key findings and a line naming the command that prints the
  history.
- `vc-x1 agent-files diff ../<adopter> .` and `copy ../<adopter> .` run as their help shows, and
  one operand or `--from` is clap's error.
- `config current`, `config default`, `config merge`, and `config check` run, and `vc-x1 check
  config` and a bare `vc-x1 config` are clap's error.
- `config check` in a scratch workspace whose agent-repo `origin` differs from the URL `clone`
  would make reports it, and the vc-x1 workspace reports nothing.

Passed, each of the six, at the closing (2026-12-18), by `vc-x1-dev 0.87.7-10`, in a scratch copy of
io-uring-x1, whose two configs used `repos.work` and `repos.agent` and held `[family]`:

- `config check` there reported 17 problems, each old name, `[family]` as an unknown table, and the
  line naming the command that prints the history. Each config replaced by what `config merge`
  wrote, `-s a` for the agent's, `config check -s b` reported none.
- `status` and `sync --dry-run` ran there with the old names, one warning a file, and `clone` by the
  fixture test `clone_reads_old_key_names`.
- `agent-files diff` and `copy` ran with two operands, `diff` exiting 1 as it does when files
  differ, and one operand or `--from` was clap's error.
- The config verbs ran, `check config` and a bare `config` clap's errors.
- `[remote] agent-repo` set to a wrong name there was reported, with both URLs, and `config check
  -s all` in this workspace reported no problem.

#### Deliberation

- **Bundled**: the five Todo entries are one cycle (wink, 2026-12-15).
  - The breaking ones ask for it: `[family]` leaves and the keys are renamed in one version, so a
    member updates once and not twice.
  - The check and the positionals touch the same code, `check config` and the `agent-files`
    directory fallback that `family.template` feeds, and ride along cheaply.
  - Left out: **Every command finds the repos from the configs, and none assumes nesting** and
    **feat: a workspace is restored from its agent-repo**, which are commands' behaviour, not the
    config's shape.
  - Cost: a long ladder. The split, if it grows, is after the positionals rung, landing the first
    five rungs alone.
- **The config rename**: `config current`, `default`, `merge`, and `check` are a rung of this cycle, taken from **A
  command is a noun and its verbs**, the rest of which stays in `## Todo` (wink, 2026-12-15).
  - The fix-its and docs this cycle writes name the new names from the start.
  - Cost: a breaking rename of two commands on top of the config's, so users relearn once.
- **Version**: 0.87.7, a patch bump though the cycle breaks configs (wink, 2026-12-15).
- **Title**: `feat: breaking config changes`, the breaking changes being what a member must act on
  (wink, 2026-12-15).
- **No `config update`**: the plan had a command that applied each change, driven by a history in the
  schema. It is dropped (wink, 2026-12-17), as too much for the few configs there are: `config
  check` says what is unknown, `config merge` prints the updated file, and a History section says
  why.
  - The History is in the config itself and not only in `vc-config.md`, since a user may have the
    binary and no clone, or no network.
  - It may grow burdensome, at a few lines a version in every config, and can change then.
- **An old config still works** (wink, 2026-12-17): the plan refused the old `repos` keys with a
  fix-it, as `repos.bot` was at 0.80.0. Someone who installs only the latest vc-x1 would then have a
  workspace where nothing runs, and a `clone` that stops halfway.
  - A command that renames the keys in the file was weighed, and is `config update` again. Reading
    the old names needs no command and changes no file.
  - The loader gives an old name's value to the new one, so no other code knows the old names.
  - How far back is wink's: 10 minors or a year, whichever reaches further. The rule is in
    `agent-data/code.md`, **vc-x1's config compatibility**.
- **The agent-files change**: `AGENTS.md`, `agent-data/jj.md`, `agent-data/versioning.md`, and
  `agent-data/code.md` name what changes, so the cycle edits them locally. We think the
  agent-files version is bumped by the proposal cycle that carries them to adopters, not here.

#### Rungs

The rung subsections, in the ladder's order. The ladder itself is in `zTOC.md > ## Ladder`.

##### feat: breaking config changes (opening)

The cycle's first commit, carrying its plan: the bookmark, the last cycle's record deleted, and the
five Todo entries moved into this block.

##### feat: the config verbs

`config` becomes a noun and its verbs: `config current` prints the config files, `config default` a
config at its defaults, `config merge` a config's values over them, and `config check` is `check
config`, each old name clap's error, `vc-x1 config` among them, the rule since **chore: retirements,
help, and code spans**. Every doc naming them changes with them, `vc-config.md` among them, which
still names `config --validate`, and `check --help` stops listing `config`. From **A command is a
noun and its verbs**, its `config show|check` bullet.

- `config` is a group, `ConfigGroupArgs` in `src/config_cmd.rs`, `current` in
  `src/config_cmd/current.rs`, and `check`'s code stays in `src/check/config.rs`, only its variant
  moving out of `check`.
- `current`, `default`, and `merge` each print a whole file, so any diff tool compares two of them,
  wink's call (2026-12-16): `meld <(vc-x1 config current) <(vc-x1 config merge)` shows what a config
  leaves at its default, and the merged file is one to take entries from. `default` is `merge` with
  the config absent, one function, `render_merged`, so the two cannot drift, and a config that does
  not exist merges to the defaults.
  - `default` sets each key that has a default to it and shows one with none at its example,
    commented, so a required key with no default, `repos.work`, is commented: a merge never invents
    a value. A repo's config is in markdown, the entries `init` writes, and the user config in TOML,
    a `<placeholder>` table's header commented, since it is no TOML key.
  - `merge` keeps every key the config sets: one it may not hold under `# not one of this config's
    keys`, in its table, or in a table of its own after the rest, a key in no table before every
    table, and a dynamic key's instance, `[repo.category] rust`, as it is. A path merges that file,
    `-s` saying which config it is. A key with no default lists its example whether it is set or
    not, so a merge keeps the `- example:` line a set key's entry has, wink's call (2026-12-16), in
    every entry, `init`'s config and the model among them.
  - Tried and replaced within the rung, a first `show`, printing the files, now `current`, and
    `schema`, which listed a config's keys at sample values, `-k md|toml|schema` its form, `schema`
    being `vc-config.md`'s definitions rebuilt, `--list` numbering the keys and `[KEY]...` picking
    them. Too many forms for what one file and a diff tool show, wink's call (2026-12-16). Before
    that, `-k work|agent|user|all`, which read "kind" as which config where wink meant the form, and
    `--user` and `--all` flags beside `-s`, two flags answering the one question `-s` does.
- `config show` shows a config three ways, `current`, `merge`, and `default`, in that order, wink's
  call (2026-12-16): alone under a heading each, with `-o DIR` a file each, `work.current.md`,
  `work.merge.md`, and `work.default.md`, for `meld`'s three-way view, whose middle is the file to
  edit into the new config. A config with no file has no current and no merge, its default alone.
  Named `show`, which no release carried, rather than `export`, since it prints too, or
  `show-all`, whose `all` is `-s all`'s, and settable by `config.show.scope`.
- `init` writes the merge of its own keys over the defaults, and `vc-config-model.md` is `config
  default -s work`'s file, one renderer for `init`, the model, `default`, and `merge`, wink's call
  (2026-12-16): every key with a default set, so the user, not vc-x1's maintainer, owns the
  defaults, a changed default reaching a config by `config show`'s three-way diff, not silently.
  Weighed: defaults commented, as `init` wrote them, which follows vc-x1 but loses that control.
- `config.defaults = "active" | "passive"`, and `--defaults` on `init`, `default`, `merge`, and
  `show`, choose how a key the config does not set is written, set to its default or commented at
  it, wink's call (2026-12-16). A key the config sets stays set in either, so passive keeps a value
  chosen by hand, and `merge --keep-unset`, considered for passive users, is not needed. The flag
  wins, then the work config, then the user config, then `active`. The test fixtures write passive,
  a minimal config the tests add keys to.
- Each generated config's intro says a set key is the file's own value, a commented one vc-x1's
  default, and what `config.defaults` chooses, and the model's lead names `config default`.
- `-o PATH` writes in place of stdout on `current`, `default`, `merge`, and `show`, wink's call
  (2026-12-16): one config to PATH, or to its own name when PATH is a directory or ends in `/`, and
  several to a directory, made when missing, a file each, `work.md`, `agent.md`, and `user.toml`, so
  `meld tmp/current tmp/merge` compares every config at once. With `-o` `default` and `merge` take
  `both` and `all`. A file that exists takes `--force`, a config's own file is never written, and
  nothing is written until every target is checked. A flag, not a positional, since `merge`'s
  positional is its input, and a directory of fixed names, not a base name, since two base names'
  files are no pair to a directory compare.
- `current` prints the file asked for and nothing else, wink's call (2026-12-15): a `show` that was
  given a file printed the schema for one, never the file. One file prints bare, so the output is
  the file, and several each under a heading. `-k toml` prints what a `.md` config's `toml` fences
  hold, every other line blank, so a parse error's line number is the file's, from **vc-x1 config
  and init write a simple config**, its `--toml` of a file bullet, and `-k md`, the default, the
  file as written.
- A bare `config` prints the group's help and exits non-zero, and `check config` is clap's
  unrecognized subcommand, each pinned by a test.
- `config check` reports each file under a heading, its label and path, its findings and its counts
  indented under it, the problems first, and ends with `config check summary:`, the problems first
  there too, a run with problems exiting non-zero with no `error:` line after it. A `warn:` whose
  message leads with spaces is indented with them, a rule of the logger's. From wink's hand test
  (2026-12-15): a run over both sides said "2 file(s)" and named neither. The agent side's label is
  `agent config`, not `bot config`.
- `--file` is gone, clap's error, the path a positional, wink's call (2026-12-15): `config current
  [PATH]...` and `config check [PATH]...`, any number, and `config merge [PATH]`. A path given that
  is not there is an error or a finding, where a side's absent file stays a skip, since `config
  check agent` now reads `agent` as a path.
- `-s` says where, on every `config` verb, wink's call (2026-12-15): `work`, `agent`, `both`,
  `user`, or `all`, or `w`, `a`, `b`, or `u`, `all` being all three, so the user config is reached by no
  path, which a user had to know. `user` and `all` are the `config` verbs' alone, every other
  command's `-s` naming repos. `default` and `merge` print one file to stdout, so without `-o` their
  scope names one config, `both` and `all` an error.
- `config check -s user` holds the user config to the user home's keys, and a missing user config is
  a note, as a repo's absent file is.
- Each verb defaults to the work config, settable by its own key, `config.current.scope`,
  `config.default.scope`, `config.merge.scope`, `config.show.scope`, and `config.check.scope`, any
  config scope, in the work config or the user config, the work config's winning, wink's call
  (2026-12-15). Weighed and set aside: built-in defaults that differ by verb, an exception with no
  rule behind it, a plural `configs` noun meaning both sides, a second spelling of `-s b` one typo
  from checking less, and one `config.scope` for every verb, which could not let them differ. A bare
  `config check` now covers the work config alone, the per-file report naming what it read, and `b`
  or `all` in `config.check.scope` widens it.
- The README's sections are `config current`, `config default`, `config merge`, `config show`, and
  `config check`, and every current mention is renamed: the code's messages and comments, the tests,
  the config intro `init` renders and the three configs holding it, `vc-config.md`'s stale `config
  --validate`, the `none` starter's `tasks.md`, the backlog, and the agent-files' `cycle-model.md`,
  `rationale.md`, and `hooks.sh`. Frozen history, the design notes, and the record text moved into
  this block keep the old names.
- Retitled from `refactor:`, its behaviour changed, and then from `feat: config show and config
  check`, once the verbs became `current`, `default`, `merge`, `show`, and `check`.

##### fix: the schema declares default.local-remotes

`init --local-remotes` and `repo delete` read the user config's `[default] local-remotes`
(`src/config.rs`), and `vc-config.md` has no section for it, so `config check --file
~/.config/vc-x1/config.toml` reports it unknown, from wink's hand test (2026-12-15). Its section is
written, home `user`, no default, and a test holds every key the loader reads to a section, so a key
cannot be read without being declared.

- `default.local-remotes` has its section in `vc-config.md`, home `user`, no default, its example
  `~/local-remotes`, read by `init --local-remotes` and `repo delete`.
- `every_key_the_loader_reads_is_declared` reads `load_from`'s own source for each key it reads by
  name and holds it to a section whose homes include the user config. Without the section it fails,
  naming the key. The `repo.*` and `account.*` keys, read by prefix, are dynamic sections already.

##### feat: config check checks the agent-repo remote

`config check` answers whether `clone` would find this workspace's agent-repo. From the Todo
**feat: check config compares agent-repo with its origin**:

(wink, 2026-12-12) `[remote] agent-repo` is what `clone` finds the agent-repo by, and nothing checks
it, so a wrong one is found on another machine, when a clone fails. `check config` answers whether
`clone` would find this workspace's agent-repo.

- It makes the URL as `clone` does, from the work-repo's `origin` and the key, or the name derived
  from `repos.agent` without one, and compares it with the agent-repo's `origin`. So it finds an
  agent-repo under another owner or host too, and tests the derived name.
- The https and ssh forms of one repo are equal, as `canonical_repo_url` has them.
- Nothing is compared when the agent-repo is absent or either repo has no `origin`.
- The eleven workspaces on wink's machine were compared by hand on 2026-12-12. All agree but the
  template, whose agent-repo is absent.

- `config check`'s work-side file check makes the URL by `clone`'s own `url::agent_url` and
  `url::derive_agent_repo`, and compares it with the agent-repo's `origin`, read by
  `jj::remote_url`. A mismatch is a finding naming the URL `clone` would fetch, the name and where
  it came from, and the `origin`. A name that cannot be derived is a finding too.
- Hosted URLs are compared by `canonical_repo_url`, and local paths, the fixtures' and
  `init --local-remotes`', as written, a trailing `/` aside.
- `agent_remote_mismatch` is the comparison apart from the reads, tested case by case, and a dual
  fixture checks the reads: its origins agree, a moved agent `origin` is one finding, and a removed
  one is not compared.

##### feat: the family leaves the committed config

`[family]` leaves the committed config, and nothing in vc-x1 reads a family. From the Todo **The
family leaves the committed config**:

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
- In the same version as the cycle's other breaking changes, so a member updates once (wink + agent,
  2026-12-12). What reads the table today:
  `agent-files diff` and `copy` for `template`, and a "kept" note of `repo rename` for `member`,
  whose section names an `agent-data/messaging.md` that is gone. `messages` is in no schema.

- `family.member` and `family.template` leave `vc-config.md`, so the schema and the model hold no
  `[family]`, and the work config's table goes.
- `agent-files diff` and `copy` take their directory from the operand or `[agent-files.*] dir`, the
  `family.template` fallback gone, and with neither the error names the key.
- A config still holding `[family]` gets an unknown-key finding for each key, as any key the schema
  does not hold does, and no retired-table entry, the history in **feat: a config carries its
  history** being where a removal is recorded (wink, 2026-12-16). No template is
  built in, a copy of the set being any adopter's, so the README's config tables keep no `[family]`
  bullet.
- `repo rename` no longer lists the family's name for the workspace as kept.
- `custom.md` is already outside the set, as the second bullet asks, since v0.3.0: `size` leaves it
  out, and `diff` and `copy` take it under `-c` and `agent-files.*.custom`. We think `size`
  counting it, the bullet's "a local file in the set's total", is not wanted, and it is left as is.
- The family's move to `../vc-x1-family` is done outside this repo, and the two entries naming
  `[family] messages` now say where the messages repo is found instead.
- A config that still holds `[family]` is read as before and not refused, its keys being unused.

##### feat: report unknown tables

`config check` reads a config as a flat list of keys, so a table header with no key under it, all
its keys commented, is never seen, and a typo such as `[agent-sesion]` passes until a key is
uncommented (wink, 2026-12-16).

- The reader keeps each fence's table headers, and `config check` reports a header no schema key
  is under as `unknown table [name]`, one finding, a dynamic table's placeholder matching any
  segment, `[account.<name>.repo]` for one.
- A table whose keys are already unknown is not reported twice.

- `toml_simple::toml_tables` lists a file's table headers as `toml_parse_all` reads them, a
  commented header and a `[` inside a multi-line array being none, and `config_md::load_file_tables`
  reads them from a config's fences.
- `config check` reports a header as `unknown table [name]` when no key the file sets is under it
  and no schema key for that side is, a `<placeholder>` segment matching any one, so an empty known
  table, `[xtask]` with its keys commented, is fine, and a work-side table on the agent side is
  unknown there.
- Every config the tests and this workspace hold passes as before, the user config included.

##### feat: vc-x1-template is removed

`vc-x1-template` is no template the tool knows, only a copy of the set wink kept, and vc-x1 still
names it: the README's `agent-files` examples and config example, `agent-files.copy.dir`'s example
in `vc-config.md` and so the model, and the `jj-tips.md` pointer under the README's further reading
(wink, 2026-12-16).

- The examples name an adopter's copy, `../iiac-perf`, and "the payload" goes from the
  `agent-files` text.
- `jj-tips.md`, the one thing the README reads from it, moves or its pointer goes.
- The Todo entry **vc-dr-apply.sh applies vc-x1's rules to a dual workspace**'s "What it retires"
  bullet is updated, its `[family] template` already gone.
- Removing the repo itself, `../vc-x1-template` and its remote, is wink's, outside this repo.

- The README's `agent-files` examples and config example, and `agent-files.copy.dir`'s example in
  `vc-config.md` and so the model, name `../iiac-perf`, a peer's copy, and "the payload" is gone,
  `copy --from . --to ../iiac-perf` sending this workspace's set to a peer.
- `jj-tips.md` stays with the template and goes with it (wink, 2026-12-16): `agent-data/jj.md`
  already holds its commands, its revset rules, and its trailers, and the jj docs and Steve
  Klabnik's tutorial its walkthroughs. The one fact `jj.md` lacked, why `gitk --all` shows more
  commits than `jj log`, `refs/jj/keep/*` holding each rewrite's old commit, opens its **Read a
  change in gitk at full context** section.
- The pointers go: `jj.md`'s **Revsets** named `jj-tips.md` "hosted once in the template
  repository", against `AGENTS.md`'s "no template repository", and `code.md` named the template's
  `CargoRust.toml`, and the README's further reading named it too.
- `jj.md` and `code.md` change, a pointer each and one paragraph, kept local with no agent-files
  version bump, a proposal not being needed for it.
- The Plain English experiment is added (wink, 2026-12-16): a [Plain
  English](agent-data/prose.md#plain-english) subsection under Prose form in `prose.md`, scoped to
  file and doc comments, with six checks and the `table_known` comment as its before and after, its
  why in `rationale.md`, and a clause on `AGENTS.md`'s Prose style line in the Rules index. An
  experiment is local by **Changing the agent-files**, so no version bump, and **docs: plain
  English becomes a rule** proposes it once it has been tried.
- Three doc comments in `src/check/config.rs` from **feat: report unknown tables**, `table_known`,
  the unknown-table bullet of `validate_file`, and `validate_reports_unknown_tables`, are rewritten
  in plain English, the first trial of **docs: plain English becomes a rule**, filed
  with **docs: convert the doc comments to plain English** (wink, 2026-12-16).

##### fix: agent-files diff and copy take positionals

`agent-files diff [A] [B]` and `copy [SRC] [DST]`, as their help already says, with
`family.template` gone from the fallbacks. From the Todo **fix: agent-files diff and copy take their
directories as positionals**:

(wink + agent, 2026-12-15, after **feat: every required argument is a positional**.) `agent-files
diff` and `copy` take their directories as `--from` and `--to`, and `--from` is required in fact:
without it the config's `agent-files.{diff,copy}.dir`, else `family.template`, gives it, else the
command errors. The cycle left it a flag since clap sees an `Option`. Their long help already
describes operands, "With one operand it is SRC", `copy ../x` and `copy . ../x`, which the usage,
`vc-x1 agent-files copy [OPTIONS]`, refuses, so the help and the code disagree today.

- `copy [SRC] [DST]` and `diff [A] [B]`, optional positionals with the same fallbacks, one operand
  being the source and the workspace the other, as the help says, in `src/agent_files/copy.rs` and
  `src/agent_files/diff.rs`.
- `--from` and `--to` go, an old name getting clap's error as since **chore: retirements, help, and
  code spans**, and every doc and test naming them changes with them, `README.md` (7 places) and
  `agent-data/versioning.md` (2) among them, the second a change to the agent-files. A closed
  record or a `notes/agent-files-size.md` row that names them stays as written.
- The rule it applies, a value whose absence is an error being required whatever its fallbacks, goes
  into `agent-data/code.md`'s **vc-x1's command shape** with
  [A command is a noun and its verbs](#a-command-is-a-noun-and-its-verbs)'s, so other commands with
  a config-backed required value are found by the same sweep.

- `diff A B` and `copy SRC DST` take both directories every run, `.` naming this one. A test run
  from the directory above two repos, `diff io-uring-x1` with `[agent-files.diff] dir` in the user
  config, showed what a default costs: that config is never read, and which side one operand fills
  depends on whether there is a workspace around it. So the defaults went rather than growing a
  rule, and the source-key ideas are the Todo **feat: agent-files names the copy a project follows**.
- `--from`, `--to`, and `--no-custom` are clap's error, `--no-custom` having had only the config's
  `custom` to override. The parse tests check one operand, two, a third, and each retired flag.
- The four `agent-files.{diff,copy}.{dir,custom}` keys are gone from the schema, `.vc-config.md`,
  and the model, with `config_at` and the resolvers that read them, so a config still holding them
  gets unknown-key findings, as `[family]` does. `squash-push.yes` is the bad-bool test's key now.
- The long help, `README.md`, `CONTRIBUTING.md`, and `agent-data/versioning.md` show the two-operand
  forms, an adoption's copy and check being `copy <src> .` and `diff <src> .`.
- The rule is in `agent-data/code.md`'s **vc-x1's command shape**: a value the command cannot run
  without is a positional, even when a config key or the workspace can supply it, and a fallback is
  added only when it is needed.

##### feat: a config carries its history

Planned as **feat: config update brings a config up to date**, and made smaller: a config says what
changed, and is updated by hand. See **No `config update`** in the [Deliberation](#deliberation).

- `vc-config.md` ends with `## History`, what each version added, renamed, or removed, from 0.80.0,
  taken from the file's own commits. `build.rs` compiles its text in as `HISTORY`, and fails the
  build when the section is missing, is empty, or holds a fence, which another config would read as
  configuration.
- Every config vc-x1 writes ends with it, `init`'s, `config default`'s, `config merge`'s, and
  `config show`'s, in the user config as comments. This repo's `.vc-config.md` and the model have it.
- `config check` counts the unknown keys and tables, and when there are any says that `config merge`
  prints the history.
- The retired tables, `[validate]`, `[build]`, `[install]`, and `[profile.*]`, are unknown keys like
  any other, one finding per key where each table was one, and the history says what replaced them.
- `README.md` gains **Bringing a config up to date**, the three commands in order.
- The refusals in `src/legacy_vc_config.rs` stay, since a config they refuse names no repos and no
  command can run on it.

##### feat: the repos keys are work-dir and agent-dir

The `repos` keys renamed. From the Todo **feat: the repos keys are work-dir and agent-dir**:

(wink, 2026-09-02, 2026-09-21, wink + agent, 2026-12-12) `repos.agent` holds the agent-repo's
directory, while `[remote] agent-repo` holds its name on the remote, and the flag that sets the
directory is `--agent-dir`. A key's leaf is its flag's long name everywhere else. So `repos.agent`
becomes `repos.agent-dir`, and `repos.work` becomes `repos.work-dir` with it.

- Both, though `repos.work` has no flag: each is a directory, and `work` beside `agent-dir` reads as
  two kinds of thing. Every config changes for the one, so the other costs little now and a second
  breaking change later.
- Directly after [feat: a config carries its history](#feat-a-config-carries-its-history), with a line
  in the history, and landed before the family updates, so each member updates once and not twice
  (wink, 2026-12-12).
- Not breaking for a reader of an old config: the old names are read, with a warning. See **An old
  config still works** in the [Deliberation](#deliberation).
- One way: an older `vc-x1` reads no updated config, so each machine's is upgraded first.
- `AGENTS.md` and `agent-data/jj.md` name `[repos] work` and `[repos] agent`, so the cycle changes
  the agent-files, and a member's copy names the old keys until it adopts them.

What changed:

- The two keys are `repos.work-dir` and `repos.agent-dir` in the schema, in what `init` writes, in
  what `repo rename` and adoption edit, and in this workspace's own two configs.
- `src/config_renames.rs` is the table of renamed keys, the `bot` names of 0.80.0 among them, and
  `load_file` applies it to every config it loads, the user's included. `reject_old_agent_keys`, and
  its refusal, are gone.
- A run warns once for each file, as it ends, since one run reads a config many times.
- `config check` reports each old name with its new one and goes on to its other checks, and
  `config merge` prints the value under the new name.
- A key set under both names is refused, since either value may be the one meant.
- `clone` gets the agent-repo of a work-repo whose config has old names, and `repo rename` edits a
  path under whichever name the file has. `scripts/vc-dr-apply.sh` reads either.
- The rule, and how long an old name is read, is in `agent-data/code.md`.
- A `[workspace]` config, the form before 0.76.0, is read as `[repos]` the same way, its side known
  from its `path`, or in 0.75.x from where its file is. `src/legacy_vc_config.rs`, which refused it,
  is gone, with the fallbacks in `clone`, `symlink`, and the root search that read it there.
- A renamed table whose keys are commented out, `[bot-session]`, is reported with its new name, not
  as unknown.
- The history gains 0.76.0, `[workspace]` to `[repos]`, and 0.80.6, `[agent-session]` leaving the
  agent-repo's config.
- Tried on the 119 configs under `~/data/prgs`, March to December 2026, by a read-only script,
  which found the `[workspace]` gap, the commented-out table, and the history's two missing lines. A
  general script and the record of the run are set aside in a local commit, named in Todo 1.
- `AGENTS.md`, `agent-data/jj.md`, and `agent-data/rationale.md` name the new keys.

##### fix: a bookmark on a child commit leaves the cycle's commits counted

(wink + agent, 2026-12-18) The best finding of the config-corpus work at the end of **feat: breaking
config changes**.

What happened:

- The cycle's bookmark, `feat-breaking-config-changes`, was on rung 9's commit. The cycle had 10
  commits, the opening and rungs 1 to 9.
- We made one more commit, a child of rung 9's commit, and put a second local bookmark on it,
  `config-corpus`. Nothing else changed.
- `cycle status` then printed "commits: 0 on the branch". `cycle ladder` printed no rung as
  `(done)`. `cycle close` counts the commits the same way, so the cycle could not be closed.

Why:

- vc-x1 has no list of a cycle's commits. It works them out each time, by this rule in
  `branch_revset`, `src/cycle.rs`: take every ancestor of the cycle's bookmark, then remove every
  ancestor of any other local bookmark.
- The rule is written for one case: the other bookmark is `main`, on an ancestor of the cycle's
  commits. Removing `main`'s ancestors leaves exactly the cycle's commits.
- `config-corpus` is on a descendant of the cycle's commits. Every commit of the cycle is one of its
  ancestors, so the rule removes them all, and the count is 0.
- A rung is printed `(done)` when a commit in that count has its title. With a count of 0, no rung is
  `(done)`. The markers are not stored, so writing them by hand fixes nothing.

The fix:

- Remove the ancestors of another bookmark only when that bookmark is not on a descendant of the
  cycle's bookmark. In the rule, `bookmarks()` becomes `bookmarks() ~ <the cycle's bookmark>::`.
- A test makes a cycle, puts a second bookmark on a child of its last commit, and checks the count.
- Look for the same mistake in the other rules that work out a cycle's first commit, its last
  commit, and its target. Each was written for the commits vc-x1 makes, and a commit or bookmark
  made by hand may break it the same way.

What changed:

- The rule in `branch_revset` is the fix above, one revset changed.
- `status_says_where_the_cycle_stands` sets work aside as we did, a second bookmark on a child of
  the cycle's last commit, and checks the count, then closes and lands the cycle with that bookmark
  still there. With the old rule it fails with the "0 on the branch" we saw.
- The fix is partial. `rung next` refused to start this rung until the fixed build ran it. Then this
  rung's own commit, a second child of rung 9's commit, left `config-corpus` on a sibling of the
  cycle's last commit, not a descendant, and the count fell to 1, this commit alone.
- The graph alone cannot tell a bookmark set aside from inside a cycle from a `main` that moved on
  after the cycle began: each is on a commit that is no ancestor and no descendant of the cycle's
  last. The whole fix is the `## Todo` entry
  **fix: a cycle's commits are counted from its opening commit**.
- So the cycle closes with the bookmark `config-corpus` deleted and its commit kept, the
  continuation notes saying how to make it again.
- The other rules were read, and none changed:
  - `rung squash` and `cycle close --squash` take a closing with another bookmark on it or on a
    descendant as landed, and refuse to rewrite it. Work set aside on a child of a closing would be
    refused the same way, and the refusal says "landed", which would be wrong. No one has hit it.
  - Finding a cycle's bookmark from its opening, used after a retitle, gives up when two bookmarks
    are on the opening's descendants, and the refusal asks for `--bookmark`.

##### feat: breaking config changes (closing)

Closing out the cycle.

- The acceptance check passed, its six results under **Acceptance check**.
- The cycle closes without its last planned rung, a script that tries vc-x1 on every config under a
  directory. Its work is set aside in a local commit, named in the continuation notes, and is
  replaced by `config survey` in the `## Todo` entry
  **feat: config is a program of its own, and a config's version is in its name**.
- What outlives the cycle is in the agent-files already: **vc-x1's config compatibility** in
  `agent-data/code.md`, and the history in `vc-config.md`.
- `notes/agent-files-size.md` has the cycle's row, 2305 lines, 67 more, the agent-files version
  still v0.3.4, since the proposal cycle bumps it.
- The continuation note stays, the set-aside commit having no bookmark until the Land.

# References

[50]: /notes/forks-multi-user.md
