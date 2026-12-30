//! The links to other sites, asked for by `markdown check --external`.
//!
//! - Each page is asked for once, whatever number of links lead to it,
//!   several at a time. A `#fragment` is not checked.
//! - Only a site's own word that a page is not there, 404 or 410, is an
//!   issue. A site that is down, slow, or refuses a program is reported,
//!   and fails nothing, since the file is not at fault.
//! - A page that was there is not asked for again for [`KEPT`], by the
//!   cache, a text file with a line for each. The rest are not kept, so a
//!   link that is mended is seen at once.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use log::debug;

/// How long a page that was there is not asked for again.
const KEPT: Duration = Duration::from_secs(7 * 24 * 60 * 60);

/// How long one page may take, its redirects included.
const PATIENCE: Duration = Duration::from_secs(10);

/// How many pages are asked for at once.
const AT_ONCE: usize = 8;

/// What a site said of a page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    There,
    /// The site says that there is no such page, by this status.
    Gone(u16),
    /// Neither: another status, or no answer, in words.
    Unknown(String),
}

/// The pages' answers, and how many came from the cache.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Answers {
    pub by_page: BTreeMap<String, Answer>,
    pub cached: usize,
}

/// The page that `url` leads to, without its fragment. `None` is a link
/// that no site is asked about, `mailto:` for one.
pub fn page(url: &str) -> Option<&str> {
    let page = url.split('#').next()?;
    let scheme = page.split_once("://")?.0;
    ["http", "https"].contains(&scheme).then_some(page)
}

/// The cache's file, `vc/links` under `$XDG_CACHE_HOME`, or `~/.cache`.
/// `None` when neither is set, and nothing is kept.
pub fn cache_path() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CACHE_HOME")
        .filter(|dir| !dir.is_empty())
        .map(PathBuf::from)
        .or_else(|| Some(PathBuf::from(std::env::var_os("HOME")?).join(".cache")))?;
    Some(base.join("vc").join("links"))
}

/// The pages in the cache's text that were there less than [`KEPT`] before
/// `now`, each with when. A line that does not read is left out.
fn read_cache(text: &str, now: u64) -> BTreeMap<String, u64> {
    let fresh = |line: &str| {
        let (when, page) = line.split_once(' ')?;
        let when: u64 = when.parse().ok()?;
        let kept = when <= now && now - when < KEPT.as_secs();
        kept.then(|| (page.to_string(), when))
    };
    text.lines().filter_map(fresh).collect()
}

/// Write the cache whole, by a rename, so a run beside this one never
/// reads half of it.
fn write_cache(path: &Path, pages: &BTreeMap<String, u64>) -> std::io::Result<()> {
    let text: String = pages
        .iter()
        .map(|(p, when)| format!("{when} {p}\n"))
        .collect();
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let part = path.with_extension(format!("{}.part", std::process::id()));
    std::fs::write(&part, text)?;
    std::fs::rename(&part, path)
}

/// Ask for each of `pages` by `ask`, those in the cache aside, and keep
/// the ones that are there. A cache that cannot be written costs the next
/// run its time and nothing else.
pub fn ask_all(
    pages: &BTreeSet<String>,
    cache: Option<&Path>,
    ask: impl Fn(&str) -> Answer + Sync,
) -> Answers {
    let now = SystemTime::now().duration_since(UNIX_EPOCH);
    let now = now.map_or(0, |since| since.as_secs()); // OK: a clock before 1970 keeps nothing
    let text = cache.and_then(|path| std::fs::read_to_string(path).ok());
    let mut kept = text.map_or_else(BTreeMap::new, |text| read_cache(&text, now));
    let (known, new): (Vec<&String>, Vec<&String>) =
        pages.iter().partition(|page| kept.contains_key(*page));

    let next = AtomicUsize::new(0);
    let asked = Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..AT_ONCE.min(new.len()) {
            scope.spawn(|| {
                while let Some(page) = new.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let answer = ask(page);
                    debug!("{page}: {answer:?}");
                    let mut asked = asked.lock().unwrap_or_else(PoisonError::into_inner); // OK: a Vec pushed to is whole
                    asked.push((page.to_string(), answer));
                }
            });
        }
    });
    let asked = asked.into_inner().unwrap_or_else(PoisonError::into_inner); // OK: as above

    let there = asked.iter().filter(|(_, answer)| *answer == Answer::There);
    kept.extend(there.map(|(page, _)| (page.clone(), now)));
    if let Some(path) = cache
        && let Err(e) = write_cache(path, &kept)
    {
        debug!("cannot write {}: {e}", path.display());
    }
    let cached = known.len();
    let known = known.into_iter().map(|page| (page.clone(), Answer::There));
    Answers {
        by_page: known.chain(asked).collect(),
        cached,
    }
}

/// Asks sites for their pages.
pub struct Asker(ureq::Agent);

impl Asker {
    pub fn new() -> Self {
        let config = ureq::Agent::config_builder()
            .timeout_global(Some(PATIENCE))
            .http_status_as_error(false)
            .build();
        Self(config.into())
    }

    /// Ask for `page`, its head first. Some sites answer that wrongly, so
    /// anything but a success is asked again for the page itself.
    pub fn ask(&self, page: &str) -> Answer {
        let head = self.0.head(page).call();
        if head.is_ok_and(|r| r.status().is_success()) {
            return Answer::There;
        }
        match self.0.get(page).call() {
            Ok(r) if r.status().is_success() => Answer::There,
            Ok(r) if [404, 410].contains(&r.status().as_u16()) => Answer::Gone(r.status().as_u16()),
            Ok(r) => Answer::Unknown(format!("answers {}", r.status())),
            Err(e) => Answer::Unknown(format!("gives no answer: {e}")),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::io::{BufRead, BufReader, Write};

    use super::*;
    use crate::test_helpers::unique_base;

    /// Pages from their URLs.
    fn pages(urls: &[&str]) -> BTreeSet<String> {
        urls.iter().map(|u| u.to_string()).collect()
    }

    /// A URL's fragment is not part of its page, and only the web's two
    /// schemes have a site to ask.
    #[test]
    fn a_page_is_a_url_with_no_fragment() {
        assert_eq!(page("https://a.b/c#d"), Some("https://a.b/c"));
        assert_eq!(page("http://a.b"), Some("http://a.b"));
        assert_eq!(page("mailto:x@y.z"), None);
        assert_eq!(page("ftp://a.b/c"), None);
    }

    /// A page that was there is not asked for again, one that was not is,
    /// and an old line of the cache, or one that does not read, is as none.
    #[test]
    fn only_a_page_that_was_there_is_kept() {
        let base = unique_base("external-cache");
        let cache = base.join("vc").join("links");
        let asked = AtomicUsize::new(0);
        let run = |urls: &[&str]| {
            asked.store(0, Ordering::Relaxed);
            let answers = ask_all(&pages(urls), Some(&cache), |page| {
                asked.fetch_add(1, Ordering::Relaxed);
                match page.contains("gone") {
                    true => Answer::Gone(404),
                    false => Answer::There,
                }
            });
            (
                asked.load(Ordering::Relaxed),
                answers.cached,
                answers.by_page.len(),
            )
        };
        assert_eq!(
            run(&["https://a/1", "https://a/2", "https://a/gone"]),
            (3, 0, 3)
        );
        assert_eq!(
            run(&["https://a/1", "https://a/2", "https://a/gone"]),
            (1, 2, 3)
        );
        let old = format!("not a line\n{} https://a/1\n1 https://a/2\n", u64::MAX);
        std::fs::write(&cache, old).expect("written");
        assert_eq!(run(&["https://a/1", "https://a/2"]), (2, 0, 2));
        std::fs::remove_dir_all(&base).expect("removed");
    }

    /// A site's status is read as an answer, over a real connection, and a
    /// page whose head is refused is asked for itself. A site that does not
    /// answer is unknown.
    #[test]
    fn a_status_is_an_answer() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("a port");
        let at = listener.local_addr().expect("its address");
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut stream) = stream else { return };
                let mut lines = BufReader::new(stream.try_clone().expect("cloned")).lines();
                let first = lines.next().and_then(Result::ok).unwrap_or_default(); // OK: a closed connection asks nothing
                while lines.next().is_some_and(|l| l.is_ok_and(|l| !l.is_empty())) {}
                let status = match first.split(' ').collect::<Vec<_>>()[..] {
                    ["HEAD", "/no-head", _] => "405 Method Not Allowed",
                    [_, "/there" | "/no-head", _] => "200 OK",
                    [_, "/busy", _] => "503 Service Unavailable",
                    _ => "404 Not Found",
                };
                let reply =
                    format!("HTTP/1.1 {status}\r\ncontent-length: 0\r\nconnection: close\r\n\r\n");
                let _ = stream.write_all(reply.as_bytes()); // OK: the client may be gone
            }
        });
        let asker = Asker::new();
        let ask = |path: &str| asker.ask(&format!("http://{at}{path}"));
        assert_eq!(ask("/there"), Answer::There);
        assert_eq!(ask("/no-head"), Answer::There);
        assert_eq!(ask("/gone"), Answer::Gone(404));
        assert!(matches!(ask("/busy"), Answer::Unknown(why) if why.contains("503")));
        let closed = std::net::TcpListener::bind("127.0.0.1:0").expect("a port");
        let nobody = format!("http://{}/", closed.local_addr().expect("its address"));
        drop(closed);
        assert!(matches!(asker.ask(&nobody), Answer::Unknown(_)));
    }
}
