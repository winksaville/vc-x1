# Agent-files size

The line count of the agent-files, one row per landing that changed them, so the set's size is
tracked over time. A cycle that leaves the agent-files untouched adds no row, since a row saying
the count did not move records nothing. Smaller is the quasi-goal: a rule stated once is shorter
than a rule stated three times, and a shrinking count is evidence the set is converging, while a
growing one is a prompt to ask what arrived as a paragraph that should have been a line. The count
is not a rule, and a rule is never cut to move it.

A finding from the proposal cycle (2026-08-27), for whoever next tries a cut: a draft that cut
AGENTS.md from 370 to 320 lines with every rule kept found that the remaining bulk is the rules
themselves, so a further cut has to cut rules, and that is a convention decision, not an edit.

The count is `wc -l` over `AGENTS.md` and `agent-data/*.md`, the total leaving out
`rationale.md`, taken at the close-out of a cycle that changed an agent-file and recorded here as
the closing rung's last edit, with the cycle title as the row's label. `rationale.md` is out of the
total because it is the rules' why and grows with every rule that gains one, so a rule gaining a
why does not read as the set growing. Rows before v0.2.5 counted it. `custom.md` is left out since
**fix: two refusals read right, size skips custom.md** (2026-12-11), one workspace's overrides and
often untracked, so counting it mixed one machine's file into the set's number. Rows before it
counted it.

`vc agent-files size` takes the count and slides the per-file table, a new leftmost column in
and the oldest out. It is dry-run by default and `--no-dry-run` writes the file, `--label=TEXT`
names a column the set's version file cannot, and the `## Counts` row above stays a hand's work,
since its note is prose.

## Counts

| Landed | Cycle | Files | Lines | Note |
|---|---|---|---|---|
| 2026-08-25 | docs: the family agent-files proposal opening | 10 | 2205 | vc-x1's set |
| 2026-08-27 | docs: sync the agent-files to zc-ring-x1's set | 12 | 2822 | two files back, 863 |
| 2026-08-28 | docs: the family agent-files proposal | 11 | 2126 | cycle-checklists and cycle-protocol folded into AGENTS.md, commit-model added |
| 2026-08-31 | docs: point custom.md at the messages repo | 11 | 2127 | the messaging line replaces custom.md's `_None._` |
| 2026-08-31 | agent-files(adoption): from iiac-perf, zc-ring-x1, 2026-08-31 | 10 | 2109 | iiac-perf's set verbatim, messaging.md out |
| 2026-08-31 | agent-files(proposal): to iiac-perf, zc-ring-x1, 2026-08-31 | 10 | 2158 | the commit-vocabulary section and its rationale, declared types in |
| 2026-09-01 | agent-files(proposal): v0.1.0 | 10 | 2230 | the set's version and its rationale, titles by version, the empty version file uncounted |
| 2026-09-04 | agent-files(adoption): v0.2.0 | 10 | 2231 | iiac-perf's set verbatim: `## Closed` last in the Todo format list, `# References` named, the re-pack parenthetical dropped |
| 2026-09-04 | agent-files(proposal): v0.2.1 | 10 | 2238 | the agent-repo's directory comes from `.vc-config.md` at six sites, and the `ochid:` trailer's `/.claude` says at first use that it is a label and not one |
| 2026-09-04 | agent-files(proposal): v0.2.2 | 10 | 2255 | iiac-perf's notes on v0.2.1 plus wink's: the citation names the work-repo's config, the label rule keeps one home, the `[repos]` specimen says which cell the project chooses, and the `ochid:` prefix names a side rather than a path, and both repos are located by the `[repos]` entry that resolves home rather than by a literal directory |
| 2026-09-07 | agent-files(adoption): v0.2.3 | 10 | 2315 | iiac-perf's set verbatim by `vc-x1 agent-files copy`: eight rules corrected where they live with a why each in `rationale.md`, the dual-repo model as two definitions, the agent-files version tending to the patch, and the heading and term renamed "Agent-files version" |
| 2026-09-11 | agent-files(proposal): v0.2.4 | 10 | 2315 | the messaging pointer in `custom.md` names Pending instead of an inbox, one clause reworded on one line, so the count holds |
| 2026-09-16 | agent-files(adoption): v0.2.5 | 9 | 1774 | zc-ring-x1's proposal verbatim: a size row only when an agent-file changed, with its why, and `rationale.md` out of the count, so the files drop to 9 and the total loses its 543 lines |
| 2026-09-27 | agent-files(proposal): v0.2.6 | 9 | 1773 | the In Progress block's ladder moves below the Deliberation and heads the rung subsections, so the `Ladder details` heading goes and the specimen loses two lines |
| 2026-10-09 | agent-files(proposal): v0.2.7 | 9 | 1802 | `## Acquaint` in AGENTS.md, a session's first steps in order with a repo check of four findings, and its line in the rules index |
| 2026-10-11 | docs: a session takes the workspace lock at acquaint | 9 | 1810 | the lock line in `custom.md`, first in its list, eight lines and no change to the set |
| 2026-10-11 | docs: the session lock is settled as flock | 9 | 1811 | the lock line in `custom.md` loses its link and gains the resumed session's case, one line more and no change to the set |
| 2026-10-13 | docs: turn off the session lock | 9 | 1804 | the lock line in `custom.md` becomes an entry saying the lock is off and where the instruction is kept, seven lines fewer and no change to the set |
| 2026-10-13 | agent-files(proposal): v0.2.8 | 10 | 1873 | `## Sync` in AGENTS.md, one command at acquaint, opening, and Land, with its line in the rules index and a first step in Opening, an adoption as a copy and a check in `versioning.md`, the messages repo's fetch in `custom.md`, and a tenth file, `session-lock.md`, the lock's instruction for the family to decide on, 45 lines |
| 2026-10-15 | docs: the session lock moves to the README | 10 | 1871 | the entry saying the lock is off leaves `custom.md`, the README pointing at the set's instruction instead, two lines fewer and no change to the set |
| 2026-10-15 | agent-files(proposal): v0.2.9 | 10 | 1879 | the per-rung flow gains a step 0 sync, required at the opening and the closing, and the Validate step's rule that a failure is read before validation runs again, with Sync's moments and the rules index line to match, 8 lines |
| 2026-10-27 | feat: a hook enforces the shell rules | 10 | 1854 | from v0.3.0's 1841: Acquaint's Hooks step, Exit status as one form, a Hooks bullet, and two lines in the rules index, 13 lines, the four `.sh` files in `agent-data/` uncounted as the count is of `.md` |
| 2026-10-27 | feat: push, commit, and squash-push take flags only | 10 | 1855 | the per-rung flow's commit step and At rest's squash-push in AGENTS.md, and jj.md's push section, brought to `commit -s b`, `squash-push -s a`, and the flags, 1 line |
| 2026-10-27 | feat: the other commands take flags only | 10 | 1855 | versioning.md's adoption names `agent-files copy --from` and `diff --from`, rewrapped to the same length, and hooks.sh's guard test `install --dev`, uncounted as the count is of `.md`, no change |
| 2026-10-27 | feat: build, install, and run take --profile | 10 | 1855 | hooks.sh's guard test names `install --profile dev`, uncounted as the count is of `.md`, no change |
| 2026-11-04 | feat: test repos, vc-dr-apply, and the v0.3.1-(0,1,2) agent-files | 10 | 1839 | the drafts `v0.3.1-0` to `-2`: `-0` adopted whole, then the user deciding when each side commits and publishes, a new repo starting from an adopter's working copy, the dev-build choice, the record back in `TODO.md` with `zTOC.md` holding the one ladder, 16 lines fewer |
| 2026-11-10 | chore: complete vc-x1, ready for vc-x2 | 10 | 1877 | the drafts `v0.3.1-3` to `-7`: `orepo:` in place of `ocid:` and `pcid:` with squash-push the clean-up, no push forced without asking, a rung committed as a pair, no trunk and the Target named by `--onto`, and `vc-x1 open` making the cycle's bookmark first, 38 lines more |
| 2026-11-16 | fix: a cycle commit marks no rung current | 10 | 2016 | the draft `v0.3.1-14`, a dead-end's one kept change: `jj.md` names `jj diff --tool meld` for a side-by-side review, 5 lines more |
| 2026-11-16 | docs: CONTRIBUTING.md names the project's tasks | 10 | 2018 | the draft `v0.3.1-15`: `AGENTS.md` gains `## CONTRIBUTING.md`, required, with its rule, its Terminology lines, and the acquaint's link, 16 lines, and `custom.md` gives the project's items to `CONTRIBUTING.md` and drops its long-output list, 14 fewer |
| 2026-11-23 | feat: one cycle flow, plan, rungs, close | 10 | 2066 | the draft `v0.3.1-17`: the per-rung flow starts a rung by `rung next` and ends it by `rung commit`, the shape is said by the stage that ends the cycle, the plan is started and committed, and every stage is a subcommand, `AGENTS.md` 13 lines more, `cycle-model.md` 3, and `jj.md` 2, from the last column's 2034; `custom.md` is local and untracked, so its 24 where that column read 10 is this machine's copy, no cycle's change |
| 2026-11-25 | feat: the new cycle flow | 10 | 2072 | the draft `v0.3.1-18`: `cycle close` says the shape, a trapezoid on a named target by default, `--linear`, or `--squash`, a closed draft converted, a single-step the plan, one rung, and `close --squash`, and informal commits a run on one bookmark, `AGENTS.md` 5 lines more and `jj.md` 1, from the last column's 2066 |
| 2026-11-27 | feat: a link stays on one line | 10 | 2067 | the draft `v0.3.1-19`: a link stays on one line, a style, `prose.md` 6 lines more and the set re-wrapped to it, `AGENTS.md`, `jj.md`, `notes.md`, and `versioning.md` 1 each; `custom.md`'s 9 where the last column read 24 is this machine's local cleanup at acquaint, no cycle's change, so the set less `custom.md` is 10 more, 2058 from 2048 |
| 2026-11-28 | feat: every required argument is a positional | 10 | 2067 | the draft `v0.3.1-20`: `-s` takes a default and the agent names it anyway, reworded in place, the examples naming the positionals and `bookmark delete --push` in place, so no line moves, and its why 6 lines in `rationale.md`, out of the total |
| 2026-11-29 | feat: a cycle pushes each rung by default | 10 | 2085 | the draft `v0.3.1-21`: a draft push per commit is the default, `AGENTS.md` 15 more for the section's local bend, the commit's approval covering its push, and the hard stop scoped to the Land's publish, `jj.md` 3 more, and its why 18 lines in `rationale.md`, out of the total |
| 2026-11-29 | fix: a local Land leaves both repos on the target | 10 | 2097 | the draft `v0.3.1-22`: a Land moves the agent `main` to the tip's partner and puts an empty work `@` on the landed commit, `jj.md` 2 more and `AGENTS.md` 1, and a cycle runs its own dev build, strongly recommended, the Dogfood rule in the Rules index and `versioning.md`, `AGENTS.md` 4 more and `versioning.md` 5, and its why 9 lines in `rationale.md`, out of the total |
| 2026-11-29 | fix: cycle land lands on a target only ahead of origin | 10 | 2101 | a local change on the draft `v0.3.1-22`, its column updated in place: `jj.md`'s Land sequence says a target only ahead of its `origin` is landed on, and behind, diverged, or absent refused, 4 lines more |
| 2026-12-02 | feat: push only publishes | 10 | 2119 | the draft `v0.3.1-23`: a push only sends bookmarks, "clean" at rest is the work `@` alone, and the agent names what it pushes, `AGENTS.md` 6 more, and `jj.md` 11 more for what a push does, a body as wrapped paragraphs, the Land's publish with no fold, and `REV` and `REVSET` defined; `custom.md`'s 10 where the last column read 9 is this machine's local file, no cycle's change, and the why 6 lines in `rationale.md`, out of the total |
| 2026-12-04 | feat: validate by phase, install apart from Land | 10 | 2130 | a local change on the draft `v0.3.1-23`, its column updated in place: the Land is sync, integrate, and publish, install a task of its own after it from the build validate closing passed on, Close-out gaining an Install step, and the steps reflowed, `AGENTS.md` 10 more, `jj.md` the same length, and `versioning.md` 1, and the why 6 lines in `rationale.md`, out of the total |
| 2026-12-07 | feat: cycle ff is the step | 10 | 2170 | the draft `v0.3.1-24`: a rung is reviewed as a local commit, the per-rung flow's steps 4 to 7 rewritten for `rung commit`, `rung squash`, and the approval as the draft push, `AGENTS.md` 10 more, `commit-model.md` 23 for the solution's list, a local trial with `prose.md`'s 5, and `cycle-model.md` 2 for the markers, and the why 14 lines in `rationale.md`, out of the total |
| 2026-12-07 | docs: a fix is reviewed before its squash | 10 | 2182 | the draft `v0.3.1-25`: a fix after a rung's first review commit is read as its diff before its squash, then tested, the per-rung flow's steps 4 to 6, `AGENTS.md` 5 more; `custom.md`'s 7 more, its Local paths, is this machine's local file, no cycle's change, and the why 7 lines in `rationale.md`, out of the total |
| 2026-12-07 | docs: a cycle is a list of commands, each linked to its definition | 10 | 2214 | the draft `v0.3.1-26`: `AGENTS.md`'s Recipes, a bulleted list of commands per cycle shape, each defined by its `--help`, and its line in the Rules index, 32 more; the why 10 lines in `rationale.md`, out of the total, which also corrects two retired command names |
| 2026-12-09 | agent-files(proposal): v0.3.1 | 10 | 2238 | the bare `v0.3.1`, the drafts `v0.3.1-27` to `-34` in one column: the rules not yet written, the continuation notes empty at a closing, `custom.md` committed or ignored, `cycle retitle`, the Set by `init --from`, and vc-x1, then jj, never git, and a rung's diff read before its commit, `AGENTS.md` 7 more, `prose.md` 9 for a term defined once, `jj.md` 7, `notes.md` 1; the whys 33 lines in `rationale.md`, out of the total |
| 2026-12-11 | chore: retirements, help, and code spans | 9 | 2246 | the bare `v0.3.2`, bumped at the closing outside a proposal cycle: `custom.md` no longer counted, one workspace's file, so the files are 9 and the set less its 17 lines 2221 at `v0.3.1`, then `code.md` 17 more for vc-x1's command shape, `prose.md` 6 for a code span on one line, and `AGENTS.md` 2 for the dev build installed before a review, 25 in all; the why 6 lines in `rationale.md`, out of the total |
| 2026-12-13 | agent-files(proposal): v0.3.3 | 9 | 2246 | the bare `v0.3.3`: a cycle's bookend suffixes in parentheses, reworded in place, so no line moves, and its why 5 lines in `rationale.md`, out of the total |
| 2026-12-14 | fix: what adopting v0.3.3 found | 9 | 2238 | the bare `v0.3.4`: acquaint names the `vc-x1` the set needs, the set's titles are `chore(agent-files): adopt` and `propose`, and project-declared types are gone, prose.md 9 lines shorter |
| 2026-12-18 | feat: breaking config changes | 9 | 2305 | still `v0.3.4`, changed locally: Plain English, an experiment, 35 lines in prose.md, vc-x1's config compatibility, 28 in code.md, and the `repos` keys renamed in AGENTS.md and jj.md |
| 2026-12-21 | fix: retitle re-describes the agent partner too | 9 | 2354 | still `v0.3.4`, changed locally: Plain English gains eight bullets, 29 lines in prose.md, the `--yes` and `--force` rule, 8 in code.md, and Pair, Partner, and one description per pair, 12 in AGENTS.md, with the retitle's wording in Close-out |
| 2026-12-21 | feat: a bookmark marks a cycle's opening | 9 | 2384 | still `v0.3.4`, changed locally: a cycle's two bookmarks, OBM and CBM, 12 lines in AGENTS.md and 15 in jj.md, and a bookend's suffix a convention, 2 in prose.md and 1 in notes.md |
| 2026-12-22 | feat: change any rung's description | 9 | 2401 | still `v0.3.4`, changed locally: `rung describe` and a work `@` described from its rung's start, 10 lines in AGENTS.md, 4 in jj.md, and 3 in code.md for a description's `--title` and `--body` |
| 2026-12-23 | feat: cleanups before agent-files v0.3.4 | 9 | 2403 | still `v0.3.4`, changed locally: every commit is a node and none is "not committed", 2 lines in jj.md, reworded in place in AGENTS.md, cycle-model.md, and versioning.md; the why 5 lines in `rationale.md`, out of the total |
| 2026-12-25 | feat: cycle close takes and changes any shape | 9 | 2437 | still `v0.3.4`, changed locally: a script says its progress, a bare `cycle close`, and a closed draft that changes shape, 13 lines in AGENTS.md and 6 in jj.md; the why 17 lines in `rationale.md`, out of the total |
| 2026-12-25 | feat: rung stop can set the edits aside | 9 | 2439 | still `v0.3.4`, changed locally: a rung's edits set aside by `rung stop --aside`, in Recipes and Unplanned work of AGENTS.md and in jj.md; the why in `rationale.md`, out of the total |
| 2026-12-25 | chore(agent-files): propose v0.3.4 | 9 | 2439 | the bare `v0.3.4`: the oldest `vc-x1` the set needs is 0.87.19, reworded in place in AGENTS.md, so no line moves |
| 2026-12-28 | feat: the command is named vc | 9 | 2442 | the draft `v0.3.5-0`: the commands are `vc`, and the set needs 0.87.22, each reworded in place, and 3 lines in code.md for when a config's lowest `vc` goes up; the why 5 lines in `rationale.md`, out of the total |
| 2026-12-29 | fix: every ochid trailer is read and repaired | 9 | 2442 | the draft `v0.3.5-1`: `desc fix` for `fix-desc`, and the set needs 0.87.23, each reworded in place, so no line moves |
| 2026-12-29 | chore(agent-files): the set carries no hooks | 9 | 2434 | the draft `v0.3.5-2`: Acquaint's Hooks step and the Hooks practice go, 8 lines in AGENTS.md; the why 8 lines less in `rationale.md`, out of the total |
| 2026-12-30 | feat: a command is a noun and its verbs | 9 | 2449 | the draft `v0.3.5-3`: the commands' new names, and the set needs 0.87.25, reworded in place; when a command is a noun or a verb, 12 lines in code.md, and the form `todo check` checks, 3 in notes.md |
| 2026-12-30 | feat: small changes before the agent-files proposal | 9 | 2457 | the draft `v0.3.5-4`: the set's version and the `vc` it needs in one file, 5 lines in versioning.md, and the full validation before a review, 3 in AGENTS.md; the why 14 lines in `rationale.md`, out of the total |
| 2026-12-30 | fix: --yes answers a prompt, and --force gets past a refusal | 9 | 2457 | the draft `v0.3.5-5`: `--force` for `cycle close --squash`, and the set needs 0.87.27, each reworded in place |

Per file for three versions of the set, newest on the left, the window sliding at each new version
so the earlier history is in the commits. A draft takes the column of the draft before it, so beside
the newest are the last two that were finished. A column is labeled by the set version it carries, the
landings before the set was versioned relative to the first version (`- v0.1.0` one before it,
`-- v0.1.0` two before), and a landed local change updates the newest column in place and has
its own row above. A cell in angle brackets, `<543>`, is a file the total leaves out, shown so a
reader sees what it costs, and an empty cell is a file that was not in the set that landing.

| File | v0.3.5-6 | v0.3.5-5 | v0.3.4 |
|---|---:|---:|---:|
| AGENTS.md | 744 | 744 | 749 |
| agent-data/code.md | 166 | 166 | 151 |
| agent-data/commit-model.md | 64 | 64 | 64 |
| agent-data/cycle-model.md | 146 | 146 | 146 |
| agent-data/jj.md | 399 | 399 | 399 |
| agent-data/notes.md | 200 | 198 | 195 |
| agent-data/prose.md | 484 | 484 | 484 |
| agent-data/rationale.md | <1123> | <1123> | <1113> |
| agent-data/session-lock.md | 43 | 43 | 43 |
| agent-data/versioning.md | 213 | 213 | 208 |
| total | 2459 | 2457 | 2439 |
