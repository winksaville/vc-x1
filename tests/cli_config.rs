//! CLI subprocess tests for `config`: pin the schema it prints, its
//! target (`-s` / `--file`), and `check config`'s unknown-key check.

mod common;

use common::{CliFixture, run_err, run_ok};

/// `vc-x1 config` (default target `work,agent`) prints what each
/// repo's config may hold, with no workspace as the `.md` entries
/// `init` writes, at sample values. The user-only `[default]` and
/// `[repo]` tables are not among them (the user config is reached only
/// by path).
#[test]
fn cli_config_default() {
    let fx = CliFixture::new("config-default");
    let out = run_ok(fx.cmd().current_dir(&fx.base).arg("config"));
    let stdout = String::from_utf8_lossy(&out.stdout);
    for named in [
        "\nThe work repo's `<root>/.vc-config.md`, ",
        "\nThe agent repo's `<root>/<agent-dir>/.vc-config.md`, ",
    ] {
        assert!(stdout.contains(named), "no {named}: {stdout}");
    }
    for line in [
        "## [repos]",
        "agent = \".agent-session\"",
        "agent = \".\"",
        "  - default: 68",
        "# col-width = 68",
    ] {
        assert!(stdout.lines().any(|l| l == line), "no {line}: {stdout}");
    }
    assert!(!stdout.contains("[default]"), "got: {stdout}");
    assert!(!stdout.contains("[repo]"), "got: {stdout}");
}

/// `config -s work` prints what the work repo's config may hold alone:
/// nothing of the agent repo's, and no user-only `[default]` table.
#[test]
fn cli_config_work_target() {
    let fx = CliFixture::new("config-work-target");
    let out = run_ok(
        fx.cmd()
            .current_dir(&fx.base)
            .arg("config")
            .args(["-s", "work"]),
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("\nThe work repo's `"), "got: {stdout}");
    assert!(!stdout.contains("\nThe agent repo's `"), "got: {stdout}");
    assert_eq!(stdout.matches("\n## [repos]\n").count(), 1);
    assert!(stdout.contains("\n# col-width = 68\n"), "got: {stdout}");
    assert!(!stdout.contains("[default]"), "got: {stdout}");
}

/// `config --file <path>` prints the whole schema, a `.toml` path's as
/// `#` lines: a path does not say which repo's config it is, so every
/// home's keys show under a divider that is just the path: the user-only `[default]` section and
/// the workspace `[repos]` section all appear.
/// The user config has no keyword: the path is the way in.
#[test]
fn cli_config_user_path() {
    let fx = CliFixture::new("config-user-path");
    let user_cfg = fx.home.join(".config").join("vc-x1").join("config.toml");
    let out = run_ok(
        fx.cmd()
            .current_dir(&fx.base)
            .arg("config")
            .arg("--file")
            .arg(&user_cfg),
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains(&format!("# -- {} --", user_cfg.display())),
        "got: {stdout}"
    );
    assert!(stdout.contains("[default]"), "got: {stdout}");
    assert!(
        stdout.contains("account = \"work\"   # example"),
        "got: {stdout}"
    );
    assert!(stdout.contains("[repos]"), "got: {stdout}");
}

/// `check config` against a clean single-repo workspace (a
/// valid `[agent-session].col-width`) exits 0: the work side checks
/// out and the absent bot side is skipped with a note.
#[test]
fn cli_config_validate_clean() {
    let fx = CliFixture::new("config-validate-clean");
    std::fs::write(
        fx.base.join(".vc-config.toml"),
        "[repos]\nwork = \".\"\n\n[agent-session]\ncol-width = 40\n",
    )
    .expect("write vc-config");
    let out = run_ok(fx.cmd().current_dir(&fx.base).args(["check", "config"]));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("0 problem(s) found"), "got: {stdout}");
    assert!(
        stdout.contains("key(s) and"),
        "the summary counts what it checked: {stdout}"
    );
    assert!(stdout.contains("no bot repo configured"), "got: {stdout}");
}

/// `check config` against a workspace config with typo'd keys
/// exits non-zero and names each unknown key.
#[test]
fn cli_config_validate_unknown() {
    let fx = CliFixture::new("config-validate-unknown");
    std::fs::write(
        fx.base.join(".vc-config.toml"),
        "[repos]\nwork = \".\"\n\n[agent-session]\ncol-widht = \
         40\n\n[agent-session]\nresult-line = 3\n",
    )
    .expect("write vc-config");
    let out = run_err(fx.cmd().current_dir(&fx.base).args(["check", "config"]));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("agent-session.col-widht"), "got: {stderr}");
    assert!(stderr.contains("2 problem(s) found"), "got: {stderr}");
}

/// `check config <path>` against a user config using the
/// dynamic `repo.category.<cat>` family exits 0: a path target
/// validates against the whole schema, and the placeholder matches
/// the concrete `remote` segment.
#[test]
fn cli_config_validate_dynamic_ok() {
    let fx = CliFixture::new("config-validate-dynamic");
    let cfg_dir = fx.home.join(".config").join("vc-x1");
    std::fs::create_dir_all(&cfg_dir).expect("mkdir config dir");
    let user_cfg = cfg_dir.join("config.toml");
    std::fs::write(
        &user_cfg,
        "[repo.category]\nremote = \"foo\"\n\n[default]\naccount = \"x\"\n",
    )
    .expect("write user config");
    let out = run_ok(
        fx.cmd()
            .current_dir(&fx.base)
            .args(["check", "config"])
            .arg("--file")
            .arg(&user_cfg),
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("0 problem(s) found"), "got: {stdout}");
}

/// The old `config --validate` spelling is clap's unexpected argument,
/// not a silent print of the schema.
#[test]
fn cli_config_validate_flag_is_unknown() {
    let fx = CliFixture::new("config-validate-unknown");
    let out = run_err(
        fx.cmd()
            .current_dir(&fx.base)
            .arg("config")
            .arg("--validate"),
    );
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("unexpected argument"), "got: {stderr}");
}
