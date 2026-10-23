#!/usr/bin/env bash
# scripts/verify.sh: the one command that decides whether this repository is ready. THIN GLUE, FAIL-CLOSED:
# every step runs a cargo tool and nothing else, the first failure stops the run, and a missing tool is a
# FAILURE (a gate that could not run has not passed). There is no CI service: this is the CI, run locally
# before any push.
#
#   bash scripts/verify.sh
#
# Steps, in order (each prints its own name; the toolchain is pinned by rust-toolchain.toml):
#   1  fmt          cargo fmt --check           (root and oracle)
#   2  clippy       warnings denied, all targets, all features (root and oracle)
#   3  test         default features, serialised; also writes the corpus
#   4  test         all features
#   5  doc          rustdoc with warnings denied
#   6  wasm32       the library builds for wasm32-unknown-unknown and wasm32-wasip1
#   7  deny         advisories, bans, licenses, sources (root and oracle; policy in deny.toml)
#   8  oracle       the independent oxc check of the generated TypeScript/JavaScript corpus

set -u
cd "$(dirname "$0")/.." || exit 1
ROOT=$(pwd)
CORPUS=$ROOT/target/tmp/typewright-corpus
step=0

die() { echo; echo "VERIFY FAILED at step $step: $*" >&2; exit 1; }
need() { command -v "$1" >/dev/null 2>&1 || die "missing tool: $1 (a gate that cannot run is not a pass)"; }
run() { step=$((step + 1)); printf '\n== %s: %s\n' "$step" "$*"; }

need cargo
cargo clippy --version >/dev/null 2>&1 || die "missing tool: cargo clippy"
cargo deny --version >/dev/null 2>&1 || die "missing tool: cargo-deny"
installed=$(rustup target list --installed 2>/dev/null)
for target in wasm32-unknown-unknown wasm32-wasip1; do
  case "$installed" in *"$target"*) ;; *) die "missing rustup target: $target" ;; esac
done

run "fmt (root, oracle)"
cargo fmt --check || die "root is not formatted"
( cd oracle && cargo fmt --check ) || die "oracle is not formatted"

run "clippy, warnings denied (root, oracle)"
cargo clippy --all-targets --all-features --locked -- -D warnings || die "clippy (root)"
( cd oracle && cargo clippy --all-targets --all-features --locked -- -D warnings ) || die "clippy (oracle)"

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

run "deny (root, oracle)"
cargo deny --locked check || die "cargo deny (root)"
( cd oracle && cargo deny --locked check ) || die "cargo deny (oracle)"

run "oracle, over the corpus the tests just wrote"
log=$(mktemp)
( cd oracle && TYPEWRIGHT_CORPUS="$CORPUS" cargo test --locked --no-fail-fast -- --test-threads 1 --nocapture ) 2>&1 | tee "$log"
[ "${PIPESTATUS[0]}" -eq 0 ] || { rm -f "$log"; die "oracle tests"; }
# The count is the proof the gate looked at something: a missing count is a failure, not a note.
grep -oE 'corpus: [0-9]+ pair\(s\) verified in [^ ]+' "$log" || { rm -f "$log"; die "no 'corpus: N pair(s) verified' line"; }
rm -f "$log"

echo; echo "VERIFY OK: every step passed."
