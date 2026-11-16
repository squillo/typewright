#!/usr/bin/env bash
# scripts/release-gate.sh: everything that must be true of a tree before it is pushed, in one command. THIN GLUE,
# FAIL-CLOSED, and it NEVER PUSHES: it ends by printing the commit that is ready, and a person pushes that exact sha.
#
#   bash scripts/release-gate.sh --bash-output FILE     the whole gate (below); writes mutation-receipt.txt
#   bash scripts/release-gate.sh --clone-only           step 6 alone, on a committed tree
#
# Steps, in order; the first failure stops the run:
#   1  clean      no tracked file is modified (the gate judges a commit, not a working tree)
#   2  verify     bash scripts/verify.sh
#   3  mutate     the runner over every gate it judges, with ONE served kill per gate killed again (--reverify 1)
#   4  corpus     the corpus is regenerated from the tree: step 3's mutants write pairs into the same directory, and
#                 the receipt hashes that directory for the oracle gate
#   5  receipt    receipt write, then receipt verify
#   6  clone      a fresh clone of HEAD builds its own corpus and passes receipt verify. It needs the receipt COMMITTED,
#                 so when step 5 changed mutation-receipt.txt the run stops with exit 3: commit it, then --clone-only.
#
# FILE is the bash judge's output for the `mutate` gate (bash scripts/mutate-all.sh --only mutate writes
# target/mutation/mutate.out). It has no default, so a stale file is never picked up by accident, and it is REFUSED
# when it is older than the last commit that touched mutate/, or when mutate/ has uncommitted changes: the receipt
# binds that gate to the hash of mutate/ only, so an old output would be accepted for new code.
#
# NOT DONE HERE: the push, and the bash judge's own run (hours). This script is not mutation-tested; no list covers it.
#
# Revision History
# - 2026-11-16T01:00:00Z @AI(PRD-875-EXT phase 1): NEW. It replaces the lost typewright-push.sh's checks (verify, receipt
#   verify, one re-kill per gate, receipt verify in a fresh clone) and adds the corpus regeneration that the 2026-11-15
#   re-judge showed the receipt needs. It does not push.

set -u
cd "$(dirname "$0")/.." || exit 1
ROOT=$(pwd)
GATES=digest,host-core,sink,syntax,printer,typed,harness,host,timers,window,attributes,sink-host,selectors,nodelist,tree,fetch,oracle
LEDGER=$ROOT/.gate/mutation-ledger
TOOL=$ROOT/mutate/target/debug/typewright-mutate
step=0

die() { echo; echo "RELEASE GATE FAILED at step $step: $*" >&2; exit 1; }
run() { step=$((step + 1)); printf '\n== %s: %s\n' "$step" "$*"; }

bash_output=""
clone_only=0
while [ $# -gt 0 ]; do
  case "$1" in
    --bash-output) [ $# -ge 2 ] || die "--bash-output needs a FILE"; bash_output=$2; shift 2 ;;
    --clone-only) clone_only=1; shift ;;
    *) die "unknown argument: $1" ;;
  esac
done

clean() { [ -z "$(git status --porcelain --untracked-files=no)" ]; }

clone_check() {
  run "clone: a fresh clone of HEAD passes receipt verify"
  clean || die "a tracked file is modified: the clone check judges HEAD, so commit first"
  head=$(git rev-parse HEAD) || die "no HEAD"
  dir=$(mktemp -d) || die "no scratch directory"
  git clone --quiet --no-hardlinks "$ROOT" "$dir/clone" || die "git clone"
  [ "$(git -C "$dir/clone" rev-parse HEAD)" = "$head" ] || die "the clone is not at $head"
  # The receipt's oracle entry covers the corpus, which is build output: the clone writes its own.
  ( cd "$dir/clone" && cargo test --locked --no-fail-fast -- --test-threads 1 ) >"$dir/corpus.log" 2>&1 \
    || { tail -20 "$dir/corpus.log"; die "the clone's tests (they write its corpus); log kept at $dir/corpus.log"; }
  "$TOOL" receipt verify --repository "$dir/clone" --receipt "$dir/clone/mutation-receipt.txt" \
    || die "receipt verify in the fresh clone (kept at $dir/clone)"
  rm -rf "$dir"
  printf '\nRELEASE GATE OK: %s is ready. This script does not push.\n' "$head"
}

cargo build --quiet --locked --manifest-path mutate/Cargo.toml || die "the orchestrator does not build"

if [ "$clone_only" -eq 1 ]; then
  step=5
  clone_check
  exit 0
fi

run "clean: no tracked file is modified"
clean || die "a tracked file is modified: commit the change first, the gate judges a commit"

[ -n "$bash_output" ] || die "no --bash-output FILE (the bash judge's output for the mutate gate)"
[ -f "$bash_output" ] || die "$bash_output is not a file"
git diff --quiet HEAD -- mutate || die "mutate/ has uncommitted changes: the bash judge must run on committed code"
judged=$(stat -f %m "$bash_output" 2>/dev/null || stat -c %Y "$bash_output") || die "cannot read the age of $bash_output"
changed=$(git log -1 --format=%ct -- mutate) || die "cannot read mutate/'s last commit"
[ "$judged" -ge "$changed" ] || die "$bash_output is older than the last commit that touched mutate/: run bash scripts/mutate-all.sh --only mutate again"

run "verify"
bash scripts/verify.sh || die "verify.sh"

run "mutate: every runner gate, one served kill per gate killed again"
"$TOOL" run --repository . --only "$GATES" --ledger "$LEDGER" --output target/mutation-release --reverify 1 \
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
  echo "RELEASE GATE: mutation-receipt.txt was rewritten for this tree. Commit it, then run:"
  echo "  bash scripts/release-gate.sh --clone-only"
  exit 3
fi
clone_check
