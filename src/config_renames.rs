//! The config keys that were renamed, and how a config written in an
//! older form is read.
//!
//! - [`upgrade`] gives each old name's value to the new name, as a
//!   config is loaded, so the rest of vc-x1 knows only the new names.
//!   A `[workspace]` table, the form before 0.76.0, becomes `[repos]`
//!   the same way.
//! - The file is never changed. [`report`] says, once at the end of a
//!   run, which names to change in which file.
//! - An old name is read for as long as `agent-data/code.md` says, under
//!   "vc-x1's config compatibility". After that it is refused, with a
//!   message naming the new one, and never ignored.

use std::collections::{BTreeMap, HashMap};
use std::path::{Component, Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use log::warn;

/// A key that was renamed.
#[derive(Debug, PartialEq, Eq)]
pub struct Renamed {
    pub old: &'static str,
    pub new: &'static str,
}

/// Every renamed key, the newest rename first.
///
/// The version and date of each rename say when its old name may stop
/// being read.
const RENAMED: &[Renamed] = &[
    // 0.87.25, 2026-12-30
    Renamed {
        old: "squash-push.yes",
        new: "squash.yes",
    },
    Renamed {
        old: "check.markdown.skip",
        new: "markdown.check.skip",
    },
    // 0.87.7, 2026-12-17
    Renamed {
        old: "repos.work",
        new: "repos.work-dir",
    },
    Renamed {
        old: "repos.agent",
        new: "repos.agent-dir",
    },
    // 0.80.0, 2026-08-20
    Renamed {
        old: "repos.bot",
        new: "repos.agent-dir",
    },
    Renamed {
        old: "bot-session.items",
        new: "agent-session.items",
    },
    Renamed {
        old: "bot-session.result-lines",
        new: "agent-session.result-lines",
    },
    Renamed {
        old: "bot-session.col-width",
        new: "agent-session.col-width",
    },
];

/// Moves the value of each old name in `map` to its new name, and turns
/// a `[workspace]` table into `[repos]`. `dir` is the directory of the
/// file `map` was read from.
///
/// Returns:
/// - what it changed, a line each, such as `repos.work is now
///   repos.work-dir`, and
/// - a message for each key set under both names. The new name's value
///   is kept, and the caller refuses the config, since it can't tell
///   which value was meant.
pub fn upgrade(map: &mut HashMap<String, String>, dir: &Path) -> (Vec<String>, Vec<String>) {
    let mut made = Vec::new();
    let mut both = Vec::new();
    for renamed in RENAMED {
        let Some(value) = map.remove(renamed.old) else {
            continue;
        };
        if map.contains_key(renamed.new) {
            both.push(format!(
                "{} is also set by an old name, {}: keep {} alone",
                renamed.new, renamed.old, renamed.new
            ));
        } else {
            map.insert(renamed.new.to_string(), value);
            made.push(format!("{} is now {}", renamed.old, renamed.new));
        }
    }
    made.extend(from_workspace(map, dir));
    (made, both)
}

/// The keys of the `[workspace]` table, the form before 0.76.0.
const WORKSPACE_KEYS: [&str; 4] = [
    "workspace.path",
    "workspace.other-repo",
    "workspace.work",
    "workspace.bot",
];

/// Turns a `[workspace]` table in `map` into `[repos]`, and returns what
/// to say of it, or `None` when there is none to turn.
///
/// `[workspace]` gave paths from the workspace root, written `/`, where
/// `[repos]` gives them from the directory of the file, `dir`. It came in
/// two forms:
/// - Before 0.75.0, `path` is the file's own directory: `"/"` for the
///   work-repo, `"/.claude"` for an agent-repo inside it. On the work
///   side, `other-repo` is the agent-repo's directory.
/// - In 0.75.x, both repos' files hold the same `work = "/"` and
///   `bot = "/.claude"`, so the file is the agent-repo's when `dir`
///   ends with the `bot` path.
///
/// A config that has `repos.work-dir` too is left as it is, its
/// `[workspace]` keys unknown.
fn from_workspace(map: &mut HashMap<String, String>, dir: &Path) -> Option<String> {
    if map.contains_key("repos.work-dir") {
        return None;
    }
    let get = |key: &str| map.get(key).map(|v| v.trim_start_matches('/').to_string());
    let (work_dir, agent_dir) = match (get("workspace.path"), get("workspace.work")) {
        (Some(path), _) if path.is_empty() => (".".to_string(), get("workspace.other-repo")),
        (Some(path), _) => (up_from(&path), Some(".".to_string())),
        (None, Some(work)) => {
            let bot = get("workspace.bot").filter(|b| !b.is_empty());
            let dir = dir.canonicalize().unwrap_or_else(|_| dir.to_path_buf()); // OK: a path as typed is still compared by its parts
            match bot {
                Some(bot) if dir.ends_with(&bot) => (up_from(&bot), Some(".".to_string())),
                bot if work.is_empty() => (".".to_string(), bot),
                bot => (work, bot),
            }
        }
        (None, None) => return None,
    };
    let agent_dir = agent_dir.filter(|a| !a.is_empty());
    for key in WORKSPACE_KEYS {
        map.remove(key);
    }
    let mut written = format!("work-dir = \"{work_dir}\"");
    if let Some(agent) = &agent_dir {
        written.push_str(&format!(", agent-dir = \"{agent}\""));
    }
    map.insert("repos.work-dir".to_string(), work_dir);
    if let Some(agent) = agent_dir {
        map.insert("repos.agent-dir".to_string(), agent);
    }
    Some(format!("[workspace] is now [repos], with {written}"))
}

/// The way back up from `path`, one `..` for each directory in it.
fn up_from(path: &str) -> String {
    let n = Path::new(path)
        .components()
        .filter(|c| matches!(c, Component::Normal(_)))
        .count();
    vec![".."; n.max(1)].join("/")
}

/// Returns the table an old table name has become, `agent-session` for
/// `bot-session`, or `None` when `table` was not renamed.
pub fn renamed_table(table: &str) -> Option<&'static str> {
    RENAMED.iter().find_map(|r| {
        let (old, _) = r.old.rsplit_once('.')?;
        let (new, _) = r.new.rsplit_once('.')?;
        (old == table && old != new).then_some(new)
    })
}

/// Returns `key` and then each old name it had, for code that looks for
/// a key in a config file's text.
pub fn names(key: &str) -> Vec<&str> {
    let old = RENAMED.iter().filter(|r| r.new == key).map(|r| r.old);
    std::iter::once(key).chain(old).collect()
}

/// Returns what to say of `changes`, each one [`upgrade`] made.
pub fn message(changes: &[String]) -> String {
    let them = if changes.len() == 1 { "it" } else { "them" };
    format!("{}, change {them} in the file", changes.join(", "))
}

/// The files read with an old name in them, each with its message, or
/// `None` once that message has been printed.
static FOUND: Mutex<BTreeMap<PathBuf, Option<String>>> = Mutex::new(BTreeMap::new());

/// The path a file is remembered by, the same however it was typed.
fn remembered(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| path.to_path_buf()) // OK: the typed path still names the file
}

/// Remembers that the config at `path` was read with `changes`, for
/// [`report`].
pub fn found(path: &Path, changes: &[String]) {
    if changes.is_empty() {
        return;
    }
    let mut files = FOUND.lock().unwrap_or_else(PoisonError::into_inner); // OK: the map is whole after any panic
    files
        .entry(remembered(path))
        .or_insert_with(|| Some(message(changes)));
}

/// Marks the config at `path` as already reported, by `config check`.
pub fn said(path: &Path) {
    let mut files = FOUND.lock().unwrap_or_else(PoisonError::into_inner); // OK: the map is whole after any panic
    files.insert(remembered(path), None);
}

/// Warns of each config read with an old name in it, one line a file.
/// Called once, when a run ends, since one run reads a config many
/// times.
pub fn report() {
    let mut files = FOUND.lock().unwrap_or_else(PoisonError::into_inner); // OK: the map is whole after any panic
    for (path, message) in files.iter_mut() {
        if let Some(message) = message.take() {
            warn!("{}: {message}", path.display());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The map `pairs` make.
    fn map(pairs: &[(&str, &str)]) -> HashMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    /// An old name's value is found under the new name, and the old name
    /// is gone, so no reader needs to know it.
    #[test]
    fn an_old_name_becomes_the_new_one() {
        let mut config = map(&[("repos.work", "."), ("repos.bot", ".claude"), ("x.y", "1")]);
        let (made, both) = upgrade(&mut config, Path::new("."));
        assert_eq!(
            config,
            map(&[
                ("repos.work-dir", "."),
                ("repos.agent-dir", ".claude"),
                ("x.y", "1")
            ])
        );
        assert!(both.is_empty(), "{both:?}");
        assert_eq!(
            message(&made),
            "repos.work is now repos.work-dir, repos.bot is now repos.agent-dir, \
             change them in the file"
        );
    }

    /// A key set under both names is a problem, since either value may be
    /// the one that was meant.
    #[test]
    fn both_names_are_a_problem() {
        let mut config = map(&[("repos.work", ".."), ("repos.work-dir", ".")]);
        let (made, both) = upgrade(&mut config, Path::new("."));
        assert!(made.is_empty(), "{made:?}");
        assert_eq!(both.len(), 1, "{both:?}");
        assert!(both[0].contains("repos.work-dir") && both[0].contains("old name, repos.work:"));
    }

    /// Each form of `[workspace]` there was becomes the `[repos]` of the
    /// side its file is on.
    #[test]
    fn a_workspace_table_becomes_repos() {
        let base = std::env::temp_dir().join(format!("vcx1-workspace-{}", std::process::id()));
        let agent = base.join("ws").join(".claude");
        std::fs::create_dir_all(&agent).expect("mkdir");
        let work = base.join("ws");
        let repos = |work_dir: &str, agent_dir: Option<&str>| {
            let mut m = map(&[("repos.work-dir", work_dir)]);
            if let Some(a) = agent_dir {
                m.insert("repos.agent-dir".to_string(), a.to_string());
            }
            m
        };
        /// A `[workspace]` table, the file's directory, and the `[repos]` it becomes.
        type Case<'a> = (&'a [(&'a str, &'a str)], &'a Path, HashMap<String, String>);
        let cases: [Case; 7] = [
            (
                &[("workspace.path", "/"), ("workspace.other-repo", ".claude")],
                &work,
                repos(".", Some(".claude")),
            ),
            (
                &[
                    ("workspace.path", "/.claude"),
                    ("workspace.other-repo", ".."),
                ],
                &agent,
                repos("..", Some(".")),
            ),
            (
                &[("workspace.path", "/.claude")],
                &agent,
                repos("..", Some(".")),
            ),
            (
                &[("workspace.path", "/a/b")],
                &agent,
                repos("../..", Some(".")),
            ),
            (&[("workspace.path", "/")], &work, repos(".", None)),
            (
                &[("workspace.work", "/"), ("workspace.bot", "/.claude")],
                &work,
                repos(".", Some(".claude")),
            ),
            (
                &[("workspace.work", "/"), ("workspace.bot", "/.claude")],
                &agent,
                repos("..", Some(".")),
            ),
        ];
        for (from, dir, want) in cases {
            let mut config = map(from);
            let (made, both) = upgrade(&mut config, dir);
            assert_eq!(config, want, "{from:?}");
            assert!(both.is_empty(), "{both:?}");
            assert!(
                made[0].starts_with("[workspace] is now [repos], with work-dir = "),
                "{made:?}"
            );
        }
        // A config that names its repos both ways keeps `[repos]`.
        let mut config = map(&[("repos.work-dir", "."), ("workspace.path", "/")]);
        let (made, _) = upgrade(&mut config, &work);
        assert!(made.is_empty(), "{made:?}");
        assert!(config.contains_key("workspace.path"));
        let _ = std::fs::remove_dir_all(&base);
    }

    /// A table whose keys were all renamed is named, and one that was not
    /// is not.
    #[test]
    fn a_renamed_table_is_named() {
        assert_eq!(renamed_table("bot-session"), Some("agent-session"));
        assert_eq!(renamed_table("repos"), None);
        assert_eq!(renamed_table("agent-session"), None);
    }

    /// Every new name is a key the schema has, and no old name is.
    #[test]
    fn the_table_matches_the_schema() {
        let known = |path: &str| {
            crate::config_schema::schema()
                .iter()
                .any(|k| k.path == path)
        };
        for renamed in RENAMED {
            assert!(known(renamed.new), "{renamed:?}");
            assert!(!known(renamed.old), "{renamed:?}");
        }
    }
}
