//! The `todo check` subcommand: check that a todo file has the form
//! `agent-data/notes.md > Todo format` describes.
//!
//! - Each section is there, once, and in order. `## Bugs` and
//!   `# References` may be left out.
//! - An entry of `## Todo` or `## Ideas` is a `###` heading with text
//!   under it. The numbered form, `1.`, is a finding.
//! - An entry of `## Waiting`, a `###` heading or a bullet, says
//!   `Waits on`, with a colon or not.
//!
//! It counts the entries, so a pass says how much it looked at. A title
//! used twice is not looked for, since `markdown check` finds two
//! headings with one anchor. Read-only.

use std::path::PathBuf;

use clap::Args;
use log::{debug, info, warn};

use crate::context::Context;
use crate::md_fence::{fence_closes, fence_open};
use crate::subcommand::SubcommandRunner;

/// Default todo file, relative to the current directory.
pub const TODO_FILE: &str = "TODO.md";

/// The sections in their order, each with whether it is required.
const SECTIONS: &[(&str, bool)] = &[
    ("## Continuation notes", true),
    ("## In Progress", true),
    (WAITING, true),
    (TODO, true),
    (IDEAS, true),
    ("## Bugs", false),
    ("## Closed", true),
    ("# References", false),
];

const WAITING: &str = "## Waiting";
const TODO: &str = "## Todo";
const IDEAS: &str = "## Ideas";

/// What an entry of `## Waiting` has to say.
const WAITS_ON: &str = "Waits on";

/// Clap-derived args for `todo check`.
#[derive(Args, Debug)]
pub struct TodoCheckArgs {
    /// Todo files to check
    #[arg(value_name = "PATH", default_value = TODO_FILE)]
    pub paths: Vec<PathBuf>,
}

/// Inputs to the todo check op, flat, owned, clap-free.
///
/// Mirrors `TodoCheckArgs`: the paths.
pub struct TodoCheckParams {
    pub paths: Vec<PathBuf>,
}

impl From<&TodoCheckArgs> for TodoCheckParams {
    /// Convert clap-derived `TodoCheckArgs` into the flat
    /// `TodoCheckParams` (total, the single field copies over).
    fn from(a: &TodoCheckArgs) -> Self {
        Self {
            paths: a.paths.clone(),
        }
    }
}

impl SubcommandRunner for TodoCheckArgs {
    type Params = TodoCheckParams;

    /// Delegate to the `From<&TodoCheckArgs>` impl (total).
    fn to_params(&self) -> Result<Self::Params, String> {
        Ok(TodoCheckParams::from(self))
    }

    /// Run the `todo_check` op.
    fn run(ctx: &mut Context, params: &Self::Params) -> Result<(), Box<dyn std::error::Error>> {
        todo_check(ctx, params)
    }
}

/// What a todo file holds and what is wrong with it.
#[derive(Debug, Default, PartialEq, Eq)]
struct Report {
    /// The entries counted in `## Todo`, `## Waiting`, and `## Ideas`.
    todo: usize,
    waiting: usize,
    ideas: usize,
    /// Each finding, with the 1-based line it is on.
    findings: Vec<(usize, String)>,
}

/// An entry being read.
struct Entry<'a> {
    line: usize,
    title: &'a str,
    /// It is a `###` heading, and not a bullet.
    heading: bool,
    /// It has text, below its heading or in its bullet.
    text: bool,
    waits: bool,
}

/// Whether `line` starts `1. `, the numbered form, at the left margin.
fn is_numbered(line: &str) -> bool {
    let rest = line.trim_start_matches(|c: char| c.is_ascii_digit());
    rest.len() < line.len() && rest.starts_with(". ")
}

/// Count `entry`, read whole in `section`, and add what is wrong with it.
fn finish(report: &mut Report, section: &str, entry: Option<Entry>) {
    let Some(entry) = entry else { return };
    match section {
        TODO => report.todo += 1,
        WAITING => report.waiting += 1,
        _ => report.ideas += 1,
    }
    if !entry.text {
        let what = format!("'{}' has no text under it", entry.title);
        report.findings.push((entry.line, what));
    } else if section == WAITING && !entry.waits {
        let what = format!("'{}' does not say `{WAITS_ON}`", entry.title);
        report.findings.push((entry.line, what));
    }
}

/// Add what is wrong with the sections `found`, each its line and its
/// place in [`SECTIONS`], in the file's order.
fn check_sections(report: &mut Report, found: &[(usize, usize)]) {
    let mut last: Option<usize> = None;
    for (i, (line, place)) in found.iter().enumerate() {
        let name = SECTIONS[*place].0;
        if found[..i].iter().any(|(_, earlier)| earlier == place) {
            let what = format!("`{name}` is here a second time");
            report.findings.push((*line, what));
            continue;
        }
        match last {
            Some(before) if before > *place => {
                let what = format!("`{name}` belongs above `{}`", SECTIONS[before].0);
                report.findings.push((*line, what));
            }
            _ => last = Some(*place),
        }
    }
    for (place, (name, required)) in SECTIONS.iter().enumerate() {
        if *required && !found.iter().any(|(_, there)| *there == place) {
            report.findings.push((1, format!("no `{name}` section")));
        }
    }
}

/// Read a todo file's sections and entries. A line in a fenced block is
/// text, whatever it starts with.
fn analyze(content: &str) -> Report {
    let mut report = Report::default();
    let mut found = Vec::new();
    let mut section = "";
    let mut entry: Option<Entry> = None;
    let mut fence = None;
    for (i, line) in content.lines().enumerate() {
        if let Some(open) = &fence {
            if fence_closes(line, open) {
                fence = None;
            }
            continue;
        }
        fence = fence_open(line);
        if fence.is_none() && (line.starts_with("# ") || line.starts_with("## ")) {
            finish(&mut report, section, entry.take());
            let place = SECTIONS
                .iter()
                .position(|(name, _)| *name == line.trim_end());
            section = place.map_or("", |place| SECTIONS[place].0);
            found.extend(place.map(|place| (i + 1, place)));
            continue;
        }
        if ![WAITING, TODO, IDEAS].contains(&section) {
            continue;
        }
        let title = line.strip_prefix("### ");
        // A bullet is an entry of its own, except under a heading, where
        // it is the entry's text.
        let bullet = line
            .strip_prefix("- ")
            .filter(|_| section == WAITING && entry.as_ref().is_none_or(|e| !e.heading));
        if let Some(title) = title.or(bullet) {
            finish(&mut report, section, entry.take());
            entry = Some(Entry {
                line: i + 1,
                title,
                heading: bullet.is_none(),
                text: bullet.is_some(),
                waits: line.contains(WAITS_ON),
            });
        } else if let Some(entry) = &mut entry {
            entry.text |= !line.trim().is_empty();
            entry.waits |= line.contains(WAITS_ON);
        } else if is_numbered(line) {
            let what = format!("a numbered entry, where an entry is a `###` heading: {line}");
            report.findings.push((i + 1, what));
        }
    }
    finish(&mut report, section, entry.take());
    check_sections(&mut report, &found);
    report.findings.sort();
    report
}

/// Run the `todo check` subcommand: for each file report each finding,
/// then a summary with the entries counted, failing when anything was
/// found in any.
///
/// `ctx` is unused: todo check reads a plain file and neither the user
/// config nor the `--log` path applies. It is present for the uniform
/// subcommand-layer signature.
pub fn todo_check(
    _ctx: &Context,
    params: &TodoCheckParams,
) -> Result<(), Box<dyn std::error::Error>> {
    debug!("todo check: enter");
    let mut found = 0;
    for path in &params.paths {
        let file = path.display();
        let content =
            std::fs::read_to_string(path).map_err(|e| format!("cannot read {file}: {e}"))?;
        let report = analyze(&content);
        for (line, what) in &report.findings {
            warn!("{file}:{line}: {what}");
        }
        info!(
            "todo check: {} issue(s) found, {file}, entries checked: {} Todo, {} Waiting, {} Ideas",
            report.findings.len(),
            report.todo,
            report.waiting,
            report.ideas
        );
        found += report.findings.len();
    }
    debug!("todo check: exit");
    match found {
        0 => Ok(()),
        _ => Err(crate::subcommand::Reported.into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Cli, Commands};
    use clap::Parser;

    /// The files are positionals, `TODO.md` when none is named, and
    /// `--file`, the flag before 0.87.25, is gone.
    #[test]
    fn the_paths_are_positionals() {
        let paths = |args: &[&str]| {
            let args = [&["vc", "todo", "check"], args].concat();
            match Cli::try_parse_from(args).expect("parses").command {
                Some(Commands::Todo(crate::todo::TodoArgs {
                    command: crate::todo::TodoCommand::Check(a),
                })) => a.paths,
                _ => panic!("expected todo check"),
            }
        };
        assert_eq!(paths(&[]), [PathBuf::from("TODO.md")]);
        assert_eq!(paths(&["a", "b"]), [PathBuf::from("a"), PathBuf::from("b")]);
        assert!(Cli::try_parse_from(["vc", "todo", "check", "--file", "a"]).is_err());
    }

    /// An issue in one of several files fails the run.
    #[test]
    fn an_issue_in_any_file_fails() {
        let dir = crate::test_helpers::unique_base("todo-check");
        std::fs::create_dir_all(&dir).expect("made");
        let (good, bad) = (dir.join("good.md"), dir.join("bad.md"));
        std::fs::write(&good, file("", "")).expect("written");
        std::fs::write(&bad, "# Todo\n").expect("written");
        let ctx = Context::load().expect("load user config");
        let run = |paths: &[&PathBuf]| {
            let paths = paths.iter().map(|p| p.to_path_buf()).collect();
            todo_check(&ctx, &TodoCheckParams { paths }).is_ok()
        };
        assert!(run(&[&good]));
        assert!(!run(&[&bad, &good]));
        std::fs::remove_dir_all(&dir).expect("removed");
    }

    /// A todo file of the right form, with `waiting` and `todo` as what
    /// those two sections hold.
    fn file(waiting: &str, todo: &str) -> String {
        format!(
            "# Todo\n\n## Continuation notes\n\n_None._\n\n## In Progress\n\n_None._\n\n\
             ## Waiting\n\nIntro.\n\n{waiting}\n\n## Todo\n\nIntro.\n\n{todo}\n\n\
             ## Ideas\n\n### An idea\n\nText.\n\n## Closed\n\n# References\n"
        )
    }

    /// What is found in `content`, without the lines.
    fn found(content: &str) -> Vec<String> {
        let report = analyze(content);
        report.findings.into_iter().map(|(_, what)| what).collect()
    }

    /// A file of the right form has no finding, and its entries are
    /// counted, a `## Waiting` entry in either form.
    #[test]
    fn the_right_form_passes_and_is_counted() {
        let waiting = "- **One.** Text.\n  - Waits on: a thing.\n- **Two.** Waits on it.";
        let todo = "### A\n\nText.\n\n1. a list in an entry\n\n### B\n\n- Text.";
        let report = analyze(&file(waiting, todo));
        assert_eq!(report.findings, []);
        assert_eq!((report.todo, report.waiting, report.ideas), (2, 2, 1));
        let headings = "### One\n\n- Text.\n- Waits on: a thing.";
        let report = analyze(&file(headings, todo));
        assert_eq!((report.waiting, report.findings), (1, Vec::new()));
    }

    /// A section left out, out of order, or there twice is found, and a
    /// `## Bugs` may be there or not.
    #[test]
    fn the_sections_are_there_once_in_order() {
        let good = file("", "");
        assert_eq!(found(&good), Vec::<String>::new());
        let bugs = good.replace("## Closed", "## Bugs\n\n## Closed");
        assert_eq!(found(&bugs), Vec::<String>::new());
        let gone = good.replace("## Waiting\n", "");
        assert_eq!(found(&gone), ["no `## Waiting` section"]);
        let moved = gone.replace("## Closed", "## Waiting\n\n## Closed");
        assert_eq!(found(&moved), ["`## Waiting` belongs above `## Ideas`"]);
        let twice = good.replace("## Closed", "## Todo\n\n## Closed");
        assert_eq!(found(&twice), ["`## Todo` is here a second time"]);
        assert_eq!(found("").len(), 6);
    }

    /// An entry with no text, a numbered one, and a `## Waiting` entry
    /// that does not say what it waits on are each found, on their line.
    #[test]
    fn an_entry_of_the_wrong_form_is_found() {
        assert_eq!(
            found(&file("", "### A\n\n### B\n\nText.")),
            ["'A' has no text under it"]
        );
        let numbered = found(&file("", "1. An entry.\n   More."));
        assert!(numbered[0].starts_with("a numbered entry"), "{numbered:?}");
        let report = analyze(&file("- **One.** Text.", ""));
        let want = "'**One.** Text.' does not say `Waits on`".to_string();
        assert_eq!(report.findings, [(15, want)]);
    }

    /// A heading in a fenced block is an example's, and is no section and
    /// no entry, and the block is its entry's text.
    #[test]
    fn a_fenced_block_is_text() {
        let report = analyze(&file("", "### A\n\n```\n## Todo\n\n### B\n```"));
        assert_eq!((report.todo, report.findings), (1, Vec::new()));
    }
}
