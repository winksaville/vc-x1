//! CLI subprocess tests for shell completion of path arguments.
//!
//! The binary answers `COMPLETE=<shell> vc -- vc <args>` with
//! the candidates for the last argument, which is how the
//! `source <(COMPLETE=bash vc)` hook asks. The fish protocol
//! prints one candidate per line, so it is the one read here. A
//! path argument completes only when clap knows it is one: a
//! `PathBuf`, or a `value_hint` on anything else. One test types into
//! a real bash, since bash cuts a word before the binary is asked.

mod common;

use common::{CliFixture, run_ok};

/// The candidates the binary offers for the last of `args`, run in
/// `dir`.
fn complete(fx: &CliFixture, dir: &std::path::Path, args: &[&str]) -> Vec<String> {
    let bin = "vc";
    let out = run_ok(
        fx.cmd()
            .current_dir(dir)
            .env("COMPLETE", "fish")
            .arg("--")
            .arg(bin)
            .args(args),
    );
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(|l| l.split('\t').next().unwrap_or(l).to_string()) // OK: split always yields a first piece
        .collect()
}

/// Every argument that takes a path completes one, the ones typed as
/// a `String` or parsed by a function of their own included.
#[test]
fn path_arguments_complete() {
    let fx = CliFixture::new("complete-paths");
    let dir = fx.path("tree");
    std::fs::create_dir_all(dir.join("src")).expect("mkdir src");
    std::fs::write(dir.join("notes.md"), "notes\n").expect("write notes");

    let cases: &[(&[&str], &str)] = &[
        (&["init", "sr"], "src/"),
        (&["clone", "sr"], "src/"),
        (&["symlink", "create", "--target", "sr"], "src/"),
        (&["lookup", "no"], "notes.md"),
        (&["lookup", "-s", "work", "no"], "notes.md"),
        (&["init", "x", "--config", "no"], "notes.md"),
        (&["init", "x", "--local-remotes", "sr"], "src/"),
        (&["config", "current", "no"], "notes.md"),
        (&["config", "merge", "no"], "notes.md"),
        (&["config", "check", "no"], "notes.md"),
        // Already a `PathBuf`, so it completed before the hints.
        (&["markdown", "check", "no"], "notes.md"),
    ];
    for (args, want) in cases {
        let got = complete(&fx, &dir, args);
        assert!(
            got.iter().any(|c| c == want),
            "{args:?} offers {want}: {got:?}"
        );
    }
}

/// Every argument that takes an existing bookmark completes its name,
/// the work-repo's with no label, and `push`'s `-b` and `-r` read a repo
/// label first, keep it on each name, and complete after a comma.
#[test]
fn bookmark_arguments_complete() {
    let fx = CliFixture::new("complete-bookmarks");
    run_ok(
        fx.cmd()
            .current_dir(&fx.base)
            .args(["init", "./tr"])
            .arg("--repo")
            .arg(format!("local={}", fx.base.display())),
    );
    let work = fx.path("tr");
    run_ok(
        fx.cmd()
            .current_dir(&work)
            .args(["bookmark", "create", "-s", "w", "wb-one", "@-"]),
    );
    run_ok(
        fx.cmd()
            .current_dir(&work)
            .args(["bookmark", "create", "-s", "a", "ab-one", "@-"]),
    );

    let cases: &[(&[&str], &str)] = &[
        (&["push", "-b", "wb"], "wb-one"),
        (&["push", "-b", "w#wb"], "w#wb-one"),
        (&["push", "-b", "a#ab"], "a#ab-one"),
        (&["push", "-b", "wb-one,a#ab"], "wb-one,a#ab-one"),
        (&["push", "-r", "wb"], "wb-one"),
        // A positional completes as `-b` does.
        (&["push", "wb"], "wb-one"),
        (&["push", "wb-one", "a#ab"], "a#ab-one"),
        (&["push", "new=ma"], "new=main"),
        (&["push", "-r", "a#ab"], "a#ab-one"),
        (&["bookmark", "delete", "wb"], "wb-one"),
        // origin's bookmark, as jj names it, deleted there alone.
        (&["bookmark", "delete", "main@"], "main@origin"),
        (&["bookmark", "delete", "--push", "main@or"], "main@origin"),
        (&["bookmark", "move", "wb"], "wb-one"),
        (&["bookmark", "move", "wb-one", "ma"], "main"),
        (&["bookmark", "rename", "wb"], "wb-one"),
        (&["bookmark", "create", "new-one", "wb"], "wb-one"),
        (&["rung", "commit", "--bookmark", "wb"], "wb-one"),
        (&["cycle", "close", "ma"], "main"),
        (&["cycle", "land", "ma"], "main"),
        // A new name completes the existing ones, to edit.
        (&["bookmark", "rename", "wb-one", "wb"], "wb-one"),
        (&["bookmark", "create", "wb"], "wb-one"),
        // The revision after `=` completes from the label's repo.
        (&["push", "-b", "new=ma"], "new=main"),
        (&["push", "-b", "a#new=ab"], "a#new=ab-one"),
        (&["push", "-b", "wb-one,w#new=wb"], "wb-one,w#new=wb-one"),
        // A revision adds origin's once an `@` is typed.
        (&["push", "-b", "w#new=main@"], "w#new=main@origin"),
        (&["push", "new=main@or"], "new=main@origin"),
        (&["push", "-b", "a#new=main@"], "a#new=main@origin"),
        (&["push", "-r", "main@"], "main@origin"),
        (&["bookmark", "create", "new-one", "main@"], "main@origin"),
        (&["bookmark", "move", "wb-one", "main@"], "main@origin"),
    ];
    for (args, want) in cases {
        let got = complete(&fx, &work, args);
        assert!(
            got.iter().any(|c| c == want),
            "{args:?} offers {want}: {got:?}"
        );
    }
    // No label is the work-repo's, so the agent-repo's name is not
    // offered.
    let got = complete(&fx, &work, &["bookmark", "delete", "ab"]);
    assert!(got.is_empty(), "{got:?}");
}

/// Whether `prog` runs, asked with `arg`, and its output holds `want`.
fn runs(prog: &str, arg: &str, want: &str) -> bool {
    // Register entry 4 (clippy.toml): the probe for the real bash test.
    #[allow(clippy::disallowed_methods)]
    let out = std::process::Command::new(prog).arg(arg).output();
    out.is_ok_and(|o| String::from_utf8_lossy(&o.stdout).contains(want))
}

/// In a real bash, with bash's own word breaks, a word bash cuts at
/// `@` or `=` completes whole: `NAME@` to `NAME@origin`, the `<REV>`
/// of `NAME=<REV>`, and both at once. The keys are typed into an
/// interactive bash through the pseudo-terminal util-linux `script`
/// makes, each after bash has shown what the one before it waits for,
/// a new prompt or the completed word, so bash reads them as typed.
/// Skipped where there is no bash or no util-linux `script`.
#[test]
fn bash_completes_a_word_it_cuts() {
    use std::io::{Read, Write};
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant};
    if !runs("bash", "--version", "GNU bash") || !runs("script", "--version", "util-linux") {
        eprintln!("skipped: no bash, or no util-linux script");
        return;
    }
    let fx = CliFixture::new("complete-bash");
    run_ok(
        fx.cmd()
            .current_dir(&fx.base)
            .args(["init", "./tr"])
            .arg("--repo")
            .arg(format!("local={}", fx.base.display())),
    );
    let work = fx.path("tr");
    run_ok(
        fx.cmd()
            .current_dir(&work)
            .args(["bookmark", "create", "-s", "w", "wb-one", "@-"]),
    );
    let bin_dir = std::path::Path::new(env!("CARGO_BIN_EXE_vc"))
        .parent()
        .expect("the binary's directory");
    let path = format!(
        "{}:{}",
        bin_dir.display(),
        std::env::var("PATH").unwrap_or_default() // OK: no PATH leaves the binary's directory alone
    );
    // Register entry 4 (clippy.toml): a real bash, through a
    // pseudo-terminal, checks the completion it is given.
    #[allow(clippy::disallowed_methods)]
    let mut shell = std::process::Command::new("script");
    shell
        .args(["-q", "-c", "bash --norc --noprofile -i", "/dev/null"])
        .current_dir(&work)
        .env("PATH", path)
        .env("PS1", "$ ")
        .env("HOME", &fx.home)
        .env("XDG_CONFIG_HOME", fx.home.join(".config"))
        .env_remove("JJ_CONFIG")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null());
    let mut child = shell.spawn().expect("script runs");
    let mut keys = child.stdin.take().expect("stdin");
    let mut stdout = child.stdout.take().expect("stdout");
    let seen = Arc::new(Mutex::new(String::new()));
    let reader = {
        let seen = Arc::clone(&seen);
        std::thread::spawn(move || {
            let mut buf = [0u8; 4096];
            while let Ok(n) = stdout.read(&mut buf)
                && n > 0
            {
                let text = String::from_utf8_lossy(&buf[..n]);
                seen.lock().expect("the output").push_str(&text);
            }
        })
    };
    let prompts = |out: &str| out.matches("$ ").count();
    // Bash's output so far, once `done` holds of it or ten seconds
    // pass, the assertions below then saying what was missing.
    let wait_for = |done: &dyn Fn(&str) -> bool| {
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(10) {
            if done(&seen.lock().expect("the output")) {
                return;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    };
    wait_for(&|out| prompts(out) >= 1);
    // Each line typed, and what bash shows once it has read it: the
    // completed word, or with `None` a new prompt.
    for (typed, shown) in [
        ("source <(COMPLETE=bash vc)\n", None),
        ("vc bookmark delete main@\t", Some("delete main@origin ")),
        ("\x03", None),
        ("vc push -b w#new=wb\t", Some("-b w#new=wb-one ")),
        ("\x03", None),
        ("vc push w#new=main@\t", Some("push w#new=main@origin ")),
        ("\x03", None),
    ] {
        let before = prompts(&seen.lock().expect("the output"));
        keys.write_all(typed.as_bytes()).expect("type");
        keys.flush().expect("flush");
        wait_for(&|out| match shown {
            Some(word) => out.contains(word),
            None => prompts(out) > before,
        });
    }
    keys.write_all(b"exit\n").expect("type");
    drop(keys);
    child.wait().expect("bash exits");
    reader.join().expect("the reader");
    let out = seen.lock().expect("the output").clone();
    for want in [
        "delete main@origin ",
        "-b w#new=wb-one ",
        "push w#new=main@origin ",
    ] {
        assert!(out.contains(want), "bash completes {want:?}: {out:?}");
    }
}

/// In one bash that sources the scripts of `vc` and `vc-dev`, each name
/// has a function of its own, and each asks its own binary. A path asks
/// the binary at that path, `~` in it the home directory, and a word
/// that is no program, an alias, the binary the script was written by.
/// The binaries asked are stand-ins that print who they are, since two
/// names of one build answer the same. Skipped where there is no bash.
#[test]
fn each_name_completes_by_its_own_binary() {
    use std::os::unix::fs::{PermissionsExt, symlink};
    if !runs("bash", "--version", "GNU bash") {
        return;
    }
    let fx = CliFixture::new("complete-names");
    let real = fx.path("real");
    std::fs::create_dir_all(&real).expect("mkdir");
    for name in ["vc", "vc-dev"] {
        symlink(env!("CARGO_BIN_EXE_vc"), real.join(name)).expect("symlink");
    }
    for dir in [fx.path("installed"), fx.path("other"), fx.home.join("mine")] {
        std::fs::create_dir_all(&dir).expect("mkdir");
        for name in ["vc", "vc-dev"] {
            let file = dir.join(name);
            let who = format!(
                "{}/{name}",
                dir.file_name().expect("a name").to_string_lossy()
            );
            std::fs::write(&file, format!("#!/bin/sh\necho {who}\n")).expect("write");
            std::fs::set_permissions(&file, PermissionsExt::from_mode(0o755)).expect("chmod");
        }
    }
    let script = r#"
        for name in vc vc-dev; do source <(COMPLETE=bash "$REAL/$name"); done
        complete -p vc vc-dev | grep -o '_clap_complete_[a-z_]*'
        PATH=$INSTALLED:$PATH
        ask() {
            COMP_WORDS=("$2" cyc) COMP_CWORD=1 COMP_LINE="$2 cyc" COMP_POINT=$((${#2} + 4)) COMP_TYPE=9
            "_clap_complete_$1" "$2" cyc "$2"
            echo "$2: ${COMPREPLY[*]}"
        }
        ask vc vc
        ask vc_dev vc-dev
        ask vc ./other/vc
        ask vc '~/mine/vc'
        ask vc an-alias
    "#;
    // Register entry 4 (clippy.toml): a real bash runs the scripts.
    #[allow(clippy::disallowed_methods)]
    let mut bash = std::process::Command::new("bash");
    let out = run_ok(
        bash.args(["--norc", "--noprofile", "-c", script])
            .current_dir(&fx.base)
            .env("HOME", &fx.home)
            .env("XDG_CONFIG_HOME", fx.home.join(".config"))
            .env("REAL", &real)
            .env("INSTALLED", fx.path("installed")),
    );
    let out = String::from_utf8_lossy(&out.stdout);
    assert_eq!(
        out.lines().map(str::trim_end).collect::<Vec<_>>(),
        [
            "_clap_complete_vc",
            "_clap_complete_vc_dev",
            "vc: installed/vc",
            "vc-dev: installed/vc-dev",
            "./other/vc: other/vc",
            "~/mine/vc: mine/vc",
            "an-alias: cycle",
        ],
        "{out}"
    );
}
