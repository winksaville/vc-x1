# vc-x1 config file

A model config file: every table and key a workspace config may carry, each with its default or a
typical value. Generated from the schema, so it cannot fall behind the keys the binary knows. Copy
the tables you need into your own `.vc-config.md` and drop the rest.

The values inside a `toml` fence are the workspace's own, and the prose around them is
documentation. Only a fence tagged exactly `toml` is read, so any other fence is prose like the
text beside it. Each bullet links to its key's entry in the schema documentation.

The `[agent-session]` table
- items: Default agent-session item set (comma-separated) [[1]]
- result-lines: Default --result-lines: max lines shown per tool result (0 = unlimited) [[2]]
- col-width: Default --col-width: first-column width in the --fields / --unknown / --per-line views
  [[3]]
```toml
[agent-session]
items = "headers,user,assistant,tool,summary"
result-lines = 10
col-width = 68
```

The `[repos]` table
- work: The work repo's path, relative to this config file's directory ("." in the work repo, ".."
  in the agent repo). The entry resolving to the config's own directory names the side [[4]]
- agent: The agent repo's path, relative to this config file's directory (e.g. ".agent-session" in
  the work repo, "." in the agent repo). Presence signals dual-repo mode [[5]]
```toml
[repos]
work = "."
agent = ".agent-session"
```

The `[remote]` table
- agent-repo: The agent-repo's name on its remote, the last URL segment only, since the owner and
  host come from the work-repo's remote. Absent means a name derived from repos.agent: a dot-led
  last component appended to the work repo's name, any other used whole [[6]]
- work-former: The work-repo's former remote URLs in the orepo: form, oldest first: an agent
  commit's orepo: naming one is a former name, not a wrong link [[7]]
- agent-former: The agent-repo's former remote URLs in the orepo: form, oldest first: a work
  commit's orepo: naming one is a former name, not a wrong link [[8]]
```toml
[remote]
agent-repo = "myproject.agent-session"
work-former = ["https://github.com/owner/myproject-old"]
agent-former = ["https://github.com/owner/myproject.claude"]
```

The `[family]` table
- member: This repo's member name in its agent-file family [[9]]
- template: Path to the family's template payload, the directory holding the pinned agent-files
  [[10]]
```toml
[family]
member = "vc-x1"
template = "../vc-x1-template/work"
```

The `[agent-files.diff]` table
- dir: Default DIR for agent-files diff: a directory holding a copy of the set [[11]]
- custom: Default for agent-files diff --custom: compare custom.md like the rest of the set [[12]]
```toml
[agent-files.diff]
dir = "../iiac-perf"
custom = false
```

The `[agent-files.copy]` table
- dir: Default DIR for agent-files copy: a directory holding a copy of the set [[13]]
- custom: Default for agent-files copy --custom: copy custom.md with the rest of the set [[14]]
```toml
[agent-files.copy]
dir = "../vc-x1-template/work"
custom = false
```

The `[xtask]` table
- dir: Default --from for xtask copy and diff: a directory holding xtask/ [[15]]
```toml
[xtask]
dir = "../vc-x1"
```

The `[check.markdown]` table
- skip: Paths check markdown leaves out of its default set, a trailing / a directory [[16]]
```toml
[check.markdown]
skip = ["notes/chores/", "notes/done.md"]
```

The `[squash-push]` table
- yes: Default for squash-push: act without asking once the precheck found work [[17]]
```toml
[squash-push]
yes = true
```

The `[version]` table
- file: The file holding the version, whose change a work commit is checked for [[18]]
- pattern: What the version's line starts with, in `version.file` [[19]]
- bump: The command that sets the version, `{ver}` the version given [[20]]
```toml
[version]
file = "Cargo.toml"
pattern = "version = "
bump = "cargo xtask bump {ver}"
```

The `[opening]` table
- body: The opening commit's default body, `{title}` the cycle title [[21]]
```toml
[opening]
body = "Opens the cycle {title}."
```

The `[closing]` table
- body: The closing commit's default body, `{title}` the cycle title [[22]]
```toml
[closing]
body = "Closes the cycle {title}."
```

The `[test]` table
- fixtures: Directory of the acceptance-test fixtures, one dual workspace per name, read by `cargo
  test` [[23]]
```toml
[test]
fixtures = ".fixtures"
```

# References

[1]: https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#agent-sessionitems
[2]: https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#agent-sessionresult-lines
[3]: https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#agent-sessioncol-width
[4]: https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#reposwork
[5]: https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#reposagent
[6]: https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#remoteagent-repo
[7]: https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#remotework-former
[8]: https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#remoteagent-former
[9]: https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#familymember
[10]: https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#familytemplate
[11]: https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#agent-filesdiffdir
[12]: https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#agent-filesdiffcustom
[13]: https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#agent-filescopydir
[14]: https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#agent-filescopycustom
[15]: https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#xtaskdir
[16]: https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#checkmarkdownskip
[17]: https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#squash-pushyes
[18]: https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#versionfile
[19]: https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#versionpattern
[20]: https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#versionbump
[21]: https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#openingbody
[22]: https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#closingbody
[23]: https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#testfixtures
