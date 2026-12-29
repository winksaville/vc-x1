//! Markdown-carried instance config: the resolver/loader every
//! `.vc-config.*` reader goes through.
//!
//! The format: a config file is a markdown document whose `toml`
//! fences, concatenated in document order, form the TOML the loader
//! parses. Prose between fences is documentation (doc one-liners,
//! reference links) and never reaches the parser. One rule falls
//! out for authors: a `[table]` header captures every key after it
//! until the next header, so a table's keys must stay in its
//! stretch of the document.
//!
//! The filter itself is [`crate::md_fence`], which build.rs shares
//! to parse the `vc-config.md` schema prototype in the same format.
//!
//! `.vc-config.toml` remains a valid carrier through the migration
//! window, and a side holding both carriers is an error.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::config_schema::{
    ConfigKey, HISTORY, Home, PROSE_WIDTH, by_table, format_value, render_value, schema,
    section_and_leaf, wrap_prefixed,
};
use crate::desc_helpers::VC_CONFIG_FILE;
use crate::md_fence::md_to_toml;
use crate::toml_simple;

/// The markdown instance-config filename (the toml carrier's name
/// is [`VC_CONFIG_FILE`]).
pub const VC_CONFIG_MD: &str = ".vc-config.md";

/// Resolve which instance-config file `dir` holds.
///
/// `Ok(None)` when neither carrier exists. Holding both is an
/// error: two files that can disagree are no longer a config.
pub fn vc_config_path(dir: &Path) -> Result<Option<PathBuf>, String> {
    let md = dir.join(VC_CONFIG_MD);
    let toml = dir.join(VC_CONFIG_FILE);
    match (md.exists(), toml.exists()) {
        (true, true) => Err(format!(
            "{}: both {VC_CONFIG_MD} and {VC_CONFIG_FILE} exist: keep one \
             ({VC_CONFIG_MD} is the current carrier); nothing was changed",
            dir.display()
        )),
        (true, false) => Ok(Some(md)),
        (false, true) => Ok(Some(toml)),
        (false, false) => Ok(None),
    }
}

/// Load one config file, whatever its carrier: a `.md` path runs
/// through [`md_to_toml`] first, anything else parses as plain
/// TOML.
///
/// - A key under an old name is given its new one, and a `[workspace]`
///   table becomes `[repos]` ([`crate::config_renames`]). The file is
///   remembered, for the warning at the end of the run.
/// - A config that needs a later `vc` is an error, before any other
///   ([`crate::min_version`]).
/// - A key set more than once is an error, one line for each such key.
pub fn load_file(path: &Path) -> Result<HashMap<String, String>, Box<dyn std::error::Error>> {
    let loaded = load_file_all(path)?;
    crate::min_version::check(path, &loaded.map)?;
    if !loaded.repeated.is_empty() {
        return Err(toml_simple::at_path(path, &loaded.repeated).into());
    }
    crate::config_renames::found(path, &loaded.renamed);
    Ok(loaded.map)
}

/// What a config file holds, its problems beside its keys.
pub struct LoadedFile {
    /// The keys, each under the name it has now.
    pub map: HashMap<String, String>,
    /// A message for each key set more than once, or under both its old
    /// and its new name.
    pub repeated: Vec<String>,
    /// What was read in an older form, a line each, such as
    /// `repos.work is now repos.work-dir`.
    pub renamed: Vec<String>,
}

/// [`load_file`] for `config check`, which reports the problems and
/// goes on to its other checks.
pub fn load_file_all(path: &Path) -> Result<LoadedFile, Box<dyn std::error::Error>> {
    let content = std::fs::read_to_string(path)
        .map_err(|e| format!("cannot read '{}': {e}", path.display()))?;
    let toml = if path.extension().is_some_and(|e| e == "md") {
        md_to_toml(&content).map_err(|e| format!("{}: {e}", path.display()))?
    } else {
        content
    };
    let (mut map, mut repeated) = toml_simple::toml_parse_all(&toml);
    let dir = path.parent().unwrap_or(Path::new(".")); // OK: a bare file name is in the current directory
    let (renamed, both) = crate::config_renames::upgrade(&mut map, dir);
    repeated.extend(both);
    Ok(LoadedFile {
        map,
        repeated,
        renamed,
    })
}

/// The table headers of the config at `path`, its fences' when it is
/// a `.md`, for `config check`'s unknown tables.
pub fn load_file_tables(path: &Path) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let content = std::fs::read_to_string(path)
        .map_err(|e| format!("cannot read '{}': {e}", path.display()))?;
    let toml = if path.extension().is_some_and(|e| e == "md") {
        md_to_toml(&content).map_err(|e| format!("{}: {e}", path.display()))?
    } else {
        content
    };
    Ok(toml_simple::toml_tables(&toml))
}

/// A loaded instance config: the file it came from (for messages)
/// and its flat key map.
pub struct VcConfig {
    pub path: PathBuf,
    pub map: HashMap<String, String>,
}

/// Resolve and load `dir`'s instance config.
///
/// `Ok(None)` when the directory has no config file. An error is a
/// real problem (both carriers present, unreadable file, a bad
/// fence), never a plain miss.
pub fn load(dir: &Path) -> Result<Option<VcConfig>, Box<dyn std::error::Error>> {
    let Some(path) = vc_config_path(dir)? else {
        return Ok(None);
    };
    let map = load_file(&path)?;
    Ok(Some(VcConfig { path, map }))
}

/// What every generated config file says of itself under its title and
/// the line naming it: how it is read, and where its documentation is.
///
/// A relative link names nothing in a new workspace's repo, so each
/// link is the vc-x1 documentation's url.
const FILE_INTRO: &str = concat!(
    "\
The `toml` fences, joined in the order they appear, are the configuration itself, and the prose
around them is documentation, yours to edit: only a fence tagged exactly `toml` is read. Each entry
is one table, its keys described above its fence. A key set is this file's own value, and a key
commented out takes vc-x1's default, or is unset when it shows an example instead, so uncomment one
and edit it to set it. `config.defaults` says how vc-x1 writes a key this file does not set:
`active`, set to its default, so a later vc-x1's changed default reaches this file only when taken,
or `passive`, commented, following vc-x1's. The last section, `## History`, says what each vc-x1
version changed in the keys.

Every settable key is documented in
[vc-config.md](",
    env!("VC_X1_REFERENCE_BASE"),
    "/blob/HEAD/vc-config.md), and
[vc-config-model.md](",
    env!("VC_X1_REFERENCE_BASE"),
    "/blob/HEAD/vc-config-model.md)
is a work-repo's config at its defaults, every table and key in it, what `vc config default`
prints from the binary you are running, and `vc config merge` prints this file's values over
them.
"
);

/// Returns the `## History` section as it ends a markdown config file.
pub(crate) fn history_md() -> String {
    format!("\n## History\n\n{HISTORY}\n")
}

/// Returns the history as it ends the user config, each line a TOML
/// comment.
pub(crate) fn history_toml() -> String {
    let mut out = String::from("# History\n#\n");
    for line in HISTORY.lines() {
        out.push_str(format!("# {line}").trim_end());
        out.push('\n');
    }
    out
}

/// Render a markdown config file up to its history: its title, `lead`,
/// the one line that says which file it is, [`FILE_INTRO`], and its
/// entries ([`render_entries`]), so two files differ in `lead` and
/// their values alone. The caller ends the file with [`history_md`],
/// after any entries of its own.
pub(crate) fn render_file<'v>(
    lead: &str,
    holds: impl Fn(&[Home]) -> bool,
    value: impl Fn(&str) -> Option<&'v str>,
) -> String {
    format!(
        "# vc-x1 config file\n\n{lead}\n\n{FILE_INTRO}{}",
        render_entries(holds, value)
    )
}

/// The tables every listing puts first, the ones that say which repos
/// the workspace has. The rest follow in schema order.
const FIRST_TABLES: [&str; 2] = ["repos", "remote"];

/// Every schema key in the order a listing shows it, [`FIRST_TABLES`]
/// first.
pub(crate) fn ordered_keys() -> Vec<&'static ConfigKey> {
    let (first, rest): (Vec<_>, Vec<_>) = by_table(schema().iter())
        .into_iter()
        .partition(|(table, _)| FIRST_TABLES.contains(table));
    first
        .into_iter()
        .chain(rest)
        .flat_map(|(_, keys)| keys)
        .collect()
}

/// Render the schema's keys as a markdown config file's entries, one
/// per table, the one shape every markdown listing of the schema has:
/// the config `init` writes, the committed model, and `vc config`'s
/// output for a markdown config.
///
/// - `holds` picks the keys by their homes, the ones the file may
///   hold, and every key it picks is shown.
/// - `value` gives the value the file sets for a key's path, `None` for
///   one it leaves unset, whose line is commented.
/// - The entry is a table rather than a key, since TOML refuses a
///   table declared twice.
pub(crate) fn render_entries<'v>(
    holds: impl Fn(&[Home]) -> bool,
    value: impl Fn(&str) -> Option<&'v str>,
) -> String {
    let (first, rest): (Vec<_>, Vec<_>) = by_table(schema().iter().filter(|k| holds(k.homes)))
        .into_iter()
        .partition(|(table, _)| FIRST_TABLES.contains(table));
    first
        .iter()
        .chain(&rest)
        .map(|(table, keys)| render_table_entry(table, keys, &value))
        .collect()
}

/// Render one table's entry: its name as a heading, then per key its
/// doc, a line of its own, over a list of its default and its
/// reference, a link that opens the key's documentation, then the
/// table's `toml` fence.
///
/// - The fence opens with the table's header, so a key uncommented
///   captures nothing of another table. A key `value` sets is active
///   and every other is commented, showing its default.
/// - A key with no default shows its example, under that name, set or
///   not, so a file the key is set in keeps it.
/// - The list is indented two spaces, at most three starting a list
///   under a paragraph, and a blank line parts one key from the next,
///   or its doc would continue the last list item.
fn render_table_entry<'v>(
    table: &str,
    keys: &[&ConfigKey],
    value: &impl Fn(&str) -> Option<&'v str>,
) -> String {
    let mut out = format!("\n## [{table}]\n");
    let mut fence = format!("```toml\n[{table}]\n");
    for key in keys {
        let (_table, leaf) = section_and_leaf(key.path);
        out.push('\n');
        out.push_str(&wrap_prefixed(
            &format!("{leaf}: {}", key.doc),
            "",
            "",
            PROSE_WIDTH,
        ));
        let set = value(key.path).map(|v| format_value(key.kind, v));
        // `render_value` is the default, and a placeholder for a key
        // with neither, which build.rs refuses.
        let shown = match (key.default, key.example) {
            (None, Some(example)) => format_value(key.kind, example),
            _ => render_value(key),
        };
        if key.default.is_some() {
            out.push_str(&format!("  - default: {shown}\n"));
        } else {
            out.push_str(&format!("  - example: {shown}\n"));
        }
        out.push_str(&format!(
            "  - reference: [{}]({})\n",
            key.path, key.reference
        ));
        match set {
            Some(value) => fence.push_str(&format!("{leaf} = {value}\n")),
            None => fence.push_str(&format!("# {leaf} = {shown}\n")),
        }
    }
    format!("{out}\n{fence}```\n")
}

/// The config-file model's generator.
///
/// Test-only on purpose. The artifact is the committed
/// `vc-config-model.md`, and this module is what writes it, run by
/// `model_file_is_current` with `VC_X1_UPDATE_MODEL=1`. Nothing in
/// the shipped binary reads a model, and the entries it is made of are
/// the binary's own, [`render_file`](super::render_file).
#[cfg(test)]
mod model {
    use crate::config_schema::{ConfigKey, Home};

    /// The model config file's name, at the repo root.
    ///
    /// Generated rather than maintained, so "carries every key" holds
    /// by construction rather than by a hand count. The
    /// `model_file_is_current` test keeps the committed copy so.
    pub const VC_CONFIG_MODEL: &str = "vc-config-model.md";

    /// The line that says the file is the model.
    const MODEL_LEAD: &str = "The model, generated from the schema: what `vc config default -s work` prints, every key with a default set to it.";

    /// True when a key of `homes` belongs in a workspace config file at
    /// all.
    ///
    /// The user-home-only keys (`default.*`, `repo.*`, `account.*`)
    /// are a different file, so a model of a workspace config never
    /// shows them.
    fn workspace_home(homes: &[Home]) -> bool {
        homes
            .iter()
            .any(|h| matches!(h, Home::WorkspaceCode | Home::WorkspaceBot))
    }

    /// [`workspace_home`] of `key`.
    pub(super) fn in_workspace(key: &ConfigKey) -> bool {
        workspace_home(key.homes)
    }

    /// Render the model config file: `config default -s work`'s file,
    /// every key with a default set to it, with no version in its lead,
    /// so the committed file changes with the schema alone.
    ///
    /// A key's url is its `reference`, which build.rs derives from
    /// `[vc-config] reference-base`, so a fork's model points at the
    /// fork's own copy of the documentation.
    pub fn render_model() -> String {
        crate::config_cmd::render_merged(
            Home::WorkspaceCode,
            None,
            MODEL_LEAD,
            crate::config_cmd::Defaults::Active,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::model::{VC_CONFIG_MODEL, in_workspace, render_model};
    use super::*;

    /// The committed model file, resolved from the manifest dir so
    /// the test does not depend on the harness's working directory.
    fn model_path() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join(VC_CONFIG_MODEL)
    }

    /// The committed model is what the schema renders today.
    ///
    /// This is what makes the file generated rather than
    /// maintained: a schema change that does not reach it fails
    /// here. Set `VC_X1_UPDATE_MODEL=1` to rewrite it, which is how
    /// a schema change lands in the file.
    #[test]
    fn model_file_is_current() {
        let rendered = render_model();
        let path = model_path();
        if std::env::var_os("VC_X1_UPDATE_MODEL").is_some() {
            std::fs::write(&path, &rendered).expect("write the model");
            return;
        }
        let committed = std::fs::read_to_string(&path).expect("read the model");
        assert_eq!(
            committed, rendered,
            "{} is stale: re-run with VC_X1_UPDATE_MODEL=1",
            VC_CONFIG_MODEL
        );
    }

    /// The model's keys with every commented one uncommented.
    fn model_keys() -> HashMap<String, String> {
        crate::test_helpers::config_keys_uncommented(&render_model())
    }

    /// Every workspace-side key reaches the model.
    ///
    /// The property the file exists to hold, asserted against the
    /// schema rather than counted by hand.
    #[test]
    fn model_carries_every_workspace_key() {
        let map = model_keys();
        for key in schema().iter().filter(|k| in_workspace(k)) {
            assert!(
                map.contains_key(key.path),
                "the model is missing {}",
                key.path
            );
        }
    }

    /// No key the model shows is one a workspace config may not
    /// hold, which is the other half of `config check`'s question.
    #[test]
    fn model_shows_no_user_only_key() {
        for path in model_keys().keys() {
            let key = schema()
                .iter()
                .find(|k| k.path == path)
                .unwrap_or_else(|| panic!("the model shows an unknown key {path}"));
            assert!(in_workspace(key), "the model shows a user-only key {path}");
        }
    }

    /// The model is the work config `init` writes with defaults active,
    /// but for the lead and the keys `init` sets, which the model, at
    /// no value, leaves commented.
    #[test]
    fn model_is_the_work_config_init_writes() {
        let work = crate::init::render_vc_config(
            crate::init::ConfigRole::DualWork {
                agent_dir: ".agent-session",
                agent_repo: Some("myproject.agent-session"),
            },
            crate::config_cmd::Defaults::Active,
        );
        let model = render_model();
        assert_eq!(model.lines().count(), work.lines().count());
        let differ: Vec<(&str, &str)> = model
            .lines()
            .zip(work.lines())
            .enumerate()
            .filter(|(i, (m, w))| *i != 2 && m != w)
            .map(|(_, pair)| pair)
            .collect();
        assert_eq!(
            differ,
            [
                ("# work-dir = \".\"", "work-dir = \".\""),
                (
                    "# agent-dir = \".agent-session\"",
                    "agent-dir = \".agent-session\""
                ),
                (
                    "# agent-repo = \"myproject.agent-session\"",
                    "agent-repo = \"myproject.agent-session\""
                ),
            ]
        );
    }

    /// The compact shape a hand-written config file uses: one fence
    /// per table, doc-link bullets above it.
    const COMPACT: &str = "\
# vc-x1 config file

vc-x1 config file document [0]

The two repos
- work doc[[4]]
- agent docs[[5]]
```toml
[repos]
work-dir = \".\"
agent-dir = \".claude\"
```

The agent-session table
- items [[1]]
```toml
[agent-session]
items = \"headers,user\"
col-width = 68
```

[0]: ./vc-config.md#vc-config-settable-configuration-keys
[1]: ./vc-config.md#agent-sessionitems
";

    /// The separated per-key shape: a lone header fence, then bare
    /// key fences relying on its scope.
    const SEPARATED: &str = "\
The agent-session table
```toml
[agent-session]
```

items
```toml
items = \"headers,user\"
```

col-width
```toml
col-width = 68
```
";

    #[test]
    fn compact_shape_parses() {
        let toml = md_to_toml(COMPACT).unwrap();
        let map = toml_simple::toml_parse(&toml).unwrap();
        assert_eq!(map.get("repos.work-dir").map(String::as_str), Some("."));
        assert_eq!(
            map.get("repos.agent-dir").map(String::as_str),
            Some(".claude")
        );
        assert_eq!(
            map.get("agent-session.items").map(String::as_str),
            Some("headers,user")
        );
        assert_eq!(
            map.get("agent-session.col-width").map(String::as_str),
            Some("68")
        );
    }

    #[test]
    fn separated_shape_parses_like_compact() {
        let toml = md_to_toml(SEPARATED).unwrap();
        let map = toml_simple::toml_parse(&toml).unwrap();
        assert_eq!(
            map.get("agent-session.items").map(String::as_str),
            Some("headers,user")
        );
        assert_eq!(
            map.get("agent-session.col-width").map(String::as_str),
            Some("68")
        );
    }

    /// A key set twice in two fences of one table is refused through
    /// the file's loader, naming the file and the document's own lines.
    #[test]
    fn a_key_set_twice_across_fences_is_refused() {
        let dir = crate::test_tmp_root::resolve_tmp_root().join("vc_x1_config_md_twice");
        std::fs::remove_dir_all(&dir).ok();
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join(VC_CONFIG_MD);
        let doc = "One\n```toml\n[a]\nk = 68\n```\n\nTwo\n```toml\nk = 50\n```\n";
        std::fs::write(&path, doc).unwrap();

        let err = load_file(&path).unwrap_err().to_string();
        assert!(err.starts_with(&path.display().to_string()), "{err}");
        assert!(err.contains("a.k is set twice, at lines 4 and 9"), "{err}");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn line_count_is_preserved() {
        let toml = md_to_toml(COMPACT).unwrap();
        assert_eq!(toml.lines().count(), COMPACT.lines().count());
    }

    #[test]
    fn prose_never_reaches_the_parser() {
        // A prose line containing `=` or `[..]` outside a fence
        // must not become a key or a section.
        let doc = "prose with spurious = sign\n[not-a-section] in prose\n```toml\nk = \"v\"\n```\n";
        let map = toml_simple::toml_parse(&md_to_toml(doc).unwrap()).unwrap();
        assert_eq!(map.len(), 1);
        assert_eq!(map.get("k").map(String::as_str), Some("v"));
    }

    #[test]
    fn a_toml_example_inside_a_longer_fence_is_illustration() {
        // The example's own fence is the outer fence's content, and the
        // real fence after it is read, not swallowed by a phantom fence.
        let doc = "````markdown\n```toml\nexample = \"no\"\n```\n````\n\
                   ```toml\nk = \"v\"\n```\n~~~toml\nt = \"w\"\n~~~\n";
        let map = toml_simple::toml_parse(&md_to_toml(doc).unwrap()).unwrap();
        assert!(!map.contains_key("example"), "{map:?}");
        assert!(map.contains_key("k"), "{map:?}");
        assert!(map.contains_key("t"), "a tilde fence is a fence: {map:?}");
    }

    #[test]
    fn non_toml_fences_are_illustration() {
        let doc = "```\nignored = \"yes\"\n```\n```sh\nexport X=1\n```\n```toml\nk = \"v\"\n```\n";
        let map = toml_simple::toml_parse(&md_to_toml(doc).unwrap()).unwrap();
        assert_eq!(map.len(), 1);
        assert!(map.contains_key("k"));
    }

    #[test]
    fn unclosed_fence_errors() {
        let doc = "prose\n```toml\nk = \"v\"\n";
        let err = md_to_toml(doc).unwrap_err();
        assert!(err.contains("line 2"), "unexpected error: {err}");
    }

    #[test]
    fn resolve_prefers_lone_carrier_and_rejects_both() {
        let dir = crate::test_tmp_root::resolve_tmp_root().join("vc_x1_config_md_resolve");
        std::fs::remove_dir_all(&dir).ok();
        std::fs::create_dir_all(&dir).unwrap();

        assert!(vc_config_path(&dir).unwrap().is_none());

        std::fs::write(dir.join(VC_CONFIG_FILE), "[repos]\nwork-dir = \".\"\n").unwrap();
        assert_eq!(
            vc_config_path(&dir).unwrap(),
            Some(dir.join(VC_CONFIG_FILE))
        );

        std::fs::write(
            dir.join(VC_CONFIG_MD),
            "```toml\n[repos]\nwork-dir = \".\"\n```\n",
        )
        .unwrap();
        let err = vc_config_path(&dir).unwrap_err();
        assert!(err.contains("both"), "unexpected error: {err}");

        std::fs::remove_file(dir.join(VC_CONFIG_FILE)).unwrap();
        assert_eq!(vc_config_path(&dir).unwrap(), Some(dir.join(VC_CONFIG_MD)));

        let cfg = load(&dir).unwrap().unwrap();
        assert_eq!(cfg.path, dir.join(VC_CONFIG_MD));
        assert_eq!(cfg.map.get("repos.work-dir").map(String::as_str), Some("."));

        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn md_carrier_drives_workspace_topology() {
        let root = crate::test_tmp_root::resolve_tmp_root().join("vc_x1_config_md_workspace");
        std::fs::remove_dir_all(&root).ok();
        let bot = root.join(".claude");
        std::fs::create_dir_all(&bot).unwrap();

        std::fs::write(
            root.join(VC_CONFIG_MD),
            "The two repos\n```toml\n[repos]\nwork-dir = \".\"\nagent-dir = \".claude\"\n```\n",
        )
        .unwrap();
        std::fs::write(
            bot.join(VC_CONFIG_MD),
            "The two repos\n```toml\n[repos]\nwork-dir = \"..\"\nagent-dir = \".\"\n```\n",
        )
        .unwrap();

        let canon_root = root.canonicalize().unwrap();
        assert_eq!(
            crate::common::find_workspace_root_from(&bot),
            Some(canon_root)
        );
        assert!(crate::common::is_bot_dir(&bot));
        assert!(!crate::common::is_bot_dir(&root));
        assert!(crate::common::default_scope(Some(&root)).has_bot());

        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn mixed_carriers_across_sides() {
        let root = crate::test_tmp_root::resolve_tmp_root().join("vc_x1_config_md_mixed");
        std::fs::remove_dir_all(&root).ok();
        let bot = root.join(".claude");
        std::fs::create_dir_all(&bot).unwrap();

        std::fs::write(
            root.join(VC_CONFIG_FILE),
            "[repos]\nwork-dir = \".\"\nagent-dir = \".claude\"\n",
        )
        .unwrap();
        std::fs::write(
            bot.join(VC_CONFIG_MD),
            "The two repos\n```toml\n[repos]\nwork-dir = \"..\"\nagent-dir = \".\"\n```\n",
        )
        .unwrap();

        let canon_root = root.canonicalize().unwrap();
        assert_eq!(
            crate::common::find_workspace_root_from(&bot),
            Some(canon_root)
        );
        assert!(crate::common::is_bot_dir(&bot));
        assert!(crate::common::default_scope(Some(&root)).has_bot());

        let work_cfg = load(&root).unwrap().unwrap();
        assert_eq!(work_cfg.path, root.join(VC_CONFIG_FILE));
        assert_eq!(
            work_cfg.map.get("repos.agent-dir").map(String::as_str),
            Some(".claude")
        );
        let bot_cfg = load(&bot).unwrap().unwrap();
        assert_eq!(bot_cfg.path, bot.join(VC_CONFIG_MD));
        assert_eq!(
            bot_cfg.map.get("repos.work-dir").map(String::as_str),
            Some("..")
        );

        std::fs::remove_dir_all(&root).ok();
    }
}
