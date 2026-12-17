//! `agent-files diff [A] [B]`: which files of two copies of the set
//! differ, one line per file, names only.
//!
//! - `DiffArgs`: clap surface, the `A` and `B` operands, both
//!   required, and the `-c`/`--custom` flag.
//! - `SetDir`: a set directory checked to exist, shared with `copy`,
//!   where the same pair is its source and destination. `resolve_here`
//!   gives the workspace when no directory is given, for `size`.
//! - `compare`: the union of both sides' set files with each one's
//!   state, the files those `SetPaths` names, listed and compared by
//!   [`crate::file_set`], and `report` renders it. The exit status is non-zero
//!   when anything differs, as `diff`'s is, so a script can ask
//!   "is a re-sync a copy?" without reading.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::Args;
use log::{error, info};

use super::SetPaths;
use crate::file_set::{self, Compared};

/// The set's fixed members beside `agent-data/`.
pub const AGENTS_MD: &str = "AGENTS.md";
/// The project layer, compared only on request.
pub const CUSTOM_MD: &str = "custom.md";
/// The directory whose files are the rest of the set.
pub const AGENT_DATA: &str = "agent-data";

/// CLI args for `agent-files diff`.
#[derive(Args, Debug)]
pub struct DiffArgs {
    /// A directory holding a copy of the set
    #[arg(value_name = "A")]
    pub a: PathBuf,

    /// The other copy, `.` for this one
    #[arg(value_name = "B")]
    pub b: PathBuf,

    /// Compare custom.md like the rest of the set
    #[arg(short = 'c', long = "custom")]
    pub custom: bool,
}

/// One file's state across the two sides.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Same,
    Differs,
    OnlyInA,
    OnlyInB,
    /// custom.md when it is not compared: the project layer.
    ProjectLayer,
}

impl State {
    /// True when the state is a difference a copy would change.
    pub fn differs(self) -> bool {
        matches!(self, State::Differs | State::OnlyInA | State::OnlyInB)
    }

    fn label(self, a: &str, b: &str) -> String {
        match self {
            State::Same => "same".to_string(),
            State::Differs => "differs".to_string(),
            State::OnlyInA => format!("only in {a}"),
            State::OnlyInB => format!("only in {b}"),
            State::ProjectLayer => "project layer, not compared (-c compares it)".to_string(),
        }
    }
}

/// Where a set directory came from, for the header line.
#[derive(Debug, PartialEq, Eq)]
pub enum DirSource {
    Operand,
    Workspace,
}

impl std::fmt::Display for DirSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DirSource::Operand => write!(f, "the operand"),
            DirSource::Workspace => write!(f, "this workspace"),
        }
    }
}

/// A resolved set directory: the path to use, the text it was
/// written as, for the report, and where it came from.
#[derive(Debug, PartialEq, Eq)]
pub struct SetDir {
    pub path: PathBuf,
    pub shown: String,
    pub source: DirSource,
}

impl SetDir {
    fn new(
        path: PathBuf,
        shown: String,
        source: DirSource,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        if !path.is_dir() {
            return Err(format!("set directory '{shown}' ({source}) is not a directory").into());
        }
        Ok(SetDir {
            path,
            shown,
            source,
        })
    }
}

/// A set directory given as an operand: the path as written, which
/// must be a directory.
pub fn operand(p: &Path) -> Result<SetDir, Box<dyn std::error::Error>> {
    SetDir::new(p.to_path_buf(), p.display().to_string(), DirSource::Operand)
}

/// A set directory that defaults to this workspace: the operand as
/// given, else the workspace around the current directory.
pub fn resolve_here(
    root: Option<&Path>,
    operand: Option<&Path>,
) -> Result<SetDir, Box<dyn std::error::Error>> {
    if let Some(p) = operand {
        return SetDir::new(p.to_path_buf(), p.display().to_string(), DirSource::Operand);
    }
    let root = root.ok_or("not in a vc-x1 workspace, and no second directory given")?;
    SetDir::new(
        root.to_path_buf(),
        root.display().to_string(),
        DirSource::Workspace,
    )
}

/// Every set file on either side with its state, sorted by path:
/// the files `paths` names, a directory's at every depth, a missing
/// one simply absent. The optional files ride along as the project
/// layer, after the rest, when they are not compared and either side
/// has one.
pub fn compare(
    a: &Path,
    b: &Path,
    paths: &SetPaths,
    custom: bool,
) -> Result<Vec<(String, State)>, Box<dyn std::error::Error>> {
    let mut out: Vec<(String, State)> = file_set::compare(a, b, &paths.taken(custom))?
        .into_iter()
        .map(|(file, compared)| {
            let state = match compared {
                Compared::Same => State::Same,
                Compared::Differs => State::Differs,
                Compared::OnlyInA => State::OnlyInA,
                Compared::OnlyInB => State::OnlyInB,
            };
            (file, state)
        })
        .collect();
    if !custom {
        let optional: Vec<&str> = paths.optional.iter().map(String::as_str).collect();
        for (file, _) in file_set::compare(a, b, &optional)? {
            out.push((file, State::ProjectLayer));
        }
    }
    Ok(out)
}

/// Render the comparison: one aligned line per file and a summary.
pub fn report(rows: &[(String, State)], a: &str, b: &str) -> String {
    let width = rows.iter().map(|(p, _)| p.len()).max().unwrap_or(0);
    let mut out = String::new();
    for (path, state) in rows {
        out.push_str(&format!("{path:<width$}  {}\n", state.label(a, b)));
    }
    let compared = rows
        .iter()
        .filter(|(_, s)| *s != State::ProjectLayer)
        .count();
    let differing = rows.iter().filter(|(_, s)| s.differs()).count();
    out.push_str(&format!("{differing} of {compared} differ\n"));
    out
}

impl DiffArgs {
    /// Run the comparison. Non-zero when the sets differ, or on an
    /// error.
    pub fn run(&self) -> ExitCode {
        match self.diff() {
            Ok(true) => ExitCode::SUCCESS,
            Ok(false) => ExitCode::FAILURE,
            Err(e) => {
                error!("agent-files diff: {e}");
                ExitCode::FAILURE
            }
        }
    }

    /// Print the report and say whether the sets are the same.
    fn diff(&self) -> Result<bool, Box<dyn std::error::Error>> {
        let a = operand(&self.a)?;
        let b = operand(&self.b)?;
        let custom = self.custom;
        info!("agent-files diff: {} against {}", a.shown, b.shown);
        let paths = SetPaths::of(&a.path)?;
        info!("agent-files diff: {}", paths.described());
        let rows = compare(&a.path, &b.path, &paths, custom)?;
        info!("{}", report(&rows, &a.shown, &b.shown).trim_end());
        Ok(!rows.iter().any(|(_, s)| s.differs()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;

    #[derive(Parser)]
    struct T {
        #[command(flatten)]
        a: DiffArgs,
    }

    /// A set directory under the test tmp root with the given
    /// files, `(relative path, content)`.
    pub(crate) fn set_dir(tag: &str, files: &[(&str, &str)]) -> PathBuf {
        let dir = crate::test_tmp_root::resolve_tmp_root().join(format!("vc_x1_af_diff_{tag}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join(AGENT_DATA)).expect("mkdir");
        for (path, content) in files {
            std::fs::write(dir.join(path), content).expect("write");
        }
        dir
    }

    /// Both operands are required positionals. One operand, a third,
    /// the retired `--from` and `--to`, and `--no-custom` are refused.
    #[test]
    fn flags_parse() {
        let a = T::try_parse_from(["t", "../x", "../y", "-c"]).unwrap().a;
        assert_eq!(a.a, PathBuf::from("../x"));
        assert_eq!(a.b, PathBuf::from("../y"));
        assert!(a.custom);
        let a = T::try_parse_from(["t", "../x", "."]).unwrap().a;
        assert!(!a.custom);
        assert!(T::try_parse_from(["t"]).is_err());
        assert!(T::try_parse_from(["t", "../x"]).is_err());
        assert!(T::try_parse_from(["t", "../x", "../y", "--no-custom"]).is_err());
        assert!(T::try_parse_from(["t", "../x", "../y", "../z"]).is_err());
        assert!(T::try_parse_from(["t", "--from", "../x"]).is_err());
        assert!(T::try_parse_from(["t", "--to", "../y"]).is_err());
    }

    /// An operand must be a directory. `resolve_here` gives the
    /// operand, else the workspace, else an error.
    #[test]
    fn set_dir_resolution() {
        let root = set_dir("root", &[]);
        let peer = set_dir("peer", &[]);
        let d = operand(&peer).unwrap();
        assert_eq!(d.path, peer);
        assert_eq!(d.shown, peer.display().to_string());
        assert_eq!(d.source, DirSource::Operand);
        let err = operand(&root.join("missing-dir")).unwrap_err();
        assert!(err.to_string().contains("not a directory"), "{err}");
        let h = resolve_here(Some(&root), None).unwrap();
        assert_eq!((h.path, h.source), (root.clone(), DirSource::Workspace));
        let h = resolve_here(None, Some(&peer)).unwrap();
        assert_eq!((h.path, h.source), (peer.clone(), DirSource::Operand));
        assert!(resolve_here(None, None).is_err());
    }

    /// Every state appears: same, differs, only on each side, and
    /// custom.md as the project layer until `-c` compares it. The
    /// summary counts what was compared, and the report aligns.
    #[test]
    fn compare_states_and_report() {
        let a = set_dir(
            "a",
            &[
                ("AGENTS.md", "rules\n"),
                ("custom.md", "theirs\n"),
                ("agent-data/a.md", "same\n"),
                ("agent-data/b.md", "new\n"),
                ("agent-data/c.md", "extra\n"),
            ],
        );
        let b = set_dir(
            "b",
            &[
                ("AGENTS.md", "rules\n"),
                ("custom.md", "mine\n"),
                ("agent-data/a.md", "same\n"),
                ("agent-data/b.md", "old\n"),
                ("agent-data/agent-files-v0.1.0", ""),
            ],
        );
        let set = SetPaths::builtin();
        let rows = compare(&a, &b, &set, false).unwrap();
        assert_eq!(
            rows,
            vec![
                ("AGENTS.md".to_string(), State::Same),
                ("agent-data/a.md".to_string(), State::Same),
                ("agent-data/agent-files-v0.1.0".to_string(), State::OnlyInB),
                ("agent-data/b.md".to_string(), State::Differs),
                ("agent-data/c.md".to_string(), State::OnlyInA),
                ("custom.md".to_string(), State::ProjectLayer),
            ]
        );
        let text = report(&rows, "../a", ".");
        let line = |start: &str| {
            text.lines()
                .find(|l| l.starts_with(start))
                .unwrap()
                .to_string()
        };
        assert!(
            line("agent-data/c.md ").ends_with("  only in ../a"),
            "{text}"
        );
        assert!(
            line("agent-data/agent-files-v0.1.0 ").ends_with("  only in ."),
            "{text}"
        );
        assert!(line("custom.md ").contains("  project layer"), "{text}");
        // Aligned: every state starts in the same column.
        let width = "agent-data/agent-files-v0.1.0".len() + 2;
        assert!(line("AGENTS.md ")[width..].starts_with("same"), "{text}");
        assert!(line("custom.md ")[width..].starts_with("project"), "{text}");
        assert!(text.ends_with("3 of 5 differ\n"), "{text}");
        let rows = compare(&a, &b, &set, true).unwrap();
        assert!(rows.contains(&("custom.md".to_string(), State::Differs)));
        assert!(report(&rows, "x", "y").ends_with("4 of 6 differ\n"));
        let rows = compare(&a, &a, &set, true).unwrap();
        assert!(rows.iter().all(|(_, s)| *s == State::Same));
        assert!(report(&rows, "x", "y").ends_with("0 of 5 differ\n"));
        // A directory is compared at every depth.
        std::fs::create_dir_all(a.join("agent-data/deep")).unwrap();
        std::fs::write(a.join("agent-data/deep/d.md"), "deep\n").unwrap();
        let rows = compare(&a, &b, &set, false).unwrap();
        assert!(rows.contains(&("agent-data/deep/d.md".to_string(), State::OnlyInA)));
    }
}
