//! The `[validate]`, `[build]`, `[install]`, and `[profile.*]` config
//! tables vc-x1 handed to the project at 0.85.25 with the commands
//! that read them, retired since, each still loading with a warning
//! naming what replaced it.

/// The deprecated tables, each by the prefix its keys carry, its
/// label, and the warning's tail, what to use instead.
const TABLES: &[(&str, &str, &str)] = &[
    (
        "validate.",
        "[validate]",
        "use `cargo xtask validate` instead, its lists in Cargo.toml's \
         `[workspace.metadata.xtask]`",
    ),
    ("build.", "[build]", "use `cargo xtask build` instead"),
    ("install.", "[install]", "use `cargo xtask install` instead"),
    (
        "profile.",
        "[profile.*]",
        "use Cargo's own `[profile.<name>]` in Cargo.toml instead, chosen by `cargo xtask \
         build --profile NAME`",
    ),
];

/// The label of the deprecated table `key` is in, `None` when it is
/// in none.
pub fn table_of(key: &str) -> Option<&'static str> {
    TABLES
        .iter()
        .find(|(prefix, _, _)| key.starts_with(prefix))
        .map(|(_, label, _)| *label)
}

/// The warning for the deprecated table `label`, one of
/// [`table_of`]'s, naming what to use instead.
pub fn table(label: &str) -> String {
    let instead = TABLES
        .iter()
        .find(|(_, l, _)| *l == label)
        .map_or("", |(_, _, r)| *r);
    format!("Deprecated `{label}`: {instead}")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each table's keys find it, any other key none, and each
    /// table's warning names what replaced it.
    #[test]
    fn a_table_is_found_by_its_keys() {
        assert_eq!(table_of("validate.full"), Some("[validate]"));
        assert_eq!(table_of("build.commands"), Some("[build]"));
        assert_eq!(table_of("install.dir"), Some("[install]"));
        assert_eq!(table_of("profile.dev.suffix"), Some("[profile.*]"));
        assert_eq!(table_of("version.file"), None);
        assert_eq!(table_of("repos.work"), None);
        assert_eq!(
            table("[build]"),
            "Deprecated `[build]`: use `cargo xtask build` instead"
        );
        assert!(table("[validate]").contains("`[workspace.metadata.xtask]`"));
        assert!(table("[profile.*]").starts_with("Deprecated `[profile.*]`: use Cargo's own"));
    }
}
