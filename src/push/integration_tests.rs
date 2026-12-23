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
use crate::test_helpers::{Fixture, FixturePor, chid, cid, git_ok, jj_ok, test_ctx};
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

/// Standard test params: a bare push answered yes, `-s b`, no gates.
fn test_params() -> PushParams {
    PushParams {
        revisions: Vec::new(),
        bookmarks: Vec::new(),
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
        partners: None,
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
    params.bookmarks = vec!["w#main".to_string(), "a#main".to_string()];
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
    assert_ne!(chid(&fx.bot, "main"), agent_at, "--no-move moved none");

    let names = |n: &str| vec![n.to_string()];
    let err = check_links(&pair(&fx), &names("main"), &names("main"), "push", None)
        .expect_err("on no bookmark")
        .to_string();
    assert!(err.contains("is on no bookmark"), "{err}");
    assert!(err.contains("`vc-x1 bookmark move <NAME>"), "{err}");

    jj_ok(&fx.bot, &["bookmark", "create", "marker", "-r", "@-"]);
    let err = check_links(&pair(&fx), &names("main"), &names("main"), "push", None)
        .expect_err("on another bookmark")
        .to_string();
    assert!(err.contains("is on 'marker'"), "{err}");
    let err = check_links(&pair(&fx), &names("main"), &[], "push", None)
        .expect_err("no agent bookmark sent")
        .to_string();
    assert!(err.contains("is on 'marker'"), "{err}");

    check_links(&pair(&fx), &names("main"), &names("marker"), "push", None)
        .expect("the bookmark that holds it");
    jj_ok(&fx.bot, &["bookmark", "set", "main", "-r", "@-"]);
    check_links(&pair(&fx), &names("main"), &names("main"), "push", None)
        .expect("main reaches it now");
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
    params.bookmarks = vec!["main".to_string()];
    let err = push_in(&mut test_ctx(), &pair(&fx), &work_only, &params)
        .expect_err("conflicted")
        .to_string();
    assert!(err.contains("a commit with a conflict"), "{err}");
    assert_eq!(cid(&fx.work, "main@origin"), origin, "nothing is sent");
}

/// With `-s b` a `-b` or a `-r` with no label is the work-repo's, and
/// the agent-repo sends its `main` when no value names it. A name its
/// repo lacks is refused, naming `=<REV>`, as is a revision given for a
/// name, naming `-r`. An agent bookmark named in place of the one the
/// links need is refused, the message giving the command that names
/// both. A new name is made in the repo its label says and no other.
#[test]
fn a_push_of_both_names_each_bookmarks_repo() {
    let fx = Fixture::new("push-names");
    jj_ok(&fx.work, &["bookmark", "create", "feature", "-r", "@-"]);
    let (work_at, agent_at) = make_pair_with(
        &fx,
        "feat: on feature",
        true,
        crate::commit::Advance::Named("feature".to_string()),
    );
    let work_main = cid(&fx.work, "main@origin");
    jj_ok(
        &fx.bot,
        &["bookmark", "create", "other", "-r", "main@origin"],
    );
    let before = jj_ok(&fx.work, &["bookmark", "list"]);
    let refused = |bookmarks: &[&str], revisions: &[&str], sides: &Scope| {
        let mut params = test_params();
        params.bookmarks = bookmarks.iter().map(|b| b.to_string()).collect();
        params.revisions = revisions.iter().map(|r| r.to_string()).collect();
        push_in(&mut test_ctx(), &pair(&fx), sides, &params)
            .expect_err("refused")
            .to_string()
    };

    // No label is the work-repo's.
    let err = refused(&["dev"], &[], &both());
    assert!(err.contains("no bookmark 'dev' in"), "{err}");
    assert!(err.contains("`-b dev=<REV>`"), "{err}");
    let err = refused(&["w#dev"], &[], &both());
    assert!(err.contains("no bookmark 'dev'"), "{err}");
    assert!(err.contains("`-b w#dev=<REV>`"), "{err}");
    let err = refused(&["w#@-"], &[], &both());
    assert!(err.contains("not a bookmark name"), "{err}");
    assert!(err.contains("`-r w#@-`"), "{err}");
    // The agent-repo has no `feature`, and none is looked for in the
    // work-repo.
    let err = refused(&["a#feature"], &[], &both());
    assert!(err.contains("no bookmark 'feature'"), "{err}");

    // With one repo in the scope the scope names it, so a label is
    // refused, the scope's own or the other's.
    let work_only = Scope(vec![Side::Work]);
    let err = refused(&["a#main"], &[], &work_only);
    assert!(err.contains("names the agent-repo"), "{err}");
    assert!(err.contains("which `-s work` leaves out"), "{err}");
    assert!(err.contains("`-s agent -b main`"), "{err}");
    let err = refused(&[], &["w#@-"], &work_only);
    assert!(err.contains("which only `-s b` takes"), "{err}");
    assert!(err.contains("so `-r @-`"), "{err}");

    // An agent bookmark is named, so `main` is not sent by default, and
    // the agent commit the work commit names would not go out.
    let err = refused(&["w#feature", "a#other"], &[], &both());
    assert!(err.contains("is on 'main' in the agent-repo"), "{err}");
    assert!(
        err.contains("`vc-x1 push -b w#feature,a#other,a#main` sends 'main' too"),
        "{err}"
    );
    assert_eq!(jj_ok(&fx.work, &["bookmark", "list"]), before);

    // The work-repo's `feature`, and the agent-repo's `main` by default.
    let mut params = test_params();
    params.bookmarks = vec!["feature".to_string()];
    push_in(&mut test_ctx(), &pair(&fx), &both(), &params).expect("push");
    assert_eq!(chid(&fx.work, "feature@origin"), work_at);
    assert_eq!(
        cid(&fx.work, "main@origin"),
        work_main,
        "not named, not sent"
    );
    assert_eq!(chid(&fx.bot, "main@origin"), agent_at);
    let bot_before = jj_ok(&fx.bot, &["bookmark", "list"]);

    // A new name is made in the repo its label says, and no other, the
    // agent-repo's `main` up to date.
    params.bookmarks = vec!["work#bm1=@-".to_string()];
    push_in(&mut test_ctx(), &pair(&fx), &both(), &params).expect("a new name");
    assert_eq!(cid(&fx.work, "bm1@origin"), cid(&fx.work, "@-"));
    assert_eq!(
        jj_ok(&fx.bot, &["bookmark", "list"]),
        bot_before,
        "the agent-repo gains no bookmark"
    );

    // A revset takes a label too, and sends that repo's bookmarks.
    params.bookmarks = Vec::new();
    params.revisions = vec!["agent#@-".to_string()];
    push_in(&mut test_ctx(), &pair(&fx), &both(), &params).expect("the agent-repo's @-");
    params.revisions = vec!["@-".to_string()];
    push_in(&mut test_ctx(), &pair(&fx), &both(), &params).expect("the work-repo's @-");
    params.scope = RepoScope::Sides(work_only.clone());
    params.revisions = vec!["@-".to_string()];
    push_in(&mut test_ctx(), &pair(&fx), &work_only, &params).expect("no side needed");
}

/// `-b <NAME>=<REV>` puts the bookmark on a commit and sends it: a new
/// name is made there, one behind it is moved forward with no question,
/// and a move that is not forward is asked about with its push, in one
/// question, a no moving nothing.
#[test]
fn push_puts_a_bookmark_on_a_commit_first() {
    let fx = Fixture::new("push-place");
    let work_only = Scope(vec![Side::Work]);
    fs::write(fx.work.join("one.txt"), "one\n").expect("write");
    jj_ok(&fx.work, &["commit", "-m", "feat: one"]);
    fs::write(fx.work.join("two.txt"), "two\n").expect("write");
    jj_ok(&fx.work, &["commit", "-m", "feat: two"]);
    let (one, two) = (cid(&fx.work, "@--"), cid(&fx.work, "@-"));
    let main = cid(&fx.work, "main");

    let mut params = test_params();
    params.bookmarks = vec!["rel=@--".to_string()];
    push_in(&mut test_ctx(), &pair(&fx), &work_only, &params).expect("a new name");
    assert_eq!(cid(&fx.work, "rel"), one, "made there");
    assert_eq!(cid(&fx.work, "rel@origin"), one, "and sent");
    assert_eq!(cid(&fx.work, "main"), main, "no other bookmark moved");

    params.bookmarks = vec!["rel=@-".to_string()];
    params.forced = ForcedPush::Ask;
    push_in(&mut test_ctx(), &pair(&fx), &work_only, &params).expect("forward, not asked");
    assert_eq!(cid(&fx.work, "rel"), two);
    assert_eq!(cid(&fx.work, "rel@origin"), two);

    params.bookmarks = vec!["rel=@--".to_string()];
    let err = push_in(&mut test_ctx(), &pair(&fx), &work_only, &params)
        .expect_err("back, and no terminal to ask at")
        .to_string();
    assert!(err.contains("not a forward move"), "{err}");
    assert!(
        err.contains("'rel' would move back from") && err.contains("leaving 1 commit behind it"),
        "{err}"
    );
    assert!(
        err.contains("'rel' is behind origin, and the push would drop 1 commit from rel@origin"),
        "{err}"
    );
    assert!(err.contains("--yes"), "{err}");
    assert_eq!(cid(&fx.work, "rel"), two, "a no moves nothing");
    assert_eq!(cid(&fx.work, "rel@origin"), two, "and sends nothing");

    params.forced = ForcedPush::Yes;
    push_in(&mut test_ctx(), &pair(&fx), &work_only, &params).expect("--yes");
    assert_eq!(cid(&fx.work, "rel"), one);
    assert_eq!(cid(&fx.work, "rel@origin"), one);

    params.bookmarks = vec!["rel=none()".to_string()];
    let err = push_in(&mut test_ctx(), &pair(&fx), &work_only, &params)
        .expect_err("no commit")
        .to_string();
    assert!(err.contains("names no commit"), "{err}");
    params.bookmarks = vec!["rel=::@-".to_string()];
    let err = push_in(&mut test_ctx(), &pair(&fx), &work_only, &params)
        .expect_err("several commits")
        .to_string();
    assert!(err.contains("a bookmark is put on one"), "{err}");
}

/// `-r` names commits, and every bookmark on them is sent from where
/// it is, off the working copy's ancestors or not. Commits with no
/// bookmark have none to send, the refusal naming `=<REV>`.
#[test]
fn push_sends_the_bookmarks_at_a_revset() {
    let fx = Fixture::new("push-at-rev");
    fs::write(fx.work.join("side.txt"), "side\n").expect("write");
    jj_ok(&fx.work, &["commit", "-m", "feat: a side commit"]);
    jj_ok(&fx.work, &["bookmark", "create", "side", "-r", "@-"]);
    jj_ok(&fx.work, &["bookmark", "create", "second", "-r", "@-"]);
    let side = jj_ok(
        &fx.work,
        &["log", "-r", "side", "--no-graph", "-T", "commit_id"],
    );
    jj_ok(&fx.work, &["new", "main"]);
    let mut params = test_params();
    params.repo = Some(fx.work.clone());
    params.revisions = vec!["w#side".to_string()];
    crate::push::push(&mut test_ctx(), &params).expect("the bookmarks are sent");
    let remote = crate::jj::remote_bookmark_targets(&fx.work, "origin").expect("remote");
    assert_eq!(remote.get("side"), Some(&side));
    assert_eq!(remote.get("second"), Some(&side), "each bookmark there");
    assert!(side.starts_with(&cid(&fx.work, "side")), "and not moved");

    params.revisions = vec!["w#@".to_string()];
    let err = crate::push::push(&mut test_ctx(), &params)
        .expect_err("no bookmark there")
        .to_string();
    assert!(err.contains("carries no bookmark"), "{err}");
    assert!(err.contains("`-b w#<NAME>=@`"), "{err}");

    params.revisions = vec!["w#no-such-thing".to_string()];
    let err = crate::push::push(&mut test_ctx(), &params)
        .expect_err("no commit")
        .to_string();
    assert!(err.contains("names no commit"), "{err}");
}

/// A bare push lists and asks. It offers every tracked bookmark ahead
/// of origin, and a bookmark never pushed that is at or below the
/// working copy, a cycle's. One never pushed that is elsewhere, code
/// set aside, or whose push is no forward move, is not offered. With
/// no terminal and no `--yes` nothing is sent, and `--yes` sends what
/// is offered and no more.
#[test]
fn a_bare_push_offers_what_is_ahead_and_what_is_new_here() {
    let fx = Fixture::new("push-bare");
    fs::write(fx.work.join("parked.txt"), "set aside\n").expect("write");
    jj_ok(&fx.work, &["commit", "-m", "feat: parked"]);
    jj_ok(&fx.work, &["bookmark", "create", "parked", "-r", "@-"]);
    jj_ok(&fx.work, &["new", "main"]);
    let (work_at, agent_at) = make_pair(&fx, "feat: a rung", true);
    jj_ok(&fx.work, &["bookmark", "create", "fresh", "-r", "@-"]);
    let (work_origin, agent_origin) = (cid(&fx.work, "main@origin"), cid(&fx.bot, "main@origin"));

    let mut params = test_params();
    params.yes = false;
    let err = push_in(&mut test_ctx(), &pair(&fx), &both(), &params)
        .expect_err("no terminal to ask at")
        .to_string();
    assert!(err.contains("nothing is sent"), "{err}");
    assert!(
        err.contains("`-b <NAME>`") && err.contains("--yes"),
        "{err}"
    );
    assert_eq!(cid(&fx.work, "main@origin"), work_origin);
    assert_eq!(cid(&fx.bot, "main@origin"), agent_origin);

    params.dry_run = true;
    push_in(&mut test_ctx(), &pair(&fx), &both(), &params).expect("a dry run lists");
    assert_eq!(cid(&fx.work, "main@origin"), work_origin);

    params.dry_run = false;
    params.yes = true;
    push_in(&mut test_ctx(), &pair(&fx), &both(), &params).expect("--yes");
    assert_eq!(chid(&fx.work, "main@origin"), work_at);
    assert_eq!(chid(&fx.bot, "main@origin"), agent_at);
    let remote = crate::jj::remote_bookmark_targets(&fx.work, "origin").expect("remote");
    assert!(
        remote.contains_key("fresh"),
        "a new bookmark below the working copy is offered"
    );
    assert!(
        !remote.contains_key("parked"),
        "one set aside elsewhere is not"
    );

    // A published commit rewritten: its push is no forward move, so a
    // bare push does not offer it, and `--yes` on one sends nothing.
    let published = cid(&fx.work, "main@origin");
    fs::write(fx.work.join("fix.txt"), "a fix after the push").expect("write");
    jj_ok(&fx.work, &["squash", "--ignore-immutable"]);
    push_in(&mut test_ctx(), &pair(&fx), &both(), &params).expect("nothing offered");
    assert_eq!(cid(&fx.work, "main@origin"), published);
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

/// The error from a push that a remote's hook refuses names the
/// bookmark and the remote and repeats what the hook said, the error from
/// a refused delete names them too, and the error from a push after the
/// remote's bookmark moved says that it moved.
#[cfg(unix)]
#[test]
fn a_refused_push_names_the_remote_and_its_reason() {
    use std::os::unix::fs::PermissionsExt;

    let fx = Fixture::new("push-refused");
    make_pair(&fx, "feat: refused", true);
    let remote = jj_ok(&fx.work, &["git", "remote", "list"])
        .split_whitespace()
        .nth(1)
        .expect("origin url") // OK: the fixture's work repo has an origin
        .to_string();
    let bare = PathBuf::from(&remote);
    let hook = bare.join("hooks").join("pre-receive");
    fs::create_dir_all(bare.join("hooks")).expect("hooks dir");
    fs::write(&hook, "#!/bin/sh\necho not today >&2\nexit 1\n").expect("hook");
    fs::set_permissions(&hook, fs::Permissions::from_mode(0o755)).expect("chmod");

    let push = || {
        jj::git_push_bookmark(&fx.work, "main", jj::Force::Refuse)
            .expect_err("refused")
            .to_string()
    };
    let err = push();
    assert!(
        err.contains(&format!("origin ({remote}) refused the push of 'main'")),
        "{err}"
    );
    assert!(err.contains("remote: not today"), "{err}");
    assert!(!err.contains("GitRefNameBuf"), "{err}");
    let err = jj::session::RepoSession::open(&fx.work)
        .expect("open")
        .git_push_delete_bookmark("main")
        .expect_err("refused")
        .to_string();
    assert!(err.contains("refused the delete of 'main'"), "{err}");

    fs::remove_file(&hook).expect("rm hook");
    let published = cid(&fx.work, "main@origin");
    let tree = format!("{published}^{{tree}}");
    let other = git_ok(&bare, &["commit-tree", "-m", "other", &tree]);
    git_ok(&bare, &["update-ref", "refs/heads/main", other.trim()]);
    let err = push();
    assert!(err.contains("is not where the last fetch saw it"), "{err}");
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

    let mut params = test_params();
    params.bookmarks = vec!["main".to_string()];
    let err = push_in(&mut test_ctx(), &pair(&fx), &work_only, &params)
        .expect_err("refused without a terminal")
        .to_string();
    assert!(
        err.contains("would be forced") && err.contains("--yes"),
        "{err}"
    );
    assert!(
        err.contains(
            "'main' has diverged from origin, and the push would drop 1 commit only main@origin \
             holds"
        ),
        "{err}"
    );
    assert_eq!(cid(&fx.work, "main@origin"), published, "origin kept it");

    params.forced = ForcedPush::Yes;
    push_in(&mut test_ctx(), &pair(&fx), &work_only, &params).expect("--yes forces it");
    assert_ne!(cid(&fx.work, "main@origin"), published);
    assert_eq!(cid(&fx.work, "main@origin"), cid(&fx.work, "@-"));
}

/// A bookmark stands against origin's one of five ways: new there, up
/// to date, ahead, behind, or diverged, the last two counting the
/// commits the push would drop from origin.
#[test]
fn a_bookmarks_standing_tells_behind_from_diverged() {
    let fx = Fixture::new("push-standing");
    let work = &fx.work;
    fs::write(work.join("a.txt"), "a\n").expect("write");
    jj_ok(work, &["commit", "-m", "feat: a"]);
    fs::write(work.join("b.txt"), "b\n").expect("write");
    jj_ok(work, &["commit", "-m", "feat: b"]);
    jj_ok(work, &["bookmark", "set", "main", "-r", "@-"]);
    jj_ok(work, &["git", "push", "--bookmark", "main"]);
    let (a, b) = (cid(work, "@--"), cid(work, "@-"));
    jj_ok(work, &["new", &a]);
    fs::write(work.join("c.txt"), "c\n").expect("write");
    jj_ok(work, &["commit", "-m", "feat: c"]);
    let c = cid(work, "@-");
    jj_ok(work, &["new", &b]);
    fs::write(work.join("d.txt"), "d\n").expect("write");
    jj_ok(work, &["commit", "-m", "feat: d"]);
    let d = cid(work, "@-");

    assert_eq!(standing(work, "fresh", &b).expect("new"), Standing::New);
    assert_eq!(
        standing(work, "main", &b).expect("same"),
        Standing::UpToDate
    );
    assert_eq!(standing(work, "main", &d).expect("ahead"), Standing::Ahead);
    assert_eq!(
        standing(work, "main", &a).expect("behind"),
        Standing::Behind(1)
    );
    assert_eq!(
        standing(work, "main", &c).expect("diverged"),
        Standing::Diverged(1)
    );
    assert!(!Standing::Ahead.forced());
    assert!(Standing::Behind(1).forced() && Standing::Diverged(1).forced());
}

/// A named bookmark that is up to date is said to be, and the push
/// succeeds, sending nothing.
#[test]
fn a_named_bookmark_up_to_date_succeeds() {
    let fx = Fixture::new("push-named-current");
    let work_only = Scope(vec![Side::Work]);
    let before = cid(&fx.work, "main@origin");
    let mut params = test_params();
    params.bookmarks = vec!["main".to_string()];
    push_in(&mut test_ctx(), &pair(&fx), &work_only, &params).expect("up to date");
    assert_eq!(cid(&fx.work, "main@origin"), before);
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
        partners: None,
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

    // A plain repo has no repo labels.
    params.bookmarks = vec!["w#main".to_string()];
    let err = push(&mut test_ctx(), &params)
        .expect_err("a label refused")
        .to_string();
    assert!(err.contains("a plain repo has none: `-b main`"), "{err}");
}
