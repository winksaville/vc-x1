# The revset language vc-x1 accepts

A revset is jj's notation for a set of commits. `-r`/`--revision <REVSET>` on `list`, `show`,
`desc show`, `chid`, `desc check`, and `desc fix` takes one and hands it to jj as written, so what
`vc-x1 list -r` prints is what `jj log -r` selects. This file is the short course: the operators,
a way to picture them, examples run in this repo, and how-tos. jj's own reference is the
authority, `jj help -k revsets`.

- [The names](#the-names)
- [The operators](#the-operators)
- [The picture: turn the REVSET notation 90 degrees](#the-picture-turn-the-revset-notation-90-degrees)
- [The example graph](#the-example-graph)
- [Each operator, run](#each-operator-run)
- [A fork: what `X..` takes in](#a-fork-what-x-takes-in)
- [Counts: `-n`, and a depth in the revset](#counts--n-and-a-depth-in-the-revset)
- [How-tos](#how-tos)
- [The notation through 0.87.7](#the-notation-through-0877)

## The names

- `X` and `Y` here are any one commit: a change id or a commit id, or a prefix of one that is
  unambiguous, a bookmark's name, or one of the names below.
- `@` is the working copy, `@-` its parent, and `@--` the parent of that.
- `root()` is the empty commit every repo starts from, the oldest ancestor of every commit.
- A revset needs quotes on the command line only when it holds a character the shell takes for
  its own: `|`, `&`, `~` at the start of a word, a parenthesis, or a space. So `-r main..@` is
  typed bare and `-r 'mine() & ::@'` is quoted. The examples here quote all but a lone name, which
  is always safe.

## The operators

| Form | Equal to | What it selects | Ends |
|------|----------|-----------------|------|
| `X` | | `X` alone, whatever `-n` is | |
| `::X` | `ancestors(X)` | `X` and every ancestor of it | `X` in |
| `X::` | `descendants(X)` | `X` and every descendant of it | `X` in |
| `X::Y` | `X:: & ::Y` | The commits on a path from `X` to `Y`, and none when `X` is no ancestor of `Y` | Both in |
| `X..Y` | `::Y ~ ::X` | The ancestors of `Y` that are no ancestors of `X` | `Y` in, `X` out |
| `..X` | `::X ~ root()` | `X` and every ancestor of it but `root()` | `X` in |
| `X..` | `~::X` | Every visible commit that is no ancestor of `X` | `X` out |
| `X-` | `parents(X)` | The parents of `X`, two for a merge | `X` out |
| `X+` | `children(X)` | The children of `X` | `X` out |
| `A \| B` | | The commits in `A` or in `B` | |
| `A & B` | | The commits in both | |
| `A ~ B` | | The commits in `A` that are not in `B` | |

- `::` in `X::Y` is the set of commits between `X` and `Y`, and it includes both.
- `..` in `X..Y` is the ancestors of `Y` less the ancestors of `X`. It includes `Y` and not `X`,
  and does not need `X` and `Y` to be related. It is "what `Y` has that `X` lacks", which is why
  `main..@` is a cycle's commits.
- `X..` is not `X::`. It takes in every branch that `X` is not part of, as
  [A fork](#a-fork-what-x-takes-in) shows.
- A set that is empty is a note and a success, `warn: list: the revset '...' has no commits`. A
  name jj cannot resolve is jj's error.

## The picture: turn the REVSET notation 90 degrees

A revset is written left to right, the older end on the left. A list is printed top to bottom, the
newest commit first. Turn the left/right REVSET notation 90 degrees counter-clockwise and the two
agree:

- Commits to the right/up are the descendants, with `@` at the top.
- Commits to the left/down are the ancestors, with `root()` at the bottom.

So:

- `::X` has its colons on the left of `X`, after the 90 degree turn the colons are below, indicating
  `X` and older.
- `X::` has its colons on the right, after the 90 degree turn the colons are above, indicating
  `X` and newer.
- `X::Y` has `X` on the left (bottom) and is the oldest commit and `Y` on the right (top) is the
  newest commit.

## The example graph

The examples run in this repo, on commits that are on `main`, so a clone prints the same lines.
They use one landed cycle, **fix: what adopting v0.3.3 found**, as `jj log` draws it:

```
◆    wyyszooo fix: what adopting v0.3.3 found (closing)
├─╮
│ ◆  vrpzsxpo docs: the agent-files name the vc-x1 they need
│ ◆  pvzlwuwp fix: agent-files size keeps the last count
│ ◆  zmxustoy fix: validate fast runs a library's tests
│ ◆  qzmksuzt fix: a refused push says what was refused
│ ◆  qtppuwvx fix: a config key set twice is refused
│ ◆  llwzpvpv fix: what adopting v0.3.3 found (opening)
├─╯
◆  ykwnoouq docs: the README links its update steps
◆  kqnnxywm docs: updating other repos, and adoption Todos
```

- `wyyszooo` is the merge that closed the cycle. Its two parents are `ykwnoouq`, where the cycle
  started, and `vrpzsxpo`, the cycle's last rung.
- `ykwnoouq` has two children, the opening `llwzpvpv` and the merge.
- A line `vc-x1 list` prints is jj's symbol for the commit, `@`, `◆` immutable, or `○`, a `*` when it
  is not pushed, then the
  change id, the change id of the commit's partner in the agent-repo, and the title, a bookmark's
  name before the title when one is on the commit, and `(empty)` when the commit changes no file.

## Each operator, run

One commit, and `-n` does not add to it:

```
$ vc-x1 list -r wyyszooo -n 5
  CHID          OCHID                  TITLE
◆ wyyszooowsxq  wnpullrvutml           fix: what adopting v0.3.3 found (closing)
```

`::X`, the ancestors, capped by `-n` at the newest three:

```
$ vc-x1 list -r '::wyyszooo' -n 3
  CHID          OCHID                  TITLE
◆ wyyszooowsxq  wnpullrvutml           fix: what adopting v0.3.3 found (closing)
◆ vrpzsxpozpkt  lkyvywnmlsov           docs: the agent-files name the vc-x1 they need
◆ pvzlwuwpptor  zzkunryxumuk           fix: agent-files size keeps the last count
```

`X::Y`, both ends in. It is eight commits: where the cycle started, its six commits, and the merge:

```
$ vc-x1 list -r 'ykwnoouq::wyyszooo'
  CHID          OCHID                  TITLE
◆ wyyszooowsxq  wnpullrvutml           fix: what adopting v0.3.3 found (closing)
◆ vrpzsxpozpkt  lkyvywnmlsov           docs: the agent-files name the vc-x1 they need
◆ pvzlwuwpptor  zzkunryxumuk           fix: agent-files size keeps the last count
◆ zmxustoykomn  rnmzlzmvmssl           fix: validate fast runs a library's tests
◆ qzmksuztpoxz  yztyslwmzzxx           fix: a refused push says what was refused
◆ qtppuwvxuxzo  nyktmxyxoulq           fix: a config key set twice is refused
◆ llwzpvpvwyuo  zvmozosknukn           fix: what adopting v0.3.3 found (opening)
◆ ykwnoouqlwnx  ztnmlppzoyvk           docs: the README links its update steps
```

`X..Y`, the same with `X` left out, seven commits. This is the cycle and nothing else:

```
$ vc-x1 list -r 'ykwnoouq..wyyszooo'
  CHID          OCHID                  TITLE
◆ wyyszooowsxq  wnpullrvutml           fix: what adopting v0.3.3 found (closing)
◆ vrpzsxpozpkt  lkyvywnmlsov           docs: the agent-files name the vc-x1 they need
◆ pvzlwuwpptor  zzkunryxumuk           fix: agent-files size keeps the last count
◆ zmxustoykomn  rnmzlzmvmssl           fix: validate fast runs a library's tests
◆ qzmksuztpoxz  yztyslwmzzxx           fix: a refused push says what was refused
◆ qtppuwvxuxzo  nyktmxyxoulq           fix: a config key set twice is refused
◆ llwzpvpvwyuo  zvmozosknukn           fix: what adopting v0.3.3 found (opening)
```

`X::Y` written the wrong way round, the newer commit first, is empty:

```
$ vc-x1 list -r 'vrpzsxpo::ykwnoouq'
warn: list: the revset 'vrpzsxpo::ykwnoouq' has no commits
```

`X-`, the parents, two for the merge:

```
$ vc-x1 list -r 'wyyszooo-'
  CHID          OCHID                  TITLE
◆ vrpzsxpozpkt  lkyvywnmlsov           docs: the agent-files name the vc-x1 they need
◆ ykwnoouqlwnx  ztnmlppzoyvk           docs: the README links its update steps
```

`X+`, the children, two where the cycle forked from the line:

```
$ vc-x1 list -r 'ykwnoouq+'
  CHID          OCHID                  TITLE
◆ wyyszooowsxq  wnpullrvutml           fix: what adopting v0.3.3 found (closing)
◆ llwzpvpvwyuo  zvmozosknukn           fix: what adopting v0.3.3 found (opening)
```

`..X` is `::X` without `root()`, so the difference of the two is the root commit, which has the
change id of all `z` and no description:

```
$ vc-x1 list -r '::wyyszooo ~ ..wyyszooo'
  CHID          OCHID                  TITLE
◆ zzzzzzzzzzzz                         (empty) (no description set)
```

The old both-sides form is jj's syntax error:

```
$ vc-x1 list -r '..@..'
error: (.):  --> 1:4
  |
1 | ..@..
  |    ^---
  |
  = expected <EOI>, `-`, `+`, `|`, `&`, or `~`
error: 1 repo(s) had errors
```

## A fork: what `X..` takes in

On `main` every merge closes a cycle that started on `main`, so `X::Y` and `X..Y` differ there by
`X` alone, as above. They differ by more where two lines fork and neither holds the other. This
repo has such a fork only in the workspace it is developed in, so the commits below are in no
clone and the commands print nothing there: `marker-plan` is a local bookmark on work set aside,
a child of `qvoqxksy`, and the cycle that wrote this file opened on the same commit.

```
$ vc-x1 list -r 'descendants(qvoqxksy, 2)'
  CHID          OCHID                  TITLE
○ vnvvurpnxqvx  rurzpmrmwryx           feat: vc-x1 accepts jj's revset language (opening)
○ vrtlsxsmpoqs                         marker-plan | wip: the marker cycle's plan, set aside
◆ qvoqxksysnvy  mnzvyyuqsotw           main | docs: bookmark list joins the cycles before v0.3.4
```

Neither child is an ancestor of the other, so there is no path between them and `::` is empty:

```
$ vc-x1 list -r 'marker-plan::vnvvurpn'
warn: list: the revset 'marker-plan::vnvvurpn' has no commits
```

`..` is a subtraction and asks for no path. It is what `vnvvurpn` has that `marker-plan` lacks:

```
$ vc-x1 list -r 'marker-plan..vnvvurpn'
  CHID          OCHID                  TITLE
◆ vnvvurpnxqvx  rurzpmrmwryx           feat: vc-x1 accepts jj's revset language (opening)
```

`X..` with no right end is every visible commit that is no ancestor of `X`. It holds the
descendants of `X`, and also each branch that forked below `X` and never joined it. `config-corpus`
is such a branch, older than `qvoqxksy` and not on `main`. It is in `qvoqxksy..` and not in
`qvoqxksy::`:

```
$ vc-x1 list -r '(qvoqxksy.. ~ qvoqxksy::) & ::config-corpus'
   CHID          OCHID                  TITLE  (* UNPUSHED)
○* wxymzymrxwwt  pquotusrvwzz           config-corpus | wip: config corpus, set aside
```

So `X::` is "built on `X`", and `X..` is "everything `X` does not hold". The two are the same only
when every head in the repo descends from `X`.

## Counts: `-n`, and a depth in the revset

`-n N` keeps the first `N` of the set, the newest, as `jj log -n` does. It shortens a list from the
top and never selects around a commit.

- `-r '::X' -n 3` is `X` and two ancestors, since `X` is the newest of `::X`.
- `-r 'X::' -n 3` is the three newest descendants of `X`, not the three nearest it.

A count from a commit is written in the revset, as a depth: `ancestors(X, n)` and
`descendants(X, n)`. The depth counts generations, `X` the first, and follows every parent of a
merge and every child of a fork, so more than `n` commits can print:

```
$ vc-x1 list -r 'ancestors(wyyszooo, 2)'
  CHID          OCHID                  TITLE
◆ wyyszooowsxq  wnpullrvutml           fix: what adopting v0.3.3 found (closing)
◆ vrpzsxpozpkt  lkyvywnmlsov           docs: the agent-files name the vc-x1 they need
◆ ykwnoouqlwnx  ztnmlppzoyvk           docs: the README links its update steps
```

```
$ vc-x1 list -r 'descendants(ykwnoouq, 2)'
  CHID          OCHID                  TITLE
◆ wyyszooowsxq  wnpullrvutml           fix: what adopting v0.3.3 found (closing)
◆ llwzpvpvwyuo  zvmozosknukn           fix: what adopting v0.3.3 found (opening)
◆ ykwnoouqlwnx  ztnmlppzoyvk           docs: the README links its update steps
```

`& ::@` keeps a depth to the line `@` is on, and `& ::main` to what has landed.

## How-tos

### The commits around a commit

A commit with its neighbors on both sides, which the old `..X..` printed, is the union of the two
depths. Depth 3 is `X` and two generations each way:

```
$ vc-x1 list -r 'ancestors(pvzlwuwp, 3) | descendants(pvzlwuwp, 3)'
  CHID          OCHID                  TITLE
◆ wyyszooowsxq  wnpullrvutml           fix: what adopting v0.3.3 found (closing)
◆ vrpzsxpozpkt  lkyvywnmlsov           docs: the agent-files name the vc-x1 they need
◆ pvzlwuwpptor  zzkunryxumuk           fix: agent-files size keeps the last count
◆ zmxustoykomn  rnmzlzmvmssl           fix: validate fast runs a library's tests
◆ qzmksuztpoxz  yztyslwmzzxx           fix: a refused push says what was refused
```

- On one line, depth `n` prints `2n - 1` commits. The old `-r ..X.. -n 7` is depth 4.
- The two depths need not be equal: `ancestors(X, 2) | descendants(X, 5)` is one below and four
  above.

### An alias for it: `around(X, n)`

jj lets a user name a revset, with parameters, and vc-x1 reads the same aliases. In jj's user
config, the file `jj config path --user` prints:

```toml
[revset-aliases]
'around(x, n)' = 'ancestors(x, n) | descendants(x, n)'
```

`jj config edit --user` opens that file. Then, in `vc-x1` and in `jj` alike:

```
$ vc-x1 list -r 'around(pvzlwuwp, 3)'
  CHID          OCHID                  TITLE
◆ wyyszooowsxq  wnpullrvutml           fix: what adopting v0.3.3 found (closing)
◆ vrpzsxpozpkt  lkyvywnmlsov           docs: the agent-files name the vc-x1 they need
◆ pvzlwuwpptor  zzkunryxumuk           fix: agent-files size keeps the last count
◆ zmxustoykomn  rnmzlzmvmssl           fix: validate fast runs a library's tests
◆ qzmksuztpoxz  yztyslwmzzxx           fix: a refused push says what was refused
```

- `around(@, 4) & ::@` keeps it to the line of `@`, when a fork above or below would add commits.
- An alias in a repo's own config, `jj config edit --repo`, is for that repo alone. The name is
  the user's own, and vc-x1 defines none.

### A commit and some ancestors

`-r '::X' -n 5` and `-r 'ancestors(X, 5)'` both start at `X`. The first is five commits. The
second is five generations, which is more commits when a merge is among them.

### A cycle's commits

A cycle has two bookmarks from `cycle plan start` to its Land:

- CBM, the current bookmark, `<name>`, the cycle's own. It moves to each commit the cycle makes, and
  ends on the closing.
- OBM, the opening bookmark, `<name>.opening`. It stays on the opening.

The cycle's commits are `OBM::CBM`, and the cycle commands read nothing else:

- In progress: `-r '"<name>.opening"::"<name>"'`. A commit is in the set when it is a descendant of
  the opening and an ancestor of the cycle's last commit, both ends included. So a side branch is
  out, with a bookmark or without, and wherever it forked, unless the cycle merges it. In this graph
  the cycle is the opening, `r1`, `r2`, `r4`, and `r3`, and never `r5`:

  ```
  CBM
  |
  r3   r5
  | \ /
  r2 r4
  | /
  r1
  |
  OBM, the opening
  ```

- `-r 'main..@'` is close to it: what `@` has that `main` lacks, `@` itself included, and with it
  whatever the cycle merged from elsewhere.
- Landed as a trapezoid, `M` its merge: `-r 'first_parent(M)..M'`, here
  `-r 'first_parent(wyyszooo)..wyyszooo'`, the seven commits `ykwnoouq..wyyszooo` printed above.
- The closings on `main`, a merge each: `-r 'merges() & ::main' -n 5`.

### What is off the line of `@`

- `-r '@..'` is every visible commit `@` does not hold: work set aside, other cycles, and commits
  no bookmark is on.
- `-r 'visible_heads() ~ ::(bookmarks() | remote_bookmarks()) ~ @'` is the heads no bookmark
  reaches.
- `-r 'bookmarks()'` is each commit a local bookmark is on.

### Commits by their title or author

- `-r 'subject(glob:"fix:*") & ::main' -n 5` is the five newest commits on `main` whose title
  starts with `fix:`.
- `-r 'mine() & ::@' -n 5` is the five newest of your own on the line of `@`, by jj's
  `user.email`.

### The same set, drawn

`jj log -r '<REVSET>'` draws the graph of the same set, since the revset is jj's. `vc-x1 list`
prints the flat order, `jj log --no-graph`'s. The two orders agree on one line and on a trapezoid,
and can differ where branches interleave.

### Both repos

With `-s b` the revset is resolved in each repo, so it is written in terms both have: `@`, `@-`,
`main`, and functions. A change id or a bookmark of one repo is an error in the other.

## The notation through 0.87.7

Through 0.87.7 `-r` was a notation of vc-x1's own around one commit. It is gone. `..X..` is jj's
syntax error, and `X..` and `..X` mean what jj means by them, which is the other side from what
they meant here, with no error to say so.

| Through 0.87.7 | Now |
|----------------|-----|
| `-r X.. -n 5`, or `-r X -n 5` | `-r '::X' -n 5`, or `-r 'ancestors(X, 5)'` |
| `-r ..X -n 3` | `-r 'descendants(X, 3)'` |
| `-r ..X.. -n 3` | `-r 'descendants(X, 2) \| ancestors(X, 2)'` |
| `-r X..` with no count | `-r '::X'` |
| `-r ..X` with no count | `-r 'X::'` |
