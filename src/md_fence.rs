//! The md -> toml filter, on its own so build.rs can share it.
//!
//! A config markdown document's `toml` fences, concatenated in
//! document order, form the TOML a reader parses. That rule holds
//! for both markdown carriers: the instance config
//! (`.vc-config.md`, loaded by `crate::config_md`) and the schema
//! prototype (`vc-config.md`, parsed by build.rs), so the filter
//! is a file both can pull in.
//!
//! A build script is its own crate, so build.rs declares this file
//! with `#[path]` rather than a crate-relative module path. Nothing
//! here may name a crate item or a dependency: std only, and no
//! intra-doc links, which would not resolve on the build-script
//! side.

/// A fence's opening line: its character, backtick or tilde, the run's
/// length, and the info string after it, `toml` for a config fence.
pub struct Opener<'a> {
    pub ch: char,
    pub len: usize,
    pub info: &'a str,
}

/// The fence a line opens, if any, as CommonMark reads it: a run of at
/// least three backticks or three tildes, a backtick fence's info
/// string holding no backtick. The line's indent is ignored, so a
/// fence in a list item opens as well.
pub fn fence_open(line: &str) -> Option<Opener<'_>> {
    let t = line.trim_start();
    let ch = t.chars().next().filter(|c| *c == '`' || *c == '~')?;
    let len = t.chars().take_while(|c| *c == ch).count();
    let info = &t[len..];
    (len >= 3 && !(ch == '`' && info.contains('`'))).then_some(Opener {
        ch,
        len,
        info: info.trim(),
    })
}

/// Whether `line` closes the fence `open` opened: a run of its
/// character at least as long, with nothing after it but whitespace,
/// so a shorter fence inside, an example's, is the fence's content.
pub fn fence_closes(line: &str, open: &Opener<'_>) -> bool {
    let t = line.trim_start();
    let len = t.chars().take_while(|c| *c == open.ch).count();
    len >= open.len && t[len..].trim().is_empty()
}

/// What the filter is inside of, line by line, a fence remembering its
/// opening so only a matching line closes it.
enum Fence<'a> {
    /// Outside any fence: prose, blanked.
    None,
    /// Inside a ```toml fence: lines pass through.
    Toml(Opener<'a>),
    /// Inside any other fence (illustration idiom): blanked.
    Other(Opener<'a>),
}

/// Extract the TOML a config markdown document carries.
///
/// - `toml`-tagged fence interiors pass through verbatim.
/// - Every other line (prose, fence markers, other fences'
///   interiors) is blanked rather than removed, so the result has
///   the source's line count and any parse diagnostic points at
///   the real line.
/// - The tag must be exactly `toml` (` ```toml `); a fence tagged
///   otherwise or untagged is illustration and is ignored.
/// - An unclosed fence is an error naming its opening line.
pub fn md_to_toml(content: &str) -> Result<String, String> {
    let mut state = Fence::None;
    let mut opened_at = 0usize;
    let mut out = String::with_capacity(content.len());
    for (idx, line) in content.lines().enumerate() {
        match &state {
            Fence::None => {
                if let Some(open) = fence_open(line) {
                    state = if open.info == "toml" {
                        Fence::Toml(open)
                    } else {
                        Fence::Other(open)
                    };
                    opened_at = idx + 1;
                }
            }
            Fence::Toml(open) => {
                if fence_closes(line, open) {
                    state = Fence::None;
                } else {
                    out.push_str(line);
                }
            }
            Fence::Other(open) => {
                if fence_closes(line, open) {
                    state = Fence::None;
                }
            }
        }
        out.push('\n');
    }
    if matches!(state, Fence::None) {
        Ok(out)
    } else {
        Err(format!("unclosed fence opened at line {opened_at}"))
    }
}
