//! CLI subprocess tests for `vc-x1 show`.

mod common;

use std::fs;

use common::{CliFixture, jj, run_ok};

/// The title is in two places: on the `Ids:` line, after the ids and the
/// bookmarks on the commit, and beside `Description:`, with the body alone
/// under it. `@` is marked, in plain text, and no other commit is.
#[test]
fn cli_show_has_the_title_in_ids_and_description() {
    let fx = CliFixture::new("show-title");
    run_ok(
        fx.cmd()
            .current_dir(&fx.base)
            .args(["init", "./tr"])
            .arg("--repo")
            .arg(format!("local={}", fx.base.display())),
    );
    let work = fx.path("tr");
    fs::write(work.join("a.txt"), "a\n").expect("write");
    jj(&fx.home, &work, &["commit", "-m", "feat: a\n\nWhy."]);
    jj(
        &fx.home,
        &work,
        &["bookmark", "create", "topic", "-r", "@-"],
    );

    let args = ["show", "-s", "w", "-r", "@-"];
    let out = run_ok(fx.cmd().current_dir(&work).args(args));
    let out = String::from_utf8_lossy(&out.stdout);
    let lines: Vec<&str> = out.lines().collect();
    let ids = lines.iter().find(|l| l.starts_with("Ids:"));
    let ids = ids.unwrap_or_else(|| panic!("no Ids: {out}")); // OK: the assertion
    assert!(ids.ends_with(" topic | feat: a"), "{ids}");
    let at = lines.iter().position(|l| *l == "Description: feat: a");
    let at = at.unwrap_or_else(|| panic!("no title beside Description: {out}")); // OK: the assertion
    assert_eq!(lines[at + 1], "    Why.", "{out}");
    assert!(!ids.contains('@'), "{ids}");

    let args = ["show", "-s", "w", "-r", "@"];
    let out = run_ok(fx.cmd().current_dir(&work).args(args));
    let out = String::from_utf8_lossy(&out.stdout);
    assert!(out.contains("\nIds:         @ "), "{out}");
    assert!(!out.contains('\u{1b}'), "no escape codes in a pipe: {out}");
}
