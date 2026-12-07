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
#[command(about = "Run the workspace's validation lists, which --list shows")]
pub struct Args {
    /// The review's phase: the validate-fast list
    #[arg(long, conflicts_with = "closing")]
    pub fast: bool,

    /// The closing's phase: the validate list in the closing's profiles
    #[arg(long)]
    pub closing: bool,

    /// Print each phase's profiles and commands, and where each comes
    /// from, running nothing
    #[arg(long, conflicts_with_all = ["fast", "closing"])]
    pub list: bool,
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

/// `cmd` with validate's help naming `manifest`, the file its lists
/// come from, which the derive's static text cannot. Known from
/// xtask's own place, so help needs no read of the manifest and prints
/// whatever it holds.
pub fn with_manifest(cmd: clap::Command, manifest: &Path) -> clap::Command {
    let m = manifest.display();
    let after_help = format!(
        "The lists are {m} [workspace.metadata.xtask] validate-fast and \
         validate, fmt, clippy, and the tests where a key is absent: --list shows \
         what will run."
    );
    let long_about = format!(
        "Run the validation at a phase, stopping at the first failure: a review's with \
         --fast, the closing's with --closing, else a rung's. --list prints each phase's \
         profiles and commands as they will run, and where each comes from, running \
         nothing.\n\n\
         The lists are {m}'s [workspace.metadata.xtask] validate-fast, the review's, and \
         validate, a rung's and the closing's, each command an array of words, `cargo` the \
         cargo running the task. A key absent leaves the fallback: `cargo fmt`, `cargo \
         clippy --all-targets -- -D warnings`, and `cargo test`, or `cargo test --bins` \
         alone for the review.\n\n\
         The list runs once per profile of the phase, [workspace.metadata.xtask.profiles] \
         review, rung, or closing, else dev, and dev and release at the closing: a cargo \
         command that builds is given --profile, and one that builds nothing runs once. \
         Each runs with the build's provenance, as build's does. A pass builds each \
         profile, reusing what the tests built, and records each binary's hash, the bytes \
         install copies."
    );
    cmd.mut_subcommand("validate", |v| {
        v.after_help(after_help)
            .long_about(long_about)
            .after_long_help("")
    })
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
    if args.list {
        print!("{}", listing(&ws, &root.join("Cargo.toml")));
        return Ok(ExitCode::SUCCESS);
    }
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

/// Each phase's profiles and commands, the text `--list` prints: under
/// the manifest's path, each phase's command, its list's key and its
/// profiles' table, each said to be the manifest's or the fallback the
/// key's absence leaves.
pub fn listing(ws: &Workspace, manifest: &Path) -> String {
    let from = |key: String, given: bool| match given {
        true => format!("`{key}`, from the manifest"),
        false => format!("`{key}` absent, the fallback"),
    };
    let mut out = format!("{} [workspace.metadata.xtask]\n", manifest.display());
    for phase in [Phase::Review, Phase::Rung, Phase::Closing] {
        out.push_str(&format!(
            "\n{}, `cargo xtask {}`\n  profiles: {} ({})\n  commands ({}):\n",
            phase.name(),
            phase.command(),
            ws.phase_profiles(phase).join(", "),
            from(
                format!("profiles.{}", phase.name()),
                ws.profiles_given(phase)
            ),
            from(phase.list_key().to_string(), ws.validation_given(phase)),
        ));
        for words in ws.validation(phase) {
            out.push_str(&format!("    {}\n", words.join(" ")));
        }
    }
    out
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

    /// A workspace at `/w` of one binary, `xtask` its settings.
    fn ws(xtask: serde_json::Value) -> Workspace {
        let meta = serde_json::json!({
            "target_directory": "/w/target",
            "workspace_root": "/w",
            "packages": [{
                "name": "app",
                "id": "id-app",
                "manifest_path": "/w/Cargo.toml",
                "targets": [{"name": "app", "kind": ["bin"]}],
            }],
            "metadata": {"xtask": xtask},
        });
        Workspace::from_metadata(&meta, "xtask").unwrap()
    }

    /// With no settings every phase lists the fallback, each list and
    /// profile said to be so, under the manifest's path.
    #[test]
    fn the_listing_says_each_phase_is_the_fallback_when_nothing_is_set() {
        let out = listing(&ws(serde_json::Value::Null), Path::new("/w/Cargo.toml"));
        assert!(
            out.starts_with("/w/Cargo.toml [workspace.metadata.xtask]\n"),
            "{out}"
        );
        for phase in ["review", "rung", "closing"] {
            assert!(
                out.contains(&format!("(`profiles.{phase}` absent, the fallback)")),
                "{out}"
            );
        }
        assert!(
            out.contains(
                "review, `cargo xtask validate --fast`\n  profiles: dev (`profiles.review` \
                 absent, the fallback)\n  commands (`validate-fast` absent, the fallback):\n    \
                 cargo test --bins\n"
            ),
            "{out}"
        );
        assert!(
            out.contains("  profiles: dev, release (`profiles.closing` absent"),
            "{out}"
        );
        assert!(
            out.contains(
                "commands (`validate` absent, the fallback):\n    cargo fmt\n    \
                 cargo clippy --all-targets -- -D warnings\n    cargo test\n"
            ),
            "{out}"
        );
        assert!(!out.contains("from the manifest"), "{out}");
    }

    /// What the manifest sets is listed as its own, and what it leaves
    /// out as the fallback.
    #[test]
    fn the_listing_says_which_the_manifest_sets() {
        let out = listing(
            &ws(serde_json::json!({
                "validate": [["cargo", "test", "--", "--include-ignored"]],
                "profiles": {"closing": ["release"]},
            })),
            Path::new("/w/Cargo.toml"),
        );
        assert!(
            out.contains(
                "commands (`validate`, from the manifest):\n    cargo test -- --include-ignored\n"
            ),
            "{out}"
        );
        assert!(
            out.contains("commands (`validate-fast` absent, the fallback)"),
            "{out}"
        );
        assert!(
            out.contains("  profiles: release (`profiles.closing`, from the manifest)"),
            "{out}"
        );
        assert!(
            out.contains("  profiles: dev (`profiles.rung` absent"),
            "{out}"
        );
    }

    /// The flags name the phase, a rung's by default.
    #[test]
    fn the_flags_name_the_phase() {
        let args = |fast, closing| Args {
            fast,
            closing,
            list: false,
        };
        assert_eq!(args(false, false).phase(), Phase::Rung);
        assert_eq!(args(true, false).phase(), Phase::Review);
        assert_eq!(args(false, true).phase(), Phase::Closing);
    }
}
