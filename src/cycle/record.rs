//! The cycle-record's mechanical edits, as text: what `cycle plan`
//! writes into `TODO.md` and `zTOC.md`.
//!
//! - The record's shape is the agent-files', so the tool knows it
//!   without knowing the work: `TODO.md`'s `## In Progress`, `## Todo`,
//!   and `## Closed`, and `zTOC.md`'s `## Ladder`.
//! - Every function here takes a file's text and returns its new
//!   text, so a refusal comes before anything is written and a dry
//!   run is the same code.
//! - A heading inside a fenced code block is not one, as the closing's
//!   record move has it.

use std::path::{Path, PathBuf};

use crate::commit::{NONE_IN_PROGRESS, RECORD, section};
use crate::logging::VC;
use crate::markdown::check::anchor_slug;

/// The ladder's file, beside the record.
pub(crate) const LADDER_FILE: &str = "zTOC.md";

/// The ladder's heading in [`LADDER_FILE`].
const LADDER: &str = "## Ladder";

/// What an item of the scaffold reads until it is written.
const TO_WRITE: &str = "_To write._";

/// The lines of `text` outside fenced code, each with its byte offset
/// and its text less the line ending.
fn prose_lines(text: &str) -> impl Iterator<Item = (usize, &str)> {
    let mut fenced = false;
    let mut at = 0;
    text.split_inclusive('\n').filter_map(move |line| {
        let start = at;
        at += line.len();
        let bare = line.trim_end_matches(['\n', '\r']);
        if bare.starts_with("```") {
            fenced = !fenced;
            return None;
        }
        (!fenced).then_some((start, bare))
    })
}

/// A section's body with its content replaced: the intro, everything
/// before the first line `starts` accepts, is kept, then `content`,
/// none when it is empty, and a blank line before the next heading
/// unless the file ends there.
fn with_content(
    text: &str,
    (start, end): (usize, usize),
    starts: impl Fn(&str) -> bool,
    content: &str,
) -> String {
    let body = &text[start..end];
    let from = prose_lines(body)
        .find(|(_, l)| starts(l))
        .map_or(body.len(), |(at, _)| at);
    let intro = body[..from].trim_end();
    let content = content.trim_end();
    let mut new = String::new();
    if !intro.trim().is_empty() {
        new.push_str(intro);
        new.push('\n');
    }
    if !content.is_empty() {
        new.push('\n');
        new.push_str(content);
        new.push('\n');
    }
    if end != text.len() {
        new.push('\n');
    }
    format!("{}{new}{}", &text[..start], &text[end..])
}

/// The title of the first `## Todo` entry in `text`, `None` when there is
/// no entry.
pub(super) fn first_todo(text: &str) -> Option<String> {
    let (start, end) = section(text, "## Todo")?;
    prose_lines(&text[start..end]).find_map(|(_, l)| {
        let title = l.strip_prefix("### ")?.trim();
        (!title.is_empty()).then(|| title.to_string())
    })
}

/// The `## Todo` entry titled `title` in `text`: its byte range, the
/// heading to the next entry or the section's end, and its text.
fn todo_entry(text: &str, title: &str) -> Option<((usize, usize), String)> {
    let (start, end) = section(text, "## Todo")?;
    let body = &text[start..end];
    let heading = format!("### {}", title.trim());
    let mut lines = prose_lines(body).skip_while(|(_, l)| l.trim_end() != heading);
    let (from, first) = lines.next()?;
    let to = lines
        .find(|(_, l)| l.starts_with("### "))
        .map_or(body.len(), |(at, _)| at);
    let entry = body[from + first.len()..to].trim().to_string();
    Some(((start + from, start + to), entry))
}

/// The `## In Progress` scaffold of the cycle `title`: the title, the
/// items, `problem` under Problem, and the opening and closing rung
/// subsections, in the specimen's shape.
fn scaffold(title: &str, problem: &str) -> String {
    let problem = if problem.is_empty() {
        TO_WRITE
    } else {
        problem
    };
    format!(
        "### {title}\n\n\
         #### Problem\n\n{problem}\n\n\
         #### Solution\n\n{TO_WRITE}\n\n\
         #### Acceptance check\n\n{TO_WRITE}\n\n\
         #### Deliberation\n\n_None._\n\n\
         #### Rungs\n\n\
         The rung subsections, in the ladder's order. The ladder itself is in `{LADDER_FILE} > \
         {LADDER}`.\n\n\
         ##### {title}{opening}\n\n\
         The cycle's first commit, carrying its plan: the bookmark, the last cycle's record \
         deleted, and the\nTodo entry moved into this block.\n\n\
         ##### {title}{closing}\n\n\
         Closing out the cycle.\n",
        opening = WRITTEN.opening,
        closing = WRITTEN.closing,
    )
}

/// `TODO.md`'s text with the cycle `title` opened, and what was done,
/// a line each: what `## Closed` holds is deleted, the `## Todo` entry
/// titled so is moved into an `## In Progress` scaffold, an empty one
/// when none matches. Refused when there is no `## In Progress` or a
/// cycle is in it.
pub(crate) fn opened_record(text: &str, title: &str) -> Result<(String, Vec<String>), String> {
    let title = title.trim();
    let entry = |l: &str| l.starts_with("### ");
    let content = |l: &str| entry(l) || l == NONE_IN_PROGRESS;
    let progress = section(text, "## In Progress")
        .ok_or_else(|| format!("{RECORD} has no `## In Progress` to open the cycle in"))?;
    if let Some((_, running)) = prose_lines(&text[progress.0..progress.1]).find(|(_, l)| entry(l)) {
        return Err(format!(
            "the cycle '{}' is in progress, in {RECORD} > ## In Progress\n  \
             to finish it: `{VC} cycle close <TARGET>`, or `{VC} cycle close --squash` for one \
             commit\n  \
             to give it up: `{VC} cycle close <TARGET> --dead-end`, which keeps its commits and \
             its record\n  \
             to see it: `{VC} cycle status`",
            running.trim_start_matches("### ")
        ));
    }
    let mut did = Vec::new();
    let found = todo_entry(text, title);
    let problem = match &found {
        Some((_, entry)) => {
            did.push(format!(
                "move the `## Todo` entry '{title}' into `## In Progress`"
            ));
            entry.as_str()
        }
        None => {
            did.push(format!(
                "no `## Todo` entry is titled '{title}', so `## In Progress` gets an empty scaffold"
            ));
            ""
        }
    };
    // The edits, each a range and the text that replaces it, applied
    // last first, so an earlier one's offsets still hold.
    let mut edits: Vec<((usize, usize), String)> = Vec::new();
    let opened = with_content(text, progress, content, &scaffold(title, problem));
    edits.push((
        progress,
        opened[progress.0..opened.len() - (text.len() - progress.1)].to_string(),
    ));
    if let Some((range, _)) = found {
        edits.push((range, String::new()));
    }
    match section(text, "## Closed") {
        Some(closed) => {
            let emptied = with_content(text, closed, entry, "");
            let body = emptied[closed.0..emptied.len() - (text.len() - closed.1)].to_string();
            if body != text[closed.0..closed.1] {
                did.insert(0, "delete what `## Closed` holds".to_string());
            }
            edits.push((closed, body));
        }
        None => did.insert(0, "no `## Closed`, so nothing is deleted".to_string()),
    }
    edits.sort_by_key(|((start, _), _)| std::cmp::Reverse(*start));
    let mut new = text.to_string();
    for ((start, end), with) in edits {
        new.replace_range(start..end, &with);
    }
    Ok((new, did))
}

/// The items of the cycle in progress in `TODO.md`'s `text` still
/// reading the scaffold's placeholder: Problem, Solution, and
/// Acceptance check, in that order.
pub(crate) fn unwritten_items(text: &str) -> Vec<&'static str> {
    let Some((start, end)) = section(text, "## In Progress") else {
        return Vec::new();
    };
    let body = &text[start..end];
    let lines: Vec<(usize, &str)> = prose_lines(body).collect();
    ["Problem", "Solution", "Acceptance check"]
        .into_iter()
        .filter(|item| {
            let heading = format!("#### {item}");
            let Some(i) = lines.iter().position(|(_, l)| l.trim_end() == heading) else {
                return false;
            };
            let text: Vec<&str> = lines[i + 1..]
                .iter()
                .take_while(|(_, l)| !l.starts_with('#'))
                .map(|(_, l)| l.trim())
                .filter(|l| !l.is_empty())
                .collect();
            text == [TO_WRITE]
        })
        .collect()
}

/// `TODO.md`'s text with the `#### Rungs` item of the cycle `## Closed`
/// holds removed, its heading to the next heading of its level or
/// above, for a single-step cycle, whose one commit has no rungs.
pub(crate) fn without_closed_rungs(text: &str) -> String {
    let Some((start, end)) = section(text, "## Closed") else {
        return text.to_string();
    };
    let body = &text[start..end];
    let mut lines = prose_lines(body).skip_while(|(_, l)| l.trim_end() != "#### Rungs");
    let Some((from, _)) = lines.next() else {
        return text.to_string();
    };
    let to = lines
        .find(|(_, l)| ends_rungs(l))
        .map_or(body.len(), |(at, _)| at);
    let kept = format!("{}{}", body[..from].trim_end(), "\n\n");
    let tail = &body[to..];
    let new_body = if tail.is_empty() && end == text.len() {
        format!("{}\n", kept.trim_end())
    } else if tail.is_empty() {
        kept
    } else {
        format!("{kept}{tail}")
    };
    format!("{}{new_body}{}", &text[..start], &text[end..])
}

/// A ladder's line for a rung not yet started: the title linked to
/// its subsection in the record.
fn rung_link(title: &str) -> String {
    format!("[{title}]({RECORD}#{})", anchor_slug(title))
}

/// `zTOC.md`'s text with the ladder of a cycle just opened in place of
/// the last cycle's: the opening and the closing, neither marked. Refused
/// when there is no `## Ladder`.
pub(crate) fn opened_ladder(text: &str, title: &str) -> Result<String, String> {
    let title = title.trim();
    let rungs = [
        format!("{title}{}", WRITTEN.opening),
        format!("{title}{}", WRITTEN.closing),
    ];
    // A new cycle replaces the last one's ladder whatever its lines
    // were, so the grammar is not asked of them.
    let ladder = section(text, LADDER)
        .ok_or_else(|| format!("{LADDER_FILE} has no `{LADDER}` to write the cycle's ladder in"))?;
    let made = ladder_of(title, &rungs, &[], None)?;
    Ok(with_content(text, ladder, |_| true, &made.lines.join("\n")))
}

/// The title of the cycle in progress in `TODO.md`'s `text`, its
/// `### ` heading under `## In Progress`. Refused when there is none.
pub(crate) fn cycle_title(text: &str) -> Result<String, String> {
    let (start, end) = section(text, "## In Progress")
        .ok_or_else(|| format!("{RECORD} has no `## In Progress`"))?;
    prose_lines(&text[start..end])
        .find_map(|(_, l)| l.strip_prefix("### "))
        .map(|t| t.trim().to_string())
        .ok_or_else(|| format!("{RECORD} has no cycle in progress: `cycle plan start` opens one"))
}

/// The title of the cycle `## Closed` holds in `TODO.md`'s `text`, the
/// last one closed, `None` when it holds none.
pub(crate) fn closed_title(text: &str) -> Option<String> {
    let (start, end) = section(text, "## Closed")?;
    prose_lines(&text[start..end])
        .find_map(|(_, l)| l.strip_prefix("### "))
        .map(|t| t.trim().to_string())
}

/// The rung titles of the cycle in progress, in their order: the
/// `##### ` headings under its `#### Rungs`, to the next heading of
/// that level or above. Refused when there is no `#### Rungs`, when it
/// holds no rung, and when a rung's heading typed with too few `#` has
/// ended the list, [`refuse_short_heading`].
pub(crate) fn rung_titles(text: &str) -> Result<Vec<String>, String> {
    let rungs = rungs_in(text, "## In Progress")?;
    refuse_short_heading(text)?;
    Ok(rungs)
}

/// Refuse a cycle in progress whose list of rungs is ended by a heading
/// that is likely a rung's with too few `#`: a rung's heading comes after
/// it, or its own title is a commit's. The rungs from there on would
/// leave the ladder with nothing said.
fn refuse_short_heading(text: &str) -> Result<(), String> {
    let Some((start, end)) = section(text, "## In Progress") else {
        return Ok(());
    };
    let mut after = prose_lines(&text[start..end])
        .skip_while(|(_, l)| l.trim_end() != "#### Rungs")
        .skip(1)
        .skip_while(|(_, l)| !ends_rungs(l));
    let Some((at, line)) = after.next() else {
        return Ok(());
    };
    let title = line.trim_start_matches('#').trim();
    if !after.any(|(_, l)| l.starts_with("##### ")) && !super::is_conventional(title) {
        return Ok(());
    }
    let number = text[..start + at].matches('\n').count() + 1;
    let count = match line.len() - line.trim_start_matches('#').len() {
        1 => "one",
        2 => "two",
        3 => "three",
        _ => "four",
    };
    Err(format!(
        "line {number} of {RECORD} ends the list of rungs, '{title}': it has {count} `#`, and a \
         rung has five"
    ))
}

/// Whether `line` is a heading that ends the list of rungs: one of the
/// level of `#### Rungs`, or above.
fn ends_rungs(line: &str) -> bool {
    ["# ", "## ", "### ", "#### "]
        .iter()
        .any(|h| line.starts_with(h))
}

/// The rung headings of the cycle the section `heading` of `TODO.md`'s
/// `text` holds, as [`rung_titles`] reads them.
fn rungs_in(text: &str, heading: &str) -> Result<Vec<String>, String> {
    let (start, end) =
        section(text, heading).ok_or_else(|| format!("{RECORD} has no `{heading}`"))?;
    let mut lines =
        prose_lines(&text[start..end]).skip_while(|(_, l)| l.trim_end() != "#### Rungs");
    if lines.next().is_none() {
        return Err(format!(
            "{RECORD}'s cycle has no `#### Rungs` heading to read its rungs from"
        ));
    }
    let rungs: Vec<String> = lines
        .take_while(|(_, l)| !ends_rungs(l))
        .filter_map(|(_, l)| l.strip_prefix("##### "))
        .map(|t| t.trim().to_string())
        .collect();
    if rungs.is_empty() {
        return Err(format!(
            "{RECORD}'s `#### Rungs` holds no rung, a `##### <title>` heading each"
        ));
    }
    Ok(rungs)
}

/// The suffixes a cycle's bookends take after its title, a form of
/// them: each begins with its space, so a title less one is the bare
/// cycle title.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Suffixes {
    pub opening: &'static str,
    pub closing: &'static str,
    pub dead_end: &'static str,
}

/// The form `cycle plan start` writes, in parentheses, so a title's
/// last words do not run into it.
pub(crate) const WRITTEN: Suffixes = Suffixes {
    opening: " (opening)",
    closing: " (closing)",
    dead_end: " (dead-end closing)",
};

/// The form written through 0.87.4, the bare words, recognized so a
/// cycle opened under it closes and one closed under it is found.
const BARE: Suffixes = Suffixes {
    opening: " opening",
    closing: " closing",
    dead_end: " dead-end closing",
};

/// Every form recognized, the one written first.
pub(crate) const FORMS: [Suffixes; 2] = [WRITTEN, BARE];

/// `title` less the suffix `which` picks of the form it ends with, and
/// that form, `None` when it ends with no form's.
fn unsuffixed(
    title: &str,
    which: fn(&Suffixes) -> &'static str,
) -> Option<(&str, &'static Suffixes)> {
    FORMS
        .iter()
        .find_map(|form| title.strip_suffix(which(form)).map(|stem| (stem, form)))
}

/// A cycle's bookends, its opening and its closing: the first and the
/// last heading under its `#### Rungs`, read and never derived from the
/// cycle title, so a retitled cycle keeps the names its commits carry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Bookends {
    pub opening: String,
    pub closing: String,
}

impl Bookends {
    /// The bookends of a ladder of `rungs`, in their order: the first
    /// and the last, whatever their words, since a suffix is the name
    /// `cycle plan start` gives and no rule. Refused with fewer than two,
    /// a ladder needing both.
    pub(crate) fn of(rungs: &[String]) -> Result<Self, String> {
        match rungs {
            [opening, .., closing] => Ok(Bookends {
                opening: opening.clone(),
                closing: closing.clone(),
            }),
            few => Err(format!(
                "`#### Rungs` has {}, and a ladder needs an opening and a closing, its first \
                 heading and its last: a single-step is the plan, one rung, and `cycle close \
                 --squash`",
                few.first()
                    .map_or("no heading".to_string(), |r| format!("one heading, '{r}'")),
            )),
        }
    }

    /// The title each bookend was made under and its suffix's form, the
    /// opening's then the closing's, `None` for one that has no suffix.
    /// The bare form is read only when both have it after the same title,
    /// since a heading may end in the word "opening" by itself.
    fn parts(&self) -> [Option<(&str, &'static Suffixes)>; 2] {
        let opening = unsuffixed(&self.opening, |f| f.opening);
        let closing = unsuffixed(&self.closing, |f| f.closing);
        let paired = opening.is_some() && opening == closing;
        [opening, closing].map(|p| p.filter(|(_, form)| paired || **form == WRITTEN))
    }

    /// The closing of a cycle abandoned, the closing's heading with its
    /// suffix made the dead end's of the same form, so the landmark of a
    /// cycle closed under the bare form is found. A closing with no
    /// suffix has the dead end's added.
    pub(crate) fn dead_end(&self) -> String {
        match self.parts()[1] {
            Some((stem, form)) => format!("{stem}{}", form.dead_end),
            None => format!("{}{}", self.closing, WRITTEN.dead_end),
        }
    }

    /// These bookends under the cycle title `new`, each keeping its form,
    /// since a retitle changes an opening commit's title by its stem
    /// alone, and the heading and the commit must agree. One with no
    /// suffix does not name the cycle, and is kept.
    pub(crate) fn retitled(&self, new: &str) -> Self {
        let [opening, closing] = self.parts();
        let or_kept = |title: Option<String>, kept: &String| title.unwrap_or(kept.clone()); // OK: no suffix, the heading is kept
        Bookends {
            opening: or_kept(
                opening.map(|(_, f)| format!("{new}{}", f.opening)),
                &self.opening,
            ),
            closing: or_kept(
                closing.map(|(_, f)| format!("{new}{}", f.closing)),
                &self.closing,
            ),
        }
    }
}

/// The bookends of the cycle in progress in `TODO.md`'s `text`.
pub(crate) fn bookends(text: &str) -> Result<Bookends, String> {
    Bookends::of(&rung_titles(text)?)
}

/// The titles the landmark of the cycle `## Closed` holds may carry:
/// the bare cycle title, a single-step's, and when the block keeps its
/// `#### Rungs`, a ladder's closing and its dead-end form, read from its
/// headings. Empty when `## Closed` holds no cycle.
pub(crate) fn landmarks(text: &str) -> Vec<String> {
    let Some(cycle) = closed_title(text) else {
        return Vec::new();
    };
    let mut titles = vec![cycle];
    if let Ok(b) = rungs_in(text, "## Closed").and_then(|r| Bookends::of(&r)) {
        titles.push(b.dead_end());
        titles.push(b.closing);
    }
    titles
}

/// `text` with the heading `level` + `old` made `new`, and each whole
/// anchor and bold reference to it, outside fenced code, and how many.
///
/// - An anchor that only begins with `old`'s, a bookend's for one, is kept.
/// - A bold reference that wraps onto a second line is one too. The new
///   title is written on one line, and the line break is kept beside it.
pub(crate) fn rewritten(text: &str, level: &str, old: &str, new: &str) -> (String, usize) {
    let heading = format!("{level}{old}");
    let mut out = String::with_capacity(text.len());
    let mut count = 0;
    let mut fenced = false;
    // The lines since the last heading or fence, scanned together so that
    // a reference may wrap.
    let mut prose = String::new();
    for line in text.split_inclusive('\n') {
        let bare = line.trim_end_matches(['\n', '\r']);
        let fence = bare.starts_with("```");
        if fence {
            fenced = !fenced;
        }
        let renamed = !fence && !fenced && bare.trim_end() == heading;
        if !fence && !fenced && !renamed {
            prose.push_str(line);
            continue;
        }
        count += refer(&mut out, &prose, old, new);
        prose.clear();
        if renamed {
            out.push_str(&format!("{level}{new}{}", &line[bare.len()..]));
            count += 1;
        } else {
            out.push_str(line);
        }
    }
    count += refer(&mut out, &prose, old, new);
    (out, count)
}

/// Append `prose` to `out`, each reference to the title `old` made one to
/// `new`, and say how many.
fn refer(out: &mut String, prose: &str, old: &str, new: &str) -> usize {
    let old_anchor = format!("#{}", anchor_slug(old));
    let new_anchor = format!("#{}", anchor_slug(new));
    let new_bold = format!("**{new}**");
    let mut count = 0;
    let mut rest = prose;
    while let Some(at) = [rest.find(&old_anchor), rest.find("**")]
        .into_iter()
        .flatten()
        .min()
    {
        let (before, from) = rest.split_at(at);
        out.push_str(before);
        if let Some(inside) = from.strip_prefix("**") {
            let Some((len, wrap)) = bold_len(from, old) else {
                out.push_str("**");
                rest = inside;
                continue;
            };
            count += 1;
            rest = &from[len..];
            let Some(wrap) = wrap else {
                out.push_str(&new_bold);
                continue;
            };
            // The break goes before the title, or after it when the title
            // is the first thing on its line.
            let line = out.rsplit('\n').next().unwrap_or_default(); // OK: rsplit gives one at least
            let first = line.chars().all(|c| " -*+.0123456789".contains(c));
            if !first && out.ends_with(' ') {
                out.truncate(out.trim_end_matches(' ').len());
                out.push_str(wrap);
                out.push_str(&new_bold);
            } else {
                out.push_str(&new_bold);
                if let Some(after) = rest.strip_prefix(' ') {
                    out.push_str(wrap);
                    rest = after;
                }
            }
            continue;
        }
        let after = &from[old_anchor.len()..];
        let whole = !after
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
        out.push_str(if whole { &new_anchor } else { &old_anchor });
        count += usize::from(whole);
        rest = after;
    }
    out.push_str(rest);
    count
}

/// The length of the bold `title` that `text` begins with, and the line
/// break inside it when it wraps, its indent included. `None` when `text`
/// begins with something else.
fn bold_len<'a>(text: &'a str, title: &str) -> Option<(usize, Option<&'a str>)> {
    let bold = format!("**{title}**");
    let mut wrap = None;
    let mut at = 0;
    for (n, word) in bold.split(' ').enumerate() {
        if n > 0 {
            let gap = text[at..].len() - text[at..].trim_start_matches([' ', '\n']).len();
            let space = &text[at..at + gap];
            match space.matches('\n').count() {
                0 if space == " " => {}
                1 => wrap = Some(space.trim_start_matches(' ')),
                _ => return None,
            }
            at += gap;
        }
        at += text[at..].strip_prefix(word).map(|_| word.len())?;
    }
    Some((at, wrap))
}

/// The cycle title an opening titled `title` was made under: `title` less
/// the default suffix, or all of it when it has none.
pub(crate) fn opening_stem(title: &str) -> &str {
    title.strip_suffix(" (opening)").unwrap_or(title) // OK: a title of the user's own is its own stem
}

/// The bookends of the cycle `## Closed` holds, a ladder's, read from
/// its `#### Rungs`.
pub(crate) fn closed_bookends(text: &str) -> Result<Bookends, String> {
    Bookends::of(&rungs_in(text, "## Closed")?)
}

/// A ladder made: its lines, and what a reader should know that the
/// lines do not refuse, a line each.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Ladder {
    pub lines: Vec<String>,
    pub findings: Vec<String>,
}

/// The ladder of the cycle `cycle`, a line per rung in `rungs`' order,
/// `commits` being the titles of the commits on its branch and
/// `current` the rung begun and not yet approved, committed for review
/// or not. The current rung is `(current)`, numbered by its position, a
/// rung a commit has the title of otherwise `(done)`, numbered too, and
/// every other rung is its link alone. `rung next` writes `(current)`
/// into the working copy, and `rung commit` keeps it in the commit it
/// makes, the rung's review, so a commit's tree claims no work not yet
/// begun and none not yet approved: the next `rung next` marks it done. A single-step cycle, its one commit under the bare
/// cycle title, is one unlinked rung, and so is a plan of one heading,
/// the cycle title itself, the simple single-step, its heading's
/// anchor being the cycle's own.
///
/// Refused: a title written twice, a ladder with no opening or no
/// closing, as [`Bookends::of`] reads them, a rung of the cycle's own
/// title, which a single-step's one commit takes, and a commit whose
/// title is no rung's, each naming what it found. A done
/// rung below the first rung not done is a finding, the ladder still
/// made, and so is a `current` that is no rung, or a committed one with
/// a later rung committed, its marker dropped.
pub(crate) fn ladder_of(
    cycle: &str,
    rungs: &[String],
    commits: &[String],
    current: Option<&str>,
) -> Result<Ladder, String> {
    for (i, r) in rungs.iter().enumerate() {
        if rungs[..i].contains(r) {
            return Err(format!(
                "the rung '{r}' is written twice under `#### Rungs`"
            ));
        }
    }
    Bookends::of(rungs)?;
    if rungs.iter().any(|r| r == cycle) {
        return Err(format!(
            "the rung '{cycle}' under `#### Rungs` has the cycle's own title, which is the one \
             commit's of `cycle close --squash`: give the rung another"
        ));
    }
    let strays: Vec<&String> = commits
        .iter()
        .filter(|c| c.as_str() != cycle && !rungs.contains(c))
        .collect();
    if !strays.is_empty() {
        return Err(format!(
            "{} on the cycle's branch {} no rung under `#### Rungs`, and every commit of a \
             cycle is a rung's: {}. To rename a committed rung, put its heading back and run `{VC} \
             rung describe`, which changes both, or re-describe the work @- to the new \
             heading, `{VC} squash -s <SCOPE> --title --body`",
            if strays.len() == 1 {
                "a commit's title".to_string()
            } else {
                format!("{} commits' titles", strays.len())
            },
            if strays.len() == 1 {
                "matches"
            } else {
                "match"
            },
            strays
                .iter()
                .map(|s| format!("'{s}'"))
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    if commits.iter().any(|c| c == cycle) {
        if commits.len() > 1 {
            return Err(format!(
                "the branch has a commit titled '{cycle}', a single-step cycle's one commit, \
                 beside {} more",
                commits.len() - 1
            ));
        }
        return Ok(Ladder {
            lines: vec![format!("- 0 (done) {cycle}")],
            findings: Vec::new(),
        });
    }
    let next = rungs.iter().position(|r| !commits.contains(r));
    let mut findings = Vec::new();
    let current = current.filter(|c| {
        let Some(at) = rungs.iter().position(|r| r == c) else {
            findings.push(format!(
                "the rung marked (current), '{c}', is no rung under `#### Rungs`, so the marker \
                 is dropped"
            ));
            return false;
        };
        // A committed rung is current while it is reviewed, so until a
        // later rung is committed.
        let later = rungs[at + 1..].iter().find(|r| commits.contains(r));
        if let Some(later) = later {
            findings.push(format!(
                "the rung marked (current), '{c}', is done, '{later}' after it committed, so the \
                 marker is dropped"
            ));
        }
        later.is_none()
    });
    let lines = rungs
        .iter()
        .enumerate()
        .map(|(i, r)| {
            let link = rung_link(r);
            if current == Some(r.as_str()) {
                format!("- {i} (current) {link}")
            } else if commits.contains(r) {
                if let Some(n) = next
                    && n < i
                {
                    findings.push(format!(
                        "the rung '{r}' is done and is below '{}', a rung not done",
                        rungs[n]
                    ));
                }
                format!("- {i} (done) {link}")
            } else {
                format!("- {link}")
            }
        })
        .collect();
    Ok(Ladder { lines, findings })
}

/// A ladder line with its link reduced to the title it shows,
/// `- 1 (done) [feat: x](TODO.md#feat-x)` to `- 1 (done) feat: x`,
/// for a terminal, where the link cannot be followed.
pub(crate) fn unlinked(line: &str) -> String {
    let Some(open) = line.find('[') else {
        return line.to_string();
    };
    let Some(close) = line[open..].find("](").map(|i| open + i) else {
        return line.to_string();
    };
    if !line.ends_with(')') {
        return line.to_string();
    }
    format!("{}{}", &line[..open], &line[open + 1..close])
}

/// A ladder line's parts by the ladder's grammar: its number and
/// marker, `(done)` or `(current)`, when it has them, and its title,
/// `None` when the line is no rung.
fn rung_parts(line: &str) -> Option<(Option<&str>, &str)> {
    let rest = line.strip_prefix("- ")?;
    let digits = rest.len() - rest.trim_start_matches(|c: char| c.is_ascii_digit()).len();
    let (marker, rest) = match digits {
        0 => (None, rest),
        _ => {
            let after = &rest[digits..];
            ["current", "done"].into_iter().find_map(|m| {
                after
                    .strip_prefix(&format!(" ({m}) "))
                    .map(|title| (Some(m), title))
            })?
        }
    };
    match rest.strip_prefix('[') {
        Some(linked) => linked
            .split_once(&format!("]({RECORD}#"))
            .and_then(|(title, slug)| Some((title, slug.strip_suffix(')')?)))
            .filter(|(title, slug)| !title.is_empty() && *slug == anchor_slug(title))
            .map(|(title, _)| (marker, title)),
        None => (!rest.trim().is_empty() && rest == rest.trim() && !rest.contains("]("))
            .then_some((marker, rest)),
    }
}

/// The rung marked `(current)` in `zTOC.md`'s `text`, the one started
/// and still the work `@`, `None` when no line of the ladder is.
pub(crate) fn current_of(text: &str) -> Option<String> {
    let (start, end) = section(text, LADDER)?;
    text[start..end]
        .lines()
        .filter_map(rung_parts)
        .find_map(|(marker, title)| (marker == Some("current")).then(|| title.to_string()))
}

/// `zTOC.md`'s `text` with the `(current)` marker gone from its ladder and
/// every other line as it was, for a ladder that cannot be made again.
pub(crate) fn without_current(text: &str) -> String {
    let Some((start, end)) = section(text, LADDER) else {
        return text.to_string();
    };
    let ladder: String = text[start..end]
        .split_inclusive('\n')
        .map(|line| match rung_parts(line.trim_end_matches('\n')) {
            Some((Some("current"), _)) => {
                let rung = line
                    .split_once(" (current) ")
                    .map_or(line, |(_, rung)| rung);
                format!("- {rung}")
            }
            _ => line.to_string(),
        })
        .collect();
    format!("{}{ladder}{}", &text[..start], &text[end..])
}

/// Whether the ladder in `zTOC.md`'s `text` has a rung marked `(done)`.
pub(crate) fn has_done(text: &str) -> bool {
    section(text, LADDER).is_some_and(|(start, end)| {
        text[start..end]
            .lines()
            .filter_map(rung_parts)
            .any(|(marker, _)| marker == Some("done"))
    })
}

/// The rung marked `(current)` in the workspace at `root`, read from
/// its `zTOC.md`, and carried through a retitle as [`carried`] does, so
/// every stage sees the heading the marker now belongs to.
pub(crate) fn current_rung(root: &Path) -> Result<Option<String>, String> {
    let p = root.join(LADDER_FILE);
    let text = std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
    let Some(current) = current_of(&text) else {
        return Ok(None);
    };
    let rungs = std::fs::read_to_string(root.join(RECORD))
        .ok()
        .and_then(|todo| rung_titles(&todo).ok());
    Ok(Some(match rungs {
        Some(rungs) => carried(&ladder_titles(&text), &rungs, &current).unwrap_or(current),
        None => current,
    }))
}

/// The titles of the rungs of the ladder in `zTOC.md`'s `text`, in its
/// order, marked or not.
fn ladder_titles(text: &str) -> Vec<String> {
    section(text, LADDER).map_or_else(Vec::new, |(start, end)| {
        text[start..end]
            .lines()
            .filter_map(rung_parts)
            .map(|(_, title)| title.to_string())
            .collect()
    })
}

/// The heading a `(current)` marker on `current` moves to when its rung
/// was retitled: `current` is no heading of `rungs` but a rung of the
/// ladder `ladder`, exactly one heading is new to the ladder and one
/// rung gone from it, `current` that one, and the new heading is at its
/// position. `None` otherwise, the marker then dropped as before.
fn carried(ladder: &[String], rungs: &[String], current: &str) -> Option<String> {
    if rungs.iter().any(|r| r == current) {
        return None;
    }
    let gone: Vec<usize> = (0..ladder.len())
        .filter(|&i| !rungs.contains(&ladder[i]))
        .collect();
    let new: Vec<usize> = (0..rungs.len())
        .filter(|&i| !ladder.contains(&rungs[i]))
        .collect();
    match (gone.as_slice(), new.as_slice()) {
        ([g], [n]) if g == n && ladder[*g] == current => Some(rungs[*n].clone()),
        _ => None,
    }
}

/// Whether `line`, a left-margin bullet, is a rung by the ladder's
/// grammar: `- `, then optionally a number and `(done)` or
/// `(current)`, then the title, linked to its slug in the record or,
/// for a single-step cycle, bare.
fn is_rung(line: &str) -> bool {
    rung_parts(line).is_some()
}

/// `zTOC.md`'s text with `lines` as its ladder. Refused, with nothing
/// edited, when there is no `## Ladder`, or when a line of the ladder
/// there does not fit the grammar, each such line named: a rung is a
/// left-margin bullet, and anything else but a blank line and the
/// skeleton's `_None._` is a line the rewrite would lose.
pub(crate) fn written_ladder(text: &str, lines: &[String]) -> Result<String, String> {
    let ladder = section(text, LADDER)
        .ok_or_else(|| format!("{LADDER_FILE} has no `{LADDER}` to write the cycle's ladder in"))?;
    let misfits: Vec<String> = text[ladder.0..ladder.1]
        .lines()
        .filter(|l| !l.trim().is_empty() && l.trim() != "_None._" && !is_rung(l))
        .map(|l| format!("  {l}"))
        .collect();
    if !misfits.is_empty() {
        return Err(format!(
            "{LADDER_FILE}'s `{LADDER}` holds {} that a rung's grammar does not fit, `- [N \
             (done|current)] [<title>]({RECORD}#<slug>)`, so nothing is edited:\n{}",
            if misfits.len() == 1 {
                "a line".to_string()
            } else {
                format!("{} lines", misfits.len())
            },
            misfits.join("\n")
        ));
    }
    Ok(with_content(text, ladder, |_| true, &lines.join("\n")))
}

/// The cycle's ladder planned from the workspace at `root`: the cycle
/// title and the rung headings read from `TODO.md`, `commits` the
/// titles on the branch, `current` the rung marked `(current)`, and
/// `zTOC.md`'s new text, `None` when the ladder there is as made
/// already.
#[derive(Debug)]
pub(crate) struct LadderPlan {
    pub ladder: Ladder,
    pub edit: Option<FileEdit>,
}

/// Plan the ladder, reading both files and writing neither.
pub(crate) fn plan_ladder(
    root: &Path,
    commits: &[String],
    current: Option<&str>,
) -> Result<LadderPlan, String> {
    let read = |name: &str| {
        let p = root.join(name);
        std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))
    };
    let todo = read(RECORD)?;
    let mut ladder = ladder_of(&cycle_title(&todo)?, &rung_titles(&todo)?, commits, current)?;
    let old = read(LADDER_FILE)?;
    if let (Some(was), Some(now)) = (current_of(&old), current)
        && was != now
        && ladder_titles(&old).contains(&was)
        && !rung_titles(&todo)?.contains(&was)
    {
        ladder.findings.push(format!(
            "the rung marked (current), '{was}', is retitled '{now}', so the marker is carried \
             to it"
        ));
    }
    let text = written_ladder(&old, &ladder.lines)?;
    let edit = (text != old).then(|| FileEdit {
        path: root.join(LADDER_FILE),
        text,
    });
    Ok(LadderPlan { ladder, edit })
}

/// One file's edit, planned: its path and its new text.
#[derive(Debug)]
pub(crate) struct FileEdit {
    pub path: PathBuf,
    pub text: String,
}

/// What `cycle plan` writes, planned before anything is made.
#[derive(Debug, Default)]
pub(crate) struct OpenRecord {
    /// The files written, the record then the ladder.
    pub edits: Vec<FileEdit>,
    /// What the edits do, and what was left out and why, a line each.
    pub did: Vec<String>,
}

/// The `TODO.md` `vc init` writes, and `cycle plan` when there is
/// none: the headings the
/// record needs, a cycle's home and the one it moves to, and the
/// sections the agent-files read first and rank by, `## Todo` and `##
/// Closed` empty, so no placeholder is left when a cycle fills them.
pub(crate) const TODO_SKELETON: &str = "\
# Todo list

## Continuation notes

_None._

## In Progress

_No cycle currently in progress._

## Waiting

Important work that cannot start yet. Each entry says what it waits on, `Waits on`.

## Todo

## Ideas

Items not yet solid enough for `## Todo`.

## Closed
";

/// The `zTOC.md` `vc init` writes, and `cycle plan` when there is
/// none: the ladder's heading.
pub(crate) const LADDER_SKELETON: &str = "\
# TOC

## Ladder

_None._
";

/// Plan the record of the cycle `title` in the workspace at `root`,
/// reading and checking both files, so a refusal comes before the
/// bookmark is made. A file missing, in a workspace made before `vc
/// init` wrote them, is planned from its skeleton, [`TODO_SKELETON`] or
/// [`LADDER_SKELETON`], as `init` writes it.
pub(crate) fn plan_open(root: &Path, title: &str) -> Result<OpenRecord, String> {
    let mut plan = OpenRecord::default();
    let record = root.join(RECORD);
    let ladder = root.join(LADDER_FILE);
    let read = |name: &str, p: &Path, skeleton: &str, did: &mut Vec<String>| {
        if p.is_file() {
            return std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()));
        }
        did.push(format!(
            "write {name}, a skeleton, since {} has none",
            root.display()
        ));
        Ok(skeleton.to_string())
    };
    let mut made = Vec::new();
    let todo = read(RECORD, &record, TODO_SKELETON, &mut made)?;
    let toc = read(LADDER_FILE, &ladder, LADDER_SKELETON, &mut made)?;
    let (text, did) = opened_record(&todo, title)?;
    plan.did = made;
    plan.did.extend(did);
    plan.edits.push(FileEdit { path: record, text });
    let text = opened_ladder(&toc, title)?;
    plan.did.push(format!(
        "replace the ladder in {LADDER_FILE} with the opening and the closing"
    ));
    plan.edits.push(FileEdit { path: ladder, text });
    Ok(plan)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A `TODO.md` between cycles: a last cycle in `## Closed`, two
    /// `## Todo` entries, and a fenced heading that is none.
    pub(crate) const TODO: &str = "\
# Todo list

## Continuation notes

_None._

## In Progress

The record's home.

_No cycle currently in progress._

## Todo

Entries in priority order.

### feat: a cycle

What is wrong, in a sentence.

```
### not a heading
```

### fix: another

Its text.

## Closed

The last cycle's record.

### chore: the last cycle

#### Problem

Old.

# References

[1]: notes/x.md
";

    /// A `zTOC.md` holding the last cycle's ladder.
    pub(crate) const ZTOC: &str = "\
# TOC

## Ladder

- 0 (done) chore: the last cycle

## The TOC

- [TODO.md](TODO.md): the todo list.
";

    /// The entry is moved, not copied, into the scaffold, `## Closed` is
    /// emptied with its intro kept, and the rest is as it was.
    #[test]
    fn open_moves_the_entry_and_empties_closed() {
        let (new, did) = opened_record(TODO, "feat: a cycle").expect("opened");
        assert_eq!(did.len(), 2, "{did:?}");
        assert!(did[0].contains("`## Closed`"), "{did:?}");
        let expect = "\
## In Progress

The record's home.

### feat: a cycle

#### Problem

What is wrong, in a sentence.

```
### not a heading
```

#### Solution

_To write._

#### Acceptance check

_To write._

#### Deliberation

_None._

#### Rungs

The rung subsections, in the ladder's order. The ladder itself is in `zTOC.md > ## Ladder`.

##### feat: a cycle (opening)

The cycle's first commit, carrying its plan: the bookmark, the last cycle's record deleted, and the
Todo entry moved into this block.

##### feat: a cycle (closing)

Closing out the cycle.

## Todo

Entries in priority order.

### fix: another

Its text.

## Closed

The last cycle's record.

# References
";
        assert!(new.contains(expect), "{new}");
        assert!(
            new.starts_with("# Todo list\n\n## Continuation notes\n\n_None._\n\n## In Progress")
        );
        assert!(new.ends_with("# References\n\n[1]: notes/x.md\n"), "{new}");
        assert_eq!(
            new.matches("feat: a cycle\n").count(),
            1,
            "moved, not copied"
        );
    }

    /// No entry of the title is an empty scaffold, said, and the
    /// `## Todo` entries stay.
    #[test]
    fn open_without_an_entry_writes_an_empty_scaffold() {
        let (new, did) = opened_record(TODO, "feat: unplanned").expect("opened");
        assert!(did.iter().any(|d| d.contains("empty scaffold")), "{did:?}");
        assert!(
            new.contains("### feat: unplanned\n\n#### Problem\n\n_To write._\n"),
            "{new}"
        );
        assert!(new.contains("### feat: a cycle\n\nWhat is wrong"), "{new}");
    }

    /// A cycle in progress, and a record with no `## In Progress`, are
    /// refused, the first naming the cycle.
    #[test]
    fn open_refuses_a_cycle_in_progress() {
        let (running, _) = opened_record(TODO, "feat: a cycle").expect("opened");
        let err = opened_record(&running, "fix: another").unwrap_err();
        assert!(err.contains("'feat: a cycle' is in progress"), "{err}");
        for way in [
            "cycle close <TARGET>`",
            "--squash`",
            "--dead-end`",
            "cycle status`",
        ] {
            assert!(err.contains(way), "{way} is not named: {err}");
        }
        let err = opened_record("# Todo list\n\n## Todo\n", "feat: x").unwrap_err();
        assert!(err.contains("no `## In Progress`"), "{err}");
    }

    /// A record whose sections are the file's last and hold nothing
    /// keeps its one trailing newline.
    #[test]
    fn open_at_the_files_end() {
        let text = "## In Progress\n\n_No cycle currently in progress._\n";
        let (new, did) = opened_record(text, "feat: x").expect("opened");
        assert!(new.ends_with("Closing out the cycle.\n"), "{new}");
        assert!(!new.contains(NONE_IN_PROGRESS), "{new}");
        assert!(did.iter().any(|d| d.contains("no `## Closed`")), "{did:?}");
    }

    /// The ladder is replaced with the opening and the closing, neither
    /// marked, each linked by its title's slug, and `## The TOC` stays.
    #[test]
    fn open_replaces_the_ladder() {
        let new = opened_ladder(ZTOC, "feat: a cycle").expect("ladder");
        assert_eq!(
            new,
            "\
# TOC

## Ladder

- [feat: a cycle (opening)](TODO.md#feat-a-cycle-opening)
- [feat: a cycle (closing)](TODO.md#feat-a-cycle-closing)

## The TOC

- [TODO.md](TODO.md): the todo list.
"
        );
        let err = opened_ladder("# TOC\n", "feat: x").unwrap_err();
        assert!(err.contains("no `## Ladder`"), "{err}");
    }

    /// The cycle title and the rungs are read from the record, the
    /// rungs' own subheadings and a later item's headings left out.
    #[test]
    fn the_rungs_are_the_headings_under_rungs() {
        let (opened, _) = opened_record(TODO, "feat: a cycle").expect("opened");
        assert_eq!(cycle_title(&opened).unwrap(), "feat: a cycle");
        assert_eq!(
            rung_titles(&opened).unwrap(),
            ["feat: a cycle (opening)", "feat: a cycle (closing)"]
        );
        let more = opened.replace(
            "##### feat: a cycle (closing)",
            "##### feat: a rung\n\n###### a detail\n\n```\n##### fenced\n```\n\n\
             ##### feat: a cycle (closing)",
        );
        assert_eq!(
            rung_titles(&more).unwrap(),
            [
                "feat: a cycle (opening)",
                "feat: a rung",
                "feat: a cycle (closing)"
            ]
        );
        let err = cycle_title(TODO).unwrap_err();
        assert!(err.contains("no cycle in progress"), "{err}");
        let err = rung_titles(&opened.replace("#### Rungs", "#### Steps")).unwrap_err();
        assert!(err.contains("no `#### Rungs`"), "{err}");
    }

    /// A rung's heading with too few `#` ends the list, and its line is
    /// named: with rungs after it, and at the end, the closing's own. An
    /// item of the record that is no rung may follow the list.
    #[test]
    fn a_rung_heading_with_too_few_marks_is_refused() {
        let (opened, _) = opened_record(TODO, "feat: x").expect("opened");
        let closing = "##### feat: x (closing)";
        let rung = |marks: &str| {
            opened.replace(closing, &format!("{marks} feat: one\n\nIt.\n\n{closing}"))
        };
        assert_eq!(rung_titles(&rung("#####")).expect("three").len(), 3);
        for (marks, count) in [("####", "four"), ("###", "three")] {
            let text = rung(marks);
            let heading = format!("{marks} feat: one");
            let at = text.lines().position(|l| l == heading).expect("there") + 1;
            let err = rung_titles(&text).unwrap_err();
            assert!(err.starts_with(&format!("line {at} of TODO.md ")), "{err}");
            assert!(err.contains(&format!("it has {count} `#`")), "{err}");
        }
        let err = rung_titles(&opened.replace(closing, &closing[1..])).unwrap_err();
        assert!(err.contains("'feat: x (closing)'"), "{err}");
        let more = opened.replace(closing, &format!("{closing}\n\nIt.\n\n#### Notes"));
        assert_eq!(rung_titles(&more).expect("an item after").len(), 2);
    }

    fn rungs() -> Vec<String> {
        [
            "feat: c (opening)",
            "feat: one",
            "feat: two",
            "feat: c (closing)",
        ]
        .map(String::from)
        .to_vec()
    }

    fn titles(t: &[&str]) -> Vec<String> {
        t.iter().map(|s| s.to_string()).collect()
    }

    /// A commit that is no rung's is refused, the verb agreeing with
    /// the count, one title "matches", several "match".
    #[test]
    fn a_stray_commit_is_refused_in_agreement() {
        let one = ladder_of("feat: c", &rungs(), &titles(&["feat: x"]), None).unwrap_err();
        assert!(
            one.starts_with("a commit's title on the cycle's branch matches no rung"),
            "{one}"
        );
        let two =
            ladder_of("feat: c", &rungs(), &titles(&["feat: x", "feat: y"]), None).unwrap_err();
        assert!(
            two.starts_with("2 commits' titles on the cycle's branch match no rung"),
            "{two}"
        );
    }

    /// A rung with a commit is done, numbered by its position, and the
    /// rest are links alone, none marked current.
    #[test]
    fn the_markers_are_computed_from_the_commits() {
        let made = ladder_of(
            "feat: c",
            &rungs(),
            &titles(&["feat: c (opening)", "feat: one"]),
            None,
        )
        .expect("made");
        assert_eq!(
            made.lines,
            [
                "- 0 (done) [feat: c (opening)](TODO.md#feat-c-opening)",
                "- 1 (done) [feat: one](TODO.md#feat-one)",
                "- [feat: two](TODO.md#feat-two)",
                "- [feat: c (closing)](TODO.md#feat-c-closing)",
            ]
        );
        assert!(made.findings.is_empty());

        let all = ladder_of("feat: c", &rungs(), &rungs(), None).expect("made");
        assert!(all.lines.iter().all(|l| l.contains("(done)")), "{all:?}");

        let made = ladder_of(
            "feat: c",
            &rungs(),
            &titles(&["feat: c (opening)", "feat: two"]),
            None,
        )
        .expect("made");
        assert_eq!(made.lines[1], "- [feat: one](TODO.md#feat-one)");
        assert_eq!(made.lines[2], "- 2 (done) [feat: two](TODO.md#feat-two)");
        assert_eq!(
            made.findings,
            ["the rung 'feat: two' is done and is below 'feat: one', a rung not done"]
        );
        let none = ladder_of("feat: c", &rungs(), &[], None).expect("made");
        assert!(
            none.lines.iter().all(|l| l.starts_with("- [")),
            "{:?}",
            none.lines
        );
    }

    /// A single-step cycle's one commit, under the bare title, is one
    /// unlinked rung.
    #[test]
    fn a_single_step_cycle_is_one_unlinked_rung() {
        let two = titles(&["feat: c (opening)", "feat: c (closing)"]);
        let made = ladder_of("feat: c", &two, &titles(&["feat: c"]), None).expect("made");
        assert_eq!(made.lines, ["- 0 (done) feat: c"]);
        let err = ladder_of(
            "feat: c",
            &two,
            &titles(&["feat: c", "feat: c (opening)"]),
            None,
        )
        .unwrap_err();
        assert!(err.contains("single-step"), "{err}");
    }

    /// A commit that is no rung's, a rung written twice, and a ladder of
    /// one heading or none are refused, each named.
    #[test]
    fn a_ladder_that_does_not_fit_the_record_is_refused() {
        let err = ladder_of(
            "feat: c",
            &rungs(),
            &titles(&["feat: c (opening)", "wip"]),
            None,
        )
        .unwrap_err();
        assert!(err.contains("'wip'") && err.contains("no rung"), "{err}");
        let mut twice = rungs();
        twice.insert(2, "feat: one".into());
        let err = ladder_of("feat: c", &twice, &[], None).unwrap_err();
        assert!(err.contains("written twice"), "{err}");
        for few in [0, 1] {
            let err = ladder_of("feat: c", &rungs()[..few], &[], None).unwrap_err();
            assert!(err.contains("an opening and a closing"), "{err}");
        }
    }

    /// The rung started is marked `(current)`, numbered, and one done
    /// or no rung keeps no marker, said as a finding.
    /// A plan of one heading, the cycle title, is refused: a single-step
    /// is the plan, one rung, and `cycle close --squash`. The one commit
    /// that makes still ladders as one rung, done.
    #[test]
    fn one_heading_is_refused() {
        let one = titles(&["feat: c"]);
        let err = ladder_of("feat: c", &one, &[], None).unwrap_err();
        assert!(
            err.contains("one heading, 'feat: c'") && err.contains("cycle close --squash"),
            "{err}"
        );
        let done = ladder_of("feat: c", &rungs(), &one, None).expect("made");
        assert_eq!(done.lines, ["- 0 (done) feat: c"]);
    }

    /// The bookends are the first and the last heading, read and not
    /// derived, so a cycle retitled after its opening is committed keeps
    /// the opening's old title and ladders it done.
    #[test]
    fn the_bookends_are_read_from_the_headings() {
        let kept = titles(&["feat: old (opening)", "feat: one", "feat: old (closing)"]);
        let ends = Bookends::of(&kept).expect("bookends");
        assert_eq!(ends.opening, "feat: old (opening)");
        assert_eq!(ends.closing, "feat: old (closing)");
        assert_eq!(ends.dead_end(), "feat: old (dead-end closing)");
        let made =
            ladder_of("feat: new", &kept, &titles(&["feat: old (opening)"]), None).expect("made");
        assert_eq!(
            made.lines,
            [
                "- 0 (done) [feat: old (opening)](TODO.md#feat-old-opening)",
                "- [feat: one](TODO.md#feat-one)",
                "- [feat: old (closing)](TODO.md#feat-old-closing)",
            ]
        );
        let err = Bookends::of(&titles(&["feat: old (opening)"])).unwrap_err();
        assert!(
            err.contains("one heading") && err.contains("a closing"),
            "{err}"
        );
        let err = Bookends::of(&[]).unwrap_err();
        assert!(
            err.contains("no heading") && err.contains("an opening"),
            "{err}"
        );
    }

    /// Bookends with no suffix are the first and the last heading, a
    /// retitle keeps them, and a dead end's suffix is added. A heading
    /// ending in the word is not the bare form, and one of the cycle's
    /// own title is refused.
    #[test]
    fn a_suffix_is_a_convention() {
        let free = titles(&["docs: plan the opening", "feat: one", "docs: wrap up"]);
        let ends = Bookends::of(&free).expect("bookends");
        assert_eq!(ends.opening, "docs: plan the opening");
        assert_eq!(ends.closing, "docs: wrap up");
        assert_eq!(ends.retitled("feat: new"), ends);
        assert_eq!(ends.dead_end(), "docs: wrap up (dead-end closing)");
        ladder_of("feat: c", &free, &free[..1], None).expect("a ladder");
        let mixed = titles(&["docs: plan", "feat: old (closing)"]);
        let made = Bookends::of(&mixed).expect("bookends").retitled("feat: n");
        assert_eq!(
            (made.opening.as_str(), made.closing.as_str()),
            ("docs: plan", "feat: n (closing)")
        );
        let own = titles(&["feat: c", "docs: wrap up"]);
        let err = ladder_of("feat: c", &own, &[], None).unwrap_err();
        assert!(err.contains("the cycle's own title"), "{err}");
    }

    /// Bookends in the bare form, written through 0.87.4, are read as the
    /// parentheses are, and every title derived from one keeps its form.
    #[test]
    fn the_bare_form_is_recognized_and_kept() {
        let bare = titles(&["feat: old opening", "feat: one", "feat: old closing"]);
        let ends = Bookends::of(&bare).expect("bookends");
        assert_eq!(ends.dead_end(), "feat: old dead-end closing");
        assert_eq!(
            ends.retitled("feat: new"),
            Bookends {
                opening: "feat: new opening".into(),
                closing: "feat: new closing".into(),
            }
        );
        let written = titles(&["feat: old (opening)", "feat: old (closing)"]);
        assert_eq!(
            Bookends::of(&written)
                .expect("bookends")
                .retitled("feat: new"),
            Bookends {
                opening: "feat: new (opening)".into(),
                closing: "feat: new (closing)".into(),
            }
        );
    }

    /// A retitle rewrites the cycle's heading, each whole anchor, and each
    /// bold reference, keeping a bookend's anchor that only begins with
    /// the old slug, and nothing inside fenced code.
    #[test]
    fn a_retitle_rewrites_every_reference() {
        let text = "## In Progress\n\n### feat: old\n\nSee **feat: old** and \
                    [it](TODO.md#feat-old), not [o](TODO.md#feat-old-opening) or #feat-older.\n\n\
                    ```\n### feat: old\n**feat: old**\n```\n\n#### Rungs\n\n\
                    ##### feat: old (opening)\n\n##### feat: old (closing)\n";
        let (new, count) = rewritten(text, "### ", "feat: old", "feat: new");
        assert_eq!(count, 3);
        assert!(new.contains("### feat: new\n\nSee **feat: new** and [it](TODO.md#feat-new)"));
        assert!(new.contains("[o](TODO.md#feat-old-opening) or #feat-older."));
        assert!(
            new.contains("```\n### feat: old\n**feat: old**\n```"),
            "{new}"
        );
        assert!(new.contains("##### feat: old (opening)\n\n##### feat: old (closing)\n"));
        assert_eq!(cycle_title(&new).unwrap(), "feat: new");
    }

    /// A bold reference that wraps is renamed, its break kept beside the
    /// title, and one across a blank line is no reference.
    #[test]
    fn a_wrapped_reference_is_renamed() {
        let to = |text: &str| rewritten(text, "##### ", "docs: a long one", "feat: new");
        assert_eq!(
            to("- Up to **docs:\n  a long one**. More.\n"),
            ("- Up to\n  **feat: new**. More.\n".to_string(), 1)
        );
        assert_eq!(
            to("- **docs: a\n  long one** is it.\n"),
            ("- **feat: new**\n  is it.\n".to_string(), 1)
        );
        assert_eq!(
            to("- **docs: a\n  long one**: it.\n"),
            ("- **feat: new**: it.\n".to_string(), 1)
        );
        for kept in [
            "**docs:\n\na long one**\n",
            "**docs: a long one more**\n",
            "a ** b\n",
        ] {
            assert_eq!(to(kept), (kept.to_string(), 0));
        }
    }

    /// A marker is carried only when one rung is retitled, at its own
    /// position, the marked one, and is otherwise left as it is.
    #[test]
    fn the_marker_is_carried_through_one_retitle() {
        let ladder = titles(&["o (opening)", "a", "b", "o (closing)"]);
        let renamed = titles(&["o (opening)", "a2", "b", "o (closing)"]);
        assert_eq!(carried(&ladder, &renamed, "a").as_deref(), Some("a2"));
        assert_eq!(carried(&ladder, &ladder, "a"), None, "no retitle");
        assert_eq!(carried(&ladder, &renamed, "b"), None, "not the marked one");
        let two = titles(&["o (opening)", "a2", "b2", "o (closing)"]);
        assert_eq!(carried(&ladder, &two, "a"), None, "two retitled");
        let moved = titles(&["o (opening)", "b", "a2", "o (closing)"]);
        assert_eq!(carried(&ladder, &moved, "a"), None, "moved too");
    }

    /// A closed ladder's landmark may carry its closing's heading or the
    /// dead-end form, read from the closed block, and a single-step's the
    /// bare title, whatever the cycle is titled now.
    #[test]
    fn the_landmarks_are_read_from_the_closed_block() {
        let ladder = "## Closed\n\n### feat: new\n\n#### Rungs\n\n##### feat: old (opening)\n\n\
                      ##### feat: old (closing)\n";
        assert_eq!(
            landmarks(ladder),
            [
                "feat: new",
                "feat: old (dead-end closing)",
                "feat: old (closing)"
            ]
        );
        assert_eq!(
            closed_bookends(ladder).expect("bookends").opening,
            "feat: old (opening)"
        );
        let single = "## Closed\n\n### feat: one\n\n#### Problem\n\nx\n";
        assert_eq!(landmarks(single), ["feat: one"]);
        assert!(landmarks("## Closed\n").is_empty());
    }

    /// The current rung is marked from `rung next` until the next
    /// `rung next`, its review commit included, and done after.
    #[test]
    fn the_current_rung_is_marked_until_it_is_done() {
        let opened = titles(&["feat: c (opening)"]);
        let made = ladder_of("feat: c", &rungs(), &opened, Some("feat: one")).expect("made");
        assert_eq!(
            made.lines[..3],
            [
                "- 0 (done) [feat: c (opening)](TODO.md#feat-c-opening)",
                "- 1 (current) [feat: one](TODO.md#feat-one)",
                "- [feat: two](TODO.md#feat-two)",
            ]
        );
        assert!(made.findings.is_empty(), "{:?}", made.findings);

        let none = ladder_of("feat: c", &rungs(), &[], Some("feat: c (opening)")).expect("made");
        assert_eq!(
            none.lines[0],
            "- 0 (current) [feat: c (opening)](TODO.md#feat-c-opening)"
        );

        // Committed, the rung stays current while it is reviewed, and the
        // rungs before it are done.
        let one = titles(&["feat: c (opening)", "feat: one"]);
        let review = ladder_of("feat: c", &rungs(), &one, Some("feat: one")).expect("made");
        assert_eq!(
            review.lines[..3],
            [
                "- 0 (done) [feat: c (opening)](TODO.md#feat-c-opening)",
                "- 1 (current) [feat: one](TODO.md#feat-one)",
                "- [feat: two](TODO.md#feat-two)",
            ]
        );
        assert!(review.findings.is_empty(), "{:?}", review.findings);

        // `rung next` moves the marker on, the reviewed rung done.
        let next = ladder_of("feat: c", &rungs(), &one, Some("feat: two")).expect("made");
        assert_eq!(next.lines[1], "- 1 (done) [feat: one](TODO.md#feat-one)");
        assert_eq!(next.lines[2], "- 2 (current) [feat: two](TODO.md#feat-two)");

        // A later rung committed makes it done, the marker dropped.
        let two = titles(&["feat: c (opening)", "feat: one", "feat: two"]);
        let done = ladder_of("feat: c", &rungs(), &two, Some("feat: one")).expect("made");
        assert_eq!(done.lines[1], "- 1 (done) [feat: one](TODO.md#feat-one)");
        assert_eq!(
            done.findings,
            [
                "the rung marked (current), 'feat: one', is done, 'feat: two' after it committed, \
                 so the marker is dropped"
            ]
        );
        let gone = ladder_of("feat: c", &rungs(), &opened, Some("feat: renamed")).expect("made");
        assert!(gone.findings[0].contains("no rung"), "{gone:?}");
    }

    /// The current rung is read back from the ladder, linked or bare,
    /// and a ladder with none has none.
    #[test]
    fn the_current_rung_is_read_from_the_ladder() {
        let marked = ZTOC.replace(
            "- 0 (done) chore: the last cycle",
            "- 0 (done) [feat: c (opening)](TODO.md#feat-c-opening)\n\
             - 1 (current) [feat: one](TODO.md#feat-one)",
        );
        assert_eq!(current_of(&marked).as_deref(), Some("feat: one"));
        assert_eq!(current_of(ZTOC), None);
        let bare = ZTOC.replace("- 0 (done) chore", "- 0 (current) chore");
        assert_eq!(current_of(&bare).as_deref(), Some("chore: the last cycle"));
    }

    /// A link is reduced to its title, and an unlinked line is as it was.
    #[test]
    fn a_ladder_line_unlinked() {
        assert_eq!(
            unlinked("- 1 (done) [feat: one](TODO.md#feat-one)"),
            "- 1 (done) feat: one"
        );
        assert_eq!(unlinked("- [feat: two](TODO.md#feat-two)"), "- feat: two");
        assert_eq!(unlinked("- 0 (done) feat: x"), "- 0 (done) feat: x");
    }

    /// The grammar: a rung is a left-margin bullet, numbered and
    /// marked `(done)` or `(current)` or neither, its link's slug the
    /// title's.
    #[test]
    fn the_ladders_grammar() {
        for fits in [
            "- 0 (done) [feat: c (opening)](TODO.md#feat-c-opening)",
            "- 12 (current) [feat: one](TODO.md#feat-one)",
            "- [feat: c (closing)](TODO.md#feat-c-closing)",
            "- 0 (done) feat: c",
            "- feat: c",
        ] {
            assert!(is_rung(fits), "{fits}");
        }
        for misfit in [
            "* [feat: one](TODO.md#feat-one)",
            "- 1 [feat: one](TODO.md#feat-one)",
            "- 1 (started) [feat: one](TODO.md#feat-one)",
            "- (done) [feat: one](TODO.md#feat-one)",
            "- [feat: one](TODO.md#feat-two)",
            "- [feat: one](#feat-one)",
            "  - [feat: one](TODO.md#feat-one)",
            "- ",
        ] {
            assert!(!is_rung(misfit), "{misfit}");
        }
    }

    /// The items still reading the scaffold's placeholder are named, and
    /// written ones are not.
    #[test]
    fn the_unwritten_items_are_named() {
        let (opened, _) = opened_record(TODO, "feat: a cycle").expect("opened");
        assert_eq!(unwritten_items(&opened), ["Solution", "Acceptance check"]);
        let (empty, _) = opened_record(TODO, "feat: unplanned").expect("opened");
        assert_eq!(
            unwritten_items(&empty),
            ["Problem", "Solution", "Acceptance check"]
        );
        let written = empty.replace("#### Solution\n\n_To write._", "#### Solution\n\nDo it.");
        assert_eq!(unwritten_items(&written), ["Problem", "Acceptance check"]);
        assert!(unwritten_items(TODO).is_empty(), "no cycle in progress");
    }

    /// A single-step cycle's closed block loses its `#### Rungs`, and
    /// the rest of the file is as it was.
    #[test]
    fn a_single_step_closed_block_has_no_rungs() {
        let moved = "\
## In Progress

_No cycle currently in progress._

## Closed

The last cycle's record.

### feat: a cycle

#### Deliberation

_None._

#### Rungs

The rung subsections.

##### feat: a cycle (opening)

Its intent.

##### feat: a cycle (closing)

Closing out the cycle.

# References

[1]: x.md
";
        let stripped = without_closed_rungs(moved);
        assert_eq!(
            stripped,
            "\
## In Progress

_No cycle currently in progress._

## Closed

The last cycle's record.

### feat: a cycle

#### Deliberation

_None._

# References

[1]: x.md
"
        );
        assert_eq!(without_closed_rungs(TODO), TODO, "nothing to strip");
        let at_end = moved.replace("# References\n\n[1]: x.md\n", "");
        let stripped = without_closed_rungs(&at_end);
        assert!(
            stripped.ends_with("#### Deliberation\n\n_None._\n"),
            "{stripped}"
        );
    }

    /// A ladder is written over one whose lines fit, a `(current)` line
    /// among them, and a line that does not is named with nothing
    /// edited.
    #[test]
    fn a_ladder_is_written_over_one_that_fits() {
        let lines = titles(&["- 0 (done) [feat: c (opening)](TODO.md#feat-c-opening)"]);
        let new = written_ladder(ZTOC, &lines).expect("written");
        assert!(
            new.contains("## Ladder\n\n- 0 (done) [feat: c (opening)]"),
            "{new}"
        );
        let older = ZTOC.replace(
            "- 0 (done) chore: the last cycle",
            "- 0 (done) [feat: c (opening)](TODO.md#feat-c-opening)\n\
             - 1 (current) [feat: one](TODO.md#feat-one)",
        );
        let new = written_ladder(&older, &lines).expect("a ladder with a current rung fits");
        assert!(!new.contains("(current)"), "{new}");
        assert!(new.contains("\n\n## The TOC\n"), "{new}");
        let skeleton = ZTOC.replace("- 0 (done) chore: the last cycle", "_None._");
        written_ladder(&skeleton, &lines).expect("the skeleton fits");

        let odd = ZTOC.replace("- 0 (done) chore", "A note.\n- 0 done chore");
        let err = written_ladder(&odd, &lines).unwrap_err();
        assert!(
            err.contains("2 lines") && err.contains("A note.") && err.contains("nothing is edited"),
            "{err}"
        );
    }
}
