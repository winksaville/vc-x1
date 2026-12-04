//! `cargo xtask validate [--fast | --closing]`: check the source at a
//! phase, each command of its list one invocation per profile, stopping
//! at the first failure, then record the binaries it passed on.
//!
//! - The phase is the review's with `--fast`, the closing's with
//!   `--closing`, else a rung's. The review runs the workspace's
//!   `validate-fast` list, the others its `validate` list, else the
//!   defaults in [`crate::workspace`]: `cargo fmt`, `cargo clippy
//!   --all-targets -- -D warnings`, and `cargo test`, or `cargo test
//!   --bins` alone.
//! - The phase's profiles are `[workspace.metadata.xtask.profiles]`'s,
//!   else `dev`, and `dev` and `release` at the closing. The list runs
//!   once per profile, in the order given, a cargo command that builds
//!   given `--profile`, and a command that builds nothing, or names its
//!   own profile, runs once, in the first profile's pass.
//! - The commands run with the build's provenance, as `build`'s do, so
//!   the test build compiles with the commit and state the dev build
//!   that follows it has, which then reuses it rather than recompiling.
//! - Where the workspace sets `version-check`, a rung's and the
//!   closing's validation first check that a change to `xtask/` since
//!   the landed `trunk()` raised xtask's own version
//!   ([`crate::own_version`]).
//! - A pass builds each profile, as `build` does, a build the tests
//!   already made reused, and keeps each default member's binary with
//!   its hash ([`crate::record`]), the file `install` then copies.

use std::path::Path;
use std::process::ExitCode;

use super::build::build_args;
use crate::own_version;
use crate::provenance::Provenance;
use crate::record;
use crate::util::{cargo_at, command_at, root, status};
use crate::workspace::{Phase, Workspace};

/// The task's arguments.
#[derive(clap::Args, Debug)]
#[command(
    about = "Check the source: fmt, clippy, and the tests, by default",
    long_about = "\
        Check the source at a phase, stopping at the first failure: a\n\
        review's with --fast, the closing's with --closing, else a rung's.\n\
        The review runs the workspace's [workspace.metadata.xtask]\n\
        validate-fast list, the others its validate list, each command an\n\
        array of words, `cargo` the cargo running the task. Without them,\n\
        `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, and\n\
        `cargo test`, or `cargo test --bins` alone with --fast.\n\n\
        The list runs once per profile of the phase,\n\
        [workspace.metadata.xtask.profiles] review, rung, or closing, else\n\
        dev, and dev and release at the closing: a cargo command that\n\
        builds is given --profile, and one that builds nothing runs once.\n\
        Each runs with the build's provenance, as build's does. A pass\n\
        builds each profile, reusing what the tests built, and records\n\
        each binary's hash, the bytes install copies."
)]
pub struct Args {
    /// The review's phase: the fast list, by default the binaries' unit
    /// tests alone
    #[arg(long, conflicts_with = "closing")]
    pub fast: bool,

    /// The closing's phase: the full list in the closing's profiles, by
    /// default dev and release
    #[arg(long)]
    pub closing: bool,
}

impl Args {
    /// The phase the flags name.
    pub fn phase(&self) -> Phase {
        match (self.fast, self.closing) {
            (true, _) => Phase::Review,
            (false, true) => Phase::Closing,
            (false, false) => Phase::Rung,
        }
    }
}

/// The cargo subcommands that build, and so take `--profile`.
const BUILDING: &[&str] = &[
    "build", "b", "check", "c", "clippy", "test", "t", "bench", "run", "r", "doc", "d", "rustc",
    "rustdoc",
];

/// `words` in `profile`, `--profile` after the cargo subcommand, when
/// it is a cargo command that builds and names no profile of its own,
/// else `None`, the command running once.
pub fn in_profile(words: &[String], profile: &str) -> Option<Vec<String>> {
    if words.first().map(String::as_str) != Some("cargo") {
        return None;
    }
    let sub = words
        .iter()
        .skip(1)
        .position(|w| !w.starts_with('-') && !w.starts_with('+'))?
        + 1;
    let own = words[sub..]
        .iter()
        .take_while(|w| *w != "--")
        .any(|w| w == "--release" || w == "--profile" || w.starts_with("--profile="));
    if !BUILDING.contains(&words[sub].as_str()) || own {
        return None;
    }
    let mut out = words[..=sub].to_vec();
    out.extend(["--profile".to_string(), profile.to_string()]);
    out.extend_from_slice(&words[sub + 1..]);
    Some(out)
}

/// Run the phase's list in each of its profiles, stopping at the first
/// failure, then record the binaries it passed on.
pub fn run(args: &Args) -> Result<ExitCode, String> {
    let phase = args.phase();
    let root = root();
    let ws = Workspace::read(&root)?;
    let lists = ws.validation(phase);
    let profiles = ws.phase_profiles(phase);
    let provenance = Provenance::read(&root);
    if ws.version_check && phase != Phase::Review {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR"));
        let rel = dir
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .ok_or("xtask's own directory has no name")?;
        let said = own_version::check(&root, &rel).map_err(|e| format!("validate: {e}"))?;
        eprintln!("validate: {said}");
    }
    let mut ran = 0;
    for (p, profile) in profiles.iter().enumerate() {
        for (i, words) in lists.iter().enumerate() {
            let words = match in_profile(words, profile) {
                Some(words) => words,
                None if p == 0 => words.clone(),
                None => continue,
            };
            let what = format!("`{}`", words.join(" "));
            eprintln!("validate: {what}");
            let cmd = command_at(&root, provenance.as_ref(), &words);
            status(cmd, &what).map_err(|e| {
                format!(
                    "validate: {e}, command {} of {} in {profile} ({})",
                    i + 1,
                    lists.len(),
                    phase.name()
                )
            })?;
            ran += 1;
        }
    }
    for profile in &profiles {
        record_profile(&root, &ws, provenance.as_ref(), phase, profile)?;
    }
    println!(
        "validate: {ran} command(s) passed ({}, in {})",
        phase.name(),
        profiles.join(", ")
    );
    Ok(ExitCode::SUCCESS)
}

/// Build `profile`, as `build` does, and record each default member's
/// binary the build left, by its hash.
fn record_profile(
    root: &Path,
    ws: &Workspace,
    provenance: Option<&Provenance>,
    phase: Phase,
    profile: &str,
) -> Result<(), String> {
    let bins: Vec<_> = ws.bins.iter().filter(|b| b.default_member).collect();
    let Some(first) = bins.first() else {
        return Ok(());
    };
    let words = build_args(profile, first);
    let mut cmd = cargo_at(root, provenance);
    cmd.args(&words);
    let what = format!("`cargo {}`", words.join(" "));
    eprintln!("validate: {what}");
    status(cmd, &what).map_err(|e| format!("validate: {e}, building to record"))?;
    for bin in bins {
        let path = ws.binary(profile, bin);
        let hash = record::record(
            &ws.target_dir,
            &bin.name,
            &path,
            profile,
            phase.name(),
            provenance,
        )?;
        eprintln!(
            "validate: kept {} ({profile}) {hash}",
            record::kept(&ws.target_dir, &bin.name, profile).display()
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(w: &[&str]) -> Vec<String> {
        w.iter().map(|s| s.to_string()).collect()
    }

    /// A cargo command that builds is given the profile after its
    /// subcommand, and one that builds nothing, names its own profile,
    /// or is not cargo's, is not.
    #[test]
    fn a_building_command_takes_the_profile() {
        assert_eq!(
            in_profile(
                &words(&["cargo", "test", "--", "--include-ignored"]),
                "release"
            ),
            Some(words(&[
                "cargo",
                "test",
                "--profile",
                "release",
                "--",
                "--include-ignored"
            ]))
        );
        assert_eq!(
            in_profile(
                &words(&["cargo", "+nightly", "-q", "clippy", "--all-targets"]),
                "dev"
            ),
            Some(words(&[
                "cargo",
                "+nightly",
                "-q",
                "clippy",
                "--profile",
                "dev",
                "--all-targets"
            ]))
        );
        assert_eq!(in_profile(&words(&["cargo", "fmt"]), "dev"), None);
        assert_eq!(
            in_profile(&words(&["cargo", "test", "--release"]), "dev"),
            None
        );
        assert_eq!(
            in_profile(&words(&["cargo", "test", "--profile=soak"]), "dev"),
            None
        );
        assert_eq!(
            in_profile(&words(&["cargo", "run", "--", "--release"]), "dev"),
            Some(words(&[
                "cargo",
                "run",
                "--profile",
                "dev",
                "--",
                "--release"
            ])),
            "a word after `--` is the program's"
        );
        assert_eq!(in_profile(&words(&["make", "test"]), "dev"), None);
        assert_eq!(in_profile(&words(&["cargo"]), "dev"), None);
    }

    /// The flags name the phase, a rung's by default.
    #[test]
    fn the_flags_name_the_phase() {
        let args = |fast, closing| Args { fast, closing };
        assert_eq!(args(false, false).phase(), Phase::Rung);
        assert_eq!(args(true, false).phase(), Phase::Review);
        assert_eq!(args(false, true).phase(), Phase::Closing);
    }
}
