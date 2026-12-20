//! Unit tests for the common module.

use super::*;
use crate::options_flags::scope::RepoScope;

#[test]
fn parse_dot_rev_bare() {
    let spec = parse_dot_rev("@");
    assert_eq!(spec.rev, "@");
    assert_eq!(spec.desc_count, Some(0));
    assert_eq!(spec.anc_count, Some(0));
}

#[test]
fn parse_dot_rev_ancestors() {
    let spec = parse_dot_rev("@..");
    assert_eq!(spec.rev, "@");
    assert_eq!(spec.desc_count, Some(0));
    assert_eq!(spec.anc_count, None);
}

#[test]
fn parse_dot_rev_descendants() {
    let spec = parse_dot_rev("..@");
    assert_eq!(spec.rev, "@");
    assert_eq!(spec.desc_count, None);
    assert_eq!(spec.anc_count, Some(0));
}

#[test]
fn parse_dot_rev_both() {
    let spec = parse_dot_rev("..@..");
    assert_eq!(spec.rev, "@");
    assert_eq!(spec.desc_count, None);
    assert_eq!(spec.anc_count, None);
}

#[test]
fn parse_dot_rev_changeid() {
    let spec = parse_dot_rev("abcd..");
    assert_eq!(spec.rev, "abcd");
    assert_eq!(spec.desc_count, Some(0));
    assert_eq!(spec.anc_count, None);
}

#[test]
fn parse_dot_rev_both_changeid() {
    let spec = parse_dot_rev("..abcd..");
    assert_eq!(spec.rev, "abcd");
    assert_eq!(spec.desc_count, None);
    assert_eq!(spec.anc_count, None);
}

#[test]
fn resolve_spec_defaults() {
    let s = resolve_spec("@", None);
    assert_eq!(s.rev, "@");
    assert_eq!(s.desc_count, Some(0));
    assert_eq!(s.anc_count, Some(0));
}

#[test]
fn resolve_spec_bare_with_count() {
    let s = resolve_spec("@", Some(5));
    assert_eq!(s.rev, "@");
    assert_eq!(s.desc_count, Some(0));
    assert_eq!(s.anc_count, Some(4)); // 5 - 1 = 4 ancestors
}

#[test]
fn resolve_spec_ancestors() {
    let s = resolve_spec("@..", Some(3));
    assert_eq!(s.rev, "@");
    assert_eq!(s.desc_count, Some(0));
    assert_eq!(s.anc_count, Some(2)); // 3 - 1 = 2 ancestors
}

#[test]
fn resolve_spec_descendants() {
    let s = resolve_spec("..@", Some(3));
    assert_eq!(s.rev, "@");
    assert_eq!(s.desc_count, Some(2)); // 3 - 1 = 2 descendants
    assert_eq!(s.anc_count, Some(0));
}

#[test]
fn resolve_spec_both() {
    let s = resolve_spec("..@..", Some(5));
    assert_eq!(s.rev, "@");
    assert_eq!(s.desc_count, Some(2)); // 4/2 = 2 descendants
    assert_eq!(s.anc_count, Some(2)); // 4-2 = 2 ancestors
}

#[test]
fn resolve_spec_both_odd() {
    let s = resolve_spec("..@..", Some(4));
    assert_eq!(s.rev, "@");
    assert_eq!(s.desc_count, Some(1)); // 3/2 = 1 descendant
    assert_eq!(s.anc_count, Some(2)); // 3-1 = 2 ancestors (extra goes to ancestors)
}

#[test]
fn resolve_spec_named_rev_with_count() {
    let s = resolve_spec("@-", Some(5));
    assert_eq!(s.rev, "@-");
    assert_eq!(s.desc_count, Some(0));
    assert_eq!(s.anc_count, Some(4)); // a bare rev counts ancestors, 5 - 1
}

#[test]
fn resolve_spec_ancestors_no_count() {
    let s = resolve_spec("@..", None);
    assert_eq!(s.rev, "@");
    assert_eq!(s.desc_count, Some(0));
    assert_eq!(s.anc_count, None); // unlimited
}

#[test]
fn indent_body_zero() {
    let s = "first\nsecond\nthird";
    assert_eq!(indent_body(s, 0), s);
}

#[test]
fn indent_body_single_line() {
    assert_eq!(indent_body("only", 3), "only");
}

#[test]
fn indent_body_multi_line() {
    let s = "first\nsecond\nthird";
    assert_eq!(indent_body(s, 3), "first\n   second\n   third");
}

#[test]
fn indent_body_empty_lines_preserved() {
    let s = "first\n\nthird";
    assert_eq!(indent_body(s, 3), "first\n\n   third");
}

#[test]
fn indent_body_empty_string() {
    assert_eq!(indent_body("", 3), "");
}

/// Build a unique tempdir for the workspace-helper tests.
fn ws_tempdir(tag: &str) -> PathBuf {
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("vc-x1-ws-{tag}-{ts}"));
    std::fs::create_dir_all(&dir).expect("mkdir tempdir");
    dir
}

/// Work-side dual `[repos]` registry with a `.claude` bot dir.
const WORK_DUAL: &str = "[repos]\nwork-dir = \".\"\nagent-dir = \".claude\"\n";
/// Bot-side dual `[repos]` registry (nested directly under root).
const BOT_DUAL: &str = "[repos]\nwork-dir = \"..\"\nagent-dir = \".\"\n";
/// Single-repo (POR-workspace) `[repos]` registry.
const WORK_ONLY: &str = "[repos]\nwork-dir = \".\"\n";

/// Workspace root walk finds the dir whose `.vc-config.toml`
/// has a `repos.work-dir` key, even when starting from a deep subdir.
#[test]
fn find_workspace_root_walks_up() {
    let base = ws_tempdir("walk-up");
    let root = base.join("ws");
    let nested = root.join("a").join("b").join("c");
    std::fs::create_dir_all(&nested).unwrap();
    std::fs::write(root.join(VC_CONFIG_FILE), WORK_DUAL).unwrap();
    assert_eq!(
        find_workspace_root_from(&nested),
        Some(root.canonicalize().unwrap())
    );
    std::fs::remove_dir_all(&base).ok();
}

/// Walking from a directory with no enclosing workspace yields None.
#[test]
fn find_workspace_root_none_outside() {
    let base = ws_tempdir("none-outside");
    let nested = base.join("nested");
    std::fs::create_dir_all(&nested).unwrap();
    assert!(find_workspace_root_from(&nested).is_none());
    std::fs::remove_dir_all(&base).ok();
}

/// Starting inside the bot repo resolves to the *root*: its own
/// config's `repos.work-dir` points there (self-resolution needs no
/// nesting assumption).
#[test]
fn find_workspace_root_from_bot_dir() {
    let base = ws_tempdir("skip-non-root");
    let root = base.join("ws");
    let bot = root.join(".bot");
    std::fs::create_dir_all(&bot).unwrap();
    std::fs::write(
        root.join(VC_CONFIG_FILE),
        "[repos]\nwork-dir = \".\"\nagent-dir = \".bot\"\n",
    )
    .unwrap();
    std::fs::write(bot.join(VC_CONFIG_FILE), BOT_DUAL).unwrap();
    // From inside .bot, the walk finds .bot's config first, and its
    // work-dir = ".." resolves to the work root.
    assert_eq!(
        find_workspace_root_from(&bot),
        Some(root.canonicalize().unwrap())
    );
    std::fs::remove_dir_all(&base).ok();
}

/// Default scope: workspace with non-empty `agent-dir` -> dual.
#[test]
fn default_scope_dual_workspace() {
    let base = ws_tempdir("default-dual");
    let root = base.join("ws");
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join(VC_CONFIG_FILE), WORK_DUAL).unwrap();
    assert_eq!(
        default_scope(Some(&root)),
        Scope(vec![Side::Work, Side::Bot])
    );
    std::fs::remove_dir_all(&base).ok();
}

/// Default scope: workspace with no `agent-dir` -> work-only.
#[test]
fn default_scope_single_repo_workspace() {
    let base = ws_tempdir("default-single");
    let root = base.join("ws");
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join(VC_CONFIG_FILE), WORK_ONLY).unwrap();
    assert_eq!(default_scope(Some(&root)), Scope(vec![Side::Work]));
    std::fs::remove_dir_all(&base).ok();
}

/// Default scope: empty `agent-dir` value treated like missing.
#[test]
fn default_scope_empty_other_repo() {
    let base = ws_tempdir("default-empty");
    let root = base.join("ws");
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(
        root.join(VC_CONFIG_FILE),
        "[repos]\nwork-dir = \".\"\nagent-dir = \"\"\n",
    )
    .unwrap();
    assert_eq!(default_scope(Some(&root)), Scope(vec![Side::Work]));
    std::fs::remove_dir_all(&base).ok();
}

/// Default scope: POR (no workspace_root) -> `Scope([Work])`.
/// `scope_to_repos` then resolves `Side::Work` to cwd's `.`.
#[test]
fn default_scope_por_returns_work() {
    assert_eq!(default_scope(None), Scope(vec![Side::Work]));
}

/// `bot_repo_path`: coherent dual workspace -> `Some(root/<bot dir>)`.
#[test]
fn bot_repo_path_dual() {
    let base = ws_tempdir("botpath-dual");
    let root = base.join("ws");
    let bot = root.join(".claude");
    std::fs::create_dir_all(&bot).unwrap();
    std::fs::write(root.join(VC_CONFIG_FILE), WORK_DUAL).unwrap();
    std::fs::write(bot.join(VC_CONFIG_FILE), BOT_DUAL).unwrap();
    assert_eq!(bot_repo_path(&root).unwrap(), Some(root.join(".claude")));
    std::fs::remove_dir_all(&base).ok();
}

/// Dual-mode entry preflight: a declared-but-missing bot dir errors
/// loudly, changing nothing.
#[test]
fn bot_repo_path_missing_dir_errors() {
    let base = ws_tempdir("botpath-nodir");
    let root = base.join("ws");
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join(VC_CONFIG_FILE), WORK_DUAL).unwrap();
    let err = bot_repo_path(&root).unwrap_err().to_string();
    assert!(err.contains("workspace incoherent"), "got: {err}");
    assert!(err.contains("does not exist"), "got: {err}");
    std::fs::remove_dir_all(&base).ok();
}

/// Dual-mode entry preflight: `[repos]` registries resolving to
/// different directories error with both sides printed.
#[test]
fn bot_repo_path_mismatched_blocks_error() {
    let base = ws_tempdir("botpath-mismatch");
    let root = base.join("ws");
    let bot = root.join(".claude");
    let other = root.join("other");
    std::fs::create_dir_all(&bot).unwrap();
    std::fs::create_dir_all(&other).unwrap();
    std::fs::write(root.join(VC_CONFIG_FILE), WORK_DUAL).unwrap();
    // The bot side claims a different bot dir than the root side.
    std::fs::write(
        bot.join(VC_CONFIG_FILE),
        "[repos]\nwork-dir = \"..\"\nagent-dir = \"../other\"\n",
    )
    .unwrap();
    let err = bot_repo_path(&root).unwrap_err().to_string();
    assert!(err.contains("workspace incoherent"), "got: {err}");
    assert!(err.contains("different directories"), "got: {err}");
    std::fs::remove_dir_all(&base).ok();
}

/// `configured_bot_dir` is the pure config read: no existence
/// check (clone resolves the destination before it exists).
#[test]
fn configured_bot_dir_no_existence_check() {
    let base = ws_tempdir("botpath-configured");
    let root = base.join("ws");
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join(VC_CONFIG_FILE), WORK_DUAL).unwrap();
    assert_eq!(
        configured_bot_dir(&root).unwrap(),
        Some(root.join(".claude"))
    );
    std::fs::remove_dir_all(&base).ok();
}

/// `bot_repo_path`: single-repo workspace (no `agent-dir`) ->
/// `None`: the caller's no-op case, not an error.
#[test]
fn bot_repo_path_single_repo_workspace() {
    let base = ws_tempdir("botpath-single");
    let root = base.join("ws");
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join(VC_CONFIG_FILE), WORK_ONLY).unwrap();
    assert_eq!(bot_repo_path(&root).unwrap(), None);
    std::fs::remove_dir_all(&base).ok();
}

/// `other_repo_path` from the work side: the far side is the bot
/// repo.
#[test]
fn other_repo_path_from_work_side() {
    let base = ws_tempdir("otherpath-work");
    let root = base.join("ws");
    let bot = root.join(".claude");
    std::fs::create_dir_all(&bot).unwrap();
    std::fs::write(root.join(VC_CONFIG_FILE), WORK_DUAL).unwrap();
    std::fs::write(bot.join(VC_CONFIG_FILE), BOT_DUAL).unwrap();
    let canon_root = root.canonicalize().unwrap();
    assert_eq!(
        other_repo_path(&root).unwrap(),
        Some(canon_root.join(".claude"))
    );
    std::fs::remove_dir_all(&base).ok();
}

/// `other_repo_path` from the bot side: the far side is the work
/// repo (the 2026-08-14 validate-desc regression: `bot_repo_path`
/// treated the bot dir as the workspace root and the coherence
/// preflight rejected it).
#[test]
fn other_repo_path_from_bot_side() {
    let base = ws_tempdir("otherpath-bot");
    let root = base.join("ws");
    let bot = root.join(".claude");
    std::fs::create_dir_all(&bot).unwrap();
    std::fs::write(root.join(VC_CONFIG_FILE), WORK_DUAL).unwrap();
    std::fs::write(bot.join(VC_CONFIG_FILE), BOT_DUAL).unwrap();
    let canon_root = root.canonicalize().unwrap();
    assert_eq!(other_repo_path(&bot).unwrap(), Some(canon_root));
    std::fs::remove_dir_all(&base).ok();
}

/// `other_repo_path`: no workspace config anywhere up the walk
/// (POR) -> `None`, the caller's no-op case.
#[test]
fn other_repo_path_por() {
    let base = ws_tempdir("otherpath-por");
    let root = base.join("ws");
    std::fs::create_dir_all(&root).unwrap();
    assert_eq!(other_repo_path(&root).unwrap(), None);
    std::fs::remove_dir_all(&base).ok();
}

/// A workspace whose configs are both in the `[workspace]` form, of
/// either generation, resolves as one in the `[repos]` form does.
#[test]
fn workspace_tables_still_resolve() {
    for (tag, work, agent) in [
        (
            "pre075",
            "[workspace]\npath = \"/\"\nother-repo = \".claude\"\n",
            "[workspace]\npath = \"/.claude\"\nother-repo = \"..\"\n",
        ),
        (
            "075x",
            "[workspace]\nwork = \"/\"\nbot = \"/.claude\"\n",
            "[workspace]\nwork = \"/\"\nbot = \"/.claude\"\n",
        ),
    ] {
        let base = ws_tempdir(&format!("workspace-{tag}"));
        let root = base.join("ws");
        let bot = root.join(".claude");
        std::fs::create_dir_all(&bot).unwrap();
        std::fs::write(root.join(VC_CONFIG_FILE), work).unwrap();
        std::fs::write(bot.join(VC_CONFIG_FILE), agent).unwrap();
        let canon = root.canonicalize().ok();
        assert_eq!(find_workspace_root_from(&root), canon, "{tag}");
        assert_eq!(find_workspace_root_from(&bot), canon, "{tag}");
        assert_eq!(bot_repo_path(&root).unwrap(), Some(bot.clone()), "{tag}");
        assert!(is_bot_dir(&bot), "{tag}");
        assert!(!is_bot_dir(&root), "{tag}");
        std::fs::remove_dir_all(&base).ok();
    }
}

/// An empty `repos.work-dir` errors: every reader would silently
/// misresolve it.
#[test]
fn empty_repos_work_rejected() {
    let base = ws_tempdir("empty-work");
    let root = base.join("ws");
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join(VC_CONFIG_FILE), "[repos]\nwork-dir = \"\"\n").unwrap();
    let err = scope_to_repos(&Scope(vec![Side::Work]), Some(&root))
        .unwrap_err()
        .to_string();
    assert!(err.contains("repos.work-dir is empty"), "got: {err}");
    std::fs::remove_dir_all(&base).ok();
}

/// A config carrying both a `[repos]` registry and stray
/// `[workspace]` keys passes: the registry drives behavior, and
/// `config check` flags the strays.
#[test]
fn legacy_guard_accepts_mixed_keys() {
    let base = ws_tempdir("legacy-mixed");
    let root = base.join("ws");
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(
        root.join(VC_CONFIG_FILE),
        "[repos]\nwork-dir = \".\"\nagent-dir = \".claude\"\n\n[workspace]\npath = \"/\"\n",
    )
    .unwrap();
    assert!(reject_legacy_config(&root).is_ok());
    std::fs::remove_dir_all(&base).ok();
}

/// A pair of configs resolves with either side's keys still under their
/// old names, and with only one side updated.
#[test]
fn old_key_names_still_resolve() {
    const OLD_WORK: &str = "[repos]\nwork = \".\"\nagent = \".claude\"\n";
    const OLDER_WORK: &str = "[repos]\nwork = \".\"\nbot = \".claude\"\n";
    const OLD_BOT: &str = "[repos]\nwork = \"..\"\nagent = \".\"\n";
    for (tag, work, agent) in [
        ("both", OLD_WORK, OLD_BOT),
        ("work", OLD_WORK, BOT_DUAL),
        ("agent", WORK_DUAL, OLD_BOT),
        ("older", OLDER_WORK, OLD_BOT),
    ] {
        let base = ws_tempdir(&format!("old-names-{tag}"));
        let root = base.join("ws");
        let bot = root.join(".claude");
        std::fs::create_dir_all(&bot).unwrap();
        std::fs::write(root.join(VC_CONFIG_FILE), work).unwrap();
        std::fs::write(bot.join(VC_CONFIG_FILE), agent).unwrap();
        assert_eq!(find_workspace_root_from(&bot), root.canonicalize().ok());
        assert_eq!(bot_repo_path(&root).unwrap(), Some(bot.clone()), "{tag}");
        assert!(is_bot_dir(&bot), "{tag}");
        std::fs::remove_dir_all(&base).ok();
    }
}

/// A config that sets a key under both names is refused, the old name
/// in the message.
#[test]
fn a_key_under_both_names_is_refused() {
    let base = ws_tempdir("both-names");
    let root = base.join("ws");
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(
        root.join(VC_CONFIG_FILE),
        "[repos]\nwork = \"..\"\nwork-dir = \".\"\n",
    )
    .unwrap();
    let err = reject_legacy_config(&root).unwrap_err().to_string();
    assert!(err.contains("old name, repos.work:"), "got: {err}");
    std::fs::remove_dir_all(&base).ok();
}

/// Coherence: a bot-side registry missing `repos.agent-dir` errors with
/// the missing-key detail, not a bare mismatch.
#[test]
fn coherence_missing_bot_key_errors() {
    let base = ws_tempdir("coh-missing-key");
    let root = base.join("ws");
    let bot = root.join(".claude");
    std::fs::create_dir_all(&bot).unwrap();
    std::fs::write(root.join(VC_CONFIG_FILE), WORK_DUAL).unwrap();
    std::fs::write(bot.join(VC_CONFIG_FILE), "[repos]\nwork-dir = \"..\"\n").unwrap();
    let err = bot_repo_path(&root).unwrap_err().to_string();
    assert!(err.contains("no `repos.agent-dir`"), "got: {err}");
    std::fs::remove_dir_all(&base).ok();
}

/// Coherence: a declared dir that doesn't exist errors with the
/// unresolvable-value detail (which key, which value).
#[test]
fn coherence_unresolvable_dir_errors() {
    let base = ws_tempdir("coh-unresolvable");
    let root = base.join("ws");
    let bot = root.join(".claude");
    std::fs::create_dir_all(&bot).unwrap();
    std::fs::write(root.join(VC_CONFIG_FILE), WORK_DUAL).unwrap();
    std::fs::write(
        bot.join(VC_CONFIG_FILE),
        "[repos]\nwork-dir = \"../missing\"\nagent-dir = \".\"\n",
    )
    .unwrap();
    let err = bot_repo_path(&root).unwrap_err().to_string();
    assert!(err.contains("repos.work-dir"), "got: {err}");
    assert!(err.contains("../missing"), "got: {err}");
    assert!(err.contains("does not resolve"), "got: {err}");
    std::fs::remove_dir_all(&base).ok();
}

/// Coherence self-identification: both sides agreeing on the same
/// *wrong* pair (root's `work-dir` naming a third dir) is caught.
#[test]
fn coherence_self_identification_errors() {
    let base = ws_tempdir("coh-selfid");
    let root = base.join("ws");
    let bot = root.join(".claude");
    let other = root.join("other");
    std::fs::create_dir_all(&bot).unwrap();
    std::fs::create_dir_all(&other).unwrap();
    // Both sides name (other, .claude), perfectly agreeing, but
    // the root's own dir is not at `work-dir`.
    std::fs::write(
        root.join(VC_CONFIG_FILE),
        "[repos]\nwork-dir = \"other\"\nagent-dir = \".claude\"\n",
    )
    .unwrap();
    std::fs::write(
        bot.join(VC_CONFIG_FILE),
        "[repos]\nwork-dir = \"../other\"\nagent-dir = \".\"\n",
    )
    .unwrap();
    let err = bot_repo_path(&root).unwrap_err().to_string();
    assert!(
        err.contains("not to the workspace root itself"),
        "got: {err}"
    );
    std::fs::remove_dir_all(&base).ok();
}

/// Coherence: absolute values are allowed (discouraged), a dual
/// workspace mixing absolute and relative spellings still agrees
/// on resolved reality.
#[test]
fn coherence_absolute_values_agree() {
    let base = ws_tempdir("coh-absolute");
    let root = base.join("ws");
    let bot = root.join(".claude");
    std::fs::create_dir_all(&bot).unwrap();
    let canon_bot = bot.canonicalize().unwrap();
    std::fs::write(
        root.join(VC_CONFIG_FILE),
        format!(
            "[repos]\nwork-dir = \".\"\nagent-dir = \"{}\"\n",
            canon_bot.display()
        ),
    )
    .unwrap();
    std::fs::write(bot.join(VC_CONFIG_FILE), BOT_DUAL).unwrap();
    assert_eq!(bot_repo_path(&root).unwrap(), Some(canon_bot));
    std::fs::remove_dir_all(&base).ok();
}

/// Side detection by self-resolution: the bot side's own config
/// (`agent-dir = "."`) names it, and the work side is not the bot side.
#[test]
fn is_bot_dir_by_self_resolution() {
    let base = ws_tempdir("selfres");
    let root = base.join("ws");
    let bot = root.join(".claude");
    std::fs::create_dir_all(&bot).unwrap();
    std::fs::write(root.join(VC_CONFIG_FILE), WORK_DUAL).unwrap();
    std::fs::write(bot.join(VC_CONFIG_FILE), BOT_DUAL).unwrap();
    assert!(is_bot_dir(&bot));
    assert!(!is_bot_dir(&root));
    std::fs::remove_dir_all(&base).ok();
}

/// `bot_repo_path`: no `.vc-config.toml` at all (POR) -> `None`.
#[test]
fn bot_repo_path_no_config() {
    let base = ws_tempdir("botpath-por");
    let root = base.join("ws");
    std::fs::create_dir_all(&root).unwrap();
    assert_eq!(bot_repo_path(&root).unwrap(), None);
    std::fs::remove_dir_all(&base).ok();
}

/// `scope_to_repos`: dual workspace resolves to root + root/<bot dir>.
#[test]
fn scope_to_repos_dual() {
    let base = ws_tempdir("repos-dual");
    let root = base.join("ws");
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join(VC_CONFIG_FILE), WORK_DUAL).unwrap();
    let repos = scope_to_repos(&Scope(vec![Side::Work, Side::Bot]), Some(&root)).unwrap();
    assert_eq!(repos, vec![root.clone(), root.join(".claude")]);
    std::fs::remove_dir_all(&base).ok();
}

/// `scope_to_repos`: work-only inside a workspace yields just root.
#[test]
fn scope_to_repos_work_only() {
    let base = ws_tempdir("repos-work");
    let root = base.join("ws");
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join(VC_CONFIG_FILE), WORK_DUAL).unwrap();
    let repos = scope_to_repos(&Scope(vec![Side::Work]), Some(&root)).unwrap();
    assert_eq!(repos, vec![root.clone()]);
    std::fs::remove_dir_all(&base).ok();
}

/// The write resolver's `Sides`: from the root or from the agent
/// repo, `-s b` is the pair in work-then-agent order, and `-s a`
/// the agent repo alone.
#[test]
fn resolve_scoped_repos_sides_from_either_repo() {
    let base = ws_tempdir("write-sides");
    let root = base.join("ws");
    let bot = root.join(".claude");
    std::fs::create_dir_all(&bot).unwrap();
    std::fs::write(root.join(VC_CONFIG_FILE), WORK_DUAL).unwrap();
    std::fs::write(
        bot.join(VC_CONFIG_FILE),
        "[repos]\nwork-dir = \"..\"\nagent-dir = \".\"\n",
    )
    .unwrap();
    let croot = root.canonicalize().unwrap();
    let both = RepoScope::Sides(Scope(vec![Side::Work, Side::Bot]));
    for start in [&root, &bot] {
        let repos = resolve_scoped_repos(&both, Some(start)).unwrap();
        assert_eq!(
            repos,
            vec![croot.clone(), croot.join(".claude")],
            "from {start:?}"
        );
    }
    let agent = RepoScope::Sides(Scope(vec![Side::Bot]));
    let repos = resolve_scoped_repos(&agent, Some(&bot)).unwrap();
    assert_eq!(repos, vec![croot.join(".claude")]);
    std::fs::remove_dir_all(&base).ok();
}

/// The write resolver's `Sides` outside any workspace is an error
/// naming `-s p`, never a silent single repo.
#[test]
fn resolve_scoped_repos_sides_outside_a_workspace_errors() {
    let base = ws_tempdir("write-sides-por");
    let dir = base.join("plain");
    std::fs::create_dir_all(&dir).unwrap();
    let work = RepoScope::Sides(Scope(vec![Side::Work]));
    let err = resolve_scoped_repos(&work, Some(&dir))
        .unwrap_err()
        .to_string();
    assert!(err.starts_with("-s w:"), "{err}");
    assert!(err.contains("`-s p`"), "{err}");
    std::fs::remove_dir_all(&base).ok();
}

/// The write resolver's `Por` refuses either side of a dual
/// workspace, naming the side and its scope, and takes a plain
/// repo, under a workspace's tree or not, as itself.
#[test]
fn resolve_scoped_repos_por_refuses_a_side_and_takes_a_plain_repo() {
    let base = ws_tempdir("write-por");
    let root = base.join("ws");
    let bot = root.join(".claude");
    let other = root.join("tmp").join("other");
    let plain = base.join("plain");
    for d in [&bot, &other, &plain] {
        std::fs::create_dir_all(d).unwrap();
    }
    std::fs::write(root.join(VC_CONFIG_FILE), WORK_DUAL).unwrap();
    std::fs::write(
        bot.join(VC_CONFIG_FILE),
        "[repos]\nwork-dir = \"..\"\nagent-dir = \".\"\n",
    )
    .unwrap();

    let err = resolve_scoped_repos(&RepoScope::Por, Some(&root))
        .unwrap_err()
        .to_string();
    assert!(
        err.contains("the work side") && err.contains("`-s w`"),
        "{err}"
    );
    let err = resolve_scoped_repos(&RepoScope::Por, Some(&bot))
        .unwrap_err()
        .to_string();
    assert!(
        err.contains("the agent side") && err.contains("`-s a`"),
        "{err}"
    );

    // A single-repo workspace, a work config with no agent, is a
    // plain repo for `p`, as `FixturePor` lays one out.
    let solo = base.join("solo");
    std::fs::create_dir_all(&solo).unwrap();
    std::fs::write(solo.join(VC_CONFIG_FILE), WORK_ONLY).unwrap();
    for d in [&other, &plain, &solo] {
        let repos = resolve_scoped_repos(&RepoScope::Por, Some(d)).unwrap();
        assert_eq!(repos, vec![d.canonicalize().unwrap()], "{d:?}");
    }
    let err = resolve_scoped_repos(&RepoScope::Por, Some(&base.join("missing")))
        .unwrap_err()
        .to_string();
    assert!(err.starts_with("-R "), "{err}");
    std::fs::remove_dir_all(&base).ok();
}

/// The default scope, `-s` not given: `b` from anywhere in either side
/// of a dual workspace, `w` where the command's dual default is `w`,
/// and `p` from a repo nested in the workspace's tree that is neither
/// side, a single-repo workspace, a plain directory, and a path that
/// does not exist, so a default never reaches past the repo it runs in.
#[test]
fn default_repo_scope_is_b_in_a_side_and_p_elsewhere() {
    let base = ws_tempdir("default-scope");
    let root = base.join("ws");
    let bot = root.join(".claude");
    let src = root.join("src");
    let nested = root.join("tmp").join("nested");
    let solo = base.join("solo");
    let plain = base.join("plain");
    for d in [&bot, &src, &nested, &solo, &plain] {
        std::fs::create_dir_all(d).unwrap();
    }
    for d in [&root, &bot, &nested, &solo, &plain] {
        std::fs::create_dir_all(d.join(".jj")).unwrap();
    }
    std::fs::write(root.join(VC_CONFIG_FILE), WORK_DUAL).unwrap();
    std::fs::write(
        bot.join(VC_CONFIG_FILE),
        "[repos]\nwork-dir = \"..\"\nagent-dir = \".\"\n",
    )
    .unwrap();
    std::fs::write(solo.join(VC_CONFIG_FILE), WORK_ONLY).unwrap();

    let both = [Side::Work, Side::Bot];
    for start in [&root, &bot, &src] {
        assert_eq!(
            default_repo_scope(Some(start), &both),
            RepoScope::Sides(Scope(both.to_vec())),
            "from {start:?}"
        );
    }
    assert_eq!(
        default_repo_scope(Some(&root), &[Side::Work]),
        RepoScope::Sides(Scope(vec![Side::Work]))
    );
    for start in [&nested, &solo, &plain, &base.join("missing")] {
        assert_eq!(
            default_repo_scope(Some(start), &both),
            RepoScope::Por,
            "from {start:?}"
        );
    }
    assert_eq!(
        scope_or_default(Some(&RepoScope::Por), Some(&root), "t"),
        RepoScope::Por,
        "a given scope is kept"
    );
    std::fs::remove_dir_all(&base).ok();
}

/// `scope_to_repos`: work-only with POR -> cwd `.`.
#[test]
fn scope_to_repos_work_por() {
    let repos = scope_to_repos(&Scope(vec![Side::Work]), None).unwrap();
    assert_eq!(repos, vec![PathBuf::from(".")]);
}

/// `scope_to_repos`: bot in POR errors with the documented message.
#[test]
fn scope_to_repos_bot_por_errors() {
    let err = scope_to_repos(&Scope(vec![Side::Bot]), None)
        .unwrap_err()
        .to_string();
    assert!(err.contains("not in a vc-x1 workspace"), "got: {err}");
}

/// `scope_to_repos`: bot in single-repo workspace errors.
#[test]
fn scope_to_repos_bot_single_repo_errors() {
    let base = ws_tempdir("repos-bot-single");
    let root = base.join("ws");
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join(VC_CONFIG_FILE), WORK_ONLY).unwrap();
    let err = scope_to_repos(&Scope(vec![Side::Bot]), Some(&root))
        .unwrap_err()
        .to_string();
    assert!(err.contains("no bot repo configured"), "got: {err}");
    std::fs::remove_dir_all(&base).ok();
}

/// `resolve_repos`: no flags -> today's `["."]` default.
#[test]
fn resolve_repos_no_flags_defaults_to_dot() {
    let repos = resolve_repos(None, None).unwrap();
    assert_eq!(repos, vec![PathBuf::from(".")]);
}

/// `resolve_repos`: `-R <path>` alone -> `[path]`, workspace context not consulted.
#[test]
fn resolve_repos_repo_only_returns_path() {
    let p = PathBuf::from("/some/repo");
    let repos = resolve_repos(Some(&p), None).unwrap();
    assert_eq!(repos, vec![p]);
}

/// `resolve_repos`: `-R <ws> -s work,bot` composes, the path is the
/// workspace root, the roles are resolved within it.
#[test]
fn resolve_repos_repo_plus_scope_uses_path_as_workspace_root() {
    let base = ws_tempdir("resolve-compose");
    let root = base.join("ws");
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join(VC_CONFIG_FILE), WORK_DUAL).unwrap();
    let scope = Scope(vec![Side::Work, Side::Bot]);
    let repos = resolve_repos(Some(&root), Some(&scope)).unwrap();
    assert_eq!(repos, vec![root.clone(), root.join(".claude")]);
    std::fs::remove_dir_all(&base).ok();
}

/// `resolve_repos`: `-R <ws> -s bot` composes to just the bot side.
#[test]
fn resolve_repos_repo_plus_scope_bot_only() {
    let base = ws_tempdir("resolve-compose-bot");
    let root = base.join("ws");
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join(VC_CONFIG_FILE), WORK_DUAL).unwrap();
    let scope = Scope(vec![Side::Bot]);
    let repos = resolve_repos(Some(&root), Some(&scope)).unwrap();
    assert_eq!(repos, vec![root.join(".claude")]);
    std::fs::remove_dir_all(&base).ok();
}

/// `configured_agent_repo` is a pure config read: the key when it is
/// there, `None` when it is not, which is what a workspace created
/// before the key looks like.
#[test]
fn configured_agent_repo_reads_the_key_or_none() {
    let base = ws_tempdir("agent-repo-key");
    let root = base.join("ws");
    std::fs::create_dir_all(&root).unwrap();

    std::fs::write(root.join(VC_CONFIG_FILE), WORK_DUAL).unwrap();
    assert_eq!(configured_agent_repo(&root).unwrap(), None);

    let with_key = format!("{WORK_DUAL}\n[remote]\nagent-repo = \"ws.agent-session\"\n");
    std::fs::write(root.join(VC_CONFIG_FILE), with_key).unwrap();
    assert_eq!(
        configured_agent_repo(&root).unwrap().as_deref(),
        Some("ws.agent-session")
    );

    std::fs::remove_dir_all(&base).ok();
}

/// The ids `jj log --no-graph` prints for `revset` in `repo`, newest
/// first, with `-n` when `limit` is given: what [`revset_ids`] is to
/// equal.
fn jj_ids(repo: &Path, revset: &str, limit: Option<usize>) -> Vec<String> {
    let n = limit.map(|n| n.to_string());
    let mut args = vec![
        "log",
        "--no-graph",
        "-r",
        revset,
        "-T",
        "commit_id ++ \"\\n\"",
    ];
    if let Some(n) = &n {
        args.extend(["-n", n]);
    }
    crate::test_helpers::jj_ok(repo, &args)
        .lines()
        .map(str::to_string)
        .collect()
}

/// The ids [`revset_ids`] returns for `revset` in `repo`, as hex.
fn our_ids(repo: &Path, revset: &str, limit: Option<usize>) -> Result<Vec<String>, String> {
    let (workspace, loaded) = load_repo(repo).map_err(|e| e.to_string())?;
    revset_ids(&workspace, &loaded, revset, limit)
        .map(|ids| ids.iter().map(|id| id.hex()).collect())
        .map_err(|e| e.to_string())
}

/// A work repo with a line of three commits above `main` and a side
/// commit off the first, so a range, a union, and a difference each
/// select a different set.
fn revset_fixture(tag: &str) -> crate::test_helpers::Fixture {
    use crate::test_helpers::jj_ok;
    let fx = crate::test_helpers::Fixture::new(tag);
    for name in ["one", "two", "three"] {
        std::fs::write(fx.work.join(format!("{name}.txt")), name).expect("write");
        jj_ok(&fx.work, &["commit", "-m", &format!("feat: {name}")]);
    }
    jj_ok(&fx.work, &["new", "@---", "-m", "feat: side"]);
    std::fs::write(fx.work.join("side.txt"), "side").expect("write");
    jj_ok(&fx.work, &["bookmark", "create", "side", "-r", "@"]);
    jj_ok(
        &fx.work,
        &[
            "new",
            "description(substring:\"feat: three\")",
            "-m",
            "feat: top",
        ],
    );
    fx
}

/// `-r` is a jj revset: each form selects the commits `jj log
/// --no-graph` prints for it, in the same order, the operators, the
/// functions, the aliases jj ships, and `mine()` among them.
#[test]
fn revset_ids_are_jj_logs() {
    let fx = revset_fixture("revset-ids");
    for revset in [
        "@",
        "@-",
        "::@",
        "@::",
        "@---::@",
        "@---..@",
        "..@",
        "@-..",
        "side..@",
        "side | @",
        "::@ & ::side",
        "::@ ~ ::side",
        "~::@",
        "side-",
        "side-+",
        "all()",
        "none()",
        "root()",
        "bookmarks()",
        "heads(all())",
        "description(substring:\"side\")",
        "trunk()",
        "immutable()",
        "mutable()",
        "mine()",
        "mine() & ::@",
    ] {
        assert_eq!(
            our_ids(&fx.work, revset, None).expect(revset),
            jj_ids(&fx.work, revset, None),
            "{revset}"
        );
    }
}

/// `-n` caps the list at the revset's first commits, as `jj log -n`
/// does, and a lone commit is one commit whatever `-n` is.
#[test]
fn a_limit_caps_the_revset_as_jj_log_does() {
    let fx = revset_fixture("revset-limit");
    for (revset, limit) in [
        ("::@", 2),
        ("::@", 1),
        ("all()", 3),
        ("@", 4),
        ("none()", 2),
    ] {
        assert_eq!(
            our_ids(&fx.work, revset, Some(limit)).expect(revset),
            jj_ids(&fx.work, revset, Some(limit)),
            "{revset} -n {limit}"
        );
    }
    assert_eq!(our_ids(&fx.work, "@", Some(4)).expect("@").len(), 1);
    assert_eq!(our_ids(&fx.work, "::@", Some(0)).expect("::@").len(), 0);
}

/// The notation of vc-x1's own is gone: `..@..` is jj's syntax error,
/// and a name no commit has is jj's error too.
#[test]
fn a_revset_jj_refuses_is_refused() {
    let fx = revset_fixture("revset-refused");
    let err = our_ids(&fx.work, "..@..", None).unwrap_err();
    assert!(
        err.contains("Syntax error") || err.contains("expected"),
        "{err}"
    );
    let err = our_ids(&fx.work, "no-such-bookmark", None).unwrap_err();
    assert!(err.contains("no-such-bookmark"), "{err}");
}
