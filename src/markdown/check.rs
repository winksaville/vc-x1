//! The `markdown check` subcommand: check that a markdown record
//! renders and links as written, so a dead anchor or a broken code
//! span is found by a command rather than by a reader. It was `check
//! anchors` until 0.87.1, when the code spans made it more than that.
//!
//! Five checks:
//!
//! - every `](#slug)` link and `[N]: #slug` definition resolves to
//!   a heading in the same file
//! - every `[[N]]` citation has an `[N]:` definition, and every
//!   definition is cited
//! - no two headings slug to the same anchor, which markdown
//!   silently disambiguates, so the second link lands on the first
//!   heading
//! - no code span is cut off by a line that starts a block, which
//!   renders its backtick as text
//! - every link that leads out of the file leads somewhere, which is
//!   [`super::links`]
//!
//! Beside them two style counts, never a finding: the links whose text
//! began on an earlier line, and the code spans whose backticks are on
//! two lines, which a search for the text misses.
//!
//! Fenced code and code spans are excluded throughout. A `[[N]]` in
//! a code span is a quoted identifier rather than a citation, and a
//! `#` line inside a fence is code rather than a heading. Spans pair
//! as CommonMark pairs them, across a paragraph's lines and by run
//! length, a cut span being the fourth check. A heading keeps its code
//! span's text in its slug.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use clap::Args;
use log::{debug, info, trace, warn};

use crate::context::Context;
use crate::subcommand::SubcommandRunner;

/// Clap-derived args for `markdown check`.
#[derive(Args, Debug)]
pub struct MarkdownCheckArgs {
    /// Markdown files or directories to check, a directory's `.md`
    /// walked [default: the work-repo's tracked `.md`, less
    /// `markdown.check.skip`]
    #[arg(value_name = "PATH")]
    pub paths: Vec<PathBuf>,

    /// Ask the other sites for the pages that the links lead to, those
    /// found in the last 7 days aside [default: they are counted]
    #[arg(long)]
    pub external: bool,
}

/// Inputs to the markdown check op, flat, owned, clap-free.
pub struct MarkdownCheckParams {
    pub paths: Vec<PathBuf>,
    pub external: bool,
}

impl From<&MarkdownCheckArgs> for MarkdownCheckParams {
    /// Convert clap-derived args into the flat params (total).
    fn from(a: &MarkdownCheckArgs) -> Self {
        Self {
            paths: a.paths.clone(),
            external: a.external,
        }
    }
}

impl SubcommandRunner for MarkdownCheckArgs {
    type Params = MarkdownCheckParams;

    /// Delegate to the `From<&MarkdownCheckArgs>` impl (total).
    fn to_params(&self) -> Result<Self::Params, String> {
        Ok(MarkdownCheckParams::from(self))
    }

    /// Run the `markdown_check` op.
    fn run(ctx: &mut Context, params: &Self::Params) -> Result<(), Box<dyn std::error::Error>> {
        markdown_check(ctx, params)
    }
}

/// One problem found in one file.
#[derive(Debug, PartialEq, Eq)]
pub struct Finding {
    /// 1-based line the problem is on, or 0 when the problem is
    /// the file's as a whole (an uncited definition names its own
    /// line, so every finding today has one).
    pub line: usize,
    pub message: String,
}

/// A heading's GitHub anchor.
///
/// The algorithm [Markdown anchor
/// links](../../agent-data/notes.md#markdown-anchor-links) documents:
/// lowercase, drop every character that is not alphanumeric, a
/// hyphen, or an underscore, and map each remaining space to one
/// hyphen. Adjacent spaces are not collapsed, so `a + b` slugs to
/// `a--b` while `a: b` slugs to `a-b`.
pub fn anchor_slug(heading: &str) -> String {
    heading
        .chars()
        .filter_map(|c| match c {
            'a'..='z' | '0'..='9' | '-' | '_' => Some(c),
            'A'..='Z' => Some(c.to_ascii_lowercase()),
            ' ' => Some('-'),
            _ => None,
        })
        .collect()
}

/// Whether `line` starts a block of its own, so a paragraph above it
/// ends there and a code span left open is cut: a heading, a list
/// item, a block quote, a fence, a thematic break, a table row, or an
/// HTML block that may interrupt a paragraph, `<dir` among them.
fn starts_block(line: &str) -> bool {
    let t = line.trim_start();
    let is_heading = {
        let rest = t.trim_start_matches('#');
        rest.len() < t.len()
            && t.len() - rest.len() <= 6
            && (rest.is_empty() || rest.starts_with(' '))
    };
    let is_bullet =
        ["- ", "* ", "+ "].iter().any(|m| t.starts_with(m)) || matches!(t, "-" | "*" | "+");
    let is_ordered = {
        let digits = t.chars().take_while(|c| c.is_ascii_digit()).count();
        (1..=9).contains(&digits)
            && matches!(t[digits..].chars().next(), Some('.' | ')'))
            && t[digits + 1..].chars().next().is_none_or(|c| c == ' ')
    };
    let is_break = {
        let marks: String = t.chars().filter(|c| !c.is_whitespace()).collect();
        marks.len() >= 3
            && ["-", "*", "_"]
                .iter()
                .any(|m| marks.chars().all(|c| c.to_string() == *m))
    };
    is_heading
        || is_bullet
        || is_ordered
        || is_break
        || t.starts_with('>')
        || crate::md_fence::fence_open(t).is_some()
        || t.starts_with('|')
        || opens_html_block(t)
}

/// Whether `t` opens an HTML block that interrupts a paragraph,
/// CommonMark's kinds 1 to 6: a comment, a processing instruction, a
/// declaration, CDATA, or a block-level tag such as `<dir` or `</div`.
fn opens_html_block(t: &str) -> bool {
    const RAW: [&str; 4] = ["script", "pre", "style", "textarea"];
    const BLOCK: [&str; 62] = [
        "address",
        "article",
        "aside",
        "base",
        "basefont",
        "blockquote",
        "body",
        "caption",
        "center",
        "col",
        "colgroup",
        "dd",
        "details",
        "dialog",
        "dir",
        "div",
        "dl",
        "dt",
        "fieldset",
        "figcaption",
        "figure",
        "footer",
        "form",
        "frame",
        "frameset",
        "h1",
        "h2",
        "h3",
        "h4",
        "h5",
        "h6",
        "head",
        "header",
        "hr",
        "html",
        "iframe",
        "legend",
        "li",
        "link",
        "main",
        "menu",
        "menuitem",
        "nav",
        "noframes",
        "ol",
        "optgroup",
        "option",
        "p",
        "param",
        "search",
        "section",
        "summary",
        "table",
        "tbody",
        "td",
        "tfoot",
        "th",
        "thead",
        "title",
        "tr",
        "track",
        "ul",
    ];
    let Some(rest) = t.strip_prefix('<') else {
        return false;
    };
    if ["!--", "?", "![CDATA["].iter().any(|p| rest.starts_with(p))
        || rest.starts_with('!') && rest[1..].starts_with(|c: char| c.is_ascii_alphabetic())
    {
        return true;
    }
    let closing = rest.starts_with('/');
    let rest = rest.strip_prefix('/').unwrap_or(rest);
    let name: String = rest
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric())
        .collect::<String>()
        .to_ascii_lowercase();
    let after = &rest[name.len()..];
    let ends = after.is_empty() || after.starts_with([' ', '\t', '>']) || after.starts_with("/>");
    (!closing && RAW.contains(&name.as_str()) && ends) || (BLOCK.contains(&name.as_str()) && ends)
}

/// Blank the code spans of one paragraph, its lines given, keeping
/// each line's length in characters so column arithmetic still lines
/// up, and return the line, counted within the paragraph, of each
/// backtick run left unpaired, and the line each span that wraps, its
/// opener and closer on different lines, closes on.
///
/// CommonMark's pairing: a run of N backticks opens a span closed by
/// the next run of exactly N, on this line or a later one of the same
/// paragraph, and a run with no closer is literal text, as is a
/// backtick escaped by a backslash outside a span.
fn blank_paragraph(lines: &[&str]) -> (Vec<String>, Vec<usize>, Vec<usize>) {
    let mut chars: Vec<(char, usize)> = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        if i > 0 {
            chars.push(('\n', i));
        }
        chars.extend(line.chars().map(|c| (c, i)));
    }
    let run_at = |k: usize| chars[k..].iter().take_while(|(c, _)| *c == '`').count();
    let mut blank = vec![false; chars.len()];
    let mut unpaired = Vec::new();
    let mut wrapped = Vec::new();
    let mut k = 0;
    while k < chars.len() {
        if chars[k].0 != '`' {
            k += 1;
            continue;
        }
        // `\`` outside a span is a literal backtick, opening nothing.
        if k > 0 && chars[k - 1].0 == '\\' {
            k += 1;
            continue;
        }
        let n = run_at(k);
        let mut j = k + n;
        let close = loop {
            if j >= chars.len() {
                break None;
            }
            if chars[j].0 != '`' {
                j += 1;
                continue;
            }
            let m = run_at(j);
            if m == n {
                break Some(j);
            }
            j += m;
        };
        match close {
            Some(j) => {
                if chars[j].1 != chars[k].1 {
                    wrapped.push(chars[j].1);
                }
                for b in blank.iter_mut().take(j + n).skip(k) {
                    *b = true;
                }
                k = j + n;
            }
            None => {
                unpaired.push(chars[k].1);
                k += n;
            }
        }
    }
    let mut out = vec![String::new(); lines.len()];
    for (idx, (c, i)) in chars.iter().enumerate() {
        match (*c, blank[idx]) {
            ('\n', _) => {}
            (_, true) => out[*i].push(' '),
            (c, false) => out[*i].push(c),
        }
    }
    (out, unpaired, wrapped)
}

/// The file's lines with fenced blocks and code spans blanked, so
/// every later scan sees prose only, and a finding for each code span
/// a block-starting line cuts off.
///
/// Spans pair across a paragraph's lines, so a wrapped span hides no
/// citation and invents none. A paragraph ends at a blank line, a
/// fence, and a line that starts a block, [`starts_block`], where a
/// span still open is cut: markdown renders its backtick as text and
/// the paragraph's tail as something else, an HTML block for a line
/// opening `<dir`, so it is a finding. A span that wraps and is not
/// cut renders, and its closing line, 1-based, is in the third result,
/// a style count as a link that spans a line is.
pub(super) fn prose_lines(content: &str) -> (Vec<String>, Vec<Finding>, Vec<usize>) {
    let raw: Vec<&str> = content.lines().collect();
    let mut out = Vec::with_capacity(raw.len());
    let mut findings = Vec::new();
    let mut wrapped_spans = Vec::new();
    let mut i = 0;
    while i < raw.len() {
        let line = raw[i];
        if let Some(open) = crate::md_fence::fence_open(line) {
            // Only a line of the opener's character, as long or longer,
            // closes it, so an example's shorter fence inside is code.
            out.push(String::new());
            i += 1;
            while i < raw.len() && !crate::md_fence::fence_closes(raw[i], &open) {
                out.push(String::new());
                i += 1;
            }
            if i < raw.len() {
                out.push(String::new());
                i += 1;
            }
            continue;
        }
        if line.trim().is_empty() {
            out.push(String::new());
            i += 1;
            continue;
        }
        let start = i;
        i += 1;
        let one_line = line.trim_start().starts_with('#') && starts_block(line)
            || line.trim_start().starts_with('|');
        while !one_line && i < raw.len() && !raw[i].trim().is_empty() && !starts_block(raw[i]) {
            i += 1;
        }
        let (blanked, unpaired, wrapped) = blank_paragraph(&raw[start..i]);
        out.extend(blanked);
        wrapped_spans.extend(wrapped.iter().map(|w| start + w + 1));
        let cut_by = (i < raw.len() && !raw[i].trim().is_empty()).then_some(i + 1);
        if let (Some(cut), Some(at)) = (cut_by, unpaired.last()) {
            findings.push(Finding {
                line: start + at + 1,
                message: format!(
                    "a code span opened here is cut by line {cut}, which starts a block, so it \
                     renders as text: keep the span on one line"
                ),
            });
        }
    }
    (out, findings, wrapped_spans)
}

/// Collect `(slug, line)` for every heading, in document order.
///
/// A heading is found in the prose, `lines`, so one inside a fence is
/// not, and slugged from the file's own text, `raw`, so a code span's
/// text stays in its slug as GitHub keeps it, the backticks dropped.
pub(super) fn headings(lines: &[String], raw: &[&str]) -> Vec<(String, usize)> {
    let mut out = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let Some(rest) = line.strip_prefix('#') else {
            continue;
        };
        // `#foo` is not a heading, `# foo` is.
        if !rest.trim_start_matches('#').starts_with(' ') {
            continue;
        }
        let text = raw[i].trim_start_matches('#');
        out.push((anchor_slug(text.trim()), i + 1));
    }
    out
}

/// One anchor target found in the prose.
struct Target {
    slug: String,
    line: usize,
    /// The file the target names, `None` when it names this one.
    /// A named file's slug belongs to that file's headings, which
    /// [`super::links`] looks up.
    file: Option<String>,
}

/// Every anchor target naming another file, as `(file, slug, line)`.
///
/// `markdown check` resolves these by [`super::links`], and this is for
/// a caller that knows the other file: `config check` resolves a config's
/// `vc-config.md#<anchor>` links against the schema, since build.rs
/// derives those anchors from the key paths.
pub fn cross_file_targets(content: &str) -> Vec<(String, String, usize)> {
    anchor_targets(&prose_lines(content).0)
        .into_iter()
        .filter_map(|t| t.file.map(|f| (f, t.slug, t.line)))
        .collect()
}

/// Every anchor target: `](...#slug)` inline links and
/// `[N]: ...#slug` definitions, same-file and cross-file alike.
fn anchor_targets(lines: &[String]) -> Vec<Target> {
    let mut out = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        for (idx, _) in line.match_indices("](") {
            let rest = &line[idx + 2..];
            let Some(end) = rest.find(')') else {
                continue;
            };
            let dest = &rest[..end];
            if let Some(slug) = dest.strip_prefix('#') {
                out.push(Target {
                    slug: slug.to_string(),
                    line: i + 1,
                    file: None,
                });
            } else if let Some((file, slug)) = dest.split_once('#') {
                out.push(Target {
                    slug: slug.to_string(),
                    line: i + 1,
                    file: Some(file.to_string()),
                });
            }
        }
        if let Some(rest) = ref_def(line) {
            if let Some(slug) = rest.strip_prefix('#') {
                out.push(Target {
                    slug: slug.trim().to_string(),
                    line: i + 1,
                    file: None,
                });
            } else if let Some((file, slug)) = rest.split_once('#') {
                out.push(Target {
                    slug: slug.trim().to_string(),
                    line: i + 1,
                    file: Some(file.trim().to_string()),
                });
            }
        }
    }
    out
}

/// Levenshtein distance, for naming the slug a failing target most
/// likely meant.
fn edit_distance(a: &str, b: &str) -> usize {
    let b_chars: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b_chars.len()).collect();
    let mut cur = vec![0usize; b_chars.len() + 1];
    for (i, ca) in a.chars().enumerate() {
        cur[0] = i + 1;
        for (j, cb) in b_chars.iter().enumerate() {
            let cost = usize::from(ca != *cb);
            cur[j + 1] = (prev[j] + cost).min(prev[j + 1] + 1).min(cur[j] + 1);
        }
        std::mem::swap(&mut prev, &mut cur);
    }
    prev[b_chars.len()]
}

/// The heading slug a failing target most likely meant, when one is
/// close enough to be worth naming.
///
/// The threshold scales with the slug's length, so a short anchor
/// needs a near-exact neighbour while a long one tolerates a
/// rename of one word. Nothing is suggested when the nearest is
/// further than that, since a wrong suggestion costs more than
/// none.
pub(super) fn nearest_slug<'a>(
    slug: &str,
    slugs: impl Iterator<Item = &'a str>,
) -> Option<&'a str> {
    let limit = (slug.len() / 3).max(2);
    slugs
        .map(|s| (edit_distance(slug, s), s))
        .filter(|(d, _)| *d <= limit)
        .min_by_key(|(d, _)| *d)
        .map(|(_, s)| s)
}

/// The target of a `[N]: <target>` definition line, if the line is
/// one.
fn ref_def(line: &str) -> Option<&str> {
    let rest = line.trim_start().strip_prefix('[')?;
    let (num, rest) = rest.split_once(']')?;
    if num.is_empty() || !num.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    Some(rest.strip_prefix(':')?.trim())
}

/// The reference number a `[N]: ...` definition line declares.
fn ref_def_number(line: &str) -> Option<u32> {
    let rest = line.trim_start().strip_prefix('[')?;
    let (num, rest) = rest.split_once(']')?;
    rest.strip_prefix(':')?;
    num.parse().ok()
}

/// Every reference number the line uses, in either of the two
/// forms that use one.
///
/// - `[[N]]`, the notes convention's citation, doubled so the
///   brackets render.
/// - `[text][N]`, a markdown reference link, which is how a ladder
///   rung names its own subsection.
///
/// Both are uses, so a definition either form reaches is cited.
fn citations(line: &str) -> Vec<u32> {
    let mut out = Vec::new();
    for (idx, _) in line.match_indices("[[") {
        let rest = &line[idx + 2..];
        if let Some(end) = rest.find("]]")
            && let Ok(n) = rest[..end].parse::<u32>()
        {
            out.push(n);
        }
    }
    for (idx, _) in line.match_indices("][") {
        let rest = &line[idx + 2..];
        if let Some(end) = rest.find(']')
            && let Ok(n) = rest[..end].parse::<u32>()
        {
            out.push(n);
        }
    }
    out
}

/// Whether the link whose `](` or `][` is at `idx` began on an
/// earlier line: no `[` of its own before it on this line.
///
/// Brackets nest, so the scan back counts each `]` it passes and
/// takes the `[` that balances none of them as the link's own.
fn link_began_above(line: &str, idx: usize) -> bool {
    let mut depth = 0usize;
    for c in line[..idx].chars().rev() {
        match c {
            ']' => depth += 1,
            '[' if depth == 0 => return false,
            '[' => depth -= 1,
            _ => {}
        }
    }
    true
}

/// The 1-based lines holding a link whose text began on an earlier
/// line, once per link, so a link wrapped over three lines counts
/// once, on the line its text ends.
///
/// A style site, never a finding:
/// [Line widths](../../agent-data/prose.md#line-widths) asks a link to
/// stay on one line as a style to strive for, not a requirement.
fn spanning_links(lines: &[String]) -> Vec<usize> {
    let mut out = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let ends = line
            .match_indices("](")
            .chain(line.match_indices("]["))
            .map(|(idx, _)| idx);
        for idx in ends {
            if link_began_above(line, idx) {
                out.push(i + 1);
            }
        }
    }
    out.sort();
    out
}

/// What one file's check looked at, beside what it found.
///
/// The counts exist so a pass says how much it covered: a file with
/// no links passed identically to one with four hundred while the
/// summary counted files.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Counts {
    pub headings: usize,
    /// Same-file anchor targets resolved against those headings.
    pub anchors_checked: usize,
    pub anchors_failed: usize,
    pub refs_defined: usize,
    pub refs_cited: usize,
    /// Links whose text began on an earlier line, a style count that
    /// never fails the check.
    pub links_spanning: usize,
    /// Code spans whose closing backticks are on a later line than
    /// their opening ones, a style count as well.
    pub spans_wrapping: usize,
}

/// One thing the check looked at, for `-vv`.
#[derive(Debug, PartialEq, Eq)]
pub struct Site {
    pub line: usize,
    pub detail: String,
}

/// One file's whole result: what was found, what was looked at, and
/// how much of each.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Report {
    pub findings: Vec<Finding>,
    pub sites: Vec<Site>,
    /// The lines of the links that span a line, for `-v`.
    pub spanning: Vec<usize>,
    /// The closing lines of the code spans that wrap, for `-v`.
    pub wrapped_spans: Vec<usize>,
    pub counts: Counts,
}

/// Check one markdown file's own links, returning every finding in
/// document order beside the tally of what was checked.
///
/// Pure: the caller reads the file and reports. See the module doc
/// for the three checks.
pub fn analyze(content: &str) -> Report {
    let (lines, mut findings, wrapped_spans) = prose_lines(content);
    let raw: Vec<&str> = content.lines().collect();
    let mut sites: Vec<Site> = Vec::new();
    let mut counts = Counts::default();

    let heads = headings(&lines, &raw);
    let slugs: BTreeSet<&str> = heads.iter().map(|(s, _)| s.as_str()).collect();
    counts.headings = heads.len();

    let mut seen: BTreeMap<&str, usize> = BTreeMap::new();
    for (slug, line) in &heads {
        sites.push(Site {
            line: *line,
            detail: format!("heading slugs to '#{slug}'"),
        });
        if let Some(first) = seen.get(slug.as_str()) {
            findings.push(Finding {
                line: *line,
                message: format!(
                    "duplicate heading anchor '#{slug}', first at line {first}: a link to it \
                     reaches the first heading only"
                ),
            });
        } else {
            seen.insert(slug.as_str(), *line);
        }
    }

    for target in anchor_targets(&lines) {
        let Target { slug, line, file } = target;
        if file.is_some() {
            continue;
        }
        counts.anchors_checked += 1;
        if slugs.contains(slug.as_str()) {
            sites.push(Site {
                line,
                detail: format!("'#{slug}' resolves"),
            });
            continue;
        }
        counts.anchors_failed += 1;
        let message = match nearest_slug(&slug, slugs.iter().copied()) {
            Some(near) => {
                format!("'#{slug}' matches no heading in this file. Did you mean '#{near}'?")
            }
            None => format!("'#{slug}' matches no heading in this file"),
        };
        sites.push(Site {
            line,
            detail: format!("'#{slug}' does not resolve"),
        });
        findings.push(Finding { line, message });
    }

    let mut defined: BTreeMap<u32, usize> = BTreeMap::new();
    for (i, line) in lines.iter().enumerate() {
        if let Some(n) = ref_def_number(line) {
            defined.insert(n, i + 1);
        }
    }
    let mut cited: BTreeMap<u32, usize> = BTreeMap::new();
    for (i, line) in lines.iter().enumerate() {
        for n in citations(line) {
            cited.entry(n).or_insert(i + 1);
        }
    }
    counts.refs_defined = defined.len();
    counts.refs_cited = cited.len();
    for (n, line) in &cited {
        if defined.contains_key(n) {
            sites.push(Site {
                line: *line,
                detail: format!("[[{n}]] has a definition"),
            });
            continue;
        }
        findings.push(Finding {
            line: *line,
            message: format!("[[{n}]] is cited but never defined"),
        });
    }
    for (n, line) in &defined {
        if !cited.contains_key(n) {
            findings.push(Finding {
                line: *line,
                message: format!("[{n}] is defined but never cited"),
            });
        }
    }

    let spanning = spanning_links(&lines);
    counts.links_spanning = spanning.len();
    counts.spans_wrapping = wrapped_spans.len();

    findings.sort_by_key(|f| f.line);
    sites.sort_by_key(|s| s.line);
    Report {
        findings,
        sites,
        spanning,
        wrapped_spans,
        counts,
    }
}

/// The default set: the work-repo's tracked `.md` files, those the
/// workspace's `markdown.check.skip` names left out, a path ending `/`
/// skipping a directory and everything under it.
///
/// Tracked, so an ignored file, a fixture or a scratch file, and the
/// agent repo, a repo of its own wherever the config puts it, are out,
/// and nothing about the layout is compiled in.
fn default_files(root: &Path) -> Result<Vec<PathBuf>, Box<dyn std::error::Error>> {
    let skip = match crate::config_md::load(root)? {
        Some(cfg) => {
            crate::toml_simple::toml_get_list(&cfg.map, "markdown.check.skip")?.unwrap_or_default()
        }
        None => Vec::new(),
    };
    let mut out: Vec<PathBuf> = crate::jj::files_of(root, "@")?
        .into_iter()
        .filter(|f| f.ends_with(".md") && !skipped(f, &skip))
        .map(|f| root.join(f))
        .collect();
    out.sort();
    Ok(out)
}

/// Whether `file`, relative to the workspace root, is one `skip` names:
/// the same path, or under one ending `/`.
fn skipped(file: &str, skip: &[String]) -> bool {
    skip.iter().any(|s| match s.strip_suffix('/') {
        Some(dir) => file.starts_with(&format!("{dir}/")),
        None => file == s,
    })
}

/// The files the paths named: a file as given, a directory walked for
/// its `.md`, `.git` and `.jj` aside, nothing skipped, since a path
/// named asks for it, frozen history included.
fn named_files(paths: &[PathBuf]) -> Vec<PathBuf> {
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                if !matches!(entry.file_name().to_str(), Some(".git" | ".jj")) {
                    walk(&path, out);
                }
            } else if path.extension().is_some_and(|e| e == "md") {
                out.push(path);
            }
        }
    }
    let mut out = Vec::new();
    for path in paths {
        if path.is_dir() {
            let mut found = Vec::new();
            walk(path, &mut found);
            found.sort();
            out.extend(found);
        } else {
            out.push(path.clone());
        }
    }
    out
}

/// Run the `markdown check` subcommand: check each file's own
/// links and code spans and report every finding, then a summary and
/// the issues' count, failing when any was found.
///
/// `ctx` is unused: the check reads plain files and neither the
/// user config nor the `--log` path applies. It is present for the
/// uniform subcommand-layer signature.
pub fn markdown_check(
    _ctx: &Context,
    params: &MarkdownCheckParams,
) -> Result<(), Box<dyn std::error::Error>> {
    debug!("markdown check: enter");
    let files = if params.paths.is_empty() {
        let root = crate::common::find_workspace_root()
            .ok_or("not inside a workspace: name the paths to check")?;
        default_files(&root)?
    } else {
        named_files(&params.paths)
    };

    let mut total = Counts::default();
    let mut findings = 0usize;
    let mut links = super::links::Resolver::default();
    for file in &files {
        let content = std::fs::read_to_string(file)
            .map_err(|e| format!("cannot read {}: {e}", file.display()))?;
        let mut report = analyze(&content);
        links.check(file, &content, &mut report);
        for site in &report.sites {
            trace!("{}:{}: {}", file.display(), site.line, site.detail);
        }
        for finding in &report.findings {
            warn!("{}:{}: {}", file.display(), finding.line, finding.message);
        }
        for line in &report.spanning {
            debug!(
                "{}:{line}: a link spans a line, its text begun above",
                file.display()
            );
        }
        for line in &report.wrapped_spans {
            debug!(
                "{}:{line}: a code span spans a line, its opening backticks above",
                file.display()
            );
        }
        let c = &report.counts;
        debug!(
            "{}: {} heading(s), {} link(s) in the file checked, {} failed, {} ref(s) defined, {} \
             cited",
            file.display(),
            c.headings,
            c.anchors_checked,
            c.anchors_failed,
            c.refs_defined,
            c.refs_cited
        );
        findings += report.findings.len();
        total.headings += c.headings;
        total.anchors_checked += c.anchors_checked;
        total.anchors_failed += c.anchors_failed;
        total.refs_defined += c.refs_defined;
        total.refs_cited += c.refs_cited;
        total.links_spanning += c.links_spanning;
        total.spans_wrapping += c.spans_wrapping;
    }

    let other_sites = match params.external {
        false => format!("{} external", links.tally.external),
        true => {
            let (issues, said) = check_external(&links.urls);
            findings += issues;
            said
        }
    };

    let n = files.len();
    let word = if n == 1 { "file" } else { "files" };
    // The link count is the summary's point: it separates a pass
    // that checked something from one that had nothing to check.
    let tally = &links.tally;
    let checked = total.anchors_checked + total.refs_cited + tally.checked;
    // The spanning counts are style, reported and never failed on.
    // The issues lead, so the line says first whether the run passed.
    info!(
        "markdown check: {findings} issue(s) found, {n} {word}, {checked} link(s) checked, \
         {other_sites} and {} outside the workspace skipped, {} heading(s), {} link(s) and {} code \
         span(s) span a line",
        tally.outside, total.headings, total.links_spanning, total.spans_wrapping
    );
    if findings == 0 {
        debug!("markdown check: exit");
        Ok(())
    } else {
        debug!("markdown check: exit with findings");
        Err(crate::subcommand::Reported.into())
    }
}

/// Ask for the pages of `urls`, print each link whose page is gone or is
/// not answered for, and return how many are gone, with what the summary
/// says of them all.
fn check_external(urls: &[(String, PathBuf, usize)]) -> (usize, String) {
    use super::external::{Answer, Asker, ask_all, cache_path, page};
    let pages = urls
        .iter()
        .filter_map(|(url, ..)| page(url).map(String::from));
    let asker = Asker::new();
    let answers = ask_all(&pages.collect(), cache_path().as_deref(), |page| {
        asker.ask(page)
    });
    let (mut gone, mut unknown, mut skipped) = (0, 0, 0);
    for (url, file, line) in urls {
        let answer = page(url).and_then(|page| answers.by_page.get(page));
        let at = format!("{}:{line}: '{url}'", file.display());
        match answer {
            Some(Answer::There) => {}
            Some(Answer::Gone(status)) => {
                gone += 1;
                warn!("{at} is not there, its site answers {status}, or is private");
            }
            Some(Answer::Unknown(why)) => {
                unknown += 1;
                info!("{at} {why}, so it is not known");
            }
            None => skipped += 1,
        }
    }
    let said = format!(
        "{} external page(s) checked, {} by the cache, {unknown} link(s) not answered for, {skipped} \
         external",
        answers.by_page.len(),
        answers.cached
    );
    (gone, said)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The findings alone, which is what most of these assert on.
    fn findings(md: &str) -> Vec<Finding> {
        analyze(md).findings
    }

    /// A span wrapped across a paragraph's lines pairs as one: the
    /// citation after its tail is seen, and one inside it is not.
    #[test]
    fn a_wrapped_span_hides_no_citation_and_invents_none() {
        let md = "# A\n\nRun `cargo\ntest` first [[1]].\n\nAnd `x\n[[2]] y` too.\n\n[1]: #a\n";
        assert!(findings(md).is_empty(), "{:?}", findings(md));
    }

    /// A run of N backticks closes only at a run of N, so a single
    /// backtick inside a double-backtick span opens nothing, and an
    /// escaped one outside a span is text.
    #[test]
    fn backtick_runs_pair_by_length_and_an_escape_is_text() {
        let md = "# A\n\n``a `[[9]]` b`` and \\`x [[1]].\n\n[1]: #a\n";
        assert!(findings(md).is_empty(), "{:?}", findings(md));
    }

    /// An unpaired backtick in a paragraph a blank line ends is
    /// literal text, no finding.
    #[test]
    fn an_unpaired_backtick_is_text() {
        assert!(findings("A ` alone.\n\nNext.\n").is_empty());
    }

    /// A span whose next line starts a block is cut there, as the
    /// opening's broken `TODO.md > ## In Progress` was and an `<dir`
    /// HTML block is, each a finding naming both lines.
    #[test]
    fn a_span_cut_by_a_block_is_a_finding() {
        for md in [
            "Read `TODO.md >\n## In Progress` here.\n",
            "Copy into `--dir\n<DIR>` now.\n",
            "- one `two\n- three` four\n",
        ] {
            let f = findings(md);
            assert_eq!(f.len(), 1, "{md:?}: {f:?}");
            assert_eq!(f[0].line, 1, "{md:?}");
            assert!(f[0].message.contains("cut by line 2"), "{md:?}: {f:?}");
        }
        assert!(
            findings("- one `two\n  three` four\n").is_empty(),
            "a continuation"
        );
    }

    /// A span whose backticks are on two lines is counted once, on its
    /// closing line, and a span on one line or in a fence is not.
    #[test]
    fn a_wrapped_code_span_is_counted_on_its_closing_line() {
        let md = "A `one line` span, and `one\nwrapped` span.\n\n```\n`a\nb`\n```\n\n`x\ny\nz`\n";
        let report = analyze(md);
        assert_eq!(report.wrapped_spans, vec![2, 11]);
        assert_eq!(report.counts.spans_wrapping, 2);
        assert!(report.findings.is_empty(), "{:?}", report.findings);
    }

    /// A skip names a file exactly, or a directory, ending `/`, and
    /// everything under it, never a file that only shares its prefix.
    #[test]
    fn a_skip_names_a_file_or_a_directory() {
        let skip = ["notes/chores/".to_string(), "notes/done.md".to_string()];
        assert!(skipped("notes/done.md", &skip));
        assert!(skipped("notes/chores/chores-01.md", &skip));
        assert!(skipped("notes/chores/sub/x.md", &skip));
        assert!(!skipped("notes/done.md.bak", &skip));
        assert!(!skipped("notes/chores-index.md", &skip));
        assert!(!skipped("notes/bugs.md", &skip));
        assert!(!skipped("x.md", &[]));
    }

    /// A named directory is walked for its `.md`, sorted, `.jj` and
    /// `.git` aside, and a named file is taken as given.
    #[test]
    fn a_named_directory_is_walked_for_its_markdown() {
        let dir = crate::test_tmp_root::resolve_tmp_root().join("vc_x1_markdown_check_walk");
        let _ = std::fs::remove_dir_all(&dir);
        for f in ["b.md", "a.md", "c.txt", "sub/d.md", ".jj/e.md", ".git/f.md"] {
            let p = dir.join(f);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(&p, "# x\n").unwrap();
        }
        let named = dir.join("c.txt");
        let got: Vec<String> = named_files(&[dir.clone(), named])
            .iter()
            .map(|p| p.strip_prefix(&dir).unwrap().display().to_string())
            .collect();
        assert_eq!(got, ["a.md", "b.md", "sub/d.md", "c.txt"]);
    }

    /// A fence closes only at a run of its character at least as long,
    /// so an example's shorter fence inside is code: its heading and
    /// its link are not the file's, and the prose after it is read.
    #[test]
    fn a_fence_inside_a_longer_fence_is_code() {
        let md = "# A\n\n````markdown\n## A\n```toml\n[x](#nowhere)\n```\n````\n\n\
                  See [a](#a) [[1]].\n\n~~~\n[[2]]\n~~~\n\n[1]: #a\n";
        assert!(findings(md).is_empty(), "{:?}", findings(md));
        assert_eq!(
            analyze(md).counts.headings,
            1,
            "the example's heading is code"
        );
    }

    /// A heading's code span keeps its text in the slug, the
    /// backticks dropped, as GitHub's anchor has it.
    #[test]
    fn a_headings_code_span_keeps_its_text() {
        let md = "### Support POR workspaces in `push`\n\n## A in `mid` word\n\n\
                  [a](#support-por-workspaces-in-push) [b](#a-in-mid-word)\n";
        assert!(findings(md).is_empty(), "{:?}", findings(md));
    }

    /// The documented algorithm, on the cases the rule names: a
    /// colon leaves one hyphen, a slash between spaces leaves two.
    #[test]
    fn slug_follows_the_documented_algorithm() {
        assert_eq!(anchor_slug("Cycle protocol"), "cycle-protocol");
        assert_eq!(anchor_slug("a: b"), "a-b");
        assert_eq!(anchor_slug("a + b"), "a--b");
        assert_eq!(
            anchor_slug("Conventional-commit shape (ladder / commit)"),
            "conventional-commit-shape-ladder--commit"
        );
    }

    #[test]
    fn resolving_links_are_clean() {
        let md = "# One\n\n## Two words\n\nSee [it](#two-words) and [[1]].\n\n[1]: #one\n";
        assert_eq!(findings(md), vec![]);
    }

    #[test]
    fn dead_anchor_is_a_finding() {
        let md = "# One\n\nSee [it](#nope).\n";
        let f = findings(md);
        assert_eq!(f.len(), 1, "{f:?}");
        assert!(f[0].message.contains("'#nope'"), "{f:?}");
        assert_eq!(f[0].line, 3);
    }

    /// The shape our own `.vc-config.md` was in: citations with no
    /// definitions.
    #[test]
    fn undefined_citation_is_a_finding() {
        let md = "# One\n\nSee [[3]] and [[4]].\n\n[1]: #one\n\nAlso [[1]].\n";
        let found = findings(md);
        let messages: Vec<&str> = found.iter().map(|f| f.message.as_str()).collect();
        assert!(messages.iter().any(|m| m.contains("[[3]] is cited")));
        assert!(messages.iter().any(|m| m.contains("[[4]] is cited")));
        assert_eq!(messages.len(), 2, "{messages:?}");
    }

    /// A ladder rung names its subsection with a reference link,
    /// `[title][N]`, which is a use like `[[N]]` is. Counting only
    /// the doubled form reported every rung's definition as
    /// uncited.
    #[test]
    fn reference_link_counts_as_a_citation() {
        let md = "# One\n\n- [a rung][1]\n\n## A rung\n\n[1]: #a-rung\n";
        assert_eq!(findings(md), vec![]);
    }

    /// The counts are what separate a pass that checked something
    /// from one that had nothing to check.
    #[test]
    fn counts_describe_what_was_checked() {
        let md = "# One\n\n## Two words\n\nSee [it](#two-words) and [[1]].\n\n[1]: #one\n";
        let c = analyze(md).counts;
        assert_eq!(c.headings, 2);
        assert_eq!(
            c.anchors_checked, 2,
            "the inline link and the [1] definition"
        );
        assert_eq!(c.anchors_failed, 0);
        assert_eq!(c.refs_defined, 1);
        assert_eq!(c.refs_cited, 1);
    }

    /// A file with nothing to check reports zero rather than
    /// passing as though it had checked something.
    #[test]
    fn a_file_with_no_links_counts_none() {
        let c = analyze("# One\n\nProse only.\n").counts;
        assert_eq!(c.anchors_checked, 0);
        assert_eq!(c.refs_cited, 0);
        assert_eq!(c.headings, 1);
    }

    /// A near miss names the heading it probably meant, which is the
    /// fix the reader would otherwise open the file to find.
    #[test]
    fn a_near_miss_suggests_the_nearest_heading() {
        let md = "# One\n\n## Todo format\n\nSee [it](#todo-formats).\n";
        let f = findings(md);
        assert_eq!(f.len(), 1, "{f:?}");
        assert!(
            f[0].message.contains("Did you mean '#todo-format'?"),
            "{f:?}"
        );
    }

    /// Nothing is suggested when nothing is close, since a wrong
    /// suggestion costs more than none.
    #[test]
    fn a_far_miss_suggests_nothing() {
        let md = "# One\n\n## Todo format\n\nSee [it](#completely-different).\n";
        let f = findings(md);
        assert_eq!(f.len(), 1, "{f:?}");
        assert!(!f[0].message.contains("Did you mean"), "{f:?}");
    }

    /// Every heading and every resolved link is a site, which is
    /// what `-vv` prints.
    #[test]
    fn sites_cover_headings_and_resolved_links() {
        let md = "# One\n\n## Two words\n\nSee [it](#two-words).\n";
        let details: Vec<String> = analyze(md).sites.into_iter().map(|s| s.detail).collect();
        assert!(
            details
                .iter()
                .any(|d| d.contains("heading slugs to '#one'"))
        );
        assert!(details.iter().any(|d| d.contains("'#two-words' resolves")));
    }

    #[test]
    fn uncited_definition_is_a_finding() {
        let md = "# One\n\nNothing cites it.\n\n[9]: #one\n";
        let f = findings(md);
        assert_eq!(f.len(), 1, "{f:?}");
        assert!(f[0].message.contains("[9] is defined"), "{f:?}");
    }

    #[test]
    fn duplicate_heading_anchor_is_a_finding() {
        let md = "# Todo\n\n## Todo\n";
        let f = findings(md);
        assert_eq!(f.len(), 1, "{f:?}");
        assert!(f[0].message.contains("duplicate heading anchor"), "{f:?}");
    }

    /// A cross-file target is left alone here, since resolving it reads
    /// another file, which [`super::super::links`] does.
    #[test]
    fn cross_file_targets_are_skipped() {
        let md = "# One\n\nSee [it](notes/other.md#whatever) and [[1]].\n\n[1]: other.md#thing\n";
        assert_eq!(findings(md), vec![]);
    }

    /// A fenced specimen is code, so its `#` lines are not headings
    /// and its `[[N]]` are not citations.
    #[test]
    fn fenced_code_is_not_prose() {
        let md = "# One\n\n```\n## Not a heading\n[[7]]\n```\n";
        assert_eq!(findings(md), vec![]);
    }

    /// A `[[N]]` in a code span is a quoted identifier, which
    /// notes.md says is data rather than a citation.
    #[test]
    fn code_span_citation_is_not_a_citation() {
        let md = "# One\n\nThe token `[[7]]` is literal text.\n";
        assert_eq!(findings(md), vec![]);
    }

    /// An inline link and a reference link wrapped across lines are
    /// each counted once, on the line the text ends, and neither is a
    /// finding, the rule being a style.
    #[test]
    fn a_link_that_spans_a_line_is_counted_not_found() {
        let md = "# One\n\nSee [the\nfirst](#one), then [a\nlonger\nsecond][1].\n\n[1]: #one\n";
        let report = analyze(md);
        assert_eq!(report.findings, vec![]);
        assert_eq!(report.spanning, vec![4, 6]);
        assert_eq!(report.counts.links_spanning, 2);
    }

    /// A link on one line counts nothing, nested brackets, a link
    /// beside a citation, and an image included.
    #[test]
    fn a_link_on_one_line_counts_nothing() {
        let md = "# One\n\n[a [b] c](#one), [[1]][x](#one), ![img](p.png), [r][1].\n\n[1]: #one\n";
        assert_eq!(analyze(md).spanning, Vec::<usize>::new());
    }

    /// A wrapped link in a code span or a fence is code, not a link.
    #[test]
    fn a_wrapped_link_in_code_counts_nothing() {
        let md = "# One\n\n`text](#one)` here.\n\n```\nnot](#one)\n```\n";
        assert_eq!(analyze(md).spanning, Vec::<usize>::new());
    }
}
