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
- member: This repo's member name in its agent-file family (also its record file in the messages
  repo) [[9]]
- template: Path to the family's template payload, the directory holding the pinned agent-files
  [[10]]
- messages: Path to the family's messages repo, relative to this config file's directory [[11]]
```toml
[family]
member = "vc-x1"
template = "../vc-x1-template/work"
messages = "../vc-x1-messages"
```

The `[agent-files.diff]` table
- dir: Default DIR for agent-files diff: a directory holding a copy of the set [[12]]
- custom: Default for agent-files diff --custom: compare custom.md like the rest of the set [[13]]
```toml
[agent-files.diff]
dir = "../iiac-perf"
custom = false
```

The `[agent-files.copy]` table
- dir: Default DIR for agent-files copy: a directory holding a copy of the set [[14]]
- custom: Default for agent-files copy --custom: copy custom.md with the rest of the set [[15]]
```toml
[agent-files.copy]
dir = "../vc-x1-template/work"
custom = false
```

The `[xtask]` table
- dir: Default --from for xtask copy and diff: a directory holding xtask/ [[16]]
```toml
[xtask]
dir = "../vc-x1"
```

The `[squash-push]` table
- yes: Default for squash-push: act without asking once the precheck found work [[17]]
```toml
[squash-push]
yes = true
```

The `[validate]` table
- full: Full validation, in order, one invocation per element, run by `vc-x1 validate` [[18]]
- fast: Fast validation, in order, one invocation per element, run by `vc-x1 validate --fast` [[19]]
```toml
[validate]
full = [
  "cargo fmt",
  "cargo clippy --all-targets -- -D warnings",
  "cargo test -- --include-ignored",
]
fast = ["cargo test --bins"]
```

The `[build]` table
- commands: The build for every profile, in order, `{profile.<property>}` filled from the chosen
  profile [[20]]
- default-profile: The profile used when --profile is left out [[21]]
```toml
[build]
commands = ["cargo build --profile {profile.cargo} --locked"]
default-profile = "release"
```

The `[install]` table
- dir: Where `vc-x1 install` copies the chosen profile's binary, `~` expanded [[22]]
- commands: Optional, the install for every profile, run in place of the built-in copy [[23]]
```toml
[install]
dir = "~/.cargo/bin"
commands = [
  "cp {profile.bin} {install.dir}/vc-x1{profile.suffix}.new",
  "mv {install.dir}/vc-x1{profile.suffix}.new {install.dir}/vc-x1{profile.suffix}",
]
```

The `[profile.<name>]` table
- cargo: The Cargo.toml profile this profile builds, filled as {profile.cargo} [[24]]
- flags: The build's flags, filled as {profile.flags}, one word per item [[25]]
- bin: The binary the profile's build leaves, run by `vc-x1 run` and copied by `vc-x1 install`
  [[26]]
- suffix: Appended to the installed binary's file name, empty when absent [[27]]
- <property>: Any other property of a profile, filled as {profile.<property>} [[28]]
```toml
[profile.<name>]
cargo = "release"
flags = ["--release"]
bin = "target/release/vc-x1"
suffix = "-dev"
<property> = "value"
```

The `[version]` table
- file: The file holding the version, whose change a work commit is checked for [[29]]
- pattern: What the version's line starts with, in `version.file` [[30]]
- bump: The command that sets the version, `{ver}` the version given [[31]]
```toml
[version]
file = "Cargo.toml"
pattern = "version = "
bump = "cargo xtask bump {ver}"
```

The `[opening]` table
- body: The opening commit's default body, `{title}` the cycle title [[32]]
```toml
[opening]
body = "Opens the cycle {title}."
```

The `[closing]` table
- body: The closing commit's default body, `{title}` the cycle title [[33]]
```toml
[closing]
body = "Closes the cycle {title}."
```

The `[test]` table
- fixtures: Directory of the acceptance-test fixtures, one dual workspace per name, read by `cargo
  test` [[34]]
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
[11]: https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#familymessages
[12]: https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#agent-filesdiffdir
[13]: https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#agent-filesdiffcustom
[14]: https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#agent-filescopydir
[15]: https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#agent-filescopycustom
[16]: https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#xtaskdir
[17]: https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#squash-pushyes
[18]: https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#validatefull
[19]: https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#validatefast
[20]: https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#buildcommands
[21]: https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#builddefault-profile
[22]: https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#installdir
[23]: https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#installcommands
[24]: https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#profilenamecargo
[25]: https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#profilenameflags
[26]: https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#profilenamebin
[27]: https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#profilenamesuffix
[28]: https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#profilenameproperty
[29]: https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#versionfile
[30]: https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#versionpattern
[31]: https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#versionbump
[32]: https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#openingbody
[33]: https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#closingbody
[34]: https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#testfixtures
