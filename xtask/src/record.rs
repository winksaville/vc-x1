//! The record of the binaries a validation passed on, by their bytes,
//! `validated.json` in `xtask/` under cargo's target directory, so it
//! goes with the builds it names.
//!
//! - It is a table of binaries, each a table of profiles, each the
//!   hash of the binary's bytes, the phase whose validation passed, and
//!   the provenance it was built from, the commit and the state. A
//!   later pass of the same binary and profile replaces the entry.
//! - The hash is std's `DefaultHasher`, which a debug-built xtask runs
//!   optimized, std being, a second where an unoptimized SHA-256 took
//!   eight on a 300MB debug binary. Its algorithm may change with the
//!   toolchain, and a new toolchain rebuilds the binary anyway, so a
//!   record the change makes stale only asks for a validation again.

use std::hash::Hasher;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value, json};

use crate::provenance::Provenance;

/// The record's path under cargo's target directory.
pub fn path(target_dir: &Path) -> PathBuf {
    target_dir.join("xtask").join("validated.json")
}

/// The hash of the file at `path`, as sixteen hex digits.
pub fn hash(path: &Path) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("reading '{}': {e}", path.display()))?;
    let mut h = std::hash::DefaultHasher::new();
    h.write(&bytes);
    Ok(format!("{:016x}", h.finish()))
}

/// Record that `phase`'s validation passed on `bin`'s build of
/// `profile`, whose bytes hash to `hash`, built from `provenance`.
pub fn record(
    target_dir: &Path,
    bin: &str,
    profile: &str,
    phase: &str,
    hash: &str,
    provenance: Option<&Provenance>,
) -> Result<(), String> {
    let path = path(target_dir);
    let mut all = read(&path);
    let entry = json!({
        "hash": hash,
        "phase": phase,
        "commit": provenance.map(|p| p.commit.as_str()),
        "state": provenance.map(|p| p.state),
    });
    let profiles = all.entry(bin).or_insert_with(|| Value::Object(Map::new()));
    match profiles.as_object_mut() {
        Some(profiles) => {
            profiles.insert(profile.to_string(), entry);
        }
        None => *profiles = json!({ profile: entry }),
    }
    write(&path, &Value::Object(all))
}

/// The record at `path`, empty when there is none or it is not a
/// table, a record that cannot be read naming nothing as validated.
fn read(path: &Path) -> Map<String, Value> {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default() // OK: no record, or none readable, names nothing validated
}

/// Write `value` to `path` through a temporary file renamed into place,
/// so a reader never sees half a record.
fn write(path: &Path, value: &Value) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("making '{}': {e}", dir.display()))?;
    }
    let tmp = path.with_extension("json.new");
    let text = format!("{value:#}\n");
    std::fs::write(&tmp, text).map_err(|e| format!("writing '{}': {e}", tmp.display()))?;
    std::fs::rename(&tmp, path)
        .map_err(|e| format!("moving '{}' to '{}': {e}", tmp.display(), path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A pass records each binary's profile by its hash, a later pass
    /// replacing the same profile's entry and keeping the others.
    #[test]
    fn a_pass_records_each_profiles_hash() {
        let dir = std::env::temp_dir().join(format!("xtask-record-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let binary = dir.join("app");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(&binary, b"one").unwrap();
        let one = hash(&binary).unwrap();
        std::fs::write(&binary, b"two").unwrap();
        let two = hash(&binary).unwrap();
        assert_ne!(one, two);
        assert_eq!(one.len(), 16);

        let p = Provenance {
            commit: "abc".to_string(),
            state: "dirty",
        };
        record(&dir, "app", "dev", "rung", &one, Some(&p)).unwrap();
        record(&dir, "app", "release", "closing", &two, None).unwrap();
        record(&dir, "app", "dev", "review", &two, Some(&p)).unwrap();
        let all = read(&path(&dir));
        assert_eq!(
            all["app"],
            json!({
                "dev": {"hash": two, "phase": "review", "commit": "abc", "state": "dirty"},
                "release": {"hash": two, "phase": "closing", "commit": null, "state": null},
            })
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
