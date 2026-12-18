//! CLI subprocess integration tests for `vc-x1 repo delete`.
//!
//! Each test makes a workspace with `vc-x1 init --local-remotes` under a
//! `CliFixture`, whose isolated `HOME` holds the Claude Code symlink
//! `init` installs, so nothing reaches the real `~/.claude/projects/`.

mod common;

use std::path::{Path, PathBuf};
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

/// A dual workspace `ws` with its bare remotes in `remotes`, made by
/// `init --local-remotes`, and the symlink `init` installed.
struct Ws {
    root: PathBuf,
    remotes: PathBuf,
    link: PathBuf,
}

fn make_ws(fx: &CliFixture) -> Ws {
    let root = fx.path("ws");
    let remotes = fx.path("remotes");
    run_ok(
        fx.cmd()
            .arg("init")
            .arg(&root)
            .arg("--local-remotes")
            .arg(&remotes),
    );
    let projects = fx.home.join(".claude").join("projects");
    let link = std::fs::read_dir(&projects)
        .expect("the symlink's directory")
        .map(|e| e.expect("entry").path())
        .next()
        .expect("init installed a symlink");
    Ws {
        root: root.canonicalize().expect("root"),
        remotes,
        link,
    }
}

/// `vc-x1 repo delete <args>` from `dir`.
fn delete(fx: &CliFixture, dir: &Path, args: &[&str]) -> std::process::Command {
    let mut c = fx.cmd();
    c.args(["repo", "delete"]).args(args).current_dir(dir);
    c
}

/// Everything `init` made is still there.
fn all_there(ws: &Ws) {
    assert!(ws.root.join(".agent-session").is_dir(), "agent repo");
    assert!(ws.root.is_dir(), "work repo");
    assert!(ws.link.symlink_metadata().is_ok(), "symlink");
    assert!(ws.remotes.join("ws.git").is_dir(), "work origin");
    assert!(
        ws.remotes.join("ws.agent-session.git").is_dir(),
        "agent origin"
    );
}

/// A dry run names every part, the origins kept without
/// `--local-remotes` and removed with it and `--force`, from the root or
/// from inside, and removes nothing.
#[test]
fn a_dry_run_names_every_part_and_removes_nothing() {
    let fx = CliFixture::new("delete-dry-run");
    let ws = make_ws(&fx);
    let root = ws.root.to_str().expect("utf-8");
    let dir = ws.remotes.to_str().expect("utf-8");

    let out = text(&run_ok(&mut delete(
        &fx,
        &fx.base,
        &["-s", "b", "--dry-run", root],
    )));
    assert!(
        out.contains(&format!("remove the symlink {}", ws.link.display())),
        "{out}"
    );
    assert!(
        out.contains(&format!("remove the work repo {root}")),
        "{out}"
    );
    assert!(out.contains("the agent repo inside it"), "{out}");
    assert!(out.contains("keep work's origin"), "{out}");
    assert!(out.contains("--local-remotes removes it"), "{out}");
    assert!(out.contains("nothing is removed"), "{out}");
    all_there(&ws);

    let inside = ws.root.join(".agent-session");
    let out = text(&run_ok(&mut delete(
        &fx,
        &inside,
        &["-s", "b", "--dry-run", "--force", "--local-remotes", dir],
    )));
    assert!(out.contains("remove work's origin"), "{out}");
    assert!(out.contains("remove .agent-session's origin"), "{out}");
    all_there(&ws);
}

/// `-s p` is refused, a path inside a workspace is no root, and a
/// directory with no config is no workspace.
#[test]
fn the_wrong_scope_and_a_non_root_are_refused() {
    let fx = CliFixture::new("delete-refusals");
    let ws = make_ws(&fx);
    let root = ws.root.to_str().expect("utf-8");

    let out = text(&run_err(&mut delete(
        &fx,
        &fx.base,
        &["-s", "p", "--dry-run", root],
    )));
    assert!(
        out.contains("a plain repo is read by vc-x1, not written"),
        "{out}"
    );

    let inside = ws.root.join(".agent-session");
    let inside = inside.to_str().expect("utf-8");
    let out = text(&run_err(&mut delete(
        &fx,
        &fx.base,
        &["-s", "b", "--dry-run", inside],
    )));
    assert!(out.contains("not its root"), "{out}");

    let out = text(&run_err(&mut delete(
        &fx,
        &fx.base,
        &["-s", "b", "--dry-run"],
    )));
    assert!(out.contains("is in no workspace"), "{out}");
    all_there(&ws);
}

/// Work that is nowhere else refuses without `--force`, naming it and
/// the command to run again, `--yes` lifting nothing, and with
/// `--force` it is listed as lost.
#[test]
fn work_nowhere_else_refuses_without_force() {
    let fx = CliFixture::new("delete-nowhere-else");
    let ws = make_ws(&fx);
    let root = ws.root.to_str().expect("utf-8");
    std::fs::write(ws.root.join("new.txt"), "new\n").expect("write");

    let out = text(&run_err(&mut delete(
        &fx,
        &fx.base,
        &["-s", "b", "--dry-run", root],
    )));
    assert!(out.contains("work: @ has uncommitted changes"), "{out}");
    assert!(out.contains("--force deletes it anyway"), "{out}");
    assert!(
        out.contains(&format!(
            "to delete anyway: `vc-x1 repo delete {root} --force`"
        )),
        "{out}"
    );

    let out = text(&run_err(&mut delete(
        &fx,
        &fx.base,
        &["-s", "b", "--yes", root],
    )));
    assert!(out.contains("nothing is removed"), "{out}");
    all_there(&ws);

    let out = text(&run_ok(&mut delete(
        &fx,
        &fx.base,
        &["-s", "b", "--dry-run", "--force", root],
    )));
    assert!(
        out.contains("lost: work: @ has uncommitted changes"),
        "{out}"
    );
    all_there(&ws);
}

/// `--yes` removes the workspace and the symlink and keeps the bare
/// repos. `--local-remotes --yes` is refused, a clean workspace's too,
/// naming the command to run again, and with `--force` the bare repos
/// go too. A stdin that is no terminal, without `--yes`, removes
/// nothing.
#[test]
fn yes_removes_the_workspace_and_the_local_remotes() {
    let fx = CliFixture::new("delete-removes");
    let ws = make_ws(&fx);
    let root = ws.root.to_str().expect("utf-8").to_string();

    let out = text(&run_err(
        delete(&fx, &fx.base, &["-s", "b", &root]).stdin(std::process::Stdio::null()),
    ));
    assert!(out.contains("asking requires a terminal"), "{out}");
    all_there(&ws);

    let out = text(&run_ok(&mut delete(
        &fx,
        &fx.base,
        &["-s", "b", "--yes", &root],
    )));
    assert!(out.contains("delete: done"), "{out}");
    assert!(!ws.root.exists(), "work repo removed");
    assert!(ws.link.symlink_metadata().is_err(), "symlink removed");
    assert!(ws.remotes.join("ws.git").is_dir(), "work origin kept");
    assert!(
        ws.remotes.join("ws.agent-session.git").is_dir(),
        "agent origin kept"
    );

    let fx = CliFixture::new("delete-removes-local");
    let ws = make_ws(&fx);
    let root = ws.root.to_str().expect("utf-8").to_string();
    let dir = ws.remotes.to_str().expect("utf-8").to_string();
    let out = text(&run_err(&mut delete(
        &fx,
        &fx.base,
        &["-s", "b", "--yes", &root, "--local-remotes", &dir],
    )));
    assert!(out.contains("removing it takes --force"), "{out}");
    assert!(
        out.contains(&format!(
            "to delete anyway: `vc-x1 repo delete {root} --local-remotes {dir} --force`"
        )),
        "{out}"
    );
    all_there(&ws);
    run_ok(&mut delete(
        &fx,
        &fx.base,
        &[
            "-s",
            "b",
            "--yes",
            "--force",
            &root,
            "--local-remotes",
            &dir,
        ],
    ));
    assert!(!ws.root.exists(), "work repo removed");
    assert!(ws.link.symlink_metadata().is_err(), "symlink removed");
    assert!(!ws.remotes.join("ws.git").exists(), "work origin removed");
    assert!(
        !ws.remotes.join("ws.agent-session.git").exists(),
        "agent origin removed"
    );
    assert!(ws.remotes.is_dir(), "the remotes' directory is kept");
}

/// `--only-local-remotes` is refused without `--force`, naming the
/// command, and with it removes both bare repos and keeps the
/// workspace and its symlink, which `repo delete` then removes.
#[test]
fn only_local_remotes_removes_the_remotes_and_keeps_the_workspace() {
    let fx = CliFixture::new("delete-only-remotes");
    let ws = make_ws(&fx);
    let root = ws.root.to_str().expect("utf-8").to_string();
    let dir = ws.remotes.to_str().expect("utf-8").to_string();

    let out = text(&run_err(&mut delete(
        &fx,
        &fx.base,
        &["-s", "b", "--yes", &root, "--only-local-remotes", &dir],
    )));
    assert!(out.contains("removing it takes --force"), "{out}");
    assert!(
        out.contains(&format!(
            "to delete anyway: `vc-x1 repo delete {root} --only-local-remotes {dir} --force`"
        )),
        "{out}"
    );
    all_there(&ws);

    let out = text(&run_ok(&mut delete(
        &fx,
        &fx.base,
        &[
            "-s",
            "b",
            "--yes",
            "--force",
            &root,
            "--only-local-remotes",
            &dir,
        ],
    )));
    assert!(out.contains("remove work's origin"), "{out}");
    assert!(out.contains("keep the work repo"), "{out}");
    assert!(!ws.remotes.join("ws.git").exists(), "work origin removed");
    assert!(
        !ws.remotes.join("ws.agent-session.git").exists(),
        "agent origin removed"
    );
    assert!(ws.root.join(".agent-session").is_dir(), "workspace kept");
    assert!(ws.link.symlink_metadata().is_ok(), "symlink kept");

    let out = text(&run_ok(&mut delete(
        &fx,
        &fx.base,
        &["-s", "b", "--yes", "--force", &root],
    )));
    assert!(out.contains("is gone already"), "{out}");
    assert!(!ws.root.exists(), "work repo removed");
}

/// The two remotes flags do not go together.
#[test]
fn the_two_remotes_flags_conflict() {
    let fx = CliFixture::new("delete-flags-conflict");
    let ws = make_ws(&fx);
    let root = ws.root.to_str().expect("utf-8").to_string();
    let out = text(&run_err(&mut delete(
        &fx,
        &fx.base,
        &["--only-local-remotes", "--local-remotes", "--force", &root],
    )));
    assert!(out.contains("cannot be used with"), "{out}");
    all_there(&ws);
}

/// A workspace already gone has its remotes found by name, under
/// either remotes flag, in the flag's DIR: refused without `--force`,
/// naming the command, and removed with it. A directory holding no
/// remote of that name removes nothing.
#[test]
fn the_remotes_of_a_workspace_gone_are_found_by_name() {
    for flag in ["--local-remotes", "--only-local-remotes"] {
        let fx = CliFixture::new("delete-gone");
        let ws = make_ws(&fx);
        let root = ws.root.to_str().expect("utf-8").to_string();
        let dir = ws.remotes.to_str().expect("utf-8").to_string();

        run_ok(&mut delete(&fx, &fx.base, &["-s", "b", "--yes", &root]));
        assert!(!ws.root.exists(), "work repo removed");
        assert!(ws.remotes.join("ws.git").is_dir(), "work origin kept");

        let out = text(&run_err(&mut delete(
            &fx,
            &fx.base,
            &["--yes", &root, flag, &dir],
        )));
        assert!(out.contains("its remotes found by name"), "{out}");
        assert!(out.contains("removing it takes --force"), "{out}");
        assert!(
            out.contains(&format!(
                "to delete anyway: `vc-x1 repo delete {root} {flag} {dir} --force`"
            )),
            "{out}"
        );
        assert!(ws.remotes.join("ws.git").is_dir(), "work origin kept");

        let empty = fx.path("empty");
        std::fs::create_dir_all(&empty).expect("an empty directory");
        let out = text(&run_err(&mut delete(
            &fx,
            &fx.base,
            &[
                "--yes",
                "--force",
                &root,
                flag,
                empty.to_str().expect("utf-8"),
            ],
        )));
        assert!(out.contains("no remote of 'ws' is in"), "{out}");

        let out = text(&run_ok(&mut delete(
            &fx,
            &fx.base,
            &["--yes", "--force", &root, flag, &dir],
        )));
        assert!(out.contains("delete: done"), "{out}");
        assert!(!ws.remotes.join("ws.git").exists(), "work origin removed");
        assert!(
            !ws.remotes.join("ws.agent-session.git").exists(),
            "agent origin removed"
        );
        assert!(ws.remotes.is_dir(), "the remotes' directory is kept");
    }
}

/// A workspace gone has its remotes removed both or neither: a name
/// that fits one remote alone, here the agent remote's own name,
/// removes nothing.
#[test]
fn the_remotes_of_a_workspace_gone_go_both_or_neither() {
    let fx = CliFixture::new("delete-gone-both");
    let ws = make_ws(&fx);
    let root = ws.root.to_str().expect("utf-8").to_string();
    let dir = ws.remotes.to_str().expect("utf-8").to_string();
    run_ok(&mut delete(&fx, &fx.base, &["-s", "b", "--yes", &root]));

    let typo = fx.path("ws.agent-session");
    let out = text(&run_err(&mut delete(
        &fx,
        &fx.base,
        &[
            "--yes",
            "--force",
            typo.to_str().expect("utf-8"),
            "--local-remotes",
            &dir,
        ],
    )));
    assert!(out.contains("removed both or neither"), "{out}");
    assert!(out.contains("1 of the 2"), "{out}");
    assert!(ws.remotes.join("ws.git").is_dir(), "work origin kept");
    assert!(
        ws.remotes.join("ws.agent-session.git").is_dir(),
        "agent origin kept"
    );
}

/// With no DIR and no `[default] local-remotes`, a workspace gone is
/// refused, naming both, and so is one still there, naming the
/// directory its origins are in.
#[test]
fn a_remotes_flag_with_no_directory_named_is_refused() {
    let fx = CliFixture::new("delete-no-dir");
    let gone = fx.path("never-was");
    let out = text(&run_err(&mut delete(
        &fx,
        &fx.base,
        &[
            "--yes",
            "--force",
            "--local-remotes",
            "--",
            gone.to_str().expect("utf-8"),
        ],
    )));
    assert!(out.contains("`--local-remotes <DIR>`"), "{out}");
    assert!(out.contains("[default] local-remotes"), "{out}");

    let ws = make_ws(&fx);
    let root = ws.root.to_str().expect("utf-8").to_string();
    let out = text(&run_err(&mut delete(
        &fx,
        &fx.base,
        &["--yes", "--local-remotes", "--force", &root],
    )));
    assert!(out.contains("names no directory"), "{out}");
    assert!(!out.contains("to delete anyway"), "{out}");
    all_there(&ws);
}

/// The user config's `[default] local-remotes` is the directory when
/// the flag names none, and an origin outside the directory named is
/// refused, `--force` lifting nothing. The flag before PATH takes PATH
/// as its DIR, so from inside a workspace that is the same refusal.
#[test]
fn the_origins_are_in_the_directory_or_refused() {
    let fx = CliFixture::new("delete-dir-match");
    let ws = make_ws(&fx);
    let root = ws.root.to_str().expect("utf-8").to_string();
    let elsewhere = fx.path("elsewhere");
    std::fs::create_dir_all(&elsewhere).expect("another directory");

    let out = text(&run_err(&mut delete(
        &fx,
        &fx.base,
        &[
            "--yes",
            "--force",
            &root,
            "--local-remotes",
            elsewhere.to_str().expect("utf-8"),
        ],
    )));
    assert!(out.contains("is not in"), "{out}");
    assert!(out.contains("name the directory it is in"), "{out}");
    assert!(!out.contains("to delete anyway"), "{out}");
    all_there(&ws);

    let out = text(&run_err(&mut delete(
        &fx,
        &ws.root,
        &["--yes", "--force", "--local-remotes", &root],
    )));
    assert!(out.contains("is not in"), "{out}");
    all_there(&ws);

    let cfg = fx.home.join(".config").join("vc-x1");
    std::fs::create_dir_all(&cfg).expect("the user config's directory");
    std::fs::write(
        cfg.join("config.toml"),
        format!("[default]\nlocal-remotes = \"{}\"\n", ws.remotes.display()),
    )
    .expect("write the user config");
    let out = text(&run_ok(&mut delete(
        &fx,
        &fx.base,
        &["--yes", "--force", "--local-remotes", "--", &root],
    )));
    assert!(out.contains("delete: done"), "{out}");
    assert!(!ws.root.exists(), "work repo removed");
    assert!(!ws.remotes.join("ws.git").exists(), "work origin removed");
}

/// A run from inside the workspace removes it and says the shell's
/// directory went with it.
#[test]
fn a_run_from_inside_removes_its_own_workspace() {
    let fx = CliFixture::new("delete-inside");
    let ws = make_ws(&fx);
    let out = text(&run_ok(&mut delete(&fx, &ws.root, &["-s", "b", "--yes"])));
    assert!(out.contains("this shell's directory is gone"), "{out}");
    assert!(!ws.root.exists(), "work repo removed");
}

/// A URL origin is never touched: `--local-remotes` over one is refused,
/// `--force` lifting nothing and no command to run again named, and
/// without it the workspace goes and the URL is only named.
#[test]
fn a_url_origin_refuses_local_remotes() {
    let fx = CliFixture::new("delete-url");
    let ws = make_ws(&fx);
    let root = ws.root.to_str().expect("utf-8").to_string();
    common::jj(
        &fx.home,
        &ws.root,
        &[
            "git",
            "remote",
            "set-url",
            "origin",
            "https://example.invalid/o/ws.git",
        ],
    );
    let out = text(&run_err(&mut delete(
        &fx,
        &fx.base,
        &[
            "-s",
            "b",
            "--yes",
            "--force",
            &root,
            "--local-remotes",
            ws.remotes.to_str().expect("utf-8"),
        ],
    )));
    assert!(
        out.contains("is a URL, which delete never touches"),
        "{out}"
    );
    assert!(!out.contains("to delete anyway"), "{out}");
    all_there(&ws);

    let out = text(&run_ok(&mut delete(
        &fx,
        &fx.base,
        &["-s", "b", "--yes", &root],
    )));
    assert!(
        out.contains("keep work's origin https://example.invalid/o/ws.git, a URL"),
        "{out}"
    );
    assert!(!ws.root.exists(), "work repo removed");
}

/// An agent-repo outside the work-repo is removed with it, and a
/// symlink that points elsewhere is left and named.
#[test]
fn an_agent_repo_outside_goes_and_a_foreign_symlink_stays() {
    let fx = CliFixture::new("delete-outside");
    let ws = make_ws(&fx);
    let outside = fx.path("ws-agent");
    std::fs::rename(ws.root.join(".agent-session"), &outside).expect("move the agent repo");
    let cfg = ws.root.join(".vc-config.md");
    let text_cfg = std::fs::read_to_string(&cfg).expect("read config");
    let moved = text_cfg.replace(
        "agent-dir = \".agent-session\"",
        &format!("agent-dir = \"{}\"", outside.display()),
    );
    assert_ne!(text_cfg, moved, "the config names the agent repo");
    std::fs::write(&cfg, moved).expect("write config");
    let agent_cfg = outside.join(".vc-config.md");
    let a = std::fs::read_to_string(&agent_cfg).expect("read agent config");
    std::fs::write(
        &agent_cfg,
        a.replace(
            "work-dir = \"..\"",
            &format!("work-dir = \"{}\"", ws.root.display()),
        ),
    )
    .expect("write agent config");
    std::fs::remove_file(&ws.link).expect("remove the symlink");
    #[cfg(unix)]
    std::os::unix::fs::symlink(fx.path("elsewhere"), &ws.link).expect("a foreign symlink");

    // The config edit is uncommitted work, which `--force` takes.
    let root = ws.root.to_str().expect("utf-8").to_string();
    let out = text(&run_ok(&mut delete(
        &fx,
        &fx.base,
        &[
            "-s",
            "b",
            "--yes",
            "--force",
            &root,
            "--local-remotes",
            ws.remotes.to_str().expect("utf-8"),
        ],
    )));
    assert!(out.contains("not this workspace"), "{out}");
    assert!(!ws.root.exists(), "work repo removed");
    assert!(!outside.exists(), "agent repo outside removed");
    assert!(
        ws.link.symlink_metadata().is_ok(),
        "the foreign symlink stays"
    );
}

/// A run that stopped part way is finished by a second: a part already
/// gone, here the work origin and the symlink, is named as gone and the
/// rest is removed.
#[test]
fn a_second_run_finishes_what_a_first_left() {
    let fx = CliFixture::new("delete-second-run");
    let ws = make_ws(&fx);
    std::fs::remove_file(&ws.link).expect("the symlink, as a first run removes it");
    std::fs::remove_dir_all(ws.remotes.join("ws.git")).expect("the work origin");
    let root = ws.root.to_str().expect("utf-8").to_string();
    let out = text(&run_ok(&mut delete(
        &fx,
        &fx.base,
        &[
            "-s",
            "b",
            "--yes",
            "--force",
            &root,
            "--local-remotes",
            ws.remotes.to_str().expect("utf-8"),
        ],
    )));
    assert!(out.contains("no Claude Code symlink"), "{out}");
    assert!(out.contains("is gone already"), "{out}");
    assert!(!ws.root.exists(), "work repo removed");
    assert!(
        !ws.remotes.join("ws.agent-session.git").exists(),
        "agent origin removed"
    );
}

/// `vc-x1 repo rename <args>` from `dir`.
fn rename(fx: &CliFixture, dir: &Path, args: &[&str]) -> std::process::Command {
    let mut c = fx.cmd();
    c.args(["repo", "rename"]).args(args).current_dir(dir);
    c
}

/// A dry run names every part and its new name, the bare origins, both
/// URLs, the config's agent-repo, the work repo, and the symlink, and
/// renames nothing.
#[test]
fn a_rename_dry_run_names_every_part_and_renames_nothing() {
    let fx = CliFixture::new("rename-dry-run");
    let ws = make_ws(&fx);
    let root = ws.root.to_str().expect("utf-8");

    let out = text(&run_ok(&mut rename(
        &fx,
        &fx.base,
        &["-s", "b", "--dry-run", root, "ws2"],
    )));
    let remotes = ws.remotes.canonicalize().expect("remotes");
    assert!(
        out.contains(&format!(
            "move work's origin {} to {}",
            remotes.join("ws.git").display(),
            remotes.join("ws2.git").display()
        )),
        "{out}"
    );
    assert!(
        out.contains("ws2.agent-session.git"),
        "the agent origin follows: {out}"
    );
    assert!(out.contains("set work's origin URL"), "{out}");
    assert!(
        out.contains("set remote.agent-repo in") && out.contains("to \"ws2.agent-session\""),
        "{out}"
    );
    let root_to = ws.root.with_file_name("ws2");
    assert!(
        out.contains(&format!(
            "move the work repo {root} to {}",
            root_to.display()
        )),
        "{out}"
    );
    assert!(
        out.contains(&format!("remove the symlink {}", ws.link.display())),
        "{out}"
    );
    assert!(out.contains("make the symlink"), "{out}");
    assert!(out.contains("nothing is renamed"), "{out}");
    all_there(&ws);
    assert!(!root_to.exists(), "nothing made under the new name");
}

/// What would stop a rename refuses it before anything changes: work
/// nowhere else, a new name taken, a name that is no directory name,
/// and the name it has already.
#[test]
fn a_rename_is_refused_before_anything_changes() {
    let fx = CliFixture::new("rename-refusals");
    let ws = make_ws(&fx);
    let root = ws.root.to_str().expect("utf-8");

    let out = text(&run_err(&mut rename(
        &fx,
        &fx.base,
        &["-s", "b", "--dry-run", root, "a/b"],
    )));
    assert!(out.contains("`repo move` changes where"), "{out}");

    let out = text(&run_err(&mut rename(
        &fx,
        &fx.base,
        &["-s", "b", "--dry-run", root, "ws"],
    )));
    assert!(out.contains("named 'ws' already"), "{out}");

    std::fs::create_dir(ws.root.with_file_name("taken")).expect("mkdir");
    let out = text(&run_err(&mut rename(
        &fx,
        &fx.base,
        &["-s", "b", "--dry-run", root, "taken"],
    )));
    assert!(out.contains("is there already"), "{out}");

    std::fs::write(ws.root.join("new.txt"), "new\n").expect("write");
    let out = text(&run_err(&mut rename(
        &fx,
        &fx.base,
        &["-s", "b", "--dry-run", root, "ws2"],
    )));
    assert!(out.contains("work: @ has uncommitted changes"), "{out}");
    assert!(out.contains("nothing is renamed"), "{out}");
    all_there(&ws);
}

/// A rename with `--yes` moves the bare origins, sets both URLs and
/// the config's agent-repo, moves the work repo with its agent repo,
/// and remakes the symlink, after which the workspace syncs from its
/// new place and nothing is left under the old names. Without `--yes`
/// and a terminal it renames nothing.
#[test]
fn a_rename_moves_every_part_on_this_machine() {
    let fx = CliFixture::new("rename-moves");
    let ws = make_ws(&fx);
    let root = ws.root.to_str().expect("utf-8").to_string();

    let out = text(&run_err(
        rename(&fx, &fx.base, &["-s", "b", &root, "ws2"]).stdin(std::process::Stdio::null()),
    ));
    assert!(out.contains("asking requires a terminal"), "{out}");
    all_there(&ws);

    let out = text(&run_ok(&mut rename(
        &fx,
        &fx.base,
        &["-s", "b", "--yes", &root, "ws2"],
    )));
    assert!(out.contains("rename: done"), "{out}");
    let root_to = ws.root.with_file_name("ws2");
    assert!(!ws.root.exists(), "the old work repo is gone");
    assert!(
        root_to.join(".agent-session").is_dir(),
        "agent repo moved with it"
    );
    assert!(!ws.remotes.join("ws.git").exists(), "old work origin gone");
    assert!(ws.remotes.join("ws2.git").is_dir(), "work origin moved");
    assert!(
        ws.remotes.join("ws2.agent-session.git").is_dir(),
        "agent origin moved"
    );
    assert!(ws.link.symlink_metadata().is_err(), "old symlink removed");
    let links: Vec<PathBuf> = std::fs::read_dir(ws.link.parent().expect("projects"))
        .expect("projects")
        .map(|e| e.expect("entry").path())
        .collect();
    assert_eq!(links.len(), 1, "{links:?}");
    assert_eq!(
        std::fs::read_link(&links[0]).expect("a symlink"),
        root_to.join(".agent-session"),
    );
    let cfg = std::fs::read_to_string(root_to.join(".vc-config.md")).expect("config");
    assert!(cfg.contains("agent-repo = \"ws2.agent-session\""), "{cfg}");
    let remotes = ws.remotes.canonicalize().expect("remotes");
    for (key, old) in [
        ("work-former", "ws.git"),
        ("agent-former", "ws.agent-session.git"),
    ] {
        let line = format!("{key} = [\"file://{}\"]", remotes.join(old).display());
        assert!(cfg.contains(&line), "{line}: {cfg}");
    }
    let out = text(&run_ok(
        fx.cmd()
            .args(["check", "desc", "-s", "b", "-r", "@-", "-n", "10"])
            .current_dir(&root_to),
    ));
    assert!(
        out.contains(" 0 issues"),
        "init's commits name each repo by its old URL, a former name now: {out}"
    );
    let out = text(&run_ok(
        fx.cmd().args(["status", "-s", "b"]).current_dir(&root_to),
    ));
    assert!(out.contains("status: clean"), "committed: {out}");
    assert!(
        out.contains("main | chore: rename the workspace to ws2"),
        "{out}"
    );

    let out = text(&run_ok(
        fx.cmd()
            .args(["sync", "-s", "b", "--dry-run"])
            .current_dir(&root_to),
    ));
    assert!(out.contains("up to date"), "{out}");
}

/// `-s b` is a repo command's one scope, so `-s` is hidden from its
/// help: `b` is taken, `w`, `a`, and `p` are refused by each of
/// delete, rename, and move, naming why, rename's naming
/// CURRENT as the way to say the side, and a workspace with no agent
/// repo is refused by each.
#[test]
fn b_is_the_one_scope_and_a_plain_workspace_is_refused() {
    let fx = CliFixture::new("repo-scopes");
    let ws = make_ws(&fx);
    let root = ws.root.to_str().expect("utf-8");
    let dest = fx.path("elsewhere");
    std::fs::create_dir_all(&dest).expect("mkdir");
    let dest = dest.to_str().expect("utf-8");

    for s in ["w", "a", "p"] {
        let runs = [
            (
                "delete",
                delete(&fx, &fx.base, &["-s", s, "--dry-run", root]),
            ),
            (
                "rename",
                rename(&fx, &fx.base, &["-s", s, "--dry-run", root, "ws2"]),
            ),
            (
                "move",
                relocate(&fx, &fx.base, &["-s", s, "--dry-run", root, dest]),
            ),
        ];
        for (verb, mut cmd) in runs {
            let out = text(&run_err(&mut cmd));
            assert!(
                out.contains(&format!(
                    "repo {verb} -s {s}: a repo command writes a dual workspace whole"
                )),
                "{verb} -s {s}: {out}"
            );
            if verb == "rename" && s != "p" {
                assert!(out.contains("said by CURRENT"), "{out}");
            }
        }
    }
    let out = text(&run_ok(&mut rename(
        &fx,
        &fx.base,
        &["-s", "b", "--dry-run", root, "ws2"],
    )));
    assert!(out.contains("ws2.agent-session"), "{out}");
    for verb in ["delete", "rename", "move"] {
        let out = text(&run_ok(fx.cmd().args(["repo", verb, "-h"])));
        assert!(
            !out.contains("--scope"),
            "-s is hidden from {verb}'s help: {out}"
        );
    }

    let plain = fx.path("plain");
    run_ok(
        fx.cmd()
            .arg("init")
            .arg(&plain)
            .args(["--scope", "por", "--local-remotes"])
            .arg(fx.path("plain-remotes")),
    );
    let plain = plain.to_str().expect("utf-8");
    let runs = [
        delete(&fx, &fx.base, &["--dry-run", plain]),
        rename(&fx, &fx.base, &["--dry-run", plain, "plain2"]),
        relocate(&fx, &fx.base, &["--dry-run", plain, dest]),
    ];
    for mut cmd in runs {
        let out = text(&run_err(&mut cmd));
        assert!(out.contains("has no agent repo"), "{out}");
    }
    all_there(&ws);
}

/// The agent directory as CURRENT renames it in place: the work config's `repos.agent-dir` and
/// `remote.agent-repo`, the work `.gitignore` line, the bare origin,
/// its URL, and the symlink all follow, and the workspace syncs after.
#[test]
fn a_rename_of_the_agent_side_alone() {
    let fx = CliFixture::new("rename-agent");
    let ws = make_ws(&fx);
    let agent = ws.root.join(".agent-session");
    let agent_s = agent.to_str().expect("utf-8").to_string();

    let out = text(&run_ok(&mut rename(
        &fx,
        &fx.base,
        &["--dry-run", &agent_s, ".agentsession"],
    )));
    assert!(out.contains("set the line /.agent-session in"), "{out}");
    assert!(!out.contains("move the work repo"), "{out}");
    all_there(&ws);

    let out = text(&run_ok(&mut rename(
        &fx,
        &ws.root,
        &["-v", "--yes", ".agent-session", ".agentsession"],
    )));
    assert!(out.contains("rename: done"), "{out}");
    assert!(
        out.contains("rename: point the symlink") && !out.contains("remove the symlink"),
        "each step under -v, the symlink re-pointed in one: {out}"
    );
    let agent_to = ws.root.join(".agentsession");
    assert!(agent_to.is_dir() && !agent.exists(), "agent dir renamed");
    assert!(
        ws.remotes.join("ws.agentsession.git").is_dir(),
        "agent origin moved"
    );
    assert!(ws.remotes.join("ws.git").is_dir(), "work origin kept");
    let cfg = std::fs::read_to_string(ws.root.join(".vc-config.md")).expect("config");
    assert!(cfg.contains("agent-dir = \".agentsession\""), "{cfg}");
    assert!(cfg.contains("agent-repo = \"ws.agentsession\""), "{cfg}");
    let ignore = std::fs::read_to_string(ws.root.join(".gitignore")).expect("gitignore");
    assert!(ignore.lines().any(|l| l == "/.agentsession"), "{ignore}");
    assert_eq!(std::fs::read_link(&ws.link).expect("symlink"), agent_to);
    let out = text(&run_ok(
        fx.cmd().args(["status", "-s", "b"]).current_dir(&ws.root),
    ));
    assert!(out.contains("status: clean"), "committed and pushed: {out}");

    let out = text(&run_ok(&mut rename(
        &fx,
        &ws.root,
        &["--yes", "--local", ".agentsession", ".agent-session"],
    )));
    assert!(out.contains("kept on this machine"), "{out}");
    assert!(
        !out.contains("repo rename: point the symlink"),
        "no step is echoed without -v: {out}"
    );
    let out = text(&run_ok(
        fx.cmd().args(["status", "-s", "b"]).current_dir(&ws.root),
    ));
    assert!(out.contains("status: clean"), "--local commits: {out}");
    let out = text(&run_ok(
        fx.cmd()
            .args(["sync", "-s", "b", "--dry-run"])
            .current_dir(&ws.root),
    ));
    // Both sides: the pair's commit places the agent `main` as well.
    assert!(
        out.contains("ahead") && !out.contains("up to date"),
        "--local pushes nothing: {out}"
    );
}

/// CURRENT says the side with no `-s`, the agent directory the agent
/// side alone; the first line names the directory and the remote both;
/// a directory name in the remote's form is refused unless `--remote`
/// names the remote; and `--remote` names the work remote, the agent
/// remote following it rather than the directory.
#[test]
fn the_path_says_the_side_and_remote_names_the_remote() {
    let fx = CliFixture::new("rename-side");
    let ws = make_ws(&fx);
    let agent = ws.root.join(".agent-session");
    let agent_s = agent.to_str().expect("utf-8").to_string();
    let root = ws.root.to_str().expect("utf-8").to_string();

    let out = text(&run_ok(&mut rename(
        &fx,
        &fx.base,
        &["--dry-run", &agent_s, ".agentsession"],
    )));
    let head = format!(
        "the agent side of the workspace at '{}': the directory '.agent-session' to \
         '.agentsession', the origin 'ws.agent-session.git' to 'ws.agentsession.git'",
        ws.root.canonicalize().expect("root").display()
    );
    assert!(out.contains(&head), "{out}");
    assert!(!out.contains("move the work repo"), "{out}");
    let point = format!(
        "point the symlink {} at {}",
        ws.link.display(),
        ws.root
            .canonicalize()
            .expect("root")
            .join(".agentsession")
            .display()
    );
    assert!(out.contains(&point), "{out}");
    assert!(!out.contains("remove the symlink"), "{out}");

    let out = text(&run_err(&mut rename(
        &fx,
        &fx.base,
        &["--dry-run", &agent_s, "ws.agentsession"],
    )));
    assert!(
        out.contains("reads as its remote's name") && out.contains("'.agentsession'"),
        "{out}"
    );
    let out = text(&run_ok(&mut rename(
        &fx,
        &fx.base,
        &[
            "--dry-run",
            &agent_s,
            "ws.agentsession",
            "--remote",
            "ws.agentsession",
        ],
    )));
    assert!(
        out.contains("the directory '.agent-session' to 'ws.agentsession'"),
        "{out}"
    );

    let out = text(&run_ok(&mut rename(
        &fx,
        &fx.base,
        &["--dry-run", &root, "ws2", "--remote", "other"],
    )));
    assert!(
        out.contains("the directory to 'ws2', the origin 'ws.git' to 'other.git'"),
        "{out}"
    );
    assert!(
        out.contains("ws2.agent-session.git") && out.contains("to \"ws2.agent-session\""),
        "the agent remote follows the directory, not --remote: {out}"
    );
    let out = text(&run_err(&mut rename(
        &fx,
        &fx.base,
        &["--dry-run", &root, "ws2", "--remote", "a/b"],
    )));
    assert!(out.contains("--remote:"), "{out}");
    all_there(&ws);
}

/// `--remote` with NEW left off renames the remote alone, on either
/// side: the directory and the symlink kept, the first line saying so,
/// and on the work side the agent remote kept, the base it follows
/// unchanged; CURRENT alone is
/// refused; and the agent side's run renames its bare origin and the
/// config's name for it, the workspace syncing after.
#[test]
fn the_remote_is_renamed_alone_without_new() {
    let fx = CliFixture::new("rename-remote-alone");
    let ws = make_ws(&fx);
    let agent = ws.root.join(".agent-session");
    let agent_s = agent.to_str().expect("utf-8").to_string();
    let root = ws.root.to_str().expect("utf-8").to_string();
    let shown = ws.root.canonicalize().expect("root");

    let out = text(&run_err(&mut rename(&fx, &fx.base, &["--dry-run", &root])));
    assert!(out.contains("required"), "{out}");

    let out = text(&run_ok(&mut rename(
        &fx,
        &fx.base,
        &["--dry-run", &root, "--remote", "other"],
    )));
    let head = format!(
        "the workspace at '{}': the remote alone, the directory 'ws' kept, the origin 'ws.git' \
         to 'other.git'",
        shown.display()
    );
    assert!(out.contains(&head), "{out}");
    assert!(
        !out.contains("agent-session.git to"),
        "the agent origin stays: {out}"
    );
    assert!(
        !out.contains("agent-repo"),
        "the agent remote's name stays: {out}"
    );
    assert!(!out.contains("move the work repo"), "{out}");
    assert!(!out.contains("symlink"), "{out}");

    let out = text(&run_ok(&mut rename(
        &fx,
        &fx.base,
        &["--dry-run", &agent_s, "--remote", "ws.x"],
    )));
    let head = format!(
        "the agent side of the workspace at '{}': the remote alone, the directory \
         '.agent-session' kept, the origin 'ws.agent-session.git' to 'ws.x.git'",
        shown.display()
    );
    assert!(out.contains(&head), "{out}");
    for absent in ["set repos.agent-dir", "set the line", "symlink", "move the"] {
        assert!(!out.contains(absent), "{absent}: {out}");
    }
    all_there(&ws);

    let out = text(&run_ok(&mut rename(
        &fx,
        &fx.base,
        &["--yes", &agent_s, "--remote", "ws.x"],
    )));
    assert!(out.contains("rename: done"), "{out}");
    assert!(agent.is_dir(), "the agent directory is kept");
    assert!(ws.remotes.join("ws.x.git").is_dir(), "agent origin moved");
    assert_eq!(std::fs::read_link(&ws.link).expect("symlink"), agent);
    let cfg = std::fs::read_to_string(ws.root.join(".vc-config.md")).expect("config");
    assert!(cfg.contains("agent-repo = \"ws.x\""), "{cfg}");
    assert!(cfg.contains("agent-dir = \".agent-session\""), "{cfg}");
    let out = text(&run_ok(
        fx.cmd()
            .args(["sync", "-s", "b", "--dry-run"])
            .current_dir(&ws.root),
    ));
    assert!(out.contains("up to date"), "{out}");
}

/// The names a rename is not given follow the work directory's name,
/// not the work remote's: with the work remote renamed apart from its
/// directory, `ws.work`, a rename of the workspace keeps each name's
/// suffix, `ws2.work` and `ws2.agent-session`, and an agent-side
/// rename's dot-led directory gives `ws.<suffix>`, not
/// `ws.work.<suffix>`.
#[test]
fn unnamed_names_follow_the_work_directory() {
    let fx = CliFixture::new("rename-base");
    let ws = make_ws(&fx);
    let root = ws.root.to_str().expect("utf-8").to_string();
    let agent = ws.root.join(".agent-session");
    let agent_s = agent.to_str().expect("utf-8").to_string();

    run_ok(&mut rename(
        &fx,
        &fx.base,
        &["--yes", &root, "--remote", "ws.work"],
    ));
    assert!(
        ws.remotes.join("ws.work.git").is_dir(),
        "work origin renamed"
    );

    let out = text(&run_ok(&mut rename(
        &fx,
        &fx.base,
        &["--dry-run", &root, "ws2"],
    )));
    assert!(
        out.contains("the origin 'ws.work.git' to 'ws2.work.git'"),
        "the work remote keeps its suffix: {out}"
    );
    assert!(
        out.contains("to \"ws2.agent-session\""),
        "the agent remote follows the directory: {out}"
    );
    assert!(!out.contains("keep the agent remote"), "{out}");

    let out = text(&run_ok(&mut rename(
        &fx,
        &fx.base,
        &["--dry-run", &agent_s, ".a"],
    )));
    assert!(
        out.contains("the origin 'ws.agent-session.git' to 'ws.a.git'"),
        "the dot-led directory is a suffix on the directory's name: {out}"
    );
    assert!(
        ws.root.is_dir() && agent.is_dir(),
        "the dry runs move nothing"
    );
    assert!(ws.remotes.join("ws.work.git").is_dir(), "{:?}", ws.remotes);
}

/// `vc-x1 repo move <args>` from `dir`.
fn relocate(fx: &CliFixture, dir: &Path, args: &[&str]) -> std::process::Command {
    let mut c = fx.cmd();
    c.args(["repo", "move"]).args(args).current_dir(dir);
    c
}

/// Point `repo`'s origin at `url` in its git config, as a hand edit
/// would.
fn set_origin(repo: &Path, url: &str) {
    let cfg = repo.join(".git").join("config");
    let text = std::fs::read_to_string(&cfg).expect("git config");
    let mut out = String::new();
    let mut in_origin = false;
    for line in text.lines() {
        if line.trim_start().starts_with('[') {
            in_origin = line.trim() == "[remote \"origin\"]";
        }
        if in_origin && line.trim_start().starts_with("url = ") {
            out.push_str(&format!("\turl = {url}\n"));
        } else {
            out.push_str(line);
            out.push('\n');
        }
    }
    std::fs::write(&cfg, out).expect("write git config");
}

/// A move puts the workspace under DIR with its name, rewrites a
/// relative origin for the new place and keeps an absolute one, makes
/// the symlink for the new root, and the workspace syncs from there.
/// DIR missing and DIR inside the workspace are refused first.
#[test]
fn a_move_puts_the_workspace_in_another_directory() {
    let fx = CliFixture::new("move");
    let ws = make_ws(&fx);
    let root = ws.root.to_str().expect("utf-8").to_string();
    set_origin(&ws.root, "../remotes/ws.git");

    let out = text(&run_err(&mut relocate(
        &fx,
        &fx.base,
        &["-s", "b", "--dry-run", &root, "nowhere"],
    )));
    assert!(out.contains("make it first"), "{out}");
    let inside = ws.root.join("sub");
    std::fs::create_dir(&inside).expect("mkdir");
    let out = text(&run_err(&mut relocate(
        &fx,
        &fx.base,
        &[
            "-s",
            "b",
            "--dry-run",
            &root,
            inside.to_str().expect("utf-8"),
        ],
    )));
    assert!(out.contains("inside the workspace"), "{out}");
    std::fs::remove_dir(&inside).expect("rmdir");

    let dest = fx.path("deeper").join("place");
    std::fs::create_dir_all(&dest).expect("mkdir");
    let dest_s = dest.to_str().expect("utf-8").to_string();
    let out = text(&run_ok(&mut relocate(
        &fx,
        &fx.base,
        &["-s", "b", "--yes", &root, &dest_s],
    )));
    assert!(out.contains("move: done"), "{out}");
    let root_to = dest.canonicalize().expect("dest").join("ws");
    assert!(!ws.root.exists(), "the old place is empty");
    assert!(
        root_to.join(".agent-session").is_dir(),
        "agent repo moved with it"
    );
    let git_cfg = std::fs::read_to_string(root_to.join(".git").join("config")).expect("config");
    assert!(
        git_cfg.contains("url = ../../../remotes/ws.git"),
        "{git_cfg}"
    );
    let agent_cfg =
        std::fs::read_to_string(root_to.join(".agent-session").join(".git").join("config"))
            .expect("agent config");
    assert!(
        agent_cfg.contains("ws.agent-session.git"),
        "absolute kept: {agent_cfg}"
    );
    assert!(ws.link.symlink_metadata().is_err(), "old symlink removed");
    let links: Vec<PathBuf> = std::fs::read_dir(ws.link.parent().expect("projects"))
        .expect("projects")
        .map(|e| e.expect("entry").path())
        .collect();
    assert_eq!(links.len(), 1, "{links:?}");
    assert_eq!(
        std::fs::read_link(&links[0]).expect("a symlink"),
        root_to.join(".agent-session")
    );

    let out = text(&run_ok(
        fx.cmd()
            .args(["sync", "-s", "b", "--dry-run"])
            .current_dir(&root_to),
    ));
    assert!(out.contains("up to date"), "{out}");
}
