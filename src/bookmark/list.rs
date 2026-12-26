//! `vc-x1 bookmark list [PATTERN]`: one line for each local bookmark,
//! saying the commit it is on, where it stands against `origin`, and
//! what it is to a cycle.
//!
//! - The standing is [`super::standing`]'s, which `push` acts by, so it
//!   says what a push would do. `origin` is as last fetched or pushed.
//! - The role is a cycle's two bookmarks, `cycle` and `opening`, those of
//!   the cycle in hand marked `current`, `aside`, the edits that `rung
//!   stop --aside` set aside, and `trunk`, the bookmark that `origin`'s
//!   main line is on, as jj's `trunk()` finds it.
//! - It only reads. So it takes both repos by default, where the verbs
//!   that write take the work repo, and a plain repo needs no `-R`.
//! - A bookmark on `origin` alone is counted, and `--all` lists it.

use std::path::PathBuf;
use std::sync::Arc;

use clap::Args;
use jj_lib::backend::CommitId;
use jj_lib::object_id::ObjectId;
use jj_lib::op_store::RefTarget;
use jj_lib::ref_name::RemoteName;
use jj_lib::repo::{ReadonlyRepo, Repo};
use jj_lib::str_util::{StringMatcher, StringPattern};
use jj_lib::workspace::Workspace;
use log::{debug, info};

use super::bookmark_repos;
use super::standing::{Standing, standing_in};
use crate::common::{self, Header};
use crate::context::Context;
use crate::cycle::{aside, marks};
use crate::options_flags::scope::{
    ALL_REPO_SCOPES, REPO_SCOPE_FORMS, RepoScope, SCOPE_DEFAULT, repo_scope_parser,
};
use crate::subcommand::SubcommandRunner;

type Outcome<T> = Result<T, Box<dyn std::error::Error>>;

/// What the verb's messages are named by.
const LABEL: &str = "bookmark list";

/// List bookmarks, their standing against `origin`, and their role.
#[derive(Args, Debug)]
pub struct ListArgs {
    /// List only the bookmarks of this name, or that match this glob,
    /// `feat-*` for one, quoted from the shell [default: all]
    #[arg(
        value_name = "PATTERN",
        add = clap_complete::engine::ArgValueCompleter::new(crate::complete::bookmark_names)
    )]
    pub pattern: Option<String>,

    /// List the bookmarks that are on `origin` alone too, each as
    /// NAME@origin
    #[arg(short = 'a', long)]
    pub all: bool,

    /// Where: a path in the workspace, its root or either repo, or a
    /// plain repo [default: the current directory]
    #[arg(short = 'R', long, value_name = "PATH")]
    pub repo: Option<PathBuf>,

    /// Which repos, `b` the default in a dual workspace
    #[arg(
        short = 's',
        long,
        value_name = "SCOPE",
        value_parser = repo_scope_parser(ALL_REPO_SCOPES),
        help = format!("Which repos: {REPO_SCOPE_FORMS} {SCOPE_DEFAULT}")
    )]
    pub scope: Option<RepoScope>,
}

/// Inputs to the `bookmark list` op, clap-free.
#[derive(Debug)]
pub struct ListParams {
    pub repos: Vec<PathBuf>,
    pub pattern: Option<String>,
    pub all: bool,
}

impl SubcommandRunner for ListArgs {
    type Params = ListParams;

    /// Resolve the scope to its repos, a plain repo's being the one that
    /// `-R`, or the current directory, is in.
    fn to_params(&self) -> Result<Self::Params, String> {
        let start = self.repo.as_deref();
        let scope = common::scope_or_default(self.scope.as_ref(), start, LABEL);
        let repos = match (&scope, start) {
            (RepoScope::Por, None) => {
                let cwd = std::env::current_dir().map_err(|e| e.to_string())?;
                let repo = crate::status::nearest_jj(&cwd).ok_or_else(|| {
                    format!(
                        "{LABEL}: '{}' is in no jj repo: -R names one",
                        cwd.display()
                    )
                })?;
                vec![repo]
            }
            _ => bookmark_repos(Some(&scope), start, LABEL, None)?,
        };
        Ok(ListParams {
            repos,
            pattern: self.pattern.clone(),
            all: self.all,
        })
    }

    /// Run the `bookmark list` op.
    fn run(_ctx: &mut Context, params: &Self::Params) -> Outcome<()> {
        list(params)
    }
}

/// One bookmark's line, a column each.
type Row = [String; 5];

/// The columns' names, in order.
const COLUMNS: [&str; 5] = ["NAME", "CHID", "STATE", "ROLE", "TITLE"];

/// List the bookmarks of each repo.
pub fn list(params: &ListParams) -> Outcome<()> {
    debug!("{LABEL}: enter {params:?}");
    let pattern = params.pattern.as_deref().unwrap_or("*"); // OK: no pattern lists all
    let names = StringPattern::glob(pattern)
        .map_err(|e| format!("{LABEL}: '{pattern}': {e}"))?
        .to_matcher();
    let header = Header::Label("===".to_string());
    common::for_each_repo(&params.repos, &header, |workspace, repo| {
        let (rows, alone) = rows(workspace, repo, &names, params.all)?;
        for line in lines(&rows) {
            info!("{line}");
        }
        if rows.is_empty() {
            info!(
                "no bookmark here{}",
                match &params.pattern {
                    Some(p) => format!(" matches '{p}'"),
                    None => String::new(),
                }
            );
        }
        if alone > 0 && !params.all {
            info!("{alone} more on origin alone, which --all lists");
        }
        Ok(())
    })
}

/// The line that names the columns and one for each of `rows`, each column
/// as wide as its widest value. Nothing for no rows.
fn lines(rows: &[Row]) -> Vec<String> {
    if rows.is_empty() {
        return Vec::new();
    }
    let names = COLUMNS.map(String::from);
    let all: Vec<&Row> = std::iter::once(&names).chain(rows).collect();
    let width = |i: usize| {
        let cells = all.iter().map(|r| r[i].chars().count());
        cells.max().unwrap_or(0) // OK: the names' row is always there
    };
    let widths = [0, 1, 2, 3, 4].map(width);
    all.iter()
        .map(|row| {
            let cells: Vec<String> = row
                .iter()
                .zip(widths)
                .map(|(cell, width)| format!("{cell:<width$}"))
                .collect();
            cells.join("  ").trim_end().to_string()
        })
        .collect()
}

/// The rows of the bookmarks that `names` matches, by name, and how many
/// more are on `origin` alone, which with `all` are rows too.
fn rows(
    workspace: &Workspace,
    repo: &Arc<ReadonlyRepo>,
    names: &StringMatcher,
    all: bool,
) -> Outcome<(Vec<Row>, usize)> {
    let roles = Roles::of(workspace, repo)?;
    let view = repo.view();
    let mut rows = Vec::new();
    for (name, target) in view.local_bookmarks() {
        let name = name.as_str();
        if !names.is_match(name) {
            continue;
        }
        let standing = match target.as_normal() {
            Some(id) => said(standing_in(workspace, repo, name, &id.hex())?),
            None => "conflicted".to_string(),
        };
        let role = roles.role(name);
        rows.push(row(repo, name.to_string(), target, standing, role)?);
    }
    let mut alone = 0;
    for (name, remote) in view.remote_bookmarks(RemoteName::new("origin")) {
        let is_here = view.get_local_bookmark(name).is_present();
        if is_here || remote.target.is_absent() || !names.is_match(name.as_str()) {
            continue;
        }
        alone += 1;
        if all {
            let shown = format!("{}@origin", name.as_str());
            let role = roles.role(name.as_str());
            rows.push(row(
                repo,
                shown,
                &remote.target,
                "origin only".to_string(),
                role,
            )?);
        }
    }
    Ok((rows, alone))
}

/// The row of a bookmark that is at `target`.
fn row(
    repo: &Arc<ReadonlyRepo>,
    name: String,
    target: &RefTarget,
    standing: String,
    role: String,
) -> Outcome<Row> {
    let (chid, title) = match target.as_normal() {
        Some(id) => {
            let commit = repo.store().get_commit(id)?;
            (
                common::format_chid(&commit),
                common::title_with_empty(repo, &commit)?,
            )
        }
        None => (String::new(), "(on several commits at once)".to_string()),
    };
    Ok([name, chid, standing, role, title])
}

/// The standing as its column has it.
fn said(standing: Standing) -> String {
    match standing {
        Standing::New => "new".to_string(),
        Standing::UpToDate => "synced".to_string(),
        Standing::Ahead(n) => format!("ahead {n}"),
        Standing::Behind(n) => format!("behind {n}"),
        Standing::Diverged(n) => format!("diverged {n}"),
    }
}

/// What the bookmarks of a repo are to its cycles.
struct Roles {
    /// The bookmark of each cycle whose two bookmarks are here.
    cycles: Vec<String>,
    /// The one of those that is the cycle in hand.
    current: Option<String>,
    trunk: Option<String>,
}

impl Roles {
    fn of(workspace: &Workspace, repo: &Arc<ReadonlyRepo>) -> Outcome<Self> {
        let path = workspace.workspace_root();
        Ok(Roles {
            cycles: marks::cbms(path)?,
            // OK: the work @ in several cycles is refused, and none is then
            // the one in hand
            current: marks::find(path, LABEL).unwrap_or_default(),
            trunk: trunk_name(workspace, repo)?,
        })
    }

    /// The role of the bookmark `name`, empty when it has none.
    fn role(&self, name: &str) -> String {
        if self.trunk.as_deref() == Some(name) {
            return "trunk".to_string();
        }
        for cbm in &self.cycles {
            let role = if name == cbm {
                "cycle"
            } else if name == marks::obm(cbm) {
                "opening"
            } else if aside::is_of(name, cbm) {
                "aside"
            } else {
                continue;
            };
            return match self.current.as_ref() == Some(cbm) {
                true => format!("current {role}"),
                false => role.to_string(),
            };
        }
        String::new()
    }
}

/// The name of the bookmark on `origin` that jj's `trunk()` finds. When
/// several are on that commit it is the one with a name jj looks for, and
/// `None` when there is none.
fn trunk_name(workspace: &Workspace, repo: &Arc<ReadonlyRepo>) -> Outcome<Option<String>> {
    let ids = common::revset_ids(workspace, repo, "trunk() ~ root()", Some(1))?;
    let Some(trunk) = ids.first() else {
        return Ok(None);
    };
    let on = |target: &RefTarget| target.as_normal().map(CommitId::hex) == Some(trunk.hex());
    let names: Vec<String> = repo
        .view()
        .remote_bookmarks(RemoteName::new("origin"))
        .filter(|(_, remote)| on(&remote.target))
        .map(|(name, _)| name.as_str().to_string())
        .collect();
    Ok(match names.as_slice() {
        [one] => Some(one.clone()),
        many => many
            .iter()
            .find(|n| ["main", "master", "trunk"].contains(&n.as_str()))
            .cloned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_helpers::{Fixture, chid, jj_ok};
    use std::path::Path;

    /// The rows of `repo`, less the change id and the title, and the count
    /// of those on `origin` alone.
    fn listed(repo: &Path, pattern: &str, all: bool) -> (Vec<[String; 3]>, usize) {
        let (workspace, at) = common::load_repo_now(repo).expect("a repo");
        let names = StringPattern::glob(pattern).expect("a glob").to_matcher();
        let (rows, alone) = rows(&workspace, &at, &names, all).expect("rows");
        let short = rows
            .into_iter()
            .map(|[name, _, origin, role, _]| [name, origin, role]);
        (short.collect(), alone)
    }

    fn commit(repo: &Path, name: &str) {
        std::fs::write(repo.join(name), "x\n").expect("write");
        jj_ok(repo, &["commit", "-m", &format!("feat: {name}")]);
    }

    /// Each standing is named, with the commits that a push adds or drops,
    /// and `trunk` is `origin`'s main line, ahead of it or not.
    #[test]
    fn each_standing_is_named() {
        let fx = Fixture::new("bm-list-standing");
        let w = fx.work.as_path();
        for name in ["ahead", "behind", "diverged", "same"] {
            jj_ok(w, &["new", "main"]);
            commit(w, &format!("{name}-1"));
            commit(w, &format!("{name}-2"));
            jj_ok(w, &["bookmark", "create", name, "-r", "@-"]);
            jj_ok(w, &["git", "push", "--bookmark", name]);
        }
        jj_ok(w, &["new", "ahead"]);
        commit(w, "ahead-3");
        commit(w, "ahead-4");
        jj_ok(w, &["bookmark", "set", "ahead", "-r", "@-"]);
        jj_ok(w, &["bookmark", "set", "behind", "-r", "behind-", "-B"]);
        jj_ok(w, &["new", "main"]);
        commit(w, "elsewhere");
        jj_ok(w, &["bookmark", "set", "diverged", "-r", "@-", "-B"]);
        jj_ok(w, &["bookmark", "create", "fresh", "-r", "@-"]);

        let row = |name: &str, origin: &str, role: &str| [name, origin, role].map(String::from);
        let want = vec![
            row("ahead", "ahead 2", ""),
            row("behind", "behind 1", ""),
            row("diverged", "diverged 2", ""),
            row("fresh", "new", ""),
            row("main", "synced", "trunk"),
            row("same", "synced", ""),
        ];
        assert_eq!(listed(w, "*", false), (want, 0));
        jj_ok(w, &["bookmark", "set", "main", "-r", "ahead"]);
        assert_eq!(
            listed(w, "main", false).0,
            [row("main", "ahead 4", "trunk")]
        );
    }

    /// A cycle's two bookmarks have their roles, the pair that holds the
    /// work `@` marked as the current one.
    #[test]
    fn a_cycles_bookmarks_have_their_roles() {
        let fx = Fixture::new("bm-list-roles");
        let w = fx.work.as_path();
        for name in ["one", "two"] {
            jj_ok(w, &["new", "main"]);
            commit(w, name);
            jj_ok(w, &["bookmark", "create", name, "-r", "@-"]);
            jj_ok(
                w,
                &["bookmark", "create", &format!("{name}.opening"), "-r", "@-"],
            );
        }
        jj_ok(w, &["bookmark", "create", "one.aside.feat-x", "-r", "@-"]);
        let (rows, _) = listed(w, "*", false);
        let roles: Vec<(&str, &str)> = rows.iter().map(|r| (&*r[0], &*r[2])).collect();
        assert_eq!(
            roles,
            [
                ("main", "trunk"),
                ("one", "cycle"),
                ("one.aside.feat-x", "aside"),
                ("one.opening", "opening"),
                ("two", "current cycle"),
                ("two.opening", "current opening"),
            ]
        );
    }

    /// A bookmark on `origin` alone is counted, and `all` lists it. A glob
    /// picks by name, for those too.
    #[test]
    fn origins_alone_are_counted_or_listed() {
        let fx = Fixture::new("bm-list-alone");
        let w = fx.work.as_path();
        commit(w, "a");
        for name in ["feat-a", "fix-a"] {
            jj_ok(w, &["bookmark", "create", name, "-r", "@-"]);
            jj_ok(w, &["git", "push", "--bookmark", name]);
            jj_ok(w, &["bookmark", "delete", name]);
        }
        let names = |rows: Vec<[String; 3]>| -> Vec<String> {
            rows.into_iter()
                .map(|[name, origin, _]| format!("{name} {origin}"))
                .collect()
        };
        let (rows, alone) = listed(w, "*", false);
        assert_eq!((names(rows), alone), (vec!["main synced".to_string()], 2));
        let (rows, _) = listed(w, "feat-*", true);
        assert_eq!(names(rows), ["feat-a@origin origin only"]);
        assert_eq!(listed(w, "nope", true), (vec![], 0));
    }

    /// A bookmark on several commits at once is listed as conflicted.
    #[test]
    fn a_conflicted_bookmark_is_listed() {
        let fx = Fixture::new("bm-list-conflict");
        let w = fx.work.as_path();
        commit(w, "a");
        jj_ok(w, &["bookmark", "create", "both", "-r", "@-"]);
        let op = jj_ok(w, &["op", "log", "--no-graph", "-n1", "-T", "id.short()"]);
        jj_ok(w, &["bookmark", "set", "both", "-r", "@"]);
        let set = ["bookmark", "set", "both", "-r", "main", "-B", "--at-op"];
        jj_ok(w, &[&set[..], &[op.trim()]].concat());
        let (rows, _) = listed(w, "both", false);
        assert_eq!(rows[0][1], "conflicted");
    }

    /// The example in the help is what the command prints.
    #[test]
    fn the_helps_example_is_the_output() {
        use clap::CommandFactory;
        let row = |cells: [&str; 5]| cells.map(String::from);
        let opening = "current opening";
        let printed = lines(&[
            row([
                "feat-x",
                "zpwlmtuxyzlr",
                "ahead 2",
                "current cycle",
                "feat: add x",
            ]),
            row([
                "feat-x.opening",
                "xostmlkwsoxm",
                "synced",
                opening,
                "feat: x (opening)",
            ]),
            row([
                "main",
                "orxropqwzuzx",
                "synced",
                "trunk",
                "feat: w (closing)",
            ]),
            row(["wip-y", "wxymzymrxwwt", "new", "", "wip: y, set aside"]),
        ]);
        let cli = crate::Cli::command();
        let noun = cli.find_subcommand("bookmark").expect("bookmark");
        let help = noun
            .find_subcommand("list")
            .and_then(|c| c.get_long_about());
        let help = help.expect("its help").to_string();
        assert!(help.contains(&printed.join("\n  ")), "{help}");
        assert!(help.lines().all(|l| l.chars().count() <= 80), "{help}");
    }

    /// The noun's help and each verb's end with where to read more.
    #[test]
    fn each_help_links_to_more() {
        use clap::CommandFactory;
        let cli = crate::Cli::command();
        let noun = cli.find_subcommand("bookmark").expect("bookmark");
        for cmd in std::iter::once(noun).chain(noun.get_subcommands()) {
            let end = cmd.get_after_help().map(|h| h.to_string());
            let end = end.unwrap_or_else(|| panic!("{}: no links", cmd.get_name()));
            for link in ["README.md#bookmark", "docs.jj-vcs.dev"] {
                assert!(end.contains(link), "{}: {end}", cmd.get_name());
            }
        }
    }

    /// `bookmarks` is taken for `bookmark`, whatever the verb.
    #[test]
    fn bookmarks_is_taken_for_bookmark() {
        use clap::Parser;
        for noun in ["bookmark", "bookmarks"] {
            let cli = crate::Cli::try_parse_from(["vc-x1", noun, "list", "feat-*"]);
            let command = cli.expect("a command").command;
            let Some(crate::Commands::Bookmark(args)) = command else {
                panic!("{noun}: expected Bookmark");
            };
            assert!(matches!(
                args.command,
                crate::bookmark::BookmarkCommand::List(_)
            ));
        }
    }

    /// The columns line up, and no line ends in a space.
    #[test]
    fn the_columns_line_up() {
        let row = |cells: [&str; 5]| cells.map(String::from);
        let rows = [
            row(["main", "abc", "synced", "trunk", "feat: a"]),
            row(["a-long-name", "def", "new", "", "feat: b"]),
        ];
        assert_eq!(
            lines(&rows),
            [
                "NAME         CHID  STATE   ROLE   TITLE",
                "main         abc   synced  trunk  feat: a",
                "a-long-name  def   new            feat: b",
            ]
        );
        assert!(lines(&[]).is_empty());
    }

    /// The whole command runs in both repos, and in a plain repo that `-R`
    /// names, and changes no commit.
    #[test]
    fn it_reads_both_repos_and_changes_nothing() {
        let fx = Fixture::new("bm-list-reads");
        let before = (chid(&fx.work, "main"), chid(&fx.bot, "main"));
        let args = ListArgs {
            pattern: None,
            all: false,
            repo: Some(fx.work.clone()),
            scope: None,
        };
        let params = args.to_params().expect("both repos");
        assert_eq!(params.repos.len(), 2);
        list(&params).expect("listed");
        assert_eq!(before, (chid(&fx.work, "main"), chid(&fx.bot, "main")));
    }
}
