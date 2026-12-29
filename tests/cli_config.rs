//! CLI subprocess tests for `config`: `current` printing the files,
//! `default` a config at its defaults, `merge` a config over them, and
//! `config check`'s target (`-s` / a path) and its checks.

mod common;

use common::{CliFixture, run_err, run_ok};

/// `config default` prints one config with every key at its default,
/// reading no file, a repo's in markdown and the user config in TOML,
/// and a scope naming two configs is an error.
#[test]
fn cli_config_default_by_scope() {
    let fx = CliFixture::new("config-default-scope");
    let default = |args: &[&str]| {
        let out = run_ok(
            fx.cmd()
                .current_dir(&fx.base)
                .args(["config", "default"])
                .args(args),
        );
        String::from_utf8_lossy(&out.stdout).into_owned()
    };

    // A table the config may not hold has no header line. The history
    // at the end may name it in prose.
    let has_table = |text: &str, table: &str| text.lines().any(|l| l == format!("[{table}]"));

    let work = default(&[]);
    assert!(
        work.contains("\nThe keys a work repo's `.vc-config.md` may hold, each at its default, "),
        "{work}"
    );
    for line in ["## [repos]", "# work-dir = \".\"", "col-width = 68"] {
        assert!(work.lines().any(|l| l == line), "no {line}: {work}");
    }
    assert!(!has_table(&work, "default"), "{work}");

    let agent = default(&["-s", "agent"]);
    assert!(!has_table(&agent, "agent-session"), "{agent}");

    let user = default(&["-s", "user"]);
    assert!(user.starts_with("# vc-x1 user config\n"), "{user}");
    assert!(user.contains("\n[default]\n"), "{user}");
    assert!(!has_table(&user, "repos"), "{user}");
    for (text, heading) in [
        (&work, "## History"),
        (&agent, "## History"),
        (&user, "# History"),
    ] {
        assert!(text.lines().any(|l| l == heading), "no {heading}: {text}");
    }

    for many in ["b", "all"] {
        let out = run_err(
            fx.cmd()
                .current_dir(&fx.base)
                .args(["config", "default", "-s", many]),
        );
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(
            stderr.contains("config default: the scope names "),
            "{stderr}"
        );
    }
}

/// `config check` names the command that prints the history when a key
/// is unknown, and says nothing of it when none is.
#[test]
fn cli_config_check_names_the_history() {
    let fx = CliFixture::new("config-check-history");
    let work = fx.base.join(".vc-config.toml");
    let hint = "config merge` prints the history";

    std::fs::write(&work, "[repos]\nwork-dir = \".\"\n").expect("write work config");
    let out = run_ok(
        fx.cmd()
            .current_dir(&fx.base)
            .args(["config", "check", "-s", "work"]),
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(!stdout.contains(hint), "{stdout}");

    std::fs::write(
        &work,
        "[repos]\nwork-dir = \".\"\n\n[family]\nmember = \"x\"\n",
    )
    .expect("write work config");
    let out = run_err(
        fx.cmd()
            .current_dir(&fx.base)
            .args(["config", "check", "-s", "work"]),
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains(hint), "{stdout}");
}

/// A config that uses a key's old name still works. The run warns of it
/// once, `config check` makes it a problem, and `config merge` prints the
/// value under the new name. The file is not changed.
#[test]
fn cli_config_reads_old_key_names() {
    let fx = CliFixture::new("config-old-names");
    let work = fx.base.join(".vc-config.toml");
    let old = "[repos]\nwork = \".\"\n\n[bot-session]\ncol-width = 40\n";
    std::fs::write(&work, old).expect("write work config");
    let in_base = |args: &[&str]| {
        let mut cmd = fx.cmd();
        cmd.current_dir(&fx.base).args(args);
        cmd
    };

    let out = run_ok(&mut in_base(&["config", "merge"]));
    let merged = String::from_utf8_lossy(&out.stdout);
    for line in ["work-dir = \".\"", "col-width = 40"] {
        assert!(merged.lines().any(|l| l == line), "no {line}: {merged}");
    }
    assert!(
        !merged.contains("# not one of this config's keys"),
        "{merged}"
    );
    let stderr = String::from_utf8_lossy(&out.stderr);
    let renamed = "repos.work is now repos.work-dir";
    assert_eq!(stderr.matches(renamed).count(), 1, "{stderr}");
    assert!(
        stderr.contains("bot-session.col-width is now agent-session.col-width"),
        "{stderr}"
    );

    let out = run_err(&mut in_base(&["config", "check", "-s", "work"]));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(stderr.matches(renamed).count(), 1, "{stderr}");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("summary: 2 problem(s)"), "{stdout}{stderr}");

    let read = std::fs::read_to_string(&work).expect("read work config");
    assert_eq!(read, old, "the file is left as it was");
}

/// `config merge` prints a config's values over the defaults, a key it
/// may not hold kept under a comment, a path merging that file, and a
/// config that does not exist merging to `config default`'s file.
#[test]
fn cli_config_merge() {
    let fx = CliFixture::new("config-merge");
    let run = |args: &[&str]| {
        let out = run_ok(fx.cmd().current_dir(&fx.base).args(args));
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    let work = fx.base.join(".vc-config.toml");
    std::fs::write(
        &work,
        "[repos]\nwork-dir = \".\"\n\n[agent-session]\ncol-width = 40\nbogus = 1\n",
    )
    .expect("write work config");

    let merged = run(&["config", "merge"]);
    assert!(
        merged.contains(&format!("`{}`'s values over the defaults", work.display())),
        "{merged}"
    );
    for line in ["work-dir = \".\"", "col-width = 40", "result-lines = 10"] {
        assert!(merged.lines().any(|l| l == line), "no {line}: {merged}");
    }
    assert!(
        merged.contains("\n# not one of this config's keys\nbogus = 1\n"),
        "{merged}"
    );

    let other = fx.base.join("other.toml");
    std::fs::write(&other, "[agent-session]\ncol-width = 30\n").expect("write other");
    let merged = run(&["config", "merge", "-s", "w", other.to_str().unwrap()]);
    assert!(merged.lines().any(|l| l == "col-width = 30"), "{merged}");

    assert_eq!(
        run(&["config", "merge", "-s", "user"]),
        run(&["config", "default", "-s", "user"]),
        "no user config merges to the defaults"
    );
    let user_dir = fx.home.join(".config").join("vc");
    std::fs::create_dir_all(&user_dir).expect("mkdir user config dir");
    std::fs::write(
        user_dir.join("config.toml"),
        "[default]\naccount = \"me\"\nzzz = true\n",
    )
    .expect("write user config");
    let merged = run(&["config", "merge", "-s", "user"]);
    assert!(merged.lines().any(|l| l == "account = \"me\""), "{merged}");
    assert!(
        merged.contains("\n# not one of this config's keys\nzzz = true\n"),
        "{merged}"
    );

    let out = run_err(
        fx.cmd()
            .current_dir(&fx.base)
            .args(["config", "merge", "nosuch.toml"]),
    );
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("nosuch.toml"), "{stderr}");
}

/// A user config in `~/.config/vc-x1` alone, its place before 0.87.22,
/// is read, with one warning, by `init`'s bare `--local-remotes` too,
/// and once there is one in `~/.config/vc` that alone is read, with no
/// warning.
#[test]
fn cli_config_in_the_old_place_is_warned_of() {
    let fx = CliFixture::new("config-old-place");
    let write = |name: &str, remotes: &str| {
        let dir = fx.home.join(".config").join(name);
        std::fs::create_dir_all(&dir).expect("mkdir user config dir");
        let text = format!("[default]\nlocal-remotes = \"~/{remotes}\"\n");
        std::fs::write(dir.join("config.toml"), text).expect("write user config");
    };
    let merge = || {
        let out = run_ok(
            fx.cmd()
                .current_dir(&fx.base)
                .args(["config", "merge", "-s", "user"]),
        );
        (
            String::from_utf8_lossy(&out.stdout).into_owned(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
        )
    };
    write("vc-x1", "old-remotes");
    let (stdout, stderr) = merge();
    assert!(stdout.contains("~/old-remotes"), "it is read: {stdout}");
    assert_eq!(stderr.matches("its old place").count(), 1, "{stderr}");
    run_ok(
        fx.cmd()
            .current_dir(&fx.base)
            .args(["init", "ws", "--local-remotes"]),
    );
    assert!(fx.home.join("old-remotes").join("ws.git").is_dir());
    write("vc", "new-remotes");
    let (stdout, stderr) = merge();
    assert!(stdout.contains("~/new-remotes"), "{stdout}");
    assert!(!stdout.contains("old-remotes"), "not joined: {stdout}");
    assert!(!stderr.contains("its old place"), "{stderr}");
}

/// `config check` against a clean single-repo workspace (a
/// valid `[agent-session].col-width`) exits 0: the work side, the
/// default, checks out, a line naming the file and an indented one its
/// counts, and with `-s b` the absent agent side is skipped with a note.
#[test]
fn cli_config_validate_clean() {
    let fx = CliFixture::new("config-validate-clean");
    std::fs::write(
        fx.base.join(".vc-config.toml"),
        "[repos]\nwork-dir = \".\"\n\n[agent-session]\ncol-width = 40\n\n[config]\nmin-vc-version = \"0.87.22\"\n",
    )
    .expect("write vc-config");
    let out = run_ok(fx.cmd().current_dir(&fx.base).args(["config", "check"]));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("0 problem(s) found"), "got: {stdout}");
    assert!(
        stdout.contains("key(s) and"),
        "the summary counts what it checked: {stdout}"
    );
    assert!(
        !stdout.contains("no agent repo configured"),
        "got: {stdout}"
    );
    let file = fx.base.join(".vc-config.toml");
    let per_file = format!(
        "config check: work config {}\n  0 problem(s) found, 3 key(s) and",
        file.display()
    );
    assert!(stdout.contains(&per_file), "the file's two lines: {stdout}");
    assert!(
        stdout.contains("config check summary: 0 problem(s) found, 1 file(s), 3 key(s)"),
        "the total follows: {stdout}"
    );
    let out = run_ok(
        fx.cmd()
            .current_dir(&fx.base)
            .args(["config", "check", "-s", "b"]),
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("no agent repo configured"), "got: {stdout}");
}

/// Without `-s` or a path, each verb takes its own key,
/// `config.check.scope` or `config.default.scope`: the work config's, else
/// the user config's, else `work`, and a value that is no scope is an
/// error naming the key.
#[test]
fn cli_config_scope_is_configured() {
    let fx = CliFixture::new("config-scope-key");
    let work_cfg = fx.base.join(".vc-config.toml");
    let user_dir = fx.home.join(".config").join("vc");
    std::fs::create_dir_all(&user_dir).expect("mkdir user config dir");
    let user_cfg = user_dir.join("config.toml");
    let both = |fx: &common::CliFixture| {
        let out = run_ok(fx.cmd().current_dir(&fx.base).args(["config", "check"]));
        String::from_utf8_lossy(&out.stdout).contains("no agent repo configured")
    };

    std::fs::write(&work_cfg, "[repos]\nwork-dir = \".\"\n").expect("write work config");
    assert!(!both(&fx), "no key: the work side alone");

    std::fs::write(&user_cfg, "[config.check]\nscope = \"b\"\n").expect("write user config");
    assert!(both(&fx), "the user config's b: both sides");

    std::fs::write(
        &work_cfg,
        "[repos]\nwork-dir = \".\"\n\n[config.check]\nscope = \"w\"\n",
    )
    .expect("write work config");
    assert!(!both(&fx), "the work config's w wins over the user's b");

    std::fs::write(
        &work_cfg,
        "[repos]\nwork-dir = \".\"\n\n[config.default]\nscope = \"x\"\n",
    )
    .expect("write work config");
    let out = run_err(fx.cmd().current_dir(&fx.base).args(["config", "default"]));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("config.default.scope in the workspace config"),
        "got: {stderr}"
    );
}

/// `config check` against a workspace config with typo'd keys
/// exits non-zero and names each unknown key.
#[test]
fn cli_config_validate_unknown() {
    let fx = CliFixture::new("config-validate-unknown");
    std::fs::write(
        fx.base.join(".vc-config.toml"),
        "[repos]\nwork-dir = \".\"\n\n[agent-session]\ncol-widht = \
         40\n\n[agent-session]\nresult-line = 3\n",
    )
    .expect("write vc-config");
    let out = run_err(fx.cmd().current_dir(&fx.base).args(["config", "check"]));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("agent-session.col-widht"), "got: {stderr}");
    assert!(
        stderr.contains("  warn: work config"),
        "a finding is indented under its file: {stderr}"
    );
    assert!(
        !stderr.contains("error:"),
        "the summary says it, no error line after: {stderr}"
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains("config check summary: 2 problem(s) found"),
        "got: {stdout}"
    );
}

/// `config check <path>` against a user config using the
/// dynamic `repo.category.<cat>` family exits 0: a path target
/// validates against the whole schema, and the placeholder matches
/// the concrete `remote` segment.
#[test]
fn cli_config_validate_dynamic_ok() {
    let fx = CliFixture::new("config-validate-dynamic");
    let cfg_dir = fx.home.join(".config").join("vc");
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
            .args(["config", "check"])
            .arg(&user_cfg),
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("0 problem(s) found"), "got: {stdout}");
}

/// `config check` takes any number of paths, each reported under its
/// own heading, and one that is not there is a finding, not a skip.
#[test]
fn cli_config_check_takes_paths() {
    let fx = CliFixture::new("config-check-paths");
    let a = fx.base.join("a.toml");
    let b = fx.base.join("b.toml");
    std::fs::write(&a, "[default]\naccount = \"x\"\n").expect("write a");
    std::fs::write(&b, "[default]\naccount = \"y\"\n").expect("write b");
    let out = run_ok(
        fx.cmd()
            .current_dir(&fx.base)
            .args(["config", "check"])
            .arg(&a)
            .arg(&b),
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    for path in [&a, &b] {
        let heading = format!("config check: config file {}\n", path.display());
        assert!(stdout.contains(&heading), "{}: {stdout}", path.display());
    }
    assert!(
        stdout.contains("config check summary: 0 problem(s) found, 2 file(s)"),
        "got: {stdout}"
    );
    let out = run_err(
        fx.cmd()
            .current_dir(&fx.base)
            .args(["config", "check", "nosuch.toml"]),
    );
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("nosuch.toml: not found"), "got: {stderr}");
}

/// `--file`, the path's flag before 0.87.7, is clap's error on both
/// verbs, the path being a positional.
#[test]
fn cli_config_file_flag_is_gone() {
    let fx = CliFixture::new("config-file-flag");
    for verb in ["current", "check"] {
        let out = run_err(
            fx.cmd()
                .current_dir(&fx.base)
                .args(["config", verb, "--file", "x"]),
        );
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(stderr.contains("unexpected argument"), "{verb}: {stderr}");
    }
}

/// The old `config --validate` spelling is clap's unexpected argument,
/// not a silent print.
#[test]
fn cli_config_validate_flag_is_unknown() {
    let fx = CliFixture::new("config-validate-unknown");
    let out = run_err(
        fx.cmd()
            .current_dir(&fx.base)
            .args(["config", "current"])
            .arg("--validate"),
    );
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("unexpected argument"), "got: {stderr}");
}

/// `config current` prints a file as it is written, one file bare and
/// several each under a heading naming it, and alone the work repo's.
#[test]
fn cli_config_current_prints_the_files() {
    let fx = CliFixture::new("config-current-files");
    let a = fx.base.join("a.toml");
    let b = fx.base.join("b.toml");
    std::fs::write(&a, "# a\n[default]\naccount = \"x\"\n").expect("write a");
    std::fs::write(&b, "# b\n").expect("write b");

    let out = run_ok(
        fx.cmd()
            .current_dir(&fx.base)
            .args(["config", "current"])
            .arg(&a),
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(
        stdout, "# a\n[default]\naccount = \"x\"\n",
        "one file, as written"
    );

    let out = run_ok(
        fx.cmd()
            .current_dir(&fx.base)
            .args(["config", "current"])
            .arg(&a)
            .arg(&b),
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    for (path, first) in [(&a, "# a"), (&b, "# b")] {
        let heading = format!("config current: config file {}\n{first}\n", path.display());
        assert!(stdout.contains(&heading), "{}: {stdout}", path.display());
    }

    let work = fx.base.join(".vc-config.toml");
    std::fs::write(&work, "[repos]\nwork-dir = \".\"\n").expect("write work config");
    let out = run_ok(fx.cmd().current_dir(&fx.base).args(["config", "current"]));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(
        stdout, "[repos]\nwork-dir = \".\"\n",
        "the work config, as written"
    );

    let out = run_err(
        fx.cmd()
            .current_dir(&fx.base)
            .args(["config", "current", "nosuch.toml"]),
    );
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("nosuch.toml"), "got: {stderr}");
}

/// `-s user` reaches the user config by no path, `-s all` adds it to
/// both repos', and a missing one is a note.
#[test]
fn cli_config_user_and_all() {
    let fx = CliFixture::new("config-user-all");
    let work = fx.base.join(".vc-config.toml");
    std::fs::write(&work, "[repos]\nwork-dir = \".\"\n").expect("write work config");
    let user_dir = fx.home.join(".config").join("vc");
    let user_cfg = user_dir.join("config.toml");
    let run = |args: &[&str]| {
        let out = run_ok(fx.cmd().current_dir(&fx.base).args(args));
        String::from_utf8_lossy(&out.stdout).into_owned()
    };

    let stdout = run(&["config", "current", "-s", "user"]);
    assert!(
        stdout.contains("user config: no "),
        "a missing user config is a note: {stdout}"
    );

    std::fs::create_dir_all(&user_dir).expect("mkdir user config dir");
    std::fs::write(&user_cfg, "[default]\naccount = \"x\"\n").expect("write user config");
    let stdout = run(&["config", "current", "-s", "user"]);
    assert_eq!(
        stdout, "[default]\naccount = \"x\"\n",
        "the user config, as written"
    );

    let stdout = run(&["config", "current", "-s", "all"]);
    for heading in [
        format!("config current: work config {}\n", work.display()),
        format!("config current: user config {}\n", user_cfg.display()),
    ] {
        assert!(stdout.contains(&heading), "no {heading}: {stdout}");
    }

    let stdout = run(&["config", "check", "-s", "all"]);
    assert!(stdout.contains("config check: user config "), "{stdout}");
    assert!(
        stdout.contains("config check summary: 0 problem(s) found, 2 file(s)"),
        "{stdout}"
    );

    // A repo's key is no user config's.
    std::fs::write(&user_cfg, "[repos]\nwork-dir = \".\"\n").expect("write user config");
    let out = run_err(
        fx.cmd()
            .current_dir(&fx.base)
            .args(["config", "check", "-s", "user"]),
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains("config check summary: 1 problem(s) found, 1 file(s)"),
        "{stdout}"
    );

    // `all` in a verb's key reaches the user config by default.
    std::fs::write(
        &work,
        "[repos]\nwork-dir = \".\"\n\n[config.current]\nscope = \"all\"\n",
    )
    .expect("write work config");
    let stdout = run(&["config", "current"]);
    assert!(stdout.contains("config current: user config "), "{stdout}");
}

/// `config current -k toml` prints what a `.md` config's `toml` fences
/// hold, every other line blank, so the line count is the file's.
#[test]
fn cli_config_current_toml() {
    let fx = CliFixture::new("config-current-toml");
    let md = fx.base.join("c.md");
    let text =
        "# A config\n\nProse.\n\n```toml\n[repos]\nwork-dir = \".\"\n```\n\n```text\nno\n```\n";
    std::fs::write(&md, text).expect("write md config");
    let out = run_ok(
        fx.cmd()
            .current_dir(&fx.base)
            .args(["config", "current", "-k", "toml"])
            .arg(&md),
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(stdout, "\n\n\n\n\n[repos]\nwork-dir = \".\"\n\n\n\n\n\n");
    assert_eq!(stdout.lines().count(), text.lines().count());
}

/// `-o` writes a file in place of stdout, and with several configs a
/// directory of them, `work.md`, `agent.md`, and `user.toml`, so a
/// `current` and a `merge` directory compare file for file. A file that
/// exists takes `--force`, and a config's own file is never written.
#[test]
fn cli_config_output() {
    let fx = CliFixture::new("config-output");
    let work = fx.base.join(".vc-config.toml");
    std::fs::write(&work, "[repos]\nwork-dir = \".\"\n").expect("write work config");
    let user_dir = fx.home.join(".config").join("vc");
    std::fs::create_dir_all(&user_dir).expect("mkdir user config dir");
    std::fs::write(
        user_dir.join("config.toml"),
        "[default]\naccount = \"me\"\n",
    )
    .expect("write user config");
    let run = |args: &[&str]| {
        let out = run_ok(fx.cmd().current_dir(&fx.base).args(args));
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    let fail = |args: &[&str]| {
        let out = run_err(fx.cmd().current_dir(&fx.base).args(args));
        String::from_utf8_lossy(&out.stderr).into_owned()
    };

    let one = fx.base.join("one.md");
    let stdout = run(&["config", "default", "-o", one.to_str().unwrap()]);
    assert!(stdout.contains("config default: wrote "), "{stdout}");
    assert_eq!(
        std::fs::read_to_string(&one).unwrap(),
        run(&["config", "default"]),
        "the file is what stdout would have held"
    );
    let stderr = fail(&["config", "default", "-o", one.to_str().unwrap()]);
    assert!(stderr.contains("give --force"), "{stderr}");
    run(&["config", "default", "-o", one.to_str().unwrap(), "--force"]);

    let merged = fx.base.join("merged");
    run(&[
        "config",
        "merge",
        "-s",
        "all",
        "-o",
        merged.to_str().unwrap(),
    ]);
    for name in ["work.md", "agent.md", "user.toml"] {
        assert!(merged.join(name).exists(), "no {name}");
    }
    assert!(
        std::fs::read_to_string(merged.join("user.toml"))
            .unwrap()
            .contains("\naccount = \"me\"\n")
    );

    let current = fx.base.join("current");
    run(&[
        "config",
        "current",
        "-s",
        "all",
        "-o",
        current.to_str().unwrap(),
    ]);
    assert!(current.join("work.toml").exists() && current.join("user.toml").exists());

    let stderr = fail(&["config", "current", "-o", work.to_str().unwrap(), "--force"]);
    assert!(stderr.contains("a config's own file"), "{stderr}");
    assert_eq!(
        std::fs::read_to_string(&work).unwrap(),
        "[repos]\nwork-dir = \".\"\n"
    );
}

/// `config show` shows each config as it is, merged, and at its
/// defaults, under a heading each, or with `-o` a file each, named for
/// a three-way diff, and a config with no file has no current.
#[test]
fn cli_config_show_three_ways() {
    let fx = CliFixture::new("config-show-three");
    let work = fx.base.join(".vc-config.toml");
    std::fs::write(&work, "[repos]\nwork-dir = \".\"\n").expect("write work config");
    let run = |args: &[&str]| {
        let out = run_ok(fx.cmd().current_dir(&fx.base).args(args));
        String::from_utf8_lossy(&out.stdout).into_owned()
    };

    let shown = run(&["config", "show"]);
    let at = |heading: &str| {
        shown
            .find(&format!("config show: {heading}\n"))
            .unwrap_or_else(|| panic!("no {heading}: {shown}"))
    };
    assert!(at("work current") < at("work merge") && at("work merge") < at("work default"));
    assert!(
        shown.contains("config show: work current\n[repos]\nwork-dir = \".\"\n"),
        "{shown}"
    );

    let dir = fx.base.join("three");
    run(&["config", "show", "-s", "all", "-o", dir.to_str().unwrap()]);
    for name in [
        "work.current.toml",
        "work.merge.md",
        "work.default.md",
        "agent.default.md",
        "user.default.toml",
    ] {
        assert!(dir.join(name).exists(), "no {name}");
    }
    for name in [
        "agent.current.md",
        "agent.merge.md",
        "user.current.toml",
        "user.merge.toml",
    ] {
        assert!(!dir.join(name).exists(), "no config, yet {name}");
    }
    assert_eq!(
        std::fs::read_to_string(dir.join("work.merge.md")).unwrap(),
        run(&["config", "merge"])
    );
}

/// A config that needs a later vc is refused with both versions named,
/// by a command that reads it, and `version` runs. `config check` makes
/// it the file's one finding, its unknown key not reported, and a value
/// that is no version is refused too.
#[test]
fn cli_config_that_needs_a_later_vc_is_refused() {
    let fx = CliFixture::new("config-later-vc");
    let write = |needs: &str| {
        let text = format!(
            "[repos]\nwork-dir = \".\"\n\n[config]\nmin-vc-version = \"{needs}\"\nbogus = 1\n"
        );
        std::fs::write(fx.base.join(".vc-config.toml"), text).expect("write config");
    };
    let vc = |args: &[&str]| {
        let mut cmd = fx.cmd();
        cmd.current_dir(&fx.base).args(args);
        cmd
    };
    let running = format!("this is vc {}", env!("CARGO_PKG_VERSION"));

    write("99.0.0");
    let out = run_err(&mut vc(&["config", "merge"]));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("needs vc 99.0.0 or later"), "{stderr}");
    assert!(stderr.contains(&running), "{stderr}");
    run_ok(&mut vc(&["version"]));
    for args in [
        &["config", "check"][..],
        &["config", "check", ".vc-config.toml"],
    ] {
        let out = run_err(&mut vc(args));
        let stderr = String::from_utf8_lossy(&out.stderr);
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert_eq!(stderr.matches("needs vc 99.0.0").count(), 1, "{stderr}");
        assert!(!stderr.contains("bogus"), "{stderr}");
        assert!(stdout.contains("summary: 1 problem(s)"), "{stdout}");
    }

    write("soon");
    let out = run_err(&mut vc(&["config", "merge"]));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("is not a version"), "{stderr}");
}

/// A user config that needs a later vc stops every command but `config
/// check`, which names it.
#[test]
fn cli_config_check_runs_with_a_user_config_that_needs_a_later_vc() {
    let fx = CliFixture::new("config-later-vc-user");
    let dir = fx.home.join(".config").join("vc");
    std::fs::create_dir_all(&dir).expect("mkdir user config dir");
    std::fs::write(
        dir.join("config.toml"),
        "[config]\nmin-vc-version = \"99.0.0\"\n",
    )
    .expect("write user config");
    let run = |args: &[&str]| {
        let out = run_err(fx.cmd().current_dir(&fx.base).args(args));
        let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
        let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
        assert_eq!(stderr.matches("needs vc 99.0.0").count(), 1, "{stderr}");
        stdout
    };
    let stdout = run(&["config", "check", "-s", "user"]);
    assert!(stdout.contains("summary: 1 problem(s)"), "{stdout}");
    let stdout = run(&["config", "default"]);
    assert!(!stdout.contains("[repos]"), "nothing is done: {stdout}");
}

/// A repo whose config needs a later vc is refused as it is opened, the
/// agent-repo's by `-R` alone too, and nothing in it changes.
#[test]
fn cli_config_a_repo_that_needs_a_later_vc_is_not_opened() {
    let fx = CliFixture::new("config-later-vc-repo");
    let remotes = fx.base.join("remotes");
    let remotes = format!("--local-remotes={}", remotes.display());
    run_ok(
        fx.cmd()
            .current_dir(&fx.base)
            .args(["init", "ws", &remotes]),
    );
    let ws = fx.base.join("ws");
    let agent = ws.join(".agent-session");
    let path = agent.join(".vc-config.md");
    let text = std::fs::read_to_string(&path).expect("read the agent config");
    let line = text
        .lines()
        .find(|l| l.starts_with("min-vc-version = "))
        .expect("init names the lowest vc");
    let newer = text.replace(line, "min-vc-version = \"99.0.0\"");
    std::fs::write(&path, newer).expect("write the agent config");
    let op = |repo: &std::path::Path| {
        common::jj(
            &fx.home,
            repo,
            &[
                "op",
                "log",
                "--ignore-working-copy",
                "--no-graph",
                "-n1",
                "-T",
                "id",
            ],
        )
    };
    let before = (op(&ws), op(&agent));
    let agent_arg = agent.to_string_lossy();
    for args in [
        &["list", "-R", &agent_arg][..],
        &["status", "-R", &agent_arg],
        &["bookmark", "create", "x", "-R", &agent_arg],
        &["sync", "-s", "b"],
        &["push", "-s", "b", "--dry-run", "main"],
    ] {
        let out = run_err(fx.cmd().current_dir(&ws).args(args));
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(stderr.contains("needs vc 99.0.0"), "{args:?}: {stderr}");
    }
    assert_eq!(before, (op(&ws), op(&agent)), "nothing is changed");
}

/// A config with no lowest vc is read, and `config check` says that it
/// has none, which is no problem found.
#[test]
fn cli_config_check_notes_a_config_that_names_no_vc() {
    let fx = CliFixture::new("config-no-vc");
    std::fs::write(
        fx.base.join(".vc-config.toml"),
        "[repos]\nwork-dir = \".\"\n",
    )
    .expect("write config");
    let out = run_ok(fx.cmd().current_dir(&fx.base).args(["config", "check"]));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("no config.min-vc-version"), "{stdout}");
    assert!(stdout.contains("summary: 0 problem(s)"), "{stdout}");
}
