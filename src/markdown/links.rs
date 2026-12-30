//! The links of a markdown file that lead out of it, resolved for
//! `markdown check`: to a file, and to a heading in it when it is a
//! markdown one.
//!
//! - A path is read as GitHub reads it: relative to the file that holds
//!   the link, or from the workspace root when it starts with `/`.
//! - A URL of the repo's own files, its `origin` and `/blob/HEAD/`, is
//!   the same path in the tree, so it is resolved with no network.
//! - Any other URL is another site's, counted here, and asked for by
//!   [`super::external`].
//! - A path outside the workspace, a sibling project's, is resolved when
//!   it is there and counted when it is not, since whether it is there is
//!   the machine's affair and not the file's.
//!
//! A link within the file, `#slug`, is [`super::check::analyze`]'s.

use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};

use super::check::{Finding, Report, Site, headings, nearest_slug, prose_lines};

/// Where in this repo's `origin` its own files are, at the newest commit.
const OWN_FILES: &str = "/blob/HEAD/";

/// What the links that were not resolved were, and how many were.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Tally {
    pub checked: usize,
    /// URLs of other sites.
    pub external: usize,
    /// Paths out of the workspace that are not on this machine.
    pub outside: usize,
}

/// The workspace that a file is in.
#[derive(Debug, Default, Clone)]
struct Home {
    root: Option<PathBuf>,
    /// The URL that its own files are under, [`OWN_FILES`] included.
    own: Option<String>,
}

/// Resolves links, each file they lead to read once.
#[derive(Debug, Default)]
pub struct Resolver {
    /// The headings' anchors, by file.
    slugs: HashMap<PathBuf, BTreeSet<String>>,
    /// The workspace, by the directory of a file.
    homes: HashMap<PathBuf, Home>,
    pub tally: Tally,
    /// The links to other sites: the URL, the file, and the line.
    pub urls: Vec<(String, PathBuf, usize)>,
}

/// Every link in the prose, as its destination and its 1-based line: an
/// inline one, an image's too, and a definition, `[label]: dest`.
fn destinations(lines: &[String]) -> Vec<(String, usize)> {
    let mut out = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let inline = line.match_indices("](").filter_map(|(idx, _)| {
            let rest = &line[idx + 2..];
            Some(&rest[..closing(rest)?])
        });
        for dest in inline.chain(definition(line)) {
            // A title may follow, `](x.md "Title")`, and `<>` may be around.
            let dest = match dest.trim_start().strip_prefix('<') {
                Some(rest) => rest.split('>').next(),
                None => dest.split_whitespace().next(),
            };
            if let Some(dest) = dest.filter(|d| !d.is_empty()) {
                out.push((dest.to_string(), i + 1));
            }
        }
    }
    out
}

/// Where the `)` is that closes a destination, one of its own parentheses
/// aside.
fn closing(rest: &str) -> Option<usize> {
    let mut depth = 0usize;
    for (i, c) in rest.char_indices() {
        match c {
            '(' => depth += 1,
            ')' if depth == 0 => return Some(i),
            ')' => depth -= 1,
            _ => {}
        }
    }
    None
}

/// The destination of a definition line, `[label]: dest`, a title after
/// it included. Prose that only starts like one is `None`.
fn definition(line: &str) -> Option<&str> {
    let (label, dest) = line.trim_start().strip_prefix('[')?.split_once("]:")?;
    let dest = dest.trim();
    let title = dest.split_once(char::is_whitespace).map(|(_, t)| t.trim());
    let is_title = title.is_none_or(|t| t.starts_with(['"', '\'', '(']));
    (!label.is_empty() && !label.contains([']', '[']) && is_title).then_some(dest)
}

/// Whether `dest` starts with a URL's scheme, `https:` or `mailto:`.
fn has_scheme(dest: &str) -> bool {
    dest.split_once(':').is_some_and(|(scheme, _)| {
        scheme.len() > 1
            && scheme.starts_with(|c: char| c.is_ascii_alphabetic())
            && scheme
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "+-.".contains(c))
    })
}

/// `text` with each `%20` and its like as the character it stands for,
/// or as it is when that is no text.
fn unescape(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let code = (bytes[i] == b'%')
            .then(|| text.get(i + 1..i + 3))
            .flatten()
            .and_then(|hex| u8::from_str_radix(hex, 16).ok());
        out.push(code.unwrap_or(bytes[i])); // OK: no escape here, so the byte itself
        i += if code.is_some() { 3 } else { 1 };
    }
    String::from_utf8(out).unwrap_or_else(|_| text.to_string()) // OK: not text, so not an escape
}

/// The anchors of a markdown file's headings. A second heading of one
/// text gets `-1`, the next `-2`, as GitHub numbers them.
fn slugs_of(content: &str) -> BTreeSet<String> {
    let raw: Vec<&str> = content.lines().collect();
    let mut seen: HashMap<String, usize> = HashMap::new();
    let mut out = BTreeSet::new();
    for (slug, _) in headings(&prose_lines(content).0, &raw) {
        let times = seen.entry(slug.clone()).or_default();
        out.insert(match *times {
            0 => slug,
            n => format!("{slug}-{n}"),
        });
        *times += 1;
    }
    out
}

impl Resolver {
    /// The workspace of the files in `dir`.
    fn home(&mut self, dir: &Path) -> Home {
        if let Some(home) = self.homes.get(dir) {
            return home.clone();
        }
        let root = crate::common::find_workspace_root_from(dir);
        let own = root
            .as_deref()
            .and_then(|root| crate::desc_helpers::repo_url_for(root).ok().flatten())
            .map(|url| format!("{url}{OWN_FILES}"));
        let home = Home { root, own };
        self.homes.insert(dir.to_path_buf(), home.clone());
        home
    }

    /// Resolve the links of `file` that lead out of it, adding to
    /// `report` a finding for each that leads nowhere and a site for each.
    pub fn check(&mut self, file: &Path, content: &str, report: &mut Report) {
        // The workspace root is a real path, so the directory is made one.
        let dir = match file.parent() {
            Some(dir) if !dir.as_os_str().is_empty() => dir,
            _ => Path::new("."),
        };
        let dir = dir.canonicalize().unwrap_or_else(|_| dir.to_path_buf()); // OK: gone since it was read, so as given
        let home = self.home(&dir);
        for (dest, line) in destinations(&prose_lines(content).0) {
            let before = self.tally.external;
            let resolved = self.resolve(&dir, &home, &dest);
            if self.tally.external > before {
                self.urls.push((dest.clone(), file.to_path_buf(), line));
            }
            let detail = match resolved {
                None => continue,
                Some(Ok(detail)) => format!("'{dest}' {detail}"),
                Some(Err(why)) => {
                    let message = format!("'{dest}' {why}");
                    report.findings.push(Finding { line, message });
                    format!("'{dest}' does not resolve")
                }
            };
            report.sites.push(Site { line, detail });
        }
        report.findings.sort_by_key(|f| f.line);
        report.sites.sort_by_key(|s| s.line);
    }

    /// Resolve one destination: what it came to, or why it leads nowhere.
    /// `None` is a link within the file, which is not this check's.
    fn resolve(
        &mut self,
        dir: &Path,
        home: &Home,
        dest: &str,
    ) -> Option<Result<&'static str, String>> {
        let own = home.own.as_deref().and_then(|own| dest.strip_prefix(own));
        if own.is_none() && has_scheme(dest) {
            self.tally.external += 1;
            return Some(Ok("is another site's"));
        }
        let link = own.unwrap_or(dest); // OK: no URL of ours, so the link as written
        let (path, slug) = match link.split_once('#') {
            Some((path, slug)) => (path, Some(slug)),
            None => (link, None),
        };
        let path = unescape(path.split('?').next().unwrap_or(path)); // OK: split gives one at least
        if path.is_empty() && own.is_none() {
            return None;
        }
        let rooted = own.is_some() || path.starts_with('/');
        let target = match (&home.root, rooted) {
            (_, false) => dir.join(&path),
            (Some(root), true) => root.join(path.trim_start_matches('/')),
            (None, true) => {
                self.tally.outside += 1;
                return Some(Ok("is from a root this file has none of, not resolved"));
            }
        };
        let target = crate::common::normalize_path(&target);
        if !target.exists() {
            let inside = home.root.as_ref().is_none_or(|r| target.starts_with(r));
            if !inside {
                self.tally.outside += 1;
                return Some(Ok("is outside the workspace and not here, not resolved"));
            }
            self.tally.checked += 1;
            return Some(Err("leads to no file".to_string()));
        }
        self.tally.checked += 1;
        let markdown = target.is_file() && target.extension().is_some_and(|e| e == "md");
        let Some(slug) = slug.filter(|s| markdown && !s.is_empty()) else {
            return Some(Ok("resolves"));
        };
        let slugs = self.slugs.entry(target.clone()).or_insert_with(|| {
            std::fs::read_to_string(&target).map_or_else(|_| BTreeSet::new(), |c| slugs_of(&c))
        });
        if slugs.contains(slug) {
            return Some(Ok("resolves"));
        }
        let near = nearest_slug(slug, slugs.iter().map(String::as_str));
        let hint = near.map_or_else(String::new, |n| format!(". Did you mean '#{n}'?"));
        Some(Err(format!("leads to a file with no such heading{hint}")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_helpers::unique_base;

    /// A workspace of files in a directory of its own, removed on drop.
    struct Tree(PathBuf);

    impl Tree {
        /// A workspace root holding `files`, each a path and its text.
        fn new(tag: &str, files: &[(&str, &str)]) -> Self {
            let base = unique_base(tag);
            let root = base.join("ws");
            std::fs::create_dir_all(&root).expect("made");
            let config = "[repos]\nwork-dir = \".\"\n";
            std::fs::write(root.join(".vc-config.toml"), config).expect("written");
            for (path, text) in files {
                let path = root.join(path);
                std::fs::create_dir_all(path.parent().expect("under the root")).expect("made");
                std::fs::write(path, text).expect("written");
            }
            Self(base)
        }

        /// What is found in the links of `file`, and what was looked at.
        fn check(&self, file: &str) -> (Vec<String>, Tally) {
            let path = self.0.join("ws").join(file);
            let content = std::fs::read_to_string(&path).expect("read");
            let mut report = Report::default();
            let mut resolver = Resolver::default();
            resolver.check(&path, &content, &mut report);
            let found = report.findings.into_iter().map(|f| f.message).collect();
            (found, resolver.tally)
        }
    }

    impl Drop for Tree {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0); // OK: a scratch directory
        }
    }

    /// A link to a file, to a heading of one, to a second heading of one
    /// text, and to a directory resolve, by a relative path, one with a
    /// `..`, one from the root, and one with an escape, and a definition
    /// is a link, its label a word too.
    #[test]
    fn a_link_to_what_is_there_resolves() {
        let md = "[a](../b.md#two-words) [b](/b.md#twin-1) [c](../src) [d](/a%20b.txt#L3)\n\
                  ![e](../b.md \"Title\") [f](<../b.md>)\n\n[g]: ../b.md#twin\n";
        let b = "# B\n\n## Two words\n\n## Twin\n\n## Twin\n";
        let files = [
            ("n/a.md", md),
            ("b.md", b),
            ("src/x.rs", ""),
            ("a b.txt", ""),
        ];
        let tally = Tally {
            checked: 7,
            ..Tally::default()
        };
        assert_eq!(
            Tree::new("links-ok", &files).check("n/a.md"),
            (vec![], tally)
        );
    }

    /// A link to a file that is not there is found, and one to a heading
    /// that its file does not have, the nearest one named.
    #[test]
    fn a_link_to_what_is_not_there_is_found() {
        let md = "[a](gone.md) [b](b.md#two-word)\n\n[c]: b.md#nothing-like-it\n";
        let tree = Tree::new("links-gone", &[("a.md", md), ("b.md", "## Two words\n")]);
        let want = [
            "'gone.md' leads to no file",
            "'b.md#two-word' leads to a file with no such heading. Did you mean '#two-words'?",
            "'b.md#nothing-like-it' leads to a file with no such heading",
        ];
        assert_eq!(tree.check("a.md").0, want);
    }

    /// Another site's URL, a path out of the workspace that is not here,
    /// and a link within the file are not resolved and not found, and code
    /// and prose that only looks like a definition hold no link.
    #[test]
    fn what_is_not_the_files_to_know_is_counted() {
        let md = "[a](https://example.com/x.md#y) [b](mailto:x@y.z) [c](../sibling/x.md)\n\
                  [d](#gone) `[e](gone.md)`\n\n[note]: this is prose\n";
        let tally = Tally {
            external: 2,
            outside: 1,
            ..Tally::default()
        };
        assert_eq!(
            Tree::new("links-out", &[("a.md", md)]).check("a.md"),
            (vec![], tally)
        );
    }

    /// A URL of the repo's own files at `HEAD` is looked up in the tree,
    /// and one at a commit, or another repo's, is another site's.
    #[test]
    fn a_url_of_our_own_files_is_a_path() {
        let home = Home {
            root: Some(PathBuf::from(env!("CARGO_MANIFEST_DIR"))),
            own: Some("https://github.com/o/r/blob/HEAD/".to_string()),
        };
        let mut resolver = Resolver::default();
        let mut of = |dest: &str| {
            resolver
                .resolve(Path::new("/"), &home, dest)
                .expect("a link")
        };
        assert_eq!(
            of("https://github.com/o/r/blob/HEAD/README.md#commands"),
            Ok("resolves")
        );
        assert!(of("https://github.com/o/r/blob/HEAD/README.md#no-such-one").is_err());
        assert!(of("https://github.com/o/r/blob/HEAD/no-such-file.md").is_err());
        for other in [
            "https://github.com/o/r/blob/0123456789ab/gone.md",
            "https://github.com/o/s",
        ] {
            assert_eq!(of(other), Ok("is another site's"));
        }
        assert_eq!(resolver.tally.external, 2);
    }
}
