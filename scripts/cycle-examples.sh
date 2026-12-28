#!/usr/bin/env bash
# cycle-examples.sh - run the README's cycle examples as they are written.
#
# Reads the section `### Cycle examples` of README.md, and runs each
# example under it, a `#### ` heading, in a dual workspace of its own
# with local bare remotes. Of an example's code blocks:
#
#   bash      is run, line by line, and stops at the first that fails
#   markdown  is what the next `$EDITOR TODO.md` writes, put above the
#             closing's heading, or above the rung that was left
#   text      is output, each line of it looked for in what was printed
#
# A command whose comment starts with "refused" has to fail. An example
# that starts in the middle of a cycle gets it from `before` below, by
# its heading, and `after` checks what it left. After each one `check
# desc` finds no lost link, and after a Land `main` is published.
#
# Usage: scripts/cycle-examples.sh [--bin NAME] [DIR]
#   DIR     where the workspaces go, removed first, and kept
#           [default: a fresh directory under $TMPDIR, else /tmp,
#           removed when all pass]
#   --bin   the binary under test [default: $VC, else vc-dev]
#
# `cargo xtask rehearse` runs it too. Exits zero when every example
# passed.

set -uo pipefail

VC=${VC:-vc-dev}
ROOT=""
while [ $# -gt 0 ]; do
    case "$1" in
    --bin)
        shift
        VC=${1:?--bin needs a NAME}
        ;;
    -h | --help)
        sed -n '2,/^$/s/^# \{0,1\}//p' "$0"
        exit 0
        ;;
    -*)
        echo "cycle-examples: unknown option $1" >&2
        exit 2
        ;;
    *) ROOT=$1 ;;
    esac
    shift
done
bin=$(command -v "$VC") || {
    echo "cycle-examples: no $VC on the PATH" >&2
    exit 2
}
bin=$(realpath "$bin")
README=$(cd "$(dirname "$0")/.." && pwd)/README.md
fresh=0
if [ -z "$ROOT" ]; then
    ROOT=$(mktemp -d "${TMPDIR:-/tmp}/vc-x1-examples.XXXXXX") || exit 1
    fresh=1
fi
rm -rf "$ROOT"
mkdir -p "$ROOT/bin" || exit 1
ROOT=$(cd "$ROOT" && pwd)
# The examples say `vc-x1`, so that is the binary's name here.
ln -s "$bin" "$ROOT/bin/vc-x1"
ln -s "$bin" "$ROOT/bin/vc"
export PATH=$ROOT/bin:$PATH
export JJ_CONFIG=$ROOT/jj.toml
printf '[user]\nname = "Test"\nemail = "test@example.invalid"\n[ui]\npaginate = "never"\n' \
    >"$JJ_CONFIG"
# A command that opens an editor fails, where it would wait for ever.
export EDITOR=false VISUAL=false JJ_EDITOR=false

# The cycles that an example in the middle of one starts from.
one_rung='vc-x1 cycle plan start --title "feat: hello greets"
insert "##### feat: hello greets the world

It.

##### feat: hello greets by name

It."
vc-x1 cycle plan commit
vc-x1 rung next
echo "echo hi" >hello.sh
vc-x1 rung commit --body "It."'
closed="$one_rung
vc-x1 rung next
echo more >more.txt
vc-x1 rung commit --body It.
vc-x1 cycle close main"
# theirs <file>: a closed cycle, and then someone else pushes a commit
# of <file> to `main`.
theirs() {
    printf '%s\n' "$closed" 'git clone -q "$(git remote get-url origin)" ../theirs' \
        "(cd ../theirs && echo theirs >$1 && git add $1 && git -c user.name=T \\
    -c user.email=t@example.invalid commit -qm 'feat: theirs' && git push -q origin HEAD:main)"
}

# before <heading>: the commands that bring the workspace to the start
# of the example, none for one that starts on `main`.
before() {
    case "$1" in
    "An urgent fix in the middle of a rung")
        printf '%s\n' "$one_rung" "vc-x1 rung next" "echo wip >hello.sh"
        ;;
    "Edits set aside that conflict")
        printf '%s\n' "$one_rung" "vc-x1 rung next" "echo wip >hello.sh" \
            "vc-x1 rung stop --aside" 'insert "##### fix: one that cannot wait"' \
            "vc-x1 rung next" "echo fixed >hello.sh" "vc-x1 rung commit --body It."
        ;;
    "A better title for a rung or the cycle" | "A cycle that did not work out") echo "$one_rung" ;;
    "A fault found after the closing" | "Another shape for a closed cycle") echo "$closed" ;;
    "main moved before the Land") theirs theirs.txt ;;
    "Their work conflicts with yours")
        theirs hello.sh
        echo "vc-x1 sync"
        ;;
    esac
}

# after <heading>: checks of what the example left.
after() {
    case "$1" in
    "Three rungs") echo 'test "$(sh hello.sh)" = "hello, world"' ;;
    "An urgent fix in the middle of a rung")
        echo 'grep -q wip hello.sh'
        echo 'test -x hello.sh'
        echo 'test "$(jj bookmark list -T "name ++ \" \"")" = "feat-hello-greets feat-hello-greets.opening main "'
        ;;
    "Edits set aside that conflict")
        echo 'test "$(sh hello.sh)" = "hi, all"'
        echo 'test -z "$(jj log -r "conflicts()" --no-graph -T commit_id)"'
        ;;
    "A better title for a rung or the cycle") echo 'jj log -r feat-hello-is-polite' ;;
    "A fault found after the closing")
        echo 'test -z "$(jj diff --summary)"'
        echo 'grep -q world hello.sh'
        ;;
    "Another shape for a closed cycle")
        echo 'test "$(jj log -r "main..@-" --no-graph -T "\"x\"")" = x'
        ;;
    "main moved before the Land") echo 'test -f theirs.txt' ;;
    "Their work conflicts with yours")
        echo 'test -z "$(jj log -r "conflicts()" --no-graph -T commit_id)"'
        echo 'test "$(jj log -r main --no-graph -T "parents.len()")" = 2'
        ;;
    "A cycle that did not work out")
        echo 'jj log -r main --no-graph -T description | grep "(dead-end closing)"'
        ;;
    esac
}

# The section, a directory for each example: `heading`, the markdown
# blocks `md1`, `md2`, and so on, `text`, and `body`, the commands.
awk -v root="$ROOT" '
    /^```/ {
        if (kind != "") { kind = ""; next }
        kind = substr($0, 4)
        if (on && dir != "" && kind == "markdown") md++
        next
    }
    kind == "" && /^###? / { on = ($0 == "### Cycle examples"); dir = ""; next }
    kind == "" && on && /^#### / {
        n++; md = 0
        dir = sprintf("%s/%02d", root, n)
        system("mkdir -p \"" dir "\"")
        print substr($0, 6) > (dir "/heading")
        next
    }
    !on || dir == "" { next }
    kind == "markdown" { print > (dir "/md" md) }
    kind == "text" { print > (dir "/text") }
    kind == "bash" { print > (dir "/body") }
' "$README"

# write_run <dir>: the script that runs the example.
write_run() {
    local dir=$1 head line cmd
    head=$(cat "$dir/heading")
    printf 'set -euo pipefail\ndir=%q\n' "$dir"
    cat <<'EOS'
edits=0
# insert <text>: put rung headings into the record.
insert() {
    local at='^##### .*[(]closing[)]$'
    case "$1" in *"can be run by its name"* | *"cannot wait"*) at='^##### feat: hello greets by name$' ;; esac
    TEXT=$1 awk -v at="$at" '
        /^#### Rungs$/ { rungs = 1 }
        rungs && !put && $0 ~ at { print ENVIRON["TEXT"] "\n"; put = 1 }
        { print }
        END { exit !put }
    ' TODO.md >"$dir/todo"
    cat "$dir/todo" >TODO.md
}
# What `$EDITOR TODO.md` stands for: the next markdown block, or a word.
edit() {
    edits=$((edits + 1))
    if [ -f "$dir/md$edits" ]; then
        insert "$(cat "$dir/md$edits")"
    else
        sed -i 's/^#### Deliberation$/&\n\nTried./' TODO.md
    fi
}
cd "$dir"
vc-x1 init ws --local-remotes "$dir/remotes"
cd ws
EOS
    before "$head"
    echo 'echo "== the example"'
    while IFS= read -r line; do
        [ -n "$line" ] || continue
        cmd=$line
        case "$line" in '$EDITOR TODO.md'*) cmd=edit ;; esac
        printf 'printf "%%s\\n" %q\n' "\$ $line"
        case "$line" in
        *"# refused"*)
            cmd=${cmd%%  #*}
            printf 'if %s; then echo "NOT REFUSED"; exit 1; fi\n' "$cmd"
            ;;
        *) printf '%s\n' "$cmd" ;;
        esac
    done <"$dir/body"
    echo 'echo "== the checks"'
    after "$head"
    echo 'vc-x1 check desc -s b'
    if grep -Eq '^vc-x1 cycle (land .*|.* --land) --push' "$dir/body"; then
        cat <<'EOS'
for repo in . .agent-session; do
    test "$(jj -R $repo log -r main --no-graph -T commit_id)" = \
        "$(jj -R $repo log -r main@origin --no-graph -T commit_id)"
done
test -z "$(jj diff --summary)"
EOS
    fi
}

# run_one <dir>: run the example. `why` says what went wrong, and is
# empty for a pass.
run_one() {
    local dir=$1 line rc=0
    if [ ! -f "$dir/body" ]; then
        echo "it has no bash block" >"$dir/why"
        return
    fi
    write_run "$dir" >"$dir/run.sh"
    mkdir -p "$dir/home"
    HOME=$dir/home XDG_CONFIG_HOME=$dir/home/.config \
        timeout 90 bash "$dir/run.sh" >"$dir/out" 2>&1 </dev/null || rc=$?
    if [ "$rc" -ne 0 ]; then
        echo "it stopped at the last command below, exit $rc" >"$dir/why"
        return
    fi
    : >"$dir/why"
    [ -f "$dir/text" ] || return
    while IFS= read -r line; do
        grep -qxF -- "$line" "$dir/out" || echo "not printed: $line" >>"$dir/why"
    done <"$dir/text"
}

dirs=("$ROOT"/[0-9][0-9])
if [ ! -d "${dirs[0]}" ]; then
    echo "cycle-examples: no example under '### Cycle examples' in $README" >&2
    exit 1
fi
# Four at a time.
for dir in "${dirs[@]}"; do
    while [ "$(jobs -rp | wc -l)" -ge 4 ]; do wait -n; done
    run_one "$dir" &
done
wait

failed=0
k=0
for dir in "${dirs[@]}"; do
    k=$((k + 1))
    if [ -s "$dir/why" ] || [ ! -e "$dir/why" ]; then
        failed=$((failed + 1))
        echo "  $k/${#dirs[@]} NOT OK: $(cat "$dir/heading")"
        [ ! -e "$dir/why" ] || sed 's/^/    /' "$dir/why"
        [ ! -e "$dir/out" ] || tail -n 15 "$dir/out" | sed 's/^/    | /'
        echo "    all of it: $dir/out"
    else
        echo "  $k/${#dirs[@]} ok: $(cat "$dir/heading")"
    fi
done
echo "  ${#dirs[@]} examples, $failed failed"
[ "$failed" -eq 0 ] || exit 1
[ "$fresh" -eq 0 ] || rm -rf "$ROOT"
