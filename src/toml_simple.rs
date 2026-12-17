use std::collections::HashMap;
use std::path::Path;

/// Load a TOML file into a flat key-value map.
///
/// The file-reading front of [`toml_parse`]. See it for the
/// dialect. This is intentionally minimal: just enough for the
/// instance config. The configs are read by `config_md::load_file`, which
/// also reads older forms, so this is kept for the tests.
#[cfg(test)]
pub fn toml_load(path: &Path) -> Result<HashMap<String, String>, Box<dyn std::error::Error>> {
    let content = std::fs::read_to_string(path)
        .map_err(|e| format!("cannot read '{}': {e}", path.display()))?;
    Ok(toml_parse(&content).map_err(|e| at_path(path, &e))?)
}

/// `problems`, one a line, each naming the file it is in.
pub fn at_path(path: &Path, problems: &[String]) -> String {
    let named: Vec<String> = problems
        .iter()
        .map(|p| format!("{}: {p}", path.display()))
        .collect();
    named.join("\n")
}

/// Parse TOML text into a flat key-value map, a key set more than once
/// an error as it is in TOML: one message for each such key
/// ([`toml_parse_all`]). For the tests, as [`toml_load`] is.
#[cfg(test)]
pub fn toml_parse(content: &str) -> Result<HashMap<String, String>, Vec<String>> {
    let (map, repeated) = toml_parse_all(content);
    if repeated.is_empty() {
        Ok(map)
    } else {
        Err(repeated)
    }
}

/// Parse TOML text into a flat key-value map and a message for each key
/// set more than once, in the order first set, naming the key and every
/// line it is on. Such a key's value in the map is its last, which only
/// a check reporting the messages may read.
///
/// Handles `[section]` headers, bare `key = "value"` pairs, comments, and
/// blank lines. Keys under a section are stored as `section.key`. Quoted
/// string values have their quotes stripped, and unquoted values are
/// stored as-is. An array value (`key = [ ... ]`, on one line or spread
/// over several up to the closing `]`) is stored as its TOML text with
/// the brackets, and [`toml_get_list`] splits it into elements.
/// The table headers `content` opens, `[name]` as `name`, in order and
/// each once, read as [`toml_parse_all`] reads them: a commented header
/// is no header, and a line inside a multi-line array is no header.
pub fn toml_tables(content: &str) -> Vec<String> {
    let mut tables: Vec<String> = Vec::new();
    let mut in_array = false;
    for line in content.lines() {
        let trimmed = line.trim();
        if in_array {
            in_array = !trimmed.ends_with(']');
            continue;
        }
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if let Some(inner) = trimmed.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
            let name = inner.trim().to_string();
            if !tables.contains(&name) {
                tables.push(name);
            }
            continue;
        }
        if let Some((_, value)) = trimmed.split_once('=') {
            let value = value.trim();
            in_array = value.starts_with('[') && !value.ends_with(']');
        }
    }
    tables
}

pub fn toml_parse_all(content: &str) -> (HashMap<String, String>, Vec<String>) {
    let mut map = HashMap::new();
    let mut set_at: Vec<(String, Vec<usize>)> = Vec::new();
    let mut section = String::new();
    let mut open_array: Option<(String, String)> = None;

    for (idx, line) in content.lines().enumerate() {
        let trimmed = line.trim();

        // Inside a multi-line array: accumulate until the closing `]`.
        if let Some((_, text)) = open_array.as_mut() {
            if !trimmed.is_empty() && !trimmed.starts_with('#') {
                text.push(' ');
                text.push_str(trimmed);
            }
            if trimmed.ends_with(']')
                && let Some((key, text)) = open_array.take()
            {
                map.insert(key, text);
            }
            continue;
        }

        // Skip blank lines and comments
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }

        // Section header: [name]
        if let Some(inner) = trimmed.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
            section = inner.trim().to_string();
            continue;
        }

        // Key = value
        if let Some((key, value)) = trimmed.split_once('=') {
            let key = key.trim();
            let value = value.trim();

            // Strip surrounding quotes from string values
            let value = if (value.starts_with('"') && value.ends_with('"'))
                || (value.starts_with('\'') && value.ends_with('\''))
            {
                &value[1..value.len() - 1]
            } else {
                value
            };

            let full_key = if section.is_empty() {
                key.to_string()
            } else {
                format!("{section}.{key}")
            };

            match set_at.iter_mut().find(|(k, _)| *k == full_key) {
                Some((_, lines)) => lines.push(idx + 1),
                None => set_at.push((full_key.clone(), vec![idx + 1])),
            }

            if value.starts_with('[') && !value.ends_with(']') {
                open_array = Some((full_key, value.to_string()));
                continue;
            }
            map.insert(full_key, value.to_string());
        }
    }

    let repeated = set_at
        .iter()
        .filter_map(|(key, lines)| repeated_key(key, lines))
        .collect();
    (map, repeated)
}

/// The message for `key` set on `lines`, or `None` when that is one
/// line.
fn repeated_key(key: &str, lines: &[usize]) -> Option<String> {
    let (last, before) = lines.split_last()?;
    let listed: Vec<String> = before.iter().map(usize::to_string).collect();
    let times = match lines.len() {
        1 => return None,
        2 => "twice".to_string(),
        n => format!("{n} times"),
    };
    Some(format!(
        "{key} is set {times}, at lines {} and {last}: keep one",
        listed.join(", ")
    ))
}

/// Split an array value into its string elements.
///
/// - `Ok(None)` when `key` is absent.
/// - `Err` when the value is not an array of double-quoted strings
///   (a bare scalar, or an element without quotes): the message
///   names the key, so a `[validate]` table holding `cargo test`
///   unquoted fails by name rather than running nothing.
/// - Elements keep their text verbatim apart from the quotes, so a
///   command line with its own spaces and dashes is one element.
pub fn toml_get_list(
    map: &HashMap<String, String>,
    key: &str,
) -> Result<Option<Vec<String>>, String> {
    let Some(raw) = toml_get(map, key) else {
        return Ok(None);
    };
    parse_array(raw, key).map(Some)
}

/// Parse a TOML array of double-quoted strings from its literal
/// text, `label` naming the value in any error.
///
/// The one place the array dialect is defined: `toml_get_list`
/// reads a loaded value through it, and the config model renders a
/// `str-list` through it, so a value that loads is a value the
/// model can show.
pub fn parse_array(raw: &str, label: &str) -> Result<Vec<String>, String> {
    let Some(body) = raw
        .trim()
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
    else {
        return Err(format!(
            "{label}: expected an array like [\"a\", \"b\"], got {raw}"
        ));
    };
    let mut items = Vec::new();
    let mut rest = body.trim();
    while !rest.is_empty() {
        let Some(after_open) = rest.strip_prefix('"') else {
            return Err(format!(
                "{label}: array elements must be double-quoted strings, at: {rest}"
            ));
        };
        let Some(close) = after_open.find('"') else {
            return Err(format!("{label}: unterminated string in array: {raw}"));
        };
        items.push(after_open[..close].to_string());
        rest = after_open[close + 1..].trim();
        if let Some(r) = rest.strip_prefix(',') {
            rest = r.trim();
        } else if !rest.is_empty() {
            return Err(format!(
                "{label}: expected `,` between array elements, at: {rest}"
            ));
        }
    }
    Ok(items)
}

/// Look up a `.`-joined config key (e.g. `"repos.work-dir"`) in a loaded config map.
pub fn toml_get<'a>(map: &'a HashMap<String, String>, key: &str) -> Option<&'a String> {
    map.get(key)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each header once, in order, a commented one and a `[` inside a
    /// multi-line array no header.
    #[test]
    fn toml_tables_lists_the_headers() {
        let toml = "top = 1\n[a]\nx = 1\n# [commented]\n[b.c]\nlist = [\n  \"[not]\",\n]\n\
                    [a]\n[ d ]\n";
        assert_eq!(toml_tables(toml), ["a", "b.c", "d"]);
    }

    #[test]
    fn parse_section_and_key() {
        let dir = std::env::temp_dir().join("toml_simple_test");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("test.toml");
        std::fs::write(&path, "# comment\n\n[repos]\nwork-dir = \".\"\n").unwrap();

        let map = toml_load(&path).unwrap();
        assert_eq!(toml_get(&map, "repos.work-dir"), Some(&".".to_string()));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn parse_quoted_value() {
        let dir = std::env::temp_dir().join("toml_simple_quoted");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("test.toml");
        std::fs::write(&path, "[section]\nkey = \"value\"\n").unwrap();

        let map = toml_load(&path).unwrap();
        assert_eq!(toml_get(&map, "section.key"), Some(&"value".to_string()));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn bare_key_no_section() {
        let dir = std::env::temp_dir().join("toml_simple_bare");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("test.toml");
        std::fs::write(&path, "name = \"hello\"\n").unwrap();

        let map = toml_load(&path).unwrap();
        assert_eq!(toml_get(&map, "name"), Some(&"hello".to_string()));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn missing_file_errors() {
        let path = std::path::PathBuf::from("/nonexistent/test.toml");
        assert!(toml_load(&path).is_err());
    }

    /// A one-line array is stored as its TOML text and split by
    /// `toml_get_list`, elements verbatim apart from the quotes.
    #[test]
    fn array_single_line() {
        let map =
            toml_parse("[validate]\nfast = [\"cargo test --bins\", \"cargo fmt\"]\n").unwrap();
        assert_eq!(
            toml_get_list(&map, "validate.fast").unwrap(),
            Some(vec![
                "cargo test --bins".to_string(),
                "cargo fmt".to_string()
            ])
        );
    }

    /// A multi-line array accumulates to the closing `]`, a
    /// trailing comma and interior comments allowed, and the keys
    /// after it still parse under the same section.
    #[test]
    fn array_multi_line() {
        let map = toml_parse(
            "[validate]\nfull = [\n  \"cargo fmt\",\n  # the slow one\n  \"cargo test\",\n]\n\
             fast = [\"cargo test --bins\"]\n",
        )
        .unwrap();
        assert_eq!(
            toml_get_list(&map, "validate.full").unwrap(),
            Some(vec!["cargo fmt".to_string(), "cargo test".to_string()])
        );
        assert_eq!(
            toml_get_list(&map, "validate.fast").unwrap(),
            Some(vec!["cargo test --bins".to_string()])
        );
    }

    /// A key set twice is refused, naming it and both lines: in one
    /// table, in a table opened again, with no table, and as an array.
    #[test]
    fn a_key_set_twice_is_refused() {
        for (text, key, lines) in [
            ("[a]\nk = 68\nk = 50\n", "a.k", "lines 2 and 3"),
            (
                "[a]\nk = 68\n[b]\nk = 1\n[a]\nk = 68\n",
                "a.k",
                "lines 2 and 6",
            ),
            ("k = 1\n\nk = 2\n", "k", "lines 1 and 3"),
            (
                "[a]\nl = [\n  \"x\",\n]\nl = [\"y\"]\n",
                "a.l",
                "lines 2 and 5",
            ),
        ] {
            let e = toml_parse(text).unwrap_err().join("; ");
            assert!(e.starts_with(&format!("{key} is set twice")), "{e}");
            assert!(e.contains(lines), "{e}");
        }
    }

    /// Every key set more than once is reported, not the first alone,
    /// and one set three times is one message with its three lines.
    #[test]
    fn every_repeated_key_is_reported() {
        let text = "[a]\nk = 1\nj = 1\nk = 2\nj = 2\nk = 3\nonce = 1\n";
        assert_eq!(
            toml_parse(text).unwrap_err(),
            [
                "a.k is set 3 times, at lines 2, 4 and 6: keep one",
                "a.j is set twice, at lines 3 and 5: keep one",
            ]
        );
    }

    /// One name in two tables is two keys, and a commented key sets
    /// nothing.
    #[test]
    fn a_name_in_two_tables_is_two_keys() {
        let map = toml_parse("[a]\nk = 1\n# k = 3\n[b]\nk = 2\n").unwrap();
        assert_eq!(map.len(), 2);
    }

    /// `toml_get_list` is `Ok(None)` for an absent key and names the
    /// key on a scalar or an unquoted element.
    #[test]
    fn array_errors_name_the_key() {
        let map = toml_parse("[validate]\nfast = \"cargo test\"\nfull = [cargo test]\n").unwrap();
        assert_eq!(toml_get_list(&map, "validate.none").unwrap(), None);
        let e = toml_get_list(&map, "validate.fast").unwrap_err();
        assert!(
            e.contains("validate.fast") && e.contains("expected an array"),
            "{e}"
        );
        let e = toml_get_list(&map, "validate.full").unwrap_err();
        assert!(
            e.contains("validate.full") && e.contains("double-quoted"),
            "{e}"
        );
    }
}
