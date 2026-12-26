#!/usr/bin/env bash
# cycle-rehearsal.sh - run the cycle flow end to end, by `cycle` and `rung`.
#
# Makes a throwaway dual workspace with local bare remotes and no cargo
# project, and runs its cycles through it, plan to Land, checking what
# each command left:
#
#   1. a single-step cycle with nothing committed before its closing
#   2. a single-step cycle whose opening is committed first
#   3. a ladder, closed as a trapezoid, with each way back from a fault
#      found after the closing tried: fix inside, fix on top, reopen
#   4. a single-step: the plan, one rung, and `cycle close --squash`
#   5. commits with no cycle, `rung commit --title`, verbatim, a run of two
#      on one bookmark, landed and published once
#   6. a trapezoid closed, then converted to one commit by `cycle close
#      --squash`
#   7. a ladder made one commit by `cycle close --squash`, its agent commits
#      re-pointed to it
#   8. a pushed cycle renamed whole, its rungs renamed, one of them
#      committed and below the tip, its opening pair re-described, the draft push forced, closed and landed under the new
#      title
#   9. `rung describe -s w` and then `-s a`, the first warned about, the
#      pair then carrying one title
#  10. an unopened cycle retitled whole, then opened under the new title
#  11. a fix folded into a closed draft's closing by `rung squash`, refused
#      once the closing is pushed
#  12. a cycle with work parked mid-cycle, on a child of its first rung with
#      a bookmark of its own, which its count, its closing, and its Land
#      leave alone
#  13. a cycle closed with no target, from its opening, then given each
#      other shape, then `main` moves and is taken in, and it lands
#
# Beside them it runs the README's cycle examples, as they are written,
# by scripts/cycle-examples.sh, each in a workspace of its own.
#
# Usage: scripts/cycle-rehearsal.sh [--keep] [--bin NAME] [DIR]
#   DIR     where the workspace and its remotes go, removed first
#           [default: a fresh directory under $TMPDIR, else /tmp]
#   --bin   the binary under test [default: $VC, else vc-x1-dev]
#   --keep  keep DIR after a pass, and a failure always keeps it
#
# It runs in a home of its own, DIR/home: HOME, XDG_CONFIG_HOME, and
# JJ_CONFIG point there, holding a jj user, your own `jj config get
# user.*` read before the switch, else the rehearsal's. So `init`'s
# symlink in ~/.claude/projects and every config read stay inside DIR,
# in a sandbox or not.
#
# Exits zero when every check passed. The ways back the tool refuses
# are reported, not failed: the rehearsal's job there is to say which.

set -uo pipefail

VC=${VC:-vc-x1-dev}
KEEP=0
ROOT=""
while [ $# -gt 0 ]; do
    case "$1" in
    --keep) KEEP=1 ;;
    --bin)
        shift
        VC=${1:?--bin needs a NAME}
        ;;
    -h | --help)
        sed -n '2,/^$/s/^# \{0,1\}//p' "$0"
        exit 0
        ;;
    -*)
        echo "cycle-rehearsal: unknown option $1" >&2
        exit 2
        ;;
    *) ROOT=$1 ;;
    esac
    shift
done
command -v "$VC" >/dev/null || {
    echo "cycle-rehearsal: no $VC on the PATH" >&2
    exit 2
}
if [ -z "$ROOT" ]; then
    ROOT=$(mktemp -d "${TMPDIR:-/tmp}/vc-x1-rehearsal.XXXXXX") || exit 1
fi
mkdir -p "$(dirname "$ROOT")"
ROOT=$(cd "$(dirname "$ROOT")" && pwd)/$(basename "$ROOT")
WS=$ROOT/ws
AGENT=$WS/.agent-session
LOG=$ROOT/rehearsal.log

# The user's jj identity, read before HOME moves, carried into the
# scratch home.
NAME=$(jj config get user.name 2>/dev/null || true)
EMAIL=$(jj config get user.email 2>/dev/null || true)
rm -rf "$ROOT"
mkdir -p "$ROOT/home/.config/jj"
printf '[user]\nname = "%s"\nemail = "%s"\n' \
    "${NAME:-vc-x1 rehearsal}" "${EMAIL:-rehearsal@example.invalid}" \
    >"$ROOT/home/.config/jj/config.toml"
export HOME=$ROOT/home
export XDG_CONFIG_HOME=$HOME/.config
export JJ_CONFIG=$XDG_CONFIG_HOME/jj/config.toml

checks=0
failed=0
refused=()

say() { printf '%s\n' "$*"; }
step() { say; say "== $*"; }

# Run a command that must succeed, its output kept in the log.
run() {
    say "  \$ $*" | tee -a "$LOG"
    # The status is kept before it is tested: `$?` after `if !` is the
    # negation's, always 0.
    local rc=0
    "$@" >>"$LOG" 2>&1 || rc=$?
    if [ "$rc" -ne 0 ]; then
        say "  FAILED (exit $rc): $*, see $LOG"
        failed=$((failed + 1))
        return 1
    fi
}

# Run a command that is expected to be refused, and say which way it went.
tries() {
    local what=$1
    shift
    say "  \$ $*" | tee -a "$LOG"
    if "$@" >>"$LOG" 2>&1; then
        say "  done: $what"
    else
        say "  refused: $what"
        refused+=("$what")
    fi
}

# refuses <what> <command>...: a check that the command is refused.
refuses() {
    local what=$1
    shift
    say "  \$ $*" | tee -a "$LOG"
    checks=$((checks + 1))
    if "$@" >>"$LOG" 2>&1; then
        say "  NOT OK: not refused: $what"
        failed=$((failed + 1))
    else
        say "  ok: refused: $what"
    fi
}

# heading <from> <to>: rename a whole line of TODO.md, `\n` in <to>
# making several.
heading() {
    sed -i "s/^$(printf '%s' "$1" | sed 's/[]\/$*.^[]/\\&/g')\$/$2/" "$WS/TODO.md"
}

# check <what> <actual> <expected>
check() {
    checks=$((checks + 1))
    if [ "$2" = "$3" ]; then
        say "  ok: $1"
    else
        say "  NOT OK: $1"
        say "    expected: $3"
        say "    actual:   $2"
        failed=$((failed + 1))
    fi
}

# check_has <what> <text> <fragment>
check_has() {
    checks=$((checks + 1))
    case "$2" in
    *"$3"*) say "  ok: $1" ;;
    *)
        say "  NOT OK: $1"
        say "    missing: $3"
        failed=$((failed + 1))
        ;;
    esac
}

jjw() { jj --ignore-working-copy -R "$WS" "$@"; }
jja() { jj --ignore-working-copy -R "$AGENT" "$@"; }
title() { jjw log -r "$1" --no-graph -T 'description.first_line()'; }
cid() { jjw log -r "$1" --no-graph -T 'commit_id'; }
agent_cid() { jja log -r "$1" --no-graph -T 'commit_id'; }
bookmarks() { jjw bookmark list -T 'name ++ "\n"' | sort -u | tr '\n' ' '; }
remote_bookmarks() {
    git -C "$ROOT/remotes/ws.git" for-each-ref --format='%(refname:short)' refs/heads | tr '\n' ' '
}
above_main() { jjw log -r "$1..$2" --no-graph --reversed -T 'description.first_line() ++ "\n"'; }
nparents() { jjw log -r "$1" --no-graph -T 'parents.len()'; }
ladder() { sed -n '/^## Ladder$/,/^## The TOC$/p' "$WS/zTOC.md" | grep '^- '; }

# What every Land leaves: the destination published in both repos, the
# cycle's bookmark gone from both sides, the record closed, and the
# work repo clean.
check_landed() {
    local name=$1 slug=$2
    check "$name: main is published" "$(cid main)" "$(cid main@origin)"
    check "$name: the agent main is published" "$(agent_cid main)" "$(agent_cid main@origin)"
    check "$name: only main is left locally" "$(bookmarks)" "main "
    check "$name: only main is left on origin" "$(remote_bookmarks)" "main "
    check_has "$name: nothing is in progress" "$(cat "$WS/TODO.md")" \
        "_No cycle currently in progress._"
    check "$name: the work @ is empty" "$(jj -R "$WS" log -r @ --no-graph -T 'empty')" "true"
    check_has "$name: the landed commit names its partner" \
        "$(jjw log -r main --no-graph -T description)" "ochid: "
    : "$slug"
}

# The README's examples run beside the cycles, and are read at the end.
bash "$(dirname "$(realpath "$0")")/cycle-examples.sh" --bin "$VC" "$ROOT/examples" \
    >"$ROOT/examples.log" 2>&1 &
examples=$!

step "Workspace: $WS, with $VC, in the home $HOME"
: >"$LOG"
run "$VC" init "$WS" --local-remotes "$ROOT/remotes" || exit 1
cd "$WS" || exit 1

cat >TODO.md <<'EOF'
# Todo list

## Continuation notes

_None._

## In Progress

_No cycle currently in progress._

## Todo

### feat: a ladder cycle

The ladder's problem, moved into the record by the open.

## Closed

# References
EOF
cat >zTOC.md <<'EOF'
# TOC

## Ladder

_None._

## The TOC

- [TODO.md](TODO.md): the todo list.
EOF
run "$VC" rung commit -s b --title "chore: the record's skeleton" --body "The skeleton." \
    --bookmark --land main --push
check "the skeleton is on main" "$(title main)" "chore: the record's skeleton"

step "Cycle 1: single-step, nothing committed before the closing"
run "$VC" cycle plan start --title "feat: one commit"
check "open made both bookmarks" "$(bookmarks)" "feat-one-commit feat-one-commit.opening main "
check_has "open wrote the scaffold" "$(cat TODO.md)" "### feat: one commit"
check "open wrote the ladder" "$(ladder | head -1)" \
    "- [feat: one commit (opening)](TODO.md#feat-one-commit-opening)"
echo "one" >work.txt
run "$VC" cycle close --squash -s b --body "The problem.

Solution: the one commit." --land main --push
check "one commit above the old main" "$(above_main 'main@origin-' main)" "feat: one commit"
check "the ladder is one unlinked rung" "$(ladder)" "- 0 (done) feat: one commit"
check_has "the record is in Closed" "$(sed -n '/^## Closed$/,$p' TODO.md)" "### feat: one commit"
check_landed "cycle 1" feat-one-commit

step "Cycle 2: single-step, its opening committed first"
base=$(cid main)
refuses "a plan with no title and no terminal to ask on" "$VC" cycle plan start </dev/null
refuses "a commit with no description and no terminal to ask on" "$VC" commit </dev/null
run "$VC" cycle plan start --title "fix: opened first"
check "the work @ is described as the opening" "$(title @)" "fix: opened first (opening)"
check "the agent @ is described the same" \
    "$(jja log -r @ --no-graph -T 'description.first_line()')" \
    "fix: opened first (opening)"
refuses "the push of a plan that is still the work @" "$VC" cycle push -s b
tries "rung next before the plan is committed" "$VC" rung next
run "$VC" cycle plan commit -s b
check "the opening is committed" "$(title @-)" "fix: opened first (opening)"
check_has "the opening has the default body" "$(jjw log -r @- --no-graph -T description)" \
    'Opens the cycle "fix: opened first".'
opening=$(jjw log -r @- --no-graph -T 'change_id.short(12)')
echo "two" >>work.txt
run "$VC" cycle close --squash -s b --default-body
check "the closing is squashed into the opening" "$(above_main "$base" @-)" "fix: opened first"
check "the opening's change is kept" "$(jjw log -r @- --no-graph -T 'change_id.short(12)')" \
    "$opening"
run "$VC" cycle land main -s b --push
check "the one commit landed" "$(title main)" "fix: opened first"
check_landed "cycle 2" fix-opened-first

step "Cycle 3: a ladder, closed as a trapezoid"
base=$(cid main)
run "$VC" cycle plan start --title "feat: a ladder cycle"
check_has "open moved the Todo entry" "$(sed -n '/^## In Progress$/,/^## Todo$/p' TODO.md)" \
    "The ladder's problem, moved into the record by the open."
# Plan two work rungs: a heading each, above the closing's.
sed -i 's/^##### feat: a ladder cycle (closing)$/##### feat: the first rung\n\nIts intent.\n\n##### feat: the second rung\n\nIts intent.\n\n&/' TODO.md
run "$VC" cycle ladder
check "the ladder has the rungs planned" "$(ladder | wc -l | tr -d ' ')" "4"
run "$VC" cycle plan commit -s b
run "$VC" rung next
check "rung next titled the work @" "$(title @)" "feat: the first rung"
check "rung next marked the first rung current" "$(ladder | sed -n 2p)" \
    "- 1 (current) [feat: the first rung](TODO.md#feat-the-first-rung)"
echo "first" >first.txt
run "$VC" rung describe --body "Why.

Solution: how."
run "$VC" rung commit -s b
check_has "the commit has the body written before it" "$(jjw log -r @- --no-graph -T description)" \
    "Solution: how."
check "the review commit keeps the first rung current, the second unmarked" \
    "$(ladder | sed -n 2,3p)" \
    "- 1 (current) [feat: the first rung](TODO.md#feat-the-first-rung)
- [feat: the second rung](TODO.md#feat-the-second-rung)"
echo "stray" >stray.txt
tries "a commit with no rung started" "$VC" rung commit -s b --body "b"
rm stray.txt
run "$VC" rung next
echo "second" >second.txt
run "$VC" rung commit -s b --body "Why.

Solution: how."
check "main has not moved" "$(cid main)" "$base"
check "check desc starts at the newest commit, a line each, its note in it" \
    "$("$VC" check desc -s w -n 2 | grep -c '^ok .*\[note: agent commit [k-z]* is not pushed\]$')" "2"
check "list marks @ and the commits below it, under its columns" \
    "$("$VC" list -s w -n 2 | sed -n '/CHID/,$p' | cut -c1)" \
    " 
@
○"
at_line() { "$VC" list -s w -r @ | grep 'no description set'; }
check "list says that @ is empty" "$(at_line | grep -c '(empty)')" "1"
echo "seen" >seen.txt
check "list sees an edit made since, and @ is empty no more" "$(at_line | grep -vc '(empty)')" "1"
rm seen.txt
# A bare push offers the cycle's bookmark, new on origin and below the
# working copy, and the agent-repo's `main`, and `--yes` answers its one
# question, there being no terminal here to ask at.
run "$VC" push -s b --yes
check "the draft push published the cycle's two bookmarks" "$(remote_bookmarks)" \
    "feat-a-ladder-cycle feat-a-ladder-cycle.opening main "
run "$VC" cycle close main -s b
check "the closing is titled" "$(title @-)" "feat: a ladder cycle (closing)"
check "the closing is a merge of two" "$(nparents @-)" "2"
check "every rung is done" "$(ladder | grep -c '(done)')" "4"

step "Cycle 3: the ways back from a fault found after the closing"
say "  fix inside: the fix folded into the closing commit"
echo "inside" >inside.txt
tries "fix inside, by \`squash -s b\`" "$VC" squash -s b
check "the closing holds the fix" "$(jjw file list -r @- 'root:"inside.txt"')" "inside.txt"
check "the closing is still a merge of two" "$(nparents @-)" "2"

say "  fix on top: a rung above the closing"
echo "on top" >ontop.txt
tries "fix on top, a rung started by \`rung next\`" "$VC" rung next
rm -f ontop.txt

say "  reopen: the closing dropped, a fix rung added, the cycle closed again"
closing=$(cid @-)
tip=$(jjw log -r 'heads(@-- ~ main)' --no-graph -T 'commit_id' 2>/dev/null)
tip=${tip:-$(jjw log -r '@-' --no-graph -T 'parents.map(|p| p.commit_id()).join(" ")' | awk '{print $2}')}
run jj -R "$WS" bookmark set feat-a-ladder-cycle -r "$tip" --allow-backwards
run jj -R "$WS" abandon "$closing"
run jj -R "$WS" new feat-a-ladder-cycle
check_has "the record is in progress again" "$(sed -n '/^## In Progress$/,/^## Todo$/p' TODO.md)" \
    "### feat: a ladder cycle"
sed -i 's/^##### feat: a ladder cycle (closing)$/##### fix: the fault\n\nIts intent.\n\n&/' TODO.md
echo "fixed" >fix.txt
tries "reopen, a fix rung started by \`rung next\`" "$VC" rung next
tries "reopen, a fix rung by \`rung commit\`" "$VC" rung commit -s b --body "Why.

Solution: how."
tries "reopen, the closing made again" "$VC" cycle close main -s b
check "the cycle closed again" "$(title @-)" "feat: a ladder cycle (closing)"
check "the fix is a rung of it" "$(above_main "$base" @- | grep -c '^fix: the fault$')" "1"

step "Cycle 3: the Land"
run "$VC" cycle land main -s b --push
check "the closing landed" "$(title main)" "feat: a ladder cycle (closing)"
check "the ladder is under the closing" "$(above_main "$base" main | head -1)" \
    "feat: a ladder cycle (opening)"
check_landed "cycle 3" feat-a-ladder-cycle

step "Cycle 4: a single-step, the plan, one rung, and close --squash"
base=$(cid main)
run "$VC" cycle plan start --title "fix: one rung"
sed -i 's/^##### fix: one rung (closing)$/##### fix: the one rung\n\nThe rung.\n\n&/' TODO.md
run "$VC" cycle plan commit -s b
run "$VC" rung next
echo "four" >four.txt
run "$VC" rung commit -s b --body "The problem.

Solution: the one rung."
run "$VC" cycle close --squash -s b --body "The problem.

Solution: the one rung."
check "one commit above main" "$(above_main "$base" @-)" "fix: one rung"
check "the ladder is the one commit done" "$(ladder)" "- 0 (done) fix: one rung"
check_has "the record is in Closed" "$(sed -n '/^## Closed$/,$p' TODO.md)" "### fix: one rung"
run "$VC" cycle land main -s b --push
check_landed "cycle 4" fix-one-rung

step "Cycle 5: commits with no cycle, a run on one bookmark"
base=$(cid main)
before=$(cat TODO.md)
echo "five" >five.txt
tries "a commit with main on @-" "$VC" rung commit -s b --title "feat: no cycle" --body "b"
run "$VC" rung commit -s b --title "feat: no cycle" --body "The problem.

Solution: one commit." --bookmark
echo "five more" >>five.txt
run "$VC" rung commit -s b --title "feat: no cycle, again" --body "The problem.

Solution: the run's second."
run "$VC" cycle land main -s b --push
check "two commits above the old main" "$(above_main "$base" main)" "feat: no cycle
feat: no cycle, again"
check "the record is untouched" "$(cat TODO.md)" "$before"
check_landed "cycle 5" feat-no-cycle

step "Cycle 6: a trapezoid closed, then converted by close --squash"
base=$(cid main)
run "$VC" cycle plan start --title "feat: converted"
sed -i 's/^##### feat: converted (closing)$/##### feat: the converted rung\n\nThe rung.\n\n&/' TODO.md
run "$VC" cycle plan commit -s b
run "$VC" rung next
echo "six" >six.txt
run "$VC" rung commit -s b --body "The problem.

Solution: the rung."
run "$VC" cycle close main -s b
check "closed as a trapezoid" "$(title @-)" "feat: converted (closing)"
run "$VC" cycle close --squash -s b --body "The problem.

Solution: one commit."
check "one commit above main" "$(above_main "$base" @-)" "feat: converted"
check "the ladder is the one commit done" "$(ladder)" "- 0 (done) feat: converted"
run "$VC" cycle land main -s b --push
check_landed "cycle 6" feat-converted

step "Cycle 7: a ladder made one commit by cycle close --squash"
base=$(cid main)
run "$VC" cycle plan start --title "feat: squashed ladder"
sed -i 's/^##### feat: squashed ladder (closing)$/##### feat: its rung\n\nIts intent.\n\n&/' TODO.md
run "$VC" cycle plan commit -s b
opening=$(jjw log -r @- --no-graph -T 'change_id.short(12)')
run "$VC" rung next
echo "seven" >seven.txt
run "$VC" rung commit -s b --body "Why.

Solution: how."
agents=$(jjw log -r "$base..@-" --no-graph -T 'description' | sed -n 's/^ochid: //p' | sort | tr '\n' ' ')
run "$VC" cycle close --squash -s b --body "The problem.

Solution: one commit."
check "one commit above main" "$(above_main "$base" @-)" "feat: squashed ladder"
check "the opening's change id is kept" "$(jjw log -r @- --no-graph -T 'change_id.short(12)')" \
    "$opening"
check "the one commit names every agent commit" \
    "$(jjw log -r @- --no-graph -T 'description' | sed -n 's/^ochid: //p' | sort | tr '\n' ' ')" \
    "$agents"
named=""
for a in $agents; do
    named="$named$(jja log -r "$a" --no-graph -T 'description' | sed -n 's/^ochid: //p') "
done
check "each agent commit names the one commit" "$named" "$(for a in $agents; do printf '%s ' "$opening"; done)"
check "the ladder is the one rung done" "$(ladder)" "- 0 (done) feat: squashed ladder"
run "$VC" cycle land main -s b --push
check_landed "cycle 7" feat-squashed-ladder

step "Cycle 8: a pushed cycle retitled whole, its rungs retitled, the draft push forced"
run "$VC" cycle plan start --title "feat: alpha"
heading "##### feat: alpha (closing)" "##### feat: one\n\nIntent, for **feat: alpha**, [here](TODO.md#feat-alpha).\n\n##### feat: two\n\nIntent.\n\n##### feat: alpha (closing)"
run "$VC" cycle plan commit -s b --push
run "$VC" rung next
heading "##### feat: one" "##### feat: one renamed"
run "$VC" cycle ladder
check "a current rung retitled keeps its marker" "$(ladder | sed -n 2p)" \
    "- 1 (current) [feat: one renamed](TODO.md#feat-one-renamed)"
echo one >one.txt
refuses "a commit whose title on @ is not its heading" "$VC" rung commit -s b --body "Why."
run "$VC" rung describe --title "feat: one renamed"
run "$VC" rung commit -s b --body "Why.

Solution: how."
check "the rung commits under its new title" "$(title @-)" "feat: one renamed"
heading "##### feat: one renamed" "##### feat: one again"
refuses "a committed rung retitled, its commit not re-described" "$VC" cycle ladder
run "$VC" squash -s b --title "feat: one again" --body "Why.

Solution: how."
run "$VC" rung next
check "a committed rung re-described to its new heading is done" "$(ladder | sed -n 2p)" \
    "- 1 (done) [feat: one again](TODO.md#feat-one-again)"
echo two >two.txt
run "$VC" rung commit -s b --body "Why.

Solution: how."
run "$VC" cycle push -s b
partner=$(jjw log -r '@--' --no-graph -T description | sed -n 's/^ochid: //p')
run "$VC" rung describe "one again" --title "feat: one at last" --body "A new why."
for desc in "$(jjw log -r '@--' --no-graph -T description)" \
    "$(jja log -r "$partner" --no-graph -T description)"; do
    check "a committed rung below the tip takes its new title, in both repos" \
        "$(printf '%s\n' "$desc" | head -1)" "feat: one at last"
    check_has "and its new body, the pointer following" "$desc" "A new why.

See details in TODO.md:
##### feat: one at last"
done
check "its partner is still named" \
    "$(jjw log -r '@--' --no-graph -T description | sed -n 's/^ochid: //p')" "$partner"
check "its ladder line follows, still done" "$(ladder | sed -n 2p)" \
    "- 1 (done) [feat: one at last](TODO.md#feat-one-at-last)"
partner=$(jjw log -r 'roots(main..@-)' --no-graph -T description | sed -n 's/^ochid: //p')
run "$VC" rung describe "feat: alpha" --title "feat: alpha renamed"
check_has "the record's heading follows" "$(cat TODO.md)" "### feat: alpha renamed"
check_has "every reference follows" "$(cat TODO.md)" \
    "Intent, for **feat: alpha renamed**, [here](TODO.md#feat-alpha-renamed)."
check_has "the bookends' headings follow" "$(cat TODO.md)" "##### feat: alpha renamed (opening)"
check "the opening carries the new title" "$(title 'roots(main..@-)')" \
    "feat: alpha renamed (opening)"
check "its agent partner carries it too" \
    "$(jja log -r "$partner" --no-graph -T 'description.first_line()')" \
    "feat: alpha renamed (opening)"
check "the opening still names its partner" \
    "$(jjw log -r 'roots(main..@-)' --no-graph -T description | sed -n 's/^ochid: //p')" "$partner"
check "the rungs keep their titles" "$(above_main main @- | sed -n 2,3p | tr '\n' '|')" \
    "feat: one at last|feat: two|"
check "the bookmark keeps its name" "$(bookmarks)" "feat-alpha feat-alpha.opening main "
refuses "the draft push of the rewritten pair without --force" "$VC" cycle push -s b
run "$VC" cycle push -s b --force
check "the draft is on origin" "$(cid feat-alpha@origin)" "$(cid feat-alpha)"
check "the agent main is on origin" "$(agent_cid main@origin)" "$(agent_cid main)"
run "$VC" cycle close main -s b
check "the closing carries the new title" "$(title @-)" "feat: alpha renamed (closing)"
run "$VC" cycle push -s b
run "$VC" cycle land main -s b --push
check "landed at the closing" "$(title main)" "feat: alpha renamed (closing)"
check_landed "cycle 8" feat-alpha

step "Cycle 9: one side retitled at a time, the first warned about"
run "$VC" cycle plan start --title "feat: gamma"
heading "##### feat: gamma (closing)" "##### feat: three\n\nIntent.\n\n##### feat: gamma (closing)"
run "$VC" cycle plan commit -s b --push
partner=$(jjw log -r 'roots(main..@)' --no-graph -T description | sed -n 's/^ochid: //p')
partner_title() { jja log -r "$partner" --no-graph -T 'description.first_line()'; }
say "  \$ $VC rung describe \"feat: gamma\" --title \"feat: delta\" -s w" | tee -a "$LOG"
out=$("$VC" rung describe "feat: gamma" --title "feat: delta" -s w 2>&1)
printf '%s\n' "$out" >>"$LOG"
check_has "the work side alone is warned about" "$out" "the pair's descriptions differ"
check_has "the warning names -s b" "$out" 'rung describe "feat: delta" --title "feat: delta" -s b'
check "the opening carries the new title" "$(title 'roots(main..@)')" "feat: delta (opening)"
check "its agent partner keeps the old one" "$(partner_title)" "feat: gamma (opening)"
say "  \$ $VC rung describe \"feat: delta\" --title \"feat: delta\" -s a" | tee -a "$LOG"
out=$("$VC" rung describe "feat: delta" --title "feat: delta" -s a 2>&1)
printf '%s\n' "$out" >>"$LOG"
check "the agent side after it is not warned about" \
    "$(printf '%s\n' "$out" | grep -c "descriptions differ")" "0"
check "its agent partner carries the new title" "$(partner_title)" "feat: delta (opening)"
refuses "the same title once the pair carries it" "$VC" rung describe "feat: delta" --title "feat: delta"
check_has "its body names the new title" \
    "$(jjw log -r 'roots(main..@)' --no-graph -T description)" 'Opens the cycle "feat: delta".'
check "its trailers are kept" \
    "$(jjw log -r 'roots(main..@)' --no-graph -T description | sed -n 's/^ochid: //p')" "$partner"
check "the bookmark keeps its name" "$(bookmarks)" "feat-gamma feat-gamma.opening main "
refuses "the draft push of the rewritten opening without --force" "$VC" cycle push -s b
run "$VC" rung next
echo three >three.txt
run "$VC" rung commit -s b --body "Why.

Solution: how."
run "$VC" cycle push -s b --force
check "the draft is on origin" "$(cid feat-gamma@origin)" "$(cid feat-gamma)"
check "the agent main is on origin" "$(agent_cid main@origin)" "$(agent_cid main)"
run "$VC" cycle close main -s b
check "the closing carries the new title" "$(title @-)" "feat: delta (closing)"
run "$VC" cycle push -s b
run "$VC" cycle land main -s b --push
check "landed at the closing" "$(title main)" "feat: delta (closing)"
check_landed "cycle 9" feat-gamma

step "Cycle 10: an unopened cycle retitled whole, then opened under the new title"
base=$(cid main)
run "$VC" cycle plan start --title "feat: before"
run "$VC" rung describe "feat: before" --title "feat: after"
check_has "the record's heading follows" "$(cat TODO.md)" "### feat: after"
check_has "the opening's heading follows" "$(cat TODO.md)" "##### feat: after (opening)"
check_has "the closing's heading follows" "$(cat TODO.md)" "##### feat: after (closing)"
check "the bookmark follows" "$(bookmarks)" "feat-after feat-after.opening main "
run "$VC" cycle plan commit -s b
check "the opening is made under the new title" "$(title @-)" "feat: after (opening)"
echo ten >ten.txt
run "$VC" cycle close --squash -s b --default-body
check "one commit above main" "$(above_main "$base" @-)" "feat: after"
run "$VC" cycle land main -s b --push
check_landed "cycle 10" feat-after

step "Cycle 11: a fix folded into a closed draft's closing by rung squash"
run "$VC" cycle plan start --title "fix: folded"
heading "##### fix: folded (closing)" "##### fix: the folded rung\n\nIntent.\n\n##### fix: folded (closing)"
run "$VC" cycle plan commit -s b
run "$VC" rung next
echo eleven >eleven.txt
run "$VC" rung commit -s b --body "Why.

Solution: how."
run "$VC" cycle close main -s b
echo folded >folded.txt
run "$VC" rung squash -s b
check "the closing holds the fix" "$(jjw file list -r @- 'root:"folded.txt"')" "folded.txt"
check "the closing keeps its title" "$(title @-)" "fix: folded (closing)"
check "the closing is still a merge of two" "$(nparents @-)" "2"
run "$VC" cycle push -s b
echo late >late.txt
refuses "rung squash into a pushed closing" "$VC" rung squash -s b
rm late.txt
run "$VC" cycle land main -s b --push
check "landed at the closing" "$(title main)" "fix: folded (closing)"
check_landed "cycle 11" fix-folded

step "Cycle 12: work parked on a side branch mid-cycle"
base=$(cid main)
run "$VC" cycle plan start --title "feat: parks"
heading "##### feat: parks (closing)" "##### feat: before parking\n\nIntent.\n\n##### feat: after parking\n\nIntent.\n\n##### feat: parks (closing)"
run "$VC" cycle plan commit -s b
run "$VC" rung next
echo before >before.txt
run "$VC" rung commit -s b --body "Why.

Solution: how."
# Parked by hand, as a user does: a commit above the rung, a bookmark on
# it, and the work @ put back on the cycle.
echo parked >parked.txt
run jj commit -m "wip: parked"
run jj bookmark create wip-parked -r @-
run jj new feat-parks
parked=$(cid wip-parked)
check "parked above the first rung" "$(title wip-parked-)" "feat: before parking"
run "$VC" rung next
echo after >after.txt
run "$VC" rung commit -s b --body "Why.

Solution: how."
check_has "the cycle has its three commits" "$("$VC" cycle status 2>&1)" \
    "commits: 3 on the branch"
check "both rungs are in the ladder" "$(ladder | sed -n 1,3p)" \
    "- 0 (done) [feat: parks (opening)](TODO.md#feat-parks-opening)
- 1 (done) [feat: before parking](TODO.md#feat-before-parking)
- 2 (current) [feat: after parking](TODO.md#feat-after-parking)"
run "$VC" cycle push -s b
check "the parked work is not pushed" "$(remote_bookmarks)" "feat-parks feat-parks.opening main "
run "$VC" cycle close main -s b
run "$VC" cycle land main -s b --push
check "landed at the closing" "$(title main)" "feat: parks (closing)"
check "the cycle's commits landed, the parked one not" "$(above_main "$base" main)" \
    "feat: parks (opening)
feat: before parking
feat: after parking
feat: parks (closing)"
check "the pair is gone and the parked bookmark left" "$(bookmarks)" "main wip-parked "
check "the parked commit is as it was" "$(cid wip-parked)" "$parked"
run "$VC" bookmark delete wip-parked -s w
check_landed "cycle 12" feat-parks

step "Cycle 13: closed from its opening, and its shape changed"
run "$VC" cycle plan start --title "feat: shapes"
heading "##### feat: shapes (closing)" "##### feat: the shaped rung\n\nIntent.\n\n##### feat: shapes (closing)"
run "$VC" cycle plan commit -s b
run "$VC" rung next
echo shaped >shaped.txt
run "$VC" rung commit -s b --body "Why.

Solution: how."
tip=$(cid @-)
opening=$(cid feat-shapes.opening)
both() { jjw log -r @- --no-graph -T 'parents.map(|p| p.commit_id()).join(" ")'; }
run "$VC" cycle close -s b
check "closed from the opening" "$(both)" "$opening $tip"
closing=$(jjw log -r @- --no-graph -T change_id)
run "$VC" cycle close --linear -s b
check "linear" "$(both)" "$tip"
run "$VC" cycle close main -s b
check "from main" "$(both)" "$(cid main) $tip"
run jj new main -m "feat: someone else's"
echo theirs >theirs.txt
run jj bookmark set main -r @
run jj git push --bookmark main
run jj new feat-shapes
"$VC" cycle land main -s b >>"$LOG" 2>&1 && landed=yes || landed=refused
check "a main that moved is not landed on" "$landed" "refused"
run "$VC" cycle close main -s b
check "main is taken in" "$(both)" "$(cid main) $tip"
check "its file is there" "$(cat theirs.txt)" "theirs"
check "the closing keeps its change id" "$(jjw log -r @- --no-graph -T change_id)" "$closing"
run "$VC" cycle land main -s b --push
check "landed at the closing" "$(title main)" "feat: shapes (closing)"
check_landed "cycle 13" feat-shapes

step "The README's cycle examples"
rc=0
wait "$examples" || rc=$?
cat "$ROOT/examples.log"
check "every example of the README works" "$rc" 0

step "Result"
say "  $checks checks, $failed failed"
if [ ${#refused[@]} -gt 0 ]; then
    say "  refused by the tool:"
    for r in "${refused[@]}"; do say "    - $r"; done
fi
cd / || exit 1
if [ "$failed" -ne 0 ]; then
    say "  kept for a look: $ROOT, the log $LOG"
    exit 1
fi
if [ "$KEEP" -eq 1 ]; then
    say "  kept: $ROOT, the log $LOG"
else
    rm -rf "$ROOT"
    say "  passed, $ROOT removed"
fi
