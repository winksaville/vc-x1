//! The user's text editor, the one `jj desc` opens, run on a text the
//! user is to change.
//!
//! - The command is the first set of `$JJ_EDITOR`, jj's `ui.editor`,
//!   `$VISUAL`, and `$EDITOR`, in jj's order, and `nano` when none is.
//! - The text is edited in a file of its own in the temporary directory.
//!   The file is deleted once the text is used, so a text that is
//!   refused is not lost.
//! - A command asks for a description by [`Editor::for_command`], which
//!   refuses where no editor can be used, and then [`Editor::ask`].

use std::io::Write;
use std::path::{Path, PathBuf};

use jj_lib::config::{ConfigGetResultExt, ConfigValue};
use jj_lib::settings::UserSettings;

use crate::context::Context;

/// The editor's command, its arguments, and what it adds to the
/// environment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Editor {
    words: Vec<String>,
    env: Vec<(String, String)>,
}

/// What a command asks the user for: a title and a body, each offered
/// as it is now.
#[derive(Debug)]
pub struct Ask<'a> {
    /// The command, as its messages name it.
    pub label: &'a str,
    pub title: &'a str,
    /// Empty when there is none to offer.
    pub body: &'a str,
    /// The lines under the text, each starting with "JJ:".
    pub help: &'a str,
    /// What an emptied text leaves undone: "nothing is committed".
    pub undone: &'a str,
}

/// A text the user edited, and the file it is in.
#[derive(Debug)]
struct Edited {
    text: String,
    file: PathBuf,
}

impl Edited {
    /// The title and the body in the text, without the lines that start
    /// with "JJ:". The body is empty when there is none.
    fn title_and_body(&self) -> (String, String) {
        let lines: Vec<&str> = self
            .text
            .lines()
            .map(str::trim_end)
            .filter(|l| !l.starts_with("JJ:"))
            .collect();
        let text = lines.join("\n");
        let (title, body) = match text.trim().split_once('\n') {
            Some((title, body)) => (title, body.trim()),
            None => (text.trim(), ""),
        };
        (title.trim_end().to_string(), body.to_string())
    }

    /// Delete the file, its text used. A failure is a warning by `label`.
    fn forget(&self, label: &str) {
        if let Err(e) = std::fs::remove_file(&self.file) {
            log::warn!("{label}: {} was not deleted: {e}", self.file.display());
        }
    }
}

/// Refuse to open an editor where it cannot be used. With no terminal it
/// may never end, and a dry run would lose the edited text. `instead`
/// says how to give the text without one.
fn refuse(dry_run: bool, tty: bool, label: &str, instead: &str) -> Result<(), String> {
    let why = match (dry_run, tty) {
        (true, _) => "--dry-run opens no editor",
        (false, false) => "stdin is no terminal, so no editor is opened",
        (false, true) => return Ok(()),
    };
    Err(format!("{label}: {why}: {instead}"))
}

impl Editor {
    /// The user's editor for the command `label`, by the jj settings of
    /// `repo`. Refused in a dry run and with no terminal, and `instead`
    /// then says how to give the text.
    pub fn for_command(
        ctx: &mut Context,
        repo: &Path,
        dry_run: bool,
        label: &str,
        instead: &str,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        refuse(dry_run, ctx.stdin_is_tty, label, instead)?;
        #[cfg(test)]
        if let Some(editor) = &ctx.editor {
            return Ok(editor.clone());
        }
        let settings = &ctx.session(repo)?.settings;
        Self::of(settings, |name| std::env::var(name).ok())
    }

    /// Ask for a title and a body, and give what the user saved to
    /// `take`.
    ///
    /// - An emptied text is not given to `take`. A message says what is
    ///   not done.
    /// - The text's file is deleted once `take` has used it. When `take`
    ///   fails, the file is kept, and the error names it.
    pub fn ask(
        &self,
        ask: &Ask,
        take: impl FnOnce(String, String) -> Result<(), Box<dyn std::error::Error>>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let Ask {
            label,
            title,
            body,
            help,
            undone,
        } = ask;
        let text = match body.is_empty() {
            true => format!("{title}\n\n{help}"),
            false => format!("{title}\n\n{body}\n\n{help}"),
        };
        let edited = self.edit(&text).map_err(|e| format!("{label}: {e}"))?;
        let (title, body) = edited.title_and_body();
        if title.is_empty() {
            log::info!("{label}: the text is empty, so {undone}");
        } else {
            take(title, body)
                .map_err(|e| format!("{e}\nThe edited text is in {}", edited.file.display()))?;
        }
        edited.forget(label);
        Ok(())
    }

    /// The user's editor, by jj's `settings` and the environment, which
    /// `var` reads.
    fn of(
        settings: &UserSettings,
        var: impl Fn(&str) -> Option<String>,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        if let Some(command) = var("JJ_EDITOR") {
            return Self::from_command(&command);
        }
        if let Some(value) = settings.get_value("ui.editor").optional()? {
            return Self::from_config(&value);
        }
        let command = var("VISUAL").or_else(|| var("EDITOR"));
        Self::from_command(command.as_deref().unwrap_or("nano")) // OK: jj's own default
    }

    /// The editor a command line names. It is split as jj splits one: by
    /// the shell's rules when it has a quote, and otherwise at each space.
    fn from_command(command: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let quoted = command.contains(['"', '\'']);
        let words = match quoted.then(|| shlex::split(command)).flatten() {
            Some(words) => words,
            None => command.split(' ').map(String::from).collect(),
        };
        Self::new(words, Vec::new())
    }

    /// The editor `ui.editor` names: a command line, a list of words, or
    /// a table with `command`, a list, and `env`.
    fn from_config(value: &ConfigValue) -> Result<Self, Box<dyn std::error::Error>> {
        let words = |v: &ConfigValue| -> Option<Vec<String>> {
            v.as_array()?
                .iter()
                .map(|w| w.as_str().map(String::from))
                .collect()
        };
        if let Some(command) = value.as_str() {
            return Self::from_command(command);
        }
        if let Some(words) = words(value) {
            return Self::new(words, Vec::new());
        }
        let table = value.as_inline_table();
        let command = table.and_then(|t| t.get("command")).and_then(words);
        let env = table
            .and_then(|t| t.get("env"))
            .and_then(|e| e.as_inline_table())
            .into_iter()
            .flat_map(|e| e.iter())
            .filter_map(|(k, v)| Some((k.to_string(), v.as_str()?.to_string())))
            .collect();
        match command {
            Some(words) => Self::new(words, env),
            None => Err("jj's `ui.editor` is not a command, a list, or a table with one".into()),
        }
    }

    /// The editor whose command is `words`, for a test.
    #[cfg(test)]
    pub fn from_words(words: &[&str]) -> Result<Self, Box<dyn std::error::Error>> {
        Self::new(words.iter().map(|w| w.to_string()).collect(), Vec::new())
    }

    fn new(
        words: Vec<String>,
        env: Vec<(String, String)>,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        match words.first() {
            Some(name) if !name.is_empty() => Ok(Self { words, env }),
            _ => Err("the editor's command is empty: set jj's `ui.editor`, or $EDITOR".into()),
        }
    }

    /// Open `text` in the editor and wait for it to end. When the editor
    /// fails, the error names the file, which is kept.
    fn edit(&self, text: &str) -> Result<Edited, Box<dyn std::error::Error>> {
        let file = write_new(text)?;
        let kept = |e: String| format!("{e}. The text is in {}", file.display());
        let path = file.to_string_lossy();
        let args: Vec<String> = self.words[1..]
            .iter()
            .map(|a| a.replace("$path", &path).replace("$line", "1"))
            .collect();
        // Register entry 9 (clippy.toml): the user's editor, which
        // `rung describe`, `cycle plan start`, `rung commit`, and `commit`
        // open. Its whole job is to be run by us.
        #[allow(clippy::disallowed_methods)]
        let mut command = std::process::Command::new(&self.words[0]);
        command.args(args).envs(self.env.iter().cloned());
        if !self.words[1..].iter().any(|a| a.contains("$path")) {
            command.arg(&file);
        }
        let status = command
            .status()
            .map_err(|e| kept(format!("the editor '{}' did not run: {e}", self.words[0])))?;
        if !status.success() {
            return Err(kept(format!("the editor '{}' failed: {status}", self.words[0])).into());
        }
        let text = std::fs::read_to_string(&file).map_err(|e| kept(e.to_string()))?;
        Ok(Edited { text, file })
    }
}

/// Write `text` to a new file in the temporary directory. Its name ends
/// as jj's does, so an editor colors it as a description.
fn write_new(text: &str) -> std::io::Result<PathBuf> {
    let dir = std::env::temp_dir();
    let mut n = 0;
    loop {
        let path = dir.join(format!("vc-x1-{}-{n}.jjdescription", std::process::id()));
        match create_private(&path) {
            Ok(mut file) => {
                file.write_all(text.as_bytes())?;
                return Ok(path);
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => n += 1,
            Err(e) => return Err(e),
        }
    }
}

/// Create the file at `path`, which must not exist, for its user alone.
fn create_private(path: &Path) -> std::io::Result<std::fs::File> {
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options.open(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use jj_lib::config::{ConfigLayer, ConfigSource, StackedConfig};

    fn settings(toml: &str) -> UserSettings {
        let mut config = StackedConfig::with_defaults();
        config.add_layer(ConfigLayer::parse(ConfigSource::User, toml).expect("toml"));
        UserSettings::from_config_and_home_dir(config, None).expect("settings")
    }

    /// An editor that is a shell script, its file `$1`.
    fn script(script: &str) -> Editor {
        let words = ["sh", "-c", script, "sh"].map(String::from).to_vec();
        Editor::new(words, Vec::new()).expect("an editor")
    }

    /// The editor opens at a terminal alone, and never in a dry run, and
    /// the refusal says how to give the text without one.
    #[test]
    fn an_editor_needs_a_terminal() {
        assert_eq!(refuse(false, true, "x", "give --title"), Ok(()));
        for (dry_run, tty) in [(false, false), (true, true), (true, false)] {
            let err = refuse(dry_run, tty, "x", "give --title").unwrap_err();
            assert!(err.starts_with("x: "), "{err}");
            assert!(err.ends_with(": give --title"), "{err}");
        }
    }

    /// What is offered is saved as it is, an emptied text is not taken,
    /// and a text that is refused is kept in its file.
    #[test]
    fn a_text_is_asked_for_and_taken() {
        let ask = |body| Ask {
            label: "x",
            title: "feat: a",
            body,
            help: "JJ: Help.\n",
            undone: "nothing is done",
        };
        for body in ["", "Why.\n\nHow."] {
            let mut took = None;
            script("true")
                .ask(&ask(body), |t, b| {
                    took = Some((t, b));
                    Ok(())
                })
                .expect("asked");
            assert_eq!(took, Some(("feat: a".to_string(), body.to_string())));
        }
        script(": >\"$1\"")
            .ask(&ask(""), |t, _| panic!("took '{t}'"))
            .expect("emptied");
        let err = script("true")
            .ask(&ask(""), |_, _| Err("no".into()))
            .unwrap_err()
            .to_string();
        let (why, file) = err
            .split_once("\nThe edited text is in ")
            .expect("its file");
        assert_eq!(why, "no");
        std::fs::remove_file(file).expect("kept");
    }

    /// The editor is found in jj's order, and each form of `ui.editor` is
    /// read.
    #[test]
    fn the_editor_is_the_one_jj_opens() {
        let find = |toml: &str, vars: &[(&str, &str)]| {
            let var = |name: &str| {
                let found = vars.iter().find(|(n, _)| *n == name);
                found.map(|(_, v)| v.to_string())
            };
            Editor::of(&settings(toml), var).map(|e| e.words.join("|"))
        };
        let all = [("JJ_EDITOR", "a"), ("VISUAL", "c"), ("EDITOR", "d")];
        let set = "ui.editor = 'b -w'";
        assert_eq!(find(set, &all).unwrap(), "a");
        assert_eq!(find(set, &all[1..]).unwrap(), "b|-w");
        assert_eq!(find("", &all[1..]).unwrap(), "c");
        assert_eq!(find("", &all[2..]).unwrap(), "d");
        assert_eq!(find("", &[]).unwrap(), "nano");
        assert_eq!(find("", &[("EDITOR", "'my ed' -x")]).unwrap(), "my ed|-x");
        assert_eq!(find("ui.editor = ['e', 'f g']", &[]).unwrap(), "e|f g");
        assert!(find("ui.editor = 3", &[]).is_err());
        assert!(find("", &[("EDITOR", "")]).is_err());
        let table = "ui.editor = { command = ['h'], env = { K = 'v' } }";
        let e = Editor::of(&settings(table), |_| None).expect("a table");
        assert_eq!(e.env, [("K".to_string(), "v".to_string())]);
    }

    /// The text is edited in a file, and a `$path` in the command is
    /// where the file goes. An editor that fails keeps the file.
    #[test]
    fn a_text_is_edited_and_kept_on_a_failure() {
        let edited = script("printf 'more\\n' >>\"$1\"")
            .edit("text\n")
            .expect("edited");
        assert_eq!(edited.text, "text\nmore\n");
        std::fs::remove_file(&edited.file).expect("the file is the caller's to delete");

        let words = ["sh", "-c", "echo x >'$path'"].map(String::from).to_vec();
        let edited = Editor::new(words, Vec::new())
            .unwrap()
            .edit("")
            .expect("edited");
        assert_eq!(edited.text, "x\n");
        std::fs::remove_file(&edited.file).expect("delete");

        let err = script("exit 3").edit("kept\n").unwrap_err().to_string();
        let file = err.rsplit(' ').next().expect("a path");
        assert_eq!(
            std::fs::read_to_string(file).expect("kept"),
            "kept\n",
            "{err}"
        );
        std::fs::remove_file(file).expect("delete");
    }
}
