//! Integration tests for the push module.
//!
//! End-to-end tests for `push_in` against real dual-repo jj
//! fixtures (bare-git remotes + colocated jj repos under a unique
//! tempdir via `crate::test_helpers::Fixture`). The pair is made by
//! `commit::commit`, the way a rung's is, which advances each repo's
//! bookmark, and push sends them from where they are.
//!
//! Requires `jj` and the compiled `vc-x1` binary in `PATH`.

use super::*;
use crate::commit::{CommitParams, Target, commit};
use crate::options_flags::scope::Side;
use crate::test_helpers::{Fixture, FixturePor, chid, cid, jj_ok, test_ctx};
use std::fs;

/// First line of a revision's description.
fn desc_first_line(repo: &Path, rev: &str) -> String {
    jj_ok(
        repo,
        &[
            "log",
            "-r",
            rev,
            "--no-graph",
            "-T",
            "description.first_line()",
        ],
    )
}

/// Whether a revision's working copy is empty.
fn is_empty(repo: &Path, rev: &str) -> bool {
    jj_ok(repo, &["log", "-r", rev, "--no-graph", "-T", "empty"]) == "true"
}

/// The fixture's pair, by the paths the resolver would give.
fn pair(fx: &Fixture) -> Pair {
    Pair {
        work: fx.work.clone(),
        agent: fx.bot.clone(),
    }
}

/// Both sides, work first.
fn both() -> Scope {
    Scope(vec![Side::Work, Side::Bot])
}

/// Standard test params: the nearest bookmark, `-s b`, no gates.
fn test_params() -> PushParams {
    PushParams {
        revision: None,
        bookmark: None,
        repo: None,
        scope: RepoScope::Sides(both()),
        step: false,
        dry_run: false,
        yes: true,
        forced: crate::common::ForcedPush::Ask,
    }
}

/// Make a rung's pair in the fixture the way `commit` does: a work
/// file and a session line, then `commit -s b` (`agent_now`) or
/// `-s w`, each commit advancing its repo's nearest bookmark. Returns
/// the work and agent `@` change ids read before the commit, which the
/// commits keep.
fn make_pair(fx: &Fixture, title: &str, agent_now: bool) -> (String, String) {
    make_pair_with(fx, title, agent_now, crate::commit::Advance::Line)
}

/// [`make_pair`], with what the commit advances.
fn make_pair_with(
    fx: &Fixture,
    title: &str,
    agent_now: bool,
    advance: crate::commit::Advance,
) -> (String, String) {
    fs::write(fx.work.join(format!("{}.txt", title.len())), title).expect("write work file");
    fs::write(fx.bot.join("session.jsonl"), "{\"line\":1}\n").expect("write session file");
    let work_at = chid(&fx.work, "@");
    let agent_at = chid(&fx.bot, "@");
    let params = CommitParams {
        target: Target::Pair {
            pair: pair(fx),
            agent_now,
        },
        title: Some(title.to_string()),
        body: Some("The problem.\n\n* A facet.\n  - Its solution.\n".to_string()),
        advance,
        push: false,
        dry_run: false,
        rev: None,
        covers: None,
        allow_empty: false,
        same_version: false,
        land_follows: false,
        forced: crate::common::ForcedPush::Refuse,
        agent_bookmark: None,
        no_url_trailer: false,
    };
    commit(&mut test_ctx(), &params).expect("the pair is made");
    (work_at, agent_at)
}

/// The cycle's acceptance test. With changes in the work `@` and the
/// agent `@`, a push of both repos makes no commit and rewrites none:
/// every local bookmark and each `@-` keeps its commit id, each `@`
/// keeps its change id and its changes, and only `origin` moves.
#[test]
fn push_changes_no_commit() {
    let fx = Fixture::new("push-no-commit");
    let (work_at, agent_at) = make_pair(&fx, "feat: a rung", true);
    fs::write(fx.work.join("next.txt"), "the next rung").expect("write");
    fs::write(fx.bot.join("tail.jsonl"), "{\"line\":2}\n").expect("write tail");
    let state = |repo: &Path| {
        (
            jj_ok(
                repo,
                &[
                    "bookmark",
                    "list",
                    "-T",
                    "if(remote, \"\", name ++ \" \" ++ normal_target.commit_id() ++ \"\\n\")",
                ],
            ),
            cid(repo, "@-"),
            chid(repo, "@"),
        )
    };
    let (work_before, agent_before) = (state(&fx.work), state(&fx.bot));
    assert_ne!(cid(&fx.work, "main"), cid(&fx.work, "main@origin"));

    let mut params = test_params();
    params.bookmark = Some("main".to_string());
    push_in(&mut test_ctx(), &pair(&fx), &both(), &params).expect("push");

    assert_eq!(state(&fx.work), work_before, "the work-repo is as it was");
    assert_eq!(state(&fx.bot), agent_before, "the agent-repo is as it was");
    assert!(!is_empty(&fx.work, "@"), "the work @ keeps its changes");
    assert!(
        !is_empty(&fx.bot, "@"),
        "the agent @ keeps the session's tail"
    );
    assert_eq!(chid(&fx.work, "main@origin"), work_at);
    assert_eq!(chid(&fx.bot, "main@origin"), agent_at);
    assert_eq!(cid(&fx.work, "main@origin"), cid(&fx.work, "main"));
    assert_eq!(cid(&fx.bot, "main@origin"), cid(&fx.bot, "main"));
    assert_eq!(desc_first_line(&fx.work, "main"), "feat: a rung");
}

/// A work commit whose agent commit is not made yet, `commit -s w`, is
/// refused by a push of both repos, naming `commit -s a --covers`, and
/// nothing is sent. A push of the work-repo alone has no links to
/// check, and sends it.
#[test]
fn push_of_both_refuses_a_work_commit_with_no_agent_commit() {
    let fx = Fixture::new("push-links-pending");
    let (work_at, _) = make_pair(&fx, "feat: work alone", false);
    let (work_origin, agent_origin) = (cid(&fx.work, "main@origin"), cid(&fx.bot, "main@origin"));

    let err = push_in(&mut test_ctx(), &pair(&fx), &both(), &test_params())
        .expect_err("the link is broken")
        .to_string();
    assert!(err.contains("would leave a link broken"), "{err}");
    assert!(err.contains("`vc-x1 commit -s a --covers"), "{err}");
    assert_eq!(cid(&fx.work, "main@origin"), work_origin, "nothing is sent");
    assert_eq!(cid(&fx.bot, "main@origin"), agent_origin, "nothing is sent");
    assert!(
        !is_empty(&fx.bot, "@"),
        "the agent @ is not committed by push"
    );

    push_in(
        &mut test_ctx(),
        &pair(&fx),
        &Scope(vec![Side::Work]),
        &test_params(),
    )
    .expect("the work-repo alone");
    assert_eq!(chid(&fx.work, "main@origin"), work_at);
    assert_eq!(cid(&fx.bot, "main@origin"), agent_origin);
}

/// An agent commit the agent bookmark does not reach is refused, the
/// message naming what holds it: no bookmark, or another one.
#[test]
fn push_of_both_refuses_an_agent_commit_its_bookmark_does_not_reach() {
    let fx = Fixture::new("push-links-unreached");
    let (_, agent_at) = make_pair_with(&fx, "feat: unplaced", true, crate::commit::Advance::Off);
    jj_ok(&fx.work, &["bookmark", "set", "main", "-r", "@-"]);
    assert_ne!(chid(&fx.bot, "main"), agent_at, "--no-advance moved none");

    let err = check_links(&pair(&fx), "main", "main", "push")
        .expect_err("on no bookmark")
        .to_string();
    assert!(err.contains("is on no bookmark"), "{err}");
    assert!(err.contains("`vc-x1 bookmark move main"), "{err}");

    jj_ok(&fx.bot, &["bookmark", "create", "marker", "-r", "@-"]);
    let err = check_links(&pair(&fx), "main", "main", "push")
        .expect_err("on another bookmark")
        .to_string();
    assert!(err.contains("is on 'marker'"), "{err}");

    check_links(&pair(&fx), "main", "marker", "push").expect("the bookmark that holds it");
    jj_ok(&fx.bot, &["bookmark", "set", "main", "-r", "@-"]);
    check_links(&pair(&fx), "main", "main", "push").expect("main reaches it now");
}

/// A commit going out with no description, or with a conflict, is
/// refused before anything is sent, the checks jj-lib leaves to us.
#[test]
fn push_refuses_a_commit_undescribed_or_conflicted() {
    let fx = Fixture::new("push-commit-checks");
    let work_only = Scope(vec![Side::Work]);
    let origin = cid(&fx.work, "main@origin");

    fs::write(fx.work.join("a.txt"), "a\n").expect("write");
    jj_ok(&fx.work, &["new"]);
    fs::write(fx.work.join("b.txt"), "b\n").expect("write");
    jj_ok(&fx.work, &["commit", "-m", "feat: above the undescribed"]);
    jj_ok(&fx.work, &["bookmark", "set", "main", "-r", "@-"]);
    let err = push_in(&mut test_ctx(), &pair(&fx), &work_only, &test_params())
        .expect_err("undescribed")
        .to_string();
    assert!(err.contains("a commit with no description"), "{err}");
    assert_eq!(cid(&fx.work, "main@origin"), origin, "nothing is sent");

    jj_ok(
        &fx.work,
        &["describe", "-r", "@--", "-m", "feat: now described"],
    );
    fs::write(fx.work.join("b.txt"), "one side\n").expect("write");
    jj_ok(&fx.work, &["commit", "-m", "feat: one side"]);
    jj_ok(&fx.work, &["new", "@--"]);
    fs::write(fx.work.join("b.txt"), "the other side\n").expect("write");
    jj_ok(&fx.work, &["commit", "-m", "feat: the other side"]);
    jj_ok(
        &fx.work,
        &[
            "rebase",
            "-r",
            "@-",
            "-d",
            "description(substring:\"one side\")",
        ],
    );
    jj_ok(
        &fx.work,
        &[
            "bookmark",
            "set",
            "main",
            "-r",
            "description(substring:\"the other side\")",
        ],
    );
    let mut params = test_params();
    params.bookmark = Some("main".to_string());
    let err = push_in(&mut test_ctx(), &pair(&fx), &work_only, &params)
        .expect_err("conflicted")
        .to_string();
    assert!(err.contains("a commit with a conflict"), "{err}");
    assert_eq!(cid(&fx.work, "main@origin"), origin, "nothing is sent");
}

/// Push makes no bookmark and moves none: a name not there is refused,
/// naming `bookmark create`, a revision given as the name is refused,
/// naming `-r`, and a bookmark not at `-r` is refused, naming
/// `bookmark move`.
#[test]
fn push_refuses_a_bookmark_it_would_have_to_make_or_move() {
    let fx = Fixture::new("push-no-move");
    make_pair(&fx, "feat: a rung", true);
    let before = jj_ok(&fx.work, &["bookmark", "list"]);

    let mut params = test_params();
    params.bookmark = Some("dev".to_string());
    let err = push_in(&mut test_ctx(), &pair(&fx), &both(), &params)
        .expect_err("a new name")
        .to_string();
    assert!(err.contains("no bookmark 'dev'"), "{err}");
    assert!(err.contains("`vc-x1 bookmark create dev <REV>`"), "{err}");

    params.bookmark = Some("@-".to_string());
    let err = push_in(&mut test_ctx(), &pair(&fx), &both(), &params)
        .expect_err("a revision")
        .to_string();
    assert!(err.contains("is a revision, not a bookmark name"), "{err}");
    assert!(err.contains("`-r @-`"), "{err}");

    params.bookmark = Some("main".to_string());
    params.revision = Some("@--".to_string());
    let err = push_in(&mut test_ctx(), &pair(&fx), &both(), &params)
        .expect_err("not at -r")
        .to_string();
    assert!(err.contains("is not at -r '@--'"), "{err}");
    assert!(err.contains("`vc-x1 bookmark move`"), "{err}");

    assert_eq!(jj_ok(&fx.work, &["bookmark", "list"]), before);
}

/// `--bookmark` names the work-repo's bookmark with `-s b`, and the
/// agent-repo sends its nearest, growing no bookmark of that name.
#[test]
fn push_sends_the_named_work_bookmark_and_the_agents_nearest() {
    let fx = Fixture::new("push-feature");
    jj_ok(&fx.work, &["bookmark", "create", "feature", "-r", "@-"]);
    let (work_at, agent_at) = make_pair_with(
        &fx,
        "feat: on feature",
        true,
        crate::commit::Advance::Named("feature".to_string()),
    );
    let work_main = cid(&fx.work, "main@origin");

    let mut params = test_params();
    params.bookmark = Some("feature".to_string());
    push_in(&mut test_ctx(), &pair(&fx), &both(), &params).expect("push");

    assert_eq!(chid(&fx.work, "feature@origin"), work_at);
    assert_eq!(cid(&fx.work, "main@origin"), work_main, "main is not sent");
    assert_eq!(chid(&fx.bot, "main@origin"), agent_at);
    let bot_bookmarks = jj_ok(&fx.bot, &["bookmark", "list"]);
    assert!(
        !bot_bookmarks.lines().any(|l| l.starts_with("feature:")),
        "the agent repo must not grow a 'feature' bookmark:\n{bot_bookmarks}"
    );
}

/// `-r` names a commit, and the one bookmark on it is sent from there,
/// off the working copy's line or not. A commit with no bookmark has
/// none to send, and one with several needs `--bookmark`.
#[test]
fn push_sends_the_bookmark_at_a_revision() {
    let fx = Fixture::new("push-at-rev");
    fs::write(fx.work.join("side.txt"), "side\n").expect("write");
    jj_ok(&fx.work, &["commit", "-m", "feat: a side commit"]);
    jj_ok(&fx.work, &["bookmark", "create", "side", "-r", "@-"]);
    let side = jj_ok(
        &fx.work,
        &["log", "-r", "side", "--no-graph", "-T", "commit_id"],
    );
    jj_ok(&fx.work, &["new", "main"]);
    let mut params = test_params();
    params.repo = Some(fx.work.clone());
    params.revision = Some("side".to_string());
    crate::push::push(&mut test_ctx(), &params).expect("the bookmark is sent");
    assert_eq!(
        crate::jj::remote_bookmark_targets(&fx.work, "origin")
            .expect("remote")
            .get("side"),
        Some(&side)
    );
    assert!(side.starts_with(&cid(&fx.work, "side")), "and not moved");

    params.revision = Some("@".to_string());
    let err = crate::push::push(&mut test_ctx(), &params)
        .expect_err("no bookmark there")
        .to_string();
    assert!(err.contains("carries no bookmark"), "{err}");

    jj_ok(&fx.work, &["bookmark", "create", "second", "-r", "side"]);
    params.revision = Some("side".to_string());
    let err = crate::push::push(&mut test_ctx(), &params)
        .expect_err("several there")
        .to_string();
    assert!(err.contains("carries several bookmarks"), "{err}");
    assert!(err.contains("--bookmark"), "{err}");
}

/// With no bookmark named, two nearest bookmarks are refused, since a
/// wrong guess sends the wrong one.
#[test]
fn push_needs_the_bookmark_named_when_the_nearest_is_ambiguous() {
    let fx = Fixture::new("push-ambiguous");
    jj_ok(&fx.work, &["bookmark", "create", "second", "-r", "@-"]);
    let mut params = test_params();
    params.scope = RepoScope::Sides(Scope(vec![Side::Work]));
    let err = push_in(
        &mut test_ctx(),
        &pair(&fx),
        &Scope(vec![Side::Work]),
        &params,
    )
    .expect_err("ambiguous")
    .to_string();
    assert!(err.contains("several bookmarks"), "{err}");
}

/// A push with nothing to send says so and changes nothing, so a rerun
/// is safe.
#[test]
fn push_rerun_is_up_to_date() {
    let fx = Fixture::new("push-rerun");
    make_pair(&fx, "feat: once", true);
    push_in(&mut test_ctx(), &pair(&fx), &both(), &test_params()).expect("first push");
    let work_after = cid(&fx.work, "main@origin");
    let bot_after = cid(&fx.bot, "main@origin");

    push_in(&mut test_ctx(), &pair(&fx), &both(), &test_params()).expect("rerun");

    assert_eq!(cid(&fx.work, "main@origin"), work_after);
    assert_eq!(cid(&fx.bot, "main@origin"), bot_after);
}

/// One repo at a time: `-s w` sends the work bookmark and leaves the
/// agent-repo alone, and `-s a` sends the agent-repo's.
#[test]
fn push_of_one_repo_sends_that_repo_alone() {
    let fx = Fixture::new("push-one-repo");
    let (work_at, agent_at) = make_pair(&fx, "feat: one at a time", true);
    let bot_origin = cid(&fx.bot, "main@origin");

    push_in(
        &mut test_ctx(),
        &pair(&fx),
        &Scope(vec![Side::Work]),
        &test_params(),
    )
    .expect("the work-repo");
    assert_eq!(chid(&fx.work, "main@origin"), work_at);
    assert_eq!(cid(&fx.bot, "main@origin"), bot_origin, "not the agent's");

    push_in(
        &mut test_ctx(),
        &pair(&fx),
        &Scope(vec![Side::Bot]),
        &test_params(),
    )
    .expect("the agent-repo");
    assert_eq!(chid(&fx.bot, "main@origin"), agent_at);
}

/// `-s b` sends the work-repo first: a work push that fails leaves the
/// agent-repo's `main` unsent, and a rerun once the remote is back
/// sends both.
#[test]
fn push_sends_the_work_repo_first() {
    let fx = Fixture::new("push-work-first");
    let (work_at, agent_at) = make_pair(&fx, "feat: work first", true);
    let bot_origin_before = cid(&fx.bot, "main@origin");
    let url = jj_ok(&fx.work, &["git", "remote", "list"])
        .split_whitespace()
        .nth(1)
        .expect("origin url") // OK: the fixture's work repo has an origin
        .to_string();
    jj_ok(
        &fx.work,
        &["git", "remote", "set-url", "origin", "/nonexistent/remote"],
    );

    push_in(&mut test_ctx(), &pair(&fx), &both(), &test_params()).expect_err("work push fails");
    assert_eq!(
        cid(&fx.bot, "main@origin"),
        bot_origin_before,
        "the agent-repo is not sent before the work-repo"
    );

    jj_ok(&fx.work, &["git", "remote", "set-url", "origin", &url]);
    push_in(&mut test_ctx(), &pair(&fx), &both(), &test_params()).expect("rerun");
    assert_eq!(chid(&fx.work, "main@origin"), work_at);
    assert_eq!(chid(&fx.bot, "main@origin"), agent_at);
}

/// A push that would be forced, a published commit rewritten, is asked
/// about before anything is sent. The bookmark push alone refuses it,
/// with no terminal push refuses it and origin keeps what it had, and
/// `--yes` rewrites it.
#[test]
fn push_asks_before_a_forced_push() {
    let fx = Fixture::new("push-forced");
    make_pair(&fx, "feat: published", true);
    push_in(&mut test_ctx(), &pair(&fx), &both(), &test_params()).expect("first push");
    let published = cid(&fx.work, "main@origin");
    fs::write(fx.work.join("fix.txt"), "a fix after the push").expect("write");
    jj_ok(&fx.work, &["squash", "--ignore-immutable"]);
    let work_only = Scope(vec![Side::Work]);

    let err = jj::git_push_bookmark(&fx.work, "main", jj::Force::Refuse)
        .expect_err("the bookmark push refuses")
        .to_string();
    assert!(err.contains("would be forced"), "{err}");

    let err = push_in(&mut test_ctx(), &pair(&fx), &work_only, &test_params())
        .expect_err("refused without a terminal")
        .to_string();
    assert!(
        err.contains("would be forced") && err.contains("--yes"),
        "{err}"
    );
    assert_eq!(cid(&fx.work, "main@origin"), published, "origin kept it");

    let mut params = test_params();
    params.forced = ForcedPush::Yes;
    push_in(&mut test_ctx(), &pair(&fx), &work_only, &params).expect("--yes forces it");
    assert_ne!(cid(&fx.work, "main@origin"), published);
    assert_eq!(cid(&fx.work, "main@origin"), cid(&fx.work, "@-"));
}

/// A dry run checks and prints, and sends nothing.
#[test]
fn push_dry_run_sends_nothing() {
    let fx = Fixture::new("push-dry-run");
    make_pair(&fx, "feat: dry", true);
    let work_origin = cid(&fx.work, "main@origin");
    let bot_origin = cid(&fx.bot, "main@origin");
    let mut params = test_params();
    params.dry_run = true;
    push_in(&mut test_ctx(), &pair(&fx), &both(), &params).expect("dry run");
    assert_eq!(cid(&fx.work, "main@origin"), work_origin);
    assert_eq!(cid(&fx.bot, "main@origin"), bot_origin);
}

/// `-s p` sends a plain repo's bookmark, no trailer asked for, and new
/// work in `@` stays there.
#[test]
fn push_por_sends_the_bookmark() {
    let fx = FixturePor::new("push-por");
    fs::write(fx.work.join("plain.txt"), "plain").expect("write");
    let at = chid(&fx.work, "@");
    let params = CommitParams {
        target: Target::Por(fx.work.clone()),
        title: Some("feat: plain".to_string()),
        body: Some("A body.".to_string()),
        advance: crate::commit::Advance::Line,
        push: false,
        dry_run: false,
        rev: None,
        covers: None,
        allow_empty: false,
        same_version: false,
        land_follows: false,
        forced: crate::common::ForcedPush::Refuse,
        agent_bookmark: None,
        no_url_trailer: false,
    };
    commit(&mut test_ctx(), &params).expect("plain commit");
    fs::write(fx.work.join("next.txt"), "the next rung").expect("write");

    let mut params = test_params();
    params.scope = RepoScope::Por;
    params.repo = Some(fx.work.clone());
    push(&mut test_ctx(), &params).expect("push -s p");
    assert_eq!(chid(&fx.work, "main@origin"), at);
    assert_eq!(cid(&fx.work, "main@origin"), cid(&fx.work, "main"));
    assert!(!is_empty(&fx.work, "@"), "@ keeps its work");
}
