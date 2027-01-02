# vc-x1

- [Overview](#overview)
- [Architecture](ARCHITECTURE.md)
- [Terminology](#terminology)
- [Getting started](#getting-started)
  - [What to install first](#what-to-install-first)
  - [Install vc-x1](#install-vc-x1)
  - [Shell completion](#shell-completion)
  - [Claude Code settings](#claude-code-settings)
  - [Starting a new dual-repo project](#starting-a-new-dual-repo-project)
  - [A first cycle](#a-first-cycle)
  - [Cycle examples](#cycle-examples)
  - [Updating](#updating)
  - [Updating other repos](#updating-other-repos)
- [Commands](#commands)
  - [agent-files](#agent-files)
    - [agent-files version](#agent-files-version)
    - [agent-files diff](#agent-files-diff)
    - [agent-files copy](#agent-files-copy)
    - [agent-files size](#agent-files-size)
  - [agent-repo](#agent-repo)
    - [agent-repo check](#agent-repo-check)
  - [agent-session](#agent-session)
  - [bookmark](#bookmark)
    - [bookmark list](#bookmark-list)
    - [bookmark create](#bookmark-create)
    - [bookmark move](#bookmark-move)
    - [bookmark rename](#bookmark-rename)
    - [bookmark delete](#bookmark-delete)
  - [check](#check)
  - [chid](#chid)
  - [clone](#clone)
  - [config](#config)
    - [config check](#config-check)
    - [config current](#config-current)
    - [config default](#config-default)
    - [config merge](#config-merge)
    - [config show](#config-show)
  - [cycle](#cycle)
    - [cycle plan](#cycle-plan)
    - [cycle plan start](#cycle-plan-start)
    - [cycle plan commit](#cycle-plan-commit)
    - [cycle ladder](#cycle-ladder)
    - [cycle status](#cycle-status)
    - [cycle close](#cycle-close)
    - [cycle squash](#cycle-squash)
    - [cycle land](#cycle-land)
    - [cycle ff](#cycle-ff)
    - [cycle push](#cycle-push)
  - [desc](#desc)
    - [desc check](#desc-check)
    - [desc fix](#desc-fix)
    - [desc show](#desc-show)
  - [init](#init)
    - [The config init writes](#the-config-init-writes)
    - [The file set](#the-file-set)
    - [A directory a Claude Code session was started in](#a-directory-a-claude-code-session-was-started-in)
  - [list](#list)
  - [lookup](#lookup)
  - [markdown](#markdown)
    - [markdown check](#markdown-check)
  - [merge](#merge)
  - [push](#push)
  - [repo](#repo)
    - [repo delete](#repo-delete)
    - [repo move](#repo-move)
    - [repo rename](#repo-rename)
  - [rung](#rung)
    - [rung next](#rung-next)
    - [rung stop](#rung-stop)
    - [rung commit](#rung-commit)
    - [rung link](#rung-link)
    - [rung squash](#rung-squash)
    - [rung describe](#rung-describe)
  - [show](#show)
  - [squash](#squash)
    - [squash --push](#squash---push)
  - [status](#status)
  - [symlink](#symlink)
    - [symlink create](#symlink-create)
  - [sync](#sync)
  - [todo](#todo)
    - [todo check](#todo-check)
  - [trailers](#trailers)
    - [trailers update](#trailers-update)
  - [version](#version)
  - [xtask](#xtask)
    - [xtask diff](#xtask-diff)
    - [xtask copy](#xtask-copy)
    - [Your own validation lists](#your-own-validation-lists)
  - [Retired: the task commands](#retired-the-task-commands)
- [Common to all commands](#common-to-all-commands)
  - [Flags mean the same everywhere](#flags-mean-the-same-everywhere)
  - [Revision and count](#revision-and-count)
  - [Multi-repo queries](#multi-repo-queries)
  - [Write scopes](#write-scopes)
  - [jj version gate](#jj-version-gate)
  - [jj config and the new-file size limit](#jj-config-and-the-new-file-size-limit)
  - [What vc-x1 records in jj's op log](#what-vc-x1-records-in-jjs-op-log)
- [Configuration](#configuration)
  - [Workspace config tables](#workspace-config-tables)
  - [vc-config.md (the schema prototype)](#vc-configmd-the-schema-prototype)
- [Cross-repo Linking with Git Trailers](#cross-repo-linking-with-git-trailers)
- [jj Tips for Git Users](#jj-tips-for-git-users)
- [The session lock](#the-session-lock)
- [Contributing](#contributing)
- [License](#license)

## Overview

This is experiment 1 that explores creating a Vibe Coding (vc) environment. We will investigate ways of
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

A vc-x1 workspace pairs two jj-git repos, the **work-repo** and the **agent-repo**, located by the
workspace's `.vc-config.md`:

- **work-repo**: the repo at the project root, holding the work product itself (source code, docs,
  the repo you would have anyway).
- **agent-repo**: the agent's session data (the conversation that produced the work), in the
  directory `.vc-config.md`'s `[repos] agent-dir` names, `.agent-session` inside the work-repo by
  default.
- **work** / **agent**: the two sides as roles, used wherever a command or doc needs to say which
  repo it means (e.g. `-s w` and `-s a`).

The agent side was called the bot, and its directory `.claude`, before 0.80.0, and an older
workspace still has that directory.

A few naming conventions this project keeps, to avoid ambiguous jargon:

- **path** is reserved for a filesystem location, qualified as **relative** or **absolute** when it
  matters (e.g. `../other`, `/home/you/repo`).
- a configuration setting is a **config key**, e.g. `agent-session.col-width` (its TOML table and key
  joined by `.`), not a "path".
- a datum in a transcript's `--fields` inventory is a **field**, e.g. `message.content[].type`, its
  levels joined by `.`, with `[]` marking array elements.

## Getting started

From nothing to a first change landed: the tools, vc-x1 itself, a project made of the two repos
with the agent-files in it, and one cycle. Each command's reference is its `--help`.

### What to install first

To use vc-x1:

- [git](https://git-scm.com/downloads), which jj stores its commits in and vc-x1 asks a remote
  with.
- [Rust](https://rustup.rs), by rustup, 1.97.1 or later, the version jj-lib 0.48 asks for, which
  brings `cargo`.
- A C compiler, `cc`, `gcc` or `clang` for one, which builds the cryptography that
  `markdown check --external` asks an `https` site with.
- [jj](https://jj-vcs.github.io/jj/latest/install-and-setup/), at the version vc-x1's jj-lib is,
  `0.48.0` today: `cargo install --locked --bin jj jj-cli --version 0.48.0`. vc-x1 runs `jj -V`
  before every command and refuses to run without it or beside any other version
  ([jj version gate](#jj-version-gate)), and `vc version` prints both. A plain install of jj
  takes the latest, which is likely newer.
- [gh](https://cli.github.com), GitHub's CLI, signed in by `gh auth login`, for a project on
  GitHub: `init` creates its two repos with it, and `repo rename` renames them.

On other hosts, like GitLab or Codeberg, vc-x1 is currently unable to create repos, the solution
is to create two empty repos there first, `my-project` and `my-project.agent-session`,
and give `init` the first one's URL.

For vc-x1 itself, `cargo xtask` is a package of the workspace and is used to manage this repo, see
[CONTRIBUTING.md](CONTRIBUTING.md).

### Install vc-x1

```bash
git clone https://github.com/winksaville/vc-x1.git
cd vc-x1
cargo install --path . --locked     # ~/.cargo/bin/vc
vc version                          # vc-x1's version, its jj-lib's, and the installed jj's
```

Or with the clone's own tasks, `cargo xtask`, which need nothing installed and by default place
only a build that passed the tests:

```bash
cargo xtask validate full --release                  # fmt, clippy, every test, kept in release
cargo xtask install --release                        # that build, as ~/.cargo/bin/vc
cargo xtask install --release --dst-name vc-rel      # or beside it, as ~/.cargo/bin/vc-rel
cargo xtask install --release --build                # untested, as `cargo install` is
```

The command was `vc-x1` before 0.87.22, and there is no alias. [Updating](#updating) says what to do
with an older one.

- Install copies the build the latest validation built, building nothing, and refuses one made
  before the last change, naming what to run.
- `--dst-name` names the copy, so a build is tried beside the installed `vc` without replacing
  it, and `--dir DIR` puts it in another directory.
- Without `--release` the profile is dev, installed as `vc-dev`, the build vc-x1's own cycles
  test.
- `cargo xtask -h` lists the tasks, and [CONTRIBUTING.md](CONTRIBUTING.md#tasks) and
  [xtask/README.md](xtask/README.md) have the rest.

### Shell completion

vc-x1 provides tab completion for all subcommands and flags using clap's
[unstable-dynamic](https://docs.rs/clap_complete/latest/clap_complete/env/struct.CompleteEnv.html)
only feature. It is a "simple" implementation and does not complete revsets, but an argument that
takes an existing bookmark completes its name: `push -b` and `-r`, the `bookmark` subcommands,
`rung commit --bookmark`, and the target of `cycle close` and `cycle land`. The names are the
work-repo's of the workspace the current directory is in, since a completion sees no `-s` or `-R`,
and a `push` value opening with `a#` completes the agent-repo's.

A new name, `bookmark create`'s and `rename`'s, completes the existing ones, since it is often one
of them edited, `push -b <NAME>=<REV>` completes the `<REV>` after the `=` from the same repo, and
`bookmark delete <NAME>@` completes `<NAME>@origin`, origin's bookmark alone, as does a revision
once an `@` is typed, the `<REV>` after `=` among them. bash cuts a word at
`=` and `@` before a completion runs, so vc-x1's bash registration passes the line up to the
cursor too, and vc-x1 completes the whole word, with nothing changed for any other command.

Each name completes by its own binary, so a shell that sources the script of `vc` and the script of
`vc-dev` has both. In bash the binary asked is the one typed: `./target/debug/vc` completes as that
build does, with the script of the `vc` on the `PATH`.

To enable it, add one of the following to your shell's startup file:

```bash
# bash (~/.bashrc)
source <(COMPLETE=bash vc)

# zsh (~/.zshrc)
source <(COMPLETE=zsh vc)

# fish (~/.config/fish/config.fish)
source (COMPLETE=fish vc | psub)
```

Completions are generated dynamically by the binary, so they stay in sync with the installed version
automatically.

### Claude Code settings

This section is for [Claude Code](https://code.claude.com/docs/en/overview), and every part of it
is optional. A user of another agent has that agent's settings.

Nothing is needed. With no settings Claude Code asks before it runs each `vc` command, and the
answer can be that it need not ask again.

To be asked less, and still be asked before anything is published, a settings file can hold these
rules:

```json
{
  "permissions": {
    "allow": ["Bash(vc *)"],
    "ask": [
      "Bash(vc push *)",
      "Bash(vc cycle push *)",
      "Bash(vc * --push*)",
      "Bash(vc init *)",
      "Bash(vc repo *)"
    ]
  }
}
```

- `allow` lets every `vc` command run without a question.
- `ask` names the commands that publish or act on a remote: `push`, `cycle push`, any command
  given `--push`, `init`, which creates the project's repos, and `repo`, which deletes and renames
  them. The agent-files say that every push needs the user's approval, and these rules make Claude
  Code ask for it.
- The rules go in `~/.claude/settings.json` for every project, in the project's
  `.claude/settings.json`, which is committed, or in its `.claude/settings.local.json`, which is one
  developer's. The lists of all three are joined.

The rules are written from Claude Code's
[permissions](https://code.claude.com/docs/en/permissions) document and have not been tested yet.
By that document:

- An `ask` rule is applied before an `allow` rule, so a command in both lists is asked about.
- No rule lets a `--dry-run` through: `Bash(vc push *)` matches `vc push --dry-run main` too, so a
  dry run of a command that publishes is asked about.
- A command joined to others by `;`, `&&`, or `|` is matched part by part. `vc ... | tail -25` is
  asked about unless `tail` is allowed as well.
- Auto mode keeps the `ask` rules. It may drop an `allow` rule it finds too broad, and the
  document does not say whether `Bash(vc *)` is one.
- Whether `Bash(vc * --push*)` matches a `--push` late in a command, `vc cycle land main -s b
  --push` for one, is not said.

A commit pushes with no `--push` when the config's `[commit] push` is set, and no rule sees that.

The rest is each developer's own: a hook that guards a command's exit status, keeping the machine
awake, and `autoMode`.

### Starting a new dual-repo project

`vc init` makes a dual workspace, the work-repo and the agent-repo inside it, each with its
remote and its first commit, the two cross-linked. `--from` copies a file set into it, the
agent-files and the starters of the project's own files, from a workspace that carries one, the
clone of vc-x1 for one. The from option, `--from <path-to-existing-dual-repo-project>`, can
be used to initialize the agent-files from an existing project such as vc-x1 which in the
examples below are assumed to exist at `~/src/vc-x1`:

Here is an example of using a URL to set the remote project on GitHub, with the remote
and project name of `my-project`:
```bash
vc init https://github.com/git-hub-user/my-project --from ~/src/vc-x1 --dry-run
vc init https://github.com/git-hub-user/my-project --from ~/src/vc-x1
cd my-project
```

Both repos are created public, the agent-repo with its conversations too. `--private` makes both
private, and `--dry-run` shows which it will be.

With an account in vc-x1's user config, `~/.config/vc/config.toml` ([init](#init)), the URL
is not necessary: provide just the path to the project, and the file-name portion of the path,
such as `my-project`, will be the remote and local name:
```bash
vc init ./my-project --from ~/src/vc-x1 --dry-run
vc init ./my-project --from ~/src/vc-x1
cd my-project
```

It is also possible to have the remotes local, bare repos on this machine, which is useful for
testing and for a project with no host yet. Use the option `--local-remotes [DIR]`:
```bash
vc init ./demo --from ~/src/vc-x1 --local-remotes ./remotes
cd demo
```

A bare `--local-remotes` takes its directory from vc-x1's user config,
`~/.config/vc/config.toml`, and is refused when the key is unset:
```toml
[default]
local-remotes = "~/local-remotes"
```
```bash
vc init ./demo --from ~/src/vc-x1 --local-remotes
```

The workspace then holds:

- `AGENTS.md` and `agent-data/`: the agent-files, the rules an agent reads, kept identical to the
  set's.
- `TODO.md` and `zTOC.md`: the project's record, its todo list and the running cycle's ladder.
- `CONTRIBUTING.md`: the project's own layer. Its `## Tasks` is where the project says how it is
  validated and installed, in whatever language and tools it uses. vc-x1 uses Rust and `cargo
  xtask`, and a Rust project gets the same tasks by `vc xtask copy` ([xtask](#xtask)).
- `.vc-config.md`: where the two repos are.
- `.agent-session/`: the agent-repo, the conversation that makes the work, which Claude Code
  writes through the symlink `init` made.

A Rust project then gets its package, and the `cargo xtask` tasks, in this order, since `cargo init`
refuses a directory that `xtask copy` has already given a `Cargo.toml`:

```bash
cargo init --bin
vc xtask copy --from ~/src/vc-x1
cargo xtask run                                         # builds xtask first, saying nothing
cargo xtask validate full
```

These files are not committed yet. They are the work of the project's first cycle, and so are the
commands in the `## Tasks` of its `CONTRIBUTING.md`.

### A first cycle

A change is a cycle, run on a bookmark and landed on `main`. The shortest, a one-off, is one
commit, made in the project's directory:

```bash
vc sync -s b                                      # both repos up to date
vc cycle plan start --title "docs: say hello"             # the bookmark and the cycle's record
$EDITOR TODO.md                                   # the record: problem, solution, acceptance check
echo hello > hello.md                             # the work
vc cycle close --squash -s b --body "The project said nothing. It says hello."
vc sync -s b
vc cycle land main -s b --push                    # main moves and is published
vc st -s b                                        # both repos clean
```

A larger change is a ladder of rungs, each reviewed before the next. The next section has examples,
[CONTRIBUTING.md](CONTRIBUTING.md#how-a-change-is-made) is the overview and
[AGENTS.md > Recipes](AGENTS.md#recipes) each shape's commands. With an agent, start it in the
project's directory and say "acquaint": `AGENTS.md` tells it the rest.

### Cycle examples

Each example starts on an up-to-date `main` with nothing in the work `@`, or says where it starts.
In a dual workspace every command acts on both repos, and in a plain repo on that one, so none of
them needs `-s`. The project here is one script, `hello.sh`.

The usual ways:

- [Three rungs](#three-rungs): a plain one, one with a fix, and one added on the way
- [One rung, landed as one commit](#one-rung-landed-as-one-commit)
- [A copy on origin after each step](#a-copy-on-origin-after-each-step)

The less usual:

- [An urgent fix in the middle of a rung](#an-urgent-fix-in-the-middle-of-a-rung)
- [Edits set aside that conflict](#edits-set-aside-that-conflict)
- [A better title for a rung or the cycle](#a-better-title-for-a-rung-or-the-cycle)
- [A fault found after the closing](#a-fault-found-after-the-closing)
- [Another shape for a closed cycle](#another-shape-for-a-closed-cycle)
- [main moved before the Land](#main-moved-before-the-land)
- [Their work conflicts with yours](#their-work-conflicts-with-yours)
- [A cycle that did not work out](#a-cycle-that-did-not-work-out)
- [Commits with no cycle](#commits-with-no-cycle)

#### Three rungs

Start the cycle, and write its plan in `TODO.md`:

```bash
vc sync
vc cycle plan start --title "feat: hello greets"
$EDITOR TODO.md                          # the problem, the solution, and the rungs
```

The rungs are headings under `#### Rungs`, between the opening's and the closing's, each with a
sentence or two on what it is for. This plan has two:

```markdown
##### feat: hello greets the world

A script that prints a greeting.

##### feat: hello greets by name

A name on the command line is greeted in place of the world.
```

Commit the plan, which is the opening:

```bash
vc cycle ladder                          # the ladder in zTOC.md, from the headings
vc cycle plan commit
```

The first rung is a plain one. Start it, do the work, read the diff, and commit it:

```bash
vc rung next
echo 'echo "hello, world"' > hello.sh
jj diff
vc rung commit --body "Nothing greets. Solution: a script that does."
```

The second has a fault that its test finds after the commit. The fix is folded into the rung, so the
rung is still one commit:

```bash
vc rung next
echo 'echo "hello, $1"' > hello.sh
vc rung commit --body "Only the world is greeted. Solution: a name can be given."
sh hello.sh                              # no name, and no world
echo 'echo "hello, ${1:-world}"' > hello.sh
vc rung squash
```

The third was not in the plan. Write its heading above the closing's, and start it:

```bash
$EDITOR TODO.md
```

```markdown
##### docs: hello says how to run it

Nothing says that a name can be given.
```

```bash
vc cycle ladder
vc rung next
echo 'Run `sh hello.sh [NAME]`.' > hello.md
vc rung commit --body "The name is a secret. Solution: a line that tells it."
vc cycle status
```

`cycle status` says where the cycle is at any time, and here its ladder is:

```text
  - 0 (done) feat: hello greets (opening)
  - 1 (done) feat: hello greets the world
  - 2 (done) feat: hello greets by name
  - 3 (current) docs: hello says how to run it
  - feat: hello greets (closing)
```

Close it and land it. `--push` publishes `main`, so leave it out to look at the result first, and
`vc cycle push` then publishes it:

```bash
vc cycle close main                      # test the closed cycle after this
vc cycle land main --push
jj log -r 'main | ancestors(main-, 5)' -T 'description.first_line() ++ "\n"'
```

The merge is the trapezoid. `git log --first-parent main` shows it as one commit for the cycle:

```text
◆    feat: hello greets (closing)
├─╮
│ ◆  docs: hello says how to run it
│ ◆  feat: hello greets by name
│ ◆  feat: hello greets the world
│ ◆  feat: hello greets (opening)
├─╯
◆  Initial commit
```

#### One rung, landed as one commit

A small change whose plan is still worth a look before the work. The opening, the rung, and the
closing become one commit, with the title of the cycle:

```bash
vc cycle plan start --title "fix: hello ends with a mark"
$EDITOR TODO.md
```

```markdown
##### fix: the greeting gets its mark

A greeting without a mark reads as unfinished.
```

```bash
vc cycle ladder
vc cycle plan commit
vc rung next
echo 'echo "hello, world!"' > hello.sh
vc rung commit --body "The mark is missing. Solution: add it."
vc cycle squash --body "The greeting had no mark. Solution: it has one."
vc cycle land main --push
```

With no `--body`, `cycle squash` opens your editor on the bodies of the rungs. A change that needs
no look at its plan is [A first cycle](#a-first-cycle).

#### A copy on origin after each step

Nothing leaves your machine until a push. `cycle push` sends the cycle's own bookmark, a draft, and
`main` stays where it is:

```bash
vc cycle plan start --title "feat: hello waves"
$EDITOR TODO.md
```

```markdown
##### feat: a wave after the greeting

The greeting is a bit cold.
```

```bash
vc cycle ladder
vc cycle plan commit --push              # commit, and push the draft
vc rung next
echo 'echo "hello, world o/"' > hello.sh
vc rung commit --body "The greeting is cold. Solution: a wave."
vc cycle push                            # or push it once you approve the rung
echo 'echo "hello, world \o/"' > hello.sh
vc squash                                # `rung squash` refuses a rung that is pushed
vc cycle push --yes                      # the rung that origin has was changed
vc cycle close main --land --push        # close, land, and publish in one command
```

Without `--yes` that push asks you first. The Land deletes the draft's bookmarks from origin.

#### An urgent fix in the middle of a rung

You are in the middle of a rung, its edits in the work `@`, and something else has to go first.
Leave the rung, and set its edits aside. They go into a commit of their own, on your machine alone,
and the record stays where it is:

```bash
vc rung stop --aside
$EDITOR TODO.md
```

```markdown
##### fix: hello.sh can be run by its name

It is not executable.
```

The new heading goes above the rung that you left:

```bash
vc cycle ladder
vc rung next
chmod +x hello.sh
vc rung commit --body "It is not executable. Solution: chmod +x."
vc rung next                             # the rung you left, its edits back
vc rung commit --body "Only the world is greeted. Solution: a name can be given."
```

`vc cycle status` says what is set aside, and a cycle is not closed until it is back.

#### Edits set aside that conflict

The rung made in between changed a line that the edits change too. `rung next` still starts the rung,
and names each file that has conflict markers:

```bash
vc rung next                             # it names hello.sh
echo 'echo "hi, ${1:-all}"' > hello.sh   # resolved, in your editor or by `jj resolve`
vc rung commit --body "Only the world is greeted. Solution: a name can be given."
```

With `--ver`, `rung next` leaves the version alone until the conflict is resolved, and prints the
command that sets it.

When you no longer want the edits, delete their bookmark in place of starting the rung,
`vc bookmark delete <NAME>`, with the name that `cycle status` gives. Take the rung's heading out of
`TODO.md` too, and the cycle can close.

#### A better title for a rung or the cycle

`rung describe` changes the title in the record, in the ladder, and on both commits. In the cycle of
[Three rungs](#three-rungs):

```bash
vc rung describe "feat: hello greets the world" --title "feat: hello greets all"
vc rung describe "feat: hello greets" --title "feat: hello is polite" --rename-bookmark
```

The second names the cycle itself, so its opening and its closing follow, and with
`--rename-bookmark` its two bookmarks.

#### A fault found after the closing

A closed cycle that has not landed can still be fixed. Make the fix in the work `@`, and fold it into
the closing:

```bash
echo 'echo "hello, ${1:-world}"' > hello.sh
vc rung squash
```

#### Another shape for a closed cycle

Close it again with the shape that you want instead. The closing keeps its text:

```bash
vc cycle close                           # from the opening, no target picked yet
vc cycle close --linear                  # no merge
vc cycle close main                      # from main
```

One commit is the last shape a cycle can have, since its rungs are gone after it:

```bash
vc cycle squash --body "Nothing greets. Solution: a script that does."
```

#### main moved before the Land

Someone else pushed to `main` while the cycle ran, so the Land is refused. Close the cycle again to
take in their work, and test the result, since nobody has tested the two together:

```bash
vc sync
vc cycle land main                       # refused, main has moved
vc cycle close main
sh hello.sh                              # your tests
vc cycle land main --push
```

#### Their work conflicts with yours

`cycle close main` is then refused, and changes nothing. Put the cycle on the new `main`, and resolve
the conflict in the first commit that has it:

```bash
vc cycle close main                      # refused, a conflict
jj rebase -b feat-hello-greets -d main
jj new 'roots(conflicts())'
echo 'echo "hello, all"' > hello.sh      # resolved, in your editor or by `jj resolve`
jj squash
jj new feat-hello-greets
vc cycle close main                      # its first parent is now the new main
sh hello.sh                              # your tests
vc cycle land main --push
```

#### A cycle that did not work out

It is still worth a record of what was tried, and why it stopped. Take the work out, write that into
the record, and close it as a dead end:

```bash
rm hello.sh
$EDITOR TODO.md                          # what was tried, and why it stopped
vc cycle close main --dead-end
vc cycle land main --push
```

#### Commits with no cycle

For work that needs no record. The commits go on a bookmark, which lands like a cycle:

```bash
echo 'Say hello.' > hello.md
vc rung commit --title "docs: hello has a page" --body "It had none." --bookmark
echo 'Say it twice.' >> hello.md
vc rung commit --title "docs: hello says it twice" --body "Once is not enough." --bookmark docs-hello-has-a-page
vc cycle land main --push
```

### Updating

vc-x1 itself, from its clone:

```bash
cd ~/src/vc-x1
git pull
cargo install --path . --locked
vc version
```

Or, to test first, run `cargo xtask validate full --release` and then
`cargo xtask install --release`, as in [Install vc-x1](#install-vc-x1).

From a version before 0.87.22, three things have the new name:

- The command is `vc`. The old `vc-x1` stays in `~/.cargo/bin` as it was, and nothing updates it.
  Delete it when no project uses it.
- The user config is `~/.config/vc/config.toml`. The old one is read when it is the only one,
  and `vc` warns and names the command that copies it.
- The completion script is asked for as `vc`, in the shell's startup file ([Shell
  completion](#shell-completion)).

A new vc-x1 may link a newer jj-lib, and `vc version` then says the installed `jj` disagrees:
install the jj it names, as above.

### Updating other repos

Each dual-repo project carries its own copy of the agent-files, and a Rust one its own `xtask/`.
[Update vc-x1](#updating) first, since a newer set may need a newer vc-x1, the lowest it works with
being `min-vc-version` in `agent-data/agent-files.toml`. Then run the steps below in each project,
starting from a clean working copy. `vX.Y.Z` is the set's version, the `version` that
`cat ~/src/vc-x1/agent-data/agent-files.toml` shows:

```bash
cd ~/src/myproject
vc sync -s b
vc cycle plan start --title "chore(agent-files): adopt vX.Y.Z"
vc agent-files copy ~/src/vc-x1 .             # take the agent-files
vc xtask copy --from ~/src/vc-x1              # a Rust project: take xtask/
vc config check -s b                          # what each .vc-config.md must change
```

1. Fix by hand what `config check` reports, in both repos' `.vc-config.md`, until it exits zero. It
   exits non-zero while there is anything to fix. `vc config merge -s both -o tmp/merge/` writes
   `work.md` and `agent.md`, each config's values over today's defaults, to take an entry from or to
   copy over the file whole ([Bringing a config up to date](#bringing-a-config-up-to-date)).
2. Compare `CONTRIBUTING.md > ## Tasks` with `cargo xtask -h`, and write the file when the project
   has none, vc-x1's being a model. Correct any `vc` command it names in an old form: `vc
   agent-files diff` and `copy` take two directories, where they took `--from`.
3. Write the cycle's record in `TODO.md > ## In Progress`, its problem, solution, and acceptance
   check, and set the project's version when its config has a `[version]` table.
4. Check, and read the diff:

   ```bash
   vc agent-files diff ~/src/vc-x1 .             # exits zero when the copies are the same
   vc xtask diff --from ~/src/vc-x1              # the same, for xtask/
   cargo xtask validate full
   jj diff
   ```

5. Commit it as one, land it, and restart the agent, which read the old rules at its start:

   ```bash
   vc cycle close --squash -s b --body "Takes agent-files vX.Y.Z from vc."
   vc sync -s b
   vc cycle land main -s b --push
   ```

Neither copy touches the project's own files, `TODO.md` and `CONTRIBUTING.md` among them, except
that `xtask copy` adds `xtask` to the root `Cargo.toml` and to `.cargo/config.toml`. It refuses an
`xtask/` with changes of its own, which belong in `Cargo.toml` ([xtask](#xtask)). An update that
changes more than the copies, a first `CONTRIBUTING.md` or a replaced `xtask/`, is better run as a
ladder, a rung for each ([agent-files](#agent-files)).

## Commands

`vc --help` lists the commands, and `vc <command> --help` defines each one. What they share is
in [Common to all commands](#common-to-all-commands).

### agent-files

The agent-files set is `AGENTS.md`, the files under `agent-data/`, and the project layer
`custom.md`, as [AGENTS.md](AGENTS.md#terminology) defines it. The group runs before the
workspace loads, so it answers in a plain repo too.

`diff` and `copy` take the set from the manifest of their first side, `A` or `SRC`, its
`file-set.toml` ([The file set](#the-file-set)): the verbatim entries, a directory's files at every
depth, and the optional ones with `-c`, each read at its own path on both sides. A starter is the
project's own and never compared or copied. A first side with no manifest is the built-in set above,
and one whose manifest does not parse is an error. Each says which list it read.

#### agent-files version

`agent-files version` prints the set version, the `version` in `agent-data/agent-files.toml`, bare,
and fails outside a workspace or in one without the file. The file has two lines:

```toml
version = "v0.3.5"
min-vc-version = "0.87.26"
```

`min-vc-version` is the lowest `vc` that the set needs. An older one warns on every command, and
does what it was asked:

```
warn: the agent-files here, v0.3.5, need vc 0.87.26 or later, and this is vc 0.87.25: install vc 0.87.26 or later
```

A set from before `v0.3.5` has an empty file named for its version in its place,
`agent-data/agent-files-vX.Y.Z`. It is read as before, one version per line when a bump left
several, and needs no `vc`.

#### agent-files diff

`agent-files diff A B` compares two copies of the set, one line per file, names only: `same`,
`differs`, `only in A`, or `only in B`, then `N of M differ`. It answers whether a re-sync is a
copy, and its exit status is non-zero when anything differs, as `diff`'s is. `custom.md` is
reported as the project layer and not compared unless `-c`/`--custom` compares it like the rest,
for adopters whose project layers are meant to be identical.

Both directories are required, `.` naming the one you are in, so a run reads the same from
anywhere. A missing or non-directory operand is an error. Until 0.87.7 each had a default, from the
config's `agent-files.diff.dir` and this workspace, and one operand left the other to its default.

```
vc agent-files diff ../iiac-perf .                 # a peer's copy against this workspace
vc agent-files diff ../iiac-perf . -c              # custom.md too
vc agent-files diff ../iiac-perf ../zc-ring-x1     # two peers, from anywhere
```

```
agent-files diff: ../iiac-perf against .
agent-files diff: the set by ../iiac-perf/file-set.toml
AGENTS.md                       differs
agent-data/agent-files-v0.1.0   only in .
agent-data/code.md              same
agent-data/notes.md             differs
custom.md                       project layer, not compared (-c compares it)
3 of 4 differ
```

#### agent-files copy

`agent-files copy SRC DST` makes the set in `DST` a byte copy of the one in `SRC`: it copies what
differs or exists only in `SRC`, deletes a file of the set that exists only in `DST`, never touches
`TODO.md`, and copies `custom.md` only with `-c`/`--custom`. Both directories are required, as
`diff`'s are: `copy ../x .` takes another adopter's set, and `copy . ../x` sends this one's. It
prints its source and destination and each step first, refuses a `DST` whose jj working copy already
changes a set file, so the copy's changes are the only ones there, and leaves the result in `@`:
`jj diff` there is the review, and the commit is yours to make. A `DST` outside any jj repo gets no
guard, and the run says so.

```
vc agent-files copy ../iiac-perf .                 # re-sync this workspace from a peer
vc agent-files copy ../iiac-perf . -c              # take a peer's set, custom.md included
vc agent-files copy . ../iiac-perf                 # send this workspace's set to a peer
```

```
agent-files copy: from ../iiac-perf into .
agent-files copy: the set by ../iiac-perf/file-set.toml
copy   AGENTS.md
copy   agent-data/notes.md
delete agent-data/agent-files-v0.1.0
3 step(s) applied, left in @ for review
```

#### agent-files size

`agent-files size [--dir DIR]` counts the set's markdown, `AGENTS.md` and `agent-data/*.md`, one
line per file and a total. `custom.md` is left out, being one workspace's own. The version marker
has no `.md` extension, so it takes no row and no place in the file count, and being empty it would
add nothing to the total either. `agent-data/rationale.md` is counted: its number is shown in angle
brackets and left out of the total, being the rules' why rather than a rule, so a rule gaining a why
does not read as the set growing.

It then slides the per-file table in `notes/agent-files-size.md`, the one headed `| File |`: a new
leftmost column labelled by the set's version file goes in, the rightmost column goes out, and the
table keeps the width it had. A table of fewer than three columns keeps them all and grows by one,
so a new project's table fills to three. A file new to the set takes its sorted slot with empty
cells behind it, one gone from the set keeps its remaining numbers until their columns go out, and
the `total` row stays last. It is dry-run by default, printing the latest column beside the current
count, and `--no-dry-run` applies it. `DIR` is `--dir`, else this workspace, `--file` names another
notes file, and `--label` names a column the version file cannot: write `--label=- v0.1.0` for a
label opening on a `-`. With no notes file it creates one holding a one-column table, and a file
with no table gets one at its end. The `## Counts` table above is left alone, since its note is
prose.

```
vc agent-files size                                # the count, and the slide it would make
vc agent-files size --no-dry-run                   # slide the table
```

```
agent-files size: /home/me/proj (this workspace)
                          v0.2.5  current
AGENTS.md                    384      390
agent-data/code.md            94       94
agent-data/rationale.md    <543>    <543>
agent-data/versioning.md     204      204
total                        682      688
3 files, 688 lines
/home/me/proj/notes/agent-files-size.md: column v0.2.6 in, column v0.2.3 out
re-run with --no-dry-run to add column v0.2.6
```

### agent-repo

`vc agent-repo` acts on the workspace's agent repo.

#### agent-repo check

Check the agent repo is published: `main` matching `main@origin`, with its remote refs tracked. A
mismatch means that a commit or a Land was made here and not pushed, or that `origin` moved.
Read-only and cheap (two `jj` lookups, no build steps), and exits non-zero on any finding and fixes
nothing. Resolve with `vc squash --push -s a`.

```
# Check the workspace's agent repo
vc agent-repo check

# An agent repo by its path
vc agent-repo check -R path/to/.agent-session
```

| Flag | Description |
|------|-------------|
| `-R, --repo <PATH>` | Path to the agent repo [default: the one `repos.agent-dir` names] |

`vc squash --push` reports the condition and proceeds, since publishing is its job. `vc push` no
longer checks it: an agent repo that hasn't been squash --pushed yet isn't a broken state, and the
next push publishes it anyway.

### agent-session

Display a Claude Code session transcript (`.agent-session/<uuid>.jsonl`) as a readable conversation.
The transcript format is undocumented and evolves, so parsing is tolerant: unknown entry types are
skipped and counted, and malformed lines (e.g. a live session's truncated last line) warn to stderr
and never fail the run. `vc agent-session FILE` names the transcript as a positional.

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
3. user `~/.config/vc/config.toml`: `[agent-session].items`
4. built-in: `headers,user,assistant,tool,summary`

```toml
# In ~/.config/vc/config.toml (all your workspaces) or
# <workspace>/.vc-config.md (this workspace, committed):
[agent-session]
items = "headers,user,assistant,tool,summary"
```

```
# Default conversation view
vc agent-session .agent-session/<uuid>.jsonl

# Everything: thinking, tool results, meta/system too
vc agent-session --all F

# Prompts only: what was asked, nothing else
vc agent-session --none --user F

# Default view minus tool calls and headers
vc agent-session --no-tool --no-headers F

# Slices by source JSONL line (same unit in every view)
vc agent-session --lines 40 F         # first 40 source lines
vc agent-session --lines -15 F        # last 15 source lines
vc agent-session --lines 100,20 F     # 20 lines from Index 100
vc agent-session --lines 100,-20 F # the 20 lines before Index 100
vc agent-session --lines 0 F          # stats summary only
```

| Flag | Description |
|------|-------------|
| `--<item>` / `--no-<item>` | Add / remove one of the eight items (last one wins) |
| `--all` / `--none` | Base: every item on / off (aliases `--no-none` / `--no-all`) |
| `--lines SPEC` | Slice by source JSONL line, 0-based Index (`N` first, `-N` last, `I,C` from I, `I,-C` the C before I, `0` = summary only), the same unit in every view |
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
vc agent-session --fields F

# What don't we model yet / what did Anthropic add?
vc agent-session --unknown F

# Inspect one entry in full (source line 42)
vc agent-session --raw --lines 42,1 F

# Walk a region line by line, fields-table style
vc agent-session --per-line --lines 40,5 F
```

### bookmark

A bookmark is a name on a commit, jj's form of a git branch. It stays with its commit when that is
rewritten, and jj does not move it when a commit is made on top. `NAME@origin` is where `origin` had
it when last fetched or pushed. [jj's page on bookmarks](https://docs.jj-vcs.dev/latest/bookmarks/)
has the rest, and a cycle's two are in [Terminology](AGENTS.md#terminology).

Its verbs are each a subcommand, and each value is a positional: `list`, `create`, `move`, `rename`,
and `delete`. `list` only reads, and shows both repos by default. For the others:

- `-s` is `w` by default in either side of a dual workspace, the work repo being where a cycle's
  bookmarks live and the agent repo needing none, and `p` elsewhere.
- `-s p` takes the repo from `-R`, required, as it is, with none of the workspace's checks. So it
  acts in either side of a dual workspace or in any jj repo, and careful use is yours.
- Each is local, and only `--push`, on `rename` and `delete`, reaches `origin`.

`bookmarks` is taken for `bookmark`, so `vc bookmarks list` is the same command.

`move` and `rename` in the agent repo, `-s a` or `-s b`, take `--force`, since the agent repo's
`main` is otherwise set by the commands that commit there. With `-s b` each verb acts in both repos,
the same name in each and the target resolved in each, and all but `delete` check every repo before
any changes.

#### bookmark list

`list [PATTERN]` shows each bookmark's state against `origin`, so what a push of it would do, and
what it is to a cycle. `--help` says what each word means. `--all` adds the bookmarks that are on
`origin` alone.

```bash
vc bookmark list                              # each bookmark, in both repos
vc bookmark list 'feat-*' -s w                # the work repo's that match
```

#### bookmark create

`create NAME [REV]` makes a new local bookmark at REV, `@` by default, as `jj bookmark create` does,
and also one deleted locally that `origin` still tracks, which `jj bookmark create` refuses. A name
in use is refused, `move` being for that. Nothing is pushed.

```bash
vc bookmark create feature                    # a new bookmark at @
vc bookmark create feature @-                 # at @-, a revset of exactly one commit
```

#### bookmark move

`move NAME TARGET` points an existing local bookmark at one commit,
`jj bookmark set NAME -r TARGET`, the repositioning a bookmark needs before it is pushed, since
`push` sends a bookmark from the commit it is on, unless `-b NAME=REV` puts it on one first. The
target is a revset of exactly one commit, a bookmark or a rev. A move backward or sideways, leaving
commits off the bookmark's line, is refused unless `--allow-backwards`, as `jj` refuses it, and a
bookmark already at the target is left as it is. Nothing is pushed.

```bash
vc bookmark move feature @-                   # forward to the last commit
vc bookmark move main feature                 # main to where feature is
vc bookmark move feature X --allow-backwards      # off its line
vc bookmark move main @- -s b --force         # main in both repos
vc bookmark move main @- -s p -R ../other     # any repo, unchecked
```

#### bookmark rename

`rename OLD NEW` gives a local bookmark a new name at the commit it is at, as `jj bookmark rename`
does, OLD missing or NEW in use refused. A published OLD stays on `origin` under its old name, and
is said so, unless `--push`, which pushes NEW and then deletes OLD there, a publish taking its own
approval. A cycle's `OLD.opening` is renamed with it.

```bash
vc bookmark rename old new                    # locally, a published old left on origin
vc bookmark rename old new --push             # and on origin, new pushed and old deleted there
```

#### bookmark delete

`delete NAME` deletes one bookmark locally, as `jj bookmark delete` does, a published one staying on
`origin`, and said so. `--push` deletes it on `origin` too, the disposal a cycle's bookmark gets at
Land: the remote goes first, so a failed push leaves the local bookmark, and a side already gone is
no error, so a rerun finishes the job, and a bookmark whose local is gone has its remote deleted
alone. The commits stay, and the line it ends with names the command that recreates it,
`bookmark create NAME COMMIT -s p -R REPO`, which makes it although `origin` still tracks it, where
`jj bookmark create` refuses.

```bash
vc bookmark delete feat-a-cycle               # locally, a published one left on origin
vc bookmark delete feat-a-cycle --push        # and on origin
vc bookmark delete old -s p -R ../other --dry-run     # print, delete nothing
```

### check

Run every check of the workspace, read-only: [`todo check`](#todo-check),
[`markdown check`](#markdown-check), [`config check`](#config-check), [`desc check`](#desc-check), and
[`agent-repo check`](#agent-repo-check). Each runs as it does by itself, whatever another finds. It
prints what they print, and then a line for each, and exits non-zero when any failed:

```
  ok       todo check
  failed   markdown check
  ok       config check
  ok       desc check
  ok       agent-repo check
check: 1 failed, 4 ok, 0 skipped
```

One that does not apply is skipped, and its line says why: `todo check` with no `TODO.md`, and the last
two in a plain repo. `agent-repo check` fails while the agent-repo has a commit that is not pushed, as
between a commit and its push.

```
# Every check, from anywhere in the workspace
vc check

# The agent-repo's config and descriptions too
vc check -s b

# The links to other sites too
vc check --external
```

| Flag | Description |
|------|-------------|
| `-s, --scope <SCOPE>` | Which side `config check` and `desc check` look at: `w`, `a`, or `b` [default: each one's own, `w`] |
| `--external` | Have `markdown check` ask the other sites for the pages that the links lead to |

Without `--external` no network is used, so the answer is the same each time, and a page that moved
fails nothing. What it asks, and what it keeps, is [`markdown check`](#markdown-check)'s. The work's
validation, its formatter, lints, and tests, is the project's own task ([Build and
install](CONTRIBUTING.md#build-and-install)).

### chid

Print a commit's change id and nothing else, one a line, for a script. The commit is `@` unless `-r`
says which ([Revision and count](#revision-and-count)).

```
vc chid                         # the work @'s
vc chid -r @- -s both -L        # the last commit's in each repo, no labels
```

### clone

Clone an existing project, a dual workspace or, with `-s por`, a plain repo. It clones the work
repo, initializes `jj` in it, reads the work repo's `.vc-config.md` for where the agent repo goes
and what its remote calls it, clones that beside the work repo's remote, and creates the Claude
Code symlink.

```
# Clone using a full URL
vc clone git@github.com:owner/my-project.git
vc clone https://github.com/owner/my-project

# A slashed source with no path prefix (`owner/my-project`) is
# refused: it reads equally as a path and as an owner/name
# shorthand.

# Clone with a custom directory name
vc clone https://github.com/owner/my-project --name my-local-name

# A plain repo, no agent repo
vc clone https://github.com/owner/my-project -s por

# Preview without executing
vc clone https://github.com/owner/my-project --dry-run
```

| Flag | Description |
|------|-------------|
| `<FROM>` | The source to clone, a URL or a path, required |
| `--name <NAME>` | Destination directory name in the current directory [default: derived from FROM] |
| `-s, --scope <SCOPE>` | `both`, a dual workspace, or `por`, a plain repo [default: both] |
| `--dry-run` | Show what would be done without executing |
| `-v, --verbose` | Verbose output |

Requires `jj` to be installed.

### config

`vc config` prints a config, as written, at its defaults, or both merged, and checks it. What a
config holds is in [Configuration](#configuration).

#### config check

Check the workspace's config files against the schema [`config default`](#config-default) prints.
It reads the files [`config current`](#config-current) does, by the same `-s`,
the work repo's config by default or what [`config.check.scope`](vc-config.md#configcheckscope)
says, `all` making every config the default, the user config checked against the user config's keys,
or any number of paths. What it checks:

- the config does not need a later `vc` than the one that runs. When it does, that is the one finding
  for the file, and nothing else in it is checked ([A config that needs a later
  vc](#a-config-that-needs-a-later-vc))
- no key is set more than once, each one that is a finding naming its lines
- every key is one `vc-config.md` declares for that side, so a typo, a key in the wrong section, or
  an unknown key is a finding, and a `str-list` key holding a plain string or a `bool` key holding
  another value is one too. A table header is checked as well, so `[agent-sesion]` with its keys
  commented is `unknown table`. When anything is unknown, the run names the command that prints [the
  history](#bringing-a-config-up-to-date), since the key may be one vc-x1 removed
- with `-s agent`, `both`, or `all`, a dual workspace's two `[repos]` registries must resolve to the
  same pair
- no key or table is in an older form, `repos.work` or `[workspace]` for two. Each one that is gets a
  finding with its current form, and a key set under both names is refused by every command
- the file's own `[[N]]` references and `#anchor` links resolve, and a `vc-config.md#<anchor>` link
  names a real key section. That last one is a schema lookup rather than a crawl of the other file,
  since build.rs derives those anchors from the key paths
- a side's config carries `repos.work-dir`, the one key every instance config has. Not required of a
  path target, which carries no side information and may name the user config
- `clone` would find the agent-repo: the work side of a dual workspace makes the URL `clone`
  fetches, the work-repo's `origin` with its last segment the key `[remote] agent-repo`, or the name
  derived from `repos.agent-dir` without one, and compares it with the agent-repo's `origin`, the
  https and ssh forms of one repo equal. Nothing is compared when the agent-repo is absent or either
  repo has no `origin`

```
# The work side of the surrounding workspace, or what config.check.scope says
vc config check

# Both sides, one side, or one explicit file
vc config check -s b
vc config check -s agent
vc config check ../other/.vc-config.md

# The user config, or every config
vc config check -s user
vc config check -s all

# Several files, each under its own heading
vc config check .vc-config.md ../other/.vc-config.md

# -v adds per-file counts, -vv a line per site (every key, every
# link, every required key, with how each resolved)
vc -vv config check
```

Each file gets a heading, its label and path, and under it, indented, its findings and its counts,
the problems first. The summary is the last line, and a run with problems exits non-zero with
nothing after it. The counts say what was checked, so a pass says how much it covered rather than
only that it passed:

```
config check: work config /home/me/proj/.vc-config.md
  0 problem(s) found, 10 key(s) and 23 link(s) checked, 1 required key(s)
config check: user config /home/me/.config/vc/config.toml
  warn: user config (/home/me/.config/vc/config.toml): unknown key "default.typo"
  1 problem(s) found, 3 key(s) and 0 link(s) checked, 0 required key(s)
config check: an unknown key or table may have been removed or renamed, `vc config merge` prints the history, last
config check summary: 1 problem(s) found, 2 file(s), 13 key(s) and 23 link(s) checked, 1 required key(s)
```

This is an opt-in strict check, since a normal config load ignores unknown keys for
forward-compatibility. A side the workspace lacks is reported and skipped, and a path that is not
there is a finding, so a mistyped path, or a side's name without its `-s`, never checks clean.

##### Bringing a config up to date

A config written by an older vc-x1 still works. A key that was renamed is read under its old name,
and a `[workspace]` table, the form before 0.76.0, as `[repos]`. Each run ends with a warning that
gives the current form:

```
warn: /home/me/proj/.vc-config.md: repos.work is now repos.work-dir, repos.agent is now repos.agent-dir, change them in the file
```

An old name is read for at least 10 minor versions and at least a year. vc-x1 never changes the
file. You update it by hand, when it suits you, and three steps say what to change:

1. `vc config check -s all` names what is wrong, an old name or an unknown key or table among it.
2. `vc config merge` prints the config as this vc-x1 would write it, your values kept and each
   under its key's new name. A key you set that vc-x1 no longer has is kept too, under
   `# not one of this config's keys`.
3. The last section of that output, `## History`, says what each version added, renamed, or removed,
   and what to use instead. It is part of the binary, so it needs no clone and no network.

Edit the config, or save the merge with `-o` and copy it into place, which loses any prose you
wrote in the old file. Then delete the keys vc-x1 no longer has, and check again.

##### A config that needs a later vc

A config may name the lowest `vc` that reads it, by
[`config.min-vc-version`](vc-config.md#configmin-vc-version), which `vc init` and `vc config merge`
write. An older `vc` refuses the file, since it could misread it:

```
error: /home/me/proj/.vc-config.md: this config needs vc 0.91.0 or later, and this is vc 0.87.22: install vc 0.91.0 or later
```

Install that version, and leave the number in the file as it is. `vc version`, `--help`, and `vc
config check` still run. A config without the key is read as an older one.

#### config current

Print config files as they are written: the file asked for, and nothing else. `-s` says which, the
same on every `config` verb:

| `-s` | Reads |
|------|-------|
| (none) | the work repo's config, or what [`config.current.scope`](vc-config.md#configcurrentscope) says |
| `work`, `w` | the work repo's `.vc-config.md` |
| `agent`, `a` | the agent repo's `.vc-config.md` |
| `both`, `b` | both repos' |
| `user`, `u` | the user config, `~/.config/vc/config.toml` |
| `all` | all three |

`user` and `all` are the `config` verbs' alone, since the user config is in no repo and every other
command's `-s` names repos. Paths name files instead, any number, `-s` not beside them.

One file prints as it is, so the output is the file, and several each print under a heading naming
its label and path, a blank line between. A repo with no config file, or a missing user config, is a
note and skipped, and a path that cannot be read is an error.

`-k` says the form: `md`, the default, prints each file as written, and `toml` prints what a `.md`
config's `toml` fences hold, the TOML vc-x1 parses, with every other line blank, so a line number in
a parse error is the file's line. A TOML config prints as it is in either.

```
# The work repo's config, as written
vc config current

# Every config, each under its heading
vc config current -s all

# The user config
vc config current -s user

# The TOML the work config holds, line numbers kept
vc config current -k toml

# Every config into a directory, a file each
vc config current -s all -o tmp/current/
```

| Argument | Description |
|------|-------------|
| `-s, --scope <SCOPE>` | Which configs: `work`, `agent`, `both`, `user`, or `all`, or `w`, `a`, `b`, or `u` [default: `config.current.scope`, else work] |
| `-k, --kind <FORM>` | The form: `md`, each file as written, or `toml`, a `.md` config's fences' TOML [default: md] |
| `[PATH]...` | Config files by path, exclusive with `-s` |
| `-o, --output <PATH>` | Write to PATH in place of stdout, see [-o](#-o-writing-the-files) |
| `--force` | Replace a file `-o` names that exists |

#### config default

Print a config with every key at its default: each key the config may hold, a key with a default set
to it, and one with none showing an example, commented. It does not read the config itself, and is
what [`config merge`](#config-merge) prints when the config does not exist. The keys are the schema
generated at build time from the `vc-config.md` prototype at the repo root (see [vc-config.md (the
schema prototype)](#vc-configmd-the-schema-prototype)), so it can't drift from what the code
actually reads.

`-s` says which config, one, since stdout holds one file: `work`, `agent`, or `user`, or `w`, `a`,
or `u`, the work repo's by default or what [`config.default.scope`](vc-config.md#configdefaultscope)
says. `both` and `all` need [-o](#-o-writing-the-files), a file each. A repo's config prints in
markdown, in the entries
[the config init writes](#the-config-init-writes) has, and the user config in TOML. An entry:

````markdown
## [squash]

yes: Default for squash --push: act without asking once the precheck found work
  - default: true
  - reference: [squash.yes](https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#squashyes)

```toml
[squash]
yes = true
```
````

In TOML each key is a block of `#` lines, with the command that reads it, `used by`, which the
entries leave out, and a key with no default marked `# example`:

```toml
[default]
# default.account: Account profile (an [account.<name>] section) to use when --account is absent
#   used by: --account (init and account-aware commands)
#   default: (none)
#   reference: https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#defaultaccount
# account = "work"   # example
```

```
# The work repo's config at its defaults
vc config default

# An agent repo's, and the user config's
vc config default -s agent
vc config default -s user

# All three, a file each
vc config default -s all -o tmp/default/
```

| Argument | Description |
|------|-------------|
| `-s, --scope <SCOPE>` | Which config: `work`, `agent`, or `user`, or `w`, `a`, or `u`, and with `-o` `both` or `all` [default: `config.default.scope`, else work] |
| `--defaults <MODE>` | How a key the config does not set is written: `active`, set to its default, or `passive`, commented [default: `config.defaults`, else active] |
| `-o, --output <PATH>` | Write to PATH in place of stdout, see [-o](#-o-writing-the-files) |
| `--force` | Replace a file `-o` names that exists |

#### config merge

Print a config's values over the defaults: [`config default`](#config-default)'s file, each key the
config sets at its value. A key the config sets that it may not hold is kept, under `# not one of
this config's keys`, in its table, or in a table of its own after the rest, so nothing the config
holds is lost, and a dynamic key's instance, `[repo.category] rust`, is kept as it is. A config that
does not exist merges to the defaults.

Each of the three prints a whole file, so any diff tool compares them: `current` against `merge`
shows what the config leaves at its default and what it sets, and the merged file is a config to
take entries from.

`-s` says which config, as `config default` takes it, the work repo's by default or what
[`config.merge.scope`](vc-config.md#configmergescope) says. A path names the file to merge in place
of the config's own, `-s` saying which one config it is.

```
# The work config over the defaults, and against the file as written
vc config merge
meld <(vc config current) <(vc config merge)

# The user config over its defaults
vc config merge -s user

# Another work config's file over the defaults
vc config merge -s work ../other/.vc-config.md

# Every config, against the files as written, all at once
vc config current -s all -o tmp/current/
vc config merge -s all -o tmp/merge/
meld tmp/current tmp/merge
```

| Argument | Description |
|------|-------------|
| `-s, --scope <SCOPE>` | Which config: `work`, `agent`, or `user`, or `w`, `a`, or `u`, and with `-o` `both` or `all` [default: `config.merge.scope`, else work] |
| `[PATH]` | The config file to merge, in place of the scope's own |
| `--defaults <MODE>` | How a key the config does not set is written: `active`, set to its default, or `passive`, commented [default: `config.defaults`, else active] |
| `-o, --output <PATH>` | Write to PATH in place of stdout, see [-o](#-o-writing-the-files) |
| `--force` | Replace a file `-o` names that exists |

##### Active or passive defaults

How a config vc-x1 writes, by `init`, `config default`, `config merge`, or `config show`, shows a
key it does not set, the choice of whoever keeps the config:

- `active`, the default: set to its default, so the file holds every value. A later vc-x1's
  changed default reaches it only when taken: `config show`'s three-way diff shows the default
  beside the file, and the merge keeps the file's value.
- `passive`: commented at its default, the value shown, so the file follows vc-x1's defaults and
  a merge differs from it only where the schema does.

A key the config sets is set in either, so a passive file's value chosen by hand stays. The mode is
`--defaults <MODE>` for one run, else [`config.defaults`](vc-config.md#configdefaults) in the work
config, else in the user config, else `active`.

```
vc config merge --defaults passive
vc init my-project --defaults passive
```

##### -o, writing the files

`current`, `default`, `merge`, and [`show`](#config-show) take `-o PATH`, writing in place of stdout, each file written said
on stdout:

- One config: PATH is the file, or, when PATH is a directory or ends in `/`, the config's own name
  in it.
- Several configs: PATH is a directory, made when missing, each config under its own name,
  `work.md`, `agent.md`, and `user.toml`, a path `current` reads under its own name, and `.toml` for
  what `-k toml` made of a `.md`. Two runs into two directories then compare whole, `meld tmp/current
  tmp/merge`.
- A file that exists is refused unless `--force`, and a config's own file always, `--force` or not,
  since a live config is edited by hand. Nothing is written until every file is checked.

#### config show

Show a config three ways, the files [`config current`](#config-current),
[`config merge`](#config-merge), and [`config default`](#config-default) print, in that order, the
merge between the two it is made of. Alone each prints under a heading, `config show: work current`,
`work merge`, and `work default`. With [-o](#-o-writing-the-files) `DIR` each is a file,
`work.current.md`, `work.merge.md`, and `work.default.md`, for a three-way diff whose middle is the
file to edit into the new config, copied into place by hand, since `-o` never writes a config's own
file. A config with no file has no current, and its merge is its default, so it shows the default
alone.

`-s` says which configs, any config scope, as [`config current`](#config-current) takes it, the work
repo's by default or what [`config.show.scope`](vc-config.md#configshowscope) says.

```
# The work config three ways
vc config show

# As files, then edit the middle one
vc config show -o tmp/work/
meld tmp/work/work.current.md tmp/work/work.merge.md tmp/work/work.default.md

# Every config, three files each
vc config show -s all -o tmp/all/
```

| Argument | Description |
|------|-------------|
| `-s, --scope <SCOPE>` | Which configs: `work`, `agent`, `both`, `user`, or `all`, or `w`, `a`, `b`, or `u` [default: `config.show.scope`, else work] |
| `--defaults <MODE>` | How a key the config does not set is written: `active`, set to its default, or `passive`, commented [default: `config.defaults`, else active] |
| `-o, --output <PATH>` | Write a directory of files in place of stdout, see [-o](#-o-writing-the-files) |
| `--force` | Replace a file `-o` names that exists |

### cycle

`vc cycle` runs a cycle's stages, and [`vc rung`](#rung) the acts of each rung between them.
[Cycle examples](#cycle-examples) shows them in use, the order they run in is a recipe in
[AGENTS.md > Recipes](AGENTS.md#recipes), and how a change is made here is
[CONTRIBUTING.md](CONTRIBUTING.md#how-a-change-is-made). Each stage is defined by its `--help`.

A later stage chains as a flag, so `vc cycle close main -s b --land --push` closes, lands, and
publishes in one invocation.

#### cycle plan

Plan a cycle, in two steps: `plan start` makes its bookmarks and its record, and `plan commit`
commits the plan once it is written.

#### cycle plan start

Make the cycle's two bookmarks and its record. `--title "..." [--body "..."]` also describes the
work `@`, so `jj st` shows the cycle before its first commit, and the agent `@` gets a copy. With no
`--title` your editor asks for both, the first `## Todo` entry's title offered. The bookmarks bound
the cycle's commits ([A cycle's commits](notes/revsets.md#a-cycles-commits)).

#### cycle plan commit

Commit the plan, which is the cycle's opening.

#### cycle ladder

Make the ladder in `zTOC.md` from the rung headings in `TODO.md`. Every commit of a cycle does it
too, so run it to see the ladder while you plan.

#### cycle status

Say where the cycle stands, what is set aside, and what is next. It changes nothing.

#### cycle close

End the cycle. Its shape is said here: `close main` makes a trapezoid from `main`, `close` one from
the cycle's opening, `--linear` no merge, and `--squash` one commit. Run again before the Land, it
changes the shape, and `close main` takes in a `main` that moved.

#### cycle squash

Make the cycle one commit, as `close --squash` does. With no `--body` and no `--default-body` either
one opens your editor on the rungs' bodies.

#### cycle land

Land the closed cycle on a target: the target moves forward to the cycle's last commit, and the
cycle's bookmarks are deleted. `--push` publishes the target.

#### cycle ff

Move the target forward and delete the cycle's bookmarks here, one step of `cycle land`. It makes no
commit and pushes nothing.

#### cycle push

Publish what the cycle's state calls for: a draft's bookmarks, or the target after a Land made here.

### desc

`vc desc` acts on the descriptions of commits: it shows them, and checks and fixes the trailers that
link the two repos.

#### desc check

Read-only scan of commit descriptions against the other repo. `-s`, `w` by default in a dual
workspace, says whose commits are checked: `w` the work repo's against the agent repo, `a` the
reverse, `b` both directions, one table per side under its label. `-R` is optional and says where, a
path anywhere in the workspace, the cwd without it. `-s p` is refused, a plain repo having no other
repo. The other repo is the workspace's other side, or `--other-repo`'s, which needs `-s w` or `-s a`,
since it is the other repo of one side. Reports status per commit: `ok` (every ochid valid), `lost`
(one says `lost`, the others valid), `none` (every one says `none`), `err` (issues found),
`miss` (no ochid trailer), or `@` (the work `@`, which has no trailer yet). It exits non-zero on
an `err`, and a `miss` fails nothing. The `OCHID` column is `list`'s: the last commit linked to, and
`+1` for one more.

The last line counts the commits by status. With more than ten commits, those that are not `ok` are
listed again above it, so that none is missed in a long run:

```text
not ok:
miss  lxonplwlulwq                         feat: x  [no matching title in other repo]
err   mnonktwnuywp  /.claude/mzovqnqsmnlk  feat: y  [not found: mzovqnqsmnlk]

1 err, 0 lost, 0 none, 1 miss, 1059 ok (of 1061 total)
```

Every `ochid` on a commit is checked, in any form, whatever the last one is. An `orepo` is checked too, offline, from the two
repos and what they know of their remotes, and one naming the wrong repo is an `err` that [`trailers
update`](#trailers) repairs: it must name the other repo's `origin`. A work commit whose agent
partner is not pushed gets `[note: ...]` at the end of its line, which counts them when it has several.
That is no error, since it is normal before a push. An older commit's `ocid` and `pcid` lines are not checked at all, since they name SHAs a
squash may change and the `ochid` is the link.

A commit with no `orepo` passes, an older or `--no-url-trailer` commit having none. It does not fetch
the URLs, so a private repo's link is not told apart from a broken one.

```
# The work repo's newest five commits
vc desc check -n 5

# The newest five of each side
vc desc check -s b -n 5

# Both directions, all ancestors of @ on each side
vc desc check -s b -r '::@'

# The work repo's commits against an explicit other repo
vc desc check -s w --other-repo .agent-session -r '::@'

# The agent repo's commits, the newest 20 of @'s ancestors
vc desc check -s a -r '::@' -n 20
```

`-r` is a jj revset and `-n` the most commits scanned, as on `list`
([Revision and count](#revision-and-count)). With no `-r` it is the newest commit below `@`, and
`-n 10` the newest ten.

Use `--help` for the full status label legend.

#### desc fix

Fix commit descriptions against the other repo. Default is dry-run, so use `--no-dry-run` to write
changes. `-s` says whose commits are fixed, as in [`desc check`](#desc-check), the work repo's by
default. The other repo is the workspace's other side by default.

Each `ochid:` line of a commit is checked and repaired by itself:

- A line that is right stays as it is, and so does `lost` or `none`.
- When one line cannot be repaired, the commit is an `err`, and none of its lines change.
- `--fallback` replaces only a line whose ID is not found.

It prints a line for each commit, with the columns of [`desc check`](#desc-check). The last line counts
them by status, and says when it was a dry run:

```text
STAT  CHID          OCHID                  TITLE
fix   tmsqqknqlmnu  wlvzoqyo +1            feat: x  [len: 8 (want 12)]
      -> ochid: wlvzoqyoyvnl
ok    pxntouowonnn  oorlqnmlymxo           feat: y

dry run, nothing written: 0 err, 1 to fix, 0 skip, 1 ok (of 2 total)
```

```
# Dry-run: show what would be fixed
vc desc fix -r '::@'

# Actually fix
vc desc fix -r '::@' --no-dry-run

# Add missing trailers, `orepo` and `ochid`, by matching title
vc desc fix -r '::@' --add-missing

# Both repos' commits
vc desc fix -s b -r '::@'

# Limit fixes
vc desc fix -r '::@' --no-dry-run -m 3

# Use a fallback for IDs not found in other repo
vc desc fix -r '::@' --fallback lost
```

`-r` is a jj revset and `-n` the most commits scanned, as on `list`
([Revision and count](#revision-and-count)). With no `-r` it is the newest commit below `@`, and
`-n 10` the newest ten.

| Flag | Description |
|------|-------------|
| `-s, --scope <SCOPE>` | Whose commits are fixed, `w`, `a`, or `b` [default: `w`] |
| `--other-repo <PATH>` | The other repo, with `-s w` or `-s a` [default: the workspace's other side] |
| `--no-dry-run` | Write fixes [default: dry-run] |
| `--add-missing` | Infer and add `orepo` and `ochid` for commits without one |
| `-m, --max-fixes <N>` | Stop fixing after N commits changed, of both repos together [default: all] |
| `--fallback <VALUE>` | Replacement for IDs not found in other repo |
| `--id-len <N>` | Expected changeID length [default: 12] |
| `--title <TEXT>` | New title for each commit whose `ochid` is repaired, so for a range of one commit |

Use `--help` for the full status label legend.

#### desc show

Print a commit's ids, bookmarks, and title on one line, and its body under it, trailers included.
The commit is `@` unless `-r` says which ([Revision and count](#revision-and-count)).

```
vc desc show -r @-                   # the last commit
vc desc show -r '::@' -n 3           # the newest three
```

### init

Create a new project, a dual workspace by default: a work repo with its agent repo nested inside
it, at `.agent-session` unless `--agent-dir` names another directory. Both repos are initialized
with `git` and `jj`, configured with `.vc-config.md`, and pushed to GitHub. The work repo ignores
the agent repo's directory, and its config records where the agent repo is and what its remote
calls it, so `vc clone` fetches both. `-s por` creates a plain single repo instead, and a URL
target needs no user config, the way to a plain repo with none:

```
vc init git@github.com:owner/my-project.git -s por
```

The agent repo's remote name is the work repo's name plus `.agent-session`, beside the work repo
under the same owner:

- `--agent-suffix` replaces the suffix, and must begin with `.` or `-`.
- `--agent-repo` gives the whole name instead, and the two conflict.
- The directory and the remote name are chosen separately, so `--agent-dir` changes neither name.
- A workspace created before 0.84.12 records no remote name, and its suffix is then read from
  `repos.agent-dir`, `.claude` for most, the directory init used then.

```
# Create public project in current directory (GitHub via gh)
vc init my-project

# A URL or a path target. A slashed target with no path prefix
# (`myorg/my-project`) is refused: it reads equally as a path and
# as an owner/name shorthand.
vc init https://github.com/myorg/my-project
vc init ~/projects/my-project
vc init ./sub/dir/my-project

# Create private repos
vc init my-project --private

# Local bare remotes instead of GitHub (offline; used by fixtures)
vc init my-project --repo local=/path/to/parent

# Local remotes, a test workspace's: the workspace at the target, its bare remotes in
# remotes/wt4.git and remotes/wt4.agent-session.git, and nothing leaves this machine
vc init ./wt4 --local-remotes ./remotes

# The same, the directory the user config's `[default] local-remotes`
vc init ./wt4 --local-remotes

# Preview without executing
vc init my-project --dry-run

# Convert an existing plain directory into a dual workspace
vc init . --adopt

# Rehearse converting an existing repo, a clone or `cargo new`'s: its remotes in
# remotes/, the old origin kept as `upstream`, and nothing leaves this machine
vc init ./t1 --local-remotes ./remotes --adopt --upstream

# Name the agent repo's directory and its remote
vc init my-project --agent-dir .sessions --agent-suffix -sessions
vc init my-project --agent-repo my-project.claude
```

| Flag | Description |
|------|-------------|
| `<TARGET>` | What to create: a URL, a path, or a bare NAME, the one positional, required |
| `--local-remotes [DIR]` | Make the remotes bare repos on this machine, `<name>.git` and `<name>.agent-session.git` in DIR, so workspaces share it. Bare, DIR is the user config's `[default] local-remotes`, refused when unset, and the bare form goes after TARGET or before another option |
| `--name <NAME>` | Repo directory name override (URL form only) |
| `--account <NAME>` | Pick `[account.<a>]` from user config |
| `--repo <CAT[=VAL]>` | Repo target, e.g. `local=<PARENT>` for local bare remotes |
| `-s, --scope <SCOPE>` | `both`, a dual workspace, or `por`, a plain single repo (no agent repo) [default: both] |
| `--adopt` | Convert an existing TARGET into a dual workspace (see below) |
| `--upstream [NAME]` | With `--local-remotes` and `--adopt`, keep the old `origin` as NAME [default: upstream], removed otherwise |
| `--no-url-trailer` | Stamp `ochid:` alone, with no `orepo:` line |
| `--agent-dir <DIR>` | The agent repo's directory, one name [default: .agent-session] |
| `--agent-repo <NAME>` | The agent repo's whole remote name |
| `--agent-suffix <SUFFIX>` | The work repo's name plus this names the agent repo [default: .agent-session] |
| `--defaults <MODE>` | How the configs show a key they do not set: `active`, set to its default, or `passive`, commented [default: `config.defaults`, else active] |
| `--private` | Create private GitHub repos [default: public] |
| `--dry-run` | Show what would be done without executing |
| `--push-retries <N>` | Max push retries after repo creation [default: 5] |
| `--push-retry-delay <N>` | Seconds between push retries [default: 3] |
| `--config <none\|PATH>` | Override the canned config write, under the name the source's carrier calls for. Only with `-s por` |
| `--from <SOURCE>` | Copy the file set of SOURCE, a directory, into the work repo before its first commit ([The file set](#the-file-set)) |
| `--file-set <PATH>` | The manifest `--from` copies by [default: SOURCE/file-set.toml] |
| `-c, --custom` | With `--from`, copy the set's optional files too, SOURCE's own `custom.md` for one |

init makes a bare workspace, the repos with only `.vc-config.md` and `.gitignore` in them, and the
work repo with the cycle-record's `TODO.md` and `zTOC.md` too, each a skeleton of the headings a
cycle's record is written into, so a first Todo can be written and [`cycle plan start`](#cycle) run with
no file made by hand. A record file an adopted directory or repo has is kept. What else goes in the
workspace is a file set's, copied by `--from`. `--use-template`, which copied template directories
in, is gone.

#### The config init writes

Each repo's `.vc-config.md` is an entry per table: the table's name, each key's doc over its default,
or its example, set or not, when it has none, and a link to its documentation, and a `toml` fence of
the table's own. Each file shows every key that repo's config may hold. The keys `init` sets,
`[repos]` and the work-repo's `[remote] agent-repo`, are active, and every other key with a default
is set to it, the file owning every value, or with `--defaults passive`, or `passive` in the user
config's [`config.defaults`](vc-config.md#configdefaults), commented at it, following vc-x1's
([Active or passive defaults](#active-or-passive-defaults)). A key with none is commented at its
`example`, so setting one is uncommenting it in place. [vc-config-model.md](vc-config-model.md) is
what [`config default -s work`](#config-default) prints, so it and a new work-repo's file differ in
the keys `init` sets alone. An entry:

````markdown
## [squash]

yes: Default for squash --push: act without asking once the precheck found work
  - default: true
  - reference: [squash.yes](https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#squashyes)

```toml
[squash]
yes = true
```
````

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
vc init ./hello --local-remotes ./remotes --from ../vc-x1 --dry-run
vc init ./hello --local-remotes ./remotes --from ../vc-x1 -c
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
  come from `--repo` as for a fresh init, and both are pushed. A working copy with changes
  is refused, and a git-only repo's colocation is then taken back. A repo with no commits, as
  `cargo new` leaves one, has its content committed, as a plain directory has.
- With `--local-remotes`, any of these is adopted with local remotes: its remotes are in DIR, and
  an `origin` it has, on GitHub, another host, or a path, is replaced, its history pushed to
  `DIR/<name>.git`. The old `origin` is removed, or kept by `--upstream [NAME]` to fetch from,
  a NAME the repo has already being refused.
- A single-repo workspace, one whose config declares `repos.work-dir` alone, such as `init -s por`
  makes: adopted as the repo above, except that its config is edited in place. `agent =` goes into
  `[repos]` and `agent-repo =` under `[remote]`, each in place of the line showing it commented out
  when there is one, and every other line, prose and comments included, stays as it was.
- A dual-repo workspace is refused, having nothing to grow.

`--adopt` is refused with `-s por`, and on a target that does not exist.

Requires `gh` (authenticated) and `jj` to be installed (`gh` only when a repo is made on GitHub).

### list

List commits, one a line, the newest first: a symbol, the change id, its partner's change id in the
other repo, the bookmarks, and the title. What the symbols and marks mean, and what `-r` takes, is
in [Revision and count](#revision-and-count).

```
vc list -n 5                    # @ and 4 ancestors
vc list -r 'main..@'            # what main does not have
vc list -n 5 -s both            # the same count from each repo
```

### lookup

Show the lines in the other repo that a line in this one relates to. `vc lookup [-s SCOPE]
FILE:LINE` takes a line as an editor, a compiler, or grep prints it, places the file on one
side of the workspace, and resolves it to the window on the other side, work-to-transcript or
transcript-to-work. The requirements are in [What the lookup command
needs](notes/transcript-write.md#what-the-lookup-command-needs).

- `-s`/`--scope` is the side the line is on, `work` or `agent`. Omitted, it is inferred from the
  file's path. Named, a `FILE` that does not exist relative to the current directory is taken
  relative to that side's repo root, so a repo-relative path works from anywhere once the side is
  said. A named side the path disagrees with is an error, never a hint.
- `FILE:LINE` splits at its last colon, so a path holding a colon still parses, and the line must
  exist in the file on disk, or with `-r` in the file as of REV.
- The workspace is `-R`/`--repo` when given, else found from the file.
- `-r`/`--revision REV` reads the line from the file as of REV instead of from disk, for a line
  the working copy no longer holds, such as a cycle-record line the next opening deleted.

A work line prints the commit it arrived in, blamed at the working copy after a snapshot, and
that commit's partner by its `ochid:` trailer. When the line moved, the commit that first wrote
it follows, and the partner is that commit's. Then come the partner's window, the lines it added to
the session files, and the transcript write in it, with `-C` entries on each side, 3 by default. A
commit with no trailer prints its candidate partners, the
agent commits within `--tolerance` seconds of it, 60 by default, nearest first:

```
work TODO.md:21
    The first decision needs revising.
commit  pvwlykkzzkrm TODO.md:21 fix: the design note closing
written kqypoowtvqlr fix: the design note opening
partner tuuorrslltms fix: the design note opening
window 1d000000-0000-4000-8000-000000000001.jsonl:43-51
window 1d000000-0000-4000-8000-000000000002.jsonl:1-8
write   1d000000-0000-4000-8000-000000000002.jsonl:7
    1d000000-0000-4000-8000-000000000002.jsonl:6 2026-09-12 20:23:47Z result Changes to push to origin:
  > 1d000000-0000-4000-8000-000000000002.jsonl:7 2026-09-12 20:23:48Z tool Edit: .../dr-1/TODO.md
    1d000000-0000-4000-8000-000000000002.jsonl:8 2026-09-12 20:23:49Z result The file .../dr-1/TODO.md has been updated...
```

An agent line, a session file's line, prints as the rendered transcript entry, then the agent
commit that appended it, blamed at the agent repo's working copy after a snapshot, and every work
commit that commit's `ochid:` trailers name, the work commits its push published. Each work
commit's diff is the window, printed as `FILE:START-END` regions with their removed and added
lines. When the line is a transcript write the window narrows to the files it wrote, one for a
`Write` or `Edit` and every changed file a `Bash` command names, and any other line is discussion
and takes the diff whole. A line in the agent `@` has no partner yet, and the output says so:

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
vc lookup TODO.md:53                      # the side inferred from the path
vc lookup -s agent e355f8b2.jsonl:1200 # repo-relative under the agent repo
vc lookup ../proj/TODO.md:53              # a workspace elsewhere
vc lookup TODO.md:11 -r main-             # the line as of a revision
```

### markdown

`vc markdown` acts on markdown files.

#### markdown check

Check that a markdown record renders and links as written, so a dead anchor or a broken code span
is found by a command rather than by a reader. Five checks:

- every `](#slug)` link and `[N]: #slug` definition resolves to a heading in the same file
- every `[[N]]` citation has an `[N]:` definition, and every definition is cited, counting the
  `[text][N]` reference-link form a ladder rung uses for its own subsection
- no two headings slug to the same anchor, which markdown resolves silently, so every link to it
  reaches the first heading
- no code span is cut off by a line that starts a block, a heading or an HTML block such as
  `<dir`, which renders the span's backtick as text and the rest as something else
- every link that leads out of the file, `](other.md#slug)`, `](LICENSE)`, or `[label]: other.md`,
  leads to a file that is there, and to a heading of it when it names one

Code spans pair as CommonMark pairs them, across a paragraph's lines, so a link or a citation in a
span is code and one after a wrapped span is seen. Read-only, it prints each issue, then a summary
that opens with their count, and exits non-zero when there is any.

A path is read as GitHub reads it, from the file that holds the link, or from the workspace root when
it starts with `/`. No network is used without `--external`:

- A URL of the repo's own files, its `origin` and `/blob/HEAD/`, is looked up in the tree.
- A URL of another site is counted as external, and checked only with `--external`.
- A path out of the workspace, a sibling project's, is checked when it is on this machine, and
  counted when it is not.

Beside the checks two style counts, never a failure: a link whose text began on an earlier line, a
`](` or `][` with no `[` of its own before it, which a search for the link's text misses, and a
code span whose backticks are on two lines, which a search for its text misses too. The rule they
count is [Line widths](./agent-data/prose.md#line-widths)', a style to strive for, so the summary
says how many and `-v` names each.

With no path it checks the work-repo's tracked `.md`, so an ignored file is out, less what the
workspace's `.vc-config.md` skips, a list of paths, a trailing `/` a directory, where a record
nothing may fix, frozen history, is named:

```toml
[markdown.check]
skip = ["notes/chores/", "notes/done.md"]
```

Absent, nothing is skipped. A path named on the command line is checked whatever the skip says, a
directory walked for its `.md`.

```
# The work-repo's tracked markdown, less the skip
vc markdown check

# Files and directories, which is also how the frozen history is
# checked, since the skip does not apply to a path named
vc markdown check TODO.md notes/chores

# The links to other sites too
vc markdown check --external

# -v adds per-file counts and each link and code span that spans
# a line, -vv a line per site (every link with how it resolved,
# every heading with the slug it produced)
vc -vv markdown check TODO.md
```

The summary counts links rather than files, so a pass says how much it covered and how much it did
not:

```
markdown check: 0 issue(s) found, 48 files, 940 link(s) checked, 51 external and 0 outside the workspace skipped, 980 heading(s), 60 link(s) and 182 code span(s) span a line
```

`--external` asks each site for the pages that the links lead to, several at a time, a page asked for
once whatever number of links lead to it:

- A page that its site says is not there, 404 or 410, is an issue. A private one looks the same.
- A site that is down, slow, or refuses a program is reported, and fails nothing, since the file is not
  at fault.
- A page that was there is not asked for again for 7 days. The file `~/.cache/vc/links`, or `vc/links`
  under `$XDG_CACHE_HOME`, keeps them, a line for each, and deleting it asks for all.
- A URL's `#fragment` is not checked, and a URL that is only text, with no link around it, is not
  looked at.

| Flag | Description |
|------|-------------|
| `--external` | Ask the other sites for the pages that the links lead to [default: they are counted] |

A failing target names the nearest heading in the file when one is close enough to be worth
naming, so the fix usually does not need the file opened.

The slug algorithm is the one [notes.md](./agent-data/notes.md#markdown-anchor-links) documents:
lowercase, drop every character that is not alphanumeric, a hyphen, or an underscore, and map each
remaining space to one hyphen. Adjacent spaces are not collapsed, so `a + b` becomes `a--b` while
`a: b` becomes `a-b`.

### merge

Add the sources named to one target commit's parents, after the ones it has, keeping the target's
own change, description, and change id, so its trailer stays right. The target's tree becomes the
merge of all its parents with its own change applied, `jj rebase -r <target> -o <p1> ... -o <s1>
...`. One target, empty or not, and N sources, with no assumption about where either lives: each
FROM is a revset of one or more commits, a bookmark, `main`, a change id, an earlier merge, a root,
added oldest first. Merging sources one at a time and all at once give the same tree.

```
vc merge @ A B                             # two lines of work into @
vc merge @ C                               # one more, after A and B
vc merge X 'bookmarks(glob:"f-*")'         # every bookmark matching, at once
vc merge @ main --dry-run                  # say what it would do
vc merge -s p -R ../other @ main           # a plain repo
```

TARGET and one FROM or more are required positionals. `-s` is `w` or `p`, since the agent repo never
holds a merge, `w` by default in a dual workspace and `p` elsewhere. A source that is already a
parent is skipped, and a merge adding nothing changes nothing. Removing a parent is not a merge:
`jj undo` takes back the last one, and `jj rebase -r <target> -o ...` sets any parents. Refused: a
source that is the target or a descendant of it, a repo that has a conflict already, and a target in
jj's `immutable()`, under jj's aliases and yours, unless `--ignore-immutable`, as `jj` refuses it. A
rung pushed to its cycle bookmark is mutable to jj, and the push after its rewrite takes approval
like any other. Reported and allowed: a conflicted result, left as jj leaves it with
`jj resolve --list` named. A source that is an ancestor of another, `main` below the last rung, is
the no-fast-forward shape a closing is, so it is neither refused nor reported.

### push

Send bookmarks to `origin` from the commits they are on. Push makes no commit and rewrites none, so
what was in the repos when the push was asked for is what goes out, and neither repo need be clean:
the agent `@` never is, since a session writes its last lines after the agent's last command, and
they go into the next agent commit. A stage's `--push` and `squash --push` send through the same code
once their own work is done. A cycle's bookmark takes its `<name>.opening` with it, and a cycle
whose plan is not committed is refused.

```bash
vc push feat-x                    # feat-x where it is, and the agent-repo's main
vc push feat-x rel=@-             # and rel, put on @- first, made there when new
vc push -b feat-x,rel=@-          # the same, as -b's list
vc push -r @-                     # each bookmark on the work @-
vc push feat-x a#wip              # the agent-repo's wip in place of its main
vc push w#new=lone@origin         # a local name for a bookmark left on origin alone
vc push -s a main                 # the agent-repo alone, its main
vc push -s p -R ../other main     # a plain repo
vc push                           # list what could be sent, and ask once
vc push --dry-run                 # say what would be sent, send nothing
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
  one does not, nothing is sent, and the message names `rung commit -s a` when the agent commit
  is not made yet, or the command that sends the bookmark it is on.
- A bookmark's standing is new, up to date, ahead, behind, or diverged. Up to date sends nothing,
  and new and ahead are sent. Behind and diverged would be forced, and the push asks first, saying
  which and how many commits `origin` would lose, `--yes` answering. A `<NAME>=<REV>` that moves a
  bookmark back or sideways is asked about in the same question. A stage's draft push asks the
  same, and a Land's push refuses one.

Rerunning is safe: a bookmark already where `origin` has it is up to date and sends nothing.
`--step` pauses between the work-repo's push and the agent-repo's.

| Flag | Description |
|------|-------------|
| `[BOOKMARK]...` | Bookmarks to send, each as `-b` takes it |
| `-b, --bookmark <BOOKMARK>` | Send this bookmark, `<NAME>` or `<NAME>=<REV>`, a repo label first with `-s b`. Repeatable, or a comma-separated list |
| `-r, --revision <REVSET>` | Send the bookmarks on these commits, a repo label first with `-s b`. Repeatable |
| `-s, --scope <SCOPE>` | `b|both`, `w|work`, `a|agent`, or `p|por` [default: `b` in either side of a dual workspace, `p` elsewhere] |
| `-R, --repo <PATH>` | Where: a path in the workspace, or the plain repo [default: the cwd] |
| `--dry-run` | Say what would be sent, and send nothing |
| `--step` | Pause between the work-repo's push and the agent-repo's |
| `-y, --yes` | Answer yes: to a bare push's question, to a move that is not forward, and to `--step` |

[`squash --push`](#squash---push) is the one that folds the agent `@` into its last commit and pushes,
the user's after a session.

### repo

`vc repo` holds what is done to a workspace's repos as a whole, a noun and its verbs as `cycle`
and `rung` are: [`delete`](#repo-delete), [`rename`](#repo-rename), and [`move`](#repo-move).

#### repo delete

Remove a workspace from this machine, the cleanup a test workspace made by `init --local-remotes`
needs. The workspace is found by its `.vc-config.md`: PATH is its root, or the current directory is
inside it, and a PATH inside a workspace but not its root is refused.

```
# See what would go, removing nothing
vc repo delete --dry-run ~/tmp/my-test

# Remove it, keeping its bare remotes, though it holds unpushed work
vc repo delete --force ~/tmp/my-test

# Remove it, its bare remotes included, without asking
vc repo delete ~/tmp/my-test --local-remotes --force --yes

# Remove its bare remotes alone, the workspace kept
vc repo delete ~/tmp/my-test --only-local-remotes --force

# The workspace is gone already: remove the remotes it had, found by name
vc repo delete ~/tmp/my-test --local-remotes --force

# The remotes are in a directory other than the user config's default
vc repo delete ~/tmp/my-test --local-remotes ~/tmp/remotes --force
```

What each does, `ws` a workspace with local remotes:

| Command | Clean workspace | Changes in `@`, or commits not pushed | Workspace gone |
|---|---|---|---|
| `repo delete ws` | deletes the workspace, keeps the remotes | refused, names `--force` | refused, no workspace |
| `repo delete ws --force` | the same | deletes the workspace, keeps the remotes | refused, no workspace |
| `repo delete ws --local-remotes --force` | deletes both | deletes both | deletes the remotes, found by name |
| `repo delete ws --only-local-remotes --force` | deletes the remotes, keeps the workspace | the same | deletes the remotes, found by name |
| either remotes flag without `--force` | refused, names the command | refused, names the command | refused, names the command |
| either remotes flag, a remote not in its directory | refused, names the directory | refused, names the directory | no remote found there |

- What goes: the work-repo's directory, the agent-repo's when the config puts it outside, and the
  Claude Code symlink, `~/.claude/projects/<encoded root>`, when it points at the agent-repo. A
  symlink pointing elsewhere, or a directory Claude Code made there, is left and named.
- `--local-remotes` adds the bare repos the two `origin`s are, when they are paths on this machine.
  A remote reached by a URL, GitHub's or any host's, is never touched, and `--local-remotes` over one
  is refused. It chooses what is removed and accepts no loss.
- What removes the last copy of anything is refused, each loss named: changes in the
  work `@`, commits no remote bookmark reaches, and, under `--local-remotes`, the remotes
  themselves, the pushed commits' other copy, so `--local-remotes` is refused without `--force`
  even when the workspace is clean. The agent `@` holds the session's data and is listed, never
  refused.
- `--only-local-remotes` removes those bare repos and nothing else: the workspace and its symlink
  stay, its `origin`s then naming nothing, which the plan says. Unpushed work is no refusal, since
  the workspace keeps it. It does not go with `--local-remotes`.
- Either remotes flag takes the remotes' directory, `--local-remotes [DIR]`, and without one the
  directory is the user config's `[default] local-remotes`, as `init --local-remotes [DIR]` reads
  it. An `origin` that is not in that directory is refused, naming the directory it is in, so a
  bare repo somewhere unexpected is never removed, and a run with no directory named and none
  configured is refused the same way. `--force` lifts neither. Write PATH before the flag, or
  `--` before PATH, since the flag takes the word after it as its DIR.
- A workspace already gone has no `origin` to read, so under either remotes flag, PATH where the
  workspace was, its remotes are found by name, `<name>.git` and `<name>.agent-session.git` as
  `init --local-remotes` names them, in that directory. Each one found is listed before the question, a path that is no bare repo is
  kept, and they are removed both or neither: finding one alone removes nothing, so a name that
  fits one remote of another workspace is refused, and what is there is removed by hand.
- `--force` accepts the loss and deletes anyway, what is lost listed in the plan, and a refusal it
  lifts ends with the command to run again, "to delete anyway: `vc repo delete <PATH> --force`".
  It lifts no other refusal, a URL origin under `--local-remotes` for one.
- The plan is printed first and asked about. `--yes` removes without asking and lifts no refusal,
  and with no terminal and no `--yes` the run is refused. After it, one line says the outcome, and `-v` prints each step
  as it runs.
- A dual workspace alone, so `-s` is hidden: `-s b` is taken, `-s w`, `-s a`, and `-s p` are
  refused with the reason, and a workspace with no agent repo is refused.
- The order is the symlink, the origins, an agent-repo outside, and the work-repo last, so a run
  that stops leaves the workspace findable and a second run removes the rest.
- Run from inside the workspace, it removes it and says the shell's directory went with it.

| Flag | Description |
|------|-------------|
| `--local-remotes [DIR]` | Also remove the bare repos the `origin`s are, paths on this machine in DIR, refused without `--force` [default DIR: the user config's `[default] local-remotes`] |
| `--only-local-remotes [DIR]` | Remove the bare repos alone, the workspace kept, refused without `--force`, DIR as above |
| `--force` | Delete although work is lost: changes in `@`, commits not pushed, and with `--local-remotes` the pushed commits' other copy |
| `--yes` | Remove without asking, a refusal still refusing |
| `--dry-run` | Print the plan and remove nothing |
| `-v` | Print each step as it runs |

#### repo move

Move a workspace into another directory, its name kept.

```
# Move it under ~/work, asking first
vc repo move ~/tmp/my-test ~/work
```

- What moves: the work-repo's directory, with the agent-repo inside it, and the Claude Code symlink,
  made for the new root. No remote is touched and no config changes.
- An `origin` that is a `./` or `../` path is rewritten as the path from the new place, and an
  absolute path or a URL is kept.
- What stops it: DIR missing or no directory, DIR inside the workspace, the workspace in DIR
  already or its name taken there, a Claude Code symlink for the new root there already, DIR on
  another filesystem, and an agent-repo outside the
  work-repo, which is moved by hand.
- A dual workspace alone, so `-s` is hidden: `-s b` is taken, `-s w`, `-s a`, and `-s p` are
  refused, and a workspace with no agent repo is refused. The flags are `rename`'s, `--local` and
  `--remote` aside.

#### repo rename

Give a workspace, or its agent side alone, a new name. CURRENT says which: the workspace's root, `.`
when the current directory is it, renames the workspace, its agent following, and its agent
directory renames the agent side alone. The workspace is found as `repo delete` finds it.

```
# See what would change, changing nothing
vc repo rename --dry-run ~/tmp/my-test my-test2

# Rename it, its GitHub repos or bare remotes included, without asking
vc repo rename --yes ~/tmp/my-test my-test2

# Rename the agent directory, and its remote with it
vc repo rename --yes ~/tmp/my-test/.agent-session .agentsession

# Rename the work remote alone, the directory kept
vc repo rename ~/tmp/my-test --remote my-test.work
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
  work-former` or `agent-former`, and `desc check` reads an older commit's `orepo:` naming one as a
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
- What stops it, before anything changes: changes in `@` or commits no remote bookmark reaches, a
  new directory, bare repo, GitHub name, or symlink already taken, a name GitHub would change, and
  an `origin` it cannot rename.
- The order is the remotes first, so a refusal there leaves the machine as it was, then the URLs,
  the configs, the directories, and the symlink, then the commit. A run stopped after a GitHub
  rename is run again: the plan says which repo GitHub has under the new name already, and goes on.
- No Claude Code session should be running in the workspace: its transcript is written through the
  symlink a rename moves, so a session's own workspace is renamed after the session exits.
- A dual workspace alone, so `-s` is hidden: `-s b` is taken, `-s w`, `-s a`, and `-s p` are
  refused, CURRENT saying the side, and a workspace with no agent repo is refused.

| Flag | Description |
|------|-------------|
| `--remote <NAME>` | The remote's new name, when it is not the one NEW gives, and without NEW, the remote alone |
| `--yes` | Rename without asking |
| `--local` | Commit the edits and push nothing |
| `--dry-run` | Print the plan and change nothing |
| `-v` | Print each step as it runs |

### rung

`vc rung` runs a rung's acts, beside [`vc cycle`](#cycle)'s stages, each defined by its
`--help`.

A rung's diff is read in the working copy, before `rung commit`, and its test is of the commit, so
the build tested names it: a `cargo xtask` build's version carries `@-`'s commit id, which each
squash rewrites, and `cargo xtask install` asks before it takes a build made with edits in `@`,
`--yes` answering. How a review iterates, each fix read as its diff before `rung squash`
folds it in, is the agent-files' [per-rung flow](AGENTS.md#the-per-rung-flow).

#### rung next

Start the next rung: it is marked `(current)`, and its title is put on the work `@`. `--ver` bumps
the version first.

#### rung stop

Leave the rung. Its marker is cleared and its edits are kept, or with `--aside` moved into a commit
of their own, which `rung next` brings back when it starts that rung again.

#### rung commit

Make the rung's review commit, the rung kept `(current)`. It also makes every commit outside a
cycle.

#### rung link

Link work and agent commits made already to each other and to no other. Their text is kept.

#### rung squash

Fold a review's fix into the rung's review commit, or into the closing.

#### rung describe

Change any rung's title or body: its heading, every reference to it, and both commits of its pair.
With `-r` it changes the text of any commit made already, in either repo, in a cycle or not. A
commit of a cycle that is not in progress keeps its title. It also renames the cycle. With neither
`--title` nor `--body` it opens your editor on both, the one `jj desc` opens. A rung that is still
the work `@` has its text there, and its commit uses it when no `--body` is given.

### show

Print a commit in full: its author, ids, parents, children, bookmarks, and description, and the
files it changed. The commit is `@` unless `-r` says which ([Revision and
count](#revision-and-count)). `-f` says how many files to name, 50 by default, and `0` or `all`.

```
vc show -r @-                   # the last commit
vc show -r @- -s both           # the last commit of each repo
vc show -r @- -f all            # every file it changed
```

### squash

Continue a rung: fold the working copies into the pair `rung commit` made. A review's fix in the work
`@` folds into the work commit, and the journal into the agent commit, each keeping its change id,
so both trailers stay right without being touched.

```
vc squash -s b                                       # both sides
vc squash -s w                                       # the work side only, a draft too
vc squash -s w --ignore-immutable                    # a commit in jj's immutable(), main@origin's
vc squash -s b --title "feat: ..." --body @tmp/body.md      # and rewrite the descriptions
vc squash -s p -R ../other                           # a plain repo's @ into its @-
```

`-s` is `b` by default in a dual workspace and `p` elsewhere, and `-R` optional. The agent side goes
by where the partner stands: committed by
`rung commit -s b`, so the journal folds into it, or pending after `rung commit -s w`, so the journal already
is the partner and `rung commit -s a` commits it. A published side goes by where it was
published:

- a draft, a published commit jj counts mutable, a cycle's bookmark pushed for a backup among them,
  is rewritten with a warning, since the cycle is not landed and the next push only moves its
  bookmark: pushing is not what makes a commit history
- a commit in jj's `immutable()`, `main@origin`, tags, and what your `immutable_heads()` adds, is
  history others have, refused without `--ignore-immutable`, as jj refuses it

A linked partner that is already published is left as it is, the journal staying in `@` for the next
agent commit. With `--title` it is folded into and re-described too, refused when it is immutable,
and `-s w` then rewrites the work commit alone. An unpublished linked partner, a Land's agent commit
included, takes the fold, since jj keeps the change id of the commit folded into and the `ochid:`
naming it still resolves.

A work `@-` with no trailer is not a pair's. `--title` with `--body` rewrites the descriptions and
keeps each trailer, the one sanctioned re-describe of a trailer-carrying commit, warned or refused
as a fold is. `--dry-run` prints what it would fold and re-describe, and changes nothing.

#### squash --push

Squash `@` into `@-` and push the bookmark there, capturing a repo's trailing working-copy writes
and publishing them in one step. It moves no bookmark, so it never lands work. Folding into a
commit already on the remote would rewrite published history and force the push, so it asks first,
and the `--yes` flag answers, while a fold into an unpublished commit pushes as a fast-forward.

The primary use case is folding the agent repo's session tail: session data keeps landing in `@`
after the last commit (including the record of the push itself), and only the user, acting after the
agent goes quiet, can capture all of it. After a session in which the agent landed locally, the
agent repo's last commit is not yet published, so `vc squash --push -s a` folds the tail into it
and pushes a fast-forward, and both repos end clean. After a Land the agent already published, it
asks, since the push would be forced, and on a no the tail rides the next agent commit, the next
cycle's opening. Zero ceremony by design:

The bookmark it pushes is the one at the squash target, `@-`, before it starts, and follows the
commit that the squash rewrites. On the agent repo that is `main`, and on a work repo running a
cycle the cycle's bookmark. With several there, `--bookmark` says which. With none there it changes
nothing and names the ways on:

```
error: squash --push: no bookmark is at '@-' in '/w/t1', and it moves none, so nothing is changed
  the nearest is 'main', 3 commits below
  to push the work as a draft: `vc bookmark create <NAME> @-`, then `vc squash --push` again
  to land a cycle: `vc cycle close <TARGET>`, then `vc cycle land <TARGET>`
```

Through 0.87.11 it moved the nearest bookmark there. In a cycle whose own bookmarks had been
deleted that was `main`, which it moved over commits that had never landed and then published. With
`-s b` both repos are checked before either is changed.

Every run begins by asking whether it has work, and ends by saying what it left. A run with nothing
to do prints `<label>: clean` and exits 0 having touched nothing, so the command is safe to call
when you are unsure, and every other run prints that line again after the push. With work found it
acts without asking, which is what `squash.yes` defaults to, and `--ask` turns a confirmation
prompt on. The details of each are in the behavior notes below.

```
# The agent repo: squash @ -> @-, push main, from anywhere in the workspace
vc squash --push -s a

# Both repos, work first: the fold-and-publish, which asks only before a forced push
vc squash --push -s b

# A plain repo with no pair, the current directory's
vc squash --push -s p

# Name the bookmark explicitly, with a custom squash pair, on the work repo
vc squash --push -s w --bookmark feature --into @--

# Confirm before acting, overriding a configured squash.yes
vc squash --push -s a --ask

# Say what it found and what it would do, and change nothing
vc squash --push -s a --dry-run

# Amend a work-in-progress bookmark's published commit on purpose, a forced push
vc squash --push -s w --bookmark feature --yes
```

Plain `squash` leaves the journal in `@` when the agent commit is published, since a fold would rewrite
it, and `--push` asks and folds. `--title`, `--body`, and `--ignore-immutable` are plain `squash`'s and
are refused with it, and the flags in the table are refused without it.

`-s` and `-R` are optional, as for every write command: `-s` says which repos, `b` by default in a
dual workspace and `p` elsewhere, `-R` says where, a path anywhere in the workspace for `w|a|b` or the plain repo itself for `p`, and the cwd
without it. See [Repo set resolution](#sync) under `sync`.

A run that folds into an unpublished commit, as after a local Land, pushes a fast-forward:

```
.agent-session: dirty: @ has changes, bookmark not at origin
squash --push: squashing @ -> @-...
squash --push: push 'main' to origin from /home/me/proj/.agent-session
squash --push: done
.agent-session: clean
```

```
# Nothing to do: no squash, no push, nothing touched
vc squash --push -s a
.agent-session: clean
```

Every at-rest run prints the verdict line before it acts as well as after, so a run that is about
to do something says what it found first:

```
vc: dirty: bookmark not at origin
squash --push: @ is empty, skipping squash, still pushing
squash --push: push 'topic' to origin from /home/me/proj
squash --push: done
vc: clean
```

| Flag | Description |
|------|-------------|
| `--bookmark <NAME>` | Bookmark to push, one at the squash target [default: the one there]. |
| `-R, --repo <PATH>` | Where: a path in the workspace, or the plain repo [default: the cwd] |
| `-s, --scope <SCOPE>` | `b\|both`, `w\|work`, `a\|agent`, or `p\|por` [default: `b` in either side of a dual workspace, `p` elsewhere] |
| `--dry-run` | Say what it found and what it would do, and change nothing |
| `--from <REV>` | The commit that is squashed [default: @] |
| `--into <REV>` | The commit it is squashed into, whose bookmark is pushed [default: @-] |
| `-y, --yes` | Act without asking, once the precheck found work, and confirm a forced push |
| `--ask` | Ask before acting, overriding a configured `squash.yes` |

Behavior notes:

- Runs synchronously, so a failure is a visible non-zero exit. (Replaces the `finalize`
  subcommand, whose detached background child could be killed silently at command exit.)
- A precheck asks whether the run has work, reading the verdict `status` computes (the working copy
  at rest, the bookmark at its origin). Nothing to do prints `<label>: clean`
  and exits 0 having touched nothing, `<label>` being the repo's directory name.
- Every other run prints the same line after the push, so the state it left is reported rather than
  looked up. That line is a report only: the agent repo's transcript grows while the push runs, so a
  correct push often reads `dirty: @ has changes` a moment later, and the exit code says whether the
  push completed, not what the after-check found.
- With work found, it asks before acting when asking is on. `squash.yes` sets the default and
  is `true`, so a bare run still acts without asking as it always has. `--ask` turns the prompt on
  for one run and `-y`/`--yes` turns it off, which is why `--ask` exists rather than a `--no-yes`: a
  boolean flag cannot turn a configured `true` back off. The key is read from the repo `-R` points
  at, so the two sides of a workspace may answer differently. With the prompt on, a non-tty run is
  an error naming `--yes` rather than a hang, the rule [`push --step`](#push) follows, and declining
  is an error too, so a scripted run learns it did not happen. A run the precheck found clean never
  reaches the prompt.
- With an empty `@` but work still to do, it skips the squash and still pushes.
- If the bookmark doesn't match `<bookmark>@origin` at start (an earlier publish was lost, see
  [agent-repo check](#agent-repo-check)), it says so and proceeds: publishing is its job.
- It asks before a forced push. With `-s b` it asks about both repos before it changes either, so a
  no leaves both as they were. When the squash would fold into a target already in
  `::<bookmark>@origin`, or `<bookmark>@origin` is not an ancestor of the target, the push would be
  forced, so it warns "squash --push: the push of '<bm>' is forced, since <why>" and asks "rewrite
  the published '<bm>@origin'? [y/N]". The `--yes` flag answers in advance, a configured
  `squash.yes` never does, and without a tty and `--yes` it is an error that changes nothing. A
  bookmark with no remote yet is never asked about.
- Preflight refuses bad states before rewriting anything: unresolvable squash revsets, an
  ochid-dropping squash (see [Testing the ochid-trailer guard](CONTRIBUTING.md#testing-the-ochid-trailer-guard)),
  conflicts, a missing or untracked bookmark or one that is not at the target, an undescribed push
  target.

See [inline session push + squash --push
(0.69.0)](./notes/chores/chores-13.md#feat-inline-session-push--squash-push-0690) for design
details.

### status

Working-copy status of the workspace's repos in one call, alias `st`, and the verdict At rest's
"clean" asks for. Each scoped repo prints under its label, `work` for the work repo and the agent
repo's directory name for the agent repo, in the shape `jj st` prints: the changed paths with
their letter (`M`, `A`, `D`, a rename showing as a `D` and an `A`), the `Working copy (@)` line,
and one `Parent commit (@-)` line per parent. One verdict line ends the output:

- `status: clean` when every scoped `@` is empty and has no description
- `status: dirty: <label> @ has changes, ...` naming each repo that is not, and why: `@ has
  changes` or `@ is described`, since an empty described `@` is an intent nothing has published

Commits that are on this machine alone are counted, under their repo and at the end of the verdict:

```
status: clean, UNPUSHED commits: work 1, .agent-session 3
```

They are the commits below `@` that no remote bookmark reaches, as last fetched, since `status` asks
no remote. They are not dirt, a local cycle having them by choice. A repo with no `origin` has none.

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
vc status                       # the work repo, the default scope
vc st -s b                      # both repos and the At rest verdict
vc st -s a                      # the agent repo alone
vc st -s p -R ../scratch        # a plain repo, as itself
vc st -s b -R ../other          # ../other's workspace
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

### symlink

`vc symlink` acts on the symlink that leads Claude Code to the agent-repo.

#### symlink create

Create or verify the Claude Code project symlink. Claude Code stores session data in
`~/.claude/projects/<encoded-path>/`. This command creates a symlink from that location to the
workspace's agent-repo directory. The encoded path is the project's absolute path with every
character that is not an ASCII letter or digit replaced by `-`, so `/home/me/io_uring.x1` is
`-home-me-io-uring-x1`. Run it at the workspace root, since it reads the config of the current
directory alone. A target directory that is not there is made.

```
# Create symlink for current project (default target: the directory repos.agent-dir names)
vc symlink create

# Specify a different target
vc symlink create --target /path/to/session-dir

# Replace existing symlink without prompting
vc symlink create -y

# List contents after creation
vc symlink create -l
```

| Flag | Description |
|------|-------------|
| `--target <PATH>` | Directory to link to [default: the one `repos.agent-dir` names] |
| `--symlink-dir <PATH>` | Override symlink parent [default: ~/.claude/projects] |
| `-l, --list` | List contents of symlinked directory after creation |
| `-y, --yes` | Replace existing symlink without prompting |

### sync

Fetch and sync a set of repos to their remotes in one atomic operation: fetch, converge the
bookmark, reposition `@`. With no flags it is both repos in either side of a dual workspace, and the
one repo elsewhere. Name a side or both with `-s` / `--scope`, or point at a different workspace
root or single repo with `-R` / `--repo`. There are no modes: verify-then-act happens inside a
single invocation against one fetch snapshot (a separate check-then-apply pair of runs would race
the remote).

Sync is **safe by default**: before it fetches, it finds out what the fetch would do, and holds a
repo back only where that would tangle local work. A fetch is not a look. jj's `git fetch`:

- moves a tracked bookmark that is behind to the remote's
- leaves one that diverged conflicted
- when the remote rewrote a commit the clone has, as `squash --push` does from another clone,
  follows the rewrite and rebases `@` onto it, which can leave conflict markers in a file `@`
  had edited

So sync looks first, and fetches nothing to do it:

1. It asks the remote where each of its bookmarks is (`git ls-remote`) and compares with the
   last fetch.
2. For the bookmarks that moved, it downloads their commits into the git store with no ref
   moved, so jj sees nothing, and tells each move apart by ancestry: a **fast-forward** only
   added commits, a **rewrite** replaced some.
3. It checks the repo for **local work**: changes in `@` (not asked of the agent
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
$ vc sync --dry-run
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

`--bookmark` names a **work-repo** bookmark only: the agent repo is a linear journal on `main` by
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
- **Agent repo**: no-op when `@-` is already the `main` tip, so `@` keeps its change id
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
vc sync -s b                          # both repos of the dual workspace the cwd is in
vc sync -s b --dry-run                # look only: ask the remote, report, change nothing
vc sync -s b --force                  # sync a repo sync would hold back, rebasing as needed
vc sync -s w                          # only the work repo
vc sync -s a                          # only the agent repo
vc sync -s p -R ../other              # ../other, a plain repo with no pair
vc sync -s b -R ../other              # the dual workspace ../other is in
```

**Repo set resolution.** `-s` says which repos and `-R` says where, each optional, the rule every
write command follows:

1. `-s w|a|b`: the sides of a dual workspace, resolved from the workspace `-R`, or the cwd, is in,
   by its root or either repo, through the root's `.vc-config.md` (`w` -> root, `a` -> the
   root-joined `agent` path, `b` -> both, work first). Outside a workspace it is an error naming
   `-s p`.
2. `-s p`: the repo `-R`, or the cwd, names, as itself. On either side of a dual workspace it is
   an error naming the side and its scope, since a plain operation on a side is half a workspace.
3. No `-s`: `b` in either side of a dual workspace and `p` elsewhere, and the command says which.

A named scope is cwd-portable: from the agent repo's directory, `vc sync -s b` walks up to the
workspace root and resolves both repos by absolute path.

| Flag | Description |
|------|-------------|
| `-s, --scope <SCOPE>` | `w|work`, `a|agent`, `b|both` of a dual workspace, or `p|por`, a plain repo [default: `b` in either side of a dual workspace, `p` elsewhere] |
| `-R, --repo <PATH>` | Where: a path in the workspace, or the plain repo [default: the cwd] |
| `-q, --quiet` | Print only warnings and errors, exit code signals result (for scripts) |
| `--bookmark <NAME>` | Bookmark to sync in the work repo (the agent repo always syncs `main`) [default: main] |
| `--remote <NAME>` | Remote to sync against [default: origin] |
| `--force` | Sync a repo sync would hold back: rebase a diverged bookmark onto its remote, and a non-empty work repo `@` onto the synced bookmark. `--rebase` is the same flag |
| `--dry-run` | Look only: report each repo's state, its local work, and what a sync would do, moving no bookmark, `@`, or remote-tracking ref |

**Output shape.** Sync collapses output based on what it finds:

- **All up-to-date**: one-line summary, `sync: N repos are up to date, nothing to sync`. Nothing
  else (no-op reposition lines are debug-level). Makes "sprinkle sync everywhere" genuinely cheap.
- **Anything else** (`behind` / `rewritten` / `ahead` / `diverged`): per-repo fetch + state
  lines, then the actions run.
- **Held back**: the reasons are listed, and there is no fetch line.
- **Nothing to fetch, with local work**: one line saying the remote has not moved, and the local
  work listed as left untouched.
- **`--dry-run`**: the one-line summary when every repo is level and holds no local work,
  otherwise per repo its state and the local work found.
- **`--quiet`**: warnings and errors alone, and the exit code is the signal. Intended for
  scripts that just need success/failure.

**Note on the `behind` case.** jj's `git fetch` already fast-forwards a tracked local bookmark when
it's a strict ancestor of the incoming remote. Sync reports `behind` all the same, since it
classifies from where the bookmark was before the fetch, and its own `bookmark set` then covers
untracked bookmarks and edge configs where auto-advance is disabled.

### todo

`vc todo` acts on a todo file.

#### todo check

Check that a todo file has the form that [Todo format](agent-data/notes.md#todo-format) describes:

- The sections are there, once each and in order: `## Continuation notes`, `## In Progress`,
  `## Waiting`, `## Todo`, `## Ideas`, `## Bugs`, `## Closed`, and `# References`. `## Bugs` and
  `# References` may be left out.
- An entry of `## Todo` or `## Ideas` is a `###` heading with text under it. A numbered entry, `1.`,
  is an issue.
- An entry of `## Waiting`, a `###` heading or a bullet, says `Waits on`.

```
# Check TODO.md (the default)
vc todo check

# Check the files named
vc todo check path/to/todo.md ../other/TODO.md
```

Read-only, it prints each issue with its line, then a summary with the entries it counted, and exits
non-zero when there is an issue:

```
todo check: 0 issue(s) found, TODO.md, entries checked: 189 Todo, 6 Waiting, 6 Ideas
```

Two entries with one title are found by [`markdown check`](#markdown-check).

### trailers

Work on the trailers of commits made already. `update` is its one verb so far.

#### trailers update

Rewrite a range of work commits' trailers to what is stamped today ([Cross-repo
Linking](#cross-repo-linking-with-git-trailers)), only their descriptions changing, each tree
checked unchanged. It is how a cycle or a test repo moves to a new
protocol. A Land does not run it.

```bash
vc trailers update main..@- --dry-run      # print each description, a cycle's
vc trailers update main..@-                # rewrite them
vc trailers update ..@- --ignore-immutable     # a whole history, main@origin's included
```

Each `ochid:` becomes the 12-character change id, an older 8 or 32-character id or a SHA naming one
agent commit being expanded, with `orepo:` stamped above it and any `ocid:` and `pcid:` removed. No
trailer holds a SHA, so the range need not go oldest first and there is no cascade. A commit with no
`ochid:` has no partner to link: it is named in the summary, and loses any older `ocid:` or `pcid:`.
A trailer naming nothing that resolves, a `lost` or an old short id, is left as it is, with no
guessing. A trailer `vc` does not stamp is kept, below the ones it does. The range, RANGE, is
required and taken as written, since no base is assumed. A commit in jj's `immutable()`,
`main@origin` among them, is refused without `--ignore-immutable`, as jj refuses it, and a mutable
one, a cycle's bookmark pushed for a backup among them, is rewritten.

### version

Print every version that describes this run: vc-x1's and the commit it was built from, the
workspace's agent-files set, the linked jj-lib, and the installed `jj`. It answers when the two jj
versions differ, and says why the other commands refuse ([jj version gate](#jj-version-gate)).
`vc -V` prints one line, vc-x1's version and the set's.

```
vc version
```

### xtask

Put a project's `xtask/`, its `cargo xtask` tasks, into a Rust workspace, or bring it up to date.
The source is `--from DIR`, a directory holding `xtask/`, else `[xtask] dir`, and the target
`--to DIR`, else this workspace.

#### xtask diff

Name what a copy would change. It exits non-zero when that is anything.

```bash
vc xtask diff --from ../vc-x1              # what a copy would change here
```

#### xtask copy

Make the copy, as `agent-files copy` does the set.

```bash
vc xtask copy --from ../vc-x1 --dry-run # the plan, nothing written
vc xtask copy --from ../vc-x1              # copy, wire, and leave it in @
```

- The workspace's own files are edited in place, each keeping its comments and layout: `xtask`
  added to the root `Cargo.toml`'s `[workspace] members`, a single package becoming a workspace
  of it and xtask, and the `cargo xtask` alias added to `.cargo/config.toml`. A directory with no
  `Cargo.toml`, a repo fresh from `vc init`, gets a workspace of xtask alone with a version for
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

#### Your own validation lists

`cargo xtask validate <level>` runs a level's list of commands, in `dev` unless `--release` or
`--profile NAME`, and `cargo xtask validate list` prints every command each level runs:

| Level | When | Its default list, from [xtask/defaults.toml](xtask/defaults.toml) |
|---|---|---|
| `smoke` | at the end of a run of edits | `cargo test --test smoke`, when there is a `tests/smoke.rs` |
| `fast` | before a diff is read | the smoke's list, then `cargo test --lib --bins`, without `--lib` when there is no library |
| `full` | after a commit, and with `--release` before a release | `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test -- --include-ignored` |

A project changes a level by giving its list in the root `Cargo.toml`, `validate-smoke`,
`validate-fast`, or `validate-full`, under `[workspace.metadata.xtask]`, the table
`xtask/defaults.toml` holds the defaults in, so a change starts by copying a level from it:

```toml
[workspace.metadata.xtask]
validate-full = [
  ["cargo", "fmt", "--check"],
  ["cargo", "clippy", "--all-targets", "--", "-D", "warnings"],
  ["cargo", "test"],
  ["cargo", "doc", "--no-deps"],
]
```

- A list given replaces the level's default whole, and the levels not given keep theirs.
- A command is an array of words, `"cargo"` the cargo running the task, run from the workspace
  root with no shell, in order, stopping at the first failure.
- A cargo command that builds is given the profile, so a list names none.
- `cargo xtask validate list` shows the lists as they will run, and its first line names those the
  manifest gives, so a list is checked before it is run.

How a level runs, what it keeps for `install`, and the rest are in
[xtask/README.md](xtask/README.md#validation), and the code in
[xtask/src/tasks/validate.rs](xtask/src/tasks/validate.rs) and
[xtask/src/workspace.rs](xtask/src/workspace.rs).

### Retired: the task commands

`validate`, `build`, `run`, and `install` ran the work's tasks from `.vc-config.md`'s `[validate]`,
`[build]`, `[install]`, and `[profile.*]` tables. The tasks are the project's own since 0.85.25,
`cargo xtask <task>` in a Rust workspace with xtask, else what its
[CONTRIBUTING.md](CONTRIBUTING.md#tasks) names. Deprecated then, the commands are retired at
0.85.48: each, its `-dev` form, and any flags after it, is refused, hidden from `vc -h`:

```text
error: Retired `vc build`: use `cargo xtask build` or `cx build` instead
```

`vc config check` reports the keys of the four tables unknown, the history says what replaced
them ([Bringing a config up to date](#bringing-a-config-up-to-date)), and every other command reads
such a config as before ([Workspace config tables](#workspace-config-tables)).

## Common to all commands

### Flags mean the same everywhere

A word on the command line says what it is: a flag where its place could read two ways, a commit
beside a bookmark's name, as `push -r @-` beside `push feature`, and a positional where a command
acts on operands that read one way, `push <BOOKMARK>...`, `cycle land <TARGET>`, and
`cycle close [TARGET]`. The command line is also what is reviewed before a write runs. The same
names mean the same thing everywhere, but for `init --repo`, which says where a repo's remote is
made, and `lookup -s`, which takes `work` or `agent` spelled out:

| Flag | Means |
|------|-------|
| `-s, --scope` | Which repos: `w\|work`, `a\|agent`, `b\|both`, or `p\|por` |
| `-R, --repo` | Where: a path in the workspace, or a plain repo |
| `-r, --revision` | A revision, as jj resolves it, and on the read commands a jj revset |
| `-n, --commits` | The most commits a read command shows, the revset's first |
| `--bookmark` | A bookmark's name, the one to send, sync, or move, or a new one to create |
| `--file`, `--dir` | A file or a directory a command reads |

### Revision and count

On `list`, `show`, `desc show`, `chid`, `desc check`, and `desc fix`, `-r`/`--revision` is a jj revset,
handed to jj as written, and `-n`/`--commits` is the most commits taken. What is printed, or
scanned, is the revset's commits in jj's order, the newest first, as `jj log --no-graph -r` prints
them. `list`, `show`, and `desc show` mark the commit of `@` with an `@`.

`list` begins each line with jj's own symbol, `@` for the work `@`, `◆` for a commit jj holds
immutable, and `○` for any other. `(empty)` before the title says that the commit changes no file,
so an edit makes it go from the line of `@`. A commit with several partners, as
`cycle close --squash` leaves one, shows the last and how many more, `zsxpysxomoon +2`. A `*` after
the symbol, `○*`, marks a commit that no remote bookmark reaches, as last fetched, and the first
line then says so. The work `@` has one when it has a change or a description. jj's own symbol does
not say it, since a draft-pushed commit is still `○`. The first line names the columns, and `-L`
drops that line, and the `*` marks, for a script.

`list`, `show`, `desc show`, and `chid` take jj's snapshot of the working copy first, as `jj log` does, so
they see a file edited a moment ago. When jj refuses the snapshot, over a new file's size for one,
they warn and print what jj last saw.

```
vc list                        # @ and all its ancestors, the default `::@`
vc list -n 5                   # @ and 4 ancestors, the first 5 of `::@`
vc list -r x                   # just x, whatever -n is
vc list -r '::x' -n 5          # x and 4 ancestors
vc list -r 'x::'               # x and its descendants
vc list -r 'descendants(x, 3)'     # x and the 2 generations above it
vc list -r 'main..@'           # the commits of @'s line that main lacks
vc list -r 'bookmarks()'       # each commit a local bookmark is on
vc list -r 'mine() & ::@' -n 5
```

- The revset is resolved as `jj` resolves it: jj's own aliases, `trunk()`, `immutable()`, and
  `mutable()`, the user's `[revset-aliases]`, and jj's `user.email` for `mine()`.
- With `-s b` the revset is resolved in each repo, so a bookmark or change id of one repo is an
  error in the other.
- `-n` keeps the first of the set, the newest, so it shortens a list from the top and never
  selects around a commit: `-r 'x::' -n 3` is the three newest descendants of x, not the three
  nearest it. A count from a commit is written in the revset, `ancestors(x, n)` and
  `descendants(x, n)`.
- The number in `ancestors(x, n)` and `descendants(x, n)` counts generations, x the first, and
  follows every branch and every parent of a merge, so more than n commits can print. `& ::@`
  keeps it to `@`'s line.

The language, each operator with an example run in this repo, and how-tos, the commits around a
commit and an `around(x, n)` alias among them, are in [notes/revsets.md](notes/revsets.md).

The notation vc-x1 had through 0.87.7 is gone. `..x..` is jj's syntax error, and `x..` and `..x`
mean what jj means by them, which is not what they meant here. What replaces each form is in
[The notation through 0.87.7](notes/revsets.md#the-notation-through-0877).

**Defaults:** with no `-r`, `list` prints `::@`, and `show`, `desc show`, and `chid` print `@`, one
commit.

### Multi-repo queries

`-s`/`--scope` selects workspace sides by role keyword. `work` is the work repo, `agent` is the
agent repo, `both` (or the spelled-out `work,agent`) is both. The workspace root is found by
walking up from cwd (the existing `find_workspace_root` rule).

```
vc chid -s work,agent           # both sides of the workspace
vc chid -s work                 # just the work repo
vc chid -s agent                # just the agent repo
vc list -n 3 -s work,agent      # works with chid / desc / list / show
```

`-R`/`--repo` takes a single path. Used alone it points at one jj repo (workspace lookup is
skipped), and combined with `-s` it overrides the workspace root for the role lookup:

```
vc chid -R .                     # single repo at .
vc chid -R .agent-session        # single repo at .agent-session
vc chid -R ../other -s work,agent      # both sides of ../other workspace
```

Defaults preserve prior behavior: no flag -> `[.]`, `-R foo` alone -> `[foo]`. When multiple repos
are resolved (any `-s` that names more than one role), output is labeled with `=== path ===`
headers by default. Control the label with `-l`/`--label` and `-L`/`--no-label`:

```
vc chid -s work,agent             # default label: === path ===
vc chid -s work,agent -l "---"      # custom label:  --- path ---
vc chid -s work,agent -L            # no label (raw output)
```

Examples:

```
$ vc chid -s work,agent
=== /home/me/proj ===
kwoyvposvsmv

=== /home/me/proj/.agent-session ===
zzpksklxyrnw

$ vc chid -s work,agent -L
kwoyvposvsmv
zzpksklxyrnw

$ vc list -n 3 -s work,agent
=== /home/me/proj ===
  CHID          OCHID                  TITLE
@ kwoyvposvsmv                         (empty) (no description set)
○ pqxtxxpnsmot  tzupykyyvnrp           Reorganize notes (0.19.1)
◆ ssokyszzwsxw  slmkmroqtqtp           Unify .. notation and CLI (0.19.0)

=== /home/me/proj/.agent-session ===
  CHID          OCHID                  TITLE
@ zzpksklxyrnw                         (no description set)
○ tzupykyyvnrp  pqxtxxpnsmot           Reorganize notes (0.19.1)
◆ slmkmroqtqtp  ssokyszzwsxw           Unify .. notation and CLI (0.19.0)

$ vc desc show -r @- -s work,agent
=== /home/me/proj ===
pqxtxxpnsmot b0c46930a640 Reorganize notes: move older done items to done.md, update todos (0.19.1)

    Move completed items [1]-[13] and their references from todo.md to done.md.
    Replace completed jj-organization todo with new items.

    ochid: tzupykyyvnrp

=== /home/me/proj/.agent-session ===
tzupykyyvnrp 81ce22e34d41 Reorganize notes: move older done items to done.md, update todos (0.19.1)

    Session: reviewed and committed notes reorganization for 0.19.1.

    ochid: pqxtxxpnsmot

$ vc chid -s work,agent -l "---"
--- /home/me/proj ---
kwoyvposvsmv

--- /home/me/proj/.agent-session ---
zzpksklxyrnw
```

Most decoration strings work unquoted (`---`, `===`, `>>>`, `:::`, `+++`). Use single quotes for
strings containing shell metacharacters like `*`, `!`, `#`, `$`, or `~` (e.g. `-l '***'`). Double
quotes won't protect against `!` (bash history expansion).

With a single repo resolved, no label is printed, backward compatible with the no-flag default.
Multi-repo (`-s work,agent`) is supported for `chid`, `desc show`, `list`, and `show`.

`-s` is keyword-only: `work`, `agent`, `both`, their letters `w`, `a`, and `b`, or a list,
`work,agent`. Path-based single-repo operation uses `-R` (above).

### Write scopes

The write commands, and `status`, take `-s` as one of four scopes: `w|work` the work repo, `a|agent`
the agent repo, `b|both` the pair, and `p|por` a Plain Old Repo, one repo with no pair, the one `-R`
names. `-s` is optional, its default `b` when the command runs in either side of a dual workspace
and `p` anywhere else, a plain repo nested in a workspace's tree among them, so a default never
reaches past the repo it runs in, and the command says the scope it defaulted to. `status` defaults
to `w`, as do `merge`, `desc check`, `desc fix`, and `bookmark`'s verbs in a dual workspace, all but `bookmark list`, and
`repo`'s commands take `b` alone. Each takes the scopes that make sense for it, refusing the others
with the reason.

Scopes: `w`=work, `a`=agent, `b`=both, `p`=por.

| Command | Scopes | Why the subset |
|---|---|---|
| `sync`, `squash`, `push`, `status`, `bookmark` | `w a b p` | |
| `desc check`, `desc fix` | `w a b` | a plain repo has no other repo to check its descriptions against |
| `rung commit` | `w a b p` | `a` is no rung |
| `cycle` | `w b p` | not taken by `ladder` and `status`, `w` refused with `squash`, `land`, `ff`, and `push`, which could publish trailers naming agent commits left unpublished |
| `merge` | `w p` | the agent repo never holds a merge |
| `init`, `clone` | `b p` | each makes a workspace whole, or a plain repo |
| `repo delete`, `rename`, `move` | `b` | each writes a dual workspace whole, `rename`'s side said by CURRENT, and a plain repo is read by vc-x1, not written. `-s` is hidden, one value telling the reader nothing |

The rule: a scope is valid when what it publishes names nothing it leaves unpublished. A commit made
by `rung commit -s b` carries an `ochid:` trailer naming its partner in the other repo, so
publishing one side of a pair alone can leave a trailer naming a commit origin does not have. The
cycle commands, which make or publish a cycle's commits, refuse it or hem it in, since a cycle runs
on the work repo's bookmark and the agent repo has none.

### jj version gate

vc-x1 embeds jj-lib and writes the same repo data the installed `jj` reads, so every subcommand
refuses to run when the installed `jj`'s version differs from the embedded jj-lib's. The `version`
subcommand is the one exception: it reports the verdict instead of acting on it, a mismatch printing
why the gate refuses. `--allow-jj-mismatch` runs one command all the same. The rule and its
rationale live in [notes/jj-version-policy.md](notes/jj-version-policy.md).

### jj config and the new-file size limit

vc-x1 reads jj's config as `jj` does: the defaults, the user's (`~/.config/jj/config.toml`, or
`$JJ_CONFIG`), and the repo's own, which jj keeps under the user's config dir and `jj config set
--repo` writes.

A snapshot takes no new file over `snapshot.max-new-file-size`, 1 MiB by default. `jj` warns and
goes on without it, but in vc-x1 that is an error, at every subcommand that snapshots, push
included, before either repo commits, so nothing is committed without a word. `list`, `show`,
`desc show`, and `chid` warn and go on. The error names each refused file and its size, and the fixes:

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
│  args: vc-dev 0.85.16-2+c594f1c06ba1.dirty rung commit -s b --title 'feat: ...'
○  862268e5f481 wink@3900x default@ 48 minutes ago, lasted 25 milliseconds
│  snapshot working copy
│  args: jj diff --stat --no-pager
```

- The value is the banner's program and build, the change or commit it was built from, then the
  arguments.
- A commit's `--body` is left out, since the commit carries it, and its `--title` is kept. Any
  value with a newline or over 100 characters, a title's too, is shown as its length, `<N chars>`.
- vc-x1 adds no view of its own: `jj op log` reads it, and `jj op restore` is the recovery by hand.

## Configuration

### Workspace config tables

A work-side `.vc-config.md` holds these tables among others, each optional but `[repos]`.
[vc-config.md](vc-config.md) has every key:

- `[repos]`: the two repos' local paths, written by `init`.
- `[config]`: `min-vc-version`, the lowest `vc` that reads the file, written by `init`
  ([A config that needs a later vc](#a-config-that-needs-a-later-vc)), and the `config` commands'
  own defaults.
- `[remote]` (0.84.12): remote names rather than paths. Its key `agent-repo` is the agent-repo's
  name on its remote, which `clone` reads before there is an agent-repo to ask. `work-former` and
  `agent-former` are the URLs that a rename left.
  - Only the last URL segment is recorded. The owner and the host come from the work repo's own
    remote, so the two repos are siblings in one namespace.
  - An absent key means a name derived from `repos.agent-dir`'s last component: a dot-led one is
    appended to the work repo's name (`.claude` gives `<name>.claude`), any other is used whole.
- `[validate]` (0.80.0), `[build]` and `[install]` (0.85.7), and `[profile.<name>]` (0.85.15): the
  work's validation, build, and install, which vc-x1's `validate`, `build`, `run`, and `install`
  ran. Deprecated at 0.85.25, the tasks being the project's own `cargo xtask`, and retired at
  0.85.48: `config check` reports their keys unknown
  ([Retired: the task commands](#retired-the-task-commands)).
- `[agent-files.diff]` and `[agent-files.copy]` (0.83.0): the defaults for the `agent-files`
  commands' directory and `--custom` choice. Removed at 0.87.7, the commands taking both directories
  every run, so `config check` reports their keys unknown.
- `[xtask]` (0.85.25): `dir`, the default `--from` for `xtask copy` and `diff` ([xtask](#xtask)).

Of these, all but `[repos]` and `config.min-vc-version` are work side only: `config check` reports
them unknown in the agent repo's config.

A key is set once. One set twice, in one fence or in two fences of its table, is refused by every
command that reads the config, where the last one won before 0.87.6:

```
error: ./.vc-config.md: agent-session.col-width is set twice, at lines 41 and 57: keep one
```

Each such key is named, a line each, and `config check` makes each a finding and goes on to its
other checks and the other repo's config. One in the user config stops `config check` too, since
every command loads that config first.

````markdown
```toml
[repos]
work-dir = "."
agent-dir = ".agent-session"      # the agent repo's directory, relative to this file
```

```toml
[remote]
agent-repo = "vc-x1.agent-session"  # the agent repo's name on its remote
```

```toml
[xtask]
dir = "../vc-x1"                  # default --from for xtask copy and diff
```
````

`dir` is relative to the config file's directory. `--from` replaces it for one run, and with neither
the command asks for `--from`.

`config check` checks the tables' keys and shapes, and `config default -s work` prints a work config
with every key at its default:

```
vc config check                                 # the work side, unless config.check.scope says
vc config check -s b                            # both sides
vc config check -s agent                        # the agent side only
vc config check .agent-session/.vc-config.md # a specific file, checked against every home
vc config default -s work                       # a work repo's config at its defaults
vc config default -s agent                      # an agent repo's
vc config merge -s work                         # the work config over the defaults
```

### vc-config.md (the schema prototype)

[vc-config.md](vc-config.md) at the repo root (no leading dot) is the single source of truth for
the settable-key schema, and at the same time its long-form documentation. It is not a
config file: one `##` section per settable key holds that key's prose and, in a `toml` fence,
that key's metadata, and build.rs parses the file and generates the schema table plus the
built-in default constants the binary compiles against. One file drives every surface:

- [`config default`](#config-default)'s and [`config merge`](#config-merge)'s files
- the entries `init` writes into a new workspace's instance config
  ([The config init writes](#the-config-init-writes))
- the built-in defaults themselves (e.g. `agent-session --col-width`'s 68), consumed from the
  generated constants, so behavior cannot disagree with documentation
- each key's `reference:` url, so a reader of any generated config can click through to that
  key's own section
- [vc-config-model.md](vc-config-model.md), a model config file carrying every table a workspace
  may hold, in the entries `init` writes, each key's default or an example shown. Generated rather
  than maintained, so "carries every key" holds by construction, and a test fails when the committed
  copy falls behind the schema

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
homes = ["user", "workspace-code"]
kind = "usize"
doc = "Default --col-width: first-column width in the --fields / --unknown / --per-line views"
used-by = "agent-session --col-width"
default = 68
```
````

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

No trailer holds a SHA, so a rebase, a squash, or a squash --push leaves every link valid, and there is
no placeholder and nothing for a push or a Land to set.

The URL comes from the repo's `origin`, normalized to https with any user, password, port, and `.git`
dropped, so ssh and https clones stamp the same value. A local `origin` links by `file:///<path>`, so
that path is in the commit message, and it stays there if the repo is later pushed elsewhere. With no
`origin` there is no `orepo:`. `--no-url-trailer` leaves out `orepo`. Other trailers are kept when a
commit is rewritten, below these, so `custom.md` may add its own.

Older history keeps its `ocid:` and `pcid:` lines, which named SHAs. Any restamp, by `vc trailers
update`, or by `cycle close` squashing into an opening, removes them and writes `orepo:`
instead.

Earlier forms stay valid: `ochid: /.claude/<id>` and `ochid: /<id>`, where `/` is the workspace root and
`/.claude` always means the agent repo, and `ochid: <repo-url>#<id>`. `desc check` reports a URL form
naming another repo, and `desc fix` reports it without rewriting it, since a renamed repo would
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
- [Read a change in gitk at full context](agent-data/jj.md#read-a-change-in-gitk-at-full-context):
  why `gitk --all` shows more commits than `jj log`, what gitk's New version, Old version and Diff
  views each show once the context is raised past the longest file, and how to read a whole range
  that way.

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

## Contributing

This file is for someone who uses vc-x1. How to change, build, and test it is in
[CONTRIBUTING.md](CONTRIBUTING.md): the tasks, the tests and their fixtures, the manual test
procedures, and what an agent working here reads. The code's structure is in
[ARCHITECTURE.md](ARCHITECTURE.md), the rules a cycle follows in [AGENTS.md](AGENTS.md), and the
work to do in [TODO.md](TODO.md).

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or
  http://apache.org/licenses/LICENSE-2.0)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the
work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any
additional terms or conditions.
