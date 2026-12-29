//! Unit tests for the init module.

use super::*;
use crate::config::RepoSelector;
use crate::options_flags::dry_run::DryRunFlag;
use crate::test_helpers::config_keys_uncommented;
use crate::{Cli, Commands};
use clap::Parser;

fn parse(args: &[&str]) -> InitArgs {
    let cli = Cli::try_parse_from(args).unwrap();
    match cli.command {
        Some(Commands::Init(a)) => a,
        _ => panic!("expected New"),
    }
}

#[test]
fn defaults() {
    let args = parse(&["vc", "init", "https://github.com/owner/repo"]);
    assert_eq!(
        Some(args.target.as_str()),
        Some("https://github.com/owner/repo")
    );
    assert!(args.name.is_none());
    assert!(args.account.value.is_none());
    assert!(args.repo.value.is_none());
    assert!(!args.por.is_por());
    assert!(!args.provision.private.value);
    assert!(!args.provision.dry_run.value);
    assert_eq!(args.provision.push_retry.push_retries, 5);
    assert_eq!(args.provision.push_retry.push_retry_delay, 3);
}

#[test]
fn all_opts() {
    let args = parse(&[
        "vc",
        "init",
        "https://github.com/owner/repo",
        "--name",
        "my-dir",
        "--account",
        "work",
        "--repo",
        "local=/tmp/xyz",
        "-s",
        "por",
        "--private",
        "--dry-run",
        "--push-retries",
        "10",
        "--push-retry-delay",
        "5",
    ]);
    assert_eq!(
        Some(args.target.as_str()),
        Some("https://github.com/owner/repo")
    );
    assert_eq!(args.name.as_deref(), Some("my-dir"));
    assert_eq!(args.account.value.as_deref(), Some("work"));
    let sel = args.repo.value.as_ref().expect("--repo set");
    assert_eq!(sel.category, "local");
    assert_eq!(sel.value.as_deref(), Some("/tmp/xyz"));
    assert!(args.por.is_por());
    assert!(args.provision.private.value);
    assert!(args.provision.dry_run.value);
    assert_eq!(args.provision.push_retry.push_retries, 10);
    assert_eq!(args.provision.push_retry.push_retry_delay, 5);
}

#[test]
fn target_required_at_parse_time() {
    // The TARGET is required. Missing it errors.
    let err = Cli::try_parse_from(["vc", "init"]).unwrap_err().to_string();
    assert!(err.contains("<TARGET>"), "got: {err}");
}

#[test]
fn config_content_dual() {
    // Per-side variants: [repos] values are file-relative, so
    // the sides differ. The "." entry names the side.
    let work = render_vc_config(
        ConfigRole::DualWork {
            agent_dir: ".agent-session",
            agent_repo: Some("proj.claude"),
        },
        crate::config_cmd::Defaults::Passive,
    );
    assert!(work.contains("work-dir = \".\""));
    assert!(work.contains("agent-dir = \".agent-session\""));
    // The work side records the agent-repo's remote name, since it is
    // what clone and sync read before an agent-repo exists to ask.
    // An active line, not the header comment that also names the
    // table.
    assert!(work.lines().any(|l| l.trim_start() == "[remote]"));
    assert!(work.contains("agent-repo = \"proj.claude\""));
    let bot = render_vc_config(ConfigRole::DualBot, crate::config_cmd::Defaults::Passive);
    assert!(bot.contains("work-dir = \"..\""));
    assert!(bot.contains("agent-dir = \".\""));
    assert!(!bot.lines().any(|l| l.trim_start() == "[remote]"));
}

/// No name leaves `agent-repo` commented at its example, which is read
/// as no key, the shape of every workspace created before it.
#[test]
fn config_content_dual_without_an_agent_repo_name() {
    let work = render_vc_config(
        ConfigRole::DualWork {
            agent_dir: ".agent-session",
            agent_repo: None,
        },
        crate::config_cmd::Defaults::Passive,
    );
    assert!(work.contains("agent-dir = \".agent-session\""));
    assert!(work.contains("\n[remote]\n# agent-repo = \"myproject.agent-session\"\n"));
}

#[test]
fn config_optional_keys_are_commented_only() {
    let work = render_vc_config(
        ConfigRole::DualWork {
            agent_dir: ".agent-session",
            agent_repo: None,
        },
        crate::config_cmd::Defaults::Passive,
    );
    assert!(work.contains("# col-width = 68"));
    assert!(work.contains("# result-lines = 10"));
    assert!(!work.lines().any(|l| l.starts_with("col-width =")));
    assert!(!work.lines().any(|l| l.starts_with("result-lines =")));
}

/// Every role `init` writes a config for.
const ROLES: [ConfigRole<'static>; 3] = [
    ConfigRole::DualWork {
        agent_dir: ".agent-session",
        agent_repo: Some("proj.claude"),
    },
    ConfigRole::DualBot,
    ConfigRole::WorkOnly,
];

/// Every config `init` writes names the lowest `vc` that reads it,
/// with defaults passive too.
#[test]
fn config_names_the_lowest_vc() {
    use crate::config_cmd::Defaults;
    let line = format!("min-vc-version = {:?}", crate::min_version::FORMAT);
    for role in ROLES {
        for defaults in [Defaults::Active, Defaults::Passive] {
            let rendered = render_vc_config(role, defaults);
            assert!(rendered.lines().any(|l| l == line), "{rendered}");
        }
    }
}

/// Every key a repo's config offers is one it may hold, so
/// uncommenting one is never a `config check` finding, and every key
/// it may hold is offered.
#[test]
fn config_offers_each_side_its_own_keys() {
    use crate::config_schema::schema;
    for role in ROLES {
        let offered = config_keys_uncommented(&render_vc_config(
            role,
            crate::config_cmd::Defaults::Passive,
        ));
        for path in offered.keys() {
            let key = schema()
                .iter()
                .find(|k| k.path == path)
                .unwrap_or_else(|| panic!("an unknown key {path}"));
            assert!(role.holds(key.homes), "{path} is not this repo's");
        }
        for key in schema().iter().filter(|k| role.holds(k.homes)) {
            assert!(offered.contains_key(key.path), "{} is missing", key.path);
        }
    }
    let agent = config_keys_uncommented(&render_vc_config(
        ConfigRole::DualBot,
        crate::config_cmd::Defaults::Passive,
    ));
    assert!(!agent.contains_key("agent-session.col-width"));
    assert!(agent.contains_key("squash-push.yes"));
}

/// An entry is its table's heading, each key's doc over its default
/// and its reference, then the table's own fence, its key commented.
/// The history follows the last entry and ends the file.
#[test]
fn config_entry_shape() {
    let agent = render_vc_config(ConfigRole::DualBot, crate::config_cmd::Defaults::Passive);
    let entry = "
## [squash-push]

yes: Default for squash-push: act without asking once the precheck found work
  - default: true
  - reference: [squash-push.yes](https://github.com/winksaville/vc-x1/blob/HEAD/vc-config.md#squash-pushyes)

```toml
[squash-push]
# yes = true
```
";
    let end = format!("{entry}{}", crate::config_md::history_md());
    assert!(agent.ends_with(&end), "{agent}");
    // An active key with no default keeps its example beside its own
    // value, so a merge of a file that sets it keeps the line.
    let work_key = agent.find("\nwork-dir: ").expect("repos.work-dir's doc");
    let example = agent[work_key..].find("\n  - example: ");
    let reference = agent[work_key..].find("\n  - reference: [repos.work-dir](");
    assert!(example.is_some() && example < reference, "{agent}");
    assert!(
        agent.contains("\n```toml\n[repos]\nwork-dir = \"..\"\nagent-dir = \".\"\n```\n"),
        "{agent}"
    );
}

/// A key with no default is shown at its example, so called, and the
/// tables that say which repos there are come first in every file.
#[test]
fn config_shows_an_example_where_there_is_no_default() {
    let entry = "
bump: The command that sets the version, `{ver}` the version given
  - example: \"cargo xtask bump {ver}\"
  - reference: [version.bump](";
    for role in [ROLES[0], ROLES[2]] {
        let rendered = render_vc_config(role, crate::config_cmd::Defaults::Passive);
        assert!(rendered.contains(entry), "{rendered}");
        assert!(rendered.contains("\n# bump = \"cargo xtask bump {ver}\"\n"));
        let tables: Vec<&str> = rendered
            .lines()
            .filter(|l| l.starts_with("## ["))
            .take(2)
            .collect();
        assert_eq!(tables, ["## [repos]", "## [remote]"]);
    }
}

/// Every role's file is an entry per table, its fence opening with the
/// header its heading names, then the history, and the only TOML comments are the
/// commented keys.
#[test]
fn config_is_an_entry_per_table() {
    for role in ROLES {
        let rendered = render_vc_config(role, crate::config_cmd::Defaults::Passive);
        let mut headings = Vec::new();
        let mut tables = Vec::new();
        let mut lines = rendered.lines();
        while let Some(line) = lines.next() {
            if let Some(h) = line.strip_prefix("## ") {
                headings.push(h);
            }
            if line != "```toml" {
                continue;
            }
            tables.push(lines.next().expect("a header"));
            for body in lines.by_ref().take_while(|l| *l != "```") {
                assert!(!body.starts_with('['), "a second table: {body}");
                assert!(body.contains(" = "), "not a key: {body}");
            }
        }
        assert_eq!(headings.pop(), Some("History"));
        assert_eq!(headings, tables);
        let mut unique = tables.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(unique.len(), tables.len(), "a table declared twice");
    }
}

/// Each offered key's reference is a whole link on one line, to a
/// heading of `vc-config.md`, whose slugs the schema's own test
/// derives its anchors against.
#[test]
fn config_references_are_links_into_vc_config_md() {
    let doc = include_str!("../../vc-config.md");
    for role in ROLES {
        let rendered = render_vc_config(role, crate::config_cmd::Defaults::Passive);
        let references: Vec<&str> = rendered
            .lines()
            .filter_map(|l| l.strip_prefix("  - reference: "))
            .collect();
        assert_eq!(references.len(), config_keys_uncommented(&rendered).len());
        for link in references {
            let (text, url) = link
                .strip_prefix('[')
                .and_then(|l| l.strip_suffix(')'))
                .and_then(|l| l.split_once("]("))
                .unwrap_or_else(|| panic!("not a link: {link}"));
            assert!(
                doc.lines().any(|l| l == format!("## {text}")),
                "{text} is no heading of vc-config.md"
            );
            let anchor = format!("/blob/HEAD/vc-config.md#{}", text.replace('.', ""));
            assert!(url.ends_with(&anchor), "{url} does not open {text}");
        }
    }
}

#[test]
fn config_generated_toml_parses_to_active_keys_only() {
    let dir = std::env::temp_dir().join(format!(
        "vcx1-init-config-test-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::SystemTime::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0) // OK: test-only uniqueness suffix, and 0 fallback is harmless
    ));
    std::fs::create_dir_all(&dir).expect("create temp dir");
    let path = dir.join(crate::config_md::VC_CONFIG_MD);
    std::fs::write(
        &path,
        render_vc_config(
            ConfigRole::DualWork {
                agent_dir: ".agent-session",
                agent_repo: Some("proj.claude"),
            },
            crate::config_cmd::Defaults::Passive,
        ),
    )
    .expect("write config");

    let map = crate::config_md::load_file(&path).expect("parse generated config");
    assert_eq!(map.get("repos.work-dir").map(String::as_str), Some("."));
    assert_eq!(
        map.get("repos.agent-dir").map(String::as_str),
        Some(".agent-session")
    );
    assert_eq!(
        map.get("remote.agent-repo").map(String::as_str),
        Some("proj.claude")
    );
    assert!(!map.contains_key("agent-session.col-width"));
    assert!(!map.contains_key("push.state-file"));

    let _ = std::fs::remove_dir_all(&dir);
}

/// No table header is emitted without a key under it, a table of
/// commented keys (`[xtask]`, `[version]`) included.
#[test]
fn config_generated_has_no_empty_table() {
    let rendered = render_vc_config(
        ConfigRole::DualWork {
            agent_dir: ".agent-session",
            agent_repo: Some("proj.claude"),
        },
        crate::config_cmd::Defaults::Passive,
    );
    let is_header = |l: &str| l.starts_with('[') && l.ends_with(']');
    let mut lines = rendered.lines().filter(|l| !l.trim().is_empty()).peekable();
    while let Some(line) = lines.next() {
        if !is_header(line) {
            continue;
        }
        let next = lines.peek().copied().unwrap_or("```");
        assert!(
            !is_header(next) && next != "```",
            "{line} has no keys under it"
        );
    }
}

#[test]
fn gitignore_work_excludes_bot() {
    let gitignore = render_work_gitignore(".agent-session");
    assert!(gitignore.lines().any(|l| l == "/.agent-session"));
    assert!(gitignore.lines().any(|l| l == "/.git"));
    assert!(gitignore.lines().any(|l| l == "/.jj"));
    assert!(
        gitignore
            .lines()
            .any(|l| l == "/.claude/settings.local.json")
    );
    // Only the settings file: the rest of `.claude/` stays visible.
    assert!(!gitignore.lines().any(|l| l == "/.claude"));
    // No state dir: nothing of vc-x1's persists in a workspace.
    assert!(!gitignore.contains("/.vc-x1"));
}

#[test]
fn gitignore_bot_excludes_git() {
    assert!(GITIGNORE_SESSION.contains(".git"));
    assert!(GITIGNORE_SESSION.contains(".jj"));
    assert!(
        GITIGNORE_SESSION
            .lines()
            .any(|l| l == "/settings.local.json")
    );
}

use std::time::{SystemTime, UNIX_EPOCH};

/// `init_bare_main` creates a bare repo whose HEAD names `main`
/// regardless of the machine's `init.defaultBranch` (the in-memory
/// override, standing in for the spawned `--initial-branch=main`).
#[test]
fn init_bare_main_pins_head_to_main() {
    let base = tmp_root("bare-main");
    let bare = base.join("origin.git");
    init_bare_main(&bare).expect("init bare repo via gix");
    let head = std::fs::read_to_string(bare.join("HEAD")).expect("read HEAD");
    assert_eq!(head.trim(), "ref: refs/heads/main");
    assert!(bare.join("objects").is_dir(), "bare repo layout");
    let _ = std::fs::remove_dir_all(&base);
}

/// Create a unique temp dir for a test, sibling-style via file-name
/// concat so both the work and bot template paths can live under it.
fn tmp_root(tag: &str) -> PathBuf {
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let p = std::env::temp_dir().join(format!("vc-x1-inittest-{tag}-{ts}"));
    std::fs::create_dir_all(&p).unwrap();
    p
}

// ---------- TARGET / [NAME] / --account / --repo / --scope parsing ----------

#[test]
fn target_url_form_accepted() {
    let args = parse(&["vc", "init", "git@github.com:u/p.git"]);
    assert_eq!(Some(args.target.as_str()), Some("git@github.com:u/p.git"));
}

#[test]
fn target_owner_name_form_accepted() {
    let args = parse(&["vc", "init", "https://github.com/owner/repo"]);
    assert_eq!(
        Some(args.target.as_str()),
        Some("https://github.com/owner/repo")
    );
}

#[test]
fn target_path_form_accepted() {
    let args = parse(&["vc", "init", "./tf1"]);
    assert_eq!(Some(args.target.as_str()), Some("./tf1"));
}

#[test]
fn target_bare_name_form_accepted() {
    let args = parse(&["vc", "init", "tf1"]);
    assert_eq!(Some(args.target.as_str()), Some("tf1"));
}

#[test]
fn name_flag_accepted() {
    let args = parse(&["vc", "init", "owner/repo", "--name", "custom-dir"]);
    assert_eq!(Some(args.target.as_str()), Some("owner/repo"));
    assert_eq!(args.name.as_deref(), Some("custom-dir"));
}

#[test]
fn account_flag_parses() {
    let args = parse(&["vc", "init", "tf1", "--account", "work"]);
    assert_eq!(args.account.value.as_deref(), Some("work"));
}

#[test]
fn repo_cat_only_parses() {
    let args = parse(&["vc", "init", "tf1", "--repo", "remote"]);
    let sel = args.repo.value.expect("--repo set");
    assert_eq!(sel.category, "remote");
    assert!(sel.value.is_none());
}

#[test]
fn repo_cat_value_parses() {
    let args = parse(&["vc", "init", "tf1", "--repo", "remote=git@github.com:u"]);
    let sel = args.repo.value.expect("--repo set");
    assert_eq!(sel.category, "remote");
    assert_eq!(sel.value.as_deref(), Some("git@github.com:u"));
}

#[test]
fn por_scope_parses() {
    let args = parse(&["vc", "init", "tf1", "-s", "por"]);
    assert!(args.por.is_por());
}

/// A scope of one side alone is refused, and the retired spellings are
/// not arguments at all.
#[test]
fn a_one_sided_scope_is_refused_and_the_old_spellings_are_unknown() {
    use crate::subcommand::SubcommandRunner;
    let err = parse(&["vc", "init", "tf1", "-s", "work"])
        .to_params()
        .err();
    assert!(err.expect("refused").contains("`both` or `por`"));
    assert!(Cli::try_parse_from(["vc", "init", "--target", "tf1"]).is_err());
    assert!(Cli::try_parse_from(["vc", "init", "https://h/o/r", "dir"]).is_err());
    assert!(Cli::try_parse_from(["vc", "init", "tf1", "--por"]).is_err());
}

/// `--use-template` is gone, not kept hidden, so completion never offers it.
#[test]
fn use_template_is_gone() {
    let args = ["vc", "init", "tf1", "--use-template", "t"];
    assert!(Cli::try_parse_from(args).is_err());
}

#[test]
fn is_remote_url_classifies() {
    assert!(is_remote_url("https://host/path"));
    assert!(is_remote_url("ssh://git@host/path"));
    assert!(is_remote_url("file:///abs/path"));
    assert!(is_remote_url("git@github.com:owner/repo.git"));
    assert!(!is_remote_url("/tmp/x.git"));
    assert!(!is_remote_url("./x.git"));
    assert!(!is_remote_url("../x.git"));
    assert!(!is_remote_url("plain/relative"));
}

#[test]
fn is_github_url_classifies() {
    assert!(is_github_url("git@github.com:owner/repo"));
    assert!(is_github_url("git@github.com:owner/repo.git"));
    assert!(is_github_url("ssh://git@github.com/owner/repo.git"));
    assert!(is_github_url("https://github.com/owner/repo"));
    assert!(is_github_url("http://github.com/owner/repo"));
    assert!(!is_github_url("git@gitlab.com:owner/repo.git"));
    assert!(!is_github_url("https://gitlab.com/owner/repo"));
    assert!(!is_github_url("/tmp/foo.git"));
}

#[test]
fn ensure_git_suffix_adds_when_missing() {
    assert_eq!(ensure_git_suffix("foo"), "foo.git");
    assert_eq!(ensure_git_suffix("foo.git"), "foo.git");
    assert_eq!(
        ensure_git_suffix("git@github.com:u/p"),
        "git@github.com:u/p.git"
    );
}

// Unit tests for derive_agent_repo / derive_name live in
// src/url.rs alongside the lifted functions.

#[test]
fn expand_vars_tilde() {
    // The home directory is passed in, never written to `HOME`: a
    // test that signs a commit while `HOME` is changed looks for the
    // signing key under the wrong directory (bug 21).
    assert_eq!(
        expand_vars_with_home("~/foo", Some("/h")).unwrap(),
        "/h/foo"
    );
    assert_eq!(expand_vars_with_home("~", Some("/h")).unwrap(), "/h");
    assert!(expand_vars_with_home("~/foo", None).is_err());
    assert!(expand_vars_with_home("~", None).is_err());
}

#[test]
fn expand_vars_envvar() {
    let key = "VC_X1_TEST_EXPAND_VAR";
    // SAFETY: env-var manipulation is racy with parallel test
    // runners. This variable is read by this test alone.
    unsafe {
        // Register entry 1 (clippy.toml, environment writes).
        #[allow(clippy::disallowed_methods)]
        std::env::set_var(key, "VAL");
    }
    assert_eq!(expand_vars("$VC_X1_TEST_EXPAND_VAR/x").unwrap(), "VAL/x");
    assert_eq!(expand_vars("a${VC_X1_TEST_EXPAND_VAR}b").unwrap(), "aVALb");
    assert_eq!(expand_vars("$/no-name").unwrap(), "$/no-name");
    assert!(expand_vars("$VC_X1_TEST_DEFINITELY_UNSET_xyz").is_err());
    // SAFETY: see above.
    unsafe {
        // Register entry 1 (clippy.toml, environment writes).
        #[allow(clippy::disallowed_methods)]
        std::env::remove_var(key);
    }
}

#[test]
fn expand_vars_unterminated_brace_errors() {
    assert!(expand_vars("${UNCLOSED").is_err());
}

// ---------- plan_init dispatch ----------

use crate::config::AccountConfig;
use std::collections::HashMap;

/// Build an `InitArgs` with sane defaults. The caller overrides
/// only the fields it cares about.
fn args_for(target: &str) -> InitArgs {
    InitArgs {
        target: target.to_string(),
        local_remotes: None,
        name: None,
        account: AccountOption::default(),
        repo: RepoOption::default(),
        por: PorFlag::default(),
        provision: ProvisionOptionFlagBundle {
            dry_run: DryRunFlag { value: true },
            ..Default::default()
        },
        config: ConfigOption::default(),
        adopt: false,
        upstream: None,
        no_url_trailer: false,
        agent_dir: None,
        agent_repo: None,
        agent_suffix: None,
        set: super::set::SetOptions::default(),
        defaults: crate::config_cmd::DefaultsArg::default(),
    }
}

fn cfg_empty() -> UserConfig {
    UserConfig::default()
}

fn cfg_top_level_remote(prefix: &str) -> UserConfig {
    let tl = AccountConfig {
        repo_default: Some("remote".into()),
        repo_category: HashMap::from([("remote".into(), prefix.into())]),
    };
    UserConfig {
        default_account: None,
        default_debug: None,
        default_local_remotes: None,
        config_current_scope: None,
        config_default_scope: None,
        config_merge_scope: None,
        config_show_scope: None,
        config_defaults: None,
        config_check_scope: None,
        top_level_repo: Some(tl),
        accounts: HashMap::new(),
        bot_session_items: None,
        bot_session_result_lines: None,
        bot_session_col_width: None,
    }
}

fn cfg_top_level_local(parent: &str) -> UserConfig {
    let tl = AccountConfig {
        repo_default: Some("local".into()),
        repo_category: HashMap::from([("local".into(), parent.into())]),
    };
    UserConfig {
        default_account: None,
        default_debug: None,
        default_local_remotes: None,
        config_current_scope: None,
        config_default_scope: None,
        config_merge_scope: None,
        config_show_scope: None,
        config_defaults: None,
        config_check_scope: None,
        top_level_repo: Some(tl),
        accounts: HashMap::new(),
        bot_session_items: None,
        bot_session_result_lines: None,
        bot_session_col_width: None,
    }
}

fn cfg_two_accounts() -> UserConfig {
    let home = AccountConfig {
        repo_default: Some("remote".into()),
        repo_category: HashMap::from([
            ("remote".into(), "git@github.com:winksaville".into()),
            ("local".into(), "/tmp/home-fixtures".into()),
        ]),
    };
    let work = AccountConfig {
        repo_default: Some("remote".into()),
        repo_category: HashMap::from([
            ("remote".into(), "git@github.com:anthropic".into()),
            ("local".into(), "/work/fixtures".into()),
        ]),
    };
    UserConfig {
        default_account: Some("home".into()),
        default_debug: None,
        default_local_remotes: None,
        config_current_scope: None,
        config_default_scope: None,
        config_merge_scope: None,
        config_show_scope: None,
        config_defaults: None,
        config_check_scope: None,
        top_level_repo: None,
        accounts: HashMap::from([("home".into(), home), ("work".into(), work)]),
        bot_session_items: None,
        bot_session_result_lines: None,
        bot_session_col_width: None,
    }
}

// ---------- the target's state ----------

/// A scratch directory for one state test, removed on drop.
struct StateDir(PathBuf);

impl StateDir {
    fn new(tag: &str) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "vcx1-init-state-{tag}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::SystemTime::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0) // OK: test-only uniqueness suffix, and 0 fallback is harmless
        ));
        std::fs::create_dir_all(&dir).expect("create state dir");
        Self(dir)
    }

    fn config(&self, body: &str) {
        let fenced = format!("```toml\n{body}```\n");
        std::fs::write(self.0.join(crate::config_md::VC_CONFIG_MD), fenced).expect("write config");
    }
}

impl Drop for StateDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn state_reads_each_shape() {
    use super::adopt::{TargetState, detect_target_state};

    let d = StateDir::new("shapes");
    assert_eq!(
        detect_target_state(&d.0.join("missing")).unwrap(),
        TargetState::Absent
    );
    std::fs::write(d.0.join("notes.txt"), "work\n").unwrap();
    assert_eq!(detect_target_state(&d.0).unwrap(), TargetState::PlainDir);

    std::fs::create_dir(d.0.join(".git")).unwrap();
    assert_eq!(detect_target_state(&d.0).unwrap(), TargetState::Por);

    d.config("[repos]\nwork-dir = \".\"\n");
    assert_eq!(detect_target_state(&d.0).unwrap(), TargetState::SingleRepo);

    d.config("[repos]\nwork-dir = \".\"\nagent-dir = \".agent-session\"\n");
    assert_eq!(detect_target_state(&d.0).unwrap(), TargetState::Dual);

    // A dual workspace's agent repo declares itself as `.`, and is
    // dual too.
    d.config("[repos]\nwork-dir = \"..\"\nagent-dir = \".\"\n");
    assert_eq!(detect_target_state(&d.0).unwrap(), TargetState::Dual);
}

#[test]
fn state_refuses_what_no_state_describes() {
    use super::adopt::detect_target_state;

    let d = StateDir::new("refusals");
    let file = d.0.join("a-file");
    std::fs::write(&file, "x").unwrap();
    let err = detect_target_state(&file).unwrap_err().to_string();
    assert!(err.contains("not a directory"), "{err}");

    // A config with no repo beside it.
    d.config("[repos]\nwork-dir = \".\"\n");
    let err = detect_target_state(&d.0).unwrap_err().to_string();
    assert!(err.contains("no repo"), "{err}");

    // A repo whose config has no work side.
    std::fs::create_dir(d.0.join(".jj")).unwrap();
    d.config("[xtask]\ndir = \"x\"\n");
    let err = detect_target_state(&d.0).unwrap_err().to_string();
    assert!(err.contains("repos.work-dir"), "{err}");
}

#[test]
fn an_existing_target_needs_adopt() {
    use super::adopt::TargetState;
    let dir = Path::new("/x/proj");

    check_target_state(dir, &TargetState::Absent, false).expect("fresh create");
    let err = check_target_state(dir, &TargetState::Absent, true)
        .unwrap_err()
        .to_string();
    assert!(err.contains("does not exist"), "{err}");

    for state in [
        TargetState::PlainDir,
        TargetState::Por,
        TargetState::SingleRepo,
    ] {
        let err = check_target_state(dir, &state, false)
            .unwrap_err()
            .to_string();
        assert!(err.contains("pass --adopt"), "{err}");
        assert!(err.contains(state.describe()), "{err}");
    }
    for adopting in [false, true] {
        let err = check_target_state(dir, &TargetState::Dual, adopting)
            .unwrap_err()
            .to_string();
        assert!(err.contains("nothing to adopt"), "{err}");
    }
}

#[test]
fn adopt_is_meaningless_with_por() {
    let mut args = args_for("git@github.com:winksaville/tf1");
    args.por.scope = Some(crate::options_flags::scope::RepoScope::Por);
    args.adopt = true;
    let err = plan_init(&InitParams::from(&args), &cfg_empty())
        .expect_err("refused")
        .to_string();
    assert!(err.contains("--adopt"), "{err}");
}

// ---------- adopting a plain directory ----------

/// Adopt a plain directory under `base/work`, with local bares under
/// `base`, and no symlink.
fn adopt_plain(base: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let mut args = args_for(&base.join("work").to_string_lossy());
    args.repo.value = Some(RepoSelector {
        category: "local".into(),
        value: Some(base.to_string_lossy().into_owned()),
    });
    args.provision.dry_run.value = false;
    args.adopt = true;
    let mut params = InitParams::from(&args);
    params.create_symlink = false;
    init(&crate::test_helpers::test_ctx(), &params)
}

/// A plain directory's content, large files included, is the work
/// repo's first commit, its `.gitignore` is kept and given the agent
/// line, and the agent repo grows beside it, both published.
#[test]
fn adopt_plain_directory_commits_its_content() {
    use crate::test_helpers::jj_ok_at;

    let base = crate::test_helpers::unique_base("adopt-plain");
    let work = base.join("work");
    std::fs::create_dir_all(work.join("pins")).unwrap();
    std::fs::write(work.join("notes.txt"), "a record\n").unwrap();
    // Over jj's 1MiB new-file limit, which a plain snapshot skips.
    std::fs::write(
        work.join("pins").join("big.jsonl"),
        vec![b'x'; 2 * 1024 * 1024],
    )
    .unwrap();
    std::fs::write(work.join(".gitignore"), "*.log").unwrap();
    std::fs::write(work.join("run.log"), "noise\n").unwrap();
    std::fs::write(work.join("TODO.md"), "# Its own\n").unwrap();

    adopt_plain(&base).expect("adopt a plain directory");

    let files = jj_ok_at(&work, &["file", "list", "-r", "@-"]);
    for tracked in [
        ".gitignore",
        ".vc-config.md",
        "notes.txt",
        "pins/big.jsonl",
        "TODO.md",
        "zTOC.md",
    ] {
        assert!(
            files.lines().any(|l| l == tracked),
            "{tracked} tracked: {files}"
        );
    }
    assert!(
        !files.lines().any(|l| l == "run.log"),
        "ignored stays out: {files}"
    );
    assert!(
        !files.lines().any(|l| l.starts_with(".agent-session")),
        "the agent repo is not in the work repo: {files}"
    );

    let gitignore = std::fs::read_to_string(work.join(".gitignore")).unwrap();
    assert_eq!(
        gitignore, "*.log\n/.agent-session\n/.claude/settings.local.json\n",
        "kept, and given the lines"
    );
    assert_eq!(
        std::fs::read_to_string(work.join("TODO.md")).unwrap(),
        "# Its own\n",
        "a record file there is kept"
    );
    assert_eq!(
        std::fs::read_to_string(work.join("zTOC.md")).unwrap(),
        crate::cycle::record::LADDER_SKELETON,
        "the missing one is the skeleton"
    );

    let agent = work.join(".agent-session");
    assert!(agent.join(".jj").exists(), "agent repo created");
    assert!(base.join("remote-work.git").exists());
    assert!(base.join("remote-work.agent-session.git").exists());
    assert_eq!(
        crate::common::configured_agent_repo(&work)
            .unwrap()
            .as_deref(),
        Some("remote-work.agent-session")
    );
    // Cross-linked like a fresh init's.
    let desc = crate::test_helpers::description(&work, "@-");
    assert!(desc.contains("ochid: "), "{desc}");

    let _ = std::fs::remove_dir_all(&base);
}

/// An adopted `.gitignore` that already names the agent directory and
/// the settings file is left as it is.
#[test]
fn adopt_keeps_a_gitignore_that_has_the_lines() {
    let base = crate::test_helpers::unique_base("adopt-gitignore");
    let work = base.join("work");
    std::fs::create_dir_all(&work).unwrap();
    let content = "/.agent-session\n/target\n/.claude/settings.local.json\n";
    std::fs::write(work.join(".gitignore"), content).unwrap();
    adopt_plain(&base).expect("adopt");
    assert_eq!(
        std::fs::read_to_string(work.join(".gitignore")).unwrap(),
        content
    );
    let _ = std::fs::remove_dir_all(&base);
}

/// An adopted `.gitignore` that names the agent directory alone is
/// given the settings file's line, and only that.
#[test]
fn adopt_adds_only_the_missing_gitignore_line() {
    let base = crate::test_helpers::unique_base("adopt-gitignore-partial");
    let work = base.join("work");
    std::fs::create_dir_all(&work).unwrap();
    std::fs::write(work.join(".gitignore"), "/.agent-session\n/target").unwrap();
    adopt_plain(&base).expect("adopt");
    assert_eq!(
        std::fs::read_to_string(work.join(".gitignore")).unwrap(),
        "/.agent-session\n/target\n/.claude/settings.local.json\n"
    );
    let _ = std::fs::remove_dir_all(&base);
}

/// A plain directory already holding the agent directory is refused
/// before anything is written.
#[test]
fn adopt_refuses_an_existing_agent_directory() {
    let base = crate::test_helpers::unique_base("adopt-agent-exists");
    let work = base.join("work");
    std::fs::create_dir_all(work.join(".agent-session")).unwrap();
    let err = adopt_plain(&base).expect_err("refused").to_string();
    assert!(err.contains("--agent-dir"), "{err}");
    assert!(!work.join(".jj").exists(), "nothing written");
    let _ = std::fs::remove_dir_all(&base);
}

// ---------- a directory a Claude Code session was started in ----------

/// A directory holding `.claude/` alone is adopted without `--adopt`,
/// nothing of `.claude/` is in the first commit, and it is still
/// there, ignored.
#[test]
fn a_claude_only_directory_is_adopted_and_its_claude_ignored() {
    use crate::test_helpers::jj_ok_at;

    let base = crate::test_helpers::unique_base("init-claude-only");
    let work = base.join("work");
    std::fs::create_dir_all(work.join(".claude/.cc-writes")).unwrap();
    std::fs::write(work.join(".claude/.cc-writes/a"), "a session's\n").unwrap();
    std::fs::write(work.join(".claude/settings.json"), "{}\n").unwrap();

    init_from(&base, super::set::SetOptions::default(), false)
        .expect("a .claude-only directory needs no --adopt");

    let files = jj_ok_at(&work, &["file", "list", "-r", "@-"]);
    assert!(
        !files.lines().any(|l| l.starts_with(".claude")),
        "nothing of .claude/ is committed: {files}"
    );
    assert!(files.lines().any(|l| l == ".vc-config.md"), "{files}");
    assert!(work.join(".claude/.cc-writes/a").exists(), "and it is kept");
    let gitignore = std::fs::read_to_string(work.join(".gitignore")).unwrap();
    assert!(gitignore.lines().any(|l| l == "/.claude"), "{gitignore}");
    assert!(
        jj_ok_at(&work, &["diff", "--summary"]).trim().is_empty(),
        "nothing left in @"
    );
    assert!(work.join(".agent-session/.jj").exists(), "a dual workspace");
    let _ = std::fs::remove_dir_all(&base);
}

/// A directory holding `.claude/` and anything else still needs
/// `--adopt`, and adopted, its content is committed and its
/// `.claude/` is not.
#[test]
fn a_directory_with_claude_and_more_needs_adopt_and_keeps_claude_out() {
    use crate::test_helpers::jj_ok_at;

    let base = crate::test_helpers::unique_base("init-claude-and-more");
    let work = base.join("work");
    std::fs::create_dir_all(work.join(".claude")).unwrap();
    std::fs::write(work.join(".claude/settings.json"), "{}\n").unwrap();
    std::fs::write(work.join("notes.txt"), "a record\n").unwrap();

    let err = init_from(&base, super::set::SetOptions::default(), false)
        .expect_err("refused")
        .to_string();
    assert!(err.contains("pass --adopt"), "{err}");
    assert!(!work.join(".jj").exists(), "nothing made");

    init_from(&base, super::set::SetOptions::default(), true).expect("adopted");
    let files = jj_ok_at(&work, &["file", "list", "-r", "@-"]);
    assert!(files.lines().any(|l| l == "notes.txt"), "{files}");
    assert!(
        !files.lines().any(|l| l.starts_with(".claude")),
        "nothing of .claude/ is committed: {files}"
    );
    let _ = std::fs::remove_dir_all(&base);
}

/// What holds `.claude/` alone: a directory with that one entry, not
/// an empty one, one with more, or one where `.claude` is a file. A
/// directory with no `.claude/` gets no line for it.
#[test]
fn only_a_claude_directory_alone_is_taken_as_empty() {
    use super::adopt::{holds_claude, holds_only_claude};

    let base = crate::test_helpers::unique_base("init-holds-claude");
    let dir = |name: &str| {
        let d = base.join(name);
        std::fs::create_dir_all(&d).unwrap();
        d
    };
    let empty = dir("empty");
    assert!(!holds_claude(&empty) && !holds_only_claude(&empty));

    let only = dir("only");
    std::fs::create_dir_all(only.join(".claude")).unwrap();
    assert!(holds_claude(&only) && holds_only_claude(&only));

    let more = dir("more");
    std::fs::create_dir_all(more.join(".claude")).unwrap();
    std::fs::write(more.join("a.txt"), "a\n").unwrap();
    assert!(holds_claude(&more) && !holds_only_claude(&more));

    let file = dir("file");
    std::fs::write(file.join(".claude"), "not a directory\n").unwrap();
    assert!(!holds_claude(&file) && !holds_only_claude(&file));
    assert!(!holds_only_claude(&base.join("absent")));

    // A fresh workspace, with no `.claude/`, is not given the line.
    let fresh = crate::test_helpers::unique_base("init-no-claude");
    init_from(&fresh, super::set::SetOptions::default(), false).expect("fresh");
    let gitignore = std::fs::read_to_string(fresh.join("work/.gitignore")).unwrap();
    assert!(!gitignore.lines().any(|l| l == "/.claude"), "{gitignore}");
    let _ = std::fs::remove_dir_all(&base);
    let _ = std::fs::remove_dir_all(&fresh);
}

// ---------- the steps, numbered as they run ----------

/// A dual plan runs ten steps in order, the symlink last, and drops
/// the symlink when it is turned off rather than printing it skipped.
#[test]
fn steps_dual_run_in_order() {
    use super::steps::{Step, Steps};
    let args = args_for("git@github.com:winksaville/tf1");
    let params = InitParams::from(&args);
    let plan = plan_init(&params, &cfg_empty()).unwrap();
    let all = Steps::new(&plan, &params, None, "--public", true);
    assert_eq!(
        all.steps(),
        vec![
            Step::PrepareWork,
            Step::ConfigWork,
            Step::CommitWork,
            Step::PrepareAgent,
            Step::ConfigAgent,
            Step::CommitAgent,
            Step::CrossLink,
            Step::PublishAgent,
            Step::PublishWork,
            Step::Symlink,
        ]
    );
    let no_symlink = Steps::new(&plan, &params, None, "--public", false);
    assert_eq!(no_symlink.steps().len(), 9);
    assert!(!no_symlink.steps().contains(&Step::Symlink));
}

/// A single-repo plan runs four steps, with no gaps where the agent
/// side's would be.
#[test]
fn steps_por_have_no_gaps() {
    use super::steps::{Step, Steps};
    let mut args = args_for("git@github.com:winksaville/tf1");
    args.por.scope = Some(crate::options_flags::scope::RepoScope::Por);
    let params = InitParams::from(&args);
    let plan = plan_init(&params, &cfg_empty()).unwrap();
    assert_eq!(
        Steps::new(&plan, &params, None, "--public", true).steps(),
        vec![
            Step::PrepareWork,
            Step::ConfigWork,
            Step::CommitWork,
            Step::PublishWork,
        ]
    );
}

// ---------- a file set, by --from ----------

/// A set under `base/set`: two verbatim files, one a directory deep,
/// a starter and an optional one read from templates naming `{name}`,
/// a starter of a name `init` writes, and its manifest.
fn a_set(base: &Path) -> PathBuf {
    let set = base.join("set");
    for (file, text) in [
        ("AGENTS.md", "the rules\n"),
        ("agent-data/jj.md", "jj\n"),
        ("agent-data/deep/er.md", "deeper\n"),
        ("skel/CONTRIBUTING.md", "# Contributing to {name}\n"),
        ("skel/TODO.md", "# The set's Todo\n"),
        ("custom.md", "the set's own {name}\n"),
        (
            "file-set.toml",
            r#"
gitignore = ["/scratch", "/custom.md"]
[[file]]
path = "AGENTS.md"
kind = "verbatim"
[[file]]
path = "agent-data/"
kind = "verbatim"
[[file]]
path = "CONTRIBUTING.md"
kind = "starter"
from = "skel/CONTRIBUTING.md"
[[file]]
path = "TODO.md"
kind = "starter"
from = "skel/TODO.md"
[[file]]
path = "custom.md"
kind = "optional"
"#,
        ),
    ] {
        let path = set.join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    set
}

/// Init `base/work` from the set `opts` names, with local bares under
/// `base`, and no symlink.
fn init_from(
    base: &Path,
    opts: super::set::SetOptions,
    adopt: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut args = args_for(&base.join("work").to_string_lossy());
    args.repo.value = Some(RepoSelector {
        category: "local".into(),
        value: Some(base.to_string_lossy().into_owned()),
    });
    args.provision.dry_run.value = false;
    args.adopt = adopt;
    args.set = opts;
    let mut params = InitParams::from(&args);
    params.create_symlink = false;
    init(&crate::test_helpers::test_ctx(), &params)
}

/// `--from` alone names a set.
fn from(set: &Path) -> super::set::SetOptions {
    super::set::SetOptions {
        from: Some(set.to_path_buf()),
        ..Default::default()
    }
}

/// A new workspace made from a set holds its verbatim files as they
/// are, a directory's at every depth, its starters with the name
/// filled, `init`'s own `TODO.md` and not the set's, and no optional
/// file, all in the first commit.
#[test]
fn from_copies_the_set_into_the_first_commit() {
    use crate::test_helpers::jj_ok_at;

    let base = crate::test_helpers::unique_base("init-from");
    let set = a_set(&base);
    init_from(&base, from(&set), false).expect("init --from");

    let work = base.join("work");
    let read = |file: &str| std::fs::read_to_string(work.join(file)).unwrap();
    assert_eq!(read("AGENTS.md"), "the rules\n");
    assert_eq!(read("agent-data/jj.md"), "jj\n");
    assert_eq!(read("agent-data/deep/er.md"), "deeper\n");
    assert_eq!(read("CONTRIBUTING.md"), "# Contributing to work\n");
    assert_eq!(
        read("TODO.md"),
        crate::cycle::record::TODO_SKELETON,
        "the record file is init's own"
    );
    assert!(!work.join("custom.md").exists(), "optional, and not asked");
    assert!(!work.join("skel").exists(), "a template is not copied");
    assert!(!work.join("file-set.toml").exists(), "nor the manifest");

    let files = jj_ok_at(&work, &["file", "list", "-r", "@-"]);
    for tracked in [
        "AGENTS.md",
        "agent-data/jj.md",
        "agent-data/deep/er.md",
        "CONTRIBUTING.md",
        "TODO.md",
        "zTOC.md",
    ] {
        assert!(
            files.lines().any(|l| l == tracked),
            "{tracked} tracked: {files}"
        );
    }
    assert!(
        jj_ok_at(&work, &["diff", "--summary"]).trim().is_empty(),
        "nothing left in @"
    );
    let _ = std::fs::remove_dir_all(&base);
}

/// Over a directory with files of its own, a verbatim file is
/// replaced and a starter kept, and `--custom` writes the optional
/// file, its name filled.
#[test]
fn from_replaces_verbatim_and_keeps_a_starter() {
    let base = crate::test_helpers::unique_base("init-from-adopt");
    let set = a_set(&base);
    let work = base.join("work");
    std::fs::create_dir_all(&work).unwrap();
    std::fs::write(work.join("AGENTS.md"), "old rules\n").unwrap();
    std::fs::write(work.join("CONTRIBUTING.md"), "# Ours\n").unwrap();

    let opts = super::set::SetOptions {
        custom: true,
        ..from(&set)
    };
    init_from(&base, opts, true).expect("init --adopt --from --custom");

    let read = |file: &str| std::fs::read_to_string(work.join(file)).unwrap();
    assert_eq!(read("AGENTS.md"), "the rules\n", "verbatim, replaced");
    assert_eq!(read("CONTRIBUTING.md"), "# Ours\n", "a starter, kept");
    assert_eq!(
        read("custom.md"),
        "the set's own {name}\n",
        "the source's own, as it is"
    );
    let files = crate::test_helpers::jj_ok_at(&work, &["file", "list", "-r", "@-"]);
    assert!(
        !files.lines().any(|l| l == "custom.md"),
        "custom.md is ignored, so it is not committed: {files}"
    );
    assert!(
        read(".gitignore").ends_with("/.claude/settings.local.json\n/scratch\n/custom.md\n"),
        "the set's lines follow init's own: {}",
        read(".gitignore")
    );
    let _ = std::fs::remove_dir_all(&base);
}

/// `--file-set` copies the set by another list.
#[test]
fn from_takes_another_manifest() {
    let base = crate::test_helpers::unique_base("init-from-file-set");
    let set = a_set(&base);
    let list = base.join("only-the-rules.toml");
    std::fs::write(
        &list,
        "[[file]]\npath = \"AGENTS.md\"\nkind = \"verbatim\"\n",
    )
    .unwrap();
    let opts = super::set::SetOptions {
        file_set: Some(list),
        ..from(&set)
    };
    init_from(&base, opts, false).expect("init --from --file-set");
    let work = base.join("work");
    assert!(work.join("AGENTS.md").exists());
    assert!(!work.join("agent-data").exists());
    assert!(!work.join("CONTRIBUTING.md").exists());
    let _ = std::fs::remove_dir_all(&base);
}

/// A set that cannot be copied is refused in the preflight, with
/// nothing made: no directory, no manifest, an entry with no file,
/// and the target as its own source.
#[test]
fn from_refuses_a_set_it_cannot_copy_before_anything_is_made() {
    let base = crate::test_helpers::unique_base("init-from-refused");
    let set = a_set(&base);
    let work = base.join("work");
    let refused = |opts: super::set::SetOptions, adopt: bool| -> String {
        let err = init_from(&base, opts, adopt)
            .expect_err("refused")
            .to_string();
        assert!(!work.join(".jj").exists(), "nothing made: {err}");
        assert!(
            !base.join("remote-work.git").exists(),
            "nothing made: {err}"
        );
        err
    };

    let err = refused(from(&base.join("no-such-set")), false);
    assert!(err.contains("--from: the set's directory"), "{err}");

    let bare = base.join("bare");
    std::fs::create_dir_all(&bare).unwrap();
    let err = refused(from(&bare), false);
    assert!(err.contains("file-set.toml"), "{err}");

    std::fs::remove_file(set.join("skel/CONTRIBUTING.md")).unwrap();
    let err = refused(from(&set), false);
    assert!(
        err.contains("lists 'CONTRIBUTING.md', read from 'skel/CONTRIBUTING.md'"),
        "{err}"
    );
    assert!(!work.exists(), "nothing made");

    std::fs::create_dir_all(&work).unwrap();
    let err = refused(from(&work), true);
    assert!(err.contains("is the target itself"), "{err}");
    let _ = std::fs::remove_dir_all(&base);
}

/// The set's step runs after the work repo's config and before its
/// commit, titled with the set and its manifest, and `--file-set` and
/// `--custom` mean nothing without `--from`.
#[test]
fn from_is_a_step_and_its_flags_need_it() {
    use super::steps::{Step, Steps};

    let base = crate::test_helpers::unique_base("init-from-step");
    let set = a_set(&base);
    let args = args_for("git@github.com:winksaville/tf1");
    let params = InitParams::from(&args);
    let plan = plan_init(&params, &cfg_empty()).unwrap();
    let set_plan = super::set::SetPlan::new(&from(&set), &plan.project_dir)
        .unwrap()
        .unwrap();
    let steps = Steps::new(&plan, &params, Some(&set_plan), "--public", false).steps();
    assert_eq!(
        steps[..4],
        [
            Step::PrepareWork,
            Step::ConfigWork,
            Step::CopySet,
            Step::CommitWork
        ]
    );
    let title = set_plan.title();
    assert!(title.contains("file-set.toml"), "{title}");
    assert!(!title.contains("optional"), "{title}");
    assert_eq!(
        set_plan.files().unwrap(),
        [
            "verbatim  AGENTS.md",
            "verbatim  agent-data/deep/er.md",
            "verbatim  agent-data/jj.md",
            "starter   CONTRIBUTING.md  (from skel/CONTRIBUTING.md)",
            "starter   TODO.md  (from skel/TODO.md)",
        ],
        "the dry run's list, the optional file left out"
    );
    assert_eq!(set_plan.gitignore(), ["/scratch", "/custom.md"]);
    let _ = std::fs::remove_dir_all(&base);

    for flag in [
        &["--custom"][..],
        &["-c"][..],
        &["--file-set", "x.toml"][..],
    ] {
        let argv = [&["vc", "init", "tf1"][..], flag].concat();
        let Err(err) = Cli::try_parse_from(argv) else {
            panic!("{flag:?} is refused without --from");
        };
        let err = err.to_string();
        assert!(err.contains("--from"), "{err}");
    }
    let args = parse(&["vc", "init", "tf1", "--from", "../set", "--custom"]);
    assert_eq!(args.set.from, Some(PathBuf::from("../set")));
    assert!(args.set.custom);
    let args = parse(&["vc", "init", "tf1", "--from", "../set", "-c"]);
    assert!(args.set.custom, "-c is --custom, as agent-files spells it");
}

// ---------- adopting a repo ----------

/// Adopt the repo at `work`, with no `--repo`, and no symlink.
fn adopt_repo(work: &Path, repo: Option<RepoSelector>) -> Result<(), Box<dyn std::error::Error>> {
    let mut args = args_for(&work.to_string_lossy());
    args.repo.value = repo;
    args.provision.dry_run.value = false;
    args.adopt = true;
    let mut params = InitParams::from(&args);
    params.create_symlink = false;
    init(&crate::test_helpers::test_ctx(), &params)
}

/// A repo with an origin keeps its history, gains one commit that
/// carries the config, and is not pushed, while the agent repo is
/// created beside the origin and published.
#[test]
fn adopt_repo_with_origin_keeps_history_and_pushes_nothing() {
    use crate::test_helpers::{FixturePor, chid, description, jj_ok};

    let fx = FixturePor::new_with_config("adopt-por-origin", Some("none".into()));
    let first = chid(&fx.work, "@-");
    let origin_main = jj_ok(
        &fx.work,
        &["log", "--no-graph", "-r", "main@origin", "-T", "commit_id"],
    );

    adopt_repo(&fx.work, None).expect("adopt a repo with an origin");

    let desc = description(&fx.work, "@-");
    assert!(desc.starts_with(ADOPT_TITLE), "{desc}");
    assert!(desc.contains("ochid: "), "{desc}");
    assert_eq!(
        chid(&fx.work, "@--"),
        first,
        "history kept under the adopt commit"
    );
    assert_eq!(
        jj_ok(
            &fx.work,
            &["log", "--no-graph", "-r", "main@origin", "-T", "commit_id"]
        ),
        origin_main,
        "the work side pushed nothing"
    );

    // The agent repo's remote is derived beside the origin.
    let agent_bare = fx.base.join("remote.agent-session.git");
    assert!(agent_bare.exists(), "agent bare created beside the origin");
    assert_eq!(
        crate::common::configured_agent_repo(&fx.work)
            .unwrap()
            .as_deref(),
        Some("remote.agent-session")
    );
    let agent = fx.work.join(".agent-session");
    let agent_desc = description(&agent, "@-");
    assert!(
        agent_desc.contains(&format!("ochid: {}", chid(&fx.work, "@-"))),
        "{agent_desc}"
    );
}

/// A repo with no origin gets its remotes from `--repo`, as a fresh
/// init does, and its work side is pushed.
#[test]
fn adopt_repo_without_origin_publishes_both() {
    use crate::test_helpers::jj_ok;

    let base = crate::test_helpers::unique_base("adopt-por-no-origin");
    let work = base.join("work");
    std::fs::create_dir_all(&work).unwrap();
    crate::jj::git_init_colocated(&work).unwrap();
    std::fs::write(work.join("a.txt"), "a\n").unwrap();
    jj_ok(&work, &["commit", "-m", "first"]);

    adopt_repo(
        &work,
        Some(RepoSelector {
            category: "local".into(),
            value: Some(base.to_string_lossy().into_owned()),
        }),
    )
    .expect("adopt a repo with no origin");

    assert!(base.join("remote-work.git").exists());
    assert!(base.join("remote-work.agent-session.git").exists());
    assert_eq!(
        crate::test_helpers::description(&work, "@--").trim(),
        "first",
        "history kept"
    );
    let _ = std::fs::remove_dir_all(&base);
}

/// Changes in `@`, in a colocated repo or a git-only one, and
/// `--repo` against an origin are refused before anything is written,
/// a git-only repo's colocation taken back.
#[test]
fn adopt_repo_refusals() {
    use crate::test_helpers::FixturePor;

    let fx = FixturePor::new_with_config("adopt-por-refuse", Some("none".into()));
    let err = adopt_repo(
        &fx.work,
        Some(RepoSelector {
            category: "local".into(),
            value: Some(fx.base.to_string_lossy().into_owned()),
        }),
    )
    .expect_err("--repo against an origin")
    .to_string();
    assert!(err.contains("--repo is meaningless"), "{err}");

    std::fs::write(fx.work.join("wip.txt"), "wip\n").unwrap();
    let err = adopt_repo(&fx.work, None).expect_err("dirty").to_string();
    assert!(err.contains("has changes in @"), "{err}");
    assert!(!fx.work.join(".agent-session").exists(), "nothing written");

    let base = crate::test_helpers::unique_base("adopt-git-only-dirty");
    let work = base.join("work");
    git_only_with_history(&work);
    std::fs::write(work.join("wip.txt"), "wip\n").unwrap();
    let err = adopt_repo(
        &work,
        Some(RepoSelector {
            category: "local".into(),
            value: Some(base.to_string_lossy().into_owned()),
        }),
    )
    .expect_err("dirty git-only")
    .to_string();
    assert!(err.contains("has changes in @"), "{err}");
    assert!(!work.join(".jj").exists(), "the colocation taken back");
    assert!(!work.join(".agent-session").exists(), "nothing written");
    let _ = std::fs::remove_dir_all(&base);
}

/// A git repo with one commit, `first`, and no jj: made colocated,
/// and its `.jj` then removed, git's HEAD left on `first`.
fn git_only_with_history(work: &Path) {
    use crate::test_helpers::jj_ok;

    std::fs::create_dir_all(work).unwrap();
    crate::jj::git_init_colocated(work).unwrap();
    std::fs::write(work.join("a.txt"), "a\n").unwrap();
    jj_ok(work, &["commit", "-m", "first"]);
    std::fs::remove_dir_all(work.join(".jj")).unwrap();
}

/// A git repo with no commit and no jj, as `cargo init` leaves one.
fn git_only_unborn(work: &Path) {
    use gix::sec::trust::DefaultForLevel;

    std::fs::create_dir_all(work).unwrap();
    let open_opts = gix::open::Options::default_for_level(gix::sec::Trust::Full)
        .config_overrides(["init.defaultBranch=main"]);
    gix::ThreadSafeRepository::init_opts(
        work,
        gix::create::Kind::WithWorktree,
        gix::create::Options::default(),
        open_opts,
    )
    .unwrap();
}

/// Adopt the repo at `work` as a test repo, its remotes in `remotes`,
/// `upstream` the `--upstream` name, and no symlink.
fn adopt_test_repo(
    work: &Path,
    remotes: &Path,
    upstream: Option<&str>,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut args = args_for(&work.to_string_lossy());
    args.local_remotes = Some(Some(remotes.to_string_lossy().into_owned()));
    args.provision.dry_run.value = false;
    args.adopt = true;
    args.upstream = upstream.map(String::from);
    let mut params = InitParams::from(&args);
    params.create_symlink = false;
    init(&crate::test_helpers::test_ctx(), &params)
}

/// A git repo with no commit, as `cargo init` leaves one, is colocated
/// and adopted as a test repo: its content is the adopt commit's, and
/// both repos are published to REMOTES alone.
#[test]
fn a_test_repo_adopts_a_git_repo_with_no_commit() {
    use crate::test_helpers::{description, jj_ok_at};

    let base = crate::test_helpers::unique_base("adopt-unborn");
    let work = base.join("t1");
    let remotes = base.join("remotes");
    git_only_unborn(&work);
    std::fs::write(work.join("Cargo.toml"), "[package]\nname = \"t1\"\n").unwrap();

    adopt_test_repo(&work, &remotes, None).expect("adopt a git repo with no commit");

    assert!(work.join(".jj").exists(), "colocated");
    let desc = description(&work, "@-");
    assert!(desc.starts_with(ADOPT_TITLE), "{desc}");
    let files = jj_ok_at(&work, &["file", "list", "-r", "@-"]);
    assert!(files.contains("Cargo.toml"), "{files}");
    assert!(remotes.join("t1.git").exists());
    assert!(remotes.join("t1.agent-session.git").exists());
    let origin = crate::jj::remote_url(&work, "origin").unwrap().unwrap();
    assert_eq!(origin, remotes.join("t1.git").to_string_lossy());
    let _ = std::fs::remove_dir_all(&base);
}

/// An adopted repo's origin is replaced by REMOTES, its history pushed
/// there and the old origin given nothing, and the old origin is
/// removed, or kept by `--upstream`.
#[test]
fn a_test_repo_replaces_an_adopted_origin() {
    use crate::test_helpers::{FixturePor, chid};

    for upstream in [None, Some("upstream")] {
        let fx = FixturePor::new_with_config("adopt-test-origin", Some("none".into()));
        let first = chid(&fx.work, "@-");
        let old_url = crate::jj::remote_url(&fx.work, "origin").unwrap().unwrap();
        let old_heads = crate::jj::git_ls_remote_heads(&fx.work, &old_url).unwrap();
        let remotes = fx.base.join("remotes");

        adopt_test_repo(&fx.work, &remotes, upstream).expect("adopt a repo with an origin");

        let new_url = remotes.join("work.git").to_string_lossy().into_owned();
        assert_eq!(
            crate::jj::remote_url(&fx.work, "origin").unwrap(),
            Some(new_url.clone())
        );
        assert_eq!(
            crate::jj::remote_url(&fx.work, "upstream").unwrap(),
            upstream.map(|_| old_url.clone()),
            "{upstream:?}"
        );
        assert_eq!(chid(&fx.work, "@--"), first, "history kept");
        let new_heads = crate::jj::git_ls_remote_heads(&fx.work, &new_url).unwrap();
        assert!(new_heads.contains_key("main"), "{new_heads:?}");
        assert_eq!(
            crate::jj::git_ls_remote_heads(&fx.work, &old_url).unwrap(),
            old_heads,
            "the old origin given nothing"
        );
        assert!(remotes.join("work.agent-session.git").exists());
        let _ = std::fs::remove_dir_all(&fx.base);
    }
}

/// `--upstream` naming a remote the repo has is refused before
/// anything is written, and so is an agent remote, on a host init
/// does not create on, that does not exist.
#[test]
fn adopt_refuses_a_taken_upstream_and_a_missing_agent_remote() {
    use crate::test_helpers::FixturePor;

    let fx = FixturePor::new_with_config("adopt-upstream-taken", Some("none".into()));
    crate::jj::git_remote_add(&fx.work, "upstream", "/elsewhere.git").unwrap();
    let remotes = fx.base.join("remotes");
    let err = adopt_test_repo(&fx.work, &remotes, Some("upstream"))
        .expect_err("taken")
        .to_string();
    assert!(err.contains("already"), "{err}");
    assert!(!fx.work.join(".agent-session").exists(), "nothing written");
    assert!(!remotes.exists(), "no remotes made");
    let _ = std::fs::remove_dir_all(&fx.base);

    let fx = FixturePor::new_with_config("adopt-agent-missing", Some("none".into()));
    let missing = format!("file://{}/missing/work.git", fx.base.display());
    crate::jj::git_remote_remove(&fx.work, "origin").unwrap();
    crate::jj::git_remote_add(&fx.work, "origin", &missing).unwrap();
    let err = adopt_repo(&fx.work, None)
        .expect_err("missing agent remote")
        .to_string();
    assert!(err.contains("does not exist or cannot be reached"), "{err}");
    assert!(!fx.work.join(".agent-session").exists(), "nothing written");
    let _ = std::fs::remove_dir_all(&fx.base);
}

/// `--upstream` takes a name or none, and needs `--local-remotes` and
/// `--adopt` beside it.
#[test]
fn upstream_needs_a_test_repo_and_adopt() {
    let parse = |extra: &[&str]| {
        let mut argv = vec!["vc", "init", "./t1"];
        argv.extend_from_slice(extra);
        Cli::try_parse_from(argv)
    };
    let both = ["--local-remotes", "./remotes", "--adopt"];
    let cli = parse(&[&both[..], &["--upstream"]].concat()).unwrap();
    let Some(Commands::Init(args)) = cli.command else {
        panic!("expected init");
    };
    assert_eq!(args.upstream.as_deref(), Some("upstream"));
    let cli = parse(&[&both[..], &["--upstream", "github"]].concat()).unwrap();
    let Some(Commands::Init(args)) = cli.command else {
        panic!("expected init");
    };
    assert_eq!(args.upstream.as_deref(), Some("github"));
    assert!(parse(&["--adopt", "--upstream"]).is_err());
    assert!(parse(&["--local-remotes", "./remotes", "--upstream"]).is_err());
}

// ---------- adopting a single-repo workspace ----------

/// The config `init -s por` writes has the two keys commented out, and
/// each is set in that line's place, every other line as it was.
#[test]
fn add_agent_keys_edits_the_por_config_in_place() {
    use super::adopt::add_agent_keys;
    let before = render_vc_config(ConfigRole::WorkOnly, crate::config_cmd::Defaults::Passive);
    let after = add_agent_keys(&before, true, ".agent-session", "proj.agent-session").unwrap();

    let expected = before
        .replace("\n# agent-dir = \"", "\nagent-dir = \"")
        .replace(
            "\n# agent-repo = \"myproject.agent-session\"",
            "\nagent-repo = \"proj.agent-session\"",
        );
    assert_eq!(after, expected);
    let path = std::env::temp_dir().join(format!("vcx1-add-agent-keys-{}.md", std::process::id()));
    std::fs::write(&path, &after).unwrap();
    let map = crate::config_md::load_file(&path).unwrap();
    let _ = std::fs::remove_file(&path);
    assert_eq!(map.get("repos.work-dir").map(String::as_str), Some("."));
    assert_eq!(
        map.get("repos.agent-dir").map(String::as_str),
        Some(".agent-session")
    );
    assert_eq!(
        map.get("remote.agent-repo").map(String::as_str),
        Some("proj.agent-session")
    );
}

/// An existing `[remote]` header takes the key, a plain TOML file is
/// edited without fences, and a file with no `[repos]` key is refused.
#[test]
fn add_agent_keys_shapes() {
    use super::adopt::add_agent_keys;
    let toml = "[remote]\n\n[repos]\nwork-dir = \".\"\n";
    assert_eq!(
        add_agent_keys(toml, false, ".s", "p.s").unwrap(),
        "[remote]\nagent-repo = \"p.s\"\n\n[repos]\nwork-dir = \".\"\nagent-dir = \".s\"\n"
    );
    // A `[remote]` added goes after the `agent-dir` line set in place.
    let toml = "[repos]\nwork-dir = \".\"\n# agent-dir = \"a\"\n";
    assert_eq!(
        add_agent_keys(toml, false, ".s", "p.s").unwrap(),
        "[repos]\nwork-dir = \".\"\nagent-dir = \".s\"\n\n[remote]\nagent-repo = \"p.s\"\n"
    );
    // A key commented out elsewhere, or in the user's words, is no
    // line to set.
    let toml = "[repos]\nwork-dir = \".\"\n# agent-dir = \"a\" was tried\n\n[xtask]\n# agent-dir = \"f\"\n";
    assert_eq!(
        add_agent_keys(toml, false, ".s", "p.s").unwrap(),
        "[repos]\nwork-dir = \".\"\nagent-dir = \".s\"\n\n[remote]\nagent-repo = \"p.s\"\n\
         # agent-dir = \"a\" was tried\n\n[xtask]\n# agent-dir = \"f\"\n"
    );
    let err = add_agent_keys("[xtask]\ndir = \"x\"\n", false, ".s", "p.s").unwrap_err();
    assert!(err.contains("[repos]"), "{err}");
    // A fence's TOML is read, and prose that looks like a table is not.
    let md = "Prose [repos] here.\n\n```toml\n[repos]\nwork-dir = \".\"\n```\n";
    let out = add_agent_keys(md, true, ".s", "p.s").unwrap();
    assert!(out.starts_with("Prose [repos] here.\n"), "{out}");
    assert!(
        out.contains("work-dir = \".\"\nagent-dir = \".s\"\n\n[remote]\nagent-repo = \"p.s\"\n```"),
        "{out}"
    );
}

/// An edit that would set a key twice does not load, so the config is
/// restored as it was and the adoption refused.
#[test]
fn add_agent_to_config_restores_an_edit_that_does_not_load() {
    let dir = std::env::temp_dir().join(format!("vcx1-add-agent-twice-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(".vc-config.md");
    let before = "```toml\n[repos]\nwork-dir = \".\"\nagent-dir = \"\"\n```\n";
    std::fs::write(&path, before).unwrap();
    let err = super::adopt::add_agent_to_config(&dir, ".s", "p.s").unwrap_err();
    let after = std::fs::read_to_string(&path).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(err.to_string().contains("restored"), "{err}");
    assert_eq!(after, before);
}

/// The single-repo workspace `init -s por` makes is adopted: its config
/// is edited in place, its history stays, and nothing is pushed on
/// the work side.
#[test]
fn adopt_single_repo_workspace() {
    use crate::test_helpers::{FixturePor, chid, description, jj_ok};

    let fx = FixturePor::new("adopt-single-repo");
    let before = std::fs::read_to_string(fx.work.join(".vc-config.md")).unwrap();
    let first = chid(&fx.work, "@-");
    let origin_main = jj_ok(
        &fx.work,
        &["log", "--no-graph", "-r", "main@origin", "-T", "commit_id"],
    );

    adopt_repo(&fx.work, None).expect("adopt a single-repo workspace");

    let after = std::fs::read_to_string(fx.work.join(".vc-config.md")).unwrap();
    let set = |l: &&str| l.starts_with("agent-dir = ") || l.starts_with("agent-repo = ");
    let shown = |l: &&str| l.starts_with("# agent-dir = ") || l.starts_with("# agent-repo = ");
    assert_eq!(after.lines().filter(set).count(), 2);
    assert_eq!(after.lines().filter(shown).count(), 0);
    assert!(
        after
            .lines()
            .filter(|l| !set(l))
            .eq(before.lines().filter(|l| !shown(l))),
        "every other line is kept"
    );
    assert_eq!(
        crate::common::configured_bot_dir(&fx.work).unwrap(),
        Some(fx.work.join(".agent-session"))
    );
    assert_eq!(
        crate::common::configured_agent_repo(&fx.work)
            .unwrap()
            .as_deref(),
        Some("remote.agent-session")
    );
    assert!(description(&fx.work, "@-").starts_with(ADOPT_TITLE));
    assert_eq!(chid(&fx.work, "@--"), first, "history kept");
    assert_eq!(
        jj_ok(
            &fx.work,
            &["log", "--no-graph", "-r", "main@origin", "-T", "commit_id"]
        ),
        origin_main
    );
    assert!(fx.base.join("remote.agent-session.git").exists());
}

// ---------- the agent side's names ----------

/// `--agent-dir` names the directory, and the work config records it.
#[test]
fn plan_agent_dir_names_the_directory() {
    let mut args = args_for("git@github.com:winksaville/tf1");
    args.agent_dir = Some(".sess".into());
    let plan = plan_init(&InitParams::from(&args), &cfg_empty()).unwrap();
    assert_eq!(plan.agent.as_ref().map(|a| a.dir.as_str()), Some(".sess"));
    let cwd = std::env::current_dir().unwrap();
    assert_eq!(
        plan.agent.as_ref().map(|a| a.path.clone()),
        Some(cwd.join("tf1").join(".sess"))
    );
    // The remote name does not follow the directory.
    assert_eq!(
        plan.agent.as_ref().map(|a| a.url.as_str()),
        Some("git@github.com:winksaville/tf1.agent-session.git")
    );
}

/// `--agent-suffix` replaces the default suffix on the remote name.
#[test]
fn plan_agent_suffix_names_the_remote() {
    let mut args = args_for("git@github.com:winksaville/tf1");
    args.agent_suffix = Some("-agent".into());
    let plan = plan_init(&InitParams::from(&args), &cfg_empty()).unwrap();
    assert_eq!(
        plan.agent.as_ref().map(|a| a.url.as_str()),
        Some("git@github.com:winksaville/tf1-agent.git")
    );
    assert_eq!(
        plan.agent.as_ref().and_then(|a| a.gh_slug.as_deref()),
        Some("winksaville/tf1-agent")
    );
    assert_eq!(
        plan.agent.as_ref().map(|a| a.dir.as_str()),
        Some(".agent-session")
    );
}

/// `--agent-repo` is the whole remote name, under the work repo's
/// owner, and a local bare takes it too.
#[test]
fn plan_agent_repo_is_the_whole_remote_name() {
    let mut args = args_for("git@github.com:winksaville/tf1");
    args.agent_repo = Some("tf1.claude".into());
    let plan = plan_init(&InitParams::from(&args), &cfg_empty()).unwrap();
    assert_eq!(
        plan.agent.as_ref().map(|a| a.url.as_str()),
        Some("git@github.com:winksaville/tf1.claude.git")
    );

    let mut args = args_for("/tmp/xyz/tf1");
    args.repo.value = Some(RepoSelector {
        category: "local".into(),
        value: Some("/tmp/xyz".into()),
    });
    args.agent_repo = Some("sessions".into());
    let plan = plan_init(&InitParams::from(&args), &cfg_empty()).unwrap();
    assert_eq!(
        plan.agent.as_ref().and_then(|a| a.bare_path.clone()),
        Some(PathBuf::from("/tmp/xyz/sessions.git"))
    );
}

/// `--agent-repo` and `--agent-suffix` both name the remote, so the
/// pair is refused.
#[test]
fn agent_repo_conflicts_with_agent_suffix() {
    let err = Cli::try_parse_from([
        "vc",
        "init",
        "tf1",
        "--agent-repo",
        "x",
        "--agent-suffix",
        ".y",
    ])
    .expect_err("the pair is refused");
    assert_eq!(err.kind(), clap::error::ErrorKind::ArgumentConflict);
}

/// A suffix opens with `.` or `-` and names something after it.
#[test]
fn agent_suffix_must_open_with_a_dot_or_dash() {
    for bad in ["agent", ".", "-", "_agent", ".a/b"] {
        assert!(
            Cli::try_parse_from(["vc", "init", "tf1", "--agent-suffix", bad]).is_err(),
            "{bad:?} is refused"
        );
    }
    for good in [".agent-session", "-agent"] {
        let args = parse(&["vc", "init", "tf1", "--agent-suffix", good]);
        assert_eq!(args.agent_suffix.as_deref(), Some(good));
    }
}

/// A directory is one name inside the project, never the work
/// repo's own.
#[test]
fn agent_dir_is_one_name_inside_the_project() {
    for bad in ["", ".", "..", "a/b", ".git", ".jj"] {
        assert!(
            Cli::try_parse_from(["vc", "init", "tf1", "--agent-dir", bad]).is_err(),
            "{bad:?} is refused"
        );
    }
    let args = parse(&["vc", "init", "tf1", "--agent-dir", ".sess"]);
    assert_eq!(args.agent_dir.as_deref(), Some(".sess"));
}

/// A POR has no agent side, so its flags are refused.
#[test]
fn agent_flags_are_meaningless_with_por() {
    let mut args = args_for("git@github.com:winksaville/tf1");
    args.por.scope = Some(crate::options_flags::scope::RepoScope::Por);
    args.agent_dir = Some(".sess".into());
    let err = plan_init(&InitParams::from(&args), &cfg_empty())
        .expect_err("refused")
        .to_string();
    assert!(err.contains("--agent-dir"), "{err}");
    assert!(err.contains("-s por"), "{err}");
}

// ---------- URL TARGET ----------

#[test]
fn plan_url_ssh_github_dual() {
    let args = args_for("git@github.com:winksaville/tf1");
    let plan = plan_init(&InitParams::from(&args), &cfg_empty()).unwrap();
    assert_eq!(plan.provisioner, Provisioner::GhCreate);
    assert_eq!(plan.name, "tf1");
    assert_eq!(plan.work_url, "git@github.com:winksaville/tf1.git");
    assert_eq!(
        plan.agent.as_ref().map(|a| a.url.as_str()),
        Some("git@github.com:winksaville/tf1.agent-session.git")
    );
    assert_eq!(plan.gh_work_slug.as_deref(), Some("winksaville/tf1"));
    assert_eq!(
        plan.agent.as_ref().and_then(|a| a.gh_slug.as_deref()),
        Some("winksaville/tf1.agent-session")
    );
}

#[test]
fn plan_url_https_github() {
    let args = args_for("https://github.com/owner/repo.git");
    let plan = plan_init(&InitParams::from(&args), &cfg_empty()).unwrap();
    assert_eq!(plan.provisioner, Provisioner::GhCreate);
    assert_eq!(plan.work_url, "https://github.com/owner/repo.git");
    assert_eq!(plan.gh_work_slug.as_deref(), Some("owner/repo"));
}

#[test]
fn plan_url_non_github_uses_external_provisioner() {
    let args = args_for("git@gitlab.com:winksaville/tf1.git");
    let plan = plan_init(&InitParams::from(&args), &cfg_empty()).unwrap();
    assert_eq!(plan.provisioner, Provisioner::ExternalPreExisting);
    assert!(plan.gh_work_slug.is_none());
    assert!(
        plan.agent
            .as_ref()
            .and_then(|a| a.gh_slug.as_ref())
            .is_none()
    );
    assert_eq!(plan.work_url, "git@gitlab.com:winksaville/tf1.git");
    assert_eq!(
        plan.agent.as_ref().map(|a| a.url.as_str()),
        Some("git@gitlab.com:winksaville/tf1.agent-session.git")
    );
}

#[test]
fn plan_url_with_name_override() {
    // [NAME] overrides the URL-derived dir name. Remote URL
    // itself is unchanged.
    let mut args = args_for("git@github.com:winksaville/tf1");
    args.name = Some("custom-dir".into());
    let plan = plan_init(&InitParams::from(&args), &cfg_empty()).unwrap();
    assert_eq!(plan.name, "custom-dir");
    let cwd = std::env::current_dir().unwrap();
    assert_eq!(plan.project_dir, cwd.join("custom-dir"));
    assert_eq!(plan.work_url, "git@github.com:winksaville/tf1.git");
}

// ---------- the retired owner/name shorthand ----------

/// A slashed TARGET with no path prefix is refused before a plan
/// exists, so nothing reaches GitHub under a guessed reading.
#[test]
fn plan_slashed_target_is_refused() {
    let err = plan_init(
        &InitParams::from(&args_for("winksaville/tf1")),
        &cfg_empty(),
    )
    .unwrap_err()
    .to_string();
    assert!(err.contains("ambiguous"), "{err}");
    assert!(err.contains("./winksaville/tf1"), "{err}");
}

/// A `foo.git` directory yields the repo name `foo`, the same
/// normalization a URL target gets. The two branches disagreeing
/// is what made a `./tmp/xx1.git` target ask GitHub for `xx1.git`
/// and then write a remote pointing at a repo GitHub never made.
#[test]
fn plan_path_target_strips_the_git_suffix() {
    let args = args_for("./tmp/xx1.git");
    let plan = plan_init(&InitParams::from(&args), &cfg_top_level_local("./tmp/bare")).unwrap();
    assert_eq!(plan.name, "xx1");
}

/// A repo name GitHub would rename is refused before it is asked
/// for, since GitHub drops a trailing `.git` at creation and the
/// remote we write afterwards would point at a repo that does not
/// exist.
#[test]
fn github_slug_refuses_a_dot_git_name() {
    let err = github_slug_from_url("https://github.com/owner/foo.git.git")
        .unwrap_err()
        .to_string();
    assert!(err.contains("GitHub drops"), "{err}");
    assert!(err.contains("'foo'"), "{err}");
}

#[test]
fn plan_ssh_url_form_still_works() {
    let p2 = plan_init(
        &InitParams::from(&args_for("git@github.com:winksaville/tf1")),
        &cfg_empty(),
    )
    .unwrap();
    assert_eq!(p2.work_url, "git@github.com:winksaville/tf1.git");
    assert_eq!(p2.gh_work_slug.as_deref(), Some("winksaville/tf1"));
    assert_eq!(p2.provisioner, Provisioner::GhCreate);
    assert_eq!(
        p2.agent.as_ref().and_then(|a| a.gh_slug.as_deref()),
        Some("winksaville/tf1.agent-session")
    );
}

// ---------- Path TARGET ----------

#[test]
fn plan_path_absolute_with_repo_local() {
    let mut args = args_for("/tmp/xyz/tf1");
    args.repo.value = Some(RepoSelector {
        category: "local".into(),
        value: Some("/tmp/xyz".into()),
    });
    let plan = plan_init(&InitParams::from(&args), &cfg_empty()).unwrap();
    assert_eq!(plan.provisioner, Provisioner::LocalBareInit);
    assert_eq!(plan.project_dir, PathBuf::from("/tmp/xyz/tf1"));
    assert_eq!(plan.name, "tf1");
    assert_eq!(
        plan.work_bare_path,
        Some(PathBuf::from("/tmp/xyz/remote-work.git"))
    );
    assert_eq!(
        plan.agent.as_ref().and_then(|a| a.bare_path.clone()),
        Some(PathBuf::from("/tmp/xyz/remote-work.agent-session.git"))
    );
    assert_eq!(
        plan.agent.as_ref().map(|a| a.path.clone()),
        Some(PathBuf::from("/tmp/xyz/tf1/.agent-session"))
    );
}

#[test]
fn plan_path_relative_with_repo_local() {
    let mut args = args_for("./tf1");
    args.repo.value = Some(RepoSelector {
        category: "local".into(),
        value: Some("/tmp/xyz".into()),
    });
    let plan = plan_init(&InitParams::from(&args), &cfg_empty()).unwrap();
    let cwd = std::env::current_dir().unwrap();
    assert_eq!(plan.project_dir, cwd.join("tf1"));
    assert_eq!(plan.name, "tf1");
    assert_eq!(plan.provisioner, Provisioner::LocalBareInit);
}

// ---------- Bare-NAME TARGET ----------

#[test]
fn plan_bare_name_uses_top_level_repo_remote() {
    let args = args_for("tf1");
    let cfg = cfg_top_level_remote("git@github.com:winksaville");
    let plan = plan_init(&InitParams::from(&args), &cfg).unwrap();
    let cwd = std::env::current_dir().unwrap();
    assert_eq!(plan.project_dir, cwd.join("tf1"));
    assert_eq!(plan.name, "tf1");
    assert_eq!(plan.work_url, "git@github.com:winksaville/tf1.git");
    assert_eq!(plan.provisioner, Provisioner::GhCreate);
    assert_eq!(plan.gh_work_slug.as_deref(), Some("winksaville/tf1"));
}

#[test]
fn plan_bare_name_uses_top_level_repo_local() {
    let args = args_for("tf1");
    let cfg = cfg_top_level_local("/tmp/fixtures");
    let plan = plan_init(&InitParams::from(&args), &cfg).unwrap();
    let cwd = std::env::current_dir().unwrap();
    assert_eq!(plan.project_dir, cwd.join("tf1"));
    assert_eq!(plan.provisioner, Provisioner::LocalBareInit);
    assert_eq!(
        plan.work_bare_path,
        Some(PathBuf::from("/tmp/fixtures/remote-work.git"))
    );
    assert_eq!(
        plan.agent.as_ref().and_then(|a| a.bare_path.clone()),
        Some(PathBuf::from("/tmp/fixtures/remote-work.agent-session.git"))
    );
}

#[test]
fn plan_bare_name_account_override_picks_work() {
    let mut args = args_for("tf1");
    args.account.value = Some("work".into());
    let plan = plan_init(&InitParams::from(&args), &cfg_two_accounts()).unwrap();
    assert_eq!(plan.work_url, "git@github.com:anthropic/tf1.git");
    assert_eq!(plan.gh_work_slug.as_deref(), Some("anthropic/tf1"));
}

#[test]
fn plan_bare_name_explicit_repo_value_skips_config() {
    // --repo cat=val short-circuits resolve_repo. Works even
    // with an empty config.
    let mut args = args_for("tf1");
    args.repo.value = Some(RepoSelector {
        category: "local".into(),
        value: Some("/tmp/explicit".into()),
    });
    let plan = plan_init(&InitParams::from(&args), &cfg_empty()).unwrap();
    assert_eq!(plan.provisioner, Provisioner::LocalBareInit);
    assert_eq!(
        plan.work_bare_path,
        Some(PathBuf::from("/tmp/explicit/remote-work.git"))
    );
}

// ---------- Scope (POR vs CodeBot) ----------

#[test]
fn plan_por_path_local_single_bare() {
    let mut args = args_for("/tmp/xyz/tf1");
    args.por.scope = Some(crate::options_flags::scope::RepoScope::Por);
    args.repo.value = Some(RepoSelector {
        category: "local".into(),
        value: Some("/tmp/xyz".into()),
    });
    let plan = plan_init(&InitParams::from(&args), &cfg_empty()).unwrap();
    assert!(plan.scope.is_work_only());
    assert_eq!(plan.provisioner, Provisioner::LocalBareInit);
    assert_eq!(
        plan.work_bare_path,
        Some(PathBuf::from("/tmp/xyz/remote.git"))
    );
    assert_eq!(plan.work_url, "/tmp/xyz/remote.git");
    assert!(plan.agent.is_none());
}

#[test]
fn plan_por_url_no_bot() {
    let mut args = args_for("git@github.com:winksaville/tf1");
    args.por.scope = Some(crate::options_flags::scope::RepoScope::Por);
    let plan = plan_init(&InitParams::from(&args), &cfg_empty()).unwrap();
    assert!(plan.scope.is_work_only());
    assert_eq!(plan.work_url, "git@github.com:winksaville/tf1.git");
    assert!(plan.agent.is_none());
}

#[test]
fn plan_default_scope_is_work_bot() {
    let args = args_for("git@github.com:winksaville/tf1");
    let plan = plan_init(&InitParams::from(&args), &cfg_empty()).unwrap();
    assert!(plan.scope.is_both());
    assert!(plan.agent.is_some());
}

// ---------- Errors ----------

#[test]
fn error_url_target_with_account() {
    let mut args = args_for("git@github.com:u/p");
    args.account.value = Some("work".into());
    let err = plan_init(&InitParams::from(&args), &cfg_empty())
        .unwrap_err()
        .to_string();
    assert!(err.contains("--account is meaningless"), "got: {err}");
}

#[test]
fn error_url_target_with_repo() {
    let mut args = args_for("git@github.com:u/p");
    args.repo.value = Some(RepoSelector {
        category: "remote".into(),
        value: Some("git@github.com:other".into()),
    });
    let err = plan_init(&InitParams::from(&args), &cfg_empty())
        .unwrap_err()
        .to_string();
    assert!(err.contains("--repo is meaningless"), "got: {err}");
}

#[test]
fn error_path_target_with_name() {
    let mut args = args_for("./tf1");
    args.name = Some("custom".into());
    args.repo.value = Some(RepoSelector {
        category: "local".into(),
        value: Some("/tmp/xyz".into()),
    });
    let err = plan_init(&InitParams::from(&args), &cfg_empty())
        .unwrap_err()
        .to_string();
    assert!(err.contains("[NAME] is meaningless"), "got: {err}");
    assert!(err.contains("path"), "got: {err}");
}

#[test]
fn error_bare_name_target_with_name() {
    let mut args = args_for("tf1");
    args.name = Some("custom".into());
    args.repo.value = Some(RepoSelector {
        category: "local".into(),
        value: Some("/tmp/xyz".into()),
    });
    let err = plan_init(&InitParams::from(&args), &cfg_empty())
        .unwrap_err()
        .to_string();
    assert!(err.contains("[NAME] is meaningless"), "got: {err}");
    assert!(err.contains("bare-NAME"), "got: {err}");
}

#[test]
fn error_bare_name_no_config() {
    // Empty config + no --repo, no --account -> step 1 of
    // resolve_repo errors with the "no account" message.
    let args = args_for("tf1");
    let err = plan_init(&InitParams::from(&args), &cfg_empty())
        .unwrap_err()
        .to_string();
    assert!(err.contains("[default].account"), "got: {err}");
}

#[test]
fn error_unknown_category() {
    let mut args = args_for("tf1");
    args.repo.value = Some(RepoSelector {
        category: "weird".into(),
        value: Some("xyz".into()),
    });
    let err = plan_init(&InitParams::from(&args), &cfg_empty())
        .unwrap_err()
        .to_string();
    assert!(err.contains("'weird' is not recognized"), "got: {err}");
}

// ---------- Constants ----------

#[test]
fn config_content_work_only() {
    let work_only_repo =
        render_vc_config(ConfigRole::WorkOnly, crate::config_cmd::Defaults::Passive);
    assert!(work_only_repo.contains("work-dir = \".\""));
    assert!(!work_only_repo.contains("bot ="));
}

#[test]
fn gitignore_work_only_omits_bot() {
    assert!(!GITIGNORE_APP_ONLY.contains("/.agent-session"));
    assert!(GITIGNORE_APP_ONLY.contains("/.git"));
    assert!(GITIGNORE_APP_ONLY.contains("/.jj"));
    assert!(
        GITIGNORE_APP_ONLY
            .lines()
            .any(|l| l == "/.claude/settings.local.json")
    );
    assert!(!GITIGNORE_APP_ONLY.contains("/.vc-x1"));
}

// ---------- POR end-to-end fixture (drives init with --scope=por) ----------

/// POR fixture builds without panic and lays down the
/// single-repo tree: `<base>/work/` exists, no `.agent-session/`
/// peer, bare origin sits at `<base>/remote.git` (not the
/// dual `remote-work.git` / `remote-work.agent-session.git` pair).
#[test]
fn por_fixture_creates_single_repo_layout() {
    let fx = crate::test_helpers::FixturePor::new("por-layout");

    assert!(fx.work.exists(), "work dir should exist");
    assert!(fx.work.is_dir(), "work should be a directory");
    assert!(
        !fx.work.join(".agent-session").exists(),
        "POR layout must not have a .agent-session/ peer"
    );
    assert!(
        fx.base.join("remote.git").exists(),
        "POR uses <base>/remote.git as the bare origin"
    );
    assert!(
        !fx.base.join("remote-work.git").exists(),
        "dual-shape bares should be absent in POR"
    );
    assert!(
        !fx.base.join("remote-work.agent-session.git").exists(),
        "dual-shape bares should be absent in POR"
    );
}

/// POR fixture writes the WorkOnly config + .gitignore variants:
/// `work-dir = "."` with no `agent-dir` key, and `.gitignore` has no
/// `/.agent-session` exclusion, and commits the record's skeletons.
#[test]
fn por_fixture_writes_work_only_config_files() {
    let fx = crate::test_helpers::FixturePor::new("por-config");

    let cfg = std::fs::read_to_string(fx.work.join(crate::config_md::VC_CONFIG_MD))
        .expect("read the config");
    assert!(
        cfg.contains("work-dir = \".\""),
        "expected POR work-dir = \".\""
    );
    assert!(
        !cfg.contains("bot ="),
        "POR config must not declare a bot repo"
    );

    let gi = std::fs::read_to_string(fx.work.join(".gitignore")).expect("read .gitignore");
    assert!(
        !gi.contains("/.agent-session"),
        "POR .gitignore must not exclude /.agent-session"
    );
    assert!(gi.contains("/.git"), "expected /.git entry");
    assert!(gi.contains("/.jj"), "expected /.jj entry");
    assert!(
        gi.lines().any(|l| l == "/.claude/settings.local.json"),
        "expected the settings file's entry"
    );

    let files = crate::test_helpers::jj_ok_at(&fx.work, &["file", "list", "-r", "@-"]);
    for (name, skeleton) in [
        ("TODO.md", crate::cycle::record::TODO_SKELETON),
        ("zTOC.md", crate::cycle::record::LADDER_SKELETON),
    ] {
        assert!(
            files.lines().any(|l| l == name),
            "{name} committed: {files}"
        );
        assert_eq!(
            std::fs::read_to_string(fx.work.join(name)).unwrap(),
            skeleton,
            "{name} is the skeleton"
        );
    }
}

/// POR fixture has a `main` bookmark tracking `origin/main`:
/// pins step 10 (re-init jj + bookmark track) ran successfully.
#[test]
fn por_fixture_main_tracks_origin() {
    let fx = crate::test_helpers::FixturePor::new("por-tracking");

    crate::common::verify_tracking(&fx.work, "main")
        .expect("main should track origin/main after init step 10");
}

// ---------- --config flag (POR only) ----------

/// `--config none` skips writing the config file while still
/// writing `.gitignore`. The repo gets created and pushed
/// successfully: config-less repos remain valid POR shape from
/// jj/git's perspective. Downstream commands that need a config
/// will fail loudly when they try to read it.
#[test]
fn por_config_none_skips_vc_config_writes_gitignore() {
    let fx = crate::test_helpers::FixturePor::new_with_config(
        "por-config-none",
        Some("none".to_string()),
    );

    assert!(
        !fx.work.join(crate::config_md::VC_CONFIG_MD).exists(),
        "--config none must skip the config file"
    );
    assert!(
        fx.work.join(".gitignore").exists(),
        "--config none must still write .gitignore"
    );
}

/// `--config <path>` copies the user-supplied file bytewise, under
/// the name its carrier calls for: a `.toml` source stays
/// `.vc-config.toml`, which is what this case covers. `.gitignore`
/// is still written from the canned source.
#[test]
fn por_config_path_copies_user_file() {
    let base = crate::test_helpers::unique_base("por-config-path");
    std::fs::create_dir_all(&base).expect("create base");
    let custom = base.join("custom-config.toml");
    let custom_body = "# custom user config\n[workspace]\npath = \"/\"\ncustom = true\n";
    std::fs::write(&custom, custom_body).expect("write custom config");

    let fx = crate::test_helpers::FixturePor::new_with_config(
        "por-config-path",
        Some(custom.to_string_lossy().into_owned()),
    );

    let written =
        std::fs::read_to_string(fx.work.join(".vc-config.toml")).expect("read .vc-config.toml");
    assert_eq!(written, custom_body, "user config must be copied verbatim");
    assert!(
        fx.work.join(".gitignore").exists(),
        "--config <path> must still write .gitignore"
    );
}

/// `--config` without `-s por` (i.e. the default dual shape) is
/// rejected at preflight.
#[test]
fn config_rejected_without_por() {
    let mut args = args_for("./foo");
    args.por.scope = None;
    args.config.value = Some("none".to_string());
    let err = plan_init(&InitParams::from(&args), &cfg_empty())
        .unwrap_err()
        .to_string();
    assert!(
        err.contains("--config is only valid with -s por"),
        "unexpected error: {err}"
    );
}

/// `--config <missing-path>` errors at preflight, not at write
/// time, so the user gets a clear diagnostic before any
/// repo-mutating side effects start. The arg is meaningful only
/// under `-s por`. Setting `args.por.scope` to `por` keeps the
/// preflight on the path-validation branch.
#[test]
fn config_path_missing_rejected_at_preflight() {
    let mut args = args_for("./foo");
    args.por.scope = Some(crate::options_flags::scope::RepoScope::Por);
    args.config.value = Some("/nonexistent/path/to/config.toml".to_string());
    let err = plan_init(&InitParams::from(&args), &cfg_empty())
        .unwrap_err()
        .to_string();
    assert!(err.contains("does not exist"), "unexpected error: {err}");
}

/// `--config none` with `-s por` passes preflight (it's the
/// happy path: `none` is a literal keyword, not a path). URL
/// target sidesteps the account-config lookup that plan_init
/// would trigger for path-form targets in cfg_empty.
#[test]
fn config_none_passes_preflight() {
    let mut args = args_for("git@github.com:foo/bar.git");
    args.por.scope = Some(crate::options_flags::scope::RepoScope::Por);
    args.config.value = Some("none".to_string());
    plan_init(&InitParams::from(&args), &cfg_empty())
        .expect("--config none with --scope=por should pass preflight");
}

/// `--local-remotes` names the directory of `--target`'s remotes, each
/// named by the repo, and a trailing slash does not move them. It
/// makes the symlink a session there needs.
#[test]
fn a_test_repo_names_its_remotes_by_the_repo() {
    for remotes in ["/t/remotes", "/t/remotes/"] {
        let mut args = args_for("/t/one");
        args.local_remotes = Some(Some(remotes.to_string()));
        let params = InitParams::from(&args);
        assert!(params.create_symlink);
        let plan = plan_init(&params, &cfg_empty()).unwrap();
        assert_eq!(plan.project_dir, PathBuf::from("/t/one"));
        assert_eq!(plan.name, "one");
        assert_eq!(plan.provisioner, Provisioner::LocalBareInit);
        assert_eq!(
            plan.work_bare_path,
            Some(PathBuf::from("/t/remotes/one.git"))
        );
        assert_eq!(
            plan.agent.unwrap().bare_path,
            Some(PathBuf::from("/t/remotes/one.agent-session.git"))
        );
    }
}

/// A slashed relative `--local-remotes` is a path, where `--target` finds
/// it ambiguous, and the remotes' path holds no `.` component.
#[test]
fn a_slashed_test_repo_is_a_path() {
    use crate::subcommand::SubcommandRunner;

    let cwd = std::env::current_dir().unwrap();
    for remotes in ["tmp-durable/remotes", "./tmp-durable/remotes"] {
        let mut args = args_for("./tmp-durable/wt1");
        args.local_remotes = Some(Some(remotes.to_string()));
        let params = args.to_params().unwrap();
        let plan = plan_init(&params, &cfg_empty()).unwrap();
        assert_eq!(plan.project_dir, cwd.join("tmp-durable/wt1"));
        assert_eq!(plan.name, "wt1");
        assert_eq!(
            plan.work_bare_path,
            Some(cwd.join("tmp-durable/remotes/wt1.git"))
        );
    }
}

/// Two test repos share one remotes directory, each pushed to its own
/// remotes, which `init` creates though the directory does not exist
/// yet, and a third of a name already there is refused.
#[test]
fn test_repos_share_a_remotes_directory() {
    let base = tmp_root("test-repos");
    let remotes = base.join("remotes");
    let ctx = Context::load().expect("load user config");
    let test_repo = |workspace: &str, name: &str| {
        let mut args = args_for(&base.join(workspace).join(name).to_string_lossy());
        args.provision.dry_run.value = false;
        args.local_remotes = Some(Some(remotes.to_string_lossy().into_owned()));
        let mut params = InitParams::from(&args);
        params.create_symlink = false;
        init(&ctx, &params)
    };
    for name in ["one", "two"] {
        test_repo("wt", name).expect("init --local-remotes");
        for bare in [format!("{name}.git"), format!("{name}.agent-session.git")] {
            assert!(
                remotes.join(&bare).join("packed-refs").exists()
                    || remotes.join(&bare).join("refs/heads/main").exists(),
                "{name}: {bare} holds main"
            );
        }
        let config =
            std::fs::read_to_string(base.join("wt").join(name).join(".git/config")).unwrap();
        assert!(
            config.contains(&format!("remotes/{name}.git")),
            "{name}: {config}"
        );
    }
    let err = test_repo("other", "one").unwrap_err().to_string();
    assert!(err.contains("already exists"), "{err}");
    assert!(
        !base.join("other/one").exists(),
        "refused before the workspace"
    );
    let _ = std::fs::remove_dir_all(&base);
}

/// `--local-remotes` takes `--target` beside it, never in its place, and
/// a plain init's params keep their symlink.
#[test]
fn a_test_repo_takes_a_target() {
    let cli = Cli::try_parse_from(["vc", "init", "--local-remotes", "./remotes", "./wt4"]).unwrap();
    let Some(Commands::Init(args)) = cli.command else {
        panic!("expected init");
    };
    assert_eq!(args.local_remotes, Some(Some("./remotes".to_string())));
    assert_eq!(Some(args.target.as_str()), Some("./wt4"));
    assert!(Cli::try_parse_from(["vc", "init", "--local-remotes", "./remotes"]).is_err());
    assert!(Cli::try_parse_from(["vc", "init"]).is_err());
    assert!(InitParams::from(&args_for("./tmp/one")).create_symlink);
}

/// A bare `--local-remotes` names no directory, after the target or
/// before another option, and a path after it is its directory, never
/// the target.
#[test]
fn a_bare_local_remotes_names_no_directory() {
    let parse = |args: &[&str]| {
        let words = ["vc", "init"].iter().chain(args).copied();
        match Cli::try_parse_from(words).map(|c| c.command) {
            Ok(Some(Commands::Init(args))) => Some(args),
            _ => None,
        }
    };
    let last = parse(&["./wt4", "--local-remotes"]).expect("the bare flag last");
    assert_eq!(last.local_remotes, Some(None));
    assert_eq!(Some(last.target.as_str()), Some("./wt4"));
    let first = parse(&["--local-remotes", "--adopt", "./wt4"]).expect("before an option");
    assert_eq!(first.local_remotes, Some(None));
    assert!(first.adopt);
    assert!(parse(&["./wt4"]).expect("no flag").local_remotes.is_none());
    assert!(
        parse(&["--local-remotes", "./wt4"]).is_none(),
        "the path is the directory, so no target is left"
    );
}

/// The directory is the flag's, else the user config's `[default]
/// local-remotes`, and with neither the refusal names both ways on.
#[test]
fn local_remotes_default_to_the_user_configs() {
    let mut cfg = UserConfig::default();
    let err = local_remotes_dir(None, &cfg).unwrap_err().to_string();
    assert!(err.contains("--local-remotes <DIR>"), "{err}");
    assert!(err.contains("[default]\n  local-remotes = "), "{err}");
    assert_eq!(local_remotes_dir(Some("./r"), &cfg).unwrap(), "./r");
    cfg.default_local_remotes = Some("~/remotes".to_string());
    assert_eq!(local_remotes_dir(None, &cfg).unwrap(), "~/remotes");
    assert_eq!(
        local_remotes_dir(Some("./r"), &cfg).unwrap(),
        "./r",
        "the flag's directory is taken before the config's"
    );
}

/// What names a remote or a publish is refused with `--local-remotes`, and
/// so is a URL, as its value or the target's. `--adopt` is taken.
#[test]
fn a_test_repo_refuses_what_it_cannot_mean() {
    use crate::subcommand::SubcommandRunner;

    let test_repo = |set: fn(&mut InitArgs)| {
        let mut args = args_for("./tmp/one");
        args.local_remotes = Some(Some("./tmp/remotes".to_string()));
        set(&mut args);
        args.to_params().err()
    };
    assert!(test_repo(|_| {}).is_none());
    assert!(test_repo(|a| a.adopt = true).is_none());
    for (flag, set) in [
        (
            "--name",
            (|a| a.name = Some("x".into())) as fn(&mut InitArgs),
        ),
        ("--account", |a| a.account.value = Some("x".into())),
        ("--repo", |a| {
            a.repo.value = Some(RepoSelector {
                category: "local".into(),
                value: Some("/t".into()),
            })
        }),
        ("--private", |a| a.provision.private.value = true),
    ] {
        let err = test_repo(set).expect(flag);
        assert!(err.starts_with(flag), "{flag}: {err}");
    }
    let url = test_repo(|a| a.local_remotes = Some(Some("https://github.com/o/n".into()))).unwrap();
    assert!(url.contains("is a URL"), "{url}");
    let url = test_repo(|a| a.target = "https://github.com/o/n".into()).unwrap();
    assert!(
        url.starts_with("the target") && url.contains("is a URL"),
        "{url}"
    );
}

// ---------- Dual end-to-end fixture (drives init with --scope=work,bot) ----------
//
// Counterparts to the POR fixture tests above, and pin the dual-shape
// invariants `push_repo` must preserve (-6.3 extraction).

/// Dual fixture lays down both repos and both bare origins:
/// `<base>/work/`, `<base>/work/.agent-session/`, `<base>/remote-work.git`,
/// `<base>/remote-work.agent-session.git`. POR-shape `remote.git` is absent.
#[test]
fn dual_fixture_creates_dual_repo_layout() {
    let fx = crate::test_helpers::Fixture::new("dual-layout");

    assert!(fx.work.exists() && fx.work.is_dir(), "work dir present");
    assert!(
        fx.bot.exists() && fx.bot.is_dir(),
        "nested .agent-session dir present"
    );
    assert!(
        fx.base.join("remote-work.git").exists(),
        "work-side bare origin present"
    );
    assert!(
        fx.base.join("remote-work.agent-session.git").exists(),
        "bot-side bare origin present"
    );
    assert!(
        !fx.base.join("remote.git").exists(),
        "POR-shape bare must not appear in dual layout"
    );
}

/// Dual fixture writes the WORK / BOT config + .gitignore
/// variants: per-side `[repos]` registries:
/// - work side `work-dir = "."`, `agent-dir = ".agent-session"`
/// - bot side `work-dir = ".."`, `agent-dir = "."`
///
/// Side detection is by self-resolution.
/// Work-side `.gitignore` excludes `/.agent-session` (bot subdir is
/// git-ignored from the work-side view).
#[test]
fn dual_fixture_writes_work_and_bot_config_files() {
    let fx = crate::test_helpers::Fixture::new("dual-config");

    let work_cfg = std::fs::read_to_string(fx.work.join(crate::config_md::VC_CONFIG_MD))
        .expect("read the work config");
    assert!(
        work_cfg.contains("work-dir = \".\""),
        "work work-dir = \".\""
    );
    assert!(
        work_cfg.contains("agent-dir = \".agent-session\""),
        "work agent-dir = \".agent-session\""
    );

    let bot_cfg = std::fs::read_to_string(fx.bot.join(crate::config_md::VC_CONFIG_MD))
        .expect("read the agent config");
    assert!(
        bot_cfg.contains("work-dir = \"..\""),
        "bot work-dir = \"..\""
    );
    assert!(
        bot_cfg.contains("agent-dir = \".\""),
        "bot agent-dir = \".\""
    );

    let work_gi =
        std::fs::read_to_string(fx.work.join(".gitignore")).expect("read work .gitignore");
    assert!(
        work_gi.contains("/.agent-session"),
        "work .gitignore excludes /.agent-session"
    );
    assert!(
        work_gi.lines().any(|l| l == "/.claude/settings.local.json"),
        "work .gitignore excludes the settings file"
    );

    let bot_gi = std::fs::read_to_string(fx.bot.join(".gitignore")).expect("read agent .gitignore");
    assert!(
        bot_gi.lines().any(|l| l == "/settings.local.json"),
        "agent .gitignore excludes the settings file"
    );
}

/// Dual fixture has `main` bookmarks tracking `origin/main` on
/// both sides: pins per-side step 10 (re-init + track) ran
/// for each `push_repo` call.
#[test]
fn dual_fixture_both_sides_track_origin() {
    let fx = crate::test_helpers::Fixture::new("dual-tracking");

    crate::common::verify_tracking(&fx.work, "main")
        .expect("work-side main should track origin/main after push_repo");
    crate::common::verify_tracking(&fx.bot, "main")
        .expect("bot-side main should track origin/main after push_repo");
}

/// The work side's publishing must preserve the nested agent repo's
/// `.jj/` and `.git/` state, which sits inside the work tree.
#[test]
fn dual_fixture_preserves_bot_across_work_clean() {
    let fx = crate::test_helpers::Fixture::new("dual-clean-exclude");

    assert!(
        fx.bot.join(".jj").exists(),
        "bot .jj must survive work-side clean"
    );
    assert!(
        fx.bot.join(".git").exists(),
        "bot .git must survive work-side clean"
    );
    assert!(
        fx.bot.join(crate::config_md::VC_CONFIG_MD).exists(),
        "the agent config must survive work-side clean"
    );
}

/// The recorded `[remote] agent-repo` is the agent-repo's *remote* name,
/// not the local project's.
///
/// The fixture's project is called `work` while its agent bare is
/// `remote-work.agent-session.git`, so a key written from the project name
/// would send clone at a repo that does not exist. Writing the
/// project name is the bug this test was added for.
#[test]
fn init_records_the_agent_repos_remote_name() {
    let fx = crate::test_helpers::Fixture::new("init-agent-repo-key");
    let recorded = crate::common::configured_agent_repo(&fx.work)
        .expect("read config")
        .expect("the key is written");
    assert_eq!(recorded, "remote-work.agent-session");

    // And it is what the derivation turns into the agent-repo's URL,
    // beside the work bare it sits next to.
    let work_url = format!("{}/remote-work.git", fx.base.display());
    assert_eq!(
        crate::url::agent_url(&work_url, &recorded),
        format!("{}/remote-work.agent-session.git", fx.base.display())
    );
}

/// With defaults active `init` sets every key with a default, and the
/// keys it sets for the role, and passive leaves the defaults
/// commented, the two differing in those lines alone.
#[test]
fn init_writes_defaults_active_or_passive() {
    use crate::config_cmd::Defaults;
    for role in [ConfigRole::WorkOnly, ConfigRole::DualBot] {
        let active = render_vc_config(role, Defaults::Active);
        let passive = render_vc_config(role, Defaults::Passive);
        let set = config_keys_uncommented(&active);
        let active_keys =
            crate::toml_simple::toml_parse(&crate::md_fence::md_to_toml(&active).unwrap())
                .expect("one value per key");
        for key in schema().iter().filter(|k| role.holds(k.homes)) {
            if key.default.is_some() {
                assert!(active_keys.contains_key(key.path), "{} unset", key.path);
            }
        }
        assert_eq!(set, config_keys_uncommented(&passive));
        assert_eq!(active.lines().count(), passive.lines().count());
    }
}
