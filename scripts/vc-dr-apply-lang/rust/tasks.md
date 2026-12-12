| bump | sets the version in `Cargo.toml`, refreshes `Cargo.lock`, and removes the builds the old version left in `target/` ([Suffix scheme](agent-data/versioning.md#suffix-scheme)) | first, at each commit of a cycle | `cargo xtask bump next`, or `bump X.Y.Z` |
| validate | formats the code, runs the lints, and runs every test | before each review, and before every commit | `cargo xtask validate full` |
| validate smoke | runs `tests/smoke.rs`, the few tests that start the binary, when there is one | at the end of a run of edits | `cargo xtask validate smoke` |
| validate fast | runs the smoke, then the binaries' unit tests, changing no file | while a review iterates | `cargo xtask validate fast` |
| validate closing | runs validate's list in `dev`, then in `release` | at the closing | `cargo xtask validate full`, then `cargo xtask validate full --release` |
| run | builds the dev binary, then runs it with the arguments | to try the change | `cargo xtask run <args>` |
| install | builds the dev binary and installs it as `{name}-dev`, and with `--release` the release one as `{name}` | after each rung's commit, and with `--release` at Land | `cargo xtask install` |
| install review | builds the working copy now and installs it as `{name}-dev`, untested | before a diff is read, so the reviewer runs the diff's code | `cargo xtask install --build` |
