# vc-config: settable configuration keys

This file is two things at once, and that is the point: the **schema prototype** vc-x1 is built
from, and the **long-form documentation** every generated `reference:` url lands on. One `##`
section per settable key holds that key's prose and, in a `toml` fence, that key's metadata, so
the documentation and the schema cannot describe different keys.

It is not a config file. Your workspace's config is `.vc-config.md` (note the leading dot).
Editing this file changes what the binary knows, takes effect on the next build, and is reviewed
like any source change.

## How this file is read

The format is the config markdown carrier's own: the `toml` fences, concatenated in document
order, form the TOML that gets parsed. build.rs shares the filter (`src/md_fence.rs`) with the
instance-config loader, so the prototype and a `.vc-config.md` are read by one rule, and prose
outside the fences never reaches a parser.

The tag must be exactly `toml`. A fence tagged anything else, or tagged not at all, is prose like
the text around it and never reaches the parser, which is what lets one of these files show a
specimen config in a `text` fence without the specimen becoming configuration.

The last section, [History](#history), is the one that is not a key's. build.rs compiles its text
into the binary, and vc-x1 prints it at the end of every config it writes, so a reader with only
the binary, or with no network, still has it. A cycle that adds, renames, or removes a key adds a
line there, and a rename adds one to `RENAMED` in `src/config_renames.rs` too, which keeps the old
name working. The section is prose alone, with no fence and no relative link, since it is read in
other files.

Shape: one TOML table per settable key, named by the key's path, dynamic segments quoted
(`[repo.category."<cat>"]`). Key order here is rendering order everywhere downstream. The
entries a key's table may carry:

- `homes`: which config file(s) may contain the key. vc-x1 writes it only into those files, and
  `vc config check` reports it as unknown anywhere else. The values:
  - `"user"`: the user-wide config, `~/.config/vc/config.toml` (or
    `$XDG_CONFIG_HOME/vc-x1/config.toml`). One per user, still TOML rather than markdown
  - `"workspace-code"`, `"workspace-agent"`: the work side's and the agent side's instance config
- `kind`: value shape, one of `"str"`, `"usize"`, `"bool"`, `"item-list"` (a comma-separated
  list in one string), `"str-list"` (a TOML array of strings, one element per item)
- `doc`: one-line description (rendered into generated configs, so keep it tight)
- `used-by`: what reads the value once it is set, which is a different question from `homes`:
  the command or flag it feeds, or the structural role it plays
- `default`: the built-in value, omitted when there is none
- `example`: representative value for keys with no default
- `required`: active (not commented) in generated configs. The value is role-specific, filled by
  `init`
- `reference`: optional override url for the key's docs. When absent (the norm) build.rs derives
  `<reference-base>/blob/HEAD/vc-config.md#<anchor of the path>`, which is the key's own section
  below

## The prototype's own metadata

`[vc-config]` is this file's metadata rather than a settable key. `reference-base` is the bare
repo url every derived reference is built from: build.rs joins it with `/blob/HEAD/vc-config.md#`
and the key's heading anchor, so a reference follows the repo's default branch and no branch name
is baked in. A fork points it at its own repo and edits its own copy of this file.

```toml
[vc-config]
reference-base = "https://github.com/winksaville/vc-x1"
```

## How the keys resolve

The `agent-session.*` and `config.*` keys resolve git-style, most specific wins: CLI flag, then the workspace
instance config, then the user config (`~/.config/vc/config.toml`), then the built-in default.
The other keys live in a single home each: `default.*`, `repo.*`, and `account.*` in the user
config, `repos.*` in the workspace configs, and `version.*` in the work side's config alone.
`config.min-vc-version` does not resolve, since each file's own is about that file.

## default.account

The account profile `init` and other account-aware commands use when `--account` is not given on
the command line: the name of an `[account.<name>]` section in the user config.

```toml
[default.account]
homes = ["user"]
kind = "str"
doc = "Account profile (an [account.<name>] section) to use when --account is absent"
used-by = "--account (init and account-aware commands)"
example = "work"
```

## default.debug

Reserved: the value `--debug` would assume when used without an argument. No command consumes it
yet, so setting it is harmless and does nothing.

```toml
[default.debug]
homes = ["user"]
kind = "str"
doc = "Default --debug value when used without an argument (reserved, not yet consumed)"
used-by = "--debug (reserved, not yet consumed)"
example = "true"
```

## default.local-remotes

The directory `init --local-remotes` puts its bare remotes in when the flag names none, and where
`repo delete` looks for a workspace's local remotes. With neither the flag's directory nor this key,
`init --local-remotes` stops and says to give one.

```toml
[default.local-remotes]
homes = ["user"]
kind = "str"
doc = "Directory init --local-remotes puts bare remotes in when the flag names none, and repo delete reads"
used-by = "init --local-remotes, repo delete"
example = "~/local-remotes"
```

## repo.default

The repo category `--repo` assumes when given bare (no `<cat>` argument): the name of a
[repo.category.\<cat\>](#repocategorycat) entry, one of the built-ins (`remote`, `local`) or
your own.

```toml
[repo.default]
homes = ["user"]
kind = "str"
doc = "Default repo category when --repo is bare: a [repo.category.<cat>] name: a built-in (remote, local) or your own"
used-by = "--repo (default category when --repo is bare)"
example = "acmehousing"
```

## repo.category.\<cat\>

The literal value behind a repo category name: a remote url prefix (`init` appends
`/<NAME>.git`) or a local parent directory. `init` resolves `--repo <cat>` through this table
when its target is a path or a bare name.

```toml
[repo.category."<cat>"]
homes = ["user"]
kind = "str"
doc = "Literal value for repo category <cat>: a remote URL prefix (init appends /<NAME>.git) or a local parent dir"
used-by = "--repo <cat> (init remote/local resolution)"
example = "git@github.com:acmehousing"
```

## account.\<name\>.repo.default

Per-account variant of [repo.default](#repodefault): the default category used while the
`<name>` account profile is active.

```toml
[account."<name>".repo.default]
homes = ["user"]
kind = "str"
doc = "Per-account default repo category: a [repo.category.<cat>] name: a built-in (remote, local) or your own"
used-by = "--account <name> with --repo"
example = "acmehousing"
```

## account.\<name\>.repo.category.\<cat\>

Per-account variant of [repo.category.\<cat\>](#repocategorycat): a category defined inside an
account profile, used while that account is active, in place of the top-level `[repo]` table, which a
config with account repo keys may not also have.

```toml
[account."<name>".repo.category."<cat>"]
homes = ["user"]
kind = "str"
doc = "Per-account literal value for repo category <cat> (remote URL prefix or local parent dir)"
used-by = "--account <name> with --repo <cat>"
example = "git@github.com:acmehousing"
```

## agent-session.items

The default item set the `agent-session` conversation view renders, a comma-separated list (e.g.
`headers,user,assistant,tool,summary`). The per-item `--<item>` / `--no-<item>` flags override
individual items, and `--all` / `--none` replace the base set entirely.

```toml
[agent-session.items]
homes = ["user", "workspace-code"]
kind = "item-list"
doc = "Default agent-session item set (comma-separated)"
used-by = "agent-session --<item> / --no-<item> / --all / --none"
default = "headers,user,assistant,tool,summary"
```

## agent-session.result-lines

Maximum lines shown per tool result in the conversation view when results are rendered, and `0`
means unlimited. The `--result-lines` flag overrides it.

```toml
[agent-session.result-lines]
homes = ["user", "workspace-code"]
kind = "usize"
doc = "Default --result-lines: max lines shown per tool result (0 = unlimited)"
used-by = "agent-session --result-lines"
default = 10
```

## agent-session.col-width

First-column width in `agent-session`'s field-inventory views: `--fields`, `--unknown`, and
`--per-line`. The conversation view never consults it. The built-in default aligns the type
column for ~99% of observed key paths: every structural key except a long tail of
`snapshot.trackedFileBackups.<absolute path>.*` keys, whose embedded absolute paths can be
arbitrarily long and so are left to overflow. The `--col-width` flag overrides it.

```toml
[agent-session.col-width]
homes = ["user", "workspace-code"]
kind = "usize"
doc = "Default --col-width: first-column width in the --fields / --unknown / --per-line views"
used-by = "agent-session --col-width"
default = 68
```

## repos.work-dir

The work repo's path, relative to the config file's directory: `"."` in the work repo, `".."`
in the agent repo. Structural: written by `init`, read by workspace-root discovery, and the entry
that resolves to the config's own directory names that file's side. Every instance config must
carry it.

```toml
[repos.work-dir]
homes = ["workspace-code", "workspace-agent"]
kind = "str"
doc = "The work repo's path, relative to this config file's directory (\".\" in the work repo, \"..\" in the agent repo). The entry resolving to the config's own directory names the side"
used-by = "find_workspace_root, side detection (structural, written by init)"
required = true
example = "."
```

## repos.agent-dir

The agent repo's path, relative to the config file's directory (e.g. `".agent-session"` in the work
repo, `"."` in the agent repo). Its presence is what signals dual-repo mode, and a single-repo
workspace simply omits it.

```toml
[repos.agent-dir]
homes = ["workspace-code", "workspace-agent"]
kind = "str"
doc = "The agent repo's path, relative to this config file's directory (e.g. \".agent-session\" in the work repo, \".\" in the agent repo). Presence signals dual-repo mode"
used-by = "default_scope, scope resolution, ochid prefixes (structural)"
example = ".agent-session"
```

## remote.agent-repo

The agent-repo's name on its remote, which need not be its local directory's name,
`repos.agent-dir`, just as the work-repo's directory need not have its remote's name. `clone` reads
it, since the agent-repo is not yet on the machine to be asked. Once cloned, the agent-repo's own
`origin` is what is used. Its own table rather than a `[repos]` entry: `[repos]` registers local
paths and this is a remote name, and two keys a letter apart, one a path and one a name, were
misread the day the key was drafted.

Only the last URL segment is recorded. The owner and the host come from the work-repo's own remote,
so the two repos are siblings in one namespace and a fork under a different owner resolves to that
owner's agent-repo. An agent-repo outside the work-repo's namespace cannot be reached by derivation
and is named by a flag instead, which is the [clone
takes --agent](TODO.md#clone-takes---agent-for-the-agent-repos-source) entry's subject.

An absent key means a name derived from `repos.agent-dir`, the last component of the agent dir: a
dot-led one is appended to the work repo's name (`.claude` gives `myproject.claude`), and any other
is the whole name (`../myproject-agent` gives `myproject-agent`). init records the key, so the
derivation serves a workspace created before it, whose agent dir and agent-repo name were made
together.

The work-repo's config has no `remote.work-repo`: `clone` is handed the work-repo's URL as its
argument and git holds it after that. The agent-repo's config may come to have one, the subject of
the [a workspace is restored from its
agent-repo](TODO.md#feat-a-workspace-is-restored-from-its-agent-repo) entry.

```toml
[remote.agent-repo]
homes = ["workspace-code"]
kind = "str"
doc = "The agent-repo's name on its remote, which may differ from its local directory's, the last URL segment only, since the owner and host come from the work-repo's remote. Absent means a name derived from repos.agent-dir: a dot-led last component appended to the work repo's name, any other used whole"
used-by = "clone, deriving the agent-repo's URL, and repo rename, which keeps it current"
example = "myproject.agent-session"
```

## remote.work-former

The work-repo's former remote URLs, oldest first, each in the form an agent commit's `orepo:` names
the work-repo by. `repo rename` appends the URL it leaves when it renames the work remote, and
`desc check` reads an older agent commit's `orepo:` naming one as a former name, a note, rather
than a wrong link, so a rename needs no rewrite of published history. A rename made before the key
existed, or outside vc-x1, is added by hand. `lookup` needs none of it, resolving a link by its
change id alone.

```toml
[remote.work-former]
homes = ["workspace-code"]
kind = "str-list"
doc = "The work-repo's former remote URLs in the orepo: form, oldest first: an agent commit's orepo: naming one is a former name, not a wrong link"
used-by = "repo rename, which appends the URL it leaves, and desc check, reading an older orepo:"
example = ["https://github.com/owner/myproject-old"]
```

## remote.agent-former

The agent-repo's former remote URLs, as [remote.work-former](#remotework-former) is the work-repo's:
a work commit's `orepo:` naming one is a former name of the agent-repo, a note in `desc check`.

```toml
[remote.agent-former]
homes = ["workspace-code"]
kind = "str-list"
doc = "The agent-repo's former remote URLs in the orepo: form, oldest first: a work commit's orepo: naming one is a former name, not a wrong link"
used-by = "repo rename, which appends the URL it leaves, and desc check, reading an older orepo:"
example = ["https://github.com/owner/myproject.claude"]
```

## xtask.dir

The directory `vc xtask copy` and `xtask diff` take `xtask/` from when no `--from` is given: a
directory holding `xtask/`, an adopter's work repo, relative to the config file's directory. Absent,
the commands need `--from`.

```toml
[xtask.dir]
homes = ["workspace-code"]
kind = "str"
doc = "Default --from for xtask copy and diff: a directory holding xtask/"
used-by = "xtask copy, xtask diff"
example = "../vc-x1"
```

## markdown.check.skip

The paths `vc markdown check` leaves out of its default set, the work-repo's tracked `.md`
files, each relative to the workspace root, a trailing `/` naming a directory and everything under
it: a record nothing may edit, frozen history, whose finding no commit could fix. A path named on
the command line is checked whatever this says. Absent, nothing is skipped.

```toml
[markdown.check.skip]
homes = ["workspace-code"]
kind = "str-list"
doc = "Paths markdown check leaves out of its default set, a trailing / a directory"
used-by = "markdown check"
example = ["notes/chores/", "notes/done.md"]
```

## config.current.scope

The scope `vc config current` takes when it names neither `-s` nor a path, the configs whose text
it prints, a config scope: `work`, `agent`, `both`, `user`, or `all`, or `w`, `a`, `b`, or `u`,
`all` being both repos' configs and the user config. It resolves as the `agent-session.*` keys do,
the work config's value, then the user config's, then the built-in `work`. Each `config` verb has
its own key, [config.default.scope](#configdefaultscope), [config.merge.scope](#configmergescope),
[config.show.scope](#configshowscope), and [config.check.scope](#configcheckscope) beside this one,
so the verbs may default differently.

```toml
[config.current.scope]
homes = ["user", "workspace-code"]
kind = "str"
doc = "Default -s for config current, the configs it prints: work, agent, both, user, or all"
used-by = "config current -s"
default = "work"
```

## config.default.scope

The scope `vc config default` takes when it names no `-s`, the config it prints at its defaults,
resolved as [config.current.scope](#configcurrentscope) is. It names one config, `work`, `agent`, or
`user`, or `w`, `a`, or `u`, since `default` prints one file. `both` and `all` need `-o`.

```toml
[config.default.scope]
homes = ["user", "workspace-code"]
kind = "str"
doc = "Default -s for config default, the one config it prints: work, agent, or user"
used-by = "config default -s"
default = "work"
```

## config.merge.scope

The scope `vc config merge` takes when it names no `-s`, the config it merges over the defaults,
resolved as [config.current.scope](#configcurrentscope) is. It names one config, `work`, `agent`,
or `user`, or `w`, `a`, or `u`, since `merge` prints one file. `both` and `all` need `-o`.

```toml
[config.merge.scope]
homes = ["user", "workspace-code"]
kind = "str"
doc = "Default -s for config merge, the one config it merges: work, agent, or user"
used-by = "config merge -s"
default = "work"
```

## config.show.scope

The scope `vc config show` takes when it names no `-s`, the configs it shows as they are, merged,
and at their defaults, any config scope, resolved as [config.current.scope](#configcurrentscope) is.

```toml
[config.show.scope]
homes = ["user", "workspace-code"]
kind = "str"
doc = "Default -s for config show, the configs it shows three ways: work, agent, both, user, or all"
used-by = "config show -s"
default = "work"
```

## config.check.scope

The scope `vc config check` takes when it names neither `-s` nor a path, a config scope as
[config.current.scope](#configcurrentscope) takes, and resolved as it is: `all` in a config makes a
bare `config check` read every config.

```toml
[config.check.scope]
homes = ["user", "workspace-code"]
kind = "str"
doc = "Default -s for config check: work, agent, both, user, or all"
used-by = "config check -s"
default = "work"
```

## config.min-vc-version

The lowest `vc` that reads this file. An older one refuses it, with an error that has both versions,
where it could otherwise misread it.

It is the version whose config format the file has, and not the version that wrote the file, so it
does not change with each release. It goes up only when an older `vc` would misread the file: a key
that got another meaning does that, and a new key does not. `vc init` and `vc config merge` write
it, and no other command changes it. Do not raise it by hand to ask for a newer `vc`. Change it when
you bring the file to a later format, the one that `config merge` prints.

- The value is three numbers, `X.Y.Z`. Anything else is an error. A dev build of a version,
  `0.91.0-3`, reads what that version reads.
- A file without the key is from before it, and is read as an older config. `vc config check` says
  so, and does not count it as a problem.
- Each file has its own: the work-repo's, the agent-repo's, and the user's.
- `vc version`, `--help`, and `vc config check` run whatever it says.
- A vc-x1 before 0.87.22 does not know the key and ignores it.

```toml
[config.min-vc-version]
homes = ["user", "workspace-code", "workspace-agent"]
kind = "str"
doc = "The lowest vc that reads this file, an older one refusing it: written by init and config merge, not raised by hand"
used-by = "every command that reads the config"
example = "0.87.25"
```

## config.defaults

How a config `vc` writes shows a key it does not set, `active` or `passive`. `active` sets each
such key to its default, so the file holds every value and a later vc-x1's changed default reaches
it only when taken, by `vc config show`'s three-way diff. `passive` leaves each commented at its
default, so the file follows vc-x1's. A key the config sets is set in either. Read by `vc init`
and by `config default`, `merge`, and `show`, whose `--defaults` overrides it for one run, and
resolved as [config.current.scope](#configcurrentscope) is.

```toml
[config.defaults]
homes = ["user", "workspace-code"]
kind = "str"
doc = "How a written config shows a key it does not set: active, set to its default, or passive, commented"
used-by = "init, config default, merge, and show --defaults"
default = "active"
```

## squash.yes

Whether `vc squash --push` acts without asking once its precheck has found work. True is today's
behavior and the default, so the prompt is opt-in: `--ask` turns it on for one run and `--yes`
turns it off, since a boolean flag cannot turn a configured `true` back off. Owned by both sides,
read from the repo the command is pointed at, so each side may answer differently. With the prompt
on, a non-tty run is an error rather than a hang.

```toml
[squash.yes]
homes = ["workspace-code", "workspace-agent"]
kind = "bool"
doc = "Default for squash --push: act without asking once the precheck found work"
used-by = "squash --push --yes / --ask"
default = true
```

## version.file

The file that holds the project's version, relative to the config file's directory, for the check
`vc rung` and `vc cycle` make of a work commit: one that changes no line of this file
starting with `version.pattern` is refused, and `--same-version` commits it as it is. The tool
reads the line and never writes it, the version and its bump being the project's, which
`version.bump` names. Both keys or
neither: without them nothing is checked. Owned by the work side because the version is the
artifact's.

```toml
[version.file]
homes = ["workspace-code"]
kind = "str"
doc = "The file holding the version, whose change a work commit is checked for"
used-by = "vc rung commit, vc cycle close"
example = "Cargo.toml"
```

## version.pattern

What the version's line in `version.file` starts with, at its left margin, so a line that only
holds the text, a dependency's own `version = ` inside a table, is not taken for it.

```toml
[version.pattern]
homes = ["workspace-code"]
kind = "str"
doc = "What the version's line starts with, in `version.file`"
used-by = "vc rung commit, vc cycle close"
example = "version = "
```

## version.bump

The command `vc rung next --ver <VERSION>` runs to set the project's version, from the config
file's directory, its words split at whitespace, no shell between, and `{ver}` in them replaced by
the version given. The project's own tool still writes the version, `vc` invoking it, so the
rule that the version is the project's holds. Without it `--ver` is refused, and the version is
bumped by hand.

```toml
[version.bump]
homes = ["workspace-code"]
kind = "str"
doc = "The command that sets the version, `{ver}` the version given"
used-by = "vc rung next --ver"
example = "cargo xtask bump {ver}"
```

## opening.body

The body `vc cycle plan commit` writes on a cycle's opening commit, its first, when `--body` is
left out and the work `@` has none, `{title}` filled with the cycle title read from `TODO.md`. Absent, the body names the
cycle. Either way the pointer to its record follows, a paragraph of its own, `See details in
TODO.md:` and the cycle's heading. Owned by the work side because the cycle's commits are the work
repo's.

```toml
[opening.body]
homes = ["workspace-code"]
kind = "str"
doc = "The opening commit's default body, `{title}` the cycle title"
used-by = "vc rung commit"
example = "Opens the cycle {title}."
```

## closing.body

The body `vc cycle close` writes on a ladder's closing commit when `--body` is left out,
`{title}` filled with the cycle title read from `TODO.md`. Absent, the body names the cycle. Either
way the pointer to its record follows, a paragraph of its own, `See details in TODO.md:` and the
cycle's heading. A single-step cycle's one commit holds the work, so it gives `--body`, and
gets this one only by `--default-body`. Owned by the work side because the cycle's commits are the
work repo's.

```toml
[closing.body]
homes = ["workspace-code"]
kind = "str"
doc = "The closing commit's default body, `{title}` the cycle title"
used-by = "vc cycle close"
example = "Closes the cycle {title}."
```

## test.fixtures

The directory holding the acceptance-test fixtures, pre-created workspaces with documented
relationships, one dual workspace per name, relative to the config file's directory. A test picks a
fixture by name under it and panics when the path is absent, naming the directory and the command
that builds the fixture there, so a missing fixture fails rather than passes. The fixture tests are
`#[ignore]`, run by `cargo test -- --include-ignored`, so a bare clone's `cargo test` passes.
Owned by the work side because the tests are the artifact's.

```toml
[test.fixtures]
homes = ["workspace-code"]
kind = "str"
doc = "Directory of the acceptance-test fixtures, one dual workspace per name, read by `cargo test`"
used-by = "cargo test"
example = ".fixtures"
```

## History

What changed in the config's keys, newest first, by the vc-x1 version that changed it. A key or
table that `vc config check` reports as unknown may be listed here, with what to use instead.

- 0.87.25
  - Renamed `squash-push.yes` to `squash.yes`, in both repos' configs, and `check.markdown.skip` to
    `markdown.check.skip`, in the work-repo's. The values stay the same. The old names are still read,
    with a warning.
- 0.87.22
  - Moved the user config from `~/.config/vc-x1/config.toml` to `~/.config/vc/config.toml`. The old
    file is still read when it is the only one, with a warning that names the command that copies it.
  - Added `config.min-vc-version` to all three configs: the lowest `vc` that reads the file. It is
    an error when the `vc` that runs is older. A config without it is still read.
- 0.87.7
  - Renamed `repos.work` to `repos.work-dir`, and `repos.agent` to `repos.agent-dir`, in both repos'
    configs. The values stay the same. The old names are still read, with a warning.
  - Removed `[family]`, its `member` and `template`. Nothing replaces it.
  - Removed `[agent-files.diff]` and `[agent-files.copy]`. Give both directories on the command
    line: `vc agent-files diff A B` and `vc agent-files copy SRC DST`.
  - Added `config.defaults`, and `scope` in `[config.current]`, `[config.default]`,
    `[config.merge]`, `[config.show]`, and `[config.check]`.
  - Added `default.local-remotes` to the documented keys. vc-x1 read it before.
- 0.87.1
  - Removed `family.messages`. Nothing replaces it.
  - Added `check.markdown.skip`.
- 0.85.48
  - Removed `[validate]`, `[build]`, and `[install]`. Use the project's own tasks: in a Rust project
    with xtask, `cargo xtask validate`, `build`, and `install`. Validation commands that differ
    from xtask's go in `Cargo.toml`, under `[workspace.metadata.xtask]`.
  - Removed `[profile.<name>]`. Use Cargo's own profiles, in `Cargo.toml`.
- 0.85.33
  - Added `remote.work-former` and `remote.agent-former`.
- 0.85.25 and 0.85.26
  - Added `xtask.dir` and `version.bump`.
- 0.85.22
  - Added `opening.body`, `version.file`, and `version.pattern`.
- 0.85.18 to 0.85.21
  - Removed `commit.push`. Give `--push` on the command line.
  - Removed `[record]`. The cycle record is in `TODO.md`.
  - Removed `cycle.trunk`. Name the target on the command line: `vc cycle land main`.
- 0.84 and 0.85.8
  - Added `test.fixtures`, `squash-push.yes`, `remote.agent-repo`, and `closing.body`.
- 0.80.6
  - Removed `[agent-session]` from the agent-repo's config. It is the work-repo's alone.
- 0.80.0
  - Renamed `repos.bot` to `repos.agent`, and `[bot-session]` to `[agent-session]`. The old names
    are read again from 0.87.7, with a warning.
- 0.76.0
  - Replaced `[workspace]` with `[repos]`. Its paths were from the workspace root, written `/`, where
    `[repos]` gives them from the file's own directory: `path = "/"` and `other-repo = ".claude"`
    in the work-repo became `work = "."` and `agent = ".claude"`, and `path = "/.claude"` in the
    agent-repo became `work = ".."` and `agent = "."`. vc-x1 reads `[workspace]` again from 0.87.7,
    as `[repos]`, with a warning.
