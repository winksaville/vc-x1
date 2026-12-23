//! The user's text editor, the one `jj desc` opens, run on a text the
//! user is to change.
//!
//! - The command is the first set of `$JJ_EDITOR`, jj's `ui.editor`,
//!   `$VISUAL`, and `$EDITOR`, in jj's order, and `nano` when none is.
//! - The text is edited in a file of its own in the temporary directory.
//!   The caller deletes the file once the text is used, so a text that
//!   is refused is not lost.
//! - The caller checks for a terminal first, since an editor with none
//!   may never end.

use std::io::Write;
use std::path::{Path, PathBuf};

use jj_lib::config::{ConfigGetResultExt, ConfigValue};
use jj_lib::settings::UserSettings;

/// The editor's command, its arguments, and what it adds to the
/// environment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Editor {
    words: Vec<String>,
    env: Vec<(String, String)>,
}

/// A text the user edited, and the file it is in.
#[derive(Debug)]
pub struct Edited {
    pub text: String,
    pub file: PathBuf,
}

impl Edited {
    /// The title and the body in the text, without the lines that start
    /// with "JJ:". The body is empty when there is none.
    pub fn title_and_body(&self) -> (String, String) {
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
    pub fn forget(&self, label: &str) {
        if let Err(e) = std::fs::remove_file(&self.file) {
            log::warn!("{label}: {} was not deleted: {e}", self.file.display());
        }
    }
}

impl Editor {
    /// The user's editor, by jj's `settings` and the environment, which
    /// `var` reads.
    pub fn of(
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
    pub fn edit(&self, text: &str) -> Result<Edited, Box<dyn std::error::Error>> {
        let file = write_new(text)?;
        let kept = |e: String| format!("{e}. The text is in {}", file.display());
        let path = file.to_string_lossy();
        let args: Vec<String> = self.words[1..]
            .iter()
            .map(|a| a.replace("$path", &path).replace("$line", "1"))
            .collect();
        // Register entry 9 (clippy.toml): the user's editor, which
        // `rung describe`, `cycle plan start`, and `commit` open. Its whole job is to be run by us.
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
