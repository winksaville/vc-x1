# vc-x1 config file

The model, generated from the schema: what `vc config default -s work` prints, every key with a default set to it.

The `toml` fences, joined in the order they appear, are the configuration itself, and the prose
around them is documentation, yours to edit: only a fence tagged exactly `toml` is read. Each entry
is one table, its keys described above its fence. A key set is this file's own value, and a key
commented out takes vc-x1's default, or is unset when it shows an example instead, so uncomment one
and edit it to set it. `config.defaults` says how vc-x1 writes a key this file does not set:
`active`, set to its default, so a later vc-x1's changed default reaches this file only when taken,
or `passive`, commented, following vc-x1's. The last section, `## History`, says what each vc-x1
version changed in the keys.

Every settable key is documented in
[vc-config.md](https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md), and
[vc-config-model.md](https://github.com/winksaville/vc-x1/blob/HEAD/vc-config-model.md)
is a work-repo's config at its defaults, every table and key in it, what `vc config default`
prints from the binary you are running, and `vc config merge` prints this file's values over
them.

## [repos]

work-dir: The work repo's path, relative to this config file's directory ("." in the work repo, ".."
in the agent repo). The entry resolving to the config's own directory names the side
  - example: "."
  - reference: [repos.work-dir](https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#reposwork-dir)

agent-dir: The agent repo's path, relative to this config file's directory (e.g. ".agent-session" in
the work repo, "." in the agent repo). Presence signals dual-repo mode
  - example: ".agent-session"
  - reference: [repos.agent-dir](https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#reposagent-dir)

```toml
[repos]
# work-dir = "."
# agent-dir = ".agent-session"
```

## [remote]

agent-repo: The agent-repo's name on its remote, which may differ from its local directory's, the
last URL segment only, since the owner and host come from the work-repo's remote. Absent means a
name derived from repos.agent-dir: a dot-led last component appended to the work repo's name, any
other used whole
  - example: "myproject.agent-session"
  - reference: [remote.agent-repo](https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#remoteagent-repo)

work-former: The work-repo's former remote URLs in the orepo: form, oldest first: an agent commit's
orepo: naming one is a former name, not a wrong link
  - example: ["https://github.com/owner/myproject-old"]
  - reference: [remote.work-former](https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#remotework-former)

agent-former: The agent-repo's former remote URLs in the orepo: form, oldest first: a work commit's
orepo: naming one is a former name, not a wrong link
  - example: ["https://github.com/owner/myproject.claude"]
  - reference: [remote.agent-former](https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#remoteagent-former)

```toml
[remote]
# agent-repo = "myproject.agent-session"
# work-former = ["https://github.com/owner/myproject-old"]
# agent-former = ["https://github.com/owner/myproject.claude"]
```

## [agent-session]

items: Default agent-session item set (comma-separated)
  - default: "headers,user,assistant,tool,summary"
  - reference: [agent-session.items](https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#agent-sessionitems)

result-lines: Default --result-lines: max lines shown per tool result (0 = unlimited)
  - default: 10
  - reference: [agent-session.result-lines](https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#agent-sessionresult-lines)

col-width: Default --col-width: first-column width in the --fields / --unknown / --per-line views
  - default: 68
  - reference: [agent-session.col-width](https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#agent-sessioncol-width)

```toml
[agent-session]
items = "headers,user,assistant,tool,summary"
result-lines = 10
col-width = 68
```

## [xtask]

dir: Default --from for xtask copy and diff: a directory holding xtask/
  - example: "../vc-x1"
  - reference: [xtask.dir](https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#xtaskdir)

```toml
[xtask]
# dir = "../vc-x1"
```

## [markdown.check]

skip: Paths markdown check leaves out of its default set, a trailing / a directory
  - example: ["notes/chores/", "notes/done.md"]
  - reference: [markdown.check.skip](https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#markdowncheckskip)

```toml
[markdown.check]
# skip = ["notes/chores/", "notes/done.md"]
```

## [config.current]

scope: Default -s for config current, the configs it prints: work, agent, both, user, or all
  - default: "work"
  - reference: [config.current.scope](https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#configcurrentscope)

```toml
[config.current]
scope = "work"
```

## [config.default]

scope: Default -s for config default, the one config it prints: work, agent, or user
  - default: "work"
  - reference: [config.default.scope](https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#configdefaultscope)

```toml
[config.default]
scope = "work"
```

## [config.merge]

scope: Default -s for config merge, the one config it merges: work, agent, or user
  - default: "work"
  - reference: [config.merge.scope](https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#configmergescope)

```toml
[config.merge]
scope = "work"
```

## [config.show]

scope: Default -s for config show, the configs it shows three ways: work, agent, both, user, or all
  - default: "work"
  - reference: [config.show.scope](https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#configshowscope)

```toml
[config.show]
scope = "work"
```

## [config.check]

scope: Default -s for config check: work, agent, both, user, or all
  - default: "work"
  - reference: [config.check.scope](https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#configcheckscope)

```toml
[config.check]
scope = "work"
```

## [config]

min-vc-version: The lowest vc that reads this file, an older one refusing it: written by init and
config merge, not raised by hand
  - example: "0.87.25"
  - reference: [config.min-vc-version](https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#configmin-vc-version)

defaults: How a written config shows a key it does not set: active, set to its default, or passive,
commented
  - default: "active"
  - reference: [config.defaults](https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#configdefaults)

```toml
[config]
min-vc-version = "0.87.25"
defaults = "active"
```

## [squash]

yes: Default for squash --push: act without asking once the precheck found work
  - default: true
  - reference: [squash.yes](https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#squashyes)

```toml
[squash]
yes = true
```

## [version]

file: The file holding the version, whose change a work commit is checked for
  - example: "Cargo.toml"
  - reference: [version.file](https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#versionfile)

pattern: What the version's line starts with, in `version.file`
  - example: "version = "
  - reference: [version.pattern](https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#versionpattern)

bump: The command that sets the version, `{ver}` the version given
  - example: "cargo xtask bump {ver}"
  - reference: [version.bump](https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#versionbump)

```toml
[version]
# file = "Cargo.toml"
# pattern = "version = "
# bump = "cargo xtask bump {ver}"
```

## [opening]

body: The opening commit's default body, `{title}` the cycle title
  - example: "Opens the cycle {title}."
  - reference: [opening.body](https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#openingbody)

```toml
[opening]
# body = "Opens the cycle {title}."
```

## [closing]

body: The closing commit's default body, `{title}` the cycle title
  - example: "Closes the cycle {title}."
  - reference: [closing.body](https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#closingbody)

```toml
[closing]
# body = "Closes the cycle {title}."
```

## [test]

fixtures: Directory of the acceptance-test fixtures, one dual workspace per name, read by `cargo
test`
  - example: ".fixtures"
  - reference: [test.fixtures](https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#testfixtures)

```toml
[test]
# fixtures = ".fixtures"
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
