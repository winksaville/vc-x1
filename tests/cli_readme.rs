//! The README against the binary: what `vc-x1 --help` lists, the README
//! has, so a command added without its section fails here.
//!
//! - Every command and subcommand has a section, headed by its full
//!   name, `cycle close`, and the commands are in the order of `--help`.
//! - The table of contents names every section that this checks.
//! - Every command and long flag in an example, a line of a code block
//!   that starts with `vc-x1`, exists.
//!
//! What a section says is not checked, nor a command named in prose.

mod common;

use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

use common::{CliFixture, run_ok};

/// What one command's `--help` says of it.
struct Help {
    /// Its subcommands, in the order listed, `help` left out.
    subcommands: Vec<String>,
    /// Its long flags, `--dry-run` for one, their aliases included.
    flags: BTreeSet<String>,
}

/// The README of this repo.
fn readme() -> String {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("README.md");
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The long flag that `word` starts with, `--scope` of `--scope <SCOPE>`.
fn long_flag(word: &str) -> Option<String> {
    let name: String = word
        .strip_prefix("--")?
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '-')
        .collect();
    (!name.is_empty()).then(|| format!("--{name}"))
}

/// Read a `--help` text: the names under `Commands:`, and the flags
/// under `Options:` and any heading after it.
fn parse_help(text: &str) -> Help {
    let mut subcommands = Vec::new();
    let mut flags = BTreeSet::new();
    let mut section = "";
    for line in text.lines() {
        if !line.starts_with(' ') && line.ends_with(':') {
            section = line;
            continue;
        }
        let body = line.trim_start();
        let indent = line.len() - body.len();
        match section {
            "Commands:" if indent == 2 => {
                if let Some(name) = body.split_whitespace().next()
                    && name != "help"
                {
                    subcommands.push(name.to_string());
                }
            }
            "Commands:" | "Arguments:" | "" => {}
            _ if indent < 10 && body.starts_with('-') => {
                flags.extend(body.split_whitespace().find_map(long_flag));
            }
            _ if body.starts_with("[alias") => {
                flags.extend(
                    body.split([' ', ',', ']'])
                        .filter_map(long_flag)
                        .collect::<Vec<_>>(),
                );
            }
            _ => {}
        }
    }
    Help { subcommands, flags }
}

/// Every command by its full name, `cycle plan start`, the top level
/// under the empty name. Read once for all the tests, a process each.
static COMMANDS: LazyLock<BTreeMap<String, Help>> = LazyLock::new(read_commands);

/// Read [`COMMANDS`] from the binary, a `--help` for each.
fn read_commands() -> BTreeMap<String, Help> {
    let fx = CliFixture::new("readme-help");
    let mut found = BTreeMap::new();
    let mut todo = vec![Vec::<String>::new()];
    while let Some(path) = todo.pop() {
        let out = run_ok(fx.cmd().arg("--no-banner").args(&path).arg("--help"));
        let help = parse_help(&String::from_utf8_lossy(&out.stdout));
        for name in &help.subcommands {
            let mut next = path.clone();
            next.push(name.clone());
            todo.push(next);
        }
        found.insert(path.join(" "), help);
    }
    found
}

/// The README's lines, each with whether it is inside a code block. A
/// fence line itself is neither, and is left out.
fn lines(readme: &str) -> Vec<(bool, &str)> {
    let mut open = 0;
    let mut out = Vec::new();
    for line in readme.lines() {
        let ticks = line.trim_start().chars().take_while(|c| *c == '`').count();
        if ticks >= 3 && (open == 0 || ticks >= open) {
            open = if open == 0 { ticks } else { 0 };
            continue;
        }
        out.push((open > 0, line));
    }
    out
}

/// The headings under `## Commands`, each its level and its text.
fn command_headings(readme: &str) -> Vec<(usize, &str)> {
    lines(readme)
        .into_iter()
        .filter(|(code, _)| !code)
        .filter_map(|(_, line)| {
            let level = line.chars().take_while(|c| *c == '#').count();
            let text = line.get(level..)?.strip_prefix(' ')?;
            (level > 0).then_some((level, text))
        })
        .skip_while(|h| *h != (2, "Commands"))
        .skip(1)
        .take_while(|(level, _)| *level > 2)
        .collect()
}

/// The faults of the examples in `readme`: a command that is not in
/// `commands`, or a long flag that its command does not have.
fn example_faults(readme: &str, commands: &BTreeMap<String, Help>) -> Vec<String> {
    let mut faults = Vec::new();
    for (code, line) in lines(readme) {
        let line = line.trim_start();
        let line = line.strip_prefix("$ ").unwrap_or(line);
        let Some(rest) = line.strip_prefix("vc-x1 ").filter(|_| code) else {
            continue;
        };
        // The comment after an example is not a part of it.
        let rest = rest.split(" #").next().unwrap_or(rest);
        let mut name = String::new();
        for word in rest.split_whitespace().skip_while(|w| w.starts_with('-')) {
            let word = match word {
                "st" => "status",
                "bookmarks" => "bookmark",
                w => w,
            };
            let longer = format!("{name} {word}").trim_start().to_string();
            if !commands.contains_key(&longer) {
                break;
            }
            name = longer;
        }
        if name.is_empty() && !rest.starts_with('-') {
            faults.push(format!("no such command: {line}"));
            continue;
        }
        let flags = &commands[&name].flags;
        for flag in rest.split_whitespace().filter_map(long_flag) {
            // `--no-tool` is the off switch of `--tool`, which the help
            // names once for all, `--no-<item>`.
            let on = flag.replacen("--no-", "--", 1);
            if !flags.contains(&flag) && !flags.contains(&on) {
                faults.push(format!("`vc-x1 {name}` has no {flag}: {line}"));
            }
        }
    }
    faults
}

/// Every command of `--help` has its section, the commands in the order
/// that `--help` lists them.
#[test]
fn cli_readme_has_a_section_for_every_command() {
    let readme = readme();
    let commands = &*COMMANDS;
    let headings = command_headings(&readme);
    let missing: Vec<&String> = commands
        .keys()
        .filter(|name| !name.is_empty() && !headings.iter().any(|(_, h)| h == name))
        .collect();
    assert!(
        missing.is_empty(),
        "README.md > Commands has no section for: {missing:?}"
    );
    let top = &commands[""].subcommands;
    let ordered: Vec<&str> = headings
        .iter()
        .filter(|(level, h)| *level == 3 && top.iter().any(|name| name == h))
        .map(|(_, h)| *h)
        .collect();
    assert_eq!(ordered, *top, "the sections are in the order of `--help`");
}

/// The table of contents names every section and subsection of the
/// commands, in order.
#[test]
fn cli_readme_toc_names_every_command() {
    let readme = readme();
    let toc: Vec<&str> = readme
        .lines()
        .take_while(|l| !l.starts_with("## "))
        .skip_while(|l| *l != "- [Commands](#commands)")
        .skip(1)
        .take_while(|l| l.starts_with(' '))
        .filter_map(|l| l.trim_start().strip_prefix("- [")?.split("](").next())
        .collect();
    let headings: Vec<&str> = command_headings(&readme)
        .into_iter()
        .filter(|(level, _)| *level <= 4)
        .map(|(_, h)| h)
        .collect();
    assert_eq!(toc, headings, "the table of contents against the headings");
}

/// Every example's command and long flags exist.
#[test]
fn cli_readme_examples_name_what_exists() {
    let faults = example_faults(&readme(), &COMMANDS);
    assert!(faults.is_empty(), "README.md:\n{}", faults.join("\n"));
}

/// The example check finds a flag and a command that do not exist, and
/// passes by prose, a comment, and an off switch.
#[test]
fn cli_readme_example_faults_are_found() {
    let text = "vc-x1 gone\n\
                ```\n\
                vc-x1 lookup --line TODO.md:5\n\
                vc-x1 gone --dry-run\n\
                vc-x1 st -s b                # --not-a-flag\n\
                vc-x1 agent-session --no-tool F\n\
                vc-x1 sync --rebase\n\
                ```\n";
    assert_eq!(
        example_faults(text, &COMMANDS),
        [
            "`vc-x1 lookup` has no --line: vc-x1 lookup --line TODO.md:5",
            "no such command: vc-x1 gone --dry-run",
        ]
    );
}
