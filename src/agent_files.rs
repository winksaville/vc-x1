//! The set version: the agent-files' own version, read from the
//! workspace the command runs in.
//!
//! The set's version-of-record is `agent-data/agent-files.toml`
//! ([`VERSION_FILE`]), which holds the version and the lowest `vc` that the
//! set needs (versioning.md's The set's version). It is the workspace's
//! set that is reported, never the set this binary's own repo carried
//! when it was built.
//!
//! - A set from before `v0.3.5` has an empty file in its place,
//!   `agent-data/agent-files-vX.Y.Z{-suffix}`, whose name is the version.
//!   It is read when there is no `agent-files.toml`, and needs no `vc`.
//! - `versions(root)`: the version, or the `v...` names of the older form,
//!   sorted, empty when there is neither.
//! - `warning(root)`: what a run warns of, a `vc` older than the set needs,
//!   or a file that does not read. It stops nothing: the commands that an
//!   older `vc` lacks are refused by clap, and the rest do no harm.
//! - `banner_suffix(root)`: ` (agent-files v0.1.0)` for the run
//!   banner, empty when there is nothing to say.
//! - `report_line(root)`: the `agent-files ...` line of `vc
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

use std::path::Path;
use std::process::ExitCode;

use clap::{Args, Subcommand};
use log::error;

use crate::common;

pub mod copy;
pub mod diff;
pub mod size;

/// The file that holds the set's version and the lowest `vc` it needs,
/// under the work root.
pub const VERSION_FILE: &str = "agent-data/agent-files.toml";

/// The file-name prefix of the older form, an empty file named for the
/// version.
const PREFIX: &str = "agent-files-";

/// What a [`VERSION_FILE`] says.
#[derive(Debug, PartialEq, Eq)]
struct SetVersion {
    version: String,
    /// The lowest `vc` that has the commands the set names.
    needs: Option<String>,
}

/// Read the text of a [`VERSION_FILE`], an error saying what is wrong
/// with it. A key it does not know is a later `vc`'s, and is left alone.
fn parse(text: &str) -> Result<SetVersion, String> {
    let doc: toml_edit::DocumentMut = text
        .parse()
        .map_err(|e: toml_edit::TomlError| e.message().to_string())?;
    let get = |key: &str| match doc.get(key) {
        None => Ok(None),
        Some(item) => match item.as_str() {
            Some(value) => Ok(Some(value.to_string())),
            None => Err(format!("`{key}` is not a string")),
        },
    };
    let version = get("version")?.ok_or("it has no `version`")?;
    if !version.starts_with('v') {
        return Err(format!(
            "`version` is {version:?}, and a set's version starts with a `v`"
        ));
    }
    Ok(SetVersion {
        version,
        needs: get("min-vc-version")?,
    })
}

/// The [`VERSION_FILE`] under `work_root`, `None` when there is none.
fn version_file(work_root: &Path) -> Option<Result<SetVersion, String>> {
    match std::fs::read_to_string(work_root.join(VERSION_FILE)) {
        Ok(text) => Some(parse(&text)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => Some(Err(e.to_string())),
    }
}

/// What a run in the workspace at `work_root` warns of: that this `vc` is
/// older than its set needs, or that the set's [`VERSION_FILE`] does not
/// read. `None` when neither is so.
pub fn warning(work_root: Option<&Path>) -> Option<String> {
    warning_for(env!("CARGO_PKG_VERSION"), work_root?)
}

/// [`warning`], for the `vc` whose version is `running`.
fn warning_for(running: &str, work_root: &Path) -> Option<String> {
    let file = work_root.join(VERSION_FILE);
    let set = match version_file(work_root)? {
        Ok(set) => set,
        Err(why) => return Some(format!("{}: {why}", file.display())),
    };
    let needs = set.needs?;
    match crate::min_version::is_at_least(running, &needs) {
        Some(true) => None,
        Some(false) => Some(format!(
            "the agent-files here, {}, need vc {needs} or later, and this is vc {running}: \
             install vc {needs} or later",
            set.version
        )),
        None => Some(format!(
            "{}: `min-vc-version` is {needs:?}, which is not a version of three numbers",
            file.display()
        )),
    }
}

/// The set versions recorded under `<work_root>/agent-data`: the one in
/// the [`VERSION_FILE`], or the names of the older form, sorted.
///
/// One entry is the normal state. Several, of the older form, means a
/// bump left both names behind, which the listing shows rather than hides.
pub fn versions(work_root: &Path) -> Vec<String> {
    match version_file(work_root) {
        Some(Ok(set)) => return vec![set.version],
        Some(Err(_)) => return Vec::new(),
        None => {}
    }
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

/// The `vc version` line for the set, a `none` with its reason
/// when there is nothing to report.
pub fn report_line(work_root: Option<&Path>) -> String {
    match work_root {
        None => "agent-files none: not in a vc-x1 workspace".to_string(),
        Some(root) => {
            let vs = versions(root);
            if vs.is_empty() {
                match version_file(root) {
                    Some(Err(why)) => format!("agent-files none: {VERSION_FILE}: {why}"),
                    _ => format!("agent-files none: no {VERSION_FILE}"),
                }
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
        long_about = "Print the workspace's agent-files set version, the `version`\n\
        in its agent-data/agent-files.toml. Fails with a message when\n\
        there is none: outside a vc-x1 workspace, or in one without the\n\
        file.\n\n\
        The file's `min-vc-version` is the lowest vc that the set needs,\n\
        and every command of an older one warns. A set from before\n\
        v0.3.5 has an empty file named for its version,\n\
        agent-data/agent-files-vX.Y.Z, which is read when the other is\n\
        not there."
    )]
    Version,

    /// Name the set files that differ between two copies of the set
    #[command(
        long_about = "Compare two copies of the agent-files set, the files that A's\n\
        file-set.toml lists, or with none AGENTS.md and agent-data/,\n\
        one line per file: same, differs, only in A, or only in B. custom.md is reported as the project layer unless\n\
        -c/--custom compares it. Both directories are required, `.`\n\
        naming this one: `diff ../x .` compares ../x against here.\n\
        Exits non-zero when anything differs, as diff does."
    )]
    Diff(diff::DiffArgs),

    /// Make DST's set a copy of SRC's, left in @ for review
    #[command(
        long_about = "Copy the set in SRC over the one in DST: the files that SRC's\n\
        file-set.toml lists, or with none AGENTS.md and agent-data/,\n\
        deletions included, never TODO.md, and custom.md only with\n\
        -c/--custom. Both directories are required, `.`\n\
        naming this one: `copy ../x .` copies from ../x into here, and\n\
        `copy . ../x` sends this set there. Prints both ends and\n\
        each step, refuses a DST whose jj working copy already changes\n\
        the set, and leaves the result in @ for review."
    )]
    Copy(copy::CopyArgs),

    /// Count the set's lines, and slide the table that records them
    #[command(
        long_about = "Count the set's markdown, AGENTS.md and agent-data/*.md, one\n\
        line per file and a total. custom.md is one workspace's, not\n\
        the set's, so it is not counted, and the version file is not\n\
        markdown, so it takes no row. agent-data/rationale.md is\n\
        counted, its number shown in angle brackets and left out of the\n\
        total, being the rules' why rather than a rule.\n\n\
        Then the per-file table in notes/agent-files-size.md, the one\n\
        headed `| File |`, gets a new leftmost column labelled by the\n\
        set's version file and loses its rightmost one, so the window\n\
        keeps its width. A table of fewer than three columns grows. A label already leftmost is that version\n\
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

    /// A root whose [`VERSION_FILE`] is `text`.
    fn root_of(tag: &str, text: &str) -> std::path::PathBuf {
        let root = root_with(tag, &["agent-files-v0.1.0"]);
        std::fs::write(root.join(VERSION_FILE), text).expect("write the file");
        root
    }

    /// The version in the file is reported everywhere, over an older file's
    /// name beside it.
    #[test]
    fn the_file_holds_the_version() {
        let root = root_of(
            "toml",
            "version = \"v0.3.5-4\"\nmin-vc-version = \"0.87.26\"\n",
        );
        assert_eq!(versions(&root), ["v0.3.5-4"]);
        assert_eq!(banner_suffix(Some(&root)), " (agent-files v0.3.5-4)");
        assert_eq!(report_line(Some(&root)), "agent-files v0.3.5-4");
    }

    /// A `vc` older than the set needs is warned of, with both versions, and
    /// one that is the version, a later one, or a dev build of it is not. A
    /// set that names no minimum, one of the older form among them, needs
    /// none.
    #[test]
    fn an_older_vc_is_warned_of() {
        let root = root_of(
            "needs",
            "version = \"v0.3.5\"\nmin-vc-version = \"0.87.26\"\n",
        );
        for running in ["0.87.26", "0.87.26-2", "0.88.0", "1.0.0"] {
            assert_eq!(warning_for(running, &root), None, "{running}");
        }
        let said = warning_for("0.87.25", &root).expect("older");
        for part in ["v0.3.5", "need vc 0.87.26 or later", "this is vc 0.87.25"] {
            assert!(said.contains(part), "{part}: {said}");
        }
        let none = root_of("needs-none", "version = \"v0.3.5\"\nother = 1\n");
        assert_eq!(warning_for("0.1.0", &none), None);
        let older = root_with("needs-older", &["agent-files-v0.3.3"]);
        assert_eq!(warning_for("0.1.0", &older), None);
        assert_eq!(warning(None), None);
    }

    /// A file that does not read is warned of by its name, and has no
    /// version, the older file beside it not answering for it.
    #[test]
    fn a_file_that_does_not_read_is_warned_of() {
        for (tag, text, why) in [
            ("bad-toml", "version = ", "agent-files.toml: "),
            ("bad-none", "", "no `version`"),
            ("bad-kind", "version = 3", "not a string"),
            ("bad-v", "version = \"0.3.5\"", "starts with a `v`"),
        ] {
            let root = root_of(tag, text);
            let said = warning_for("9.9.9", &root).expect(tag);
            assert!(said.contains(VERSION_FILE) && said.contains(why), "{said}");
            assert_eq!(versions(&root), Vec::<String>::new(), "{tag}");
            assert!(report_line(Some(&root)).contains("none"), "{tag}");
        }
        let root = root_of("bad-min", "version = \"v1.0.0\"\nmin-vc-version = \"new\"");
        let said = warning_for("9.9.9", &root).expect("no version");
        assert!(said.contains("\"new\", which is not a version"), "{said}");
        assert_eq!(versions(&root), ["v1.0.0"]);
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
            "agent-files none: no agent-data/agent-files.toml"
        );
        let bare = root_with("no-dir", &[]);
        std::fs::remove_dir_all(bare.join("agent-data")).expect("rm agent-data");
        assert_eq!(banner_suffix(Some(&bare)), "");
    }
}
