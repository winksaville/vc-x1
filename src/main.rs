mod agent_files;
mod bookmark;
mod bot_session;
mod build_cmd;
mod check;
mod chid;
mod clone;
mod command_list;
mod commit;
mod common;
mod complete;
mod config;
mod config_cmd;
mod config_md;
mod config_schema;
mod context;
mod cycle;
mod deprecated;
mod desc;
mod desc_helpers;
mod file_set;
mod fix_desc;
mod fix_todo;
#[cfg(test)]
mod git_head;
mod init;
mod install_cmd;
mod jj;
mod land;
mod legacy_vc_config;
mod list;
mod logging;
mod lookup;
mod md_fence;
mod merge;
mod open;
mod options_flags;
mod pair;
mod push;
mod repo;
mod repo_utils;
mod run_cmd;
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
mod validate;
mod version;
mod xtask_cmd;

use std::path::Path;
use std::process::ExitCode;

use clap::{CommandFactory, FromArgMatches, Parser, Subcommand};
use clap_complete::CompleteEnv;
use clap_complete::env::{Elvish, Fish, Powershell, Shells, Zsh};
use log::error;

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
/// on a single line. Used as the top-level `about` so `vc-x1 -h`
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
    // the package name, printing `Usage: vc-x1` under vc-x1-dev.
    add_to_subs(Cli::command().bin_name(invoked_name()))
}

#[derive(Parser, Debug)]
#[command(
    about = top_about(),
    max_term_width = 80,
    after_help = concat!(
        "See: ", env!("VC_X1_REFERENCE_BASE"), "/blob/HEAD/README.md\n\
         A cycle, by example: ", env!("VC_X1_REFERENCE_BASE"), "/blob/HEAD/README.md#a-multi-step")
)]
pub struct Cli {
    /// Version detail on stdout: -V the banner, -VV the full
    /// report (as `vc-x1 version`). Counted like -v/-vv.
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

    /// Log file path (captures all levels)
    #[arg(long, global = true)]
    pub log: Option<std::path::PathBuf>,

    #[command(subcommand)]
    pub(crate) command: Option<Commands>,
}

#[derive(Subcommand, Debug)]
pub(crate) enum Commands {
    /// The agent-files set: its version, and a diff against a copy of it
    #[command(name = "agent-files")]
    AgentFiles(agent_files::AgentFilesArgs),

    /// A project's xtask/: copy it into a Rust workspace, or bring it up to date
    Xtask(xtask_cmd::XtaskArgs),

    /// Print vc-x1, jj-lib, and jj-data versions
    #[command(
        long_about = "Print every version that describes this run: vc-x1's own,\n\
        the jj-lib it links against, and what each repo's jj data\n\
        records about itself.\n\n\
        The jj-data lines are backend type names, not versions:\n\
        jj records no format version we can read."
    )]
    Version,

    /// Print the changeID for a revision
    Chid(chid::ChidArgs),

    /// Show full description of a commit
    Desc(desc::DescArgs),

    /// List commits in a jj repo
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
        `lookup [-s SCOPE] --line FILE:LINE`: SCOPE is the side the line\n\
        is on, `work` or `agent`, and FILE:LINE is the form editors,\n\
        compilers, and grep print. SCOPE is inferred from the file's path\n\
        when omitted, and with SCOPE given a path relative to that side's\n\
        repo root works from anywhere. A named SCOPE the path disagrees\n\
        with is an error. The line must exist in the file on disk. Every\n\
        argument is a flag: the old `[SCOPE] FILE:LINE` positionals are\n\
        refused, naming -s and --line."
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
        be replaced by [agent-session].items in the user config\n\
        (comma-separated list); CLI flags then adjust the resolved\n\
        set. Malformed lines (e.g. a live session's truncated last\n\
        line) warn to stderr and never fail the run.\n\n\
        Alternate views: --fields (field inventory per entry type),\n\
        --unknown (only unmodeled paths: how the format moved), and\n\
        --raw (pretty-printed source lines). --lines slices by source\n\
        JSONL line: the same unit in every view."
    )]
    BotSession(bot_session::BotSessionArgs),

    /// Rejected pre-0.80.0 name of `agent-session`: prints the fix-it
    /// and exits non-zero, for any flags.
    #[command(name = "bot-session", hide = true, disable_help_flag = true)]
    BotSessionOld {
        /// Swallowed so the fix-it shows for any invocation.
        #[arg(trailing_var_arg = true, allow_hyphen_values = true, num_args = 0..)]
        rest: Vec<String>,
    },

    /// Deprecated, now `cargo xtask validate`: run the configured validation commands
    #[command(
        hide = true,
        long_about = "Run the workspace's configured validation commands.\n\n\
        Deprecated at 0.85.25: the project's own task replaces it, `cargo xtask validate`\n\
        in a workspace with xtask, and a later release refuses it.\n\n\
        Reads `[validate] full` (or `fast` with --fast) from the work\n\
        side's config and runs each element as one command, in order,\n\
        from the work repo root, printing each before it runs. The\n\
        first failure stops the run, naming the command and its exit\n\
        status, and the subcommand exits non-zero. An empty or missing\n\
        table is an error, not a pass. See `vc-x1 config -s work` for the\n\
        table's shape."
    )]
    Validate(validate::ValidateArgs),

    /// Deprecated, now `cargo xtask build`: build the chosen profile, off the PATH
    #[command(
        hide = true,
        long_about = "Build the chosen profile, off the PATH.\n\n\
        Deprecated at 0.85.25: the project's own task replaces it, `cargo xtask build`\n\
        in a workspace with xtask, and a later release refuses it.\n\n\
        A profile is a `[profile.<NAME>]` table, chosen by --profile NAME,\n\
        else `[build] default-profile`, else release. Runs `[build] commands`\n\
        from the work repo root, here\n\
        `cargo build --profile {profile.cargo} --locked`, each\n\
        {profile.<property>} filled from the profile and a list-valued one,\n\
        such as {profile.flags}, filling a word per item, and checks it left\n\
        the profile's `bin`, the binary the config says the build leaves.\n\
        The commands see the commit `@-` and the state of the source code,\n\
        clean when `@` was empty and dirty when not, as XTASK_BUILD_COMMIT\n\
        and XTASK_BUILD_STATE, as validate's do, so vc-x1's\n\
        own banner carries the commit. Cargo decides what to rebuild, so a\n\
        build with nothing changed is quick. A build is run by `vc-x1 run`\n\
        and copied into the install directory by `vc-x1 install`, which run\n\
        this same build first.\n\n\
        Nothing is checked first: a release may be built from a cycle's\n\
        bookmark to try the release profile. The list runs as `validate`'s\n\
        does, each element one command, the first failure stopping the run.\n\
        --dry-run prints the list and runs nothing. See `vc-x1 config -s work`\n\
        for the keys.\n\n\
        --profile dev builds this workspace's dev profile, leaving\n\
        `target/debug/vc-x1`. After a validation it reuses the test build,\n\
        so it takes under a second. The old `build-dev` and `build --dev`\n\
        are refused, naming `build --profile dev`."
    )]
    Build(build_cmd::BuildArgs),

    /// Retired: `build-dev`, now `build --profile dev`, refused naming it
    #[command(hide = true)]
    BuildDev(build_cmd::BuildDevArgs),

    /// Deprecated, now `cargo xtask install`: build, then copy into the install directory
    #[command(
        hide = true,
        long_about = "Build the chosen profile if out of date, then copy it into the install\n\
        directory.\n\n\
        Deprecated at 0.85.25: the project's own task replaces it, `cargo xtask install`\n\
        in a workspace with xtask, and a later release refuses it.\n\n\
        The profile is --profile NAME, else `[build] default-profile`, else\n\
        release. It first runs `[build] commands`, exactly as `vc-x1 build`\n\
        does. Cargo rebuilds only what changed, so with nothing changed\n\
        the binary already tested is the one copied. The build leaves the\n\
        profile's `bin` (here `target/release/vc-x1` for release), and\n\
        `install` copies it into the one directory `[install] dir` names\n\
        (here `~/.cargo/bin`, `~` expanded), under the same file name with\n\
        the profile's `suffix` appended (here `vc-x1-dev` for dev), so the\n\
        profiles sit side by side on the PATH. A copy that would land on\n\
        another profile's destination is refused before the build.\n\
        It does not search $PATH. The copy goes to a temporary file renamed\n\
        into place, so a running copy of the old binary is undisturbed and a\n\
        failed copy leaves the old one. An `[install] commands` list, when\n\
        present, runs in place of the copy, each word's {profile.<property>}\n\
        and {install.dir} filled with the values resolved for the run,\n\
        --dir applied, so the list names every path it writes. This\n\
        workspace's list is the copy written out.\n\n\
        Before copying it reports what it is copying: the version and commit\n\
        the binary's -V shows, whether that commit is `main` and\n\
        `main@origin`, clean or dirty, and a version with a cycle's suffix.\n\
        A binary whose -V carries no commit is reported as unknown. The\n\
        report is for you to judge, and refuses nothing: which builds may be\n\
        installed is the release process's call, not the tool's. It refuses\n\
        only when the copy itself would be wrong: no binary at the profile's\n\
        `bin` after the build, a binary whose -V will not run, or a missing\n\
        install directory. --dry-run builds and reports, and copies nothing.\n\
        --dir DIR copies into DIR instead of `[install] dir` for this run, so\n\
        a test of install leaves the PATH alone, a relative DIR taken\n\
        against the current directory. A workspace with no `[install] dir`\n\
        and no --dir has nothing to install, and builds nothing.\n\n\
        The old `install-dev` and `install --dev` are refused, naming\n\
        `install --profile dev`."
    )]
    Install(install_cmd::InstallArgs),

    /// Retired: `install-dev`, now `install --profile dev`, refused naming it
    #[command(hide = true)]
    InstallDev(install_cmd::InstallDevArgs),

    /// Deprecated, now `cargo xtask run`: build the chosen profile, then run it
    #[command(
        hide = true,
        long_about = "Build the chosen profile, then run it with the given arguments.\n\n\
        Deprecated at 0.85.25: the project's own task replaces it, `cargo xtask run`\n\
        in a workspace with xtask, and a later release refuses it.\n\n\
        The profile is --profile NAME, given before the arguments, else\n\
        `[build] default-profile`, else release. It first runs\n\
        `[build] commands`, exactly as `vc-x1 build` does, then runs the\n\
        profile's `bin` (here `target/release/vc-x1` for release) in the\n\
        current directory, as `cargo run` builds before it runs, so what\n\
        runs is always the current code. The arguments go to the binary\n\
        untouched. One that starts with `-` comes after --, as with cargo\n\
        run, since vc-x1's own flags are read first: `vc-x1 run -- -V` is\n\
        the smoke check before install, and `vc-x1 run --profile dev -- -V`\n\
        the dev build's. The binary's exit code is vc-x1's.\n\n\
        Its -V is read first, and a version other than the manifest's is a\n\
        warning naming the profile's `bin`. --dry-run prints the build's list\n\
        and the command, and runs nothing. Completion of the arguments is\n\
        the binary's own, asked in clap's completion mode and never built.\n\n\
        The old `run-dev` and `run --dev` are refused, naming\n\
        `run --profile dev`."
    )]
    Run(run_cmd::RunArgs),

    /// Retired: `run-dev`, now `run --profile dev`, refused naming it
    #[command(hide = true)]
    RunDev(run_cmd::RunDevArgs),

    /// Check the workspace: its config, records, descriptions, and agent repo
    #[command(
        long_about = "Check the workspace, read-only, exiting non-zero on a finding.\n\n\
        `check config` its config files, `check anchors` a markdown file's\n\
        own links, `check todo` a todo file's numbering, `check desc` the\n\
        commit descriptions' trailers, and `check agent` that the agent\n\
        repo is published. They were `validate-config`, `validate-anchors`,\n\
        `validate-todo`, `validate-desc`, and `validate-agent` before\n\
        0.85.25, names that still run, deprecated, each warning with its\n\
        check, and a later release refuses."
    )]
    Check(check::CheckArgs),

    /// Deprecated: `validate-agent`, now `check agent`, run with a
    /// warning naming it
    #[command(name = "validate-agent", hide = true)]
    ValidateAgentDeprecated(check::agent::CheckAgentArgs),

    /// Retired: `validate-bot`, the pre-0.80.0 `validate-agent`, refused
    /// naming `check agent`
    #[command(name = "validate-bot", hide = true)]
    ValidateBotOld(check::RetiredArgs),

    /// Deprecated: `validate-desc`, now `check desc`, run with a
    /// warning naming it
    #[command(name = "validate-desc", hide = true)]
    ValidateDescDeprecated(check::desc::CheckDescArgs),

    /// Deprecated: `validate-config`, now `check config`, run with a
    /// warning naming it
    #[command(name = "validate-config", hide = true)]
    ValidateConfigDeprecated(check::config::CheckConfigArgs),

    /// Deprecated: `validate-anchors`, now `check anchors`, run with a
    /// warning naming it
    #[command(name = "validate-anchors", hide = true)]
    ValidateAnchorsDeprecated(check::anchors::CheckAnchorsArgs),

    /// Deprecated: `validate-todo`, now `check todo`, run with a
    /// warning naming it
    #[command(name = "validate-todo", hide = true)]
    ValidateTodoDeprecated(check::todo::CheckTodoArgs),

    /// Fix commit descriptions against the other repo (dry-run by default)
    #[command(long_about = "Fix commit descriptions against the other repo.\n\n\
        Default is dry-run; use --no-dry-run to write changes.\n\n\
        Output columns: STATUS  CHANGEID  TITLE  [DETAILS]\n\n\
        Status labels:\n  \
          ok    : ochid trailer is valid (no change)\n  \
          fix   : ochid has issues, shows proposed fix (dry-run)\n  \
          fixed : ochid was rewritten (--no-dry-run)\n  \
          add   : missing ochid, match found, shows proposed addition (dry-run)\n  \
          added : missing ochid was added (--no-dry-run)\n  \
          skip  : skipped (no ochid, no match, or max-fixes reached)\n  \
          err   : ID not found and no --fallback provided")]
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

    /// A workspace's repos as a whole: `delete` removes one from this machine
    Repo(repo::RepoArgs),

    /// Fetch and sync a set of repos to their remotes
    #[command(long_about = format!("Fetch and sync a set of repos to their remotes.\n\n\
        Repo set is resolved (in order):\n  \
          - `-R` / `--repo`     exact list (back-compat / arbitrary multi-repo)\n  \
          - `--scope=work|agent|work,agent` dual-repo roles via `.vc-config.toml`\n  \
          - neither             `.`, the one repo sync is run in\n\n\
        Safe by default: before it fetches, sync finds out what the\n\
        fetch would do. It asks the remote where its bookmarks are,\n\
        downloads the commits of those that moved without moving a\n\
        ref, and tells a fast-forward from a rewrite. Then:\n  \
          - remote has not moved   nothing to fetch\n  \
          - only fast-forwarded    fetch; local work is left untouched\n  \
          - would tangle           held back; sync says why, exits non-zero\n\
        A fetch would tangle local work when a bookmark that moved has\n\
        local commits of its own, or when the remote rewrote a\n\
        bookmark and the repo holds local work: uncommitted changes in\n\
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
        --force rebases a dirty one), the `.claude` session repo\n\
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
          - --quiet:        no output; exit code signals success", sync::UP_TO_DATE_MSG))]
    Sync(sync::SyncArgs),

    /// Squash SOURCE into TARGET, advance a bookmark, and push
    #[command(
        long_about = "Squash SOURCE into TARGET (defaults: SOURCE=@, TARGET=@-),\n\
        advance a bookmark, and push.\n\n\
        Captures a repo's trailing working-copy writes into the last\n\
        commit and publishes it. Built for the agent repo, the session\n\
        tail folded into the last agent commit after a session, so both\n\
        repos are clean: the change id folded into is kept, so the\n\
        `ochid:` naming it still resolves.\n\n\
        A push that would be forced, the target already on the\n\
        bookmark's remote or the remote not below it, asks before\n\
        anything changes, so a published commit is rewritten only by\n\
        choice. The --yes flag answers in advance, a configured\n\
        squash-push.yes never does, and without a tty and --yes it is\n\
        an error.\n\n\
        Zero-ceremony default: bare `vc-x1 squash-push` squashes\n\
        @ -> @- in `.` and pushes the bookmark of the line you are\n\
        on. With an empty `@` but work still to do, the squash is\n\
        skipped and the push still runs.\n\n\
        --bookmark defaults to the line's own bookmark, the nearest one\n\
        at or above the squash target, and there is no literal\n\
        default. On the agent repo that is `main`. On a work repo\n\
        running a cycle it is the topic bookmark, so a bare run\n\
        publishes the line you are working and never advances `main`.\n\
        Several candidates, or none, is an error asking you to name\n\
        one, since a wrong guess here publishes something. Every\n\
        argument is a flag: the old positional is refused, naming\n\
        --bookmark.\n\n\
        A precheck asks whether the run has work at all: the working\n\
        copy at rest, the bookmark at its origin, and the bookmark\n\
        already at the squash target. That third condition is there\n\
        because a bookmark behind its target has a commit to publish\n\
        even when it matches origin. A run with no work prints\n\
        `<label>: clean` and exits 0 having touched nothing, <label>\n\
        being the repo's directory name. Every other run prints the\n\
        same line after the push, as a report only: the exit code\n\
        says whether the push completed, not what that line found.\n\n\
        With work found, the run acts without asking, the default\n\
        `squash-push.yes` sets. --ask turns the prompt on for one run\n\
        and -y/--yes turns it off. With the prompt on, a non-tty run\n\
        is an error rather than a hang, and declining is an error too.\n\n\
        As `vc-x1 push`'s squash-push-bot stage it says nothing and\n\
        asks nothing, there being no one mid-push to read a line or\n\
        answer a prompt. The precheck's decision still applies, so a\n\
        stage with no work still does nothing."
    )]
    SquashPush(squash_push::SquashPushArgs),

    /// Print settable config keys and their defaults
    Config(config_cmd::ConfigArgs),

    /// Send bookmarks to origin from the commits they are on
    #[command(
        long_about = "Send bookmarks to origin from the commits they are on. Push\n\
        makes no commit and rewrites none, so what was in the repos when\n\
        it was asked for is what goes out, and neither repo need be clean.\n\n\
        Say what to send:\n\
        \x20 vc-x1 push feat-x             feat-x where it is\n\
        \x20 vc-x1 push -b rel=@-          rel put on @- first, made if new\n\
        \x20 vc-x1 push -r @-              each bookmark on @-\n\
        \x20 vc-x1 push feat-x a#wip       the agent-repo's wip, not its main\n\
        \x20 vc-x1 push --dry-run          list what could be sent, send nothing\n\n\
        A positional is a -b value, and -b takes a comma-separated list.\n\
        With -s b, the default in a workspace, a value is the work-repo's,\n\
        or the agent-repo's with `a#` (`w#` names the work-repo), and the\n\
        agent-repo sends its `main` when no value names it. With -s w,\n\
        -s a, or -s p the scope names the repo and no label is taken.\n\n\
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

    /// Commit the working copies as a rung's pair, with -s and a title and body
    #[command(long_about = "\
        Commit the working copies as a rung's pair, one commit per repo of a\n\
        dual workspace, each stamped with the other's change id, and with\n\
        --push publish it in the same invocation, as `vc-x1 push` would.\n\n\
        The diff and the description are reviewed before the commit, so the\n\
        push publishes what was reviewed. It stays on the machine unless\n\
        --push asks, for a look at it by `vc-x1 show -s b -r @-` before\n\
        `vc-x1 push`. --local says so outright.\n\n\
        -r REV is the commit the description is for: `@` by default,\n\
        committed as the working copy, else `@-` or any draft below it,\n\
        described in place with no new commit and its trailer stamped, so a\n\
        commit made by hand becomes a rung's. A draft below `@-` is kept\n\
        local, since push publishes `@-`. The old positional is refused,\n\
        naming -r.\n\n\
        A cycle's opening, rungs, closing, and Land are `vc-x1 cycle`'s, which\n\
        makes its commits by this command's code. --opening, --closing, and\n\
        --land are retired, each refused naming its stage.\n\n\
        -s, `b` in a dual workspace and `p` elsewhere by default: `b` makes\n\
        both commits now, `w` the work half with\n\
        the agent half left to push, `a` the agent repo alone, unpaired, with\n\
        no trailer, and `p` a plain repo with no trailer. -R is optional and\n\
        says where. Each --body is a paragraph, or @PATH to read one from\n\
        a file, and the body is wrapped at 75 columns.\n\n\
        With `[version] file` and `pattern` in the config, a work commit that\n\
        changes no line of the file starting with the pattern is refused, a\n\
        rung bumping the version, and --same-version commits it as it is.\n\n\
        -s a --covers REVSET makes the agent commit a cycle's rungs share:\n\
        one `ochid:` per work commit REVSET names, oldest first, the revset\n\
        taken as written, no base assumed, and each must name the agent @.")]
    Commit(commit::CommitArgs),

    /// Fold the working copies into the pair before it is pushed, with -s
    #[command(long_about = "\
        Continue a rung: fold the working copies into the pair `commit`\n\
        made. A review's fix in the work @ folds into\n\
        the work commit, and the journal into the agent commit, each\n\
        keeping its change id, so both trailers stay right.\n\n\
        -s, `b` in a dual workspace and `p` elsewhere by default: `b` both\n\
        sides, `w` the work side, `a` the agent side, `p` a plain repo's @\n\
        into its @-.\n\n\
        A pending partner, made by `commit -s w`, has nothing to squash:\n\
        the journal already is the partner, which `commit -s a --covers`\n\
        or a Land commits. A published partner keeps its journal in @ for\n\
        the next agent commit, since a squash would rewrite it.\n\n\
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
        One target, empty or not, and N sources, each --from a revset of one\n\
        or more commits, added oldest first: a bookmark, main, a change id,\n\
        an earlier merge, a root. A source already a parent is skipped, and\n\
        merging one at a time or all at once gives the same tree. `jj undo`\n\
        takes a merge back.\n\n\
        -s, `w` in a dual workspace and `p` elsewhere by default: `w` the\n\
        work repo or `p` a plain repo, the agent\n\
        repo never holding a merge. Refused: a source at or below the target\n\
        and a target in jj's immutable(), unless --ignore-immutable.\n\
        Reported: a conflicted result.")]
    Merge(merge::MergeArgs),

    /// Make, move, rename, or delete a bookmark, a verb per subcommand
    #[command(long_about = "\
        A bookmark's verbs, each a subcommand and each value a positional:\n\
        `create NAME [REV]` makes one, `move NAME TARGET` points one at\n\
        another commit, `rename OLD NEW` gives one a new name, and `delete\n\
        NAME` removes one. Each is local, and `--push` on `rename` and\n\
        `delete` reaches `origin` too.\n\n\
        -s is optional, `w` in either side of a dual workspace, the work\n\
        repo being where a cycle's bookmarks live, and `p` elsewhere, -R\n\
        naming the repo. A move or rename in the agent repo takes --yes.")]
    Bookmark(bookmark::BookmarkArgs),

    /// Retired: `move-bookmark`, now `bookmark move NAME TARGET`.
    #[command(name = "move-bookmark", hide = true, disable_help_flag = true)]
    MoveBookmarkOld {
        /// Swallowed so the fix-it shows for any invocation.
        #[arg(trailing_var_arg = true, allow_hyphen_values = true, num_args = 0..)]
        rest: Vec<String>,
    },

    /// Retired: `delete-bookmark`, now `bookmark delete NAME`.
    #[command(name = "delete-bookmark", hide = true, disable_help_flag = true)]
    DeleteBookmarkOld {
        /// Swallowed so the fix-it shows for any invocation.
        #[arg(trailing_var_arg = true, allow_hyphen_values = true, num_args = 0..)]
        rest: Vec<String>,
    },

    /// Retired: `open`, now `cycle plan`, refused naming it.
    #[command(name = "open", hide = true, disable_help_flag = true)]
    OpenOld {
        /// Swallowed so the fix-it shows for any invocation.
        #[arg(trailing_var_arg = true, allow_hyphen_values = true, num_args = 0..)]
        rest: Vec<String>,
    },

    /// Run a cycle's stages: plan, ladder, status, close, squash, land, ff, and push
    #[command(long_about = concat!("\
        A cycle is one change, run on a bookmark of its own from its plan\n\
        to its Land: an opening that commits the plan, the work in rungs,\n\
        each one commit, and a closing, the ladder of them landed on a\n\
        target, `main` by convention, or squashed to one commit first. Its\n\
        record is TODO.md's `## In Progress`, and its ladder, each rung\n\
        with its marker, is zTOC.md's.\n\n\
        Its stages, each a subcommand, beside `rung`'s acts: `plan start`\n\
        makes the bookmark and writes the record, `plan commit` commits the\n\
        plan, the opening, `rung next`, `rung commit`, and `rung squash` run\n\
        each work rung, `close` makes the closing, `squash`, or `close\n\
        --squash`, makes the cycle one commit instead, `land` lands it on a\n\
        target, `ff` fast-forwards a target to it and nothing else, and\n\
        `push` publishes what the cycle's state calls for. `ladder`\n\
        rewrites zTOC.md's ladder from the rung headings, and `status` says\n\
        where the cycle stands. A later stage chains as a flag, `cycle\n\
        close --land main --push`.\n\n\
        The version is the project's, and no stage writes it, `rung next\n\
        --ver` running the config's `[version] bump`. -R is optional and\n\
        says where, a workspace or a plain repo."),
        after_help = concat!(
            "See: ", env!("VC_X1_REFERENCE_BASE"), "/blob/HEAD/README.md#cycle\n\
             An example: ", env!("VC_X1_REFERENCE_BASE"), "/blob/HEAD/README.md#a-multi-step\n\
             The terms: ", env!("VC_X1_REFERENCE_BASE"), "/blob/HEAD/AGENTS.md#terminology"))]
    Cycle(cycle::CycleArgs),

    /// Run a rung's acts: start the next, leave it, commit it, or fold a fix into it
    #[command(long_about = concat!("\
        A rung is one step of a cycle, one commit on its ladder, between the\n\
        opening and the closing. Its title is a `##### ` heading under\n\
        `#### Rungs` in TODO.md, the commit's title, and its subsection there\n\
        says what it changed.\n\n\
        Its acts, each a subcommand, in its order: `next` starts the next\n\
        rung, the first not done, marking it `(current)` in zTOC.md, with\n\
        --ver setting the version by the config's `[version] bump`,\n\
        `commit` makes its review commit, the rung kept `(current)`, and\n\
        `squash` folds each fix of the review into it. The draft push,\n\
        `cycle push`, is the approval, and the next `rung next` marks it\n\
        `(done)`, so no commit's tree claims a rung not yet begun or not yet\n\
        approved. `stop` clears the marker, the edits left alone."),
        after_help = concat!(
            "See: ", env!("VC_X1_REFERENCE_BASE"), "/blob/HEAD/README.md#rung\n\
             An example: ", env!("VC_X1_REFERENCE_BASE"), "/blob/HEAD/README.md#a-multi-step"))]
    Rung(cycle::rung::RungArgs),

    /// Retired: `land`, now `cycle land`, refused naming it.
    #[command(name = "land", hide = true, disable_help_flag = true)]
    LandOld {
        /// Swallowed so the fix-it shows for any invocation.
        #[arg(trailing_var_arg = true, allow_hyphen_values = true, num_args = 0..)]
        rest: Vec<String>,
    },

    /// Work commits' trailers: `update RANGE` rewrites them to what is stamped today
    #[command(long_about = "\
        A range of work commits' trailers, its verbs each a subcommand:\n\
        `update RANGE` rewrites them to what is stamped today, the one verb\n\
        so far. `trailers --update RANGE` and `--range` are retired, refused\n\
        naming it.")]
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
    let header = format!("bm-track {phase} vc-x1 {command_name}");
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

fn main() -> ExitCode {
    run_cmd::forward_completion();
    CompleteEnv::with_factory(cli_with_banner)
        .shells(Shells(&[
            &complete::bash::Bash,
            &Elvish,
            &Fish,
            &Powershell,
            &Zsh,
        ]))
        .complete();
    let matches = cli_with_banner().get_matches();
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
            1 => log::info!("{}", run_banner()),
            _ => {
                for line in version::report(banner()) {
                    log::info!("{line}");
                }
            }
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
        Commands::BotSessionOld { .. } => {
            error!(
                "bot-session: pre-0.80.0 name. The agent side is `agent`, so the \
                 subcommand is `agent-session` (same flags)."
            );
            ExitCode::FAILURE
        }
        Commands::Validate(args) => {
            deprecated::warn_task("validate");
            args.dispatch(&mut ctx)
        }
        Commands::Build(args) => {
            deprecated::warn_task("build");
            args.dispatch(&mut ctx)
        }
        Commands::BuildDev(args) => args.dispatch(&mut ctx),
        Commands::Install(args) => {
            deprecated::warn_task("install");
            args.dispatch(&mut ctx)
        }
        Commands::InstallDev(args) => args.dispatch(&mut ctx),
        Commands::Run(args) => {
            deprecated::warn_task("run");
            run_cmd::dispatch(run_cmd::RunParams::try_from(&args))
        }
        Commands::RunDev(args) => run_cmd::dispatch(run_cmd::RunParams::try_from(&args)),
        Commands::Check(args) => args.dispatch(&mut ctx),
        Commands::ValidateBotOld(_) => retired(check::retired_name("validate-bot", "agent")),
        Commands::ValidateAgentDeprecated(args) => {
            check::deprecated_name("validate-agent", "agent");
            args.dispatch(&mut ctx)
        }
        Commands::ValidateDescDeprecated(args) => {
            check::deprecated_name("validate-desc", "desc");
            args.dispatch(&mut ctx)
        }
        Commands::ValidateConfigDeprecated(args) => {
            check::deprecated_name("validate-config", "config");
            args.dispatch(&mut ctx)
        }
        Commands::ValidateAnchorsDeprecated(args) => {
            check::deprecated_name("validate-anchors", "anchors");
            args.dispatch(&mut ctx)
        }
        Commands::ValidateTodoDeprecated(args) => {
            check::deprecated_name("validate-todo", "todo");
            args.dispatch(&mut ctx)
        }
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
        Commands::Commit(args) => args.dispatch(&mut ctx),
        Commands::Squash(args) => args.dispatch(&mut ctx),
        Commands::Merge(args) => args.dispatch(&mut ctx),
        Commands::Bookmark(args) => args.dispatch(&mut ctx),
        Commands::MoveBookmarkOld { .. } => {
            error!(
                "move-bookmark: retired, a bookmark's verbs being `vc-x1 bookmark`'s: `vc-x1 \
                 bookmark move NAME TARGET`, the name and the target positionals."
            );
            ExitCode::FAILURE
        }
        Commands::DeleteBookmarkOld { .. } => {
            error!(
                "delete-bookmark: retired, a bookmark's verbs being `vc-x1 bookmark`'s: `vc-x1 \
                 bookmark delete NAME`, the name a positional."
            );
            ExitCode::FAILURE
        }
        Commands::OpenOld { .. } => {
            error!(
                "open: retired, a cycle's acts being `vc-x1 cycle`'s: `vc-x1 cycle plan start \
                 \"<cycle title>\"` makes the bookmark and the record, and `--no-record` the \
                 bookmark alone."
            );
            ExitCode::FAILURE
        }
        Commands::Cycle(args) => args.dispatch(&mut ctx),
        Commands::Rung(args) => args.dispatch(&mut ctx),
        Commands::LandOld { .. } => {
            error!(
                "land: retired, a cycle's acts being `vc-x1 cycle`'s: `vc-x1 cycle land \
                 <BOOKMARK>` lands a closed cycle on the destination, `--bookmark` naming the \
                 cycle's when it is not the title's slug."
            );
            ExitCode::FAILURE
        }
        Commands::Trailers(args) => args.dispatch(&mut ctx),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `open` and `land` are retired: each still parses, hidden, with
    /// any arguments, for its refusal to name `cycle`'s stage.
    #[test]
    fn the_cycles_commands_are_retired() {
        let open = Cli::try_parse_from(["vc-x1", "open", "--title", "feat: x"]).expect("parses");
        assert!(matches!(open.command, Some(Commands::OpenOld { .. })));
        let land = Cli::try_parse_from(["vc-x1", "land", "-s", "b", "--onto", "main"]).expect("p");
        assert!(matches!(land.command, Some(Commands::LandOld { .. })));
    }

    /// `move-bookmark` and `delete-bookmark` are retired: each still
    /// parses, hidden, with any arguments, for its refusal to name
    /// `bookmark`'s verb.
    #[test]
    fn the_hyphenated_bookmark_commands_are_retired() {
        let mv =
            Cli::try_parse_from(["vc-x1", "move-bookmark", "--bookmark", "b", "--target", "@"])
                .expect("parses");
        assert!(matches!(mv.command, Some(Commands::MoveBookmarkOld { .. })));
        let del = Cli::try_parse_from(["vc-x1", "delete-bookmark", "--bookmark", "b", "-s", "w"])
            .expect("parses");
        assert!(matches!(
            del.command,
            Some(Commands::DeleteBookmarkOld { .. })
        ));
    }

    #[test]
    fn unknown_command() {
        let err = Cli::try_parse_from(["vc-x1", "bogus"])
            .unwrap_err()
            .to_string();
        assert!(err.contains("bogus"));
    }
}
