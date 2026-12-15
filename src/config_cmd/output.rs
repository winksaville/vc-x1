//! `-o`, the file a `config` verb writes in place of stdout, shared by
//! `current`, `default`, and `merge`.
//!
//! - One config: `-o PATH` writes PATH, or, when PATH is a directory or
//!   ends in `/`, the config's own name in it.
//! - Several configs: PATH is a directory, made when missing, each
//!   config written under its own name, `work.md`, `agent.md`, and
//!   `user.toml` ([`Doc::file_name`]), so two runs into two directories
//!   compare whole, `meld tmp/current tmp/merge`.
//! - A file that exists is refused unless `--force`, and a config's own
//!   file always, since rewriting a live config is `config update`'s.
//!   Nothing is written until every target is checked.

use std::path::{Path, PathBuf};

use clap::{Args, ValueHint};
use log::info;

use crate::common::{bot_repo_path, find_workspace_root};
use crate::config_md::vc_config_path;

/// The output flags each printing verb flattens in.
#[derive(Args, Debug, Clone, Default, PartialEq)]
pub struct OutputArgs {
    /// Write to PATH in place of stdout: the file for one config, or a
    /// directory, a file each, `work.md`, `agent.md`, `user.toml`
    #[arg(short = 'o', long, value_name = "PATH", value_hint = ValueHint::AnyPath)]
    pub output: Option<PathBuf>,

    /// Replace a file `-o` names that exists, never a config's own
    #[arg(long, requires = "output")]
    pub force: bool,
}

/// One file a verb prints: its name in a directory, its text, and the
/// config file it was read from, if any.
pub struct Doc {
    pub file_name: String,
    pub text: String,
    pub source: Option<PathBuf>,
}

/// Write `docs` where `out` says, `verb` naming the command in its
/// messages, each file written said on stdout.
pub fn write_docs(
    verb: &str,
    out: &OutputArgs,
    docs: &[Doc],
) -> Result<(), Box<dyn std::error::Error>> {
    let Some(path) = &out.output else {
        return Err(format!("config {verb}: no -o to write to").into());
    };
    if docs.is_empty() {
        return Err(format!("config {verb}: no config to write").into());
    }
    let dir_form = is_dir_form(path, docs.len());
    let targets: Vec<PathBuf> = if dir_form {
        docs.iter().map(|d| path.join(&d.file_name)).collect()
    } else {
        vec![path.clone()]
    };
    for (i, t) in targets.iter().enumerate() {
        if targets[..i].contains(t) {
            return Err(format!(
                "config {verb}: two configs would both be written to {}",
                t.display()
            )
            .into());
        }
    }
    let protected = protected_files(docs);
    for t in &targets {
        if !t.exists() {
            continue;
        }
        if t.is_dir() {
            return Err(format!("config {verb}: {} is a directory", t.display()).into());
        }
        let canon = t.canonicalize()?;
        if protected.contains(&canon) {
            return Err(format!(
                "config {verb}: {} is a config's own file, which `-o` never writes: rewriting a \
                 config is `config update`'s",
                t.display()
            )
            .into());
        }
        if !out.force {
            return Err(format!(
                "config {verb}: {} exists: give --force to replace it",
                t.display()
            )
            .into());
        }
    }
    if dir_form {
        std::fs::create_dir_all(path)
            .map_err(|e| format!("config {verb}: {}: {e}", path.display()))?;
    }
    for (doc, t) in docs.iter().zip(&targets) {
        let mut text = doc.text.clone();
        if !text.ends_with('\n') {
            text.push('\n');
        }
        std::fs::write(t, text).map_err(|e| format!("config {verb}: {}: {e}", t.display()))?;
        info!("config {verb}: wrote {}", t.display());
    }
    Ok(())
}

/// Every config's own file, canonical: the workspace's two, the user
/// config, and each doc's source, which `-o` never writes.
fn protected_files(docs: &[Doc]) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = docs.iter().filter_map(|d| d.source.clone()).collect();
    if let Some(root) = find_workspace_root() {
        files.extend(vc_config_path(&root).ok().flatten());
        if let Ok(Some(bot)) = bot_repo_path(&root) {
            files.extend(vc_config_path(&bot).ok().flatten());
        }
    }
    files.extend(crate::config::config_path().ok());
    files.iter().filter_map(|p| p.canonicalize().ok()).collect()
}

/// Whether `-o path` names a directory for `count` docs: always for
/// several, and for one when it is a directory or ends in `/`.
fn is_dir_form(path: &Path, count: usize) -> bool {
    count > 1 || path.is_dir() || path.to_string_lossy().ends_with('/')
}

#[cfg(test)]
mod tests {
    use super::*;

    fn doc(name: &str, text: &str) -> Doc {
        Doc {
            file_name: name.into(),
            text: text.into(),
            source: None,
        }
    }

    fn out(path: &Path, force: bool) -> OutputArgs {
        OutputArgs {
            output: Some(path.to_path_buf()),
            force,
        }
    }

    /// One config writes the path, several a directory of files, made
    /// when missing, and an existing file is replaced only with
    /// `--force`, a config's own file never.
    #[test]
    fn writes_a_file_or_a_directory() {
        let dir = crate::test_tmp_root::resolve_tmp_root().join("vc_x1_config_output");
        std::fs::remove_dir_all(&dir).ok();
        std::fs::create_dir_all(&dir).unwrap();

        let one = dir.join("one.md");
        write_docs("default", &out(&one, false), &[doc("work.md", "w")]).unwrap();
        assert_eq!(std::fs::read_to_string(&one).unwrap(), "w\n");
        let err = write_docs("default", &out(&one, false), &[doc("work.md", "x")]).unwrap_err();
        assert!(err.to_string().contains("give --force"), "{err}");
        write_docs("default", &out(&one, true), &[doc("work.md", "x\n")]).unwrap();
        assert_eq!(std::fs::read_to_string(&one).unwrap(), "x\n");

        let many = dir.join("many");
        let docs = [doc("work.md", "w"), doc("user.toml", "u")];
        write_docs("merge", &out(&many, false), &docs).unwrap();
        assert_eq!(
            std::fs::read_to_string(many.join("work.md")).unwrap(),
            "w\n"
        );
        assert_eq!(
            std::fs::read_to_string(many.join("user.toml")).unwrap(),
            "u\n"
        );

        // An existing directory, or a trailing `/`, takes the name.
        write_docs("merge", &out(&many, true), &[doc("agent.md", "a")]).unwrap();
        assert!(many.join("agent.md").exists());
        let slash = PathBuf::from(format!("{}/", dir.join("new").display()));
        assert!(is_dir_form(&slash, 1));
        write_docs("merge", &out(&slash, false), &[doc("agent.md", "a")]).unwrap();
        assert!(dir.join("new").join("agent.md").exists());

        let own = dir.join("own.md");
        std::fs::write(&own, "mine").unwrap();
        let mut d = doc("work.md", "over");
        d.source = Some(own.clone());
        let err = write_docs("current", &out(&own, true), &[d]).unwrap_err();
        assert!(err.to_string().contains("a config's own file"), "{err}");
        assert_eq!(std::fs::read_to_string(&own).unwrap(), "mine");

        let err = write_docs(
            "current",
            &out(&dir.join("twice"), false),
            &[doc("a.md", "1"), doc("a.md", "2")],
        )
        .unwrap_err();
        assert!(err.to_string().contains("would both be written"), "{err}");
        std::fs::remove_dir_all(&dir).ok();
    }
}
