//! CLI subprocess tests for `vc check`, which runs every check of the
//! workspace that the current directory is in.

mod common;

use std::path::Path;
use std::process::Output;

use common::{CliFixture, run_err, run_ok};

/// Both streams, since the log goes to stderr.
fn text(out: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

/// `vc check <args>` from `dir`.
fn check(fx: &CliFixture, dir: &Path, args: &[&str]) -> std::process::Command {
    let mut c = fx.cmd();
    c.arg("check").args(args).current_dir(dir);
    c
}

/// A new dual workspace passes, from its root and from inside, with either
/// scope, its `TODO.md` skipped when there is none. A broken link and a bad
/// `TODO.md` each fail their own check, and the others still run.
#[test]
fn every_check_runs_whatever_one_finds() {
    let fx = CliFixture::new("check-dual");
    let root = fx.path("ws");
    let remotes = fx.path("remotes");
    run_ok(
        fx.cmd()
            .arg("init")
            .arg(&root)
            .arg("--local-remotes")
            .arg(&remotes),
    );
    let out = text(&run_ok(&mut check(&fx, &root, &[])));
    for name in ["todo", "markdown", "config", "desc", "agent-repo"] {
        assert!(out.contains(&format!("  ok       {name} check")), "{out}");
    }
    assert!(out.contains("check: 0 failed, 5 ok, 0 skipped"), "{out}");
    let todo = root.join("TODO.md");
    std::fs::remove_file(&todo).expect("removed");
    let out = text(&run_ok(&mut check(&fx, &root, &[])));
    assert!(out.contains("skipped  todo check, there being no"), "{out}");
    let inside = root.join("src");
    std::fs::create_dir_all(&inside).expect("made");
    run_ok(&mut check(&fx, &inside, &["-s", "b"]));

    std::fs::write(root.join("broken.md"), "# A\n\n[a](gone.md)\n").expect("written");
    std::fs::write(&todo, "# Todo\n").expect("written");
    let out = text(&run_err(&mut check(&fx, &root, &[])));
    assert!(out.contains("'gone.md' leads to no file"), "{out}");
    assert!(out.contains("no `## Todo` section"), "{out}");
    for line in [
        "  failed   todo check",
        "  failed   markdown check",
        "  ok       config check",
        "  ok       desc check",
        "  ok       agent-repo check",
        "check: 2 failed, 3 ok, 0 skipped",
    ] {
        assert!(out.contains(line), "{line}: {out}");
    }
}

/// A plain repo has the checks that apply to one, and a directory in no
/// workspace is refused.
#[test]
fn a_plain_repo_skips_what_needs_two() {
    let fx = CliFixture::new("check-por");
    let root = fx.path("plain");
    run_ok(
        fx.cmd()
            .arg("init")
            .arg(&root)
            .args(["-s", "por", "--local-remotes"])
            .arg(fx.path("remotes")),
    );
    let out = text(&run_ok(&mut check(&fx, &root, &[])));
    for name in ["desc", "agent-repo"] {
        let line = format!("skipped  {name} check, a plain repo having no other");
        assert!(out.contains(&line), "{out}");
    }
    let out = text(&run_err(&mut check(&fx, &fx.base, &[])));
    assert!(out.contains("not inside a workspace"), "{out}");
}
