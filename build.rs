//! vc-x1's build script, three jobs before the crate compiles:
//!
//! - Generate the config schema from the `vc-config.md` prototype,
//!   `$OUT_DIR/config_schema_gen.rs`, so the documented keys are the
//!   schema (`generate_config_schema`), and export its
//!   `reference-base` as `VC_X1_REFERENCE_BASE`, the help's links to
//!   the documentation. The prototype's `## History` is compiled in
//!   beside it (`history_section`).
//! - Compile in the commit the build is made from, the banner's build
//!   metadata (`emit_build_commit`).
//! - Export the resolved `jj-lib` version as `JJ_LIB_VERSION`.
//!
//! jj-lib exports no version constant of its own, so the only
//! statement of what this binary links against is the resolved
//! version in `Cargo.lock`:
//!
//! - the lock is read from `$CARGO_MANIFEST_DIR` directly, not by
//!   walking ancestors: vc-x1 is the workspace's root package, so the
//!   workspace's lock is beside its `Cargo.toml`, and a walk can bind
//!   a sibling project's lock, which is worse than failing.
//! - a missing or jj-lib-less lock fails the build rather than
//!   emitting an "unknown" that would later be reported as fact.

use std::path::Path;

// The md -> toml filter, the same file the binary compiles as
// `crate::md_fence`: the prototype and a `.vc-config.md` are one
// format, so they are read by one implementation. A build script
// is its own crate, so it reaches the file by `#[path]` rather
// than by a crate-relative module path.
#[path = "src/md_fence.rs"]
mod md_fence;

use md_fence::md_to_toml;

// The `HEAD` reader, also compiled by the crate for its tests, so the
// fallback commit's parsing is tested where cargo runs tests.
#[path = "src/git_head.rs"]
mod git_head;

/// Extract `jj-lib`'s resolved version from `Cargo.lock` text.
///
/// Scans for the `[[package]]` block whose `name` is `jj-lib` and
/// returns that block's `version`. Line-based rather than a TOML
/// parse: build scripts get no dev-dependencies, and the lock's
/// shape is fixed by cargo.
fn jj_lib_version(lock: &str) -> Option<String> {
    let mut in_jj_lib = false;
    for line in lock.lines() {
        let line = line.trim();
        if line == "[[package]]" {
            in_jj_lib = false;
        } else if let Some(rest) = line.strip_prefix("name = ") {
            in_jj_lib = rest.trim_matches('"') == "jj-lib";
        } else if let Some(rest) = line.strip_prefix("version = ")
            && in_jj_lib
        {
            return Some(rest.trim_matches('"').to_string());
        }
    }
    None
}

/// One key parsed from the `vc-config.md` prototype, metadata
/// as raw strings (typing happens at render time in
/// `render_config_schema`).
struct ProtoKey {
    path: String,
    homes: Vec<String>,
    kind: String,
    doc: String,
    used_by: String,
    /// Override url. The norm is `None`, deriving
    /// `<reference-base>vc-config.md#<anchor_slug(path)>`.
    reference: Option<String>,
    default: Option<String>,
    example: Option<String>,
    required: bool,
}

/// Parse a TOML basic-string body (the text between the quotes),
/// unescaping `\"` and `\\`. Anything fancier (unicode escapes,
/// multi-line strings) is out of the prototype's dialect and
/// fails the build via the caller's validation.
fn unescape_basic_string(body: &str) -> String {
    let mut out = String::with_capacity(body.len());
    let mut chars = body.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('"') => out.push('"'),
                Some('\\') => out.push('\\'),
                other => panic!("vc-config.md: unsupported escape \\{other:?}"),
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// Parse one metadata value: a quoted string, a `[...]` string
/// array (returned joined by `\u{0}` for the caller to split), a
/// bare integer, or a bare bool. Returns the raw string form.
fn parse_value(raw: &str) -> String {
    let raw = raw.trim();
    if let Some(body) = raw.strip_prefix('"') {
        let Some(body) = body.strip_suffix('"') else {
            panic!("vc-config.md: unterminated string: {raw}");
        };
        unescape_basic_string(body)
    } else {
        raw.to_string()
    }
}

/// Line-based parse of the prototype's TOML into `ProtoKey`s,
/// file order preserved. `text` is what `md_to_toml` extracted
/// from `vc-config.md`, so its line numbers are the file's.
///
/// Line-based for the same reason `jj_lib_version` is: build
/// scripts see no dev-dependencies, and the prototype's dialect
/// is ours to bound (single-line `key = value` entries, dotted
/// table headers with optionally-quoted segments, `#` comments).
fn parse_prototype(text: &str) -> (String, Vec<ProtoKey>) {
    let mut keys: Vec<ProtoKey> = Vec::new();
    let mut base: Option<String> = None;
    let mut current: Option<(String, Vec<(String, String)>)> = None;

    fn finish(
        keys: &mut Vec<ProtoKey>,
        base: &mut Option<String>,
        current: Option<(String, Vec<(String, String)>)>,
    ) {
        let Some((path, fields)) = current else {
            return;
        };
        if path == "vc-config" {
            for (name, value) in fields {
                match name.as_str() {
                    "reference-base" => *base = Some(value),
                    other => panic!("vc-config.md: [vc-config]: unknown entry {other:?}"),
                }
            }
            return;
        }
        let mut homes: Vec<String> = Vec::new();
        let mut kind = None;
        let mut doc = None;
        let mut used_by = None;
        let mut reference = None;
        let mut default = None;
        let mut example = None;
        let mut required = false;
        for (name, value) in fields {
            match name.as_str() {
                "homes" => {
                    homes = value.split('\u{0}').map(str::to_string).collect();
                }
                "kind" => kind = Some(value),
                "doc" => doc = Some(value),
                "used-by" => used_by = Some(value),
                "reference" => reference = Some(value),
                "default" => default = Some(value),
                "example" => example = Some(value),
                "required" => match value.as_str() {
                    "true" => required = true,
                    "false" => required = false,
                    other => panic!("vc-config.md: [{path}] required = {other}: not a bool"),
                },
                other => panic!("vc-config.md: [{path}]: unknown entry {other:?}"),
            }
        }
        let missing = |what: &str| -> ! { panic!("vc-config.md: [{path}] is missing {what}") };
        let kind = kind.unwrap_or_else(|| missing("kind"));
        if !matches!(
            kind.as_str(),
            "str" | "usize" | "bool" | "item-list" | "str-list"
        ) {
            panic!("vc-config.md: [{path}] kind = {kind:?}: not str/usize/bool/item-list/str-list");
        }
        if kind == "str-list" {
            for (what, v) in [("default", &default), ("example", &example)] {
                if let Some(v) = v
                    && !(v.starts_with('[') && v.ends_with(']'))
                {
                    panic!("vc-config.md: [{path}] {what} {v:?} is not an array");
                }
            }
        }
        if kind == "usize"
            && let Some(d) = &default
            && d.parse::<usize>().is_err()
        {
            panic!("vc-config.md: [{path}] default {d:?} is not a usize");
        }
        if kind == "bool"
            && let Some(d) = &default
            && !matches!(d.as_str(), "true" | "false")
        {
            panic!("vc-config.md: [{path}] default {d:?} is not a bool");
        }
        if homes.is_empty() {
            missing("homes");
        }
        if default.is_none() && example.is_none() {
            missing("a default or an example");
        }
        let doc = doc.unwrap_or_else(|| missing("doc"));
        let used_by = used_by.unwrap_or_else(|| missing("used-by"));
        keys.push(ProtoKey {
            path,
            homes,
            kind,
            doc,
            used_by,
            reference,
            default,
            example,
            required,
        });
    }

    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if let Some(inner) = trimmed.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
            finish(&mut keys, &mut base, current.take());
            current = Some((inner.replace('"', ""), Vec::new()));
            continue;
        }
        let Some((name, value)) = trimmed.split_once('=') else {
            panic!("vc-config.md: unparseable line: {trimmed}");
        };
        let Some((_, fields)) = current.as_mut() else {
            panic!("vc-config.md: entry before first table header: {trimmed}");
        };
        let name = name.trim().to_string();
        let raw = value.trim();
        let value = if name == "homes" {
            let Some(body) = raw.strip_prefix('[').and_then(|s| s.strip_suffix(']')) else {
                panic!("vc-config.md: homes must be an array: {raw}");
            };
            body.split(',')
                .map(|s| parse_value(s.trim()))
                .collect::<Vec<_>>()
                .join("\u{0}")
        } else if raw.starts_with('[') {
            // An array value (a `str-list` default or example) is
            // kept as its TOML text: it renders verbatim.
            raw.to_string()
        } else {
            parse_value(raw)
        };
        fields.push((name, value));
    }
    finish(&mut keys, &mut base, current);

    let mut paths: Vec<&str> = keys.iter().map(|k| k.path.as_str()).collect();
    paths.sort_unstable();
    paths.dedup();
    if paths.len() != keys.len() {
        panic!("vc-config.md: duplicate key path(s)");
    }
    let Some(base) = base else {
        panic!("vc-config.md: no [vc-config] reference-base");
    };
    (base, keys)
}

/// A key path's GitHub-style heading anchor: lowercased, keeping
/// only `[a-z0-9-]` (dots and `<`/`>` drop out), spaces to
/// hyphens. `agent-session.col-width` -> `agent-sessioncol-width`,
/// matching the slug of that key's `##` heading in vc-config.md.
fn anchor_slug(path: &str) -> String {
    path.chars()
        .filter_map(|c| match c {
            'a'..='z' | '0'..='9' | '-' => Some(c),
            'A'..='Z' => Some(c.to_ascii_lowercase()),
            ' ' => Some('-'),
            _ => None,
        })
        .collect()
}

/// Render the generated schema module: the `SCHEMA_GEN` table
/// plus one `<PATH>_DEFAULT` constant per non-dynamic defaulted
/// key, typed by `kind`. Each key's reference is its override
/// url when given, else derived from `base` + the key's
/// vc-config.md anchor.
fn render_config_schema(keys: &[ProtoKey], base: &str) -> String {
    let mut out = String::from(
        "// Generated from vc-config.md by build.rs. Do not edit.\n\
         static SCHEMA_GEN: &[ConfigKey] = &[\n",
    );
    for key in keys {
        let homes = key
            .homes
            .iter()
            .map(|h| match h.as_str() {
                "user" => "Home::User",
                "workspace-code" => "Home::WorkspaceCode",
                "workspace-agent" => "Home::WorkspaceBot",
                other => panic!("vc-config.md: [{}] unknown home {other:?}", key.path),
            })
            .collect::<Vec<_>>()
            .join(", ");
        let kind = match key.kind.as_str() {
            "str" => "ValueKind::Str",
            "usize" => "ValueKind::Usize",
            "bool" => "ValueKind::Bool",
            "item-list" => "ValueKind::ItemList",
            "str-list" => "ValueKind::StrList",
            other => panic!("vc-config.md: [{}] unknown kind {other:?}", key.path),
        };
        let opt = |v: &Option<String>| match v {
            Some(s) => format!("Some({s:?})"),
            None => "None".to_string(),
        };
        // `blob/HEAD` resolves to the repo's default branch at
        // click time, so the base names only the repo and no
        // branch is baked in (a build-time branch would point
        // shipped references at whatever the builder had checked
        // out). The join is GitHub-shaped, and a host needing another
        // shape uses the per-key `reference` override.
        let reference = key.reference.clone().unwrap_or_else(|| {
            format!(
                "{}/blob/HEAD/vc-config.md#{}",
                base.trim_end_matches('/'),
                anchor_slug(&key.path)
            )
        });
        out.push_str(&format!(
            "    ConfigKey {{\n\
             \x20       path: {path:?},\n\
             \x20       homes: &[{homes}],\n\
             \x20       kind: {kind},\n\
             \x20       default: {default},\n\
             \x20       required: {required},\n\
             \x20       dynamic: {dynamic},\n\
             \x20       doc: {doc:?},\n\
             \x20       used_by: {used_by:?},\n\
             \x20       example: {example},\n\
             \x20       reference: {reference:?},\n\
             \x20   }},\n",
            path = key.path,
            default = opt(&key.default),
            required = key.required,
            dynamic = key.path.contains('<'),
            doc = key.doc,
            used_by = key.used_by,
            example = opt(&key.example),
            reference = reference,
        ));
    }
    out.push_str("];\n");

    for key in keys {
        let Some(default) = &key.default else {
            continue;
        };
        if key.path.contains('<') {
            continue;
        }
        let name = format!(
            "{}_DEFAULT",
            key.path.to_uppercase().replace(['.', '-'], "_")
        );
        // Not every generated constant has a non-test consumer
        // (e.g. the items default's runtime twin is
        // `ItemSet::BUILTIN`), so silence dead_code per constant.
        out.push_str("#[allow(dead_code)]\n");
        match key.kind.as_str() {
            "usize" => out.push_str(&format!("pub const {name}: usize = {default};\n")),
            "bool" => out.push_str(&format!("pub const {name}: bool = {default};\n")),
            _ => out.push_str(&format!("pub const {name}: &str = {default:?};\n")),
        }
    }
    out
}

/// Returns the text of the prototype's `## History` section, without
/// its heading: everything up to the next `## ` heading or the end of
/// the file.
///
/// The build fails when the section is missing or empty, or holds a
/// code fence. The text is copied into other config files, where a
/// `toml` fence would be read as configuration.
fn history_section(md: &str) -> String {
    let body: Vec<&str> = md
        .lines()
        .skip_while(|l| *l != "## History")
        .skip(1)
        .take_while(|l| !l.starts_with("## "))
        .collect();
    let text = body.join("\n").trim().to_string();
    if text.is_empty() {
        panic!("vc-config.md: no `## History` section, or an empty one");
    }
    if text.contains("```") || text.contains("~~~") {
        panic!("vc-config.md: `## History` holds a code fence");
    }
    text
}

/// Parse the prototype and write the generated schema module
/// into `$OUT_DIR/config_schema_gen.rs`.
fn generate_config_schema(manifest_dir: &str) {
    let proto_path = Path::new(manifest_dir).join("vc-config.md");
    println!("cargo::rerun-if-changed={}", proto_path.display());
    println!(
        "cargo::rerun-if-changed={}",
        Path::new(manifest_dir).join("src/md_fence.rs").display()
    );
    let md = match std::fs::read_to_string(&proto_path) {
        Ok(text) => text,
        Err(e) => panic!("cannot read {}: {e}", proto_path.display()),
    };
    let text = match md_to_toml(&md) {
        Ok(text) => text,
        Err(e) => panic!("{}: {e}", proto_path.display()),
    };
    let (base, keys) = parse_prototype(&text);
    // The same base, for the help's links to the documentation, so the
    // repo's url is written once.
    println!(
        "cargo::rustc-env=VC_X1_REFERENCE_BASE={}",
        base.trim_end_matches('/')
    );
    let out_dir = match std::env::var("OUT_DIR") {
        Ok(dir) => dir,
        Err(e) => panic!("OUT_DIR unset: {e}"),
    };
    let gen_path = Path::new(&out_dir).join("config_schema_gen.rs");
    let mut generated = render_config_schema(&keys, &base);
    generated.push_str(&format!(
        "/// The text of vc-config.md's `## History` section.\n\
         pub const HISTORY: &str = {:?};\n",
        history_section(&md)
    ));
    if let Err(e) = std::fs::write(&gen_path, generated) {
        panic!("cannot write {}: {e}", gen_path.display());
    }
}

/// Emit what this build is made from, which `src/version.rs` compiles
/// in: `VC_X1_COMMIT` and `VC_X1_STATE`, a commit and the state of
/// the source code relative to it, `clean`, `dirty`, or `unknown`.
///
/// - From `XTASK_BUILD_COMMIT` and `XTASK_BUILD_STATE` when set, which
///   every `cargo xtask` task that runs cargo passes, as the deprecated
///   `vc-x1 build` and `validate` do: `@-`'s commit, and whether `@`
///   held edits. A squash rewrites `@-`, so each build of a review
///   names the commit it was made from.
/// - Else from git's `HEAD`, which in a jj colocated repo is `@-`, so
///   a hand-typed `cargo build` or `cargo install` carries the commit
///   too, with `VC_X1_STATE=unknown`: whether `@` holds edits is a jj
///   question a build script cannot ask.
/// - Else nothing, as for a source package, which has no `.git`, and
///   the binary prints the plain version.
///
/// Cargo is told to rerun on each variable and on each git file read,
/// so the compiled-in commit follows `HEAD`. A file that does not
/// exist is never named, since cargo would rerun on every build.
fn emit_build_commit(manifest_dir: &str) {
    println!("cargo::rerun-if-env-changed=XTASK_BUILD_COMMIT");
    println!("cargo::rerun-if-env-changed=XTASK_BUILD_STATE");
    let passed = std::env::var("XTASK_BUILD_COMMIT")
        .ok()
        .filter(|c| git_head::is_commit_id(c));
    let (commit, state) = match passed {
        Some(commit) => {
            let state = match std::env::var("XTASK_BUILD_STATE").as_deref() {
                Ok("clean") => "clean",
                Ok("dirty") => "dirty",
                _ => "unknown",
            };
            (commit, state)
        }
        None => {
            let Some(git) = git_head::git_dir(Path::new(manifest_dir)) else {
                return;
            };
            let (commit, read) = git_head::head_commit(&git);
            for path in read.iter().filter(|p| p.exists()) {
                println!("cargo::rerun-if-changed={}", path.display());
            }
            match commit {
                Some(commit) => (commit, "unknown"),
                None => return,
            }
        }
    };
    println!("cargo::rustc-env=VC_X1_COMMIT={commit}");
    println!("cargo::rustc-env=VC_X1_STATE={state}");
}

/// Read the lock beside `Cargo.toml` and emit the version env var,
/// emit the build's commit, then generate the config schema from the
/// prototype.
fn main() {
    let manifest_dir = match std::env::var("CARGO_MANIFEST_DIR") {
        Ok(dir) => dir,
        Err(e) => panic!("CARGO_MANIFEST_DIR unset: {e}"),
    };
    generate_config_schema(&manifest_dir);
    emit_build_commit(&manifest_dir);

    let lock_path = Path::new(&manifest_dir).join("Cargo.lock");
    println!("cargo::rerun-if-changed={}", lock_path.display());

    let lock = match std::fs::read_to_string(&lock_path) {
        Ok(text) => text,
        Err(e) => panic!("cannot read {}: {e}", lock_path.display()),
    };
    match jj_lib_version(&lock) {
        Some(version) => println!("cargo::rustc-env=JJ_LIB_VERSION={version}"),
        None => panic!("no jj-lib package in {}", lock_path.display()),
    }
}
