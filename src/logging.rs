use std::io::{IsTerminal, Write};
use std::sync::Mutex;

use log::{Level, LevelFilter, Log, Metadata, Record};

/// The target of an info message that is a file's text, such as a
/// config to paste: printed as it is, and not wrapped.
pub(crate) const VERBATIM: &str = "vc_x1::verbatim";

/// Simple logger that routes by level:
/// - info and above -> stdout (user-facing progress), wrapped as below
///   when stdout is a terminal, each line on its own, or as it is
///   under the [`VERBATIM`] target
/// - debug/trace -> stderr (only when verbose at that level)
/// - warn/error -> stderr (always), wrapped to the terminal when stderr
///   is one, so a long message breaks between words with its later
///   lines indented, and left whole when it is not, so a log or a
///   `grep` still gets each message on its line
/// - log file captures all enabled levels, never wrapped
pub struct CliLogger {
    /// The verbose level for stderr output (None = no verbose)
    stderr_level: Option<LevelFilter>,
    log_file: Option<Mutex<std::fs::File>>,
}

impl CliLogger {
    pub fn new(stderr_level: Option<LevelFilter>, log_path: Option<&str>) -> Self {
        let log_file = log_path.map(|path| {
            Mutex::new(
                std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(path)
                    .expect("failed to open log file"),
            )
        });
        CliLogger {
            stderr_level,
            log_file,
        }
    }

    /// Initialize as the global logger.
    /// `verbose`: 0 = off, 1 = debug, 2+ = trace
    pub fn init(verbose: u8, log_path: Option<&str>) {
        let stderr_level = match verbose {
            0 => None,
            1 => Some(LevelFilter::Debug),
            _ => Some(LevelFilter::Trace),
        };
        let has_log_file = log_path.is_some();
        let logger = Box::new(CliLogger::new(stderr_level, log_path));

        // Max level: stderr_level if set, otherwise info
        // Log file captures whatever is enabled, not more
        let _ = has_log_file;
        // OK: default verbosity when -v/-vv absent
        let max = stderr_level.unwrap_or(LevelFilter::Info);
        log::set_max_level(max);
        log::set_boxed_logger(logger).expect("failed to set logger");
    }
}

impl Log for CliLogger {
    fn enabled(&self, metadata: &Metadata) -> bool {
        // Always allow info and above
        if metadata.level() <= Level::Info {
            return true;
        }
        // Allow if stderr verbose is at this level
        if let Some(level) = self.stderr_level
            && metadata.level() <= level
        {
            return true;
        }
        false
    }

    fn log(&self, record: &Record) {
        if !self.enabled(record.metadata()) {
            return;
        }

        let verbatim = record.target() == VERBATIM;
        let msg = record.args().to_string();

        // Write to log file if configured: captures all levels
        if let Some(ref file) = self.log_file
            && let Ok(mut f) = file.lock()
        {
            let _ = writeln!(f, "[{:<5}] {}: {}", record.level(), record.target(), msg);
        }

        match record.level() {
            // User-facing progress -> stdout
            // Written, not `println!`, so a reader that closes early, a
            // `| head`, ends the output quietly rather than panicking.
            Level::Info if verbatim => {
                let _ = writeln!(std::io::stdout(), "{msg}");
            }
            Level::Info => {
                let _ = writeln!(std::io::stdout(), "{}", for_stdout(&msg));
            }
            // Errors and warnings -> stderr always
            Level::Error => eprintln!("{}", for_stderr("error: ", &msg)),
            Level::Warn => eprintln!("{}", for_stderr("warn: ", &msg)),
            // Debug/trace -> stderr only if verbose allows this level
            Level::Debug | Level::Trace => {
                if let Some(level) = self.stderr_level
                    && record.level() <= level
                {
                    for line in msg.lines() {
                        eprintln!("  {line}");
                    }
                }
            }
        }
    }

    fn flush(&self) {
        use std::io;
        let _ = io::stdout().flush();
        let _ = io::stderr().flush();
        if let Some(ref file) = self.log_file
            && let Ok(mut f) = file.lock()
        {
            let _ = f.flush();
        }
    }
}

/// Name this invocation was launched under: `argv[0]`'s basename,
/// falling back to the compiled bin name when argv is empty or
/// unreadable. Runtime on purpose: the binary's on-disk name is
/// the manifest's per-line package name, and a copy or rename
/// afterwards still self-reports the name it actually runs as,
/// which no compile-time constant can know.
pub(crate) fn invoked_name() -> &'static str {
    static NAME: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    NAME.get_or_init(|| {
        std::env::args_os()
            .next()
            .as_deref()
            .and_then(|p| std::path::Path::new(p).file_name())
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| env!("CARGO_BIN_NAME").to_string()) // OK: no argv, the built name
    })
}

/// The program, as a message that gives a hint names it, so that a hint
/// read under `vc-x1-dev` says `vc-x1-dev`: `{VC} push` in a formatted
/// string. The code that writes the message decides that it is a hint.
/// Text that is quoted, a description for one, is printed as it is.
///
/// In a unit test it is the binary's own name, since the test's binary
/// has a name of its own.
pub(crate) const VC: Program = Program;

/// What [`VC`] is, printed as [`invoked_name`].
pub(crate) struct Program;

impl std::fmt::Display for Program {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match cfg!(test) {
            true => env!("CARGO_BIN_NAME"),
            false => invoked_name(),
        })
    }
}

/// The indent of a wrapped message's later lines, so the first line,
/// with its `error:` or `warn:`, stands out.
const HANG: &str = "  ";

/// `prefix` and `msg` as stderr shows them: wrapped to the terminal's
/// width when stderr is a terminal, else as one line per line of the
/// message. A message's leading spaces go before the prefix, so a
/// finding listed under a heading, `  warn: ...`, keeps its indent.
fn for_stderr(prefix: &str, msg: &str) -> String {
    let body = msg.trim_start_matches(' ');
    let indent = &msg[..msg.len() - body.len()];
    let line = format!("{indent}{prefix}{body}");
    match width_of(std::io::stderr()) {
        Some(width) => wrap(&line, width, true),
        None => line,
    }
}

/// An info message as stdout shows it: each of its lines wrapped to the
/// terminal's width when stdout is a terminal, its own lines left at
/// their own indent, since an info message of several lines is a
/// listing, a description, or a ladder, and else as it is.
fn for_stdout(msg: &str) -> String {
    match width_of(std::io::stdout()) {
        Some(width) => wrap(msg, width, false),
        None => msg.to_string(),
    }
}

/// The width to wrap a stream at: its terminal's, the width the user
/// chose, or `None` when it is not a terminal.
fn width_of<S: IsTerminal + std::os::fd::AsFd>(stream: S) -> Option<usize> {
    if !stream.is_terminal() {
        return None;
    }
    terminal_size::terminal_size_of(stream).map(|(terminal_size::Width(w), _)| usize::from(w))
}

/// The words of `line`, each with the number of spaces before it.
///
/// - A span in backticks is kept whole as one word, so a command the
///   message names is never broken across lines.
/// - The count is the run of spaces as written, so a wrapped line can
///   keep it. The first word's count is the line's leading spaces.
fn words(line: &str) -> Vec<(usize, String)> {
    let mut words: Vec<(usize, String)> = Vec::new();
    let mut current = String::new();
    let mut quoted = false;
    let mut gap = 0;
    let mut before = 0;
    for c in line.chars() {
        if c == '`' {
            quoted = !quoted;
        }
        if c == ' ' && !quoted {
            if !current.is_empty() {
                words.push((before, std::mem::take(&mut current)));
            }
            gap += 1;
        } else {
            if current.is_empty() {
                before = gap;
                gap = 0;
            }
            current.push(c);
        }
    }
    if !current.is_empty() {
        words.push((before, current));
    }
    words
}

/// `text` wrapped at `width` columns: each of its lines broken between
/// words, a broken line's rest indented by [`HANG`] beyond the line's
/// own indent. With `indent_lines` the message's own lines after its
/// first are indented by [`HANG`] too, so an error's detail sits under
/// its first line. A word wider than the line, a long path or command,
/// gets a line of its own and is not split, and a blank line stays
/// blank. A line that fits is kept as written, its runs of spaces
/// included, so a listing's aligned columns stay aligned.
///
/// A broken line keeps its text too. The run of spaces between two
/// words on one line is kept as written, and a run is dropped only
/// where the line is broken. So a title a message quotes reads the
/// same whether its line wraps or not.
pub(crate) fn wrap(text: &str, width: usize, indent_lines: bool) -> String {
    let mut out: Vec<String> = Vec::new();
    for (n, source) in text.lines().enumerate() {
        if source.trim().is_empty() {
            out.push(String::new());
            continue;
        }
        let own = source.len() - source.trim_start().len();
        let indent = if n == 0 || !indent_lines {
            source[..own].to_string()
        } else {
            format!("{HANG}{}", &source[..own])
        };
        let as_written = format!("{indent}{}", source.trim_start());
        if as_written.chars().count() <= width {
            out.push(as_written);
            continue;
        }
        let hang = format!("{HANG}{indent}");
        let mut line = indent.clone();
        let mut fresh = true;
        for (gap, word) in words(source.trim_start()) {
            let needed = if fresh {
                word.chars().count()
            } else {
                word.chars().count() + gap
            };
            if !fresh && line.chars().count() + needed > width {
                out.push(std::mem::take(&mut line));
                line = hang.clone();
                fresh = true;
            }
            if !fresh {
                line.push_str(&" ".repeat(gap));
            }
            line.push_str(&word);
            fresh = false;
        }
        out.push(line);
    }
    let mut wrapped = out.join("\n");
    if text.ends_with('\n') {
        wrapped.push('\n');
    }
    wrapped
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A message's leading spaces indent its prefix with it, and one
    /// with none is as it was.
    #[test]
    fn a_leading_indent_goes_before_the_prefix() {
        assert_eq!(for_stderr("warn: ", "  a finding"), "  warn: a finding");
        assert_eq!(for_stderr("warn: ", "a finding"), "warn: a finding");
    }

    /// A line that fits keeps its runs of spaces, so a listing's columns
    /// stay aligned on a terminal.
    #[test]
    fn a_line_that_fits_keeps_its_spacing() {
        let listing =
            "            v0.3.1  current\nAGENTS.md      699      701\ntotal         2238     2246";
        assert_eq!(wrap(listing, 80, false), listing);
    }

    /// A line too wide is broken between words. The run of spaces
    /// between two words on one line is kept, and the run at a break is
    /// dropped. So a title a message quotes is printed as it is stored.
    #[test]
    fn a_broken_line_keeps_its_runs_of_spaces() {
        assert_eq!(wrap("a    b    c    d", 10, false), "a    b\n  c    d");
        assert_eq!(
            wrap(
                "rung describe: 'feat: a' is retitled 'feat: a  title', 4 reference(s)",
                55,
                false
            ),
            "rung describe: 'feat: a' is retitled 'feat: a  title',\n  4 reference(s)"
        );
    }

    /// A long message breaks between words, its later lines indented,
    /// none wider than the width unless one word is.
    #[test]
    fn a_long_message_wraps_between_words() {
        let msg = "error: cycle plan: /home/wink/tmp/t17 has no TODO.md or zTOC.md, and a \
                   cycle runs on its record";
        let wrapped = wrap(msg, 40, true);
        assert_eq!(
            wrapped,
            "error: cycle plan: /home/wink/tmp/t17\n  \
             has no TODO.md or zTOC.md, and a cycle\n  \
             runs on its record"
        );
        assert!(
            wrapped.lines().all(|l| l.chars().count() <= 40),
            "{wrapped}"
        );
        assert_eq!(wrap("short", 40, true), "short", "a short one is as it was");
    }

    /// A hint that is spelled out would name the wrong program under
    /// `vc-x1-dev`, and nothing else would catch it. So each `vc-x1`
    /// command in a message is written with [`VC`].
    ///
    /// Comments, tests, and the help are left out, and so are the files
    /// whose text vc-x1 writes into a config, which is read later under
    /// any name.
    #[test]
    fn a_hint_is_not_spelled_out() {
        fn sources(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
            for entry in std::fs::read_dir(dir).expect("src") {
                let path = entry.expect("an entry").path();
                if path.is_dir() {
                    sources(&path, out);
                } else if path.extension().is_some_and(|e| e == "rs") {
                    out.push(path);
                }
            }
        }
        let own = env!("CARGO_BIN_NAME");
        let hints = [format!("`{own} "), format!("\"{own} ")];
        let mut files = Vec::new();
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        sources(&root, &mut files);
        let mut bad = Vec::new();
        for path in files {
            let name = path.file_name().expect("a file").to_string_lossy();
            if name.contains("test") || name == "config_md.rs" || name == "config_cmd.rs" {
                continue;
            }
            let text = std::fs::read_to_string(&path).expect("a source");
            let code = text.split("#[cfg(test)]\nmod tests").next().expect("one");
            let mut in_attribute = false;
            for (n, line) in code.lines().enumerate() {
                let line = line.trim();
                in_attribute |= line.starts_with("#[");
                let spelled = hints.iter().any(|h| {
                    let next = |at: usize| line[at + h.len()..].chars().next();
                    line.match_indices(h.as_str())
                        .any(|(at, _)| next(at).is_none_or(|c| c.is_ascii_lowercase() || c == '\\'))
                });
                if spelled && !in_attribute && !line.starts_with("//") {
                    bad.push(format!("{}:{}: {line}", path.display(), n + 1));
                }
                in_attribute &= !line.ends_with(")]");
            }
        }
        assert!(
            bad.is_empty(),
            "write {{VC}} for the name:\n{}",
            bad.join("\n")
        );
    }

    /// A command in backticks is one word, moved whole to the next line,
    /// and a word wider than the line gets a line to itself.
    #[test]
    fn a_command_is_never_split() {
        let wrapped = wrap(
            "error: publish it first: `vc-x1 push -s b -r main` then land",
            30,
            true,
        );
        assert_eq!(
            wrapped,
            "error: publish it first:\n  `vc-x1 push -s b -r main`\n  then land"
        );
        let long = wrap(
            "error: at /a/very/long/path/that/does/not/fit/anywhere ok",
            20,
            true,
        );
        assert_eq!(
            long,
            "error: at\n  /a/very/long/path/that/does/not/fit/anywhere\n  ok"
        );
    }

    /// A message of several lines keeps them, each later one indented,
    /// its own indent kept beyond the hang.
    #[test]
    fn a_messages_own_lines_and_indent_are_kept() {
        let msg = "error: refused. The ways on:\n  - a merge at the Land\n  - a rebase";
        assert_eq!(
            wrap(msg, 80, true),
            "error: refused. The ways on:\n    - a merge at the Land\n    - a rebase"
        );
    }

    /// An info message's own lines stay at their indent, a long one
    /// breaking under itself, and blank lines and a final newline stay.
    #[test]
    fn an_info_message_keeps_its_lines() {
        let msg = "ladder:\n  - 0 (done) feat: a rung whose title is long enough to wrap\n\nnext\n";
        assert_eq!(
            wrap(msg, 40, false),
            "ladder:\n  - 0 (done) feat: a rung whose title is\n    long enough to wrap\n\nnext\n"
        );
    }
}
