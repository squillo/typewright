#!/usr/bin/env bash
# scripts/verify.sh: the one command that decides whether this repository is ready. THIN GLUE, FAIL-CLOSED:
# every step runs a cargo tool and nothing else, the first failure stops the run, and a missing tool is a
# FAILURE (a gate that could not run has not passed). There is no CI service: this is the CI, run locally
# before any push.
#
#   bash scripts/verify.sh
#
# The repository has three cargo roots, each with its own lock: the crate itself (`.`), the independent oxc
# oracle (`oracle/`) and the Boa harness (`harness/`). The two engine-linking roots are DEV-ONLY and are
# never dependencies of the crate. Steps, in order (the toolchain is pinned by rust-toolchain.toml):
#   1  fmt          cargo fmt --check                          (every root)
#   2  clippy       warnings denied, all targets, all features  (every root)
#   3  test         the crate, default features, serialised; also writes the corpus
#   4  test         the crate, all features
#   5  doc          rustdoc with warnings denied                (the crate)
#   6  wasm32       the library builds for wasm32-unknown-unknown and wasm32-wasip1 (the crate)
#   7  deny         advisories, bans, licenses, sources         (every root; policy in each deny.toml)
#   8  oracle       the independent oxc check of the generated TypeScript/JavaScript corpus
#   9  harness      round-trip vectors executed through the one Boa harness
#
# NOT part of this run, because it is slow (one cargo test per mutant) and edits source files while it runs:
# the mutation gates, which prove the tests above can FAIL. Run all nine before any push that changes code:
#   bash scripts/mutate.sh                                              the typed layer (scripts/mutants.tsv)
#   bash scripts/mutate.sh scripts/mutants-harness.tsv harness          the harness (scripts/mutants-harness.tsv)
#   bash scripts/mutate.sh scripts/mutants-printer.tsv .                the ES module printer (scripts/mutants-printer.tsv),
#                                                                       judged by the crate's own byte pins, not the harness
#   bash scripts/mutate.sh scripts/mutants-syntax.tsv . --all-features  the parse-only check (scripts/mutants-syntax.tsv),
#                                                                       whose code exists only behind the `syntax` feature
#   TYPEWRIGHT_CORPUS=$PWD/target/tmp/typewright-corpus bash scripts/mutate.sh scripts/mutants-oracle.tsv oracle   the oracle (scripts/mutants-oracle.tsv),
#                                                                       judged by every oracle test; run verify.sh first (it writes the corpus)
#   bash scripts/mutate.sh scripts/mutants-digest.tsv . "--test printer_digest"  the model-side digest walker (scripts/mutants-digest.tsv)
#   bash scripts/mutate.sh scripts/mutants-host-core.tsv . "--lib"      the core's navigation types (scripts/mutants-host-core.tsv)
#   bash scripts/mutate.sh scripts/mutants-host.tsv harness             host state: storage, cookies, location (scripts/mutants-host.tsv)
#   bash scripts/mutate.sh scripts/mutants-timers.tsv harness           timers and AdvanceTime (scripts/mutants-timers.tsv)

set -u
cd "$(dirname "$0")/.." || exit 1
ROOT=$(pwd)
CORPUS=$ROOT/target/tmp/typewright-corpus
ROOTS=". oracle harness"
step=0

die() { echo; echo "VERIFY FAILED at step $step: $*" >&2; exit 1; }
need() { command -v "$1" >/dev/null 2>&1 || die "missing tool: $1 (a gate that cannot run is not a pass)"; }
run() { step=$((step + 1)); printf '\n== %s: %s\n' "$step" "$*"; }
# Runs "$@" inside the cargo root $1 (a path relative to the repository root).
in_root() { root=$1; shift; ( cd "$ROOT/$root" && "$@" ); }

need cargo
cargo clippy --version >/dev/null 2>&1 || die "missing tool: cargo clippy"
cargo deny --version >/dev/null 2>&1 || die "missing tool: cargo-deny"
installed=$(rustup target list --installed 2>/dev/null)
for target in wasm32-unknown-unknown wasm32-wasip1; do
  case "$installed" in *"$target"*) ;; *) die "missing rustup target: $target" ;; esac
done

run "fmt ($ROOTS)"
for root in $ROOTS; do in_root "$root" cargo fmt --check || die "$root is not formatted"; done

run "clippy, warnings denied ($ROOTS)"
for root in $ROOTS; do
  in_root "$root" cargo clippy --all-targets --all-features --locked -- -D warnings || die "clippy ($root)"
done

run "test, default features (writes the corpus)"
rm -rf "$CORPUS"
cargo test --locked --no-fail-fast -- --test-threads 1 || die "tests (default features)"
[ -d "$CORPUS" ] || die "the tests wrote no corpus at $CORPUS"

run "test, all features"
cargo test --all-features --locked --no-fail-fast -- --test-threads 1 || die "tests (all features)"

run "doc, warnings denied"
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features --locked || die "rustdoc"

run "wasm32"
cargo check --lib --target wasm32-unknown-unknown --locked || die "wasm32-unknown-unknown"
cargo check --lib --target wasm32-wasip1 --locked || die "wasm32-wasip1"

run "deny ($ROOTS)"
for root in $ROOTS; do in_root "$root" cargo deny --locked check || die "cargo deny ($root)"; done

run "oracle, over the corpus the tests just wrote"
log=$(mktemp)
in_root oracle env TYPEWRIGHT_CORPUS="$CORPUS" cargo test --locked --no-fail-fast -- --test-threads 1 --nocapture 2>&1 | tee "$log"
[ "${PIPESTATUS[0]}" -eq 0 ] || { rm -f "$log"; die "oracle tests"; }
# The count is the proof the gate looked at something: a missing count is a failure, not a note.
grep -oE 'corpus: [0-9]+ pair\(s\) verified in [^ ]+' "$log" || { rm -f "$log"; die "no 'corpus: N pair(s) verified' line"; }
rm -f "$log"

run "harness, vectors through the one Boa harness"
log=$(mktemp)
in_root harness cargo test --locked --no-fail-fast -- --test-threads 1 2>&1 | tee "$log"
[ "${PIPESTATUS[0]}" -eq 0 ] || { rm -f "$log"; die "harness tests"; }
# A harness that ran no test has proven nothing: at least one non-empty `test result` line must exist.
grep -qE 'test result: ok\. [1-9][0-9]* passed' "$log" || { rm -f "$log"; die "the harness ran no tests"; }
rm -f "$log"

echo; echo "VERIFY OK: every step passed."
