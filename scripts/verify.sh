#!/usr/bin/env bash
# scripts/verify.sh: the one command that decides whether this repository is ready. THIN GLUE, FAIL-CLOSED:
# every step runs a cargo tool and nothing else, except the last, which runs the pinned TypeScript compiler; the first
# failure stops the run, and a missing tool is a FAILURE (a gate that could not run has not passed). There is no CI
# service: this is the CI, run locally before any push.
#
#   bash scripts/verify.sh
#
# The repository has five cargo roots, each with its own lock: the crate itself (`.`), the independent oxc
# oracle (`oracle/`), the Boa harness (`harness/`), the mutation orchestrator (`mutate/`) and the DOM generator
# (`dom-gen/`). The four dev roots are never dependencies of the crate. Steps, in order (the toolchain is pinned by
# rust-toolchain.toml):
#   1  fmt          cargo fmt --check                          (every root)
#   2  clippy       warnings denied, all targets, all features  (every root)
#   3  test         the crate, default features, serialised; also writes the corpus
#   4  test         the crate, all features
#   5  doc          rustdoc with warnings denied                (every root)
#   6  wasm32       the library builds for wasm32-unknown-unknown and wasm32-wasip1 (the crate), with default
#                   features and with every generated DOM area (`dom-all`)
#   7  deny         advisories, bans, licenses, sources         (every root; policy in each deny.toml)
#   8  oracle       the independent oxc check of the generated TypeScript/JavaScript corpus
#   9  harness      round-trip vectors executed through the one Boa harness
#  10  mutate       the orchestrator's own tests, including its parity with the bash gate tools over every list and the
#                   mutation receipt's own tests (it must print `mutate receipt: N gate(s), M row(s), 0 skipped`)
#  11  dom-gen      the generator's model of the vendored lib.dom.d.ts and the agreement check of the crate's hand
#                   markers against it (it reads ../src)
#  12  dom areas    the library checks with each generated DOM area alone (each `dom-*` feature `dom-all` lists, which
#                   dom-gen's freshness test holds to its area table)
#  13  ts check     strict `tsc` over every typed-layer program the tests of steps 3 and 4 wrote (scripts/ts-check.sh),
#                   each `.ts` and `.audit.ts` alone with the files it imports, with the real @types/chrome as the only
#                   types; the compiler is the one scripts/ts-tools.sh pins and fetches into .gate/ts-tools (no system
#                   install; the first run needs the network). It must print `ts check: N typed file(s) checked, N
#                   CLEAN, 0 DIRTY`
#
# NOT part of this run, because it is slow (one cargo test per mutant) and edits source files while it runs:
# the mutation gates, which prove the tests above can FAIL. Run them all before any push that changes code, and WRITE
# the receipt (`typewright-mutate receipt write`): a push now needs `mutation-receipt.txt`, and scripts/release-gate.sh
# (the one command to run before a push) fails unless `typewright-mutate receipt verify` says it describes this exact tree:
#
#   bash scripts/mutate-all.sh          every gate, in two lanes (the oracle's own tree in parallel, the rest one
#                                       at a time); it exits non-zero unless every gate held. `--list` prints the
#                                       table of gates, their mutant lists and the judge each one uses.
#

# Revision History
# - 2026-11-16T02:20:00Z @AI(typewright-v1 phase 1): the two comments that named typewright-push.sh (a script that no longer exists) name
#   scripts/release-gate.sh, which is in this directory.
# - 2026-11-15T08:45:00Z @AI(typewright-v1 TW-12): step 5 builds the docs of EVERY root with warnings denied, not the crate's alone: a broken
#   intra-doc link sat in the harness (dom/get_class_list.rs) because only the core's docs were ever built.
# - 2026-10-26T05:45:00Z @AI(typewright-v1 P14 phase 1): the fourth root `mutate/` (fmt, clippy, deny via ROOTS) and step 10, its own tests; the step
#   requires the printed `mutate parity: N row(s)` line, so a run that compared no list cannot pass.
# - 2026-10-28T01:40:00Z @AI(typewright-v1 P14 phase 3): step 10 also requires the four lines phase 3's live-file tests print (`mutate digest:`, `keys:`, `reads:`, `instrument:`), each with a count above zero.
# - 2026-10-28T17:20:00Z @AI(typewright-v1 P14 phase 4): a PRECONDITION before step 1: `typewright-mutate pending` must say no journal entry is pending (a possibly-mutated tree is never verified, and so never pushed); a check that cannot run fails closed.
# - 2026-11-06T19:40:27Z @AI(typewright-v1 P14 phase 5): step 10 also requires the line the mutation receipt's live test prints (`mutate receipt: N gate(s), M row(s), 0 skipped`, counts above zero), and the header says a push now needs a mutation receipt.
# - 2026-11-18T14:11:00Z @AI(typewright-v1 TW-11 L12, the Svelte oracle): step 8 also requires the `svelte corpus: N component(s) verified` line (N above zero): the oracle's reading of every printed Svelte component, which the generator's tests write into the same corpus directory.
# - 2026-11-18T23:59:11Z @AI(typewright-v1, on the owner's ruling "Plain tree, no git"): a comment says "fresh export" where it said "fresh clone"; the release gate no longer clones.
# - 2026-11-20T21:09:34Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): the fifth root `dom-gen/` (fmt, clippy, doc, deny via ROOTS) and step 11, its own tests; like the harness step, it requires a non-empty `test result` line.
# - 2026-11-25T21:30:36Z @AI(typewright-v1 TW-7 step (d), the plan's §6 "feature matrix in verify.sh"): step 6 also builds wasm32 with `dom-all`, and step 12 checks the library with each DOM area alone; an empty area list is a failure.
# - 2026-12-12T17:06:29Z @AI(typewright-v1 0.2.0 Phase A, on the owner's ruling "Close all four as 0.2.0 (Recommended)"): step 13, LAST, the strict TypeScript check of every typed-layer program (scripts/ts-check.sh), which must print a `ts check:` line with no DIRTY file; the pinned tools are fetched before step 1 (scripts/ts-tools.sh), so a host that cannot get them fails before the long steps; step 3 also removes the imports directory beside the corpus.

set -u
cd "$(dirname "$0")/.." || exit 1
ROOT=$(pwd)
CORPUS=$ROOT/target/tmp/typewright-corpus
# The typed HTML sink's candidate constants live in their OWN directory: the pair checker refuses any entry
# that is not a .ts, .js or .digest file, by design.
HTML_CORPUS=$ROOT/target/tmp/typewright-html-corpus
# The files a corpus program imports live beside the corpus, one directory per pair: the oracle refuses any entry of the
# corpus directory that is not a corpus file.
CORPUS_IMPORTS=$ROOT/target/tmp/typewright-corpus-imports
ROOTS=". oracle harness mutate dom-gen"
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
# Step 13's pinned TypeScript tools, fetched (and hash-checked) now if they are not already in .gate/ts-tools, so a host
# that cannot get them fails here and not after the long steps.
bash scripts/ts-tools.sh || die "the pinned TypeScript tools (scripts/ts-tools.sh)"

# PRECONDITION, before step 1: no mutation may still be live. A mutation run writes a journal entry BEFORE it edits a
# file and removes it only after the original bytes are verified back, so an entry that is still there means a run
# was killed in between and a source file may hold a mutant. Verifying (or pushing: scripts/release-gate.sh runs this
# script, and its tests again in a fresh export) a tree in that state would certify the mutant (the owner's "journal" ruling,
# 2026-10-27; plan P14 phase 4, ruling D2). The definition of "pending" lives in ONE place, the orchestrator's
# `pending` command, and a tool that cannot run fails this closed.
in_root mutate cargo run --quiet --locked -- pending --repository "$ROOT" || die "a journal entry is pending or the check could not run: a source file may still hold a mutation (run: cargo run --manifest-path mutate/Cargo.toml -- recover)"

run "fmt ($ROOTS)"
for root in $ROOTS; do in_root "$root" cargo fmt --check || die "$root is not formatted"; done

run "clippy, warnings denied ($ROOTS)"
for root in $ROOTS; do
  in_root "$root" cargo clippy --all-targets --all-features --locked -- -D warnings || die "clippy ($root)"
done

run "test, default features (writes the corpus)"
rm -rf "$CORPUS" "$HTML_CORPUS" "$CORPUS_IMPORTS"
cargo test --locked --no-fail-fast -- --test-threads 1 || die "tests (default features)"
[ -d "$CORPUS" ] || die "the tests wrote no corpus at $CORPUS"
[ -d "$HTML_CORPUS" ] || die "the tests wrote no HTML sink corpus at $HTML_CORPUS"

run "test, all features"
cargo test --all-features --locked --no-fail-fast -- --test-threads 1 || die "tests (all features)"

run "doc, warnings denied ($ROOTS)"
for root in $ROOTS; do
  in_root "$root" env RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features --locked || die "rustdoc ($root)"
done

run "wasm32"
cargo check --lib --target wasm32-unknown-unknown --locked || die "wasm32-unknown-unknown"
cargo check --lib --target wasm32-wasip1 --locked || die "wasm32-wasip1"
cargo check --lib --target wasm32-unknown-unknown --features dom-all --locked || die "wasm32-unknown-unknown (dom-all)"
cargo check --lib --target wasm32-wasip1 --features dom-all --locked || die "wasm32-wasip1 (dom-all)"

run "deny ($ROOTS)"
for root in $ROOTS; do in_root "$root" cargo deny --locked check || die "cargo deny ($root)"; done

run "oracle, over the corpus the tests just wrote"
log=$(mktemp)
in_root oracle env TYPEWRIGHT_CORPUS="$CORPUS" TYPEWRIGHT_HTML_CORPUS="$HTML_CORPUS" cargo test --locked --no-fail-fast -- --test-threads 1 --nocapture 2>&1 | tee "$log"
[ "${PIPESTATUS[0]}" -eq 0 ] || { rm -f "$log"; die "oracle tests"; }
# The count is the proof the gate looked at something: a missing count is a failure, not a note.
grep -oE 'corpus: [0-9]+ pair\(s\) verified in [^ ]+' "$log" || { rm -f "$log"; die "no 'corpus: N pair(s) verified' line"; }
grep -oE 'html corpus: [1-9][0-9]* accepted constant\(s\) parsed' "$log" || { rm -f "$log"; die "no 'html corpus: N accepted constant(s) parsed' line"; }
grep -oE 'svelte corpus: [1-9][0-9]* component\(s\) verified in [^ ]+' "$log" || { rm -f "$log"; die "no 'svelte corpus: N component(s) verified' line"; }
rm -f "$log"

run "harness, vectors through the one Boa harness"
log=$(mktemp)
in_root harness cargo test --locked --no-fail-fast -- --test-threads 1 2>&1 | tee "$log"
[ "${PIPESTATUS[0]}" -eq 0 ] || { rm -f "$log"; die "harness tests"; }
# A harness that ran no test has proven nothing: at least one non-empty `test result` line must exist.
grep -qE 'test result: ok\. [1-9][0-9]* passed' "$log" || { rm -f "$log"; die "the harness ran no tests"; }
rm -f "$log"

run "mutate, the orchestrator's own tests (with its parity against the bash tools over every list)"
log=$(mktemp)
in_root mutate cargo test --locked --no-fail-fast -- --test-threads 1 --nocapture 2>&1 | tee "$log"
[ "${PIPESTATUS[0]}" -eq 0 ] || { rm -f "$log"; die "mutate tests"; }
# The count is the proof the parity test compared something: a missing or zero count is a failure, not a note.
grep -oE 'mutate parity: [1-9][0-9]* row\(s\) and [1-9][0-9]* occurrence\(s\)' "$log" || { rm -f "$log"; die "no 'mutate parity: N row(s)' line"; }
# Phase 3's live-file checks print one line each, and a run that did not print one did not run it: each needs a count above zero
# (digest: message lengths compared with the system tool; keys: files hashed; reads: sources scanned; instrument: sources checked).
grep -oE 'mutate digest: [1-9][0-9]* message length\(s\)' "$log" || { rm -f "$log"; die "no 'mutate digest: N message length(s)' line"; }
grep -oE 'mutate keys: [1-9][0-9]* file\(s\)' "$log" || { rm -f "$log"; die "no 'mutate keys: N file(s)' line"; }
grep -oE 'mutate reads: [1-9][0-9]* source file\(s\)' "$log" || { rm -f "$log"; die "no 'mutate reads: N source file(s)' line"; }
grep -oE 'mutate instrument: [1-9][0-9]* included source file\(s\)' "$log" || { rm -f "$log"; die "no 'mutate instrument: N included source file(s)' line"; }
# Phase 5's receipt: the live test prints it after encoding and verifying the live tree's gates, so a run that measured none, or skipped one, cannot pass.
grep -oE 'mutate receipt: [1-9][0-9]* gate\(s\), [1-9][0-9]* row\(s\), 0 skipped' "$log" || { rm -f "$log"; die "no 'mutate receipt: N gate(s), M row(s), 0 skipped' line"; }
rm -f "$log"

run "dom-gen, the model of the vendored lib.dom.d.ts and the agreement check of the hand markers"
log=$(mktemp)
in_root dom-gen cargo test --locked --no-fail-fast 2>&1 | tee "$log"
[ "${PIPESTATUS[0]}" -eq 0 ] || { rm -f "$log"; die "dom-gen tests"; }
# As with the harness: a run that ran no test has proven nothing.
grep -qE 'test result: ok\. [1-9][0-9]* passed' "$log" || { rm -f "$log"; die "dom-gen ran no tests"; }
rm -f "$log"

run "dom areas, the library with each generated area alone"
# The areas are the features `dom-all` lists in Cargo.toml; dom-gen's freshness test (step 11) holds that list to the
# area table. A matrix over no area has proven nothing.
areas=$(sed -n '/^dom-all = \[/,/^\]/p' Cargo.toml | grep -oE '"dom-[a-z-]+"' | tr -d '"')
[ -n "$areas" ] || die "no dom area is listed in Cargo.toml's dom-all"
for area in $areas; do
  cargo check --lib --features "$area" --locked || die "the library with $area alone"
done
echo "dom areas: $(echo "$areas" | wc -l | tr -d ' ') area(s) checked alone"

run "ts check, strict TypeScript over every typed-layer program of the corpus"
log=$(mktemp)
bash scripts/ts-check.sh "$CORPUS" "$CORPUS_IMPORTS" 2>&1 | tee "$log"
[ "${PIPESTATUS[0]}" -eq 0 ] || { rm -f "$log"; die "strict TypeScript: a typed-layer program is DIRTY, or the check could not run"; }
# The count is the proof the check looked at something: a missing or zero count is a failure, not a note.
grep -oE 'ts check: [1-9][0-9]* typed file\(s\) checked, [1-9][0-9]* CLEAN, 0 DIRTY' "$log" || { rm -f "$log"; die "no 'ts check: N typed file(s) checked, N CLEAN, 0 DIRTY' line"; }
rm -f "$log"

echo; echo "VERIFY OK: every step passed."
