//! CLI subprocess tests for `vc-x1 sync`: the "two machines" flow.
//!
//! Drives the whole scenario through the binary: `vc-x1 init` a
//! project with local bare remotes, `vc-x1 clone` it twice (trA /
//! trB), change + `vc-x1 push` on trA, then `vc-x1 sync` on trB and
//! verify trB's `main` moved to the pushed head. Raw `jj` is used
//! only to inspect results, never to mutate.
//!
//! The two init/clone incompatibilities this test used to work
//! around inline (bugs.md #1 and #2) were fixed at 0.76.0-5:
//! init's local bares are created with `--initial-branch=main`,
//! and its agent bare's name is recorded in the work config, which
//! is what clone reads to find it. A relative
//! local-path TARGET now resolves on both sides too, so the
//! absolute-path requirement is gone.

mod common;

use std::fs;
use std::path::{Path, PathBuf};

use common::{CliFixture, cid, run_err, run_ok};

/// Directory holding the binary under test, for prepending to
/// `PATH` so subcommands that re-invoke the binary (push
/// preflight) find the same build. The env-var name is
/// built from `CARGO_PKG_NAME` so a Cargo.toml rename needs no
/// edit here.
fn bin_dir() -> PathBuf {
    Path::new(env!(concat!("CARGO_BIN_EXE_", env!("CARGO_PKG_NAME"))))
        .parent()
        .expect("binary has a parent dir")
        .to_path_buf()
}

/// `PATH` value with the test binary's dir prepended.
fn test_path() -> String {
    let orig = std::env::var("PATH").unwrap_or_default();
    format!("{}:{orig}", bin_dir().display())
}

/// Write a minimal jj user config under the fixture's isolated HOME
/// so jj invocations spawned inside `vc-x1` have an identity.
/// Fixture state after the shared peer-push setup: two clones of
/// one init'ed project, with trA's pushed head recorded.
struct PeerPush {
    fx: CliFixture,
    tr_b: PathBuf,
    /// Commit id of the change trA pushed to the shared remote.
    pushed: String,
}

/// Shared setup: `vc-x1 init` with local bare remotes, `vc-x1
/// clone` trB then trA, a change on trA made by `rung commit` and
/// published by `push -s w`.
///
/// Push notes: `-s w` publishes the work half only, the agent half
/// being out of scope. PATH carries the binary under test.
fn setup_peer_push(tag: &str) -> PeerPush {
    let fx = CliFixture::new(tag);

    // vc-x1 init ./tr --repo local=<base>
    run_ok(
        fx.cmd()
            .current_dir(&fx.base)
            .args(["init", "./tr"])
            .arg("--repo")
            .arg(format!("local={}", fx.base.display())),
    );

    // vc-x1 clone <work-remote> trB / trA (B first, so its
    // main@origin is the pre-push head). A relative source
    // exercises the bugs.md #2 fix: both sides resolve it
    // against the invoking cwd.
    let work_remote = PathBuf::from("./remote-work.git");
    for name in ["trB", "trA"] {
        run_ok(
            fx.cmd()
                .current_dir(&fx.base)
                .arg("clone")
                .arg(&work_remote)
                .arg("--name")
                .arg(name),
        );
    }
    let tr_a = fx.path("trA");
    let tr_b = fx.path("trB");
    let pre_main = cid(&fx.home, &tr_b, "main");

    fs::write(tr_a.join("from-a.txt"), "from clone A\n").expect("write trA change");
    run_ok(fx.cmd().current_dir(&tr_a).env("PATH", test_path()).args([
        "rung",
        "commit",
        "--bookmark",
        "topic",
        "--land",
        "main",
        "-s",
        "b",
        "--title",
        "feat: from clone A",
        "--body",
        "add from-a.txt",
    ]));
    run_ok(fx.cmd().current_dir(&tr_a).env("PATH", test_path()).args([
        "push",
        "-s",
        "w",
        "--bookmark",
        "main",
    ]));
    let pushed = cid(&fx.home, &tr_a, "main");
    assert_ne!(pre_main, pushed, "trA's push should advance the remote");

    PeerPush { fx, tr_b, pushed }
}

/// Assert trB ended in the fully-synced state: work-repo `main` at
/// the pushed head with `@` repositioned onto it, and the bot
/// repo's `@` repositioned onto its `main`.
fn assert_trb_synced(p: &PeerPush) {
    let home = &p.fx.home;
    assert_eq!(
        cid(home, &p.tr_b, "main"),
        p.pushed,
        "trB's main should move to trA's pushed head"
    );
    assert_eq!(
        cid(home, &p.tr_b, "@-"),
        p.pushed,
        "trB's @ should be repositioned onto the new main"
    );
    let bot = p.tr_b.join(".agent-session");
    assert_eq!(
        cid(home, &bot, "@-"),
        cid(home, &bot, "main"),
        "trB/.agent-session's @ should be repositioned onto its main"
    );
}

/// `vc-x1 sync -s b` (the invocation a user reaches for): trB
/// must end fully synced: main at trA's pushed head, `@`
/// repositioned in both repos. Encodes the t1A/t1B transcript
/// (2026-07-02) where the pre-0.67.0 check-mode default left `@-`
/// on the pre-fetch tip. It was red until 0.67.0-2 made sync
/// single-mode.
#[test]
fn cli_sync_both_moves_main_and_at_after_peer_push() {
    let p = setup_peer_push("sync-default-peer-push");
    run_ok(
        p.fx.cmd()
            .current_dir(&p.tr_b)
            .env("PATH", test_path())
            .args(["sync", "-s", "b"]),
    );
    assert_trb_synced(&p);
}

/// A bare `vc-x1 sync` outside any repo takes `-s p`, saying so, and
/// fails there, a default never reaching past the directory it runs in.
#[test]
fn cli_sync_without_scope_defaults_to_the_plain_repo() {
    let fx = CliFixture::new("sync-no-scope");
    let out = run_err(fx.cmd().current_dir(&fx.base).arg("sync"));
    let said = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(said.contains("sync: -s p, the default"), "got: {said}");
}

/// `--check` and `--no-check` are gone: a stale script invocation
/// must fail loudly rather than silently flip semantics.
#[test]
fn cli_sync_check_flags_rejected() {
    let fx = CliFixture::new("sync-check-flags-rejected");
    run_err(fx.cmd().current_dir(&fx.base).args(["sync", "--check"]));
    run_err(fx.cmd().current_dir(&fx.base).args(["sync", "--no-check"]));
}
