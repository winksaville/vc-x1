//! vc-x1's bash completion: `clap_complete`'s, with the word under the
//! cursor whole.
//!
//! bash cuts the word under the cursor at the characters in
//! `COMP_WORDBREAKS`, `=` and `@` among them, before any completion
//! runs, so `push -b NAME=<REV>` and `bookmark delete NAME@origin`
//! reached clap in pieces and completed nothing. Taking the characters
//! out of `COMP_WORDBREAKS` changed every command's completion, so the
//! fix is here instead:
//!
//! - The registration is clap's, with two variables more for vc-x1:
//!   the command line up to the cursor, `${COMP_LINE:0:COMP_POINT}`,
//!   and bash's own word under the cursor, `$2`, the text an answer
//!   replaces.
//! - The registration asks the command that was typed, where clap's asks
//!   the one binary it was written by: bash finds the function by a
//!   path's last part, so `./tmp/x/vc` is completed by the function of
//!   the `vc` on the PATH, and may be another version. A word that is
//!   no program, an alias, asks the binary it was written by.
//! - The answer splits the line as the shell would, so the last word
//!   is the whole word, and asks clap's engine with it, each candidate
//!   then trimmed of what comes before bash's word, as bash-completion's
//!   `__ltrim_colon_completions` does for `:`.
//! - A line that does not split, an open quote, or a last word that
//!   does not end with bash's, is answered as clap answers it.

use std::ffi::OsString;
use std::io::Write;
use std::path::Path;

use clap_complete::env::EnvCompleter;

/// The variable holding the command line up to the cursor.
pub const LINE_VAR: &str = "_VC_X1_COMPLETE_LINE";

/// The variable holding bash's word under the cursor, the text an
/// answer replaces.
pub const CUR_VAR: &str = "_VC_X1_COMPLETE_CUR";

/// The line of clap's registration the two variables go before.
const ANCHOR: &str = "_CLAP_IFS=\"$IFS\" \\\n";

/// The line of clap's registration that starts the call of the binary,
/// which [`TYPED`] goes before.
const CALL: &str = "    COMPREPLY=( $( \\\n";

/// The end of the line of clap's registration that runs the binary, the
/// quoted binary before it.
const RUN: &str = " -- \"${words[@]}\" \\\n";

/// Bash's variable for the program asked, the word typed with a leading
/// `~` made the home directory, which bash leaves as typed.
const TYPED: &str = "    local _vc_asked=\"${words[0]/#\\~/$HOME}\"\n";

/// bash, as vc-x1 completes it, in the place of `clap_complete`'s.
pub struct Bash;

impl EnvCompleter for Bash {
    fn name(&self) -> &'static str {
        "bash"
    }

    fn is(&self, name: &str) -> bool {
        name == "bash"
    }

    /// clap's registration, with [`LINE_VAR`] and [`CUR_VAR`] added.
    fn write_registration(
        &self,
        var: &str,
        name: &str,
        bin: &str,
        completer: &str,
        buf: &mut dyn Write,
    ) -> Result<(), std::io::Error> {
        let mut stock = Vec::new();
        clap_complete::env::Bash.write_registration(var, name, bin, completer, &mut stock)?;
        buf.write_all(registration(&String::from_utf8_lossy(&stock)).as_bytes())
    }

    /// The candidates for the whole word under the cursor, each trimmed
    /// to replace bash's word, or clap's answer when the line gives no
    /// whole word.
    fn write_complete(
        &self,
        cmd: &mut clap::Command,
        args: Vec<OsString>,
        current_dir: Option<&Path>,
        buf: &mut dyn Write,
    ) -> Result<(), std::io::Error> {
        // OK: a shell that sets neither, an older registration, gets clap's answer
        let whole = std::env::var(LINE_VAR)
            .ok()
            .zip(std::env::var(CUR_VAR).ok())
            .and_then(|(line, cur)| whole_word(&line, &cur));
        let Some(whole) = whole else {
            return clap_complete::env::Bash.write_complete(cmd, args, current_dir, buf);
        };
        let index = whole.args.len() - 1;
        let candidates = clap_complete::engine::complete(cmd, whole.args, index, current_dir)?;
        // OK: clap's registration sets it, and a newline is clap's own default
        let ifs = std::env::var("_CLAP_IFS").unwrap_or_else(|_| "\n".to_string());
        let tails: Vec<String> = candidates
            .iter()
            .filter_map(|c| {
                c.get_value()
                    .to_string_lossy()
                    .strip_prefix(whole.kept.as_str())
                    .map(str::to_string)
            })
            .collect();
        buf.write_all(tails.join(&ifs).as_bytes())
    }
}

/// clap's registration `stock` with [`LINE_VAR`] and [`CUR_VAR`] passed
/// to the binary beside clap's own variables, and the binary run the
/// one typed, clap's when the word typed is no program.
fn registration(stock: &str) -> String {
    let ours = stock.replacen(
        ANCHOR,
        &format!(
            "{LINE_VAR}=\"${{COMP_LINE:0:COMP_POINT}}\" \\\n        {CUR_VAR}=\"$2\" \\\n        \
             {ANCHOR}"
        ),
        1,
    );
    let Some(end) = ours.find(RUN) else {
        return ours;
    };
    let start = ours[..end].rfind('\n').map_or(0, |at| at + 1);
    let written_by = ours[start..end].trim();
    let run = format!("{}        \"$_vc_asked\"{}", &ours[..start], &ours[end..]);
    run.replacen(
        CALL,
        &format!(
            "{TYPED}    type -P -- \"$_vc_asked\" >/dev/null || _vc_asked={written_by}\n{CALL}"
        ),
        1,
    )
}

/// The words up to the cursor, the last the whole word under it, and
/// the text before bash's word in that word, which each candidate is
/// trimmed of.
#[derive(Debug, PartialEq)]
struct Whole {
    args: Vec<OsString>,
    kept: String,
}

/// The [`Whole`] of `line`, the command up to the cursor, whose last
/// word ends with `cur`, bash's word: `None` when the line does not
/// split or its last word does not end with `cur`.
fn whole_word(line: &str, cur: &str) -> Option<Whole> {
    // A sentinel on the end makes a word the cursor opens after a
    // space an empty word, which a split would drop.
    const END: char = '\u{1}';
    let mut words = shlex::split(&format!("{line}{END}"))?;
    let last = words.pop()?;
    let last = last.strip_suffix(END)?.to_string();
    let kept = last.strip_suffix(cur)?.to_string();
    words.push(last);
    Some(Whole {
        args: words.into_iter().map(OsString::from).collect(),
        kept,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// clap's registration still holds the lines that ours changes, so
    /// the two variables are passed and the command typed is asked, and
    /// nothing else is changed.
    #[test]
    fn the_registration_passes_the_line_and_asks_the_command_typed() {
        let mut stock = Vec::new();
        clap_complete::env::Bash
            .write_registration("COMPLETE", "vc", "vc", "/a b/vc", &mut stock)
            .expect("clap's registration");
        let stock = String::from_utf8(stock).expect("text");
        for line in [ANCHOR, CALL, RUN] {
            assert_eq!(
                stock.matches(line).count(),
                1,
                "clap's registration changed: {stock}"
            );
        }
        let ours = registration(&stock);
        assert!(ours.contains(&format!("{LINE_VAR}=\"${{COMP_LINE:0:COMP_POINT}}\" \\\n")));
        assert!(ours.contains(&format!("{CUR_VAR}=\"$2\" \\\n")));
        let added: Vec<&str> = ours.lines().filter(|l| !stock.contains(*l)).collect();
        assert_eq!(added.len(), 5, "{added:?}");
        let gone: Vec<&str> = stock.lines().filter(|l| !ours.contains(*l)).collect();
        assert_eq!(gone.len(), 1, "{gone:?}");
        assert!(gone[0].contains("/a b/vc"), "{gone:?}");
    }

    fn whole(args: &[&str], kept: &str) -> Option<Whole> {
        Some(Whole {
            args: args.iter().map(OsString::from).collect(),
            kept: kept.to_string(),
        })
    }

    /// The last word is whole, what precedes bash's word kept, a space
    /// opening an empty word, and a line that does not split, or whose
    /// word is not bash's, is left to clap.
    #[test]
    fn the_word_under_the_cursor_is_whole() {
        assert_eq!(
            whole_word("vc bookmark delete main@", "@"),
            whole(&["vc", "bookmark", "delete", "main@"], "main")
        );
        assert_eq!(
            whole_word("vc bookmark delete main@or", "@or"),
            whole(&["vc", "bookmark", "delete", "main@or"], "main")
        );
        assert_eq!(
            whole_word("vc push -b w#new=fe", "fe"),
            whole(&["vc", "push", "-b", "w#new=fe"], "w#new=")
        );
        assert_eq!(
            whole_word("vc push -R=x ", ""),
            whole(&["vc", "push", "-R=x", ""], "")
        );
        assert_eq!(
            whole_word("vc push fe", "fe"),
            whole(&["vc", "push", "fe"], "")
        );
        assert_eq!(whole_word("vc push 'a b", "a b"), None, "an open quote");
        assert_eq!(whole_word("vc push ab", "x"), None, "not bash's word");
    }
}
