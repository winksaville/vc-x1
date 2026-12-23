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

use super::{OpenCycle, opening_template, pending, record, refuse_pair_at, rung};
use crate::context::Context;
use crate::editor::{Ask, Editor};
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
    let editor = Editor::for_command(
        ctx,
        &a.work,
        a.dry_run,
        LABEL,
        "--title gives it, or --bookmark makes the bookmarks alone",
    )?;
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
    let ask = Ask {
        label: LABEL,
        title: &title,
        body: &body,
        help: HELP,
        undone: "no cycle is started",
    };
    editor.ask(&ask, |new, new_body| {
        let is_default = new_body.is_empty() || pending::same_words(&new_body, &default(&title));
        let new_body = match is_default {
            true => default(&new),
            false if new_body == body => new_body,
            false => crate::desc_helpers::wrap_body(&new_body),
        };
        let start = OpenCycle {
            open: OpenParams {
                work: a.work.clone(),
                agent: a.agent.clone(),
                bookmark: crate::open::bookmark_name(None, Some(&new))?,
                dry_run: false,
                label: "cycle plan",
            },
            record: Some(new),
            body: Some(new_body),
            copy_to: a.copy_to.clone(),
            hint: true,
            ver: a.ver.clone(),
        };
        super::open(ctx, &start)
    })
}
