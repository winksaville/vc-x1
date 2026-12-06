//! The build's provenance, `XTASK_BUILD_COMMIT` and `XTASK_BUILD_STATE`,
//! read through `jj`: the commit id of `@-`, and `clean` when `@` is
//! empty, so the build is exactly that commit's tree, else `dirty`.
//!
//! A commit id changes with every rewrite, a squash's among them, so
//! each build of a review names the commit it was made from, and the
//! commit approved is the one tested. A build from a dirty `@` names a
//! commit that does not hold what was built, so `install` refuses it.
//!
//! A workspace's `build.rs` may read them, to compile
//! `<version>+<commit>` into a banner, say, `.dirty` after it for a
//! dirty build, rerunning when they change, so every task that runs
//! cargo sets the same values and none recompiles for another. A
//! workspace that reads them not is untouched.
//!
//! - A workspace with no jj repo, or a machine with no `jj`, has none,
//!   quietly, its `build.rs` left to read git's `HEAD` itself.
//! - A jj repo whose provenance cannot be read is a warning, and the
//!   build carries none.

use std::path::Path;
use std::process::Command;

use crate::util::command;

/// The variable carrying the build's commit id to cargo.
pub const COMMIT_VAR: &str = "XTASK_BUILD_COMMIT";

/// The variable carrying the build's state to cargo, `clean` or
/// `dirty`.
pub const STATE_VAR: &str = "XTASK_BUILD_STATE";

/// The template `jj log` reads the provenance with: whether `@` is
/// empty, then its parents' commit ids.
const TEMPLATE: &str =
    r#"if(empty, "empty", "edits") ++ " " ++ parents.map(|c| c.commit_id()).join(" ")"#;

/// What a build is made from.
#[derive(Debug, PartialEq, Eq)]
pub struct Provenance {
    /// The full commit id of `@-`, `@`'s first parent.
    pub commit: String,
    /// Whether `@` held edits, compiled too, so the build is not
    /// exactly `commit`'s tree.
    pub dirty: bool,
}

impl Provenance {
    /// Read the provenance of the work repo at `root`, none with no jj
    /// repo or no `jj`, and a warning with none when jj fails.
    pub fn read(root: &Path) -> Option<Provenance> {
        if !root.join(".jj").is_dir() {
            return None;
        }
        let out = command("jj")
            .arg("-R")
            .arg(root)
            .args([
                "--color",
                "never",
                "--no-pager",
                "log",
                "-r",
                "@",
                "--no-graph",
            ])
            .args(["-T", TEMPLATE])
            .output();
        let read = match out {
            Ok(out) if out.status.success() => parse(&String::from_utf8_lossy(&out.stdout)),
            Ok(out) => Err(format!(
                "jj failed: {}",
                String::from_utf8_lossy(&out.stderr).trim()
            )),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return None,
            Err(e) => Err(format!("jj did not run: {e}")),
        };
        match read {
            Ok(p) => Some(p),
            Err(e) => {
                eprintln!("xtask: warning: the provenance: {e}, so the build carries no commit");
                None
            }
        }
    }

    /// The state's word, `clean` or `dirty`.
    pub fn state(&self) -> &'static str {
        match self.dirty {
            true => "dirty",
            false => "clean",
        }
    }

    /// The commit's first twelve hex digits, and `.dirty` after them
    /// for a dirty build, as the banner prints it.
    pub fn short(&self) -> String {
        let short = &self.commit[..self.commit.len().min(12)];
        match self.dirty {
            true => format!("{short}.dirty"),
            false => short.to_string(),
        }
    }

    /// Put the variables in `cmd`'s environment.
    pub fn set_env(&self, cmd: &mut Command) {
        cmd.env(COMMIT_VAR, &self.commit);
        cmd.env(STATE_VAR, self.state());
    }
}

/// The provenance in `jj log`'s output for [`TEMPLATE`]: `@`'s first
/// parent's commit id, clean when `@` is empty and dirty when it holds
/// edits, refused when an empty `@` has more or fewer parents than one,
/// since its tree is then no one commit's.
fn parse(out: &str) -> Result<Provenance, String> {
    let mut words = out.split_whitespace();
    let dirty = match words.next() {
        Some("edits") => true,
        Some("empty") => false,
        _ => return Err(format!("jj printed '{}', not a state", out.trim())),
    };
    let parents: Vec<&str> = words.collect();
    let commit = match (dirty, parents.as_slice()) {
        (true, [first, ..]) => first,
        (false, [parent]) => parent,
        (true, []) => return Err("`@` has no parent".to_string()),
        (false, _) => {
            return Err(format!(
                "`@` is empty and has {} parents, not one",
                parents.len()
            ));
        }
    };
    match is_commit_id(commit) {
        true => Ok(Provenance {
            commit: commit.to_string(),
            dirty,
        }),
        false => Err(format!("jj printed '{commit}', not a commit id")),
    }
}

/// True for a full git commit id: 40 lowercase hex digits.
fn is_commit_id(s: &str) -> bool {
    s.len() == 40
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The provenance is `@`'s first parent's commit id, clean when `@`
    /// is empty and dirty when it holds edits, so a squash, which
    /// rewrites `@-`, gives the next build a commit of its own. An empty
    /// merge, a missing parent, and anything not a commit id are refused,
    /// saying what jj printed.
    #[test]
    fn the_provenance_is_the_commit_being_built() {
        let first = "0123456789abcdef0123456789abcdef01234567";
        let second = "fedcba9876543210fedcba9876543210fedcba98";
        let clean = parse(&format!("empty {first}\n")).unwrap();
        assert_eq!((clean.commit.as_str(), clean.state()), (first, "clean"));
        assert_eq!(clean.short(), "0123456789ab");
        let dirty = parse(&format!("edits {first} {second}")).unwrap();
        assert_eq!(
            (dirty.commit.as_str(), dirty.state()),
            (first, "dirty"),
            "edits name the first parent, dirty"
        );
        assert_eq!(dirty.short(), "0123456789ab.dirty");
        let merge = parse(&format!("empty {first} {second}")).unwrap_err();
        assert!(merge.contains("2 parents"), "{merge}");
        assert!(parse("empty").unwrap_err().contains("0 parents"));
        assert!(parse("edits").unwrap_err().contains("no parent"));
        let bad = parse("edits kmrqxyzwuvts").unwrap_err();
        assert!(bad.contains("not a commit id"), "{bad}");
        assert!(parse("").unwrap_err().contains("not a state"));
    }
}
