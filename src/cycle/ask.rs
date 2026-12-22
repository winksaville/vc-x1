//! `cycle plan start` with no title: the user's editor asks for it, and
//! for the opening's body.
//!
//! - The editor opens on the title of the first `## Todo` entry, the
//!   next cycle for most, and on the default body. So the user sees the
//!   title before anything starts.
//! - A text saved as it is starts the cycle, since the title offered may
//!   be the one wanted. An empty text starts nothing.
//! - What would refuse any title, a cycle in progress for one, refuses
//!   before the editor opens. When the start is refused after it, the
//!   text is kept in its file.

use std::path::PathBuf;

use log::info;

use super::{OpenCycle, opening_template, pending, record, refuse_pair_at, rung};
use crate::context::Context;
use crate::editor::Editor;
use crate::open::OpenParams;

/// A plan's start that has no title yet, its other options read.
#[derive(Debug)]
pub struct AskCycle {
    pub work: PathBuf,
    pub agent: Option<PathBuf>,
    /// The agent repo whose `@` gets a copy of the description.
    pub copy_to: Option<PathBuf>,
    pub ver: Option<String>,
    pub dry_run: bool,
}

/// The command, as its messages name it.
const LABEL: &str = "cycle plan start";

/// The lines under the text that the user edits.
const HELP: &str = "JJ: The first line is the new cycle's title, offered from the first entry of\n\
    JJ: ## Todo, and the rest is the body of its opening. A Todo entry with this\n\
    JJ: title becomes the cycle's record.\n\
    JJ: Save it to start the cycle, changed or not. Empty it to start nothing.\n\
    JJ: Lines starting with \"JJ:\" are removed.\n";

/// Ask for the title and the body in the user's editor, then start the
/// cycle. Refused with no terminal, and in a dry run.
pub(super) fn ask(ctx: &mut Context, a: &AskCycle) -> Result<(), Box<dyn std::error::Error>> {
    let why = match (a.dry_run, ctx.stdin_is_tty) {
        (true, _) => "--dry-run opens no editor",
        (false, false) => "stdin is no terminal, so no editor asks for the title",
        (false, true) => "",
    };
    if !why.is_empty() {
        return Err(format!(
            "{LABEL}: {why}: --title gives it, or --bookmark makes the bookmarks alone"
        )
        .into());
    }
    let settings = &ctx.session(&a.work)?.settings;
    let editor = Editor::of(settings, |name| std::env::var(name).ok())?;
    ask_in(ctx, a, &editor)
}

/// [`ask`], in `editor`.
pub(super) fn ask_in(
    ctx: &mut Context,
    a: &AskCycle,
    editor: &Editor,
) -> Result<(), Box<dyn std::error::Error>> {
    refuse_pair_at(&a.work)?;
    // Any title will do to find what refuses them all.
    record::plan_open(&a.work, "feat: x").map_err(|e| format!("{LABEL}: {e}"))?;
    if let Some(ver) = &a.ver {
        rung::bump_words(&a.work, ver, LABEL)?;
    }
    let title = std::fs::read_to_string(a.work.join(crate::commit::RECORD))
        .ok()
        .and_then(|todo| record::first_todo(&todo))
        .unwrap_or_default(); // OK: no Todo entry, so no title to offer
    let template = opening_template(&a.work)?;
    let default = |title: &str| template.replace("{title}", title).trim_end().to_string();
    let on = pending::read(&a.work)?;
    // The sentence for no title would name none, so it is left out.
    let body = match (on.body.is_empty(), title.is_empty()) {
        (false, _) => on.body,
        (true, false) => default(&title),
        (true, true) => String::new(),
    };
    let text = match body.is_empty() {
        true => format!("{title}\n\n{HELP}"),
        false => format!("{title}\n\n{body}\n\n{HELP}"),
    };
    let edited = editor.edit(&text).map_err(|e| format!("{LABEL}: {e}"))?;
    let (new, new_body) = rung::read_edited(&edited.text);
    if new.is_empty() {
        edited.forget(LABEL);
        info!("{LABEL}: the text is empty, so no cycle is started");
        return Ok(());
    }
    let is_default = new_body.is_empty() || pending::same_words(&new_body, &default(&title));
    let new_body = match is_default {
        true => default(&new),
        false if new_body == body => new_body,
        false => crate::desc_helpers::wrap_body(&new_body),
    };
    let start = || -> Result<OpenCycle, String> {
        Ok(OpenCycle {
            open: OpenParams {
                work: a.work.clone(),
                agent: a.agent.clone(),
                bookmark: crate::open::bookmark_name(None, Some(&new))?,
                dry_run: false,
                label: "cycle plan",
            },
            record: Some(new.clone()),
            body: Some(new_body.clone()),
            copy_to: a.copy_to.clone(),
            hint: true,
            ver: a.ver.clone(),
        })
    };
    start()
        .map_err(Into::into)
        .and_then(|o| super::open(ctx, &o))
        .map_err(|e: Box<dyn std::error::Error>| {
            format!("{e}\nThe edited text is in {}", edited.file.display())
        })?;
    edited.forget(LABEL);
    Ok(())
}
