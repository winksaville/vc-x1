//! The build's provenance, `XTASK_BUILD_CHANGE`, read through `jj`:
//! the change id of the commit the build is of, `@`'s when `@` holds
//! edits, else `@-`'s.
//!
//! A commit keeps the working copy's change id, so a build made before
//! a commit and one made after it carry the same value, and cargo
//! rebuilds nothing: the bytes a validation recorded before the commit
//! are the bytes an install after it copies. A commit id or a
//! clean-or-dirty state would change with the commit and rebuild.
//!
//! A workspace's `build.rs` may read it, to compile `<version>+<change>`
//! into a banner, say, rerunning when it changes, so every task that
//! runs cargo sets the same value and none recompiles for another. A
//! workspace that reads it not is untouched.
//!
//! - A workspace with no jj repo, or a machine with no `jj`, has none,
//!   quietly, its `build.rs` left to read git's `HEAD` itself.
//! - A jj repo whose provenance cannot be read is a warning, and the
//!   build carries none.

use std::path::Path;
use std::process::Command;

use crate::util::command;

/// The variable carrying the build's change id to cargo.
pub const CHANGE_VAR: &str = "XTASK_BUILD_CHANGE";

/// The template `jj log` reads the provenance with: whether `@` is
/// empty, `@`'s change id, then its parents'.
const TEMPLATE: &str = r#"if(empty, "empty", "edits") ++ " " ++ change_id ++ " " ++ parents.map(|c| c.change_id()).join(" ")"#;

/// What a build is made from.
#[derive(Debug, PartialEq, Eq)]
pub struct Provenance {
    /// The full change id of the commit the build is of.
    pub change: String,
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
                eprintln!("xtask: warning: the provenance: {e}, so the build carries no change id");
                None
            }
        }
    }

    /// Put the variable in `cmd`'s environment.
    pub fn set_env(&self, cmd: &mut Command) {
        cmd.env(CHANGE_VAR, &self.change);
    }
}

/// The provenance in `jj log`'s output for [`TEMPLATE`]: `@`'s change
/// id when it holds edits, else its one parent's, refused when an empty
/// `@` has more or fewer parents than one.
fn parse(out: &str) -> Result<Provenance, String> {
    let mut words = out.split_whitespace();
    let edits = match words.next() {
        Some("edits") => true,
        Some("empty") => false,
        _ => return Err(format!("jj printed '{}', not a state", out.trim())),
    };
    let own = words
        .next()
        .ok_or_else(|| format!("jj printed '{}', no change id", out.trim()))?;
    let parents: Vec<&str> = words.collect();
    let change = match (edits, parents.as_slice()) {
        (true, _) => own,
        (false, [parent]) => parent,
        (false, _) => {
            return Err(format!(
                "`@` is empty and has {} parents, not one",
                parents.len()
            ));
        }
    };
    match is_change_id(change) {
        true => Ok(Provenance {
            change: change.to_string(),
        }),
        false => Err(format!("jj printed '{change}', not a change id")),
    }
}

/// True for a full jj change id: 32 letters from `k` to `z`.
fn is_change_id(s: &str) -> bool {
    s.len() == 32 && s.bytes().all(|b| (b'k'..=b'z').contains(&b))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The provenance is `@`'s change id when it holds edits, else its
    /// one parent's, so a commit, which keeps `@`'s change id and leaves
    /// an empty `@` on it, keeps the value. Anything else is refused,
    /// saying what jj printed.
    #[test]
    fn the_provenance_is_the_change_being_built() {
        let own = "kmrqxyzwuvtslnopkmrqxyzwuvtslnop";
        let parent = "zzwwyyxxvvuuttsszzwwyyxxvvuuttss";
        assert_eq!(
            parse(&format!("edits {own} {parent}\n")).unwrap().change,
            own
        );
        assert_eq!(
            parse(&format!("empty {parent} {own}")).unwrap().change,
            own,
            "after the commit, `@-` is the change that was `@`"
        );
        assert_eq!(
            parse(&format!("edits {own} {parent} {parent}"))
                .unwrap()
                .change,
            own,
            "a merge with edits is its own change"
        );
        let merge = parse(&format!("empty {own} {parent} {parent}")).unwrap_err();
        assert!(merge.contains("2 parents"), "{merge}");
        assert!(
            parse(&format!("empty {own}"))
                .unwrap_err()
                .contains("0 parents")
        );
        let bad = parse("edits 0123abcd").unwrap_err();
        assert!(bad.contains("not a change id"), "{bad}");
        assert!(parse("").unwrap_err().contains("not a state"));
    }
}
