//! `vc-x1 repo rename`: give a workspace a new name, its remote
//! included.
//!
//! - The workspace is found as `repo delete` finds it, by
//!   [`delete::survey`], a dual workspace alone, `-s b` its one scope
//!   ([`refuse_scope`](super::refuse_scope)).
//! - The side is said by CURRENT: the workspace's root renames the
//!   workspace, its agent following, and the agent directory the agent
//!   side alone.
//! - NEW is the local name, a directory's, and the remote's name is
//!   derived from it unless `--remote` names it: the same name for the
//!   work repo, and for the agent repo a dot-led directory a suffix on
//!   the work directory's name, any other the whole name.
//! - NEW left off, with `--remote`, keeps the directory and renames the
//!   remote alone, the symlink untouched.
//! - The names a workspace rename is not given follow the base, the
//!   work directory's name: the work remote, the agent remote, and an
//!   agent directory outside the work-repo, each the base or the base
//!   plus a suffix, become NEW plus the same suffix. A name that is
//!   neither is its own, kept and listed. The symlink is made for the
//!   new root.
//! - Everything that would stop it is found before anything changes,
//!   and the plan is printed first, `--dry-run` stopping there.

use std::path::{Path, PathBuf};

use clap::{Args, ValueHint};
use log::{debug, info};

use super::delete::{self, Link, Origin, Survey};
use crate::context::Context;
use crate::options_flags::dry_run::DryRunFlag;
use crate::options_flags::scope::{RepoScope, repo_scope_parser};
use crate::subcommand::SubcommandRunner;

/// Give a workspace a new name.
#[derive(Args, Debug)]
pub struct RenameArgs {
    /// What is renamed: the workspace's root, `.` the one the current
    /// directory is, or its agent directory, the agent side alone
    #[arg(value_name = "CURRENT", value_hint = ValueHint::DirPath)]
    pub current: PathBuf,

    /// The new local name, one directory name: the workspace's, or the
    /// agent directory's. The remote's name is derived from it. Left off
    /// with `--remote`, the directory is kept and the remote renamed alone
    #[arg(value_name = "NEW", required_unless_present = "remote")]
    pub to: Option<String>,

    /// The remote's new name, when it is not the one NEW gives: the
    /// work repo's GitHub or bare repo name, or the agent repo's. Without
    /// NEW, the remote is renamed alone
    #[arg(long, value_name = "NAME")]
    pub remote: Option<String>,

    /// Rename without asking, for a run with no terminal
    #[arg(long)]
    pub yes: bool,

    /// Commit the config edits and keep them on this machine, rather
    /// than pushing them
    #[arg(long)]
    pub local: bool,

    /// Hidden, `b` the one scope a repo command has: `-s b` is taken,
    /// and `w`, `a`, and `p` are refused with the reason
    /// ([`refuse_scope`](super::refuse_scope)).
    #[arg(
        short = 's',
        long,
        value_name = "SCOPE",
        hide = true,
        value_parser = repo_scope_parser(&["both", "work", "agent", "por"]),
    )]
    pub scope: Option<RepoScope>,

    /// Print what it would rename, and rename nothing
    #[command(flatten)]
    pub dry_run: DryRunFlag,
}

/// Inputs to the rename op, flat, owned, clap-free.
#[derive(Debug)]
pub struct RenameParams {
    pub path: Option<PathBuf>,
    /// NEW, `None` with `--remote` alone, the directory kept.
    pub to: Option<String>,
    /// `--remote`: the remote's new name, derived from `to` when `None`.
    pub remote: Option<String>,
    pub yes: bool,
    /// Commit the edits and do not push them.
    pub local: bool,
    pub dry_run: bool,
}

impl From<&RenameArgs> for RenameParams {
    fn from(a: &RenameArgs) -> Self {
        RenameParams {
            path: Some(a.current.clone()),
            to: a.to.clone(),
            remote: a.remote.clone(),
            yes: a.yes,
            local: a.local,
            dry_run: a.dry_run.value,
        }
    }
}

impl SubcommandRunner for RenameArgs {
    type Params = RenameParams;

    /// Refuse any `-s` but `b`, the side said by CURRENT, then convert.
    fn to_params(&self) -> Result<Self::Params, String> {
        super::refuse_scope("rename", self.scope.as_ref())?;
        Ok(RenameParams::from(self))
    }

    /// Run the `rename` op.
    fn run(ctx: &mut Context, params: &Self::Params) -> Result<(), Box<dyn std::error::Error>> {
        debug!("repo rename: enter {params:?}");
        let cwd = std::env::current_dir()?;
        let projects = crate::symlink::default_symlink_dir()?;
        rename(ctx, params, &cwd, &projects, &Gh)
    }
}

/// What becomes of one repo's remote.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Remote {
    /// No `origin`: nothing on a remote to rename.
    None,
    /// A bare repo on this machine, moved to its new path.
    LocalBare { from: PathBuf, to: PathBuf },
    /// A GitHub repo, renamed there, `owner/name` each, `done` when
    /// GitHub has it under the new name already, as a stopped run
    /// leaves it.
    GitHub {
        from: String,
        to: String,
        done: bool,
    },
    /// The name is kept, not being the old one's.
    Kept,
}

/// One repo of the workspace, before and after.
#[derive(Debug, Clone)]
pub struct RepoPlan {
    /// `work` or the agent-repo's directory name.
    pub label: String,
    /// `origin`'s URL before and after, `None` with no `origin`.
    pub url_from: Option<String>,
    pub url_to: Option<String>,
    pub remote: Remote,
    /// The repo's directory and, when it is outside the work-repo and
    /// renamed, where it goes.
    pub dir: PathBuf,
    pub dir_to: Option<PathBuf>,
}

/// One edit to a config: in the `.vc-config.md` of `dir`, the key
/// `table.key` from one quoted value to another.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigEdit {
    pub dir: PathBuf,
    pub key: String,
    pub from: String,
    pub to: String,
}

/// Everything `rename` found and decided, before it changes anything.
#[derive(Debug, Clone)]
pub struct Plan {
    /// The agent side alone, not the workspace, as CURRENT says.
    pub agent: bool,
    pub root: PathBuf,
    pub root_to: PathBuf,
    /// The work-repo first, then the agent-repo.
    pub repos: Vec<RepoPlan>,
    pub link: Link,
    /// The symlink's path once renamed, `None` when it is left as it
    /// is.
    pub link_to: Option<PathBuf>,
    /// Where the agent-repo is once renamed.
    pub agent_to: Option<PathBuf>,
    pub configs: Vec<ConfigEdit>,
    /// Former URLs appended to the work config, the key and the URL in
    /// the `orepo:` form an older commit names the repo by.
    pub formers: Vec<(String, String)>,
    /// Lines of a `.gitignore` changed whole: the file, the line, and
    /// what it becomes.
    pub ignores: Vec<(PathBuf, String, String)>,
    /// What keeps the old name, said and not changed.
    pub kept: Vec<String>,
    /// The edits' commit: `None` for no commit, `Some(push)` for one,
    /// pushed when `push`.
    pub commit: Option<bool>,
    /// Each a reason nothing is renamed.
    pub refusals: Vec<String>,
}

/// What rename asks of GitHub, so a test can answer in its place.
pub trait Forge {
    /// The `owner/name` the repo `slug` is now, GitHub following a
    /// rename's redirect, or `None` when there is no such repo.
    fn resolve(&self, slug: &str) -> Result<Option<String>, Box<dyn std::error::Error>>;
    /// Rename the repo `slug` to `name`, its owner kept.
    fn rename(&self, slug: &str, name: &str) -> Result<(), Box<dyn std::error::Error>>;
}

/// GitHub by `gh`, register entry 3.
pub struct Gh;

impl Forge for Gh {
    fn resolve(&self, slug: &str) -> Result<Option<String>, Box<dyn std::error::Error>> {
        let args = [
            "repo",
            "view",
            slug,
            "--json",
            "nameWithOwner",
            "-q",
            ".nameWithOwner",
        ];
        match crate::init::gh(&args, Path::new(".")) {
            Ok(name) => Ok(Some(name)),
            Err(e) if e.to_string().contains("Could not resolve") => Ok(None),
            Err(e) => Err(e),
        }
    }

    fn rename(&self, slug: &str, name: &str) -> Result<(), Box<dyn std::error::Error>> {
        crate::init::gh(
            &["repo", "rename", name, "--repo", slug, "--yes"],
            Path::new("."),
        )?;
        Ok(())
    }
}

/// Ask GitHub about each GitHub remote the plan renames: one already
/// under its new name, as a stopped run leaves it, is marked done, a
/// new name another repo holds is refused, or a redirect to another
/// repo, as is an old name GitHub does not know. A new name that is a
/// redirect to the repo itself, left by renaming it from that name, is
/// free. GitHub's names are compared without case, as it
/// compares them.
fn check_github(plan: &mut Plan, forge: &dyn Forge) -> Result<(), Box<dyn std::error::Error>> {
    let same = |a: &str, b: &str| a.eq_ignore_ascii_case(b);
    for p in &mut plan.repos {
        let Remote::GitHub { from, to, done } = &mut p.remote else {
            continue;
        };
        match forge.resolve(from)? {
            Some(now) if same(&now, to) => *done = true,
            Some(now) if same(&now, from) => match forge.resolve(to)? {
                None => {}
                // The new name answers as this repo: a redirect GitHub
                // kept when the repo was renamed from it, so the name is
                // free and the rename takes it back.
                Some(other) if same(&other, from) => {}
                Some(other) if same(&other, to) => plan.refusals.push(format!(
                    "{}'s new GitHub name {to} is taken, by {other}",
                    p.label
                )),
                Some(other) => plan.refusals.push(format!(
                    "{}'s new GitHub name {to} is a redirect to {other}, left when it was renamed, \
                     and taking it would break {other}'s old links",
                    p.label
                )),
            },
            Some(now) => plan.refusals.push(format!(
                "{}'s GitHub repo {from} is {now} now, renamed outside this command: set the \
                 origin to it first",
                p.label
            )),
            None => match forge.resolve(to)? {
                Some(_) => *done = true,
                None => plan.refusals.push(format!(
                    "{}'s GitHub repo {from} is not found, nor {to}",
                    p.label
                )),
            },
        }
    }
    Ok(())
}

/// Why `name` cannot be a directory name, or `None` when it can.
pub fn dir_name_problem(name: &str) -> Option<String> {
    if name.is_empty() {
        return Some("the new name is empty".to_string());
    }
    if name == "." || name == ".." {
        return Some(format!("'{name}' names no directory of its own"));
    }
    if name.contains('/') || name.contains('\0') {
        return Some(format!(
            "'{name}' is more than one directory name: `repo move` changes where a workspace is"
        ));
    }
    if name.starts_with('-') {
        return Some(format!(
            "'{name}' begins with '-', which reads as an option"
        ));
    }
    None
}

/// Why GitHub would not take `name` as it is, or `None` when it
/// would: GitHub keeps ASCII letters, digits, `.`, `-`, and `_`,
/// replaces any other character with `-`, and drops a trailing `.git`,
/// so the URL written after a rename would name a repo that is not
/// there.
pub fn github_name_problem(name: &str) -> Option<String> {
    if name.len() > 100 {
        return Some(format!(
            "'{name}' is {} characters, past GitHub's 100",
            name.len()
        ));
    }
    if let Some(c) = name
        .chars()
        .find(|c| !(c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_')))
    {
        let made: String = name
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_') {
                    c
                } else {
                    '-'
                }
            })
            .collect();
        return Some(format!(
            "'{name}' holds '{c}', which GitHub would change, making the repo '{made}'"
        ));
    }
    if name.ends_with(".git") {
        return Some(format!(
            "'{name}' ends with '.git', which GitHub drops, making the repo '{}'",
            name.trim_end_matches(".git")
        ));
    }
    None
}

/// `path` with its last component replaced by `name`.
fn sibling(path: &Path, name: &str) -> PathBuf {
    match path.parent() {
        Some(p) => p.join(name),
        None => PathBuf::from(name),
    }
}

/// A path's last component as text, empty when it has none.
fn last_name(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default() // OK: a root path has no name, compared as empty
}

/// The new name for `old` when it is `base` plus a suffix, as
/// `ws.agent-session` is `ws` plus `.agent-session`: `new` plus that
/// suffix, or `None` when `old` is not `base` plus a suffix.
fn renamed_with_suffix(old: &str, base: &str, new: &str) -> Option<String> {
    let suffix = old.strip_prefix(base)?;
    if suffix.is_empty() {
        return None;
    }
    Some(format!("{new}{suffix}"))
}

/// The new name for `old` when it follows the base, `base` itself or
/// `base` plus a suffix: `new` plus the same suffix, or `None` when
/// `old` is neither, a name of its own that a rename keeps.
fn follow_base(old: &str, base: &str, new: &str) -> Option<String> {
    if old == base {
        Some(new.to_string())
    } else {
        renamed_with_suffix(old, base, new)
    }
}

/// `value`, a path as a config writes it, with its last component
/// `to` when that component is `from`, or `None` when it is not.
fn path_value_renamed(value: &str, from: &str, to: &str) -> Option<String> {
    let trimmed = value.trim_end_matches('/');
    let cut = trimmed.rfind('/').map_or(0, |i| i + 1);
    (&trimmed[cut..] == from).then(|| format!("{}{to}", &trimmed[..cut]))
}

/// One repo's remote as planned.
struct RemotePlan {
    url_from: Option<String>,
    url_to: Option<String>,
    remote: Remote,
}

/// Plan one repo's remote: its URL before and after,
/// and what becomes of the repo on the remote, a refusal pushed for an
/// `origin` rename cannot handle.
fn plan_remote(
    repo: &delete::Repo,
    name_to: Option<&str>,
    refusals: &mut Vec<String>,
) -> Result<RemotePlan, Box<dyn std::error::Error>> {
    let url = crate::jj::remote_url(&repo.path, "origin")?;
    let Some(url) = url else {
        return Ok(RemotePlan {
            url_from: None,
            url_to: None,
            remote: Remote::None,
        });
    };
    let Some(name_to) = name_to else {
        return Ok(RemotePlan {
            url_from: Some(url.clone()),
            url_to: Some(url),
            remote: Remote::Kept,
        });
    };
    let url_to = crate::url::agent_url(&url, name_to);
    let remote = match &repo.origin {
        Origin::None => Remote::None,
        Origin::Local(from) => {
            let to =
                delete::local_path(&url_to, &repo.path).unwrap_or_else(|| sibling(from, name_to)); // OK: a local origin's new URL is a path too
            Remote::LocalBare {
                from: from.clone(),
                to: crate::common::normalize_path(&to),
            }
        }
        Origin::Url(u) if crate::init::is_github_url(u) => Remote::GitHub {
            from: crate::init::github_slug_from_url(u)?,
            to: crate::init::github_slug_from_url(&url_to)?,
            done: false,
        },
        Origin::Url(u) => {
            refusals.push(format!(
                "{}'s origin {u} is neither GitHub nor a bare repo on this machine, which rename \
                 cannot rename",
                repo.label
            ));
            Remote::Kept
        }
        Origin::NotBare(p) => {
            refusals.push(format!(
                "{}'s origin {} is not a bare repo, which rename does not move",
                repo.label,
                p.display()
            ));
            Remote::Kept
        }
        Origin::Gone(p) => {
            refusals.push(format!(
                "{}'s origin {} is gone: set the origin, or remove it, first",
                repo.label,
                p.display()
            ));
            Remote::Kept
        }
    };
    Ok(RemotePlan {
        url_from: Some(url),
        url_to: Some(url_to),
        remote,
    })
}

/// The former URL each repo whose origin the plan changes leaves, in the
/// `orepo:` form older commits name it by, keyed by its side, and none
/// the config records already.
fn formers_left(plan: &Plan) -> Result<Vec<(String, String)>, Box<dyn std::error::Error>> {
    let mut out = Vec::new();
    for p in &plan.repos {
        let (Some(from), Some(to)) = (&p.url_from, &p.url_to) else {
            continue;
        };
        if from == to {
            continue;
        }
        let agent = p.dir != plan.root;
        let Some(url) = crate::url::link_repo_url(from, &p.dir) else {
            continue;
        };
        if crate::common::configured_formers(&plan.root, agent)?.contains(&url) {
            continue;
        }
        out.push((crate::common::former_key(agent).to_string(), url));
    }
    Ok(out)
}

/// Find the workspace and plan its rename, changing nothing.
pub fn plan(
    params: &RenameParams,
    cwd: &Path,
    projects: &Path,
    forge: &dyn Forge,
) -> Result<Plan, Box<dyn std::error::Error>> {
    if let Some(name) = &params.remote
        && let Some(problem) = dir_name_problem(name)
    {
        return Err(format!("repo rename --remote: {problem}").into());
    }
    let agent = agent_path_to_root(params.path.as_deref(), cwd).is_some();
    let mut plan = if agent {
        plan_agent(params, cwd, projects)?
    } else {
        plan_whole(params, cwd, projects)?
    };
    check_github(&mut plan, forge)?;
    plan.formers = formers_left(&plan)?;
    if !plan.configs.is_empty() || !plan.ignores.is_empty() || !plan.formers.is_empty() {
        let origin = plan.repos.iter().any(|p| p.url_from.is_some());
        plan.commit = Some(origin && !params.local);
    }
    Ok(plan)
}

/// Plan the whole workspace's rename, CURRENT its root.
fn plan_whole(
    params: &RenameParams,
    cwd: &Path,
    projects: &Path,
) -> Result<Plan, Box<dyn std::error::Error>> {
    if let Some(new) = params.to.as_deref()
        && let Some(problem) = dir_name_problem(new)
    {
        return Err(format!("repo rename NEW: {problem}").into());
    }
    let Survey { root, repos, link } =
        delete::survey("rename", params.path.as_deref(), cwd, projects)?;
    let old_dir = last_name(&root);
    // NEW left off keeps the directory, the remote renamed alone.
    let new = params.to.clone().unwrap_or_else(|| old_dir.clone());
    let new = new.as_str();
    let moves = new != old_dir;
    let link = if moves { link } else { Link::Absent };
    let root_to = sibling(&root, new);
    let mut refusals: Vec<String> = Vec::new();
    let mut kept: Vec<String> = Vec::new();
    let mut configs: Vec<ConfigEdit> = Vec::new();

    for r in &repos {
        if r.dirty_at && !r.agent {
            refusals.push(format!(
                "{}: @ has uncommitted changes: commit them first",
                r.label
            ));
        }
        if !r.unpushed.is_empty() {
            refusals.push(format!(
                "{}: {} commit(s) no remote bookmark reaches, {}: push them first",
                r.label,
                r.unpushed.len(),
                r.unpushed.join(" ")
            ));
        }
    }

    let mut plans: Vec<RepoPlan> = Vec::new();
    let work = repos.iter().find(|r| !r.agent);
    // The base every unnamed name follows is the work directory's name:
    // a name that is it, or it plus a suffix, becomes NEW with the same
    // suffix, and any other is kept. `--remote` names the work remote
    // outright, and the agent remote follows the base, not it.
    let mut names_to: Vec<(String, String)> = Vec::new();
    if let Some(w) = work {
        let work_name_from = match crate::jj::remote_url(&w.path, "origin")? {
            Some(u) => Some(crate::url::derive_name(&u)?),
            None => None,
        };
        let work_name_to = match (&params.remote, &work_name_from) {
            (Some(r), _) => Some(r.clone()),
            (None, Some(n)) => follow_base(n, &old_dir, new),
            (None, None) => None,
        };
        if params.remote.is_none()
            && let (Some(from), None) = (&work_name_from, &work_name_to)
        {
            kept.push(format!(
                "the work remote '{from}', neither '{old_dir}' nor it plus a suffix"
            ));
        }
        if let Some(to) = &work_name_to {
            let what = if params.remote.is_some() {
                "--remote"
            } else {
                "NEW: the work remote"
            };
            names_to.push((what.to_string(), to.clone()));
        }
        let RemotePlan {
            url_from,
            url_to,
            remote,
            ..
        } = plan_remote(w, work_name_to.as_deref(), &mut refusals)?;
        if url_from.is_none() && params.remote.is_some() {
            refusals.push(format!(
                "--remote: {} has no origin, so no remote to name",
                w.label
            ));
        }
        plans.push(RepoPlan {
            label: w.label.clone(),
            url_from,
            url_to,
            remote,
            dir: w.path.clone(),
            dir_to: None,
        });
    }
    if let Some(a) = repos.iter().find(|r| r.agent) {
        let configured = crate::common::configured_agent_repo(&root)?;
        let agent_name_from = match (&configured, crate::jj::remote_url(&a.path, "origin")?) {
            (Some(n), _) => Some(n.clone()),
            (None, Some(u)) => Some(crate::url::derive_name(&u)?),
            (None, None) => None,
        };
        // A remote-only rename keeps the base, so the agent remote,
        // which follows it, is left as it is and not listed.
        let agent_name_to = agent_name_from
            .as_deref()
            .filter(|_| moves)
            .and_then(|n| follow_base(n, &old_dir, new));
        if moves && let (Some(from), None) = (&agent_name_from, &agent_name_to) {
            kept.push(format!(
                "the agent remote '{from}', neither '{old_dir}' nor it plus a suffix"
            ));
        }
        if let Some(to) = &agent_name_to {
            names_to.push(("NEW: the agent remote".to_string(), to.clone()));
        }
        let RemotePlan {
            url_from,
            url_to,
            remote,
            ..
        } = plan_remote(a, agent_name_to.as_deref(), &mut refusals)?;
        if let (Some(from), Some(to)) = (&configured, &agent_name_to) {
            configs.push(ConfigEdit {
                dir: root.clone(),
                key: "remote.agent-repo".to_string(),
                from: from.clone(),
                to: to.clone(),
            });
        }
        let dir_to = if a.outside && moves {
            let name = last_name(&a.path);
            match renamed_with_suffix(&name, &old_dir, new) {
                Some(n) => {
                    let to = sibling(&a.path, &n);
                    edit_path_key(&root, "repos.agent-dir", &name, &n, &mut configs)?;
                    edit_path_key(&a.path, "repos.work-dir", &old_dir, new, &mut configs)?;
                    Some(to)
                }
                None => {
                    kept.push(format!(
                        "the agent directory {}, not '{old_dir}' plus a suffix",
                        a.path.display()
                    ));
                    edit_path_key(&a.path, "repos.work-dir", &old_dir, new, &mut configs)?;
                    None
                }
            }
        } else {
            None
        };
        plans.push(RepoPlan {
            label: a.label.clone(),
            url_from,
            url_to,
            remote,
            dir: a.path.clone(),
            dir_to,
        });
    }

    if plans
        .iter()
        .any(|p| matches!(p.remote, Remote::GitHub { .. }))
    {
        for (what, name) in &names_to {
            if let Some(problem) = github_name_problem(name) {
                refusals.push(format!("{what} {problem}"));
            }
        }
    }
    if !moves && params.remote.is_none() {
        refusals.push(format!(
            "the workspace is named '{new}' already: nothing to rename"
        ));
    }
    if root_to.symlink_metadata().is_ok() && root_to != root {
        refusals.push(format!("{} is there already", root_to.display()));
    }
    for p in &plans {
        if let Some(to) = &p.dir_to
            && to.symlink_metadata().is_ok()
        {
            refusals.push(format!("{} is there already", to.display()));
        }
        if let Remote::LocalBare { from, to } = &p.remote
            && from != to
            && to.symlink_metadata().is_ok()
        {
            refusals.push(format!(
                "{}'s new origin {} is there already",
                p.label,
                to.display()
            ));
        }
    }

    let agent_to = repos.iter().find(|r| r.agent).map(|a| {
        match plans
            .iter()
            .find(|p| p.dir == a.path)
            .and_then(|p| p.dir_to.clone())
        {
            Some(to) => to,
            None if a.outside => a.path.clone(),
            None => root_to.join(a.path.strip_prefix(&root).unwrap_or(&a.path)), // OK: a nested agent-repo is under the root
        }
    });

    let link_to = if moves {
        let name =
            crate::symlink::encode_path(root_to.to_str().ok_or_else(|| {
                format!("repo rename: '{}' is not valid UTF-8", root_to.display())
            })?);
        let path = projects.join(name);
        if path.symlink_metadata().is_ok() {
            refusals.push(format!(
                "the Claude Code symlink for the new root, {}, is there already",
                path.display()
            ));
        }
        Some(path)
    } else {
        None
    };

    Ok(Plan {
        agent: false,
        root,
        root_to,
        repos: plans,
        link,
        link_to,
        agent_to,
        configs,
        formers: Vec::new(),
        ignores: Vec::new(),
        kept,
        commit: None,
        refusals,
    })
}

/// PATH as the agent side takes it: the agent directory itself names its
/// workspace's root, and anything else is PATH as given.
fn agent_path_to_root(path: Option<&Path>, cwd: &Path) -> Option<PathBuf> {
    let p = path?;
    let p = if p.is_absolute() {
        p.to_path_buf()
    } else {
        cwd.join(p)
    };
    let p = p.canonicalize().ok()?;
    let root = crate::common::find_workspace_root_from(p.parent()?)?;
    let agent = crate::common::configured_bot_dir(&root).ok()??;
    (agent.canonicalize().ok()? == p).then_some(root)
}

/// The agent remote's new name when its directory is renamed from
/// `old_dir` to `new_dir`, as `init` names it: a dot-led directory is
/// a suffix on `work`, the work directory's name, any other the whole name.
/// `None` when the old name is not the one the old directory gives.
fn agent_remote_renamed(old: &str, work: &str, old_dir: &str, new_dir: &str) -> Option<String> {
    let given = if old_dir.starts_with('.') {
        format!("{work}{old_dir}")
    } else {
        old_dir.to_string()
    };
    if old != given {
        return None;
    }
    Some(if new_dir.starts_with('.') {
        format!("{work}{new_dir}")
    } else {
        new_dir.to_string()
    })
}

/// Why `new`, an agent directory's new name, reads as its remote's name
/// typed in its place, or `None` when it does not: not dot-led, and the
/// work repo's remote name `work` plus `.`, the form the remote takes
/// from a dot-led directory, so the directory would be named it too.
fn remote_form_slip(new: &str, work: &str) -> Option<String> {
    let suffix = new.strip_prefix(work)?.strip_prefix('.')?;
    if new.starts_with('.') || suffix.is_empty() {
        return None;
    }
    Some(format!(
        "NEW '{new}' names the agent directory and reads as its remote's name, the work repo's \
         '{work}' plus a suffix: '.{suffix}' names the directory and gives the remote '{new}', \
         or `--remote` names the remote with the directory named '{new}'"
    ))
}

/// What moves out of Claude Code's sight when the agent directory `dir`
/// is `.claude`, Claude Code's own project directory as well: the
/// project settings it holds, which leave with the agent repo, or
/// `None` when it is not `.claude` or holds none.
fn claude_dir_note(dir: &Path) -> Option<String> {
    if last_name(dir) != ".claude" {
        return None;
    }
    let held: Vec<&str> = ["settings.json", "settings.local.json"]
        .into_iter()
        .filter(|f| dir.join(f).exists())
        .collect();
    if held.is_empty() {
        return None;
    }
    Some(format!(
        "in mind: '.claude' is Claude Code's project directory too, and its {} move with the \
         agent repo, so Claude Code no longer reads them as the project's settings",
        held.join(" and ")
    ))
}

/// Plan the agent side alone: the agent directory renamed `params.to` where it is,
/// the work config's `[repos] agent-dir` and the work `.gitignore` line
/// following it, the agent remote renamed as `init` names it, and the
/// symlink pointed at the new directory.
fn plan_agent(
    params: &RenameParams,
    cwd: &Path,
    projects: &Path,
) -> Result<Plan, Box<dyn std::error::Error>> {
    if let Some(new) = params.to.as_deref()
        && let Some(problem) = dir_name_problem(new)
    {
        return Err(format!("repo rename NEW: {problem}").into());
    }
    let path = agent_path_to_root(params.path.as_deref(), cwd).or_else(|| params.path.clone());
    let Survey { root, repos, link } = delete::survey("rename", path.as_deref(), cwd, projects)?;
    let mut refusals: Vec<String> = Vec::new();
    let mut kept: Vec<String> = Vec::new();
    let mut configs: Vec<ConfigEdit> = Vec::new();
    let mut ignores: Vec<(PathBuf, String, String)> = Vec::new();
    for r in &repos {
        if r.dirty_at && !r.agent {
            refusals.push(format!(
                "{}: @ has uncommitted changes: commit them first",
                r.label
            ));
        }
        if !r.unpushed.is_empty() {
            refusals.push(format!(
                "{}: {} commit(s) no remote bookmark reaches, {}: push them first",
                r.label,
                r.unpushed.len(),
                r.unpushed.join(" ")
            ));
        }
    }
    let a = repos
        .iter()
        .find(|r| r.agent)
        .ok_or("repo rename: the workspace's agent-repo is not there")?;
    let old_dir = last_name(&a.path);
    // NEW left off keeps the directory, the remote renamed alone.
    let new = params.to.clone().unwrap_or_else(|| old_dir.clone());
    let new = new.as_str();
    let moves = new != old_dir;
    let link = if moves { link } else { Link::Absent };
    let dir_to = sibling(&a.path, new);
    if moves && let Some(note) = claude_dir_note(&a.path) {
        kept.push(note);
    }
    if !moves {
        if params.remote.is_none() {
            refusals.push(format!(
                "the agent directory is named '{new}' already: nothing to rename"
            ));
        }
    } else if dir_to.symlink_metadata().is_ok() {
        refusals.push(format!("{} is there already", dir_to.display()));
    }

    // The base a dot-led directory is a suffix on: the work directory's
    // name, not the work remote's, which may be named apart from it.
    let work_name = last_name(&root);
    let configured = crate::common::configured_agent_repo(&root)?;
    let name_from = match (&configured, crate::jj::remote_url(&a.path, "origin")?) {
        (Some(n), _) => Some(n.clone()),
        (None, Some(u)) => Some(crate::url::derive_name(&u)?),
        (None, None) => None,
    };
    let name_to = match &params.remote {
        Some(r) => Some(r.clone()),
        None => name_from
            .as_deref()
            .and_then(|n| agent_remote_renamed(n, &work_name, &old_dir, new)),
    };
    if params.remote.is_none()
        && let (Some(from), None) = (&name_from, &name_to)
    {
        kept.push(format!(
            "the agent remote '{from}', not the name '{old_dir}' gives"
        ));
    }
    if params.remote.is_some() && name_from.is_none() {
        refusals.push(format!(
            "--remote: {} has no origin, so no remote to name",
            a.label
        ));
    }
    if params.remote.is_none()
        && let Some(slip) = remote_form_slip(new, &work_name)
    {
        refusals.push(slip);
    }
    let RemotePlan {
        url_from,
        url_to,
        remote,
        ..
    } = plan_remote(a, name_to.as_deref(), &mut refusals)?;
    if let Remote::LocalBare { from, to } = &remote
        && from != to
        && to.symlink_metadata().is_ok()
    {
        refusals.push(format!(
            "{}'s new origin {} is there already",
            a.label,
            to.display()
        ));
    }
    if matches!(remote, Remote::GitHub { .. })
        && let Some(n) = &name_to
        && let Some(problem) = github_name_problem(n)
    {
        let what = if params.remote.is_some() {
            "--remote:"
        } else {
            "NEW: the agent remote"
        };
        refusals.push(format!("{what} {problem}"));
    }
    if let (Some(from), Some(to)) = (&configured, &name_to) {
        configs.push(ConfigEdit {
            dir: root.clone(),
            key: "remote.agent-repo".to_string(),
            from: from.clone(),
            to: to.clone(),
        });
    }
    if moves {
        edit_path_key(&root, "repos.agent-dir", &old_dir, new, &mut configs)?;
    }
    if moves && !a.outside {
        let gitignore = root.join(".gitignore");
        if let Ok(text) = std::fs::read_to_string(&gitignore) {
            let rel = a
                .path
                .strip_prefix(&root)
                .unwrap_or(&a.path)
                .to_string_lossy()
                .into_owned(); // OK: a nested agent-repo is under the root
            let rel_to = sibling(Path::new(&rel), new).to_string_lossy().into_owned();
            for form in [
                format!("/{rel}"),
                format!("/{rel}/"),
                rel.clone(),
                format!("{rel}/"),
            ] {
                if text.lines().any(|l| l == form) {
                    let to = form.replacen(&rel, &rel_to, 1);
                    ignores.push((gitignore.clone(), form, to));
                }
            }
            if ignores.is_empty() {
                kept.push(format!(
                    "{}, which names no '{rel}' line to follow it",
                    gitignore.display()
                ));
            }
        }
    }
    // Ours is re-pointed, an absent one made, and one pointing
    // elsewhere or Claude Code's own directory left, as listed.
    let link_to =
        match &link {
            Link::Ours(p) => Some(p.clone()),
            Link::Absent => Some(projects.join(crate::symlink::encode_path(
                root.to_str().ok_or_else(|| {
                    format!("repo rename: '{}' is not valid UTF-8", root.display())
                })?,
            ))),
            Link::Elsewhere(..) | Link::NotSymlink(_) => None,
        };
    let link_to = if moves { link_to } else { None };
    Ok(Plan {
        agent: true,
        root_to: root.clone(),
        root,
        repos: vec![RepoPlan {
            label: a.label.clone(),
            url_from,
            url_to,
            remote,
            dir: a.path.clone(),
            dir_to: moves.then(|| dir_to.clone()),
        }],
        link_to,
        link,
        agent_to: Some(if moves { dir_to } else { a.path.clone() }),
        configs,
        formers: Vec::new(),
        ignores,
        kept,
        commit: None,
        refusals,
    })
}

/// Push the edit of `key` in `dir`'s config, a path value whose last
/// component is `from`, to end in `to`. Nothing is pushed when the key
/// is absent or ends otherwise.
fn edit_path_key(
    dir: &Path,
    key: &str,
    from: &str,
    to: &str,
    configs: &mut Vec<ConfigEdit>,
) -> Result<(), Box<dyn std::error::Error>> {
    let Some(cfg) = crate::config_md::load(dir)? else {
        return Ok(());
    };
    if let Some(value) = crate::toml_simple::toml_get(&cfg.map, key)
        && let Some(new) = path_value_renamed(value, from, to)
    {
        configs.push(ConfigEdit {
            dir: dir.to_path_buf(),
            key: key.to_string(),
            from: value.clone(),
            to: new,
        });
    }
    Ok(())
}

/// The plan's first line's account of a repo's remote, its name before
/// and after, so the name derived from NEW is said beside the directory.
fn remote_phrase(remote: &Remote) -> String {
    match remote {
        Remote::GitHub {
            from,
            to,
            done: false,
        } => format!(", the GitHub repo '{from}' to '{to}'"),
        Remote::GitHub { to, done: true, .. } => format!(", the GitHub repo '{to}' already"),
        Remote::LocalBare { from, to } => {
            format!(", the origin '{}' to '{}'", last_name(from), last_name(to))
        }
        Remote::None => ", no origin".to_string(),
        Remote::Kept => ", the remote's name kept".to_string(),
    }
}

impl Plan {
    /// The lines that say what is renamed and what is kept.
    pub fn lines(&self) -> Vec<String> {
        // OK: a plan holds its work or agent repo, and with none the
        // first line says nothing of a remote.
        let remote = self
            .repos
            .first()
            .map(|p| remote_phrase(&p.remote))
            .unwrap_or_default();
        let what = match (self.agent, self.repos.first()) {
            (true, Some(a)) => match &a.dir_to {
                Some(to) => format!(
                    "the agent side of the workspace at '{}': the directory '{}' to '{}'",
                    self.root.display(),
                    last_name(&a.dir),
                    last_name(to)
                ),
                None => format!(
                    "the agent side of the workspace at '{}': the remote alone, the directory \
                     '{}' kept",
                    self.root.display(),
                    last_name(&a.dir)
                ),
            },
            _ if self.root_to != self.root => format!(
                "the workspace at '{}': the directory to '{}'",
                self.root.display(),
                last_name(&self.root_to)
            ),
            _ => format!(
                "the workspace at '{}': the remote alone, the directory '{}' kept",
                self.root.display(),
                last_name(&self.root)
            ),
        };
        let head = format!("repo rename: {what}{remote}");
        let mut out = vec![head];
        for p in &self.repos {
            match &p.remote {
                Remote::None => {
                    out.push(format!("  {} has no origin, no remote to rename", p.label))
                }
                Remote::Kept => {}
                Remote::LocalBare { from, to } => out.push(format!(
                    "  move {}'s origin {} to {}",
                    p.label,
                    from.display(),
                    to.display()
                )),
                Remote::GitHub {
                    from,
                    to,
                    done: false,
                } => out.push(format!("  rename {}'s GitHub repo {from} to {to}", p.label)),
                Remote::GitHub { to, done: true, .. } => out.push(format!(
                    "  {}'s GitHub repo is {to} already, a run before this one having renamed it",
                    p.label
                )),
            }
        }
        for p in &self.repos {
            if let (Some(from), Some(to)) = (&p.url_from, &p.url_to)
                && from != to
            {
                out.push(format!("  set {}'s origin URL {from} to {to}", p.label));
            }
        }
        for c in &self.configs {
            out.push(format!(
                "  set {} in {}/.vc-config.md from \"{}\" to \"{}\"",
                c.key,
                c.dir.display(),
                c.from,
                c.to
            ));
        }
        for (key, url) in &self.formers {
            out.push(format!(
                "  add {url} to {key} in {}/.vc-config.md, a former name",
                self.root.display()
            ));
        }
        for (file, from, to) in &self.ignores {
            out.push(format!(
                "  set the line {from} in {} to {to}",
                file.display()
            ));
        }
        for p in &self.repos {
            if let Some(to) = &p.dir_to {
                out.push(format!(
                    "  move the {} repo {} to {}",
                    p.label,
                    p.dir.display(),
                    to.display()
                ));
            }
        }
        if self.root_to != self.root {
            out.push(format!(
                "  move the work repo {} to {}",
                self.root.display(),
                self.root_to.display()
            ));
        }
        // The symlink kept where it is and re-pointed, as the agent side's
        // rename leaves it, is one line, not a removal and a making.
        let repointed = matches!(&self.link, Link::Ours(p) if self.link_to.as_ref() == Some(p));
        match &self.link {
            Link::Ours(_) if repointed => {}
            Link::Ours(p) => out.push(format!("  remove the symlink {}", p.display())),
            Link::Absent => {}
            Link::Elsewhere(p, t) => out.push(format!(
                "  leave the symlink {}, pointing at {}, not this workspace",
                p.display(),
                t.display()
            )),
            Link::NotSymlink(p) => out.push(format!(
                "  leave {}, not a symlink: Claude Code's own",
                p.display()
            )),
        }
        if let Some(to) = &self.link_to {
            let verb = if repointed { "point" } else { "make" };
            match &self.agent_to {
                Some(at) => out.push(format!(
                    "  {verb} the symlink {} at {}",
                    to.display(),
                    at.display()
                )),
                None => out.push(format!("  {verb} the symlink {}", to.display())),
            }
        }
        match self.commit {
            Some(true) => {
                out.push("  commit the edits in the workspace's repos, and push them".into())
            }
            Some(false) => {
                out.push("  commit the edits in the workspace's repos, kept on this machine".into())
            }
            None => {}
        }
        for k in &self.kept {
            out.push(format!("  keep {k}"));
        }
        out
    }
}

/// Find the workspace, plan, and print the plan, refusing what would
/// stop it.
pub fn rename(
    ctx: &mut Context,
    params: &RenameParams,
    cwd: &Path,
    projects: &Path,
    forge: &dyn Forge,
) -> Result<(), Box<dyn std::error::Error>> {
    let plan = plan(params, cwd, projects, forge)?;
    for line in plan.lines() {
        info!("{line}");
    }
    if !plan.refusals.is_empty() {
        return Err(format!(
            "repo rename: nothing is renamed:\n  {}",
            plan.refusals.join("\n  ")
        )
        .into());
    }
    if params.dry_run {
        info!("repo rename: [dry-run] nothing is renamed");
        return Ok(());
    }
    confirm("rename", params.yes, ctx.stdin_is_tty)?;
    apply("rename", &plan, forge)?;
    if let Some(push) = plan.commit {
        commit_edits(ctx, &plan, params, push)?;
    }
    let moved = if plan.root_to != plan.root {
        Some(&plan.root)
    } else {
        plan.repos
            .first()
            .filter(|a| plan.agent && a.dir_to.is_some())
            .map(|a| &a.dir)
    };
    if moved.is_some_and(|m| cwd.starts_with(m)) {
        info!(
            "repo rename: done, the workspace is at {}, and this shell's directory moved with it: \
             `cd` there",
            plan.root_to.display()
        );
    } else {
        info!(
            "repo rename: done, the workspace is at {}",
            plan.root_to.display()
        );
    }
    Ok(())
}

/// Commit the rename's edits in the renamed workspace, as `vc-x1
/// commit` would, a pair, and push them
/// when `push`. The work `@` held nothing before the rename, which
/// refused otherwise, so the commit is the edits alone, and the agent
/// `@`'s session data goes with its half as any pair's does. The
/// version's line is not the rename's, so its check is waived.
fn commit_edits(
    ctx: &mut Context,
    plan: &Plan,
    params: &RenameParams,
    push: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let remote = params.remote.as_deref().unwrap_or_default(); // OK: read only for a remote-only rename, which has --remote
    let (title, body) = match (plan.agent, params.to.as_deref()) {
        (true, None) => (
            format!("chore: rename the agent remote to {remote}"),
            format!(
                "The agent repo's remote is renamed to {remote} by vc-x1 repo\nrename, its \
                 directory kept, and the config names it by its new name."
            ),
        ),
        (false, None) => (
            format!("chore: rename the work remote to {remote}"),
            format!(
                "The work repo's remote is renamed to {remote} by vc-x1 repo\nrename, its \
                 directory kept, and the config names the remotes by their new names."
            ),
        ),
        (true, Some(new)) => (
            format!("chore: rename the agent directory to {new}"),
            format!(
                "The agent directory is renamed to {new} by vc-x1 repo rename,\nand the \
                 config and .gitignore follow it."
            ),
        ),
        (false, Some(new)) => (
            format!("chore: rename the workspace to {new}"),
            format!(
                "The workspace is renamed to {new} by vc-x1 repo rename, and the\nconfig \
                 names its remotes by their new names."
            ),
        ),
    };
    let target = crate::commit::Target::Pair {
        pair: crate::pair::resolve_pair(Some(&plan.root_to))?,
        agent_now: true,
    };
    let cp = crate::commit::CommitParams {
        target,
        title: Some(title),
        body: Some(body),
        advance: crate::commit::Advance::Line,
        push,
        no_url_trailer: false,
        dry_run: false,
        rev: None,
        covers: None,
        allow_empty: false,
        same_version: true,
        land_follows: false,
        forced: crate::common::ForcedPush::Refuse,
        agent_bookmark: None,
    };
    crate::commit::commit(ctx, &cp).map_err(|e| {
        format!(
            "repo rename: renamed, but the edits' commit failed: {e}. They are in the working \
             copy of {}, for `vc-x1 commit`",
            plan.root_to.display()
        )
    })?;
    Ok(())
}

/// Ask before acting, unless `--yes`, `verb` naming the command and
/// what it does, `rename` or `move`. With no terminal to ask, the run
/// is refused rather than hung, and a declined answer is an error, so
/// a script learns nothing changed.
pub(super) fn confirm(
    verb: &str,
    yes: bool,
    stdin_is_tty: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    if yes {
        debug!("repo {verb}: --yes, not asked");
        return Ok(());
    }
    if !stdin_is_tty {
        return Err(format!(
            "repo {verb}: asking requires a terminal (stdin is not interactive): --yes goes on \
             without asking, nothing is changed"
        )
        .into());
    }
    let answer = crate::common::prompt(&format!("repo {verb}: go on? [y/N] "))?;
    let answer = answer.trim().to_ascii_lowercase();
    if answer != "y" && answer != "yes" {
        return Err(format!("repo {verb}: declined (got {answer:?}), nothing is changed").into());
    }
    Ok(())
}

/// One step of a rename: what it is called and how it is done.
type Step<'a> = (
    String,
    Box<dyn Fn() -> Result<(), Box<dyn std::error::Error>> + 'a>,
);

/// Make the plan's changes in its order: the remotes first, so a
/// refusal there leaves the machine as it was, then the `origin`
/// URLs, the configs, the directories, and the symlink last, so a run
/// that stops leaves a workspace its own commands still find. A
/// failure names the step and what is left.
pub fn apply(verb: &str, plan: &Plan, forge: &dyn Forge) -> Result<(), Box<dyn std::error::Error>> {
    let mut steps: Vec<Step> = Vec::new();
    for p in &plan.repos {
        if let Remote::GitHub {
            from,
            to,
            done: false,
        } = &p.remote
        {
            let name = to.rsplit('/').next().unwrap_or(to); // OK: a slug is owner/name
            steps.push((
                format!("rename {}'s GitHub repo {from} to {to}", p.label),
                Box::new(move || forge.rename(from, name)),
            ));
        }
    }
    for p in &plan.repos {
        if let Remote::LocalBare { from, to } = &p.remote
            && from != to
        {
            steps.push((
                format!(
                    "move {}'s origin {} to {}",
                    p.label,
                    from.display(),
                    to.display()
                ),
                Box::new(move || Ok(std::fs::rename(from, to)?)),
            ));
        }
    }
    for p in &plan.repos {
        if let (Some(from), Some(to)) = (&p.url_from, &p.url_to)
            && from != to
        {
            steps.push((
                format!("set {}'s origin URL to {to}", p.label),
                Box::new(move || crate::jj::git_remote_set_url(&p.dir, "origin", to)),
            ));
        }
    }
    for c in &plan.configs {
        steps.push((
            format!(
                "set {} in {}/.vc-config.md to \"{}\"",
                c.key,
                c.dir.display(),
                c.to
            ),
            Box::new(move || edit_config(c)),
        ));
    }
    for (key, url) in &plan.formers {
        steps.push((
            format!(
                "add {url} to {key} in {}/.vc-config.md",
                plan.root.display()
            ),
            Box::new(move || append_config_list(&plan.root, key, url)),
        ));
    }
    for (file, from, to) in &plan.ignores {
        steps.push((
            format!("set the line {from} in {} to {to}", file.display()),
            Box::new(move || edit_line(file, from, to)),
        ));
    }
    for p in &plan.repos {
        if let Some(to) = &p.dir_to {
            steps.push((
                format!(
                    "move the {} repo {} to {}",
                    p.label,
                    p.dir.display(),
                    to.display()
                ),
                Box::new(move || Ok(std::fs::rename(&p.dir, to)?)),
            ));
        }
    }
    if plan.root_to != plan.root {
        steps.push((
            format!(
                "move the work repo {} to {}",
                plan.root.display(),
                plan.root_to.display()
            ),
            Box::new(move || Ok(std::fs::rename(&plan.root, &plan.root_to)?)),
        ));
    }
    // A symlink kept where it is and re-pointed is one step, as the plan
    // says it, its removal and its making together.
    let repointed = matches!(&plan.link, Link::Ours(p) if plan.link_to.as_ref() == Some(p));
    if let Link::Ours(old) = &plan.link
        && !repointed
    {
        steps.push((
            format!("remove the symlink {}", old.display()),
            Box::new(move || Ok(std::fs::remove_file(old)?)),
        ));
    }
    if let (Some(link_to), Some(agent_to)) = (&plan.link_to, &plan.agent_to) {
        let dir = link_to.parent().map(Path::to_path_buf).unwrap_or_default(); // OK: a symlink path has a parent
        let verb = if repointed { "point" } else { "make" };
        steps.push((
            format!(
                "{verb} the symlink {} at {}",
                link_to.display(),
                agent_to.display()
            ),
            Box::new(move || {
                if repointed {
                    std::fs::remove_file(link_to)?;
                }
                crate::symlink::SymLink::new(&plan.root_to, agent_to, &dir)?.create(false)?;
                Ok(())
            }),
        ));
    }
    for (i, (name, step)) in steps.iter().enumerate() {
        step().map_err(|e| {
            let left: Vec<&str> = steps[i..].iter().map(|(n, _)| n.as_str()).collect();
            let how = if i + 1 == steps.len() {
                format!("`vc-x1 symlink` in {} makes it", plan.root_to.display())
            } else {
                "each is the plan's, to finish by hand".to_string()
            };
            format!(
                "repo {verb}: cannot {name}: {e}. Left: {}. {how}",
                left.join(", ")
            )
        })?;
        debug!("repo {verb}: {name}");
    }
    Ok(())
}

/// Change the whole line `from` in `file` to `to`, every other line
/// as written, refused when no line is `from`.
fn edit_line(file: &Path, from: &str, to: &str) -> Result<(), Box<dyn std::error::Error>> {
    let text = std::fs::read_to_string(file)?;
    let mut found = false;
    let new: String = text
        .split_inclusive('\n')
        .map(|l| {
            if !found && l.trim_end_matches('\n') == from {
                found = true;
                l.replacen(from, to, 1)
            } else {
                l.to_string()
            }
        })
        .collect();
    if !found {
        return Err(format!("{} has no line {from}", file.display()).into());
    }
    std::fs::write(file, new)?;
    Ok(())
}

/// Make one config edit: in the toml fences of `.vc-config.md`, the
/// line setting `key` in its table to the quoted `from` is set to
/// `to`, everything else kept as written. An edit that finds no such
/// line is refused, so a config hand-edited since the plan is not
/// guessed at.
fn edit_config(edit: &ConfigEdit) -> Result<(), Box<dyn std::error::Error>> {
    let path = crate::config_md::vc_config_path(&edit.dir)?
        .ok_or_else(|| format!("no .vc-config.md in {}", edit.dir.display()))?;
    let text = std::fs::read_to_string(&path)?;
    // The file may still set the key under an old name.
    let new = crate::config_renames::names(&edit.key)
        .into_iter()
        .find_map(|key| edit_config_text(&text, key, &edit.from, &edit.to));
    let new = new.ok_or_else(|| {
        format!(
            "{} sets no {} to \"{}\"",
            path.display(),
            edit.key,
            edit.from
        )
    })?;
    std::fs::write(&path, new)?;
    Ok(())
}

/// Append `value` to the list `key` in `dir`'s config, the list made
/// when absent.
pub(crate) fn append_config_list(
    dir: &Path,
    key: &str,
    value: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let path = crate::config_md::vc_config_path(dir)?
        .ok_or_else(|| format!("no .vc-config.md in {}", dir.display()))?;
    let text = std::fs::read_to_string(&path)?;
    let new = append_list_text(&text, key, value)
        .ok_or_else(|| format!("{} has no toml fence to add {key} to", path.display()))?;
    std::fs::write(&path, new)?;
    Ok(())
}

/// `text` with `value` appended to the toml array `key`, `table.name`:
/// inside a one-line array, before a multi-line array's closing `]`, as
/// a new line under the `[table]` header when the key is absent, or as
/// a new table at the end of the last toml fence when the table is.
/// `None` when the text has no toml fence.
fn append_list_text(text: &str, key: &str, value: &str) -> Option<String> {
    let (table, name) = key.rsplit_once('.')?;
    let quoted = format!("\"{value}\"");
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let mut in_toml = false;
    let mut current = String::new();
    let mut header: Option<usize> = None;
    let mut last_close: Option<usize> = None;
    let mut open_at: Option<usize> = None;
    for (i, line) in lines.iter().enumerate() {
        let trimmed = line.trim();
        if trimmed.starts_with("```") {
            if in_toml {
                last_close = Some(i);
            }
            in_toml = !in_toml && trimmed.trim_start_matches('`').trim() == "toml";
            continue;
        }
        if !in_toml {
            continue;
        }
        if let Some(t) = trimmed.strip_prefix('[').and_then(|t| t.strip_suffix(']'))
            && !trimmed.contains('"')
        {
            current = t.trim().to_string();
            if current == table {
                header = Some(i);
            }
            continue;
        }
        if open_at.is_some() {
            if trimmed == "]" {
                let mut out: Vec<String> = lines.iter().map(|l| l.to_string()).collect();
                out.insert(i, format!("    {quoted},\n"));
                return Some(out.concat());
            }
            continue;
        }
        if current == table
            && let Some((k, v)) = trimmed.split_once('=')
            && k.trim() == name
        {
            let v = v.trim();
            if let Some(body) = v.strip_prefix('[').and_then(|b| b.strip_suffix(']')) {
                let body = body.trim().trim_end_matches(',').trim();
                let list = if body.is_empty() {
                    format!("[{quoted}]")
                } else {
                    format!("[{body}, {quoted}]")
                };
                let mut out: Vec<String> = lines.iter().map(|l| l.to_string()).collect();
                out[i] = format!("{} = {list}\n", k.trim_end());
                return Some(out.concat());
            }
            open_at = Some(i);
        }
    }
    let mut out: Vec<String> = lines.iter().map(|l| l.to_string()).collect();
    match header {
        Some(h) => out.insert(h + 1, format!("{name} = [{quoted}]\n")),
        None => out.insert(last_close?, format!("\n[{table}]\n{name} = [{quoted}]\n")),
    }
    Some(out.concat())
}

/// `text` with the toml line setting `key`, `table.name`, to the
/// quoted `from` set to `to`, or `None` when no line does.
fn edit_config_text(text: &str, key: &str, from: &str, to: &str) -> Option<String> {
    let (table, name) = key.rsplit_once('.')?;
    let mut in_toml = false;
    let mut current = String::new();
    let mut found = false;
    let mut out: Vec<String> = Vec::new();
    for line in text.split_inclusive('\n') {
        let trimmed = line.trim();
        if trimmed.starts_with("```") {
            in_toml = !in_toml && trimmed.trim_start_matches('`').trim() == "toml";
            out.push(line.to_string());
            continue;
        }
        if in_toml {
            if let Some(t) = trimmed.strip_prefix('[').and_then(|t| t.strip_suffix(']')) {
                current = t.trim().to_string();
            } else if !found
                && current == table
                && let Some((k, v)) = trimmed.split_once('=')
                && k.trim() == name
                && v.trim() == format!("\"{from}\"")
            {
                out.push(line.replacen(&format!("\"{from}\""), &format!("\"{to}\""), 1));
                found = true;
                continue;
            }
        }
        out.push(line.to_string());
    }
    found.then(|| out.concat())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A name with a slash, a dot pair, or a leading dash is refused
    /// as a directory name, and an ordinary one is not.
    #[test]
    fn a_new_name_is_one_directory_name() {
        assert_eq!(dir_name_problem("ws2"), None);
        assert!(dir_name_problem("").is_some());
        assert!(dir_name_problem("..").is_some());
        assert!(dir_name_problem("a/b").unwrap().contains("repo move"));
        assert!(dir_name_problem("-x").is_some());
    }

    /// GitHub keeps letters, digits, `.`, `-`, and `_`, and says what
    /// it would make of anything else.
    #[test]
    fn a_name_github_would_change_is_named() {
        assert_eq!(github_name_problem("my_repo-2.x"), None);
        let p = github_name_problem("a+b=c").unwrap();
        assert!(p.contains("'a-b-c'"), "{p}");
        assert!(github_name_problem("x.git").unwrap().contains("'x'"));
        assert!(github_name_problem(&"a".repeat(101)).is_some());
    }

    /// The agent name follows the work name when it is the work name
    /// plus a suffix, and is kept otherwise.
    #[test]
    fn a_suffixed_name_follows_the_base() {
        assert_eq!(
            renamed_with_suffix("ws.agent-session", "ws", "ws2"),
            Some("ws2.agent-session".to_string())
        );
        assert_eq!(renamed_with_suffix("ws", "ws", "ws2"), None);
        assert_eq!(renamed_with_suffix("other.claude", "ws", "ws2"), None);
    }

    /// A path in a config that still uses the key's old name is edited
    /// where it is, under that name.
    #[test]
    fn a_path_under_an_old_key_name_is_edited() {
        let dir = std::env::temp_dir().join(format!("vcx1-rename-old-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("mkdir");
        let path = dir.join(".vc-config.md");
        std::fs::write(
            &path,
            "```toml\n[repos]\nwork = \".\"\nagent = \".a\"\n```\n",
        )
        .expect("write config");
        let mut configs = Vec::new();
        edit_path_key(&dir, "repos.agent-dir", ".a", ".b", &mut configs).expect("plan");
        let edited = edit_config(&configs[0]);
        let text = std::fs::read_to_string(&path).expect("read config");
        let _ = std::fs::remove_dir_all(&dir);
        edited.expect("edit");
        assert!(text.contains("agent = \".b\""), "{text}");
    }

    /// A config edit changes the one line in its table and fence, and
    /// a key in another table, or outside a fence, is left.
    #[test]
    fn a_config_edit_changes_its_line_alone() {
        let text = "# c\n\nagent-repo = \"ws.a\"\n\n```toml\n[other]\nagent-repo = \"ws.a\"\n```\n\n```toml\n[remote]\nagent-repo = \"ws.a\"\n```\n";
        let new = edit_config_text(text, "remote.agent-repo", "ws.a", "ws2.a").expect("edited");
        assert_eq!(new.matches("\"ws2.a\"").count(), 1, "{new}");
        assert!(
            new.ends_with("[remote]\nagent-repo = \"ws2.a\"\n```\n"),
            "{new}"
        );
        assert_eq!(
            edit_config_text(text, "remote.agent-repo", "nope", "x"),
            None
        );
    }

    /// The agent remote follows its directory as `init` names it, and
    /// a name the old directory does not give is kept.
    #[test]
    fn the_agent_remote_follows_its_directory() {
        let r = |old, dir_from, dir_to| agent_remote_renamed(old, "ws", dir_from, dir_to);
        assert_eq!(
            r("ws.agent-session", ".agent-session", ".a"),
            Some("ws.a".to_string())
        );
        assert_eq!(
            r("ws.agent-session", ".agent-session", "agent"),
            Some("agent".to_string())
        );
        assert_eq!(r("agent", "agent", ".b"), Some("ws.b".to_string()));
        assert_eq!(r("other", ".agent-session", ".a"), None);
    }

    /// An agent directory named `.claude` holding Claude Code's project
    /// settings is noted, naming the files, and one holding none, or
    /// named otherwise, is not.
    #[test]
    fn a_claude_agent_dir_notes_the_settings_it_takes() {
        let base = crate::test_helpers::unique_base("rename-claude-note");
        let claude = base.join(".claude");
        let other = base.join(".agent-session");
        for d in [&claude, &other] {
            std::fs::create_dir_all(d).expect("mkdir");
        }
        assert_eq!(claude_dir_note(&claude), None, "no settings");
        for d in [&claude, &other] {
            std::fs::write(d.join("settings.local.json"), "{}").expect("write");
        }
        let note = claude_dir_note(&claude).expect("a note");
        assert!(note.contains("its settings.local.json move"), "{note}");
        assert_eq!(claude_dir_note(&other), None, "not .claude");
        std::fs::remove_dir_all(&base).expect("cleanup");
    }

    /// A value joins a one-line array, a multi-line array before its
    /// `]`, the table as a new line when the key is absent, and the
    /// last toml fence as a new table when the table is.
    #[test]
    fn a_list_takes_a_value_in_each_form() {
        let fence = |toml: &str| format!("# c\n\n```toml\n{toml}```\n\nprose\n");
        let add = |toml: &str| append_list_text(&fence(toml), "remote.f", "u2").expect("added");
        assert_eq!(
            add("[remote]\nf = [\"u1\"]\n"),
            fence("[remote]\nf = [\"u1\", \"u2\"]\n")
        );
        assert_eq!(add("[remote]\nf = []\n"), fence("[remote]\nf = [\"u2\"]\n"));
        assert_eq!(
            add("[remote]\nf = [\n    \"u1\",\n]\n"),
            fence("[remote]\nf = [\n    \"u1\",\n    \"u2\",\n]\n")
        );
        assert_eq!(
            add("[remote]\nagent-repo = \"a\"\n"),
            fence("[remote]\nf = [\"u2\"]\nagent-repo = \"a\"\n")
        );
        assert_eq!(
            add("[repos]\nwork-dir = \".\"\n"),
            fence("[repos]\nwork-dir = \".\"\n\n[remote]\nf = [\"u2\"]\n")
        );
        assert_eq!(append_list_text("no fence\n", "remote.f", "u"), None);
    }

    /// A name follows the base when it is the base or the base plus a
    /// suffix, keeping the suffix, and is its own otherwise.
    #[test]
    fn a_name_follows_the_base_or_is_its_own() {
        assert_eq!(follow_base("ws", "ws", "ws2"), Some("ws2".to_string()));
        assert_eq!(
            follow_base("ws.work", "ws", "ws2"),
            Some("ws2.work".to_string())
        );
        assert_eq!(
            follow_base("ws.agent-session", "ws", "ws2"),
            Some("ws2.agent-session".to_string())
        );
        assert_eq!(follow_base("other", "ws", "ws2"), None);
        assert_eq!(follow_base("w", "ws", "ws2"), None);
    }

    /// An agent directory named in its remote's form, the work name
    /// plus `.` and a suffix, is a slip naming the dot-led form, and a
    /// dot-led name or any other is none.
    #[test]
    fn a_directory_in_the_remotes_form_is_a_slip() {
        let slip = remote_form_slip("ws.agent-session", "ws").expect("a slip");
        assert!(
            slip.contains("'.agent-session' names the directory"),
            "{slip}"
        );
        for new in [
            ".agent-session",
            "agent",
            "ws.",
            "ws",
            "wsx.agent",
            "other.ws.a",
        ] {
            assert_eq!(remote_form_slip(new, "ws"), None, "{new}");
        }
    }

    /// A config path keeps everything but its last component.
    #[test]
    fn a_path_value_changes_its_last_component() {
        assert_eq!(
            path_value_renamed(
                "../ws.agent-session",
                "ws.agent-session",
                "ws2.agent-session"
            ),
            Some("../ws2.agent-session".to_string())
        );
        assert_eq!(path_value_renamed("..", "ws", "ws2"), None);
        assert_eq!(
            path_value_renamed("../ws", "ws", "ws2"),
            Some("../ws2".to_string())
        );
    }

    /// A GitHub that answers from a table and records its renames.
    struct Fake {
        repos: Vec<(&'static str, &'static str)>,
        renamed: std::cell::RefCell<Vec<(String, String)>>,
    }

    impl Forge for Fake {
        fn resolve(&self, slug: &str) -> Result<Option<String>, Box<dyn std::error::Error>> {
            Ok(self
                .repos
                .iter()
                .find(|(s, _)| s.eq_ignore_ascii_case(slug))
                .map(|(_, now)| now.to_string()))
        }
        fn rename(&self, slug: &str, name: &str) -> Result<(), Box<dyn std::error::Error>> {
            self.renamed
                .borrow_mut()
                .push((slug.to_string(), name.to_string()));
            Ok(())
        }
    }

    fn fake(repos: Vec<(&'static str, &'static str)>) -> Fake {
        Fake {
            repos,
            renamed: std::cell::RefCell::new(Vec::new()),
        }
    }

    /// A plan of one GitHub remote, `o/ws` to `o/ws2`, nothing local.
    fn github_plan() -> Plan {
        Plan {
            agent: false,
            root: PathBuf::from("/w/ws"),
            root_to: PathBuf::from("/w/ws"),
            repos: vec![RepoPlan {
                label: "work".to_string(),
                url_from: None,
                url_to: None,
                remote: Remote::GitHub {
                    from: "o/ws".to_string(),
                    to: "o/ws2".to_string(),
                    done: false,
                },
                dir: PathBuf::from("/w/ws"),
                dir_to: None,
            }],
            link: Link::Absent,
            link_to: None,
            agent_to: None,
            configs: Vec::new(),
            formers: Vec::new(),
            ignores: Vec::new(),
            kept: Vec::new(),
            commit: None,
            refusals: Vec::new(),
        }
    }

    /// GitHub is asked before anything: a repo under its old name is
    /// renamed, one already under its new name, a stopped run's, is
    /// done, a new name another repo holds and an old one GitHub does
    /// not know are refused.
    #[test]
    fn github_is_asked_before_anything_changes() {
        let mut plan = github_plan();
        let f = fake(vec![("o/ws", "o/ws")]);
        check_github(&mut plan, &f).expect("asked");
        assert!(plan.refusals.is_empty(), "{:?}", plan.refusals);
        apply("rename", &plan, &f).expect("applied");
        assert_eq!(
            *f.renamed.borrow(),
            vec![("o/ws".to_string(), "ws2".to_string())]
        );

        let mut plan = github_plan();
        let f = fake(vec![("o/ws", "o/WS2"), ("o/ws2", "o/WS2")]);
        check_github(&mut plan, &f).expect("asked");
        assert!(matches!(
            plan.repos[0].remote,
            Remote::GitHub { done: true, .. }
        ));
        apply("rename", &plan, &f).expect("applied");
        assert!(
            f.renamed.borrow().is_empty(),
            "a done rename is not made again"
        );

        let mut plan = github_plan();
        check_github(&mut plan, &fake(vec![("o/ws", "o/ws"), ("o/ws2", "o/ws2")])).expect("asked");
        assert!(plan.refusals[0].contains("is taken"), "{:?}", plan.refusals);

        let mut plan = github_plan();
        check_github(&mut plan, &fake(vec![])).expect("asked");
        assert!(
            plan.refusals[0].contains("not found"),
            "{:?}",
            plan.refusals
        );
    }

    /// A new name that answers as the repo being renamed is the
    /// redirect GitHub kept when the repo was renamed from it, so it is
    /// free and the rename takes it back, and a redirect to another
    /// repo is refused, named as one.
    #[test]
    fn a_redirect_to_itself_is_free_and_to_another_is_refused() {
        let mut plan = github_plan();
        let f = fake(vec![("o/ws", "o/ws"), ("o/ws2", "o/ws")]);
        check_github(&mut plan, &f).expect("asked");
        assert!(plan.refusals.is_empty(), "{:?}", plan.refusals);
        apply("rename", &plan, &f).expect("applied");
        assert_eq!(
            *f.renamed.borrow(),
            vec![("o/ws".to_string(), "ws2".to_string())]
        );

        let mut plan = github_plan();
        check_github(
            &mut plan,
            &fake(vec![("o/ws", "o/ws"), ("o/ws2", "o/other")]),
        )
        .expect("asked");
        assert!(
            plan.refusals[0].contains("is a redirect to o/other"),
            "{:?}",
            plan.refusals
        );
    }
}
