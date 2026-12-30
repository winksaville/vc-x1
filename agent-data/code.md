# Code conventions

Conventions for source code. Read this before writing code. The Rust-specific sections apply
wherever the medium is a Rust crate.

## Line width

Source lines, including doc comments and inline comments, wrap at the source width in prose.md's
[Line widths](prose.md#line-widths), which matches rustfmt's default `max_width`. The per-commit
flow's `cargo fmt` enforces it for code, and the same limit applies to the comment text it doesn't
reflow.

## Comments are prose

Doc comments and inline comments are prose and follow prose.md, its
[Semicolons](prose.md#semicolons) rule included: a commit that edits a source file makes that file's
comment semicolons owed, whole file, code spans and the code itself exempt, and the cycle pays them
in its penultimate rung, or its one commit when single-step, using the prose rule's joins (a period,
a comma with a conjunction, or a restructure). Files outside the cycle's diff are left alone, since
converting them is a sweep and sweeps are their own cycle.

## Doc comments on every file, function, and method

Every `.rs` file must begin with a `//!` module docstring. Every function and method must have a
`///` doc comment. Keep them brief: one sentence of purpose is often enough. The discipline is that
the comment exists, not that it be long. Doc comments follow the [Prose form](prose.md#prose-form)
shape (intro + bullets).

This is a deliberate override of the generic "write no comments" default that applies to inline `//`
comments. Doc comments on the module / item surface are expected, while inline explanatory comments
inside function bodies remain discouraged unless they capture a non-obvious WHY.

**Clap-derive args:** doc comments on `#[arg(...)]` fields drive `--help` output. Clap reflows by
default and collapses bullets into running prose. Add `#[arg(verbatim_doc_comment, ...)]` on any
field whose doc comment uses bullets so each `- ...` lands on its own line in the rendered help.

## `// OK: ...` comments on `unwrap*` calls (Rust)

([why](rationale.md#-ok--comments-on-unwrap-calls-rust))

The default in non-test code is to **not** use `.unwrap()`, `.expect(...)`, or the
`.unwrap_or*(...)` siblings. Prefer a shape that doesn't need them (`match`, `if let`, slice
patterns, infallible-by-construction APIs), which is usually also the clearer code. This is a lean,
not a ban: some sites are legitimately best expressed with one. Two kinds of risk, both in scope:

- `.unwrap()` / `.expect(...)`: a panic path.
- `.unwrap_or(...)` / `.unwrap_or_default()` / `.unwrap_or_else(...)`: no panic, but a silently
  substituted value that can hide a wrong result.

When one is used, three obligations attach:

- A trailing `// OK: ...` comment justifying why the call is acceptable:
  - `// OK: <specific reason>`: document the real precondition, invariant, or domain reason.
    Preferred whenever the reason isn't self-evident.
  - `// OK: obvious`: the default is self-evident from context (e.g.
    `desc.lines().next().unwrap_or("")`, where an empty desc gives an empty title).
  - Bare `// OK` is not used (reads like a truncated comment). Abbreviations (e.g. `SE`) are not
    used because they require a decoder ring for readers seeing the code out of context.
- **Alert the user in conversation** when introducing one, so the site gets reviewed and appropriate
  uses are learned. Don't let it ride in silently on a larger diff.
- For `.unwrap()` / `.expect(...)`, an `#[allow(...)]` at the site when the crate enables the
  project-wide lints in `Cargo.toml`, the recommended base:

  ```toml
  [lints.clippy]
  unwrap_used = "warn"
  expect_used = "warn"
  ```

  Every panicking site is then opt-in and visible in the diff, and clippy (in the per-commit flow)
  catches any that slip through. A crate without the lints owes the comment and the alert alone,
  and the `#[allow]` returns with the lints. The `_or*` siblings have no clippy lint. They are
  covered by the comment convention and the conversational alert.

```rust
let max = stderr_level.unwrap_or(LevelFilter::Info); // OK: default verbosity when -v/-vv absent
let first_line = desc.lines().next().unwrap_or("");  // OK: obvious

match matches.len() {
    1 => {
        #[allow(clippy::unwrap_used)]
        // OK: `1 =>` arm guarantees matches.len() == 1
        Ok(TitleMatch::One(matches.into_iter().next().unwrap()))
    }
    // ...
}
```

Tests (`#[cfg(test)]`) are exempt, since panicking on setup failure is the correct test behavior.

## vc-x1's command shape

How vc-x1's own commands are named and read in their help, the help's part kept by the tests over
the command tree in `src/main.rs`.

- A command is a noun and its verbs, `todo check`, `desc fix`, `symlink create`. A bare noun is
  refused, clap listing its verbs.
  - One on the workspace as a whole, or on its commits, is a plain verb: `check`, `clone`, `init`,
    `sync`, `push`, `list`, `show`, `merge`, `squash`, and `lookup`. Most are names that `git` and
    `jj` users know.
  - One that only prints the thing it names is the noun alone: `status`, `version`, `chid`, and
    `agent-session`.
  - No name joins two words by a hyphen, except where the noun itself has one, as `agent-repo` does.
    A verb that does more takes a flag, `squash --push`.
  - A new check of a noun is its `check`, and a line in `src/check.rs`, so `vc check` runs it.
- The help lists each command's subcommands and options alphabetically, `help`, `-h`, and `-V`
  last, set once over the whole tree, so a new option takes its place with nothing to declare.
- A `--scope`'s help names the scopes the command takes, each long and short, `w|work`, and clap's
  `[possible values: ...]`, which repeats them without the short forms, is hidden.
- An option that may be given more than once opens its help with "Repeatable:", or "Repeatable, or
  a comma-separated list:" when a value also splits at commas, since clap's `<VALUE>` column shows
  no `...` for it.
- A retired spelling goes outright, a typed one getting clap's own error, the task commands' kept
  refusals aside until the members adopt.
- An optional value is a flag, `-r REVSET` for one. The files that a `check` reads are the
  exception, a positional that takes several and has a default: `markdown check [PATH]...`,
  `todo check [PATH]...`, and `config check [PATH]...`.
- A value the command cannot run without is a positional, even when a config key or the workspace
  can supply it. clap sees an `Option` when a fallback exists, so it is easy to make it a `--flag`,
  but the user still has to give it whenever the fallback is missing. A fallback is added only when
  it is needed, since one operand filling a side by guessing is hard to read: `agent-files diff A B`
  and `copy SRC DST` take both directories every time.
  - The text of a description is the exception. It is always `--title` and `--body`, required or
    not, in every command that takes one: `cycle plan start --title`. A positional says which thing
    the command acts on, and these are what it writes there.
- A command does not guess. When it lacks the information to act, it refuses, suggests what to type,
  and lets the user decide. A wrong guess is found late, after work is built on it.
  - The suggestion is an option the user can paste, `--title "feat: one rung"` for one. When there
    are several choices, the refusal lists them.
  - When only one answer is possible, the command acts and says what it did. Asking then is as wrong
    as guessing.
- `--yes` and `--force` do different jobs, and a command uses each for its own job only:
  - `--yes` is for a command that asks a y/n question. It answers the question, so the command
    does not stop to ask.
  - `--force` is for a command that refuses and asks nothing. It gets past the refusal.
  - A refusal's message names the flag that gets past it, or the refusal has none.
  - Some commands break this today. `cycle close --squash` uses `--yes` to get past a refusal, for
    one. The Todo **fix: --yes answers a prompt, and --force gets past a refusal** changes them,
    and a new command follows the rule from the start.

## vc-x1's config compatibility

([why](rationale.md#vc-x1s-config-compatibility))

A new vc-x1 works with an old config. A breaking change to a config key ships with a path from the
old form to the new that is easy and safe, and that needs the latest vc-x1 alone.

- A renamed key is read under its old name, with a warning that gives the new one. The file is never
  changed. A rename is a line in `RENAMED`, and a reshaped table a function beside it, in
  `src/config_renames.rs`.
- A change that can't be handled that way, a value that now means something else for one, has its
  own path designed before it ships.
- A cycle after which an older vc would misread a config raises `FORMAT` in `src/min_version.rs` to
  its own version, so the older one refuses the file by its `config.min-vc-version`. A key that is
  added does not raise it. No test finds a change that should have.
- A removed key is reported by `config check` as unknown, and stops nothing.
- How far back: version X.Y reads a config written by any version in the last 10 minors, or released
  in the last year, whichever reaches further back.
  - Patch releases don't count. A key renamed in 0.87.7 is read under its old name through 0.97.*,
    and longer when the year has not passed.
  - The first release of a major counts back through the last minors of the major before, and the
    whole major reads what its first release did. When 0.98 is the last 0.x, every 1.* reads from
    0.88 on.
- After that the old name is refused, with a message that gives the new one, and never ignored.
- It starts with 0.87.7, and reaches back to the `[workspace]` table that `[repos]` replaced at
  0.76.0, read as `[repos]` from where its file is.
