//! CLI subprocess tests for `vc-x1 rung commit` and `vc-x1 push`.
//!
//! Each test drives the binary in a `CliFixture`, whose isolated
//! home holds the jj config every `vc-x1` and `jj` child reads, so a
//! test sets jj settings there and the user's config has no say.

mod common;

use std::fs;
use std::path::PathBuf;

use common::{CliFixture, cid, jj, run_err, run_ok};

/// A workspace under a fixture's own jj config with a 1KiB
/// `snapshot.max-new-file-size`, a work file in `@`, and the paths
/// of both repos.
fn small_limit_workspace(tag: &str) -> (CliFixture, PathBuf, PathBuf) {
    let fx = CliFixture::new(tag);
    run_ok(
        fx.cmd()
            .current_dir(&fx.base)
            .args(["init", "./tr"])
            .arg("--repo")
            .arg(format!("local={}", fx.base.display())),
    );
    // The limit, in the fixture's own jj config, after init so the
    // workspace is made under the default.
    let config = fx.home.join(".config/jj/config.toml");
    let mut text = fs::read_to_string(&config).expect("read fixture jj config");
    text.push_str("[snapshot]\nmax-new-file-size = \"1KiB\"\n");
    fs::write(&config, text).expect("write fixture jj config");
    let work = fx.path("tr");
    let agent = work.join(".agent-session");
    fs::write(work.join("hello.txt"), "hi\n").expect("write work file");
    (fx, work, agent)
}

/// The output of a failed run, both streams.
fn said(out: &std::process::Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

/// A new file over `snapshot.max-new-file-size` in either repo stops
/// `rung commit -s b` before either repo commits, naming the file. The
/// pair's commit once committed both repos without a refused session
/// transcript and said nothing (m-10-0 in the messages repo).
#[test]
fn cli_commit_stops_on_a_file_the_size_limit_refused() {
    for side in ["work", "agent"] {
        let (fx, work, agent) = small_limit_workspace("commit-too-large");
        let repo = if side == "work" { &work } else { &agent };
        fs::write(repo.join("transcript.jsonl"), vec![b'x'; 2048]).expect("write big file");
        let work_main = cid(&fx.home, &work, "main");
        let agent_main = cid(&fx.home, &agent, "main");

        let out = run_err(fx.cmd().current_dir(&work).args([
            "rung",
            "commit",
            "--bookmark",
            "topic",
            "-s",
            "b",
            "--title",
            "feat: too large",
            "--body",
            "body",
        ]));
        let said = said(&out);
        assert!(
            said.contains("  transcript.jsonl: 2.0KiB"),
            "{side}: {said}"
        );
        assert_eq!(
            cid(&fx.home, &work, "main"),
            work_main,
            "{side}: work main moved"
        );
        assert_eq!(
            cid(&fx.home, &agent, "main"),
            agent_main,
            "{side}: agent main moved"
        );
        for r in [&work, &agent] {
            let ops = jj(
                &fx.home,
                r,
                &["op", "log", "--no-graph", "-T", "description ++ \"\\n\""],
            );
            assert!(
                !ops.contains("restore to operation"),
                "{side}: rolled back:\n{ops}"
            );
            // The newest op is init's own or a snapshot, never a
            // commit made by the refused run.
            let newest = ops.lines().next().unwrap_or(""); // OK: a log has a line
            assert!(
                !newest.starts_with("commit "),
                "{side}: a commit was made:\n{ops}"
            );
        }
        let files = jj(&fx.home, &work, &["file", "list", "-r", "@"]);
        assert!(
            files.contains("hello.txt"),
            "{side}: @ lost its change:\n{files}"
        );
    }
}

/// A refused file in the agent journal stops `push -s b` at its plan,
/// naming the file, before anything is mutated: the work half, made
/// by `rung commit -s w`, stays unpublished and no rollback runs.
#[test]
fn cli_push_stops_on_a_journal_file_the_size_limit_refused() {
    let (fx, work, agent) = small_limit_workspace("push-too-large");
    run_ok(fx.cmd().current_dir(&work).args([
        "rung",
        "commit",
        "--bookmark",
        "topic",
        "-s",
        "w",
        "--title",
        "feat: the work half",
        "--body",
        "body",
    ]));
    fs::write(agent.join("transcript.jsonl"), vec![b'x'; 2048]).expect("write big file");
    let work_main = cid(&fx.home, &work, "main");
    let agent_main = cid(&fx.home, &agent, "main");

    let out = run_err(fx.cmd().current_dir(&work).args(["push", "-s", "b"]));
    let said = said(&out);
    assert!(said.contains("  transcript.jsonl: 2.0KiB"), "{said}");
    assert_eq!(cid(&fx.home, &work, "main"), work_main, "work main moved");
    assert_eq!(
        cid(&fx.home, &agent, "main"),
        agent_main,
        "agent main moved"
    );
    for r in [&work, &agent] {
        let ops = jj(
            &fx.home,
            r,
            &["op", "log", "--no-graph", "-T", "description ++ \"\\n\""],
        );
        assert!(!ops.contains("restore to operation"), "rolled back:\n{ops}");
    }
}

/// `repo`'s newest operation id, read without a snapshot.
fn op_head(home: &std::path::Path, repo: &std::path::Path) -> String {
    jj(
        home,
        repo,
        &[
            "op",
            "log",
            "--no-graph",
            "--ignore-working-copy",
            "--limit",
            "1",
            "-T",
            "id",
        ],
    )
}

/// The attributes of each of `repo`'s operations after `since`,
/// newest first, read without a snapshot.
fn attributes_after(home: &std::path::Path, repo: &std::path::Path, since: &str) -> Vec<String> {
    let log = jj(
        home,
        repo,
        &[
            "op",
            "log",
            "--no-graph",
            "--ignore-working-copy",
            "-T",
            r#"id ++ "\n" ++ attributes ++ "\n@@\n""#,
        ],
    );
    let mut ops = Vec::new();
    for record in log.split("@@") {
        let (id, attributes) = record
            .trim()
            .split_once('\n')
            .unwrap_or((record.trim(), "")); // OK: an operation with no attributes
        if id == since {
            return ops;
        }
        ops.push(attributes.to_string());
    }
    panic!("{since} is not in {}'s op log:\n{log}", repo.display());
}

/// `rung commit -s b` records its run in both repos: every operation it
/// commits in either carries one `args` line, the program and its
/// build, then the arguments, the title kept and the body left out.
#[test]
fn cli_commit_records_its_run_in_both_repos() {
    let fx = CliFixture::new("commit-run");
    run_ok(
        fx.cmd()
            .current_dir(&fx.base)
            .args(["init", "./tr"])
            .arg("--repo")
            .arg(format!("local={}", fx.base.display())),
    );
    let work = fx.path("tr");
    let agent = work.join(".agent-session");
    fs::write(work.join("hello.txt"), "hi\n").expect("write work file");
    fs::write(agent.join("notes.md"), "notes\n").expect("write agent file");
    let since = [op_head(&fx.home, &work), op_head(&fx.home, &agent)];

    run_ok(fx.cmd().current_dir(&work).args([
        "rung",
        "commit",
        "--bookmark",
        "topic",
        "-s",
        "b",
        "--title",
        "feat: hello",
        "--body",
        "Says hello.",
    ]));

    let program = format!("vc-x1 {}", env!("CARGO_PKG_VERSION"));
    let mut lines = Vec::new();
    for (repo, since) in [&work, &agent].into_iter().zip(&since) {
        let ops = attributes_after(&fx.home, repo, since);
        assert!(!ops.is_empty(), "{}: no operations", repo.display());
        for attributes in &ops {
            assert_eq!(attributes.lines().count(), 1, "one line: {attributes}");
            let line = attributes
                .strip_prefix("args: ")
                .unwrap_or_else(|| panic!("no args line: {attributes}")); // OK: the assertion
            assert!(line.starts_with(&program), "the program first: {line}");
            assert!(
                line.ends_with(" rung commit --bookmark topic -s b --title 'feat: hello'"),
                "the title kept, the body left out: {line}"
            );
            lines.push(line.to_string());
        }
    }
    lines.dedup();
    assert_eq!(lines.len(), 1, "one run, one line: {lines:?}");
}

/// A bare `push` outside any repo takes `-s p`, saying so, and finds
/// no repo there, and the old description flags are errors naming
/// themselves.
#[test]
fn cli_push_defaults_its_scope_and_refuses_the_old_flags() {
    let fx = CliFixture::new("push-flags");
    let out = run_err(fx.cmd().current_dir(&fx.base).arg("push"));
    assert!(
        said(&out).contains("push: -s p, the default"),
        "{}",
        said(&out)
    );
    assert!(said(&out).contains("no Jujutsu repo"), "{}", said(&out));
    let out = run_err(
        fx.cmd()
            .current_dir(&fx.base)
            .args(["push", "-s", "b", "--title", "t"]),
    );
    assert!(said(&out).contains("--title"), "{}", said(&out));
}
