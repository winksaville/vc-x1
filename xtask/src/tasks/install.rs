//! `cargo xtask install [--release | --profile PROFILE] [--bin NAME]
//! [--dir DIR] [--dst-name DST_NAME] [--build] [--yes] [--dry-run]`: copy
//! the binary a passing validation kept for a profile, dev by default,
//! into cargo's bin directory, building nothing, or with `--build` build
//! it now and copy that, untested.
//!
//! - Dev is the default, as `build`'s and `run`'s, where `cargo
//!   install`'s is release, so the plain name, the binary every session
//!   on the machine uses, is replaced only by a deliberate `--release`.
//! - The file a validation kept ([`crate::record`]) is copied with no
//!   question when it was built from a clean `@` and its commit is still
//!   `@-`, so the version it prints names the commit it is made of.
//! - One made of anything else is warned of and asked about, and `--yes`
//!   answers: one built with edits in `@`, whose version ends `.dirty`,
//!   one from before an edit that `@` holds now, one of a commit rewritten
//!   since, a squash's or a merge's, and one whose commit is known on one
//!   side alone. The warning says which, and how to get a build of what is
//!   here. With no terminal to ask at and no `--yes`, nothing is installed.
//! - Only what cannot be a validated build is refused, `--yes` or not: a
//!   file that is not there, or whose hash is not the recorded one.
//! - `--build` is the way on when no validation built one, after a
//!   `cargo clean` say, or when one is wanted without the tests: the
//!   profile is built as `build` builds it and that binary copied, no
//!   record read or written, and the line printed says it is untested. It
//!   warns of edits in `@`, and is asked for by name, so it asks only when
//!   the copy would take the release's plain name.
//! - The copy is named by `[workspace.metadata.xtask.install-names]`,
//!   else by the profile: `<bin>` for `release` and `<bin>-<profile>`
//!   for any other, so a dev build sits beside the release and never
//!   replaces it. `--dst-name` names this one copy, a release build
//!   beside the plain name, `--release --dst-name app-rel`, without
//!   changing `install-names`. It is a file name, `--dir` the directory.
//! - The copy is a temporary file beside the destination renamed into
//!   place, so a running copy of the old binary is undisturbed and a
//!   failed copy leaves it, and the installed binary's `-V` is printed.

use std::io::{BufRead, IsTerminal, Write};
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
        is built: the kept file is the one the tests ran. It is refused when\n\
        it is not there, or its bytes are not the recorded ones.\n\n\
        A kept build that is not of what is here now is warned of, and you are\n\
        asked: one built with edits in `@`, its version ending `.dirty`, one\n\
        from before an edit in `@`, or one of another commit than `@-`. --yes\n\
        answers in advance, and with no terminal and no --yes nothing is\n\
        installed.\n\n\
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
        `@` are built too, and it warns that the version ends `.dirty`. It asks\n\
        only for the release's plain name in cargo's bin directory, the\n\
        binary that every session on the machine runs."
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

    /// Install a build that is warned of, without asking
    #[arg(short = 'y', long)]
    pub yes: bool,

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

/// The file a validation kept, and what is to be warned of, `None` for a
/// build of what is here now.
#[derive(Debug, PartialEq, Eq)]
struct Kept {
    path: PathBuf,
    warning: Option<String>,
}

/// The file a validation kept for `bin`'s `profile`, refused, naming what
/// to run, unless it is there and its bytes are still the recorded ones.
///
/// It is warned of unless it was built from what the working copy, `now`,
/// holds: both clean and naming the same commit, or neither naming one, a
/// workspace with no jj repo.
fn validated(
    ws: &Workspace,
    bin: &Bin,
    profile: &str,
    now: Option<&Provenance>,
) -> Result<Kept, String> {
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
    let path = record::kept(&ws.target_dir, &bin.name, profile);
    let refuse = |why: String| format!("{why}\n  {run}");
    let Some(entry) = record::recorded(&ws.target_dir, &bin.name, profile) else {
        return Err(refuse(format!(
            "there is no validated {profile} `{}`",
            bin.name
        )));
    };
    if !path.is_file() {
        return Err(refuse(format!("'{}' is gone", path.display())));
    }
    if record::hash(&path)? != entry.hash {
        return Err(refuse(format!(
            "'{}' is not the bytes the validation passed on",
            path.display()
        )));
    }
    let short = |c: &str| c[..c.len().min(12)].to_string();
    let then = entry.commit.as_deref();
    let same_commit = now.map(|now| now.commit.as_str()) == then;
    let edits = now.is_some_and(Provenance::dirty);
    let why = if entry.dirty && edits && same_commit && now.is_some_and(|n| n.edits == entry.edits)
    {
        Some("was built with the edits `@` holds, so its version ends `.dirty`".to_string())
    } else if entry.dirty {
        Some(format!(
            "was built with edits in `@` that {}, so its version ends `.dirty`",
            match edits {
                true => "are not the ones it holds now",
                false => "are not there now",
            }
        ))
    } else {
        match (now, then) {
            (Some(now), Some(then)) if !same_commit => Some(format!(
                "is of commit {}, and `@-` is {} now",
                short(then),
                now.short()
            )),
            (Some(now), None) => Some(format!(
                "names no commit, so it may not be `@-`, {}",
                now.short()
            )),
            (None, Some(then)) => Some(format!(
                "is of commit {}, and `@-` cannot be read to match it",
                short(then)
            )),
            _ if edits => Some("is from before the edits that `@` holds".to_string()),
            _ => None,
        }
    };
    let warning = why.map(|why| {
        format!(
            "the kept {profile} `{}` {why}\n  for a build of what is here, {run}",
            bin.name
        )
    });
    Ok(Kept { path, warning })
}

/// What `--build` warns of before it builds: that `now` holds edits, which
/// the copy at `dest` is then made with. For the release's `plain` name,
/// which is asked about, it says the ways on.
fn built_dirty(now: Option<&Provenance>, dest: &Path, plain: bool) -> Option<String> {
    now.filter(|now| now.dirty())?;
    let ways = match plain {
        true => {
            "\n  commit them first for one that names its commit, or add `--dst-name` for \
             another name"
        }
        false => "",
    };
    Some(format!(
        "`@` holds edits, so the version of '{}' will end `.dirty`{ways}",
        dest.display()
    ))
}

/// Say `warning`.
fn warn(warning: &str) {
    eprintln!("install: warning: {warning}");
}

/// Say `warning`, and ask whether to install all the same. `yes` answers,
/// and with no `terminal` to ask at and no `yes` it is an error.
fn confirm(warning: &str, yes: bool, terminal: Option<&mut dyn BufRead>) -> Result<(), String> {
    warn(warning);
    if yes {
        return Ok(());
    }
    let Some(terminal) = terminal else {
        return Err("nothing is installed: `--yes` installs it all the same".to_string());
    };
    eprint!("install it all the same? [y/N] ");
    let _ = std::io::stderr().flush(); // OK: a prompt that is not seen is still answered
    let mut answer = String::new();
    terminal
        .read_line(&mut answer)
        .map_err(|e| format!("reading the answer: {e}"))?;
    match answer.trim().to_ascii_lowercase().as_str() {
        "y" | "yes" => Ok(()),
        _ => Err("nothing is installed".to_string()),
    }
}

/// Whether `dest` is the release's plain name in cargo's bin directory,
/// the binary every session on the machine runs, where `--build` asks
/// before it puts a dirty one.
fn is_plain(ws: &Workspace, bin: &Bin, dir: &Path, name: &str, cargo_bin: &Path) -> bool {
    let plain = format!(
        "{}{}",
        installed_name(ws, &bin.name, "release"),
        std::env::consts::EXE_SUFFIX
    );
    let same = match (dir.canonicalize(), cargo_bin.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => dir == cargo_bin,
    };
    same && name == plain
}

/// What is said of a kept binary placed over its warning.
const WARNED: &str = "validated, and not of what is here now";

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
/// returning what to print. One that is not of what is here now is asked
/// about ([`confirm`]). With `--build` the profile is built now and that
/// binary copied, no validation asked of it, and the line returned says so.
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
    let now = Provenance::read(root);
    let ask = |warning: &str| {
        let stdin = std::io::stdin();
        let at_terminal = stdin.is_terminal();
        let mut lock = stdin.lock();
        // A dry run says the warning, and has nothing to ask about.
        confirm(
            warning,
            args.yes || dry_run,
            at_terminal.then_some(&mut lock as &mut dyn BufRead),
        )
    };
    let plain = install_dir().is_ok_and(|d| is_plain(ws, bin, &dir, &name, &d));
    if build && dry_run {
        if let Some(warning) = built_dirty(now.as_ref(), &dest, plain) {
            ask(&warning)?;
        }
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
    let (path, note) = match build {
        true => {
            match built_dirty(now.as_ref(), &dest, plain) {
                Some(warning) if plain => ask(&warning)?,
                Some(warning) => warn(&warning),
                None => {}
            }
            (
                crate::tasks::build::build(root, ws, profile, bin)?,
                Some(UNTESTED),
            )
        }
        false => {
            let kept = validated(ws, bin, profile, now.as_ref())?;
            if let Some(warning) = &kept.warning {
                ask(warning)?;
            }
            (kept.path, kept.warning.map(|_| WARNED))
        }
    };
    let note = note.map(|n| format!(", {n}")).unwrap_or_default(); // OK: a build of what is here has no note
    if dry_run {
        return Ok(format!(
            "install: would copy '{}' to '{}'{note}",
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
    Ok(format!("install: {}{note}\n{version}", dest.display()))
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
            library: false,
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

    /// The plain name is the release's in cargo's bin directory, however
    /// the directory is spelled, and no other name or directory.
    #[test]
    fn the_plain_name_is_the_releases_in_cargos_bin() {
        let base = std::env::temp_dir().join(format!("xtask-plain-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let bin_dir = base.join("bin");
        std::fs::create_dir_all(&bin_dir).unwrap();
        let ws = Workspace {
            target_dir: base.clone(),
            bins: Vec::new(),
            smoke_test: false,
            library: false,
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
        let app = format!("app{}", std::env::consts::EXE_SUFFIX);
        let plain = |dir: &Path, name: &str| is_plain(&ws, &bin, dir, name, &bin_dir);
        assert!(plain(&bin_dir, &app));
        assert!(plain(&base.join("bin").join("..").join("bin"), &app));
        assert!(!plain(&bin_dir, "app-dev"));
        assert!(!plain(&base, &app));
        std::fs::remove_dir_all(&base).unwrap();
    }

    /// `--build` warns of edits in `@` whatever the name, with the ways on
    /// for the release's plain one, and of nothing when there are none.
    #[test]
    fn a_build_with_edits_is_warned_of() {
        let at = |edits: Option<&str>| Provenance {
            commit: "c1".to_string(),
            edits: edits.map(str::to_string),
        };
        let dest = Path::new("/c/bin/app");
        for plain in [true, false] {
            assert_eq!(built_dirty(None, dest, plain), None);
            assert_eq!(built_dirty(Some(&at(None)), dest, plain), None);
            let said = built_dirty(Some(&at(Some("e1"))), dest, plain).expect("edits");
            assert!(said.contains("'/c/bin/app' will end `.dirty`"), "{said}");
            assert_eq!(said.contains("`--dst-name`"), plain, "{said}");
        }
    }

    /// A warning is answered by `--yes`, or at a terminal by a `y`, and
    /// anything else, or no terminal, installs nothing.
    #[test]
    fn a_warning_is_answered_by_a_yes() {
        assert_eq!(confirm("w", true, None), Ok(()));
        let e = confirm("w", false, None).unwrap_err();
        assert!(e.contains("`--yes`"), "{e}");
        for (typed, taken) in [
            ("y\n", true),
            ("YES\n", true),
            ("n\n", false),
            ("\n", false),
        ] {
            let mut input = typed.as_bytes();
            let answered = confirm("w", false, Some(&mut input)).is_ok();
            assert_eq!(answered, taken, "{typed:?}");
        }
    }

    /// A kept build is warned of unless it was built from what the working
    /// copy holds, clean from the commit `@-` is now, both naming it or
    /// neither. Edits then or now, another commit, which a merge or a
    /// squash makes, and a commit known on one side alone each say so. One
    /// that is not there, or whose bytes changed, is refused.
    #[test]
    fn a_build_of_something_else_is_warned_of() {
        let dir = std::env::temp_dir().join(format!("xtask-install-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let ws = Workspace {
            target_dir: dir.clone(),
            bins: Vec::new(),
            smoke_test: false,
            library: false,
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
        let with = |commit: &str, edits: &str| Provenance {
            commit: commit.to_string(),
            edits: Some(edits.to_string()),
        };
        let at = |commit: &str, dirty: bool| Provenance {
            commit: commit.to_string(),
            edits: dirty.then(|| "e1".to_string()),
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
        let warned = |now: Option<&Provenance>, why: &str| {
            let kept = check(now).unwrap();
            assert_eq!(kept.path, record::kept(&dir, "app", "dev"));
            let said = kept.warning.expect("warned of");
            assert!(said.contains(why), "{said:?} lacks {why:?}");
            assert!(said.contains("run `cargo xtask validate full`"), "{said}");
        };
        let fit = |now: Option<&Provenance>| assert_eq!(check(now).unwrap().warning, None);

        refused(
            Some(&at("c1", false)),
            "there is no validated dev `app`\n  run `cargo xtask validate full` then \
             `cargo xtask install`,\n  or without validation `cargo xtask install --build`",
        );
        keep(Some(&at("c1", false)));
        fit(Some(&at("c1", false)));
        warned(
            Some(&at("c2", false)),
            "is of commit c1, and `@-` is c2 now",
        );
        warned(
            Some(&at("c1", true)),
            "from before the edits that `@` holds",
        );
        warned(None, "`@-` cannot be read");

        keep(Some(&at("c1", true)));
        warned(Some(&at("c1", true)), "with the edits `@` holds");
        warned(Some(&at("c1", false)), "that are not there now");
        warned(Some(&with("c1", "e2")), "not the ones it holds now");
        warned(Some(&with("c2", "e1")), "not the ones it holds now");

        keep(None);
        warned(Some(&at("c1", false)), "names no commit");
        fit(None);

        std::fs::write(record::kept(&dir, "app", "dev"), b"other").unwrap();
        refused(None, "is not the bytes the validation passed on");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
