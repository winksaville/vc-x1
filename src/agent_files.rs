//! The set version: the agent-files' own version, read from the
//! workspace the command runs in.
//!
//! The set's version-of-record is an empty file,
//! `agent-data/agent-files-vX.Y.Z{-suffix}`, whose name is the
//! version (versioning.md's The set's version). It is the workspace's
//! set that is reported, never the set this binary's own repo carried
//! when it was built.
//!
//! - `versions(root)`: the `v...` names under `<root>/agent-data`,
//!   sorted, empty when the directory or the file is missing.
//! - `banner_suffix(root)`: ` (agent-files v0.1.0)` for the run
//!   banner, empty when there is nothing to say.
//! - `report_line(root)`: the `agent-files ...` line of `vc-x1
//!   version`, `none` with the reason when there is no version.
//! - `AgentFilesArgs`: the `agent-files` subcommand group, `version`
//!   printing the bare names one per line, for scripts, `diff`
//!   ([`diff`]) naming what differs from a copy of the set, `copy`
//!   ([`copy`]) making this set that copy, and `size` ([`size`])
//!   counting the set's lines and sliding the table that records
//!   them.
//! - `SetPaths`: the paths `diff` and `copy` take as the set, read
//!   from the source's `file-set.toml` ([`crate::file_set`]) or, for
//!   a copy of the set that has none, the built-in list.
//! - `WorkspaceAgentFiles` / `config_at(root)`: the work side's
//!   `[agent-files.diff]` and `[agent-files.copy]` tables, the
//!   per-workspace defaults for the `diff` and `copy` operands and
//!   their `--custom` choice.

use std::path::Path;
use std::process::ExitCode;

use clap::{Args, Subcommand};
use log::error;

use crate::common;

pub mod copy;
pub mod diff;
pub mod size;

/// The file-name prefix every set version file carries.
const PREFIX: &str = "agent-files-";

/// The set versions recorded under `<work_root>/agent-data`, sorted.
///
/// One entry is the normal state. Several means a bump left both
/// names behind, which the listing shows rather than hides.
pub fn versions(work_root: &Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(work_root.join("agent-data")) else {
        return Vec::new();
    };
    let mut out: Vec<String> = entries
        .flatten()
        .filter_map(|e| e.file_name().to_str().map(str::to_owned))
        .filter_map(|name| name.strip_prefix(PREFIX).map(str::to_owned))
        .filter(|v| v.starts_with('v'))
        .collect();
    out.sort();
    out
}

/// The banner's tail: ` (agent-files v0.1.0)`, or empty outside a
/// workspace and when the workspace has no version file.
pub fn banner_suffix(work_root: Option<&Path>) -> String {
    match work_root.map(versions) {
        Some(vs) if !vs.is_empty() => format!(" (agent-files {})", vs.join(", ")),
        _ => String::new(),
    }
}

/// The `vc-x1 version` line for the set, a `none` with its reason
/// when there is nothing to report.
pub fn report_line(work_root: Option<&Path>) -> String {
    match work_root {
        None => "agent-files none: not in a vc-x1 workspace".to_string(),
        Some(root) => {
            let vs = versions(root);
            if vs.is_empty() {
                format!("agent-files none: no agent-data/{PREFIX}v* file")
            } else {
                format!("agent-files {}", vs.join(", "))
            }
        }
    }
}

/// The paths `diff` and `copy` take as the set, each a file or a
/// directory, a directory standing for every file beneath it.
///
/// Both are read at the path itself on either side, never at a
/// manifest entry's `from`, which names the template a new workspace
/// starts from and not a file two copies of the set share. A
/// manifest's starters are no part of it, their content being each
/// project's own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SetPaths {
    /// Kept identical: compared, and made the same by a copy.
    pub verbatim: Vec<String>,
    /// The project layer: compared and copied only when asked, by
    /// `-c`/`--custom`.
    pub optional: Vec<String>,
    /// The manifest the paths were read from, `None` for the
    /// built-in list.
    pub manifest: Option<std::path::PathBuf>,
}

impl SetPaths {
    /// The built-in list, what the set was before a manifest said:
    /// `AGENTS.md` and `agent-data/`, with `custom.md` on request.
    pub fn builtin() -> Self {
        Self {
            verbatim: vec![diff::AGENTS_MD.to_string(), diff::AGENT_DATA.to_string()],
            optional: vec![diff::CUSTOM_MD.to_string()],
            manifest: None,
        }
    }

    /// The paths of the set in `dir`, the source of a copy or a
    /// diff's first side: its `file-set.toml`'s verbatim and optional
    /// entries, or the built-in list when it has no manifest. A
    /// manifest that does not parse is an error, never the fallback.
    pub fn of(dir: &Path) -> Result<Self, String> {
        let manifest = dir.join(crate::file_set::MANIFEST);
        if !manifest.is_file() {
            return Ok(Self::builtin());
        }
        let set = crate::file_set::load(&manifest)?;
        let of_kind = |kind| -> Vec<String> {
            set.entries
                .iter()
                .filter(|e| e.kind == kind)
                .map(|e| e.path.clone())
                .collect()
        };
        Ok(Self {
            verbatim: of_kind(crate::file_set::Kind::Verbatim),
            optional: of_kind(crate::file_set::Kind::Optional),
            manifest: Some(manifest),
        })
    }

    /// The paths compared or copied: the verbatim ones, and the
    /// optional ones with `custom`.
    pub fn taken(&self, custom: bool) -> Vec<&str> {
        let optional = self.optional.iter().filter(|_| custom);
        self.verbatim
            .iter()
            .chain(optional)
            .map(String::as_str)
            .collect()
    }

    /// Whether `file` is one a copy may touch.
    pub fn covers(&self, file: &str, custom: bool) -> bool {
        self.taken(custom)
            .iter()
            .any(|path| crate::file_set::covers(path, file))
    }

    /// Where the list came from, for a command's header.
    pub fn described(&self) -> String {
        match &self.manifest {
            Some(path) => format!("the set by {}", path.display()),
            None => format!(
                "the built-in set, the source holding no {}",
                crate::file_set::MANIFEST
            ),
        }
    }
}

/// One command's table, `[agent-files.diff]` or
/// `[agent-files.copy]`: the default `DIR` operand and the
/// default `--custom` choice, each `None` when the key is absent.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct CommandDefaults {
    /// `dir`: a directory holding a copy of the set, as written,
    /// relative to the config file's directory.
    pub dir: Option<String>,
    /// `custom`: compare or copy custom.md with the rest.
    pub custom: Option<bool>,
}

/// The work side's `[agent-files.*]` tables.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct WorkspaceAgentFiles {
    pub diff: CommandDefaults,
    pub copy: CommandDefaults,
}

/// Read the `[agent-files.diff]` and `[agent-files.copy]` tables
/// of the config at `root`. No config, or no tables, is the
/// default, and a `custom` that is not a bare `true` or `false` is
/// an error naming the key, since a malformed config is fatal rather
/// than silently ignored.
pub fn config_at(root: &Path) -> Result<WorkspaceAgentFiles, Box<dyn std::error::Error>> {
    let Some(cfg) = crate::config_md::load(root)? else {
        return Ok(WorkspaceAgentFiles::default());
    };
    let get = |key: &str| crate::toml_simple::toml_get(&cfg.map, key);
    let parse_bool = |key: &str| -> Result<Option<bool>, Box<dyn std::error::Error>> {
        match get(key).map(String::as_str) {
            None => Ok(None),
            Some("true") => Ok(Some(true)),
            Some("false") => Ok(Some(false)),
            Some(other) => Err(format!(
                "{key}: invalid bool {other:?}: expected true or false, unquoted"
            )
            .into()),
        }
    };
    Ok(WorkspaceAgentFiles {
        diff: CommandDefaults {
            dir: get("agent-files.diff.dir").cloned(),
            custom: parse_bool("agent-files.diff.custom")?,
        },
        copy: CommandDefaults {
            dir: get("agent-files.copy.dir").cloned(),
            custom: parse_bool("agent-files.copy.custom")?,
        },
    })
}

/// CLI args for the `agent-files` group.
#[derive(Args, Debug)]
pub struct AgentFilesArgs {
    #[command(subcommand)]
    pub command: AgentFilesCommand,
}

/// The `agent-files` subcommands.
#[derive(Subcommand, Debug)]
pub enum AgentFilesCommand {
    /// Print the workspace's set version, bare, one per line
    #[command(
        long_about = "Print the workspace's agent-files set version, the name of\n\
        its agent-data/agent-files-vX.Y.Z file with the prefix\n\
        removed, one per line when a bump left several. Fails with a\n\
        message when there is none: outside a vc-x1 workspace, or in\n\
        one without the file."
    )]
    Version,

    /// Name the set files that differ between two copies of the set
    #[command(
        long_about = "Compare two copies of the agent-files set, AGENTS.md and\n\
        agent-data/, one line per file: same, differs, only in A, or\n\
        only in B. custom.md is reported as the project layer unless\n\
        -c/--custom compares it. A defaults to the config's\n\
        agent-files.diff.dir, else family.template, relative to the\n\
        config file's directory, and B to this workspace.\n\n\
        With one operand it is A, and B is this workspace: `diff ../x`\n\
        compares ../x against here. Give both to compare the other way,\n\
        or two copies from anywhere. Exits non-zero when anything\n\
        differs, as diff does."
    )]
    Diff(diff::DiffArgs),

    /// Make DST's set a copy of SRC's, uncommitted
    #[command(
        long_about = "Copy the set in SRC over the one in DST: AGENTS.md and\n\
        agent-data/, deletions included, never TODO.md, and custom.md\n\
        only with -c/--custom. SRC defaults to the config's\n\
        agent-files.copy.dir, else family.template, and DST to this\n\
        workspace.\n\n\
        With one operand it is SRC, and DST is this workspace: `copy\n\
        ../x` copies from ../x into here. Give both to send this\n\
        workspace's set somewhere, `copy . ../x`. Prints both ends and\n\
        each step, refuses a DST whose jj working copy already changes\n\
        the set, and leaves the result uncommitted for review."
    )]
    Copy(copy::CopyArgs),

    /// Count the set's lines, and slide the table that records them
    #[command(
        long_about = "Count the set's markdown, AGENTS.md and agent-data/*.md, one\n\
        line per file and a total. custom.md is one workspace's, not\n\
        the set's, so it is not counted, and the version marker is not\n\
        markdown, so it takes no row. agent-data/rationale.md is\n\
        counted, its number shown in angle brackets and left out of the\n\
        total, being the rules' why rather than a rule.\n\n\
        Then the per-file table in notes/agent-files-size.md, the one\n\
        headed `| File |`, gets a new leftmost column labelled by the\n\
        set's version file and loses its rightmost one, so the window\n\
        keeps its width. A label already leftmost is that version\n\
        counted again: its column is taken anew in place, and when it\n\
        holds the count already, nothing changes and the run says so.\n\
        Dry-run by default: --no-dry-run writes it.\n\
        DIR defaults to this workspace, --file names another notes\n\
        file, and --label names a column the version file cannot,\n\
        written --label=TEXT when the label opens on a `-`."
    )]
    Size(size::SizeArgs),
}

impl AgentFilesArgs {
    /// Run the chosen subcommand against the workspace found from
    /// the current directory.
    pub fn run(&self) -> ExitCode {
        match &self.command {
            AgentFilesCommand::Version => {
                let root = common::find_workspace_root();
                let vs = root.as_deref().map(versions).unwrap_or_default(); // OK: no root, no versions
                if vs.is_empty() {
                    error!("agent-files version: {}", report_line(root.as_deref()));
                    return ExitCode::FAILURE;
                }
                for v in vs {
                    println!("{v}");
                }
                ExitCode::SUCCESS
            }
            AgentFilesCommand::Diff(args) => args.run(),
            AgentFilesCommand::Copy(args) => args.run(),
            AgentFilesCommand::Size(args) => args.run(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fresh work root under the test tmp root, with `agent-data`
    /// holding the given version files.
    fn root_with(tag: &str, files: &[&str]) -> std::path::PathBuf {
        let root =
            crate::test_tmp_root::resolve_tmp_root().join(format!("vc_x1_agent_files_{tag}"));
        let _ = std::fs::remove_dir_all(&root);
        let data = root.join("agent-data");
        std::fs::create_dir_all(&data).expect("mkdir agent-data");
        for f in files {
            std::fs::write(data.join(f), "").expect("write version file");
        }
        root
    }

    /// The one-file case is the whole feature: the banner's tail and
    /// the report line both carry the name with the prefix removed.
    #[test]
    fn one_version_file_is_reported_everywhere() {
        let root = root_with("one", &["agent-files-v0.1.0", "prose.md"]);
        assert_eq!(versions(&root), vec!["v0.1.0".to_string()]);
        assert_eq!(banner_suffix(Some(&root)), " (agent-files v0.1.0)");
        assert_eq!(report_line(Some(&root)), "agent-files v0.1.0");
    }

    /// Two files show as two, sorted, so a half-done bump is visible
    /// rather than resolved by a guess.
    #[test]
    fn several_version_files_are_all_shown() {
        let root = root_with("many", &["agent-files-v0.1.0-2", "agent-files-v0.1.0-1"]);
        assert_eq!(
            banner_suffix(Some(&root)),
            " (agent-files v0.1.0-1, v0.1.0-2)"
        );
        assert_eq!(report_line(Some(&root)), "agent-files v0.1.0-1, v0.1.0-2");
    }

    /// A config carrying both tables reads back typed, one carrying
    /// neither is the default, and a `custom` that is not a bare
    /// bool is an error naming the key.
    #[test]
    fn config_tables_read_back_typed() {
        let write = |tag: &str, fences: &str| {
            let root = root_with(tag, &[]);
            std::fs::write(
                root.join(crate::config_md::VC_CONFIG_MD),
                format!("```toml\n[repos]\nwork = \".\"\n```\n{fences}"),
            )
            .expect("write config");
            root
        };
        let both = write(
            "cfg-both",
            "```toml\n[agent-files.diff]\ndir = \"../peer\"\ncustom = true\n\n\
             [agent-files.copy]\ndir = \"../tpl/work\"\ncustom = false\n```\n",
        );
        assert_eq!(
            config_at(&both).unwrap(),
            WorkspaceAgentFiles {
                diff: CommandDefaults {
                    dir: Some("../peer".to_string()),
                    custom: Some(true),
                },
                copy: CommandDefaults {
                    dir: Some("../tpl/work".to_string()),
                    custom: Some(false),
                },
            }
        );
        let none = write("cfg-none", "");
        assert_eq!(config_at(&none).unwrap(), WorkspaceAgentFiles::default());
        assert_eq!(
            config_at(&root_with("cfg-absent", &[])).unwrap(),
            WorkspaceAgentFiles::default()
        );
        let bad = write(
            "cfg-bad",
            "```toml\n[agent-files.copy]\ncustom = \"yes\"\n```\n",
        );
        let err = config_at(&bad).unwrap_err().to_string();
        assert!(err.contains("agent-files.copy.custom"), "{err}");
        assert!(err.contains("\"yes\""), "{err}");
    }

    /// No workspace, or a workspace without the file: the banner says
    /// nothing and the report line says why.
    #[test]
    fn none_is_silent_in_the_banner_and_explained_in_the_report() {
        assert_eq!(banner_suffix(None), "");
        assert_eq!(
            report_line(None),
            "agent-files none: not in a vc-x1 workspace"
        );
        let root = root_with("empty", &["prose.md"]);
        assert_eq!(banner_suffix(Some(&root)), "");
        assert_eq!(
            report_line(Some(&root)),
            "agent-files none: no agent-data/agent-files-v* file"
        );
        let bare = root_with("no-dir", &[]);
        std::fs::remove_dir_all(bare.join("agent-data")).expect("rm agent-data");
        assert_eq!(banner_suffix(Some(&bare)), "");
    }
}
