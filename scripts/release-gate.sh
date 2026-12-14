#!/usr/bin/env bash
# scripts/release-gate.sh: everything that must be true of a tree before it is pushed, in one command. THIN GLUE,
# FAIL-CLOSED, and it NEVER PUSHES: it ends by printing the commit that is ready, and a person pushes that exact sha.
#
#   bash scripts/release-gate.sh --bash-output FILE     the whole gate (below); writes mutation-receipt.txt
#   bash scripts/release-gate.sh --export-only          step 6 alone, on a committed tree
#
# Two kinds of tree, told apart by the tree itself:
#   a CHECKOUT (a .git here)   the commit is HEAD, git says what is modified, and step 6's export is `git archive HEAD`.
#   a PLAIN TREE (no .git)     the M1 Max, on the owner's ruling "Plain tree, no git" (2026-11-18): no checkout or clone of a
#                              repository lives outside its one main tree. The tree is an export of ONE commit, unpacked
#                              over the build caches, and two more arguments are required:
#                                --export DIR   the same export, kept unchanged; "modified" means differs from it
#                                --label FILE   two lines written where the export was made: `commit SHA` and
#                                               `mutate_changed EPOCH` (the time of the last commit that touched mutate/)
#                              A plain tree never commits: when step 5 rewrites the receipt, the receipt is carried back
#                              to the main tree and committed there, and that commit's export runs --export-only.
#
# Steps, in order; the first failure stops the run:
#   1  clean      no tracked file is modified (the gate judges a commit, not a working tree)
#   2  verify     bash scripts/verify.sh, every step its header lists; its last, the strict TypeScript check of the
#                 typed-layer corpus, runs the tools scripts/ts-tools.sh pins and fetches into .gate/ts-tools (skipped
#                 by the modified-file check, as the ledger is), so a host's first run needs the network
#   3  mutate     the runner over every gate it judges (19 of the table's 20: all but `mutate`, whose verdict is FILE),
#                 with ONE served kill per gate killed again (--reverify 1), each judge given 3600 s (--timeout 3600)
#   4  corpus     the corpus is regenerated from the tree: step 3's mutants write pairs into the same directory, and
#                 the receipt hashes that directory for the oracle gate
#   5  receipt    receipt write, then receipt verify
#   6  export     a fresh export of the commit (its files, no .git) builds its own corpus and passes receipt verify. It
#                 needs the receipt COMMITTED, so when step 5 changed mutation-receipt.txt the run stops with exit 3:
#                 commit it, then --export-only.
#
# FILE is the bash judge's output for the `mutate` gate (bash scripts/mutate-all.sh --only mutate writes
# target/mutation/mutate.out). It has no default, so a stale file is never picked up by accident, and it is REFUSED
# when it is older than the last commit that touched mutate/, or when mutate/ has uncommitted changes: the receipt
# binds that gate to the hash of mutate/ only, so an old output would be accepted for new code.
#
# NOT DONE HERE: the push, and the bash judge's own run (hours). This script is not mutation-tested; no list covers it.
#
# Revision History
# - 2026-11-16T01:00:00Z @AI(typewright-v1 phase 1): NEW. It replaces the lost typewright-push.sh's checks (verify, receipt
#   verify, one re-kill per gate, receipt verify in a fresh clone) and adds the corpus regeneration that the 2026-11-15
#   re-judge showed the receipt needs. It does not push.
# - 2026-11-18T23:55:35Z @AI(typewright-v1, on the owner's ruling "Plain tree, no git"): step 6 judges a fresh EXPORT of the
#   commit instead of a clone (`--clone-only` is now `--export-only`), and a tree with no .git runs the whole gate
#   against the export it was unpacked from (`--export`, `--label`).
# - 2026-11-21T00:48:22Z @AI(typewright-v1 TW-7 step (a), on the owner's ruling "New dom-gen/ root"): step 3 also runs the `dom-gen` gate, appended
#   last as in the table; the receipt covers every gate of the table, so a run without it could not write one.
# - 2026-11-27T23:49:13Z @AI(typewright-v1 audit SPD-1 and REL-11, on the owner's ruling "Gate in the M1's Linux VM"): the bash output's age is read
#   with GNU `stat -c %Y` first and BSD `stat -f %m` second. GNU stat takes `-f %m FILE` as a file-system query on two operands:
#   it prints a dump and fails, so on Linux the old order captured the dump and a number and died with a wrong "older than".
# - 2026-11-30T04:42:41Z @AI(typewright-v1 SPD-1 step R10, on the owner's ruling "Stop it, gate the newest (Recommended)"): step 3 gives
#   each judge 3600 s (`--timeout 3600`; the runner's default is 1800). On 3416a20 the macOS gate's printer family crashed 29
#   judges at 1800 s while new test binaries waited to run, and a family with one crash cannot pass.
# - 2026-12-12T17:10:16Z @AI(typewright-v1 0.2.0 Phase A, on the owner's ruling "Close all four as 0.2.0 (Recommended)"): the step table says verify.sh
#   now ends with the strict TypeScript check and that its pinned tools live under .gate/ts-tools; no code changed.
# - 2026-12-14T07:56:45Z @AI(typewright-v1 0.2.0 Phase C P, on the owner's rulings "Sealed macros (Recommended)" and "New 20th gate (Recommended)"): step 3 also runs the `backstop`
#   gate, appended last as in the table (the trybuild cases that build programs bypassing the sealed macros, which the crate's
#   other gates now skip); the receipt covers every gate of the table, so a run without it could not write one. The step
#   table counts the gates step 3 runs.

set -u
cd "$(dirname "$0")/.." || exit 1
ROOT=$(pwd)
GATES=digest,host-core,sink,syntax,printer,typed,harness,host,timers,window,attributes,sink-host,selectors,nodelist,tree,fetch,oracle,dom-gen,backstop
LEDGER=$ROOT/.gate/mutation-ledger
TOOL=$ROOT/mutate/target/debug/typewright-mutate
step=0

die() { echo; echo "RELEASE GATE FAILED at step $step: $*" >&2; exit 1; }
run() { step=$((step + 1)); printf '\n== %s: %s\n' "$step" "$*"; }

bash_output=""
export_only=0
export_dir=""
label=""
while [ $# -gt 0 ]; do
  case "$1" in
    --bash-output) [ $# -ge 2 ] || die "--bash-output needs a FILE"; bash_output=$2; shift 2 ;;
    --export-only) export_only=1; shift ;;
    --export) [ $# -ge 2 ] || die "--export needs a DIR"; export_dir=$2; shift 2 ;;
    --label) [ $# -ge 2 ] || die "--label needs a FILE"; label=$2; shift 2 ;;
    *) die "unknown argument: $1" ;;
  esac
done

plain=0
[ -e "$ROOT/.git" ] || plain=1
if [ "$plain" -eq 1 ]; then
  [ -n "$export_dir" ] && [ -d "$export_dir" ] || die "a plain tree needs --export DIR, the export it was unpacked from"
  [ -n "$label" ] && [ -f "$label" ] || die "a plain tree needs --label FILE, naming the export's commit"
  [ ! -e "$export_dir/.git" ] || die "$export_dir holds a .git: it is not an export"
  commit=$(awk '$1 == "commit" { print $2 }' "$label")
  mutate_changed=$(awk '$1 == "mutate_changed" { print $2 }' "$label")
  [ -n "$commit" ] && [ -n "$mutate_changed" ] || die "$label does not name a commit and mutate_changed"
fi

# The commit the gate judges.
head_commit() { if [ "$plain" -eq 1 ]; then echo "$commit"; else git rev-parse HEAD; fi; }

# The files of the commit that differ in this tree (a plain tree: from its export). A file the commit does not hold is
# not listed, as git's --untracked-files=no does not; build output under target/ and the ledger under .gate/ are skipped.
modified() {
  if [ "$plain" -eq 1 ]; then
    diff -rq -x target -x .gate "$export_dir" "$ROOT" 2>&1 | grep -v -F -e "Only in $ROOT:" -e "Only in $ROOT/"
  else
    git status --porcelain --untracked-files=no
  fi
}

clean() { [ -z "$(modified)" ]; }

export_check() {
  run "export: a fresh export of the commit passes receipt verify"
  clean || die "a tracked file is modified: the export check judges the commit, so commit first"
  head=$(head_commit) || die "no commit"
  dir=$(mktemp -d) || die "no scratch directory"
  mkdir "$dir/export" || die "no export directory"
  if [ "$plain" -eq 1 ]; then
    cp -R "$export_dir/." "$dir/export/" || die "copy the export"
  else
    git archive --format=tar -o "$dir/commit.tar" HEAD || die "git archive"
    tar -x -f "$dir/commit.tar" -C "$dir/export" || die "unpack the export"
    rm -f "$dir/commit.tar"
  fi
  [ ! -e "$dir/export/.git" ] || die "the export holds a .git"
  # The receipt's oracle entry covers the corpus, which is build output: the export writes its own.
  ( cd "$dir/export" && cargo test --locked --no-fail-fast -- --test-threads 1 ) >"$dir/corpus.log" 2>&1 \
    || { tail -20 "$dir/corpus.log"; die "the export's tests (they write its corpus); log kept at $dir/corpus.log"; }
  "$TOOL" receipt verify --repository "$dir/export" --receipt "$dir/export/mutation-receipt.txt" \
    || die "receipt verify in the fresh export (kept at $dir/export)"
  rm -rf "$dir"
  printf '\nRELEASE GATE OK: %s is ready. This script does not push.\n' "$head"
}

cargo build --quiet --locked --manifest-path mutate/Cargo.toml || die "the orchestrator does not build"

if [ "$export_only" -eq 1 ]; then
  step=5
  export_check
  exit 0
fi

run "clean: no tracked file is modified"
clean || die "a tracked file is modified: commit the change first, the gate judges a commit"

[ -n "$bash_output" ] || die "no --bash-output FILE (the bash judge's output for the mutate gate)"
[ -f "$bash_output" ] || die "$bash_output is not a file"
if [ "$plain" -eq 1 ]; then
  diff -rq -x target "$export_dir/mutate" "$ROOT/mutate" >/dev/null || die "mutate/ differs from the commit: the bash judge must run on committed code"
  changed=$mutate_changed
else
  git diff --quiet HEAD -- mutate || die "mutate/ has uncommitted changes: the bash judge must run on committed code"
  changed=$(git log -1 --format=%ct -- mutate) || die "cannot read mutate/'s last commit"
fi
judged=$(stat -c %Y "$bash_output" 2>/dev/null || stat -f %m "$bash_output") || die "cannot read the age of $bash_output"
[ "$judged" -ge "$changed" ] || die "$bash_output is older than the last commit that touched mutate/: run bash scripts/mutate-all.sh --only mutate again"

run "verify"
bash scripts/verify.sh || die "verify.sh"

run "mutate: every runner gate, one served kill per gate killed again"
"$TOOL" run --repository . --only "$GATES" --ledger "$LEDGER" --output target/mutation-release --reverify 1 --timeout 3600 \
  || die "a mutation gate did not hold (see target/mutation-release/*.out)"

run "corpus: regenerated from the tree"
rm -rf target/tmp/typewright-corpus target/tmp/typewright-html-corpus
cargo test --locked --no-fail-fast -- --test-threads 1 >/dev/null 2>&1 || die "the tests that write the corpus"
clean || die "a tracked file changed during the gate: a mutant may not have been restored"

run "receipt: write, then verify"
"$TOOL" receipt write --repository . --ledger "$LEDGER" --receipt mutation-receipt.txt --bash-output "$bash_output" \
  || die "receipt write"
"$TOOL" receipt verify --repository . --receipt mutation-receipt.txt || die "receipt verify"

if ! clean; then
  echo
  echo "RELEASE GATE: mutation-receipt.txt was rewritten for $(head_commit). Commit it, then run:"
  echo "  bash scripts/release-gate.sh --export-only"
  exit 3
fi
export_check
