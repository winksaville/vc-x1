//! The `rung` subcommand: a rung's acts, each a subcommand of its own.
//!
//! - `next` starts the next rung, the first not done, marking it
//!   `(current)` in the working copy's `zTOC.md`, and with `--ver`
//!   sets the version by the config's `[version] bump`.
//! - `stop` clears the marker, the edits in `@` left as they are, or with
//!   `--aside` moved into a commit of their own, by [`super::aside`], which
//!   `next` brings back when it starts that rung.
//! - `commit` makes the current rung's review commit, by the code
//!   `cycle close` shares, its title the rung's, the ladder it carries
//!   keeping it `(current)` until it is approved.
//! - `link` links commits made already, by [`super::link`].
//! - `squash` folds a review's fix into that commit, after checking
//!   `@-` is it, so the version built names the commit reviewed. A
//!   closed draft's closing is a rung as the opening is, and takes a
//!   fold the same way until it is pushed or landed.
//! - `describe` changes any rung's title, body, or both. The heading, the
//!   references to it, and its commit's pair change together, by
//!   [`super::describe`]. With `-r` it changes any commit made already, by
//!   [`super::reword`]. With no text given, the user's editor opens on it.
//!
//! A single-step is the plan, one rung, and `cycle close --squash`, so
//! a rung is always a ladder's.
//!
//! `commit` opens the user's editor when it has no text: in a cycle when
//! the work `@` has no body, and with no cycle unless `--title` and
//! `--body` are both given.
//!
//! With no cycle in progress, `commit` commits the work `@`
//! verbatim, with no record, onto the bookmark on `@-`, advancing it, so
//! a run of them iterates on one bookmark and `cycle land` lands it
//! once. `--bookmark [NAME]` makes or moves one first, the title's slug
//! when bare: made when absent, moved forward when behind `@-`, asked
//! about when sideways or ahead, `--yes` answering, and never a target.
//!
//! `rung commit -s p` is `jj commit`: it commits the `@` of one repo, a side of
//! a dual workspace too, with no trailer, and moves no bookmark unless
//! `--bookmark` is given. A cycle in a plain repo is the exception. Its
//! commits are rungs as any cycle's are.
//!
//! `(current)` marks a rung from `rung next` until the next `rung
//! next`, its review commit included, so no commit's tree claims work
//! not yet begun or not yet approved, and approving changes nothing in
//! the commit tested: the draft push is the approval.

use std::path::Path;

use clap::{Args, Subcommand};
use log::info;

use super::{
    CommitRung, LandCycle, Running, Where, aside, branch_titles, commit_params, commit_rung,
    commit_scope, cycle_bookmark, describe, land_checks, land_closed, pending, publish_scope,
    record,
    reword::{self, Found},
    rung_params,
};
use crate::context::Context;
use crate::editor::{Ask, Editor};
use crate::jj;
use crate::logging::VC;
use crate::options_flags::scope::SCOPE_DEFAULT;
use crate::options_flags::scope::{RepoScope, Scope, Side, repo_scope_parser};
use crate::subcommand::SubcommandRunner;

/// Run a rung's acts.
#[derive(Args, Debug)]
pub struct RungArgs {
    #[command(subcommand)]
    pub command: RungCommand,
}

/// The `rung` subcommands.
#[derive(Subcommand, Debug)]
pub enum RungCommand {
    /// Start the next rung: mark the first rung not done `(current)` in zTOC.md
    #[command(
        long_about = "Start the next rung: mark the first rung not done `(current)` in the\n\
        working copy's zTOC.md, and describe the work @ with the rung's\n\
        title, so `jj st` shows it. No commit is made.\n\n\
        The rung before it comes first: `rung commit` commits it, and then\n\
        `rung next` marks it `(done)` and starts this one. After this:\n\n\
        \x20 - do the work, in the work @\n\
        \x20 - `rung describe` writes the commit's body, if you want it early\n\
        \x20 - `rung commit` commits it\n\n\
        With --ver the version is set first, by the command the config's\n\
        `[version] bump` names, `{ver}` the version given, so the dev build\n\
        under review carries it.\n\n\
        Edits of this rung that `rung stop --aside` set aside are brought back\n\
        into the work @ first, with the body written for it. When they conflict\n\
        with what was committed since, each file is named, and has jj's markers\n\
        for you to resolve. --ver then sets nothing, and its command is shown.\n\n\
        -s picks whose @ gets the title: `b`, the default with an agent repo,\n\
        gives the agent @ a copy, which no commit reads.\n\n\
        Refused:\n\n\
        \x20 - a rung is started and not committed. `rung stop` leaves it.\n\
        \x20 - the plan is not committed. `cycle plan commit` does that.\n\
        \x20 - the work @ holds the text of another rung",
        after_help = concat!(
            "See: ", env!("VC_X1_REFERENCE_BASE"), "/blob/HEAD/README.md#rung\n\
             Recipes: ", env!("VC_X1_REFERENCE_BASE"), "/blob/HEAD/AGENTS.md#recipes"),
    )]
    Next(NextArgs),

    /// Leave the current rung: clear its `(current)` marker, its edits left alone or set aside
    #[command(
        long_about = "Leave the current rung, as when other work has to come first.\n\n\
        \x20 vc-x1 rung stop           # the edits stay in the work @\n\
        \x20 vc-x1 rung stop --aside   # the edits are set aside\n\n\
        Its `(current)` marker in zTOC.md is cleared. Its title is taken off\n\
        the work @, unless a body was written there and the edits stay.\n\n\
        With --aside:\n\n\
        \x20 - the edits, and the body with them, move into a commit of their own,\n\
        \x20   with the bookmark `<cycle>.aside.<rung>`. It is not pushed.\n\
        \x20 - TODO.md and zTOC.md stay in the work @, since the record is the\n\
        \x20   cycle's\n\
        \x20 - `rung next` brings the edits back when it starts that rung\n\n\
        To put another rung before it:\n\n\
        \x20 - write the `##### ` heading in TODO.md, above that of the rung you left\n\
        \x20 - `cycle ladder` makes the ladder again\n\
        \x20 - `rung next` starts the first rung that is not done\n\n\
        --aside is refused, with nothing changed:\n\n\
        \x20 - the work @ has no edits but the record's\n\
        \x20 - the rung is committed. `rung squash` folds a fix into it.\n\
        \x20 - edits of the rung are set aside already",
        after_help = concat!(
            "See: ", env!("VC_X1_REFERENCE_BASE"), "/blob/HEAD/README.md#rung\n\
             Recipes: ", env!("VC_X1_REFERENCE_BASE"), "/blob/HEAD/AGENTS.md#recipes"),
    )]
    Stop(StopArgs),

    /// Commit @, titled in a cycle by the current rung. Your editor asks for any text not given
    #[command(
        long_about = "Commit @, by default the work @ and the agent @ as a pair with one\n\
        description. Only an @ is committed. A commit made already is\n\
        changed by others: `rung describe` its text, `rung link` its links,\n\
        and `rung squash` folds @ into it.\n\n\
        In a cycle the title is the current rung's heading in TODO.md, and you\n\
        give the body. With no cycle you give both. Give them by --title and\n\
        --body, or leave them out and your editor opens. In a cycle, a body\n\
        already written by `rung describe` is used as it is.\n\n\
        In a cycle the commit is the current rung, the one marked `(current)`\n\
        in zTOC.md, which `rung next` marks. It stays `(current)` for the\n\
        review. After this:\n\n\
        \x20 - `rung squash` folds each fix of the review into the commit\n\
        \x20 - `cycle push` pushes it once it is approved, as a draft\n\
        \x20 - `rung next` marks it `(done)` and starts the next\n\n\
        The body is the problem and its solution. It is the first of these\n\
        that there is:\n\n\
        \x20 - --body, each a paragraph, or @PATH to read one from a file\n\
        \x20 - the body on the work @, which `rung describe` writes\n\
        \x20 - what you write in your editor, which opens to ask for it. An\n\
        \x20   empty text commits nothing.\n\n\
        The body is wrapped at 75 columns, and the pointer to the rung's\n\
        record in TODO.md is added:\n\n\
        \x20 vc-x1 rung commit --body \"The problem.\" --body \"Solution: the fix.\"\n\n\
        -s says whose @ is committed, `b` by default with an agent repo and\n\
        `p` without:\n\n\
        \x20 - `b`, both, as a pair\n\
        \x20 - `w`, the work repo alone, naming the agent @\n\
        \x20 - `a`, the agent repo alone, naming each `w` commit that waits for\n\
        \x20   it, or else the work @. It is no rung, so it takes --title and\n\
        \x20   --body in a cycle too.\n\
        \x20 - `p`, one repo, as `jj commit` does: the one -R names, a side of a\n\
        \x20   dual workspace too, with no trailer, and no bookmark moved unless\n\
        \x20   --bookmark is given. In a plain repo with a cycle in progress it\n\
        \x20   commits the current rung.\n\n\
        Any mix of `b`, `w`, and `a` is linked both ways, by itself: 1:1, N:1,\n\
        1:M, or N:M.\n\n\
        With no cycle in progress the work @ is committed under --title and\n\
        --body, with no record, and your editor asks for what is left out. In\n\
        a dual workspace the commit goes onto the bookmark on @-, so a run of\n\
        them is on one bookmark, and `cycle land <TARGET>` lands it once. In a\n\
        plain repo, name the bookmark each time, --bookmark <NAME>.\n\n\
        \x20 - --bookmark [NAME] makes the bookmark, or moves it to @- first. Its\n\
        \x20   name is the title's slug when none is given. A move sideways or\n\
        \x20   back asks, and --yes answers.\n\
        \x20 - --land <TARGET> lands the commit at once, and --push then\n\
        \x20   publishes the target.\n\
        \x20 - `main` is never the bookmark, since development is never done on\n\
        \x20   a target.\n\n\
        With `[version] file` and `pattern` in the config, a commit that does\n\
        not change the version is refused, and --same-version commits it.\n\
        The closing is made by `cycle close`.",
        after_help = concat!(
            "See: ", env!("VC_X1_REFERENCE_BASE"), "/blob/HEAD/README.md#rung\n\
             Recipes: ", env!("VC_X1_REFERENCE_BASE"), "/blob/HEAD/AGENTS.md#recipes"),
    )]
    Commit(CommitArgs),

    /// Link work and agent commits made already to each other, and to no other
    #[command(
        long_about = "Link commits made already, by an `ochid:` trailer in each for every\n\
        commit it is linked to. Each work commit named is linked to each agent\n\
        commit named, and back, and to no other. Only the trailers change:\n\
        `rung describe` changes the text.\n\n\
        A link that one of them has to another commit is removed, on both\n\
        sides, and each one removed is printed. So to add a link, name the\n\
        whole set. A commit left with no link is warned of.\n\n\
        `rung commit` links what it commits, so this is for commits made\n\
        another way, by `jj commit` for one, and for links you want changed:\n\n\
        \x20 vc-x1 rung link -r w=@- -r a=@-              # 1:1\n\
        \x20 vc-x1 rung link -r w=@---::@- -r a=@-        # N:1\n\
        \x20 vc-x1 rung link -r w=@- -r a=@--::@-         # 1:M\n\
        \x20 vc-x1 rung link -r w=@---::@- -r a=@--::@-   # N:M\n\n\
        Quote a revset that has a space or a `|` in it.\n\n\
        A pushed agent commit is rewritten only when you say yes, or by\n\
        --yes, and the next push is then a forced one.\n\n\
        Refused, with nothing changed:\n\n\
        \x20 - an @, which `rung commit` commits and links\n\
        \x20 - a commit with no description\n\
        \x20 - a work commit whose links would change, named or not, that a\n\
        \x20   remote bookmark other than the cycle's reaches, its history\n\
        \x20   published. --bookmark names your own draft.",
        after_help = concat!(
            "See: ", env!("VC_X1_REFERENCE_BASE"), "/blob/HEAD/README.md#rung\n\
             Recipes: ", env!("VC_X1_REFERENCE_BASE"), "/blob/HEAD/AGENTS.md#recipes"),
    )]
    Link(LinkArgs),

    /// Fold a review's fix into the current rung's commit, after checking it is that
    #[command(
        long_about = "Fold the working copies into the current rung's review commit,\n\
        the squash `vc-x1 squash` makes, after checking that `@-` is that\n\
        commit, so a fix lands in the rung it is for. Refused, with nothing\n\
        changed, unless:\n\
        \x20 - a rung is current and committed, `rung commit` having made its\n\
        \x20   review commit, and the work @- is titled as it\n\
        \x20 - the cycle's bookmark is on the work @-\n\
        \x20 - the work @- is not on origin, the rung not yet approved and\n\
        \x20   pushed, since a fold would then force the next push\n\
        \x20 - with `b`, the pair is linked both ways: the work @-'s `ochid:`\n\
        \x20   names the agent @-, whose `ochid:` names the work @-, each\n\
        \x20   `orepo:` naming the other repo\n\
        A change in @ to the version's line is warned of, the review keeping\n\
        the version `rung next --ver` set. The description is kept, `vc-x1\n\
        squash --title --body` rewording it. Approval is the draft push,\n\
        `cycle push -s b`, after a last `rung squash` folds the session in.\n\n\
        The closing is a rung too: with no cycle in progress and the closed\n\
        cycle's closing at the work @-, its bookmark on it, it folds into the\n\
        closing, refused once the closing is pushed or the cycle landed.\n\n\
        -s, `b` with an agent repo and `p` without by default: `b` the pair,\n\
        `w` the work half alone, `p` a plain repo.",
        after_help = concat!(
            "See: ", env!("VC_X1_REFERENCE_BASE"), "/blob/HEAD/README.md#rung\n\
             Recipes: ", env!("VC_X1_REFERENCE_BASE"), "/blob/HEAD/AGENTS.md#recipes"),
    )]
    Squash(SquashArgs),

    /// Change the title or body of a rung, or of any commit
    #[command(
        long_about = "Change the title, the body, or both, of a rung of the cycle in\n\
        progress, or with -r of any commit made already, in a cycle or not.\n\
        What is left out is kept. It also renames the cycle itself.\n\n\
        \x20 vc-x1 rung describe             # the current rung\n\
        \x20 vc-x1 rung describe -r @-       # a work commit\n\
        \x20 vc-x1 rung describe -r a=@--    # an agent commit\n\n\
        With neither --title nor --body, your editor opens on the title and\n\
        the body, as `jj desc` opens it, by $JJ_EDITOR, jj's `ui.editor`,\n\
        $VISUAL, or $EDITOR. The pointer and the trailers are not in the\n\
        text. Text saved unchanged, or empty, changes nothing, and text that\n\
        is refused is kept in a file that the refusal names. With no\n\
        terminal, or with --dry-run, no editor opens.\n\n\
        When a rung's title changes, these change together:\n\
        \x20 - the heading in TODO.md\n\
        \x20 - every anchor and bold reference to it in TODO.md and zTOC.md,\n\
        \x20   outside fenced code\n\
        \x20 - the commit made under it, and that commit's agent partner, each\n\
        \x20   keeping its trailers\n\n\
        To name the rung, give its title or a piece of it. An exact match\n\
        wins, and otherwise the piece must match one heading only. Or give\n\
        its commit to -r. With neither, it is the current rung, or the\n\
        opening until the plan is committed. A rung that is started and\n\
        is still the work @ has its text there, and `rung commit` uses it:\n\
        \x20 vc-x1 rung describe \"one rung\" --title \"feat: a better name\"\n\n\
        --body replaces the body of the rung's commit and of its agent\n\
        partner, each --body a paragraph, or @PATH to read one from a file.\n\
        The body is wrapped at 75 columns. The pointer to the rung's record\n\
        and the trailers are vc-x1's, and are kept:\n\
        \x20 vc-x1 rung describe -r @-- --body \"The problem.\" \\\n\
        \x20   --body \"Solution: the fix.\"\n\n\
        To rename the cycle, give the cycle's whole title. The bookends that\n\
        have the default suffix, \" (opening)\" for one, follow it, and so does\n\
        the opening's body when it is the default one. --rename-bookmark renames the cycle's two\n\
        bookmarks too, locally, and the next draft push sends them. Before\n\
        the opening is committed they follow with no flag, when they are\n\
        named for the old title.\n\n\
        A commit that is no rung's changes in its text alone, and no file and\n\
        no bookmark does. One made by `jj commit` in a cycle is made a rung by\n\
        the title of a rung with no commit yet, and what to run next is said:\n\
        \x20 vc-x1 rung describe -r @- --title \"feat: that rung\"\n\n\
        Two commits linked to each other and to no other are a pair, with one\n\
        description, so naming either changes both. In any other shape only\n\
        the commit named changes.\n\n\
        -s, `b` with an agent repo and `p` without by default: `b` both\n\
        sides, `w` the record and the work commit, `a` the agent partner.\n\
        One side alone leaves the pair with two descriptions, and vc-x1\n\
        warns, naming the command that ends it.\n\n\
        A change is undone by another one. A commit that is pushed and then\n\
        re-described makes the next push a forced one, and the push asks.\n\n\
        Refused, with nothing changed:\n\n\
        \x20 - a heading, or no -r, with no cycle in progress\n\
        \x20 - a work commit that a remote bookmark other than the cycle's\n\
        \x20   reaches, its history published. --bookmark names your own draft.\n\
        \x20 - an @ that is no rung's, which `rung commit` commits\n\
        \x20 - a title whose anchor another heading has\n\
        \x20 - --body for a rung not started\n\
        \x20 - a new title for a commit whose text points at a heading of a cycle\n\
        \x20   that is not in progress. Its --body can change.\n\
        \x20 - a new title for a rung whose edits are set aside\n\
        \x20 - a change that changes nothing",
        after_help = concat!(
            "See: ", env!("VC_X1_REFERENCE_BASE"), "/blob/HEAD/README.md#rung\n\
             Recipes: ", env!("VC_X1_REFERENCE_BASE"), "/blob/HEAD/AGENTS.md#recipes"),
    )]
    Describe(DescribeArgs),
}

/// `rung describe`'s arguments.
#[derive(Args, Debug)]
pub struct DescribeArgs {
    /// The rung, by its title or a piece of it, or the cycle by its
    /// whole title [default: the current rung]
    #[arg(value_name = "HEADING")]
    pub heading: Option<String>,

    /// Any one commit made already: `w=REV` a work commit, `a=REV` an
    /// agent commit, and REV alone a work commit
    #[arg(
        short = 'r',
        long,
        value_name = "[SIDE=]REV",
        conflicts_with = "heading"
    )]
    pub revision: Option<String>,

    /// The new title, a Conventional Commit
    #[arg(long, value_name = "STR")]
    pub title: Option<String>,

    /// Repeatable, a paragraph each or @PATH for a file: the commit's
    /// new body
    #[arg(long, value_name = "STR|@PATH")]
    pub body: Vec<String>,

    /// With the cycle's own title, rename its two bookmarks too, to NAME
    /// or, bare, the new title's slug, locally
    #[arg(long, value_name = "NAME", num_args = 0..=1, default_missing_value = "")]
    pub rename_bookmark: Option<String>,

    /// Which repos are written: `b|both` the pair, `w|work` the record
    /// and the work commit, `a|agent` the agent partner, and `p|por` a
    /// plain repo
    #[arg(
        short = 's',
        long,
        value_name = "SCOPE",
        value_parser = repo_scope_parser(crate::options_flags::scope::ALL_REPO_SCOPES),
        help = format!(
            "Which repos are written: `w|work`, `a|agent`, `b|both`, or `p|por` {SCOPE_DEFAULT}"
        )
    )]
    pub scope: Option<RepoScope>,

    #[command(flatten)]
    pub at: Where,
}

/// `rung squash`'s arguments.
#[derive(Args, Debug)]
pub struct SquashArgs {
    /// Which repos: `b|both` a dual workspace's pair, `w|work` the work
    /// half, and `p|por` a plain repo
    #[arg(
        short = 's',
        long,
        value_name = "SCOPE",
        value_parser = repo_scope_parser(&["work", "both", "por"]),
        help = format!("Which repos: `w|work`, `b|both`, or `p|por` {SCOPE_DEFAULT}")
    )]
    pub scope: Option<RepoScope>,

    #[command(flatten)]
    pub at: Where,
}

/// `rung next`'s arguments.
#[derive(Args, Debug)]
pub struct NextArgs {
    /// The rung's version, set by the config's `[version] bump` before
    /// the rung is marked [default: the version left as it is]
    #[arg(long, value_name = "VERSION")]
    pub ver: Option<String>,

    /// Which repos' @ gets the title: `b|both` a dual workspace's two,
    /// `w|work` the work repo's alone, and `p|por` a plain repo's
    #[arg(
        short = 's',
        long,
        value_name = "SCOPE",
        value_parser = repo_scope_parser(&["work", "both", "por"]),
        help = format!("Whose @ gets the title: `w|work`, `b|both`, or `p|por` {SCOPE_DEFAULT}")
    )]
    pub scope: Option<RepoScope>,

    #[command(flatten)]
    pub at: Where,
}

/// `rung stop`'s arguments.
#[derive(Args, Debug)]
pub struct StopArgs {
    /// Move the edits into a commit of their own, which `rung next`
    /// brings back when it starts the rung again [default: the edits stay
    /// in the work @]
    #[arg(long)]
    pub aside: bool,

    #[command(flatten)]
    pub at: Where,
}

/// `rung link`'s arguments.
#[derive(Args, Debug)]
pub struct LinkArgs {
    /// Repeatable, once for each repo, both needed: `w=REVSET` names the
    /// work commits, and `a=REVSET` the agent commits
    #[arg(
        short = 'r',
        long = "revision",
        value_name = "SIDE=REVSET",
        required = true
    )]
    pub revisions: Vec<String>,

    /// Rewrite agent commits that are pushed, without asking. The next
    /// push is then a forced one
    #[arg(long)]
    pub yes: bool,

    #[command(flatten)]
    pub at: Where,
}

/// `rung commit`'s arguments.
#[derive(Args, Debug)]
pub struct CommitArgs {
    /// Which repos: `b|both` a dual workspace's pair, `w|work` or
    /// `a|agent` one half alone, linked to the other's commits, and
    /// `p|por` one repo, as `jj commit` does
    #[arg(
        short = 's',
        long,
        value_name = "SCOPE",
        value_parser = repo_scope_parser(crate::options_flags::scope::ALL_REPO_SCOPES),
        help = format!("Which repos: `w|work`, `a|agent`, `b|both`, or `p|por` {SCOPE_DEFAULT}")
    )]
    pub scope: Option<RepoScope>,

    /// Repeatable, a paragraph each or @PATH for a file: the commit's
    /// body, its problem and solution [default: the body on the work @,
    /// else your editor asks]
    #[arg(long, value_name = "STR|@PATH")]
    pub body: Vec<String>,

    /// Publish the cycle's bookmark once committed, a draft push
    #[arg(long)]
    pub push: bool,

    /// Commit although the version's line is unchanged
    #[arg(long)]
    pub same_version: bool,

    /// With no cycle in progress, commit the work @ under this title,
    /// onto the bookmark on @- or the one --bookmark names [default:
    /// your editor asks]
    #[arg(long, value_name = "STR")]
    pub title: Option<String>,

    /// With no cycle in progress, land the commit on TARGET in the same invocation,
    /// as `cycle land` does, --push then publishing the target
    #[arg(long, value_name = "TARGET")]
    pub land: Option<String>,

    /// Move the bookmark --bookmark names when it is sideways or ahead of @-, without asking, and with --push,
    /// rewrite a published rung, a draft push that would be forced
    #[arg(long)]
    pub yes: bool,

    #[command(flatten)]
    pub at: Where,
}

/// `rung commit`'s inputs: the commit's, with or without a cycle in
/// progress, the Land that follows, and for `--title`, whether
/// `--bookmark` was given, its name in the running cycle's place, and
/// whether a sideways move is answered.
#[derive(Debug)]
pub struct RungCommit {
    pub rung: CommitRung,
    pub land: Option<LandCycle>,
    pub bookmark: bool,
    pub yes: bool,
    /// `-s p` on a side of a dual workspace, whose commit is no rung.
    pub side: bool,
    /// `-s a`, the agent repo's commit alone, which is no rung.
    pub agent_alone: bool,
}

/// Inputs to the rung op, clap-free.
#[derive(Debug)]
pub enum RungParams {
    Next {
        running: Running,
        ver: Option<String>,
        /// The agent repo whose `@` gets the title too, `None` for
        /// `-s w` and for a plain repo.
        copy_to: Option<std::path::PathBuf>,
    },
    Stop {
        running: Running,
        /// The agent repo, whose `@` loses the title too.
        agent: Option<std::path::PathBuf>,
        /// Whether the edits are set aside, in place of staying in `@`.
        aside: bool,
    },
    Commit(Box<RungCommit>),
    Link(super::link::RungLink),
    Squash {
        running: Running,
        /// The agent repo, and whether its half is folded too, `None`
        /// for a plain repo.
        agent: Option<(std::path::PathBuf, bool)>,
    },
    Describe {
        select: Select,
        /// The change, its heading the one `select` finds at the run.
        change: Box<describe::Describe>,
    },
}

/// How `rung describe` was told which heading to change.
#[derive(Debug)]
pub enum Select {
    /// The rung marked `(current)`.
    Current,
    /// A heading's title, or a piece of it.
    Piece(String),
    /// A commit, of either repo.
    Rev(reword::Target),
}

impl TryFrom<&RungArgs> for RungParams {
    type Error = String;

    fn try_from(a: &RungArgs) -> Result<Self, String> {
        match &a.command {
            RungCommand::Next(n) => {
                let (running, agent) = n.at.running()?;
                Ok(RungParams::Next {
                    copy_to: super::copy_scope(n.scope.as_ref(), agent, "rung next")?,
                    running,
                    ver: match n.ver.as_deref().map(str::trim) {
                        Some("") => return Err("rung next: --ver is blank".into()),
                        v => v.map(String::from),
                    },
                })
            }
            RungCommand::Stop(s) => {
                let (running, agent) = s.at.running()?;
                Ok(RungParams::Stop {
                    running,
                    agent,
                    aside: s.aside,
                })
            }
            RungCommand::Squash(q) => {
                let (running, agent) = q.at.running()?;
                Ok(RungParams::Squash {
                    agent: commit_scope(q.scope.as_ref(), agent, "rung squash")?,
                    running,
                })
            }
            RungCommand::Describe(d) => {
                let label = describe::LABEL;
                let body = crate::desc_helpers::read_bodies(&d.body, label)?;
                let (running, agent) = d.at.running()?;
                let (work_side, agent_side, agent) =
                    super::describe_scope(d.scope.as_ref(), agent, label)?;
                Ok(RungParams::Describe {
                    select: match (&d.revision, &d.heading) {
                        (Some(rev), _) => Select::Rev(reword::Target::parse(rev)?),
                        (None, Some(piece)) if piece.trim().is_empty() => {
                            return Err(format!("{label}: the heading given is blank"));
                        }
                        (None, Some(piece)) => Select::Piece(piece.trim().to_string()),
                        (None, None) => Select::Current,
                    },
                    change: Box::new(describe::Describe {
                        running,
                        heading: describe::Heading::Cycle,
                        title: d.title.clone(),
                        body,
                        rename_bookmark: d.rename_bookmark.clone(),
                        work_side,
                        agent_side,
                        agent,
                    }),
                })
            }
            RungCommand::Link(l) => {
                let links = super::link::Links::parse(&l.revisions)?;
                let (running, agent) = l.at.running()?;
                let Some(agent) = agent else {
                    return Err(
                        "rung link: this is a plain repo, with no agent repo to link to".into(),
                    );
                };
                Ok(RungParams::Link(super::link::RungLink {
                    running,
                    agent,
                    links,
                    yes: l.yes,
                }))
            }
            RungCommand::Commit(c) => {
                let agent_alone = matches!(&c.scope, Some(RepoScope::Sides(s)) if s.is_bot_only());
                if agent_alone && (c.at.bookmark.is_some() || c.land.is_some()) {
                    return Err(
                        "rung commit -s a: the agent-repo's commits go onto its `main`, \
                                so it takes no --bookmark and no --land"
                            .into(),
                    );
                }
                let (running, agent, side) = match &c.scope {
                    Some(RepoScope::Por) => {
                        let (running, side) = c.at.one_repo()?;
                        (running, None, side)
                    }
                    _ => {
                        let (running, agent) = c.at.running_bare()?;
                        (running, agent, false)
                    }
                };
                if c.yes && c.at.bookmark.is_none() && !c.push {
                    return Err(
                        "rung commit --yes: it answers --bookmark's move and, with --push, a forced \
                         draft push"
                            .into(),
                    );
                }
                let land = match &c.land {
                    Some(dest) => Some(LandCycle {
                        agent: publish_scope(
                            c.scope.as_ref(),
                            agent.clone(),
                            "rung commit --land",
                        )?,
                        running: running.clone(),
                        dest: dest.clone(),
                        merge: false,
                        skip: None,
                        delete_intermediate: false,
                        push: c.push,
                        title: None,
                        body: None,
                    }),
                    None => None,
                };
                let rung = rung_params(
                    running,
                    agent,
                    c.scope.as_ref(),
                    c.title.as_deref(),
                    &c.body,
                    // With a Land the push is the Land's, the target's.
                    c.push && land.is_none(),
                    c.same_version,
                    c.yes,
                    "rung commit",
                )?;
                Ok(RungParams::Commit(Box::new(RungCommit {
                    rung,
                    land,
                    bookmark: c.at.bookmark.is_some(),
                    yes: c.yes,
                    side,
                    agent_alone,
                })))
            }
        }
    }
}

impl SubcommandRunner for RungArgs {
    type Params = RungParams;

    fn to_params(&self) -> Result<Self::Params, String> {
        RungParams::try_from(self)
    }

    fn run(ctx: &mut Context, params: &Self::Params) -> Result<(), Box<dyn std::error::Error>> {
        match params {
            RungParams::Next {
                running,
                ver,
                copy_to,
            } => next(ctx, running, ver.as_deref(), copy_to.as_deref()),
            RungParams::Stop {
                running,
                agent,
                aside,
            } => stop(ctx, running, agent.as_deref(), *aside),
            RungParams::Commit(c) => commit(ctx, c),
            RungParams::Link(l) => super::link::link(ctx, l),
            RungParams::Squash { running, agent } => squash(ctx, running, agent.as_ref()),
            RungParams::Describe { select, change } => {
                let heading = match selected(change, select)? {
                    Found::Heading(heading) => heading,
                    Found::Commit(commit) => return reword(ctx, change, &commit),
                };
                let change = describe::Describe {
                    heading,
                    ..(**change).clone()
                };
                if change.title.is_some() || change.body.is_some() {
                    return describe::describe(ctx, &change);
                }
                let editor = Editor::for_command(
                    ctx,
                    &change.running.work,
                    change.running.dry_run,
                    describe::LABEL,
                    "give --title, --body, or both",
                )?;
                describe_edited(ctx, &change, &editor)
            }
        }
    }
}

/// The cycle's state as a rung's act needs it: its title, its rung
/// headings, the titles committed on its branch, and the rung marked
/// `(current)`.
struct State {
    cycle: String,
    rungs: Vec<String>,
    commits: Vec<String>,
    current: Option<String>,
}

fn state(r: &Running, act: &str) -> Result<State, Box<dyn std::error::Error>> {
    let bookmark = cycle_bookmark(r, &format!("rung {act}"))?;
    let commits = branch_titles(&r.work, &bookmark)?;
    let path = r.work.join(crate::commit::RECORD);
    let todo = std::fs::read_to_string(&path)
        .map_err(|e| format!("rung {act}: {}: {e}", path.display()))?;
    let cycle = record::cycle_title(&todo).map_err(|e| format!("rung {act}: {e}"))?;
    let rungs = record::rung_titles(&todo).map_err(|e| format!("rung {act}: {e}"))?;
    let current = record::current_rung(&r.work).map_err(|e| format!("rung {act}: {e}"))?;
    Ok(State {
        cycle,
        rungs,
        commits,
        current,
    })
}

/// The lines under the text that the user edits. jj's marker begins each,
/// so an editor that knows a jj description colors them as comments.
const EDIT_HELP: &str = "JJ: The first line is the title, and the rest is the body.\n\
    JJ: vc-x1 writes the pointer to TODO.md and the trailers itself.\n\
    JJ: Save it unchanged, or empty, to change nothing. Lines starting with\n\
    JJ: \"JJ:\" are removed.\n";

/// The lines under the text when it is a title alone, `why` saying why
/// there is no body.
fn title_help(why: &str) -> String {
    format!(
        "JJ: This is a title alone, so change that one line and add no body.\n{why}JJ: Save it \
         unchanged, or empty, to change nothing. Lines starting with\nJJ: \"JJ:\" are removed.\n"
    )
}

/// `rung describe` with neither --title nor --body: open `editor` on both,
/// and change what the user changed. The text is kept in its file when
/// the change is refused.
fn describe_edited(
    ctx: &mut Context,
    d: &describe::Describe,
    editor: &Editor,
) -> Result<(), Box<dyn std::error::Error>> {
    let label = describe::LABEL;
    let shown = describe::shown(d)?;
    let help = match (&shown.body, &d.heading) {
        (Some(_), _) => EDIT_HELP.to_string(),
        (None, describe::Heading::Cycle) => title_help(
            "JJ: It is the cycle's own title, and no commit has it. The opening\n\
             JJ: has a body: `rung describe \"(opening)\"` edits it.\n",
        ),
        (None, describe::Heading::Rung(_)) => {
            title_help("JJ: It is not started, so it has no body yet.\n")
        }
    };
    let old_body = shown.body.unwrap_or_default(); // OK: a heading not started has no body
    let ask = Ask {
        label,
        title: &shown.title,
        body: &old_body,
        help: &help,
        undone: "nothing is changed",
    };
    editor.ask(&ask, |title, body| {
        if title == shown.title && body == old_body {
            info!("{label}: the text is as it was, so nothing is changed");
            return Ok(());
        }
        let change = describe::Describe {
            title: (title != shown.title).then_some(title),
            body: (body != old_body).then(|| crate::desc_helpers::wrap_body(&body)),
            ..d.clone()
        };
        describe::describe(ctx, &change)
    })
}

/// `rung describe -r` of a commit that is no rung's: change its text to
/// what `d` gives, or with neither a title nor a body, to what the user
/// saves in the editor.
fn reword(
    ctx: &mut Context,
    d: &describe::Describe,
    commit: &reword::Commit,
) -> Result<(), Box<dyn std::error::Error>> {
    let label = describe::LABEL;
    let r = &d.running;
    if d.rename_bookmark.is_some() {
        return Err(format!(
            "{label} --rename-bookmark: the bookmarks are named for the cycle, and -r names a \
             commit: rename the cycle by its title"
        )
        .into());
    }
    if d.title.is_some() || d.body.is_some() {
        return commit.change(ctx, r, d.title.as_deref(), d.body.as_deref());
    }
    let editor = Editor::for_command(
        ctx,
        &r.work,
        r.dry_run,
        label,
        "give --title, --body, or both",
    )?;
    let (old_title, old_body) = commit.text();
    let ask = Ask {
        label,
        title: old_title,
        body: old_body,
        help: EDIT_HELP,
        undone: "nothing is changed",
    };
    editor.ask(&ask, |title, body| {
        if title == old_title && body == old_body {
            info!("{label}: the text is as it was, so nothing is changed");
            return Ok(());
        }
        let body = (body != old_body).then(|| crate::desc_helpers::wrap_body(&body));
        commit.change(ctx, r, Some(&title), body.as_deref())
    })
}

/// Run `rung describe HEADING` in `repo` with the command `words` as the
/// user's editor.
#[cfg(test)]
pub(super) fn edit_with(repo: &Path, heading: &str, words: &[&str]) -> Result<(), String> {
    use clap::Parser;
    let repo = repo.to_str().expect("a utf-8 path");
    let cli = crate::Cli::try_parse_from(["vc-x1", "rung", "describe", heading, "-R", repo])
        .map_err(|e| e.to_string())?;
    let Some(crate::Commands::Rung(args)) = cli.command else {
        panic!("expected Rung");
    };
    let RungParams::Describe { select, change } = RungParams::try_from(&args)? else {
        panic!("expected rung describe");
    };
    let run = || -> Result<(), Box<dyn std::error::Error>> {
        let Found::Heading(heading) = selected(&change, &select)? else {
            panic!("expected a heading");
        };
        let change = describe::Describe { heading, ..*change };
        let mut ctx = crate::test_helpers::test_ctx();
        describe_edited(&mut ctx, &change, &Editor::from_words(words)?)
    };
    run().map_err(|e| e.to_string())
}

/// The heading `rung describe` changes, found as `select` says.
///
/// - A piece matches the cycle's title and every rung's. An exact match
///   wins, and otherwise one heading only must have the piece in it.
/// - A commit, which `-r` names, is found by [`reword::find`].
fn selected(d: &describe::Describe, select: &Select) -> Result<Found, Box<dyn std::error::Error>> {
    let r = &d.running;
    match select {
        Select::Current => heading(r, None).map(Found::Heading),
        Select::Piece(piece) => heading(r, Some(piece)).map(Found::Heading),
        Select::Rev(target) => {
            let sides = reword::Sides {
                work: d.work_side,
                agent: d.agent_side,
                repo: d.agent.clone(),
            };
            reword::find(r, target, &sides)
        }
    }
}

/// The rung that the work `@` is described for, `None` when there is none.
pub(super) fn waiting(r: &Running) -> Result<Option<String>, Box<dyn std::error::Error>> {
    if in_progress(&r.work)?.is_none() {
        return Ok(None);
    }
    let s = state(r, "describe")?;
    Ok(s.started().map(String::from).or_else(|| s.opening_waits()))
}

/// The heading that has `piece` in its title, or with none the current
/// rung's.
fn heading(
    r: &Running,
    piece: Option<&str>,
) -> Result<describe::Heading, Box<dyn std::error::Error>> {
    use describe::Heading;
    let label = describe::LABEL;
    let s = state(r, "describe")?;
    match piece {
        None => match s.current.clone().or_else(|| s.opening_waits()) {
            Some(current) => Ok(Heading::Rung(current)),
            None => Err(format!(
                "{label}: no rung is current: name the rung, by its title or a piece of it, or by \
                 its commit, -r <REV>"
            )
            .into()),
        },
        Some(piece) => {
            let headings: Vec<Heading> = std::iter::once(Heading::Cycle)
                .chain(s.rungs.iter().cloned().map(Heading::Rung))
                .collect();
            let title = |h: &Heading| match h {
                Heading::Cycle => s.cycle.clone(),
                Heading::Rung(title) => title.clone(),
            };
            if let Some(exact) = headings.iter().find(|h| title(h) == piece) {
                return Ok(exact.clone());
            }
            let matches: Vec<&Heading> = headings
                .iter()
                .filter(|h| title(h).contains(piece))
                .collect();
            match matches.as_slice() {
                [one] => Ok((*one).clone()),
                [] => Err(format!(
                    "{label}: no heading of the cycle has '{piece}' in its title: `cycle status` \
                     lists them"
                )
                .into()),
                many => Err(format!(
                    "{label}: '{piece}' is in {} titles in {}, so give more of the one meant:\n{}",
                    many.len(),
                    crate::commit::RECORD,
                    many.iter()
                        .map(|h| {
                            let note = match h {
                                Heading::Cycle => "  (the cycle)",
                                Heading::Rung(t) if s.commits.contains(t) => "",
                                Heading::Rung(t)
                                    if s.current.as_ref() == Some(t)
                                        || s.opening_waits().as_ref() == Some(t) =>
                                {
                                    "  (the work @)"
                                }
                                Heading::Rung(_) => "  (not started)",
                            };
                            format!("  {}{note}", title(h))
                        })
                        .collect::<Vec<_>>()
                        .join("\n")
                )
                .into()),
            }
        }
    }
}

impl State {
    /// The cycle's bookends, read from its rung headings, `None` when
    /// they do not fit, which the ladder's rewrite then refuses.
    fn ends(&self) -> Option<record::Bookends> {
        record::Bookends::of(&self.rungs).ok()
    }

    /// The opening, while the plan is the work `@`.
    fn opening_waits(&self) -> Option<String> {
        match self.commits.is_empty() {
            true => self.ends().map(|b| b.opening),
            false => None,
        }
    }

    /// The rung marked `(current)` that is started, a rung not done.
    fn started(&self) -> Option<&str> {
        self.current
            .as_deref()
            .filter(|c| self.rungs.iter().any(|r| r == c) && !self.commits.iter().any(|r| r == c))
    }
}

/// Write the ladder planned with `current` marked, or with a dry run
/// say so.
fn write_ladder(
    r: &Running,
    s: &State,
    current: Option<&str>,
    act: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let plan = record::plan_ladder(&r.work, &s.commits, current)
        .map_err(|e| format!("rung {act}: {e}"))?;
    for finding in &plan.ladder.findings {
        log::warn!("rung {act}: {finding}");
    }
    match (&plan.edit, r.dry_run) {
        (None, _) => {}
        (Some(_), true) => info!(
            "rung {act}: [dry-run] write the ladder into {}",
            record::LADDER_FILE
        ),
        (Some(edit), false) => std::fs::write(&edit.path, &edit.text)
            .map_err(|e| format!("rung {act}: {}: {e}", edit.path.display()))?,
    }
    Ok(())
}

/// `rung next`: mark the first rung not done `(current)`, after
/// setting the version when `--ver` is given.
fn next(
    ctx: &mut Context,
    r: &Running,
    ver: Option<&str>,
    copy_to: Option<&std::path::Path>,
) -> Result<(), Box<dyn std::error::Error>> {
    let s = state(r, "next")?;
    let cbm = cycle_bookmark(r, "rung next")?;
    super::marks::refuse_off(&r.work, &cbm, "rung next")?;
    if let Some(c) = s.started() {
        return Err(format!(
            "rung next: the rung '{c}' is started: `rung commit` commits it, or `rung stop` \
             leaves it"
        )
        .into());
    }
    if s.commits.contains(&s.cycle) {
        return Err(format!(
            "rung next: the cycle is one commit, '{}', and closed: it has no rung to start",
            s.cycle
        )
        .into());
    }
    let Some(rung) = s.rungs.iter().find(|r| !s.commits.contains(r)).cloned() else {
        return Err("rung next: every rung is done, so there is none to start".into());
    };
    // The opening is the plan's commit, `cycle plan commit`'s, and no
    // rung `rung next` starts.
    if s.ends().is_some_and(|b| b.opening == rung) {
        return Err(
            "rung next: the plan is still the work @: `cycle plan commit -s <SCOPE>` makes it the \
             opening, and `rung next` then starts the first work rung, or for one commit the work \
             then `cycle close --squash -s <SCOPE> --body ...`"
                .into(),
        );
    }
    // The work @ takes the rung's title, unless it holds the text of
    // another rung, or is a commit of the cycle that `jj edit` put it on.
    let on = pending::read(&r.work)?;
    if !on.body.is_empty() && on.title != rung {
        return Err(format!(
            "rung next: the work @ is described '{}' and has a body, and the next rung is \
             '{rung}': `jj new @-` leaves that work and its text aside and starts anew, or `jj \
             describe -m \"\"` drops the text",
            on.title
        )
        .into());
    }
    let of_cycle = jj::local_bookmarks_at(&r.work, "@")?.contains(&cbm);
    let describes = on.title != rung && !of_cycle;
    let kept = aside::of(&r.work, &cbm, &rung)?;
    if let Some(name) = kept.as_ref().filter(|_| of_cycle) {
        return Err(format!(
            "rung next: the edits of '{rung}' are set aside in '{name}', and the work @ is a \
             commit of the cycle, so they are not put into it: `jj new {cbm}` puts a new @ above it"
        )
        .into());
    }
    let snapshot = match kept.is_some() && !r.dry_run {
        true => Some(crate::pair::Snapshot::take(&r.work)?),
        false => None,
    };
    let started = (|| -> Result<String, Box<dyn std::error::Error>> {
        // The edits come back before the version is set: the line that
        // sets it is among them, as the rung had it when it was left.
        let (body, conflicts) = match &kept {
            None => (String::new(), Vec::new()),
            Some(name) if r.dry_run => {
                info!("rung next: [dry-run] bring back the edits that '{name}' holds");
                (String::new(), Vec::new())
            }
            Some(name) => aside::bring_back(ctx, &r.work, name)?,
        };
        match ver {
            Some(ver) if !conflicts.is_empty() => {
                let words = bump_words(&r.work, ver, "rung next --ver")?;
                log::warn!(
                    "rung next --ver: the version is not set, since the edits conflict: `{}` sets \
                     it once they are resolved",
                    words.join(" ")
                );
            }
            Some(ver) => bump(&r.work, ver, r.dry_run, "rung next --ver")
                .map_err(|e| format!("{e}, so no rung is marked"))?,
            None => {}
        }
        write_ladder(r, &s, Some(&rung), "next")?;
        // A body on the work @ is newer than the one set aside.
        let body = match on.body.is_empty() {
            true => body,
            false => on.body.clone(),
        };
        if (describes || body != on.body) && !r.dry_run {
            pending::write(ctx, &r.work, &rung, &body)?;
        }
        Ok(body)
    })();
    let body = match (started, &snapshot) {
        (Ok(body), _) => body,
        (Err(e), None) => return Err(e),
        (Err(e), Some(s)) => {
            s.restore("rung next", e.as_ref());
            return Err(e);
        }
    };
    if let Some(agent) = copy_to.filter(|_| !of_cycle) {
        let text = pending::Pending {
            title: rung.clone(),
            body,
        };
        pending::copy(ctx, agent, &on, &s.rungs, &text, r.dry_run, "rung next");
    }
    info!(
        "rung next: {}'{rung}' is current",
        if r.dry_run { "[dry-run] " } else { "" }
    );
    Ok(())
}

/// Write the ladder with no rung `(current)`. A ladder that cannot be made,
/// a commit of the cycle matching no rung for one, only loses its marker:
/// `cycle close` sends the user here, so this may not be refused for what
/// else is wrong with the cycle.
fn clear_marker(r: &Running, s: &State) -> Result<(), Box<dyn std::error::Error>> {
    let Err(why) = record::plan_ladder(&r.work, &s.commits, None) else {
        return write_ladder(r, s, None, "stop");
    };
    log::warn!("rung stop: the marker is cleared, and the ladder is not made again: {why}");
    if r.dry_run {
        return Ok(());
    }
    let path = r.work.join(record::LADDER_FILE);
    let failed = |e: std::io::Error| format!("rung stop: {}: {e}", path.display());
    let text = std::fs::read_to_string(&path).map_err(failed)?;
    std::fs::write(&path, record::without_current(&text)).map_err(failed)?;
    Ok(())
}

/// `rung stop`: clear the `(current)` marker, the edits left alone, or
/// with `aside` moved into a commit of their own.
fn stop(
    ctx: &mut Context,
    r: &Running,
    agent: Option<&std::path::Path>,
    aside: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let s = state(r, "stop")?;
    let Some(current) = s.current.clone() else {
        return Err("rung stop: no rung is current, so there is no marker to clear".into());
    };
    let cbm = match aside {
        true => {
            let cbm = cycle_bookmark(r, "rung stop --aside")?;
            aside::check(r, &cbm, &current, s.started().is_some())?;
            Some(cbm)
        }
        false => None,
    };
    clear_marker(r, &s)?;
    let on = pending::read(&r.work)?;
    if let Some(cbm) = &cbm {
        aside::set(ctx, r, cbm, &current)?;
    } else if on.title == current && s.started().is_some() {
        match on.body.is_empty() {
            true if r.dry_run => {}
            true => pending::write(ctx, &r.work, "", "")?,
            false => info!(
                "rung stop: the work @ keeps the text written for '{current}', and only that rung \
                 can be started on it"
            ),
        }
    }
    // The agent @'s copy goes with the title it copies, and stays with a
    // body that stays.
    if let Some(agent) = agent
        && s.started().is_some()
        && !r.dry_run
        && (aside || on.title != current || on.body.is_empty())
    {
        let copy = pending::read(agent)?;
        if copy.title == current && (aside || copy.body.is_empty()) {
            pending::write(ctx, agent, "", "")?;
        }
    }
    info!(
        "rung stop: {}'{current}' is no longer current{}",
        if r.dry_run { "[dry-run] " } else { "" },
        match aside {
            true => "",
            false => ", the work @ left as it is",
        }
    );
    Ok(())
}

/// `rung squash`: fold the working copies into the current rung's
/// review commit, each check made first, so a fix lands in the rung it
/// is for and a refusal changes nothing.
fn squash(
    ctx: &mut Context,
    r: &Running,
    agent: Option<&(std::path::PathBuf, bool)>,
) -> Result<(), Box<dyn std::error::Error>> {
    let label = "rung squash";
    let work = r.work.as_path();
    let path = work.join(crate::commit::RECORD);
    let todo =
        std::fs::read_to_string(&path).map_err(|e| format!("{label}: {}: {e}", path.display()))?;
    if record::cycle_title(&todo).is_err()
        && let Some(cycle) = record::closed_title(&todo)
    {
        return squash_closing(ctx, r, agent, &cycle, &todo);
    }
    let s = state(r, "squash")?;
    let Some(current) = s.current.clone() else {
        return Err(format!(
            "{label}: no rung is current: `rung next` starts the next, and `rung commit` makes \
             its review commit"
        )
        .into());
    };
    if !s.commits.contains(&current) {
        return Err(format!(
            "{label}: the rung '{current}' is started and has no review commit yet: `rung commit \
             --body ...` makes it, and `rung squash` then folds each fix into it"
        )
        .into());
    }
    let at = jj::desc_of(work, "@-")?;
    // OK: an empty description has no title, which the check names
    let title = at.lines().next().unwrap_or_default();
    if title != current {
        return Err(format!(
            "{label}: the work @- is '{title}', not the current rung's review commit '{current}': \
             a fix is folded only into its rung, `jj new` putting @ on that commit"
        )
        .into());
    }
    let bookmark = cycle_bookmark(r, label)?;
    if !jj::local_bookmarks_at(work, "@-")?.contains(&bookmark) {
        return Err(format!(
            "{label}: the cycle's bookmark '{bookmark}' is not on the work @-, so @- is not the \
             cycle's tip"
        )
        .into());
    }
    if !jj::cids_of(work, "@- & ::remote_bookmarks()")?.is_empty() {
        return Err(format!(
            "{label}: the rung '{current}' is on origin, approved and pushed, so its review is \
             over and a fold would force the next push: a fix is the next rung's, or `{VC} \
             squash` folds it in anyway"
        )
        .into());
    }
    info!("{label}: the rung '{current}', its review commit at the work @-");
    fold(ctx, r, agent, label)
}

/// `rung squash` on a closed draft: no cycle in progress, the cycle
/// `## Closed` holds closed and not landed, its closing at the work
/// `@-`. The closing is a rung as the opening is, so a fix its review
/// finds, and the session's tail before its draft push, fold into it as
/// into any rung, under the same checks: its bookmark on `@-`, not
/// landed, and not on origin.
fn squash_closing(
    ctx: &mut Context,
    r: &Running,
    agent: Option<&(std::path::PathBuf, bool)>,
    cycle: &str,
    todo: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let label = "rung squash";
    let work = r.work.as_path();
    let ends = record::closed_bookends(todo).map_err(|e| format!("{label}: {e}"))?;
    let closing = ends.closing;
    let at = jj::desc_of(work, "@-")?;
    // OK: an empty description has no title, which the check names
    let title = at.lines().next().unwrap_or_default().trim_end();
    if title != closing {
        return Err(format!(
            "{label}: no cycle is in progress, and the work @- is '{title}', not the closing \
             '{closing}' of the closed cycle '{cycle}': a fix is folded only into its rung, `jj \
             new` putting @ on that commit"
        )
        .into());
    }
    let known = super::known_bookmark(r, label)?;
    let on = jj::local_bookmarks_at(work, "@-")?;
    let Some(bookmark) = known.filter(|b| on.contains(b)) else {
        return Err(format!(
            "{label}: the closing of '{cycle}' carries no bookmark of the cycle's, so it is \
             landed and a landed cycle is never rewritten: the session's tail goes into the next \
             opening"
        )
        .into());
    };
    let own = format!("bookmarks(exact:\"{bookmark}\")");
    if jj::matches(work, &format!("@- & ::(bookmarks() ~ {own})"))? {
        return Err(format!(
            "{label}: the closing of '{cycle}' is reached by another bookmark, landed here, and a \
             landed cycle is never rewritten: the session's tail goes into the next opening"
        )
        .into());
    }
    if !jj::cids_of(work, "@- & ::remote_bookmarks()")?.is_empty() {
        return Err(format!(
            "{label}: the closing '{closing}' is on origin, approved and pushed, so its review is \
             over and a fold would force the next push: `{VC} squash` folds it in anyway"
        )
        .into());
    }
    info!("{label}: the closed cycle's closing '{closing}', at the work @-");
    fold(ctx, r, agent, label)
}

/// Fold the working copies into the work `@-` and, for a pair, the
/// agent `@-`, once the caller has checked `@-` is the rung's.
fn fold(
    ctx: &mut Context,
    r: &Running,
    agent: Option<&(std::path::PathBuf, bool)>,
    label: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let work = r.work.as_path();
    if let Some((agent, true)) = agent {
        check_pair(work, agent, label)?;
    }
    if let Some(file) = crate::commit::version_changed(work, "@")? {
        log::warn!(
            "{label}: the work @ changes the version's line in {file}, and a rung's review keeps \
             the version `rung next --ver` set"
        );
    }
    let target = match agent {
        None => crate::squash::Target::Por(work.to_path_buf()),
        Some((agent, both)) => crate::squash::Target::Pair {
            pair: crate::pair::Pair {
                work: work.to_path_buf(),
                agent: agent.clone(),
            },
            sides: match both {
                true => Scope(vec![Side::Work, Side::Bot]),
                false => Scope(vec![Side::Work]),
            },
        },
    };
    crate::squash::squash(
        ctx,
        &crate::squash::SquashParams {
            target,
            text: None,
            dry_run: r.dry_run,
            ignore_immutable: false,
        },
    )
}

/// Refuse a pair not linked both ways: the work `@-`'s `ochid:` naming
/// the agent `@-`, whose own names the work `@-`, each `orepo:` the
/// other repo's url when both are known.
fn check_pair(work: &Path, agent: &Path, label: &str) -> Result<(), Box<dyn std::error::Error>> {
    use crate::desc_helpers::{Trailers, extract_bare_id, repo_url_for};
    let (work_at, agent_at) = (jj::chid_of(work, "@-")?, jj::chid_of(agent, "@-")?);
    let (work_t, agent_t) = (
        Trailers::of(&jj::desc_of(work, "@-")?),
        Trailers::of(&jj::desc_of(agent, "@-")?),
    );
    let names = |t: &Trailers, id: &str| t.ochids.iter().any(|o| extract_bare_id(o) == id);
    if !names(&work_t, &agent_at) {
        return Err(format!(
            "{label}: the work @- {work_at} names no agent @- {agent_at} in its `ochid:`, so the \
             review commit is not the pair `rung commit -s b` made: `-s w` folds the work half \
             alone"
        )
        .into());
    }
    if !names(&agent_t, &work_at) {
        return Err(format!(
            "{label}: the agent @- {agent_at} names no work @- {work_at} in its `ochid:`, so the \
             agent repo moved since the review commit: `-s w` folds the work half alone"
        )
        .into());
    }
    for (t, other, side) in [(&work_t, agent, "work"), (&agent_t, work, "agent")] {
        if let (Some(have), Some(want)) = (t.orepo.as_deref(), repo_url_for(other)?)
            && have != want
        {
            return Err(format!(
                "{label}: the {side} @-'s `orepo:` is {have}, and the other repo is {want}"
            )
            .into());
        }
    }
    Ok(())
}

/// `rung commit`: with a cycle in progress, commit the current rung
/// under its title, the closing refused for `cycle close`, and with
/// none, `--title` commits the work `@` as a cycle of its own.
fn commit(ctx: &mut Context, rc: &RungCommit) -> Result<(), Box<dyn std::error::Error>> {
    let c = &rc.rung;
    if rc.agent_alone {
        return commit_agent_alone(ctx, c);
    }
    let in_progress = in_progress(&c.running.work)?;
    let in_progress = match in_progress {
        Some(cycle) if rc.side => {
            log::warn!(
                "{ALONE} -s p: the cycle '{cycle}' is in progress, and this commit is no rung of \
                 it: squash it into a rung before the cycle closes"
            );
            None
        }
        other => other,
    };
    match (in_progress, &c.title, &c.body) {
        (Some(cycle), Some(_), _) => Err(format!(
            "rung commit --title: the cycle '{cycle}' is in progress, and a rung's title is the \
             ladder's: leave --title out"
        )
        .into()),
        (Some(_), None, _) if rc.bookmark && c.running.bookmark.is_none() => {
            Err(super::BARE_BOOKMARK.into())
        }
        (Some(_), None, _) => commit_current(ctx, rc),
        (None, Some(title), Some(body)) => commit_alone(ctx, rc, title, body),
        (None, _, _) => ask_alone(ctx, rc),
    }
}

/// The title of the cycle in progress in `work`, `None` when there is none.
pub(super) fn in_progress(work: &Path) -> Result<Option<String>, Box<dyn std::error::Error>> {
    let path = work.join(crate::commit::RECORD);
    Ok(match path.is_file() {
        true => record::cycle_title(&std::fs::read_to_string(&path)?).ok(),
        false => None,
    })
}

/// `rung commit` with no cycle in progress and no title or no body: ask
/// for both in the user's editor, then commit. What is given is offered,
/// and what is not is the work `@`'s. What refuses the commit whatever
/// its text is refuses before the editor opens.
fn ask_alone(ctx: &mut Context, rc: &RungCommit) -> Result<(), Box<dyn std::error::Error>> {
    let c = &rc.rung;
    check_alone(rc)?;
    let editor = Editor::for_command(
        ctx,
        &c.running.work,
        c.running.dry_run,
        ALONE,
        "give --title and --body",
    )?;
    let on = pending::read(&c.running.work)?;
    let ask = Ask {
        label: ALONE,
        title: c.title.as_deref().unwrap_or(&on.title), // OK: none given, so `@`'s is offered
        body: c.body.as_deref().unwrap_or(&on.body),    // OK: none given, so `@`'s is offered
        help: crate::commit::EDIT_HELP,
        undone: "nothing is committed",
    };
    editor.ask(&ask, |title, body| {
        if body.is_empty() {
            return Err(format!(
                "{ALONE}: the text has a title and no body, and a commit needs both"
            )
            .into());
        }
        commit_alone(ctx, rc, &title, &crate::desc_helpers::wrap_body(&body))
    })
}

/// The rung that a commit made now is of: the current one, which is
/// neither committed yet nor the closing.
fn current(c: &CommitRung) -> Result<String, Box<dyn std::error::Error>> {
    let s = state(&c.running, "commit")?;
    let Some(rung) = s.started().map(String::from) else {
        return Err(match &s.current {
            Some(done) => format!(
                "rung commit: the rung marked current, '{done}', has its commit already: `rung \
                 squash` folds a fix into it, and `rung next` starts the next"
            ),
            None => "rung commit: no rung is current: `rung next` starts the next".to_string(),
        }
        .into());
    };
    if s.ends().is_some_and(|b| b.closing == rung) {
        return Err(format!(
            "rung commit: '{rung}' is the cycle's closing, which `cycle close` makes"
        )
        .into());
    }
    Ok(rung)
}

/// `rung commit` in a cycle: the current rung, under its title.
fn commit_current(ctx: &mut Context, rc: &RungCommit) -> Result<(), Box<dyn std::error::Error>> {
    let c = &rc.rung;
    let rung = current(c)?;
    if rc.land.is_some() {
        return Err(format!(
            "rung commit --land: '{rung}' is a rung of a ladder, and a Land is of a cycle closed: \
             `cycle close --land` closes and lands it"
        )
        .into());
    }
    let c = CommitRung {
        title: Some(rung),
        ..c.clone()
    };
    commit_rung(ctx, &c, "rung commit")
}

/// `rung commit` with no cycle in progress, as its messages name it.
const ALONE: &str = "rung commit";

/// Whether `name` is a target, which no commit is made on: `main`, or the
/// bookmark that `--land` names.
fn is_target(rc: &RungCommit, name: &str) -> bool {
    name == "main" || rc.land.as_ref().is_some_and(|l| l.dest == name)
}

/// The checks of a commit with no cycle in progress that need no title:
/// the work `@`, its version, the Land, and, with no `--bookmark`, the
/// bookmark on `@-`, which is returned. A plain commit moves none, so it
/// has nothing to land or to push.
fn check_alone(rc: &RungCommit) -> Result<Option<String>, Box<dyn std::error::Error>> {
    let c = &rc.rung;
    let label = ALONE;
    let work = c.running.work.as_path();
    if jj::is_empty(work, "@")? {
        return Err(format!("{label}: the work @ is empty, so there is nothing to commit").into());
    }
    crate::commit::check_version(work, "@", c.same_version, label)?;
    if rc.side && rc.land.is_some() {
        return Err(format!(
            "{label} -s p --land: this is a side of a dual workspace, and what lands there is a \
             pair: -s b"
        )
        .into());
    }
    if let Some(l) = &rc.land {
        land_checks(work, &l.dest, Some("@-"), l.agent.is_none())?;
    }
    if rc.bookmark {
        return Ok(None);
    }
    if c.agent.is_none() {
        if rc.land.is_some() || c.push {
            return Err(format!(
                "{label} -s p: the commit is on no bookmark, so there is none to land or to push: \
                 --bookmark makes one, the title's slug, or --bookmark <NAME>"
            )
            .into());
        }
        return Ok(None);
    }
    let on = super::marks::others_at(work, "@-")?;
    let name = match on.as_slice() {
        [one] => one.clone(),
        [] => {
            return Err(format!(
                "{label}: no bookmark is on @-, so the commit would advance none: --bookmark \
                 makes one, the title's slug, or --bookmark <NAME>"
            )
            .into());
        }
        many => {
            return Err(format!(
                "{label}: several bookmarks are on @-, {}: --bookmark <NAME> says which",
                many.join(", ")
            )
            .into());
        }
    };
    if is_target(rc, &name) {
        return Err(format!(
            "{label}: the bookmark on @- is '{name}', a target, and development is never done on \
             one: --bookmark makes one, the title's slug, or --bookmark <NAME>"
        )
        .into());
    }
    Ok(Some(name))
}

/// `rung commit -s a`: commit the agent `@` alone, with a cycle in
/// progress or without. It is no rung, so its title is its own and the
/// ladder is left as it is. The code of the commit links it.
fn commit_agent_alone(ctx: &mut Context, c: &CommitRung) -> Result<(), Box<dyn std::error::Error>> {
    let mut params = commit_params(c, String::new(), String::new(), String::new());
    let Some((agent, _)) = &c.agent else {
        return Err(format!("{ALONE} -s a: this is a plain repo, with no agent repo").into());
    };
    params.target = crate::commit::Target::Agent(crate::pair::Pair {
        work: c.running.work.clone(),
        agent: agent.clone(),
    });
    params.title = c.title.clone();
    params.body = c.body.clone();
    params.advance = crate::commit::Advance::Line;
    crate::commit::commit_or_ask(ctx, &params)
}

/// Commit `@` as `jj commit` does: one repo, no trailer, and no bookmark
/// moved.
fn commit_plain(
    ctx: &mut Context,
    c: &CommitRung,
    title: &str,
    body: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut params = commit_params(c, title.to_string(), body.to_string(), String::new());
    params.advance = crate::commit::Advance::Off;
    crate::commit::commit(ctx, &params)
}

/// `rung commit` with no cycle in progress: the work `@`
/// committed verbatim onto a bookmark, the record untouched: the one
/// `--bookmark` names, made or moved first, else the one on `@-`. Every
/// check is made before a bookmark is made or moved.
fn commit_alone(
    ctx: &mut Context,
    rc: &RungCommit,
    title: &str,
    body: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let c = &rc.rung;
    let label = ALONE;
    let work = c.running.work.as_path();
    let dry_run = c.running.dry_run;
    let (bookmark, place) = match check_alone(rc)? {
        Some(on) => (on, Place::On),
        None if !rc.bookmark => return commit_plain(ctx, c, title, body),
        None => {
            let name = crate::open::bookmark_name(c.running.bookmark.as_deref(), Some(title))?;
            if is_target(rc, &name) {
                return Err(format!(
                    "{label} --bookmark: '{name}' is a target, and development is never done on \
                     one: name another"
                )
                .into());
            }
            let place = placement(work, &name)?;
            (name, place)
        }
    };
    if let Place::Sideways(at) = &place {
        info!(
            "{label}: '{bookmark}' is at {at}, not below @-, and moving it to @- leaves the \
             commits it reaches that @- does not"
        );
        if !dry_run {
            confirm(rc.yes, ctx.stdin_is_tty, &bookmark)?;
        }
    }
    let dry = if dry_run { "[dry-run] " } else { "" };
    match &place {
        Place::Absent => {
            let open = crate::open::OpenParams {
                work: work.to_path_buf(),
                agent: c.agent.as_ref().map(|(a, _)| a.clone()),
                bookmark: bookmark.clone(),
                dry_run,
                label,
            };
            crate::open::open(ctx, &open)?;
        }
        Place::On => info!("{label}: {dry}'{bookmark}' is on @-, and the commit advances it"),
        Place::Behind(at) | Place::Sideways(at) => {
            info!("{label}: {dry}move '{bookmark}' from {at} to @-, and the commit advances it");
            if !dry_run {
                ctx.session(work)?.bookmark_set(&bookmark, "@-")?;
            }
        }
    }
    if dry_run {
        info!("{label}: [dry-run] commit the work @ as '{title}' on '{bookmark}'");
        return Ok(());
    }
    // A bookmark named that is there already may have no OBM, or one left
    // by an older run on another line: this commit then opens the run.
    if rc.bookmark {
        let opening = super::marks::obm(&bookmark);
        let own = format!("bookmarks(exact:\"{opening}\") & ::@");
        if !jj::matches(work, &own)? {
            info!("{label}: '{opening}' marks this commit, the first on '{bookmark}'");
            ctx.session(work)?.bookmark_set(&opening, "@")?;
        }
    }
    let mut params = commit_params(c, title.to_string(), body.to_string(), bookmark.clone());
    params.land_follows = rc.land.is_some();
    crate::commit::commit(ctx, &params)?;
    match &rc.land {
        Some(l) => land_closed(ctx, l, Some(bookmark)),
        None => Ok(()),
    }
}

/// Where a bookmark `--bookmark` names is, against `@-`.
#[derive(Debug, PartialEq, Eq)]
enum Place {
    /// Not made yet.
    Absent,
    /// On `@-`.
    On,
    /// Below `@-`, at the short id, moved forward with nothing left.
    Behind(String),
    /// Sideways or ahead of `@-`, at the short id, moved only when asked.
    Sideways(String),
}

/// Where `name` is against the work `@-`.
fn placement(work: &Path, name: &str) -> Result<Place, Box<dyn std::error::Error>> {
    if !jj::local_bookmark_exists(work, name)? {
        return Ok(Place::Absent);
    }
    let own = format!("bookmarks(exact:\"{name}\")");
    if jj::matches(work, &format!("@- & {own}"))? {
        return Ok(Place::On);
    }
    let at = jj::cid_short_of(work, &own)?;
    Ok(if jj::matches(work, &format!("{own} & ::@-"))? {
        Place::Behind(at)
    } else {
        Place::Sideways(at)
    })
}

/// Ask before a sideways move, unless `--yes`. With no terminal to ask,
/// it is refused rather than hung, and a declined answer is an error.
fn confirm(yes: bool, stdin_is_tty: bool, name: &str) -> Result<(), Box<dyn std::error::Error>> {
    let label = ALONE;
    if yes {
        return Ok(());
    }
    if !stdin_is_tty {
        return Err(format!(
            "{label}: moving '{name}' sideways asks, and stdin is not a terminal: --yes moves it, \
             or --bookmark <NAME> names another"
        )
        .into());
    }
    let answer = crate::common::prompt(&format!("{label}: move '{name}' to @-? [y/N] "))?;
    let answer = answer.trim().to_ascii_lowercase();
    if answer != "y" && answer != "yes" {
        return Err(
            format!("{label}: declined (got {answer:?}), nothing moved or committed").into(),
        );
    }
    Ok(())
}

/// The config's `[version] bump` as words, `{ver}` replaced by `ver`,
/// refused when the config has no `bump` or it names no `{ver}`.
pub(super) fn bump_words(
    work: &Path,
    ver: &str,
    label: &str,
) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let command = crate::config_md::load(work)?
        .and_then(|cfg| crate::toml_simple::toml_get(&cfg.map, "version.bump").cloned())
        .ok_or_else(|| {
            format!(
                "{label}: the config has no `[version] bump`, the command that sets the version: \
                 add it, or bump the version by hand and leave --ver out"
            )
        })?;
    if !command.contains("{ver}") {
        return Err(format!(
            "{label}: `[version] bump`, `{command}`, has no `{{ver}}` for the version"
        )
        .into());
    }
    Ok(command
        .split_whitespace()
        .map(|w| w.replace("{ver}", ver))
        .collect())
}

/// Set the version to `ver` by the config's `[version] bump`, run from
/// the workspace root, `label` the command and flag that asked.
pub(super) fn bump(
    work: &Path,
    ver: &str,
    dry_run: bool,
    label: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let words = bump_words(work, ver, label)?;
    let line = words.join(" ");
    if dry_run {
        info!("{label}: [dry-run] run `{line}`");
        return Ok(());
    }
    let Some((program, args)) = words.split_first() else {
        return Err(format!("{label}: `[version] bump` is empty").into());
    };
    info!("{label}: run `{line}`");
    // Register entry 8 (clippy.toml): the project's version is set by
    // its own tool, the command `[version] bump` names, which is the
    // whole job of `rung next --ver`.
    #[allow(clippy::disallowed_methods)]
    let status = std::process::Command::new(program)
        .args(args)
        .current_dir(work)
        .status()
        .map_err(|e| format!("{label}: cannot run `{line}`: {e}"))?;
    if !status.success() {
        return Err(format!("{label}: `{line}` failed ({status})").into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The command is split at whitespace and `{ver}` filled, and a
    /// config without `bump`, or one with no `{ver}`, is refused.
    #[test]
    fn the_bump_command_is_the_configs() {
        let dir = crate::test_helpers::unique_base("rung-bump");
        std::fs::create_dir_all(&dir).expect("scratch dir");
        let write = |bump: &str| {
            std::fs::write(
                dir.join(".vc-config.md"),
                format!("# c\n\n```toml\n[version]\nfile = \"Cargo.toml\"\npattern = 'version = '\n{bump}```\n"),
            )
            .expect("write config");
        };
        write("bump = \"cargo xtask bump {ver}\"\n");
        assert_eq!(
            bump_words(&dir, "1.2.3-1", "rung next --ver").expect("words"),
            ["cargo", "xtask", "bump", "1.2.3-1"]
        );
        write("");
        let err = bump_words(&dir, "1.2.3", "rung next --ver")
            .unwrap_err()
            .to_string();
        assert!(err.contains("no `[version] bump`"), "{err}");
        write("bump = \"cargo xtask bump\"\n");
        let err = bump_words(&dir, "1.2.3", "rung next --ver")
            .unwrap_err()
            .to_string();
        assert!(err.contains("no `{ver}`"), "{err}");
        std::fs::remove_dir_all(&dir).expect("remove scratch dir");
    }
}
