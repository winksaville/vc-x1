mod agent_files;
mod bookmark;
mod bot_session;
mod check;
mod chid;
mod clone;
mod commit;
mod common;
mod complete;
mod config;
mod config_cmd;
mod config_md;
mod config_renames;
mod config_schema;
mod context;
mod cycle;
mod desc;
mod desc_helpers;
mod editor;
mod file_set;
mod fix_desc;
mod fix_todo;
#[cfg(test)]
mod git_head;
mod init;
mod jj;
mod land;
mod list;
mod logging;
mod lookup;
mod md_fence;
mod merge;
mod min_version;
mod node;
mod open;
mod options_flags;
mod pair;
mod push;
mod repo;
mod repo_utils;
mod show;
mod squash;
mod squash_push;
mod status;
mod subcommand;
mod symlink;
mod sync;
#[cfg(test)]
mod test_helpers;
#[cfg(test)]
mod test_tmp_root;
mod todo_helpers;
mod toml_simple;
mod trailers;
mod transcript;
mod url;
mod version;
mod xtask_cmd;

use std::path::Path;
use std::process::ExitCode;

use clap::{CommandFactory, FromArgMatches, Parser, Subcommand};
use clap_complete::CompleteEnv;
use clap_complete::env::{Elvish, Fish, Powershell, Shells, Zsh};
use log::error;

use crate::logging::VC;
use crate::subcommand::SubcommandRunner;

/// Name this invocation was launched under, [`logging::invoked_name`].
fn invoked_name() -> String {
    logging::invoked_name().to_string()
}

/// Banner string emitted as the first line of every run (stderr,
/// or stdout when `-V` asked for it), and shown at the top of
/// subcommand `--help` output: `<invoked name> <version>`, the
/// version carrying `+<commit>` when the build knew its commit.
fn banner() -> &'static str {
    static BANNER: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    BANNER.get_or_init(|| {
        format!(
            "{} {}{}",
            invoked_name(),
            env!("CARGO_PKG_VERSION"),
            version::build_metadata()
        )
    })
}

/// The banner a run prints: the plain banner plus the workspace's
/// set version, ` (agent-files v0.1.0)`, when the current directory
/// is in a workspace that records one. Help keeps the plain banner,
/// since help is not a run and its text must not depend on the cwd.
fn run_banner() -> String {
    let root = common::find_workspace_root();
    format!(
        "{}{}",
        banner(),
        agent_files::banner_suffix(root.as_deref())
    )
}

/// Top-level about line: name, version, and the project tagline
/// on a single line. Used as the top-level `about` so `vc -h`
/// reads as one banner-plus-tagline header instead of two stacked
/// lines.
fn top_about() -> String {
    format!("{} - jj workspace tooling", banner())
}

/// Build the clap command tree with `BANNER` set as `before_help`
/// on every subcommand (transitively). Top-level skips `before_help`
/// because its own `about` already carries the name+version+tagline.
/// Walks via `mut_subcommand` so individual subcommand
/// `#[command(long_about = ...)]` blocks don't have to repeat the
/// banner text.
fn cli_with_banner() -> clap::Command {
    fn add_to_subs(mut cmd: clap::Command) -> clap::Command {
        let names: Vec<String> = cmd
            .get_subcommands()
            .map(|c| c.get_name().to_string())
            .collect();
        for name in names {
            cmd = cmd.mut_subcommand(name, add_with_banner);
        }
        cmd
    }
    fn add_with_banner(mut cmd: clap::Command) -> clap::Command {
        cmd = cmd.before_help(banner());
        let names: Vec<String> = cmd
            .get_subcommands()
            .map(|c| c.get_name().to_string())
            .collect();
        for name in names {
            cmd = cmd.mut_subcommand(name, add_with_banner);
        }
        cmd
    }
    // `bin_name` from the invoked name: `get_matches` would set it
    // from argv itself, but the manual `print_help` on the
    // no-subcommand path never sees argv and would fall back to
    // the package name, printing `Usage: vc-x1` under `vc-dev`.
    help_order(add_to_subs(Cli::command().bin_name(invoked_name())))
}

/// The help's order: each command's options and subcommands by
/// name, so one is found where the alphabet says. clap sorts by a
/// display order, then by name, the short form's letter for an
/// option that has one, and the derive numbers each in declaration
/// order, so every one is given the same order, 0, and the name
/// decides. The `-h` and `help` clap adds when it builds keep its
/// default, 999, so they stay last, and `-V` after `-h`. A global
/// option carries its order into every subcommand. A `--scope`'s
/// values are said by its help, each with its short form, so clap's
/// `[possible values: ...]`, which repeats them without, is hidden.
fn help_order(mut cmd: clap::Command) -> clap::Command {
    let options: Vec<String> = cmd
        .get_arguments()
        .filter(|a| !a.is_positional())
        .map(|a| a.get_id().to_string())
        .collect();
    for id in options {
        let order = if id == "version" { 1000 } else { 0 };
        let scope = id == "scope";
        cmd = cmd.mut_arg(id, |a| {
            let a = a.display_order(order);
            if scope {
                a.hide_possible_values(true)
            } else {
                a
            }
        });
    }
    let names: Vec<String> = cmd
        .get_subcommands()
        .map(|c| c.get_name().to_string())
        .collect();
    for name in names {
        cmd = cmd.mut_subcommand(name, |c| help_order(c.display_order(0)));
    }
    cmd
}

#[derive(Parser, Debug)]
#[command(
    about = top_about(),
    max_term_width = 80,
    after_help = concat!(
        "See: ", env!("VC_X1_REFERENCE_BASE"), "/blob/HEAD/README.md\n\
         A cycle, by example: ", env!("VC_X1_REFERENCE_BASE"), "/blob/HEAD/README.md#a-first-cycle")
)]
pub struct Cli {
    /// Version detail on stdout: -V the banner, -VV the full
    /// report (as `vc version`). Counted like -v/-vv.
    ///
    /// Both ride along: they print, then the subcommand runs, so
    /// one invocation captures the version and the command's
    /// output together. That is why this replaces clap's
    /// auto-version, which would exit after printing. Without
    /// either, the banner still prints, on stderr.
    #[arg(short = 'V', long = "version", global = true, action = clap::ArgAction::Count)]
    pub version: u8,

    /// Suppress the banner stderr normally carries on every run.
    ///
    /// Only the ambient banner: an explicit `-V` still prints,
    /// since asking for it outranks suppressing it.
    #[arg(long = "no-banner", global = true, action = clap::ArgAction::SetTrue)]
    pub no_banner: bool,

    /// Run even when `jj -V` disagrees with our linked jj-lib.
    ///
    /// Per-invocation on purpose, never a config key: a key gets
    /// set once during a frustrating afternoon and then silently
    /// protects nothing.
    #[arg(long = "allow-jj-mismatch", global = true, action = clap::ArgAction::SetTrue)]
    pub allow_jj_mismatch: bool,

    /// Verbose output: -v debug, -vv trace
    #[arg(short, long, global = true, action = clap::ArgAction::Count)]
    pub verbose: u8,

    /// Log file path, appended to: info and above, and more with -v
    #[arg(long, global = true)]
    pub log: Option<std::path::PathBuf>,

    #[command(subcommand)]
    pub(crate) command: Option<Commands>,
}

#[derive(Subcommand, Debug)]
pub(crate) enum Commands {
    /// The agent-files set: its version, its size, and a diff with or a copy of another
    #[command(name = "agent-files")]
    AgentFiles(agent_files::AgentFilesArgs),

    /// A project's xtask/: copy it into a Rust workspace, or bring it up to date
    Xtask(xtask_cmd::XtaskArgs),

    /// Print vc-x1, agent-files, jj-lib, and jj versions
    #[command(
        long_about = "Print every version that describes this run: vc-x1's own\n\
        and the commit it was built from, the workspace's agent-files\n\
        set, the jj-lib it links against, and the installed jj, with\n\
        why the version gate refuses when the two jj versions differ."
    )]
    Version,

    /// Print the changeID for a revision
    Chid(chid::ChidArgs),

    /// Show full description of a commit
    Desc(desc::DescArgs),

    /// List commits in a jj repo
    #[command(
        long_about = "List commits in a jj repo, one a line, the newest first.\n\n\
        Output columns: CHID  OCHID  TITLE, after a symbol: @ the work\n\
        @, \u{25c6} a commit jj holds immutable, and \u{25cb} any other.\n\n\
        CHID is the commit's change id, and OCHID the change id of the\n\
        commit it links to in the other repo. +1 says it links to one more,\n\
        the last being shown. The bookmarks on a commit are before its\n\
        title. A * marks a commit that is not pushed."
    )]
    List(list::ListArgs),

    /// Show commit details and diff summary
    Show(show::ShowArgs),

    /// Working-copy status and clean verdict, by scope (alias st)
    #[command(
        name = "status",
        alias = "st",
        long_about = "Print the working-copy status of the scoped repos, each\n\
        under its label with the changed paths and the @ and @- lines as\n\
        `jj st` prints them, then one verdict line: `clean` when every\n\
        scoped @ is empty and undescribed, At rest's meaning of the word\n\
        for `both`, else `dirty` naming each repo and why.\n\n\
        -s takes the write commands' four scopes, `w|work`, `a|agent`,\n\
        `b|both`, or `p|por` for a plain repo, and is `work` when absent.\n\
        A plain jj repo with no vc-x1 config also answers for `work`."
    )]
    Status(status::StatusArgs),

    /// Show the lines in the other repo that a line in this one relates to
    #[command(
        long_about = "Resolve a line in either repo of a dual workspace to the\n\
        window of lines in the other repo.\n\n\
        `lookup [-s SCOPE] FILE:LINE`: SCOPE is the side the line\n\
        is on, `work` or `agent`, and FILE:LINE is the form editors,\n\
        compilers, and grep print. SCOPE is inferred from the file's path\n\
        when omitted, and with SCOPE given a path relative to that side's\n\
        repo root works from anywhere. A named SCOPE the path disagrees\n\
        with is an error. The line must exist in the file on disk, or\n\
        with -r in the file as of REV."
    )]
    Lookup(lookup::LookupArgs),

    /// Display an agent session transcript as a conversation
    #[command(
        name = "agent-session",
        long_about = "Display a Claude Code agent session transcript (.jsonl) as a\n\
        readable conversation.\n\n\
        Output is a set of items (headers, user, assistant, tool,\n\
        thinking, results, meta, summary) each toggled by --<item> /\n\
        --no-<item> (last one wins), with --all / --none as bulk bases.\n\
        The default set (headers, user, assistant, tool, summary) can\n\
        be replaced by [agent-session].items in the workspace or the\n\
        user config (comma-separated list); CLI flags then adjust the resolved\n\
        set. Malformed lines (e.g. a live session's truncated last\n\
        line) warn to stderr and never fail the run.\n\n\
        Alternate views: --fields (field inventory per entry type),\n\
        --unknown (only unmodeled paths: how the format moved), and\n\
        --raw (pretty-printed source lines). --lines slices by source\n\
        JSONL line: the same unit in every view."
    )]
    BotSession(bot_session::BotSessionArgs),

    /// Retired: `validate`, now `cargo xtask validate full`, refused naming it
    #[command(hide = true)]
    Validate(check::RetiredArgs),

    /// Retired: `build`, now `cargo xtask build`, refused naming it
    #[command(hide = true)]
    Build(check::RetiredArgs),

    /// Retired: `build-dev`, now `cargo xtask build`, refused naming it
    #[command(hide = true)]
    BuildDev(check::RetiredArgs),

    /// Retired: `install`, now `cargo xtask install`, refused naming it
    #[command(hide = true)]
    Install(check::RetiredArgs),

    /// Retired: `install-dev`, now `cargo xtask install`, refused naming it
    #[command(hide = true)]
    InstallDev(check::RetiredArgs),

    /// Retired: `run`, now `cargo xtask run`, refused naming it
    #[command(hide = true)]
    Run(check::RetiredArgs),

    /// Retired: `run-dev`, now `cargo xtask run`, refused naming it
    #[command(hide = true)]
    RunDev(check::RetiredArgs),

    /// Check the workspace: its records, descriptions, and agent repo
    #[command(
        long_about = "Check the workspace, read-only, exiting non-zero on a finding.\n\n\
        `check markdown` a markdown file's links and code spans, `check\n\
        todo` a todo file's numbering, `check desc` the commit\n\
        descriptions' trailers, and `check agent` that the agent repo is\n\
        published. The config's check is `config check`."
    )]
    Check(check::CheckArgs),

    /// Fix commit descriptions against the other repo (dry-run by default)
    #[command(long_about = "Fix commit descriptions against the other repo.\n\n\
        Default is dry-run; use --no-dry-run to write changes.\n\n\
        Output columns: STATUS  CHID  TITLE  [DETAILS]\n\n\
        Status labels:\n  \
          ok    : every ochid trailer is valid (no change)\n  \
          fix   : an ochid has issues, shows proposed fix (dry-run)\n  \
          fixed : each wrong ochid was rewritten (--no-dry-run)\n  \
          add   : missing ochid, match found, shows proposed addition (dry-run)\n  \
          added : missing ochid was added (--no-dry-run)\n  \
          skip  : skipped (no ochid, no match or several, or max-fixes reached)\n  \
          err   : an ID not found and no --fallback provided, or a URL that\n          \
                  names another repo. Nothing in the commit is changed\n\n\
        Exits non-zero when a commit is `err`.")]
    FixDesc(fix_desc::FixDescArgs),

    /// Renumber todo-file entries (dry-run by default)
    #[command(
        long_about = "Renumber a todo file's `## Todo` and `## Bugs` sections.\n\n\
        Renumbers each section 1..N in document order and normalizes\n\
        continuation-line indent to the number-prefix width. Dry-run\n\
        by default: prints each changed entry's corrected line; pass\n\
        --no-dry-run to write the file in place."
    )]
    FixTodo(fix_todo::FixTodoArgs),

    /// Clone a project, a dual workspace or a plain repo with -s por
    Clone(clone::CloneArgs),

    /// Create a project, a dual workspace or a plain repo with -s por
    Init(init::InitArgs),

    /// Create Claude Code project symlink
    Symlink(symlink::SymlinkArgs),

    /// A workspace's repos as a whole: delete, rename, or move them
    Repo(repo::RepoArgs),

    /// Fetch and sync a set of repos to their remotes
    #[command(long_about = format!("Fetch and sync a set of repos to their remotes.\n\n\
        -s says which repos: `w`, `a`, or `b` of a dual workspace, or\n\
        `p` a plain repo. Its default is `b` in either side of a dual\n\
        workspace, and `p` elsewhere. -R says where, the current\n\
        directory by default.\n\n\
        Safe by default: before it fetches, sync finds out what the\n\
        fetch would do. It asks the remote where its bookmarks are,\n\
        downloads the commits of those that moved without moving a\n\
        ref, and tells a fast-forward from a rewrite. Then:\n  \
          - remote has not moved   nothing to fetch\n  \
          - only fast-forwarded    fetch; local work is left untouched\n  \
          - would tangle           held back; sync says why, exits non-zero\n\
        A fetch would tangle local work when a bookmark that moved has\n\
        local commits of its own, or when the remote rewrote a\n\
        bookmark and the repo holds local work: changes in\n\
        `@` (not asked of the agent repo, whose `@` holds the running\n\
        session), an `@-` that is not on the remote, or a bookmark\n\
        with commits the remote does not have. --force, or --rebase,\n\
        syncs a repo that would be held back.\n\n\
        With --dry-run sync does the same finding out and stops: it\n\
        reports each repo's state, its local work, and what a sync\n\
        would do, and moves no bookmark, `@`, or remote-tracking ref.\n\
        It exits 0 whatever it finds.\n\n\
        One atomic operation: fetch, then per repo, by where its\n\
        bookmark was before the fetch:\n  \
          - up-to-date        nothing to do\n  \
          - behind            fast-forward bookmark to remote\n  \
          - rewritten         the remote replaced the commit; fetch followed it\n  \
          - ahead             nothing to sync\n  \
          - diverged          --force only: rebase onto remote, fail on conflicts\n  \
          - no remote         bookmark has no @<remote> counterpart; skip\n\n\
        After a successful sync, `@` is repositioned onto the synced\n\
        bookmark: the work repo `jj new`s a clean `@` (or with\n\
        --force rebases a dirty one), the agent repo\n\
        `jj new main`s when main moved (no-op when `@-` is already\n\
        the main tip).\n\n\
        On failure sync stops where the failing step stopped: nothing\n\
        is auto-reverted, so the state can be inspected. The failure\n\
        report prints each repo's pre-sync op id; undo explicitly with\n\
        `jj op restore <op> -R <repo>`. Nothing persists across\n\
        invocations.\n\n\
        Output shape:\n  \
          - all-up-to-date: one-line summary (`sync: N repos are {}`)\n  \
          - anything else:  per-repo fetch + state + actions\n  \
          - --quiet:        only warnings and errors; exit code signals success", sync::UP_TO_DATE_MSG))]
    Sync(sync::SyncArgs),

    /// Squash SOURCE into TARGET, and push the bookmark there
    #[command(
        long_about = "Squash SOURCE into TARGET (defaults: SOURCE=@, TARGET=@-),\n\
        and push the bookmark there.\n\n\
        Captures a repo's trailing working-copy writes into the last\n\
        commit and publishes it. Built for the agent repo, the session\n\
        tail folded into the last agent commit after a session, so both\n\
        repos are clean: the change id folded into is kept, so the\n\
        `ochid:` naming it still resolves.\n\n\
        A push that would be forced, the target already on the\n\
        bookmark's remote or the remote not below it, asks before\n\
        that repo is changed, so a published commit is rewritten only by\n\
        choice. The --yes flag answers in advance, a configured\n\
        squash-push.yes never does, and without a tty and --yes it is\n\
        an error.\n\n\
        Zero-ceremony default: bare `vc squash-push` squashes\n\
        @ -> @- and pushes the bookmark at @-, in both repos of a\n\
        dual workspace. With an empty `@` but work still to do, the\n\
        squash is skipped and the push still runs.\n\n\
        No bookmark is moved, so a run never lands work: the one it\n\
        pushes is at TARGET before it starts, and follows the commit\n\
        that the squash rewrites. With none there it is an error that\n\
        names the ways on, and with several --bookmark says which.\n\
        With -s b both repos are checked before either is changed.\n\n\
        A precheck asks whether the run has work at all: the working\n\
        copy at rest and the bookmark at its origin. A run with no\n\
        work prints `<label>: clean` and exits 0, <label>\n\
        being the repo's directory name. Every other run prints the\n\
        same line after the push, as a report only: the exit code\n\
        says whether the push completed, not what that line found.\n\n\
        With work found, the run acts without asking, the default\n\
        `squash-push.yes` sets. --ask turns the prompt on for one run\n\
        and -y/--yes turns it off. With the prompt on, a non-tty run\n\
        is an error rather than a hang, and declining is an error too."
    )]
    SquashPush(squash_push::SquashPushArgs),

    /// The config: print it as written, merged, or at its defaults, or check it
    Config(config_cmd::ConfigGroupArgs),

    /// Send bookmarks to origin from the commits they are on
    #[command(
        long_about = "Send bookmarks to origin from the commits they are on. Push\n\
        makes no commit and rewrites none, so what was in the repos when\n\
        it was asked for is what goes out, and neither repo need be clean.\n\n\
        Say what to send:\n\
        \x20 vc push feat-x             feat-x where it is\n\
        \x20 vc push -b rel=@-          rel put on @- first, made if new\n\
        \x20 vc push -r @-              each bookmark on @-\n\
        \x20 vc push feat-x a#wip       the agent-repo's wip, not its main\n\
        \x20 vc push --dry-run          list what could be sent, send nothing\n\n\
        A positional is a -b value, and -b takes a comma-separated list.\n\
        With -s b, the default in a workspace, a value is the work-repo's,\n\
        or the agent-repo's with `a#` (`w#` names the work-repo), and the\n\
        agent-repo sends its `main` when no value names it. With -s w,\n\
        -s a, or -s p the scope names the repo and no label is taken.\n\
        A cycle's bookmark takes the one on its opening, <name>.opening,\n\
        with it.\n\n\
        With no bookmark and no -r, push lists what could be sent and asks\n\
        once, --yes answering: every tracked bookmark ahead of origin, and\n\
        one never pushed at or below the working copy. The rest is listed,\n\
        not offered, and sent only when named.\n\n\
        Before anything is sent: each commit going out has a description\n\
        and no conflict, a push of both repos has each work commit's\n\
        `ochid:` name agent commits on origin or going out with it, and a\n\
        move that is not forward, behind or diverged, is asked about with\n\
        the commits it would drop, --yes answering. Without a terminal and\n\
        --yes a question is an error that sends nothing.\n\n\
        Rerunning is safe: a bookmark already where origin has it is up to\n\
        date and sends nothing."
    )]
    Push(push::PushArgs),

    /// Retired: `commit`, now `rung commit`, refused naming it
    #[command(hide = true)]
    Commit(check::RetiredArgs),

    /// Fold the working copies into the pair before it is pushed, with -s
    #[command(long_about = "\
        Continue a rung: fold the working copies into the pair\n\
        `rung commit`\n\
        made. A review's fix in the work @ folds into\n\
        the work commit, and the journal into the agent commit, each\n\
        keeping its change id, so both trailers stay right.\n\n\
        -s, `b` in a dual workspace and `p` elsewhere by default: `b` both\n\
        sides, `w` the work side, `a` the agent side, `p` a plain repo's @\n\
        into its @-.\n\n\
        A pending partner, made by `rung commit -s w`, has nothing to squash:\n\
        the journal already is the partner, which `rung commit -s a`\n\
        or a Land commits. A published partner keeps its journal in @ for\n\
        the next agent commit, since a squash would rewrite it. With\n\
        --title it takes the journal and the new text all the same.\n\n\
        A draft, a published commit jj counts mutable, a cycle's bookmark\n\
        pushed for a backup among them, is rewritten with a warning, the\n\
        next push of its bookmark forced, and one in jj's immutable(),\n\
        `main@origin` among them, is refused without --ignore-immutable,\n\
        as jj refuses it.\n\n\
        --title with --body rewrites the descriptions, keeping each\n\
        trailer. -R is optional and says where.")]
    Squash(squash::SquashArgs),

    /// Add sources to a target commit's parents, keeping its change, with -s
    #[command(long_about = "\
        Add the sources named to one target commit's parents, after the ones\n\
        it has, keeping the target's own change, description, and change id,\n\
        so its trailer stays right. The target's tree becomes the merge of\n\
        all its parents with its own change applied, `jj rebase -r <target>\n\
        -o <p1> ... -o <s1> ...`.\n\n\
        One target, empty or not, and N sources, each FROM a revset of one\n\
        or more commits, added oldest first: a bookmark, main, a change id,\n\
        an earlier merge, a root. A source already a parent is skipped, and\n\
        merging one at a time or all at once gives the same tree. `jj undo`\n\
        takes a merge back.\n\n\
        -s, `w` in a dual workspace and `p` elsewhere by default: `w` the\n\
        work repo or `p` a plain repo, the agent\n\
        repo never holding a merge. Refused: a source that is the target or\n\
        a descendant of it, a repo that has a conflict already, and a target in jj's immutable(), unless --ignore-immutable.\n\
        Reported: a conflicted result.")]
    Merge(merge::MergeArgs),

    /// List, make, move, rename, or delete a bookmark, a verb each (alias bookmarks)
    #[command(
        alias = "bookmarks",
        long_about = "\
        A bookmark's verbs, each a subcommand and each value a positional:\n\
        `list [PATTERN]` shows them, `create NAME [REV]` makes one, `move\n\
        NAME TARGET` points one at another commit, `rename OLD NEW` gives one\n\
        a new name, and `delete NAME` removes one. Each is local, and\n\
        `--push` on `rename` and `delete` reaches `origin` too.\n\n\
        -s is optional, `w` in either side of a dual workspace, the work\n\
        repo being where a cycle's bookmarks live, and `p` elsewhere, -R\n\
        naming the repo. `list` only reads, and defaults to `b`. A move or\n\
        rename in the agent repo takes --yes.",
        after_help = concat!(
            "See: ", env!("VC_X1_REFERENCE_BASE"), "/blob/HEAD/README.md#bookmark\n\
             Bookmarks in jj: https://docs.jj-vcs.dev/latest/bookmarks/")
    )]
    Bookmark(bookmark::BookmarkArgs),

    /// Run a cycle's stages: plan, ladder, status, close, squash, land, ff, and push
    #[command(long_about = concat!("\
        A cycle is one change, from its plan to its Land. It runs on a bookmark\n\
        of its own, so `main` moves only when the cycle lands.\n\n\
        \x20 vc cycle plan start --title \"feat: y\"   # then write the plan\n\
        \x20 vc cycle plan commit                    # the opening\n\
        \x20 vc rung next                            # then do the work\n\
        \x20 vc rung commit --body \"...\"             # one commit for each rung\n\
        \x20 vc cycle close main                     # the closing\n\
        \x20 vc cycle land main --push               # on `main`, published\n\n\
        Its files:\n\n\
        \x20 - TODO.md has its record, under `## In Progress`\n\
        \x20 - zTOC.md has its ladder, a line for each rung with its state\n\n\
        Beside the steps above:\n\n\
        \x20 - `status` says where the cycle stands, and what comes next\n\
        \x20 - `ladder` makes the ladder again from the rung headings\n\
        \x20 - `squash` makes the cycle one commit\n\
        \x20 - `push` pushes what is ready, a draft of the cycle or its Land\n\
        \x20 - `ff` moves a target forward, one step of `land`\n\n\
        A later step can be a flag of an earlier one, `cycle close main --land\n\
        --push`. The version is yours: only --ver changes it, by the config's\n\
        `[version] bump`."),
        after_help = concat!(
            "See: ", env!("VC_X1_REFERENCE_BASE"), "/blob/HEAD/README.md#cycle\n\
             Examples: ", env!("VC_X1_REFERENCE_BASE"), "/blob/HEAD/README.md#cycle-examples\n\
             Recipes: ", env!("VC_X1_REFERENCE_BASE"), "/blob/HEAD/AGENTS.md#recipes\n\
             The terms: ", env!("VC_X1_REFERENCE_BASE"), "/blob/HEAD/AGENTS.md#terminology"))]
    Cycle(cycle::CycleArgs),

    /// Run a rung's acts: start the next, leave it, commit it, describe it, link it, or fold a fix into it
    #[command(long_about = concat!("\
        A rung is one step of a cycle, one commit on its ladder, between the\n\
        opening and the closing. Its title is a `##### ` heading under\n\
        `#### Rungs` in TODO.md, the commit's title, and its subsection there\n\
        says what it changed.\n\n\
        Its acts, each a subcommand, in its order: `next` starts the next\n\
        rung, the first not done, marking it `(current)` in zTOC.md, with\n\
        --ver setting the version by the config's `[version] bump`,\n\
        `commit` makes its review commit, the rung kept `(current)`, and\n\
        `squash` folds each fix of the review into it. `describe` changes a\n\
        rung's text, and `link` links commits made already. The draft push,\n\
        `cycle push`, is the approval, and the next `rung next` marks it\n\
        `(done)`, so no commit's tree claims a rung not yet begun or not yet\n\
        approved. `stop` clears the marker, the edits left alone, or set aside\n\
        by --aside.\n\n\
        One rung, start to end:\n\n\
        \x20 vc rung next                 # start it, then do the work\n\
        \x20 vc rung commit --body \"...\"  # commit it for review\n\
        \x20 vc rung squash               # fold in a fix, as often as needed\n\
        \x20 vc cycle push                # approved: push the draft\n\
        \x20 vc rung next                 # it is done, and the next starts"),
        after_help = concat!(
            "See: ", env!("VC_X1_REFERENCE_BASE"), "/blob/HEAD/README.md#rung\n\
             Recipes: ", env!("VC_X1_REFERENCE_BASE"), "/blob/HEAD/AGENTS.md#recipes"))]
    Rung(cycle::rung::RungArgs),

    /// Work commits' trailers: `update RANGE` rewrites them to what is stamped today
    #[command(long_about = "\
        A range of work commits' trailers, its verbs each a subcommand:\n\
        `update RANGE` rewrites them to what is stamped today, the one verb\n\
        so far.")]
    Trailers(trailers::TrailersArgs),
}

/// Permanent sanity check for the `main`-bookmark tracking state
/// in both repos of the dual-repo workspace. Emits one line on
/// entry and one on exit of every command. If entry and exit
/// differ, the executing command is the culprit. If entry differs
/// from the previous command's exit, something *between*
/// invocations broke it. Originally added in 0.37.2 as a temporary
/// diagnostic. Promoted to permanent in 0.37.4 after the user
/// reported "happens more than once".
///
/// Emits at `log::debug!` (since 0.52.0-1): default runs stay
/// quiet, and the signal remains available under `-v` when
/// investigating.
///
/// Walks up from cwd to locate the workspace root (the directory
/// whose `.vc-config.toml` has a `work` key), then probes `<root>`
/// and the config-resolved bot dir. Same labeling whether the user
/// runs from the work root, from the bot dir, or from any subdir.
pub fn bm_track(phase: &str, command_name: &str) {
    let header = format!("bm-track {phase} vc {command_name}");
    let root = match common::find_workspace_root() {
        Some(r) => r,
        None => {
            log::debug!("{header}: no-workspace");
            return;
        }
    };
    // Diagnostics only: an unresolvable / single-repo workspace
    // just probes the work side.
    let mut repos: Vec<(std::path::PathBuf, String)> = vec![(root.clone(), "work".to_string())];
    if let Ok(Some(bot)) = common::bot_repo_path(&root) {
        let label = bot
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "agent".to_string());
        repos.push((bot, label));
    }
    let mut parts: Vec<String> = Vec::new();
    for (repo, label) in repos {
        if !repo.join(".jj").exists() {
            parts.push(format!("{label}(main)=no-jj"));
            continue;
        }
        match bm_track_one(&repo, "main", "origin") {
            Ok(true) => parts.push(format!("{label}(main)=tracked")),
            Ok(false) => parts.push(format!("{label}(main)=NOT_TRACKED")),
            Err(e) => parts.push(format!(
                "{label}(main)=err({})",
                e.lines().next().unwrap_or("")
            )),
        }
    }
    log::debug!("{header}: {}", parts.join(", "));
}

/// Query whether `bookmark` in `repo` is tracking `remote`.
/// Returns `Ok(true)` when a present, tracked remote ref exists
/// (synced or divergent, both count), `Ok(false)` when it doesn't
/// (not tracking, or the bookmark doesn't exist). The typed view
/// query (`jj::has_tracked_remote`) replaced the CLI-listing
/// parser family here.
fn bm_track_one(repo: &Path, bookmark: &str, remote: &str) -> Result<bool, String> {
    jj::has_tracked_remote(repo, bookmark, remote).map_err(|e| e.to_string())
}

/// Refuse a retired command name, `fixit` saying what replaced it.
fn retired(fixit: String) -> ExitCode {
    error!("{fixit}");
    ExitCode::FAILURE
}

/// The fix-it for the retired task command `old`, the project's own
/// task `cargo xtask <task>` now, `cx` the alias `cargo xtask
/// completions` suggests.
fn retired_task(old: &str, task: &str) -> String {
    format!("Retired `{VC} {old}`: use `cargo xtask {task}` or `cx {task}` instead")
}

/// The fix-it for the retired `commit`: `rung commit` does all it did, in
/// a cycle and without one.
fn retired_commit() -> String {
    format!(
        "Retired `{VC} commit`: use `{VC} rung commit` instead. In a cycle it commits the current \
         rung, and with no cycle it takes --title and --body, or asks in your editor. `{VC} rung \
         commit --help` has every form"
    )
}

/// What `-V` asks for, counted `n` times: the banner, or from `-VV`
/// on the full report, both on stdout.
fn print_version(n: u8) {
    if n == 1 {
        log::info!("{}", run_banner());
    } else {
        for line in version::report(banner()) {
            log::info!("{line}");
        }
    }
}

/// How many times `-V` was given, read with clap's errors ignored,
/// for a command line clap refused: the count at every level the
/// parse reached, since the flag is global.
fn version_asked<I, T>(args: I) -> u8
where
    I: IntoIterator<Item = T>,
    T: Into<std::ffi::OsString> + Clone,
{
    let Ok(m) = cli_with_banner()
        .ignore_errors(true)
        .try_get_matches_from(args)
    else {
        return 0;
    };
    let mut asked = 0;
    let mut at = Some(&m);
    while let Some(m) = at {
        if let Ok(Some(n)) = m.try_get_one::<u8>("version") {
            asked = asked.max(*n);
        }
        at = m.subcommand().map(|(_, sub)| sub);
    }
    asked
}

fn main() -> ExitCode {
    let code = run();
    config_renames::report();
    code
}

/// True when `cmd` is `config check`.
fn config_check(cmd: &Commands) -> bool {
    matches!(
        cmd,
        Commands::Config(config_cmd::ConfigGroupArgs {
            command: config_cmd::ConfigCommand::Check(_)
        })
    )
}

/// True when the user config is one [`min_version`] refuses.
fn user_config_refused() -> bool {
    config::config_path()
        .ok()
        .and_then(|path| {
            let map = config_md::load_file_all(&path).ok()?.map;
            min_version::check(&path, &map).err()
        })
        .is_some()
}

/// Parses the command line and runs the command it names.
fn run() -> ExitCode {
    // A shell's script names its function for the command's name, the
    // package's by default, so `vc`'s and `vc-dev`'s were one function
    // and the last one sourced answered for both.
    CompleteEnv::with_factory(|| cli_with_banner().name(logging::invoked_name()))
        .shells(Shells(&[
            &complete::bash::Bash,
            &Elvish,
            &Fish,
            &Powershell,
            &Zsh,
        ]))
        .complete();
    let matches = match cli_with_banner().try_get_matches() {
        Ok(m) => m,
        Err(e) => {
            // `-V` is a counted flag of ours, not clap's version
            // action, so clap's "requires a subcommand" refusal comes
            // before it: `repo -VV` was refused while `-VV` and
            // `sync -VV` answered. A refusal for a missing subcommand
            // asked with `-V` answers the version instead.
            let asked = version_asked(std::env::args_os());
            if e.kind() == clap::error::ErrorKind::MissingSubcommand && asked > 0 {
                logging::CliLogger::init(0, None);
                print_version(asked);
                return ExitCode::SUCCESS;
            }
            e.exit();
        }
    };
    let cli = match Cli::from_arg_matches(&matches) {
        Ok(cli) => cli,
        Err(e) => {
            e.exit();
        }
    };

    let log_path = cli.log.as_ref().map(|p| p.to_string_lossy().to_string());
    logging::CliLogger::init(cli.verbose, log_path.as_deref());

    // Version output rides along with every run so any captured
    // output says which version produced it. Stream by who asked:
    // `-V`/`-VV` are explicit requests, so they go to stdout where
    // a script capturing output collects them. Unasked-for
    // provenance goes to stderr, keeping stdout parseable for the
    // commands that emit data there. The `version` subcommand
    // prints the report itself, so it skips all of this. Uniform
    // `BANNER` (not the `vc-x1-<sub>` form clap's
    // `propagate_version` would print): the version is the
    // binary's regardless of which subcommand it routes to.
    //
    // `eprintln!` rather than the logger because `CliLogger` puts
    // info on stdout by level. The cost is that `--log` does not
    // capture the ambient banner.
    let version_cmd = matches!(cli.command, Some(Commands::Version));
    if !version_cmd {
        match cli.version {
            0 => {
                // Skip the ambient banner when no subcommand was
                // given: that path prints help, whose about line
                // opens with the same banner text, and the pair
                // read as a stuttered header (seen dogfooding the
                // argv0 banner, 2026-08-06).
                if !cli.no_banner && cli.command.is_some() {
                    eprintln!("{}", run_banner());
                }
            }
            n => print_version(n),
        }
    }

    let Some(cmd) = cli.command else {
        // No subcommand. If `-V` was set the banner or report has
        // already printed, so exit success. Otherwise mirror
        // clap's "a subcommand is required" error by printing
        // usage and exiting non-zero.
        if cli.version > 0 {
            return ExitCode::SUCCESS;
        }
        let mut cmd = cli_with_banner();
        let _ = cmd.print_help();
        return ExitCode::FAILURE;
    };

    // Answered before `Context::load`, which needs a workspace:
    // the versions that describe a run are exactly what you want
    // when the workspace is what's broken.
    if let Commands::Version = cmd {
        for line in version::report(banner()) {
            log::info!("{line}");
        }
        return ExitCode::SUCCESS;
    }

    // The run record every operation this process commits carries,
    // begun before any repo is opened, the program named as the
    // banner names it.
    jj::run::begin_run(banner());

    // The version gate: every subcommand, no exceptions beyond
    // `version`, which returned above. Not scoped to the write path,
    // because "read" in jj-lib means "writes nothing the caller
    // asked for": `load_at_head` merges divergent op heads, the
    // index self-heals by rewriting segments, and an `@`-relative
    // read snapshots the working copy.
    //
    // Nor scoped to a list of repo-touching commands. Such a list
    // enforces only its own completeness: a command that grows a
    // repo read later stays classified as safe, silently. `--help`
    // and shell completion need no exempting, having exited inside
    // clap and `CompleteEnv` before this point. See
    // notes/jj-version-policy.md.
    if !cli.allow_jj_mismatch
        && let Err(e) = version::gate()
    {
        error!("{e}");
        return ExitCode::FAILURE;
    }

    // Reads a directory listing, never a repo, and must answer in a
    // plain old repo too, so it runs after the gate and before
    // `Context::load`.
    if let Commands::Xtask(args) = &cmd {
        return args.run();
    }
    if let Commands::AgentFiles(args) = &cmd {
        return args.run();
    }

    let mut ctx = match context::Context::load() {
        Ok(c) => c,
        // The check is what reports a config that needs a later vc, so
        // it runs without the user config when that is the one.
        Err(e) if config_check(&cmd) && user_config_refused() => {
            log::debug!("config check: running without the user config: {e}");
            context::Context::new(config::UserConfig::default())
        }
        Err(e) => {
            error!("{e}");
            return ExitCode::FAILURE;
        }
    };

    match cmd {
        // Handled above, before `Context::load`.
        Commands::Version | Commands::AgentFiles(_) | Commands::Xtask(_) => ExitCode::SUCCESS,
        Commands::Chid(args) => args.dispatch(&mut ctx),
        Commands::Desc(args) => args.dispatch(&mut ctx),
        Commands::List(args) => args.dispatch(&mut ctx),
        Commands::Show(args) => args.dispatch(&mut ctx),
        Commands::Status(args) => args.dispatch(&mut ctx),
        Commands::Lookup(args) => args.dispatch(&mut ctx),
        Commands::BotSession(args) => args.dispatch(&mut ctx),
        Commands::Validate(_) => retired(retired_task("validate", "validate full")),
        Commands::Build(_) => retired(retired_task("build", "build")),
        Commands::BuildDev(_) => retired(retired_task("build-dev", "build")),
        Commands::Install(_) => retired(retired_task("install", "install")),
        Commands::InstallDev(_) => retired(retired_task("install-dev", "install")),
        Commands::Run(_) => retired(retired_task("run", "run")),
        Commands::RunDev(_) => retired(retired_task("run-dev", "run")),
        Commands::Check(args) => args.dispatch(&mut ctx),
        Commands::FixDesc(args) => args.dispatch(&mut ctx),
        Commands::FixTodo(args) => args.dispatch(&mut ctx),
        Commands::Clone(args) => args.dispatch(&mut ctx),
        Commands::Init(args) => args.dispatch(&mut ctx),
        Commands::Symlink(args) => args.dispatch(&mut ctx),
        Commands::Repo(args) => args.dispatch(&mut ctx),
        Commands::Sync(args) => args.dispatch(&mut ctx),
        Commands::SquashPush(args) => args.dispatch(&mut ctx),
        Commands::Config(args) => args.dispatch(&mut ctx),
        Commands::Push(args) => args.dispatch(&mut ctx),
        Commands::Commit(_) => retired(retired_commit()),
        Commands::Squash(args) => args.dispatch(&mut ctx),
        Commands::Merge(args) => args.dispatch(&mut ctx),
        Commands::Bookmark(args) => args.dispatch(&mut ctx),
        Commands::Cycle(args) => args.dispatch(&mut ctx),
        Commands::Rung(args) => args.dispatch(&mut ctx),
        Commands::Trailers(args) => args.dispatch(&mut ctx),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The commands a doc names, `vc <words>` in an inline code span
    /// or a line of a `bash`, `sh`, or unlabelled fence, each as its
    /// words: other fences, `text` and `toml` among them, show output
    /// or config, not commands to run.
    fn named_commands(doc: &str) -> Vec<Vec<String>> {
        commands_named_by(doc, &["vc ", "vc-dev "])
    }

    /// The commands of [`named_commands`] that start with one of
    /// `names`, each name with the space after it.
    fn commands_named_by(doc: &str, names: &[&str]) -> Vec<Vec<String>> {
        let mut found = Vec::new();
        let mut scan = |text: &str| {
            for prefix in names {
                let mut rest = text;
                while let Some(at) = rest.find(prefix) {
                    let before = rest[..at].chars().last();
                    let after = &rest[at + prefix.len()..];
                    rest = after;
                    if before.is_some_and(|c| c.is_alphanumeric() || c == '-' || c == '/') {
                        continue;
                    }
                    found.push(after.split_whitespace().map(String::from).collect());
                }
            }
        };
        // Prose is read a paragraph at a time, so a code span wrapped
        // across lines is whole.
        let spans = |para: &str, scan: &mut dyn FnMut(&str)| {
            for (i, span) in para.split('`').enumerate() {
                if i % 2 == 1 {
                    scan(span);
                }
            }
        };
        let mut fence: Option<bool> = None;
        let mut para = String::new();
        for line in doc.lines() {
            let trimmed = line.trim_start();
            if let Some(lang) = trimmed.strip_prefix("```") {
                spans(&para, &mut scan);
                para.clear();
                fence = match fence {
                    Some(_) => None,
                    None => Some(matches!(lang.trim(), "" | "bash" | "sh")),
                };
                continue;
            }
            match fence {
                Some(true) => scan(trimmed.split(" #").next().unwrap_or_default()), // OK: split yields at least one piece
                Some(false) => {}
                None if trimmed.is_empty() => {
                    spans(&para, &mut scan);
                    para.clear();
                }
                None => {
                    para.push_str(trimmed);
                    para.push(' ');
                }
            }
        }
        spans(&para, &mut scan);
        found
    }

    /// The words of `named` that make no listed command, walked down
    /// the command tree from `vc` until a flag, a placeholder, or a
    /// leaf's argument ends the command's words, a hidden subcommand, a
    /// retired name, counting as none. `None` when they name one.
    fn no_such_command(named: &[String]) -> Option<String> {
        let mut cmd = Cli::command();
        for (i, word) in named.iter().enumerate() {
            let is_word = word
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
                && !word.starts_with('-');
            if !is_word || cmd.get_subcommands().next().is_none() || word == "help" {
                return None;
            }
            let sub = cmd
                .get_subcommands()
                .find(|s| {
                    !s.is_hide_set()
                        && (s.get_name() == word || s.get_all_aliases().any(|a| a == word))
                })
                .cloned();
            match sub {
                Some(sub) => cmd = sub,
                None => return Some(format!("vc {}", named[..=i].join(" "))),
            }
        }
        None
    }

    /// Every command the docs name is one `vc -h` lists, so a
    /// rename or a retirement cannot leave a doc naming the old one,
    /// and none is given as `vc-x1`, the command's name before 0.87.22:
    /// the agent-files, `CONTRIBUTING.md`, and `README.md`.
    #[test]
    fn every_command_the_docs_name_is_one() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut docs = vec![
            root.join("AGENTS.md"),
            root.join("CONTRIBUTING.md"),
            root.join("README.md"),
        ];
        let mut data: Vec<_> = std::fs::read_dir(root.join("agent-data"))
            .expect("agent-data/")
            .map(|e| e.expect("an entry").path())
            .filter(|p| p.extension().is_some_and(|x| x == "md"))
            .collect();
        data.sort();
        docs.extend(data);
        let mut bad = Vec::new();
        let mut checked = 0;
        for doc in &docs {
            let text = std::fs::read_to_string(doc).expect("read a doc");
            for named in named_commands(&text) {
                checked += 1;
                if let Some(unknown) = no_such_command(&named) {
                    bad.push(format!("{}: {unknown}", doc.display()));
                }
            }
            // The name before 0.87.22, which runs nothing now.
            for old in commands_named_by(&text, &["vc-x1 ", "vc-x1-dev "]) {
                bad.push(format!("{}: vc-x1 {}", doc.display(), old.join(" ")));
            }
        }
        assert!(
            checked > 200,
            "{checked} commands named: the scan finds the docs' commands"
        );
        assert!(bad.is_empty(), "no such command:\n{}", bad.join("\n"));
    }

    /// The scan finds commands in code alone, and the walk accepts a
    /// command's words and refuses a misspelled or retired one.
    #[test]
    fn the_command_scan_reads_code_and_walks_the_tree() {
        let doc = "Run `vc cycle close main -s b` and the vc-x1 workspace, `vc rung\n\
                   commit -s b`, wrapped.\n\n\
                   ```bash\nvc rung next --ver 1 # starts\n```\n\
                   ```text\nerror: `vc build`\n```\n";
        let named = named_commands(doc);
        assert_eq!(named.len(), 3, "{named:?}");
        assert_eq!(named[1][..2], ["rung", "commit"], "a wrapped span is whole");
        assert_eq!(no_such_command(&named[0]), None);
        assert_eq!(no_such_command(&named[1]), None);
        assert_eq!(no_such_command(&named[2]), None);
        let words = |s: &str| s.split(' ').map(String::from).collect::<Vec<_>>();
        assert_eq!(
            no_such_command(&words("cycle clos main")),
            Some("vc cycle clos".into())
        );
        assert_eq!(
            no_such_command(&words("install --release")),
            Some("vc install".into())
        );
        assert_eq!(no_such_command(&words("cycle land <TARGET>")), None);
        assert_eq!(no_such_command(&words("-V")), None);
    }

    /// The task commands are retired: each, and each `-dev` form,
    /// still parses, hidden, with any arguments, for its refusal to
    /// name the project's `cargo xtask` task, and none is listed.
    #[test]
    fn the_task_commands_are_retired() {
        for (old, task, flags) in [
            ("validate", "validate", &["--fast"][..]),
            ("build", "build", &["--profile", "dev"][..]),
            ("build-dev", "build", &[][..]),
            ("install", "install", &["--profile", "dev", "-R", "x"][..]),
            ("install-dev", "install", &[][..]),
            ("run", "run", &["st", "-s", "b"][..]),
            ("run-dev", "run", &["--", "--help"][..]),
        ] {
            let mut args = vec!["vc", old];
            args.extend(flags);
            let parsed = Cli::try_parse_from(&args).expect("parses").command;
            let refused = matches!(
                parsed,
                Some(
                    Commands::Validate(_)
                        | Commands::Build(_)
                        | Commands::BuildDev(_)
                        | Commands::Install(_)
                        | Commands::InstallDev(_)
                        | Commands::Run(_)
                        | Commands::RunDev(_)
                )
            );
            assert!(refused, "{old}: {parsed:?}");
            assert_eq!(
                retired_task(old, task),
                format!("Retired `vc {old}`: use `cargo xtask {task}` or `cx {task}` instead")
            );
        }
        let help = Cli::command().render_help().to_string();
        for old in ["validate ", "build ", "install ", "run "] {
            assert!(
                !help.lines().any(|l| l.trim_start().starts_with(old)),
                "{old}is hidden: {help}"
            );
        }
    }

    /// `commit` is retired: any arguments it took still parse, so each is
    /// refused naming `rung commit`, and the help does not list it.
    #[test]
    fn commit_is_retired() {
        for more in [
            &[][..],
            &["-s", "b", "--title", "t", "--body", "b"],
            &["-s", "a", "--covers", "main..@-"],
            &["-r", "@-", "--no-move", "--help"],
        ] {
            let cli = Cli::try_parse_from([&["vc", "commit"], more].concat());
            let cli = cli.unwrap_or_else(|e| panic!("{more:?}: {e}"));
            assert!(matches!(cli.command, Some(Commands::Commit(_))), "{more:?}");
        }
        assert!(retired_commit().contains("use `vc rung commit` instead"));
        let help = Cli::command().render_help().to_string();
        let listed = help.lines().any(|l| l.trim_start().starts_with("commit "));
        assert!(!listed, "{help}");
    }

    /// Every command of the tree the binary parses with, by its
    /// words, `["cycle", "close"]`, the top level's empty.
    fn every_command() -> Vec<(Vec<String>, clap::Command)> {
        fn walk(
            path: Vec<String>,
            cmd: &clap::Command,
            out: &mut Vec<(Vec<String>, clap::Command)>,
        ) {
            for sub in cmd.get_subcommands() {
                let mut p = path.clone();
                p.push(sub.get_name().to_string());
                walk(p, sub, out);
            }
            out.push((path, cmd.clone()));
        }
        let mut out = Vec::new();
        walk(Vec::new(), &cli_with_banner(), &mut out);
        out
    }

    /// The help lists each command's options and subcommands by
    /// name: each has the one display order, so clap's name sort
    /// decides, `-V` after the `-h` clap adds.
    #[test]
    fn the_help_is_in_alphabetical_order() {
        for (path, cmd) in every_command() {
            for a in cmd.get_arguments().filter(|a| !a.is_positional()) {
                let want = if a.get_id() == "version" { 1000 } else { 0 };
                assert_eq!(a.get_display_order(), want, "{path:?} {}", a.get_id());
            }
            for sub in cmd.get_subcommands() {
                assert_eq!(sub.get_display_order(), 0, "{path:?} {}", sub.get_name());
            }
        }
        let help = cli_with_banner().render_help().to_string();
        let names: Vec<&str> = help
            .lines()
            .skip_while(|l| !l.starts_with("Commands:"))
            .skip(1)
            .take_while(|l| !l.is_empty())
            .filter(|l| l.starts_with("  ") && !l.starts_with("   "))
            .filter_map(|l| l.split_whitespace().next())
            .collect();
        let mut sorted = names[..names.len() - 1].to_vec();
        sorted.sort();
        assert_eq!(&names[..names.len() - 1], &sorted[..], "{help}");
        assert_eq!(names.last(), Some(&"help"), "{help}");
    }

    /// Each link that a help has into this repo is to a file that is
    /// here, and to a heading in it.
    #[test]
    fn a_helps_links_are_to_headings_that_are_there() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let (mut bad, mut seen) = (Vec::new(), 0);
        for (path, mut cmd) in every_command() {
            let help = cmd.render_long_help().to_string();
            for link in help
                .split_whitespace()
                .filter(|w| w.contains("/blob/HEAD/"))
            {
                seen += 1;
                let (_, to) = link.split_once("/blob/HEAD/").expect("filtered");
                let (file, anchor) = to.split_once('#').unwrap_or((to, ""));
                let text = std::fs::read_to_string(root.join(file)).unwrap_or_default();
                let found = text.lines().filter(|l| l.starts_with('#')).any(|l| {
                    let heading = l.trim_start_matches('#').trim();
                    crate::check::markdown::anchor_slug(heading) == anchor
                });
                if text.is_empty() || !(anchor.is_empty() || found) {
                    bad.push(format!("{path:?}: {link}"));
                }
            }
        }
        assert!(seen > 20, "only {seen} links are read");
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }

    /// A `--scope`'s help names its values, each with its short
    /// form, so clap's list, which repeats them without, is hidden.
    #[test]
    fn a_scopes_values_are_its_helps() {
        for (path, cmd) in every_command() {
            if let Some(a) = cmd.get_arguments().find(|a| a.get_id() == "scope") {
                assert!(a.is_hide_possible_values_set(), "{path:?}");
                let help = a.get_help().map(|h| h.to_string()).unwrap_or_default();
                assert!(help.contains('`'), "{path:?} names no scope: {help}");
            }
        }
    }

    /// An option that may be given more than once says so first,
    /// beside the column the eye reads, since clap's `<VALUE>` shows
    /// no `...` for it: "Repeatable", and "comma" in it where a value
    /// also splits at commas. A positional shows its `...`.
    #[test]
    fn a_repeatable_option_opens_by_saying_so() {
        let mut bad = Vec::new();
        for (path, cmd) in every_command() {
            if cmd.is_hide_set() {
                continue;
            }
            for a in cmd.get_arguments() {
                if a.is_positional()
                    || a.is_hide_set()
                    || !matches!(a.get_action(), clap::ArgAction::Append)
                {
                    continue;
                }
                let help = a.get_help().map(|h| h.to_string()).unwrap_or_default();
                let comma = a.get_value_delimiter() == Some(',');
                if !help.starts_with("Repeatable") || (comma && !help.contains("comma")) {
                    bad.push(format!("{path:?} {}: {help}", a.get_id()));
                }
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }

    /// `-V` and `-VV` answer under every command group, whose missing
    /// subcommand clap refuses before our counted flag is read.
    #[test]
    fn the_version_answers_under_a_command_group() {
        let mut bad = Vec::new();
        let mut groups = 0;
        for (path, cmd) in every_command() {
            if !cmd.is_subcommand_required_set() || cmd.is_hide_set() {
                continue;
            }
            groups += 1;
            for (flag, want) in [("-V", 1), ("-VV", 2), ("--version", 1)] {
                let mut argv = vec!["vc".to_string()];
                argv.extend(path.iter().cloned());
                argv.push(flag.to_string());
                let refused = cli_with_banner().try_get_matches_from(&argv);
                let kind = refused.as_ref().err().map(|e| e.kind());
                let asked = version_asked(&argv);
                if kind != Some(clap::error::ErrorKind::MissingSubcommand) || asked != want {
                    bad.push(format!("{argv:?}: {kind:?}, asked {asked}"));
                }
            }
        }
        assert!(groups > 5, "only {groups} command groups found");
        assert!(bad.is_empty(), "{}", bad.join("\n"));
        assert_eq!(version_asked(["vc", "repo"]), 0);
    }

    #[test]
    fn unknown_command() {
        let err = Cli::try_parse_from(["vc", "bogus"])
            .unwrap_err()
            .to_string();
        assert!(err.contains("bogus"));
    }
}
