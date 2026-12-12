//! `cargo xtask install [--release | --profile PROFILE] [--bin NAME]
//! [--dir DIR] [--dst-name DST_NAME] [--build] [--dry-run]`: copy the binary a passing
//! validation kept for a profile, dev by default, into cargo's bin
//! directory, building nothing, or with `--build` build it now and copy
//! that, untested.
//!
//! - Dev is the default, as `build`'s and `run`'s, where `cargo
//!   install`'s is release, so the plain name, the binary every session
//!   on the machine uses, is replaced only by a deliberate `--release`.
//! - Only validated bytes are placed: the file a validation kept
//!   ([`crate::record`]) is copied when its hash is still the recorded
//!   one, it was built from a clean `@`, and its commit is still `@-`,
//!   the commit the build's provenance names. Anything else is refused,
//!   naming what to run: a dirty build names a commit not holding what
//!   was built, so the edits are squashed or committed first, and a
//!   commit rewritten since, a squash's or a merge's bringing in a
//!   moved target, is validated again. A commit known on one side
//!   alone, the record's or `@-`'s, is refused, and a workspace with no
//!   jj repo names none on either.
//! - So the version an installed build prints names the commit it is
//!   made of, and an edit after the validation is seen: it leaves `@`
//!   dirty, which is refused.
//! - `--build` is the way on when no validation built one, after a
//!   `cargo clean` say, or when one is wanted without the tests: the
//!   profile is built as `build` builds it and that binary copied, no
//!   record read or written, and the line printed says it is untested.
//!   Its version still names what it is made of, `@-`'s commit, and
//!   `.dirty` after it when `@` held edits, which `--build` allows since
//!   the version says so. It is asked for by name, so a build the tests
//!   never ran is never placed by a flag forgotten.
//! - The copy is named by `[workspace.metadata.xtask.install-names]`,
//!   else by the profile: `<bin>` for `release` and `<bin>-<profile>`
//!   for any other, so a dev build sits beside the release and never
//!   replaces it. `--dst-name` names this one copy, a release build
//!   beside the plain name, `--release --dst-name app-rel`, without
//!   changing `install-names`. It is a file name, `--dir` the directory.
//! - The copy is a temporary file beside the destination renamed into
//!   place, so a running copy of the old binary is undisturbed and a
//!   failed copy leaves it, and the installed binary's `-V` is printed.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use crate::provenance::Provenance;
use crate::record;
use crate::tasks::build::build_args;
use crate::util::{BinArgs, ProfileArgs, command, root};
use crate::workspace::{Bin, Workspace};

/// The task's arguments.
#[derive(clap::Args, Debug)]
#[command(
    about = "Install the binary the latest validation built, dev by default",
    before_help = "As <DST_NAME>, else <NAME>-<PROFILE>, <NAME> for release, into <DIR>,\n\
                   ~/.cargo/bin by default.",
    help_template = "{about-with-newline}{before-help}{usage-heading} {usage}\n\n{all-args}\
                     {after-help}",
    before_long_help = "\
        As <DST_NAME>, else <NAME>-<PROFILE>, <NAME> for release, into <DIR>,\n\
        ~/.cargo/bin by default.\n\n\
        Copy the binary a passing `cargo xtask validate <level>` kept for a Cargo\n\
        profile, dev by default, --bin's or the workspace's default, into\n\
        cargo's bin directory, `$CARGO_HOME/bin` or `~/.cargo/bin`. Nothing\n\
        is built: the kept file is the one the tests ran, copied when its\n\
        bytes are still the recorded ones and it was built clean from `@-`,\n\
        `@` empty then and now, and refused otherwise, naming what to run:\n\
        a build with edits in `@` would print a version naming a commit not\n\
        holding what was built.\n\
        The name is [workspace.metadata.xtask.install-names]'s for the\n\
        profile, `{bin}` the binary's, else `<bin>` for release and\n\
        `<bin>-<profile>` for any other, so `--profile dev` installs\n\
        `<bin>-dev` beside the release and never replaces it.\n\n\
        Dev is the default, where `cargo install`'s is release, so the plain\n\
        name, which every session on the machine uses, is replaced only by\n\
        --release. The copy is a temporary file renamed into place, so a\n\
        running copy of the old binary is undisturbed, and the installed\n\
        binary's -V is printed.\n\n\
        --build builds the profile now, as `cargo xtask build` does, and\n\
        copies that binary, which no validation tested, saying so. It is for\n\
        when no validation built one, after a `cargo clean` say. Edits in\n\
        `@` are built too, and the version then ends `.dirty`."
)]
pub struct Args {
    #[command(flatten)]
    pub profile: ProfileArgs,

    #[command(flatten)]
    pub bin: BinArgs,

    /// Copy into DIR instead of cargo's bin directory
    #[arg(long, value_name = "DIR")]
    pub dir: Option<PathBuf>,

    /// Name the copy DST_NAME, a file name, for this install alone
    #[arg(long, value_name = "DST_NAME")]
    pub dst_name: Option<String>,

    /// Build the profile now and copy that, untested, instead of the
    /// binary the latest validation built
    #[arg(long)]
    pub build: bool,

    /// Say what would be built and copied, and do nothing
    #[arg(long)]
    pub dry_run: bool,
}

/// Copy, or with `--build` build and copy, printing the copy's `-V`,
/// or with `--dry-run` what would be done.
pub fn run(args: &Args) -> Result<ExitCode, String> {
    let root = root();
    let ws = Workspace::read(&root)?;
    let bin = ws.bin(args.bin.bin.as_deref())?;
    let said = install(&root, &ws, bin, args)?;
    println!("{said}");
    Ok(ExitCode::SUCCESS)
}

/// The name `bin`'s build of `profile` is installed under: the
/// workspace's for the profile, `{bin}` the binary's, else `bin` for
/// `release` and `<bin>-<profile>` for any other.
pub fn installed_name(ws: &Workspace, bin: &str, profile: &str) -> String {
    match (ws.install_names.get(profile), profile) {
        (Some(name), _) => name.replace("{bin}", bin),
        (None, "release") => bin.to_string(),
        (None, name) => format!("{bin}-{name}"),
    }
}

/// The file name `--dst-name` gives, refused unless it is one: not
/// empty, `.`, or `..`, and holding no path separator, `--dir` naming
/// the directory. The platform's executable suffix is added when absent.
fn dst_name(name: &str) -> Result<String, String> {
    let bad = name.is_empty()
        || name == "."
        || name == ".."
        || name.contains('/')
        || name.contains(std::path::MAIN_SEPARATOR);
    if bad {
        return Err(format!(
            "--dst-name `{name}` is not a file name: the directory is --dir's"
        ));
    }
    let suffix = std::env::consts::EXE_SUFFIX;
    Ok(match name.ends_with(suffix) {
        true => name.to_string(),
        false => format!("{name}{suffix}"),
    })
}

/// The file a validation kept for `bin`'s `profile`, refused unless
/// it is there, its bytes are still the recorded ones, and it was built
/// clean from `now`, the provenance of the working copy, itself clean,
/// naming what to run. A commit known on one side alone is refused, so
/// a build is placed only when both name the same commit or neither
/// names one, a workspace with no jj repo.
fn validated(
    ws: &Workspace,
    bin: &Bin,
    profile: &str,
    now: Option<&Provenance>,
) -> Result<PathBuf, String> {
    let again = match profile {
        "dev" => "cargo xtask install".to_string(),
        "release" => "cargo xtask install --release".to_string(),
        name => format!("cargo xtask install --profile {name}"),
    };
    let validate = match profile {
        "dev" => "cargo xtask validate full".to_string(),
        "release" => "cargo xtask validate full --release".to_string(),
        name => format!("cargo xtask validate full --profile {name}"),
    };
    let run =
        format!("run `{validate}` then `{again}`,\n  or without validation `{again} --build`");
    let kept = record::kept(&ws.target_dir, &bin.name, profile);
    let refuse = |why: String| format!("{why}\n  {run}");
    let Some(entry) = record::recorded(&ws.target_dir, &bin.name, profile) else {
        return Err(refuse(format!(
            "there is no validated {profile} `{}`",
            bin.name
        )));
    };
    if !kept.is_file() {
        return Err(refuse(format!("'{}' is gone", kept.display())));
    }
    if record::hash(&kept)? != entry.hash {
        return Err(refuse(format!(
            "'{}' is not the bytes the validation passed on",
            kept.display()
        )));
    }
    let dirty = |what: String| {
        format!(
            "{what}, so its version would name a commit not holding what was built\n  \
             fold the edits into `@-` or commit them, then {run}"
        )
    };
    if let Some(now) = now
        && now.dirty
    {
        return Err(dirty(format!("`@` holds edits on {}", now.short())));
    }
    if entry.dirty {
        return Err(dirty(format!(
            "the kept {profile} `{}` was built with edits in `@`",
            bin.name
        )));
    }
    let short = |c: &str| c[..c.len().min(12)].to_string();
    match (now, entry.commit.as_deref()) {
        (Some(now), Some(then)) if now.commit != then => Err(refuse(format!(
            "the kept {profile} `{}` is of commit {}, `@-` is {} now",
            bin.name,
            short(then),
            now.short()
        ))),
        (Some(now), None) => Err(refuse(format!(
            "the kept {profile} `{}` names no commit, so it may not be `@-`, {}",
            bin.name,
            now.short()
        ))),
        (None, Some(then)) => Err(refuse(format!(
            "the kept {profile} `{}` is of commit {}, and `@-` cannot be read to match it",
            bin.name,
            short(then)
        ))),
        _ => Ok(kept),
    }
}

/// What `--build` says of the binary it places.
const UNTESTED: &str = "untested: built now, and no validation ran on it";

/// Cargo's bin directory, where `install` copies by default:
/// `$CARGO_HOME/bin`, else `~/.cargo/bin`.
fn install_dir() -> Result<PathBuf, String> {
    if let Some(home) = std::env::var_os("CARGO_HOME") {
        return Ok(PathBuf::from(home).join("bin"));
    }
    match std::env::var_os("HOME") {
        Some(home) => Ok(PathBuf::from(home).join(".cargo").join("bin")),
        None => Err("neither CARGO_HOME nor HOME is set, so `--dir` is needed".to_string()),
    }
}

/// Copy the binary a validation kept for `bin`'s profile into `--dir`,
/// else cargo's bin directory, as `--dst-name`, else [`installed_name`],
/// returning what to print. With `--build` the profile is built now and
/// that binary copied, no validation asked of it, which the line
/// returned says.
fn install(root: &Path, ws: &Workspace, bin: &Bin, args: &Args) -> Result<String, String> {
    let profile = &args.profile.name();
    let (build, dry_run) = (args.build, args.dry_run);
    let name = match args.dst_name.as_deref() {
        Some(dst) => dst_name(dst)?,
        None => format!(
            "{}{}",
            installed_name(ws, &bin.name, profile),
            std::env::consts::EXE_SUFFIX
        ),
    };
    let dir = match args.dir.as_deref() {
        Some(dir) => dir.to_path_buf(),
        None => install_dir()?,
    };
    let dest = dir.join(&name);
    if build && dry_run {
        return Ok(format!(
            "install: would run `cargo {}` and copy '{}' to '{}', {UNTESTED}",
            build_args(profile, bin).join(" "),
            ws.binary(profile, bin).display(),
            dest.display()
        ));
    }
    if !dry_run && !dir.is_dir() {
        return Err(format!(
            "no directory '{0}' to install into: make it with `mkdir -p {0}`, or name another \
             --dir",
            dir.display()
        ));
    }
    let path = match build {
        true => crate::tasks::build::build(root, ws, profile, bin)?,
        false => validated(ws, bin, profile, Provenance::read(root).as_ref())?,
    };
    if dry_run {
        return Ok(format!(
            "install: would copy '{}' to '{}'",
            path.display(),
            dest.display()
        ));
    }
    let tmp = dir.join(format!("{name}.new"));
    std::fs::copy(&path, &tmp)
        .map_err(|e| format!("copying '{}' to '{}': {e}", path.display(), tmp.display()))?;
    std::fs::rename(&tmp, &dest)
        .map_err(|e| format!("moving '{}' to '{}': {e}", tmp.display(), dest.display()))?;
    let version = command(&dest)
        .arg("-V")
        .output()
        .map(|out| String::from_utf8_lossy(&out.stdout).trim().to_string())
        .map_err(|e| format!("'{}' -V did not run: {e}", dest.display()))?;
    Ok(match build {
        true => format!("install: {}, {UNTESTED}\n{version}", dest.display()),
        false => format!("install: {}\n{version}", dest.display()),
    })
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;

    /// `--dst-name` is a file name, the suffix added, and a path or an
    /// empty name is refused naming `--dir`.
    #[test]
    fn a_dst_name_is_a_file_name() {
        let suffix = std::env::consts::EXE_SUFFIX;
        assert_eq!(dst_name("app-rel").unwrap(), format!("app-rel{suffix}"));
        for bad in ["", ".", "..", "bin/app", "/usr/bin/app"] {
            let e = dst_name(bad).unwrap_err();
            assert!(e.contains("--dir"), "{bad}: {e}");
        }
    }

    /// The installed name is the workspace's for the profile, else the
    /// binary's with the profile appended, release's plain.
    #[test]
    fn the_installed_name_is_the_workspaces_or_the_profiles() {
        let mut ws = Workspace {
            target_dir: std::path::PathBuf::from("/w/target"),
            bins: Vec::new(),
            smoke_test: false,
            default_bin: None,
            default_run: None,
            validate_full: None,
            validate_fast: None,
            validate_smoke: None,
            tasks: BTreeMap::new(),
            install_names: BTreeMap::new(),
            version_check: false,
            versions: BTreeMap::new(),
        };
        assert_eq!(installed_name(&ws, "app", "release"), "app");
        assert_eq!(installed_name(&ws, "app", "dev"), "app-dev");
        assert_eq!(installed_name(&ws, "tool", "soak"), "tool-soak");
        ws.install_names
            .insert("dev".to_string(), "{bin}-next".to_string());
        ws.install_names
            .insert("release".to_string(), "{bin}-stable".to_string());
        assert_eq!(installed_name(&ws, "app", "dev"), "app-next");
        assert_eq!(installed_name(&ws, "app", "release"), "app-stable");
    }

    /// A kept build is placed only when it was built clean from the
    /// commit `@-` is now, both naming it or neither: a merge or a
    /// squash since, which makes a new commit, edits in `@` on either
    /// side, and a commit known on one side alone are refused.
    #[test]
    fn install_takes_only_a_clean_build_of_the_commit_at_at_parent() {
        let dir = std::env::temp_dir().join(format!("xtask-install-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let ws = Workspace {
            target_dir: dir.clone(),
            bins: Vec::new(),
            smoke_test: false,
            default_bin: None,
            default_run: None,
            validate_full: None,
            validate_fast: None,
            validate_smoke: None,
            tasks: BTreeMap::new(),
            install_names: BTreeMap::new(),
            version_check: false,
            versions: BTreeMap::new(),
        };
        let bin = Bin {
            name: "app".to_string(),
            package: "app".to_string(),
            default_member: true,
        };
        let at = |commit: &str, dirty: bool| Provenance {
            commit: commit.to_string(),
            dirty,
        };
        let binary = dir.join("built");
        std::fs::write(&binary, b"bytes").unwrap();
        let keep = |p: Option<&Provenance>| {
            record::record(&dir, "app", &binary, "dev", "rung", p).unwrap();
        };
        let check = |now: Option<&Provenance>| validated(&ws, &bin, "dev", now);
        let refused = |now: Option<&Provenance>, why: &str| {
            let e = check(now).unwrap_err();
            assert!(e.contains(why), "{e:?} lacks {why:?}");
        };

        refused(
            Some(&at("c1", false)),
            "there is no validated dev `app`\n  run `cargo xtask validate full` then \
             `cargo xtask install`,\n  or without validation `cargo xtask install --build`",
        );
        keep(Some(&at("c1", false)));
        assert_eq!(
            check(Some(&at("c1", false))).unwrap(),
            record::kept(&dir, "app", "dev")
        );
        refused(Some(&at("c2", false)), "is of commit c1, `@-` is c2 now");
        refused(Some(&at("c1", true)), "`@` holds edits on c1.dirty");
        refused(None, "`@-` cannot be read");

        keep(Some(&at("c1", true)));
        refused(Some(&at("c1", false)), "was built with edits in `@`");

        keep(None);
        refused(Some(&at("c1", false)), "names no commit");
        assert!(check(None).is_ok(), "no jj repo on either side");

        std::fs::write(record::kept(&dir, "app", "dev"), b"other").unwrap();
        refused(None, "is not the bytes the validation passed on");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
