//! The lowest `vc` that reads a config, which the config names, and the
//! refusal of a config that needs a later `vc` than this one.
//! [`is_at_least`] compares for a set of agent-files too, which only warns
//! ([`crate::agent_files::warning`]).
//!
//! - The key is [`KEY`]. It never changes its name, its place, or its
//!   meaning, since it is read before the rest of the file is trusted.
//! - A config without it was written before the key was, and is read as
//!   an older config.
//! - The file is never changed by a run. `init` and `config merge` write
//!   the key, at [`FORMAT`].

use std::collections::HashMap;
use std::path::Path;

/// The key that names the lowest `vc` that reads the file.
pub const KEY: &str = "config.min-vc-version";

/// The version whose config format this `vc` writes.
///
/// It goes up only in a cycle after which an older `vc` would misread a
/// config, and then to that cycle's version. A key that is added does
/// not raise it. `agent-data/code.md` has the rule, under "vc-x1's
/// config compatibility".
pub const FORMAT: &str = "0.87.25";

/// The three numbers of the version in `s`, or `None` when it is not
/// three numbers with a dot between them.
fn numbers(s: &str) -> Option<[u64; 3]> {
    let mut parts = s.split('.').map(|p| {
        // `parse` alone takes a leading `+`.
        let digits = !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit());
        digits.then(|| p.parse().ok()).flatten()
    });
    let three = [parts.next()??, parts.next()??, parts.next()??];
    parts.next().is_none().then_some(three)
}

/// Whether the `vc` whose version is `running` is `needs` or later, `None`
/// when `needs` is not a version.
///
/// A suffix of `running` is ignored, so the dev builds of a cycle,
/// `0.91.0-3`, count as the version that the cycle makes.
pub fn is_at_least(running: &str, needs: &str) -> Option<bool> {
    let wanted = numbers(needs)?;
    let release = running.split(['-', '+']).next().and_then(numbers);
    Some(release.is_some_and(|have| have >= wanted))
}

/// Refuses the config `map`, read from `path`, when it needs a later
/// `vc` than this one, or when its [`KEY`] is not a version.
pub fn check(path: &Path, map: &HashMap<String, String>) -> Result<(), String> {
    check_for(env!("CARGO_PKG_VERSION"), path, map)
}

/// Refuses the repo at `dir` when its config is one [`check`] refuses.
///
/// Each repo is checked as it is opened, before anything reads or
/// changes it, since a few readers of a config pass over one that does
/// not load. A repo with no config, or one with another fault, which its
/// loader reports, is not refused here.
pub fn check_repo(dir: &Path) -> Result<(), String> {
    let Ok(Some(path)) = crate::config_md::vc_config_path(dir) else {
        return Ok(());
    };
    match crate::config_md::load_file_all(&path) {
        Ok(loaded) => check(&path, &loaded.map),
        Err(_) => Ok(()),
    }
}

/// [`check`], for the `vc` whose version is `running`.
fn check_for(running: &str, path: &Path, map: &HashMap<String, String>) -> Result<(), String> {
    let Some(needs) = map.get(KEY) else {
        return Ok(());
    };
    let file = path.display();
    let Some(enough) = is_at_least(running, needs) else {
        return Err(format!(
            "{file}: {KEY} is {needs:?}, which is not a version: give three numbers, such as \
             {FORMAT:?}"
        ));
    };
    if enough {
        return Ok(());
    }
    Err(format!(
        "{file}: this config needs vc {needs} or later, and this is vc {running}: install vc \
         {needs} or later"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// [`check_for`] of a config that names `needs`.
    fn check_needs(running: &str, needs: &str) -> Result<(), String> {
        let map = HashMap::from([(KEY.to_string(), needs.to_string())]);
        check_for(running, Path::new("c.md"), &map)
    }

    /// A config is read by the version it names and each later one, by
    /// that version's dev builds too, and by every one when it names none.
    #[test]
    fn a_config_is_read_from_the_version_it_names() {
        for running in ["0.87.22", "0.87.22-7", "0.87.23", "0.100.0", "1.0.0"] {
            assert_eq!(check_needs(running, "0.87.22"), Ok(()), "{running}");
        }
        let none = HashMap::new();
        assert_eq!(check_for("0.1.0", Path::new("c.md"), &none), Ok(()));
    }

    /// A config that needs a later version is refused, by the numbers and
    /// not the text, with the file and both versions named.
    #[test]
    fn a_config_that_needs_a_later_version_is_refused() {
        for needs in ["0.87.23", "0.88.0", "0.100.0", "1.0.0"] {
            let err = check_needs("0.87.22-7", needs).unwrap_err();
            assert!(err.starts_with("c.md: "), "{err}");
            assert!(err.contains(&format!("needs vc {needs} or later")), "{err}");
            assert!(err.contains("this is vc 0.87.22-7"), "{err}");
        }
    }

    /// A value that is not three numbers is refused, never read as some
    /// version.
    #[test]
    fn a_value_that_is_no_version_is_refused() {
        for needs in [
            "",
            "0.87",
            "0.87.22.1",
            "0.87.22-7",
            "v0.87.22",
            "0.87.x",
            "+0.87.22",
        ] {
            let err = check_needs("9.9.9", needs).unwrap_err();
            assert!(err.contains("is not a version"), "{needs}: {err}");
        }
    }

    /// This `vc` reads the format it writes, and the key's example in the
    /// schema is that format.
    #[test]
    fn this_vc_reads_what_it_writes() {
        assert_eq!(check_needs(env!("CARGO_PKG_VERSION"), FORMAT), Ok(()));
        let key = crate::config_schema::schema()
            .iter()
            .find(|k| k.path == KEY)
            .expect("the schema has the key");
        assert_eq!(key.example, Some(FORMAT));
        assert_eq!(key.default, None, "a config without it has no version");
    }
}
