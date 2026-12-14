#!/usr/bin/env bash
# scripts/mutate-all.sh: run EVERY mutation gate, and say plainly whether all of them held. THIN GLUE, FAIL-CLOSED.
#
#   bash scripts/mutate-all.sh              run all gates (it regenerates the oracle's corpus itself)
#   bash scripts/mutate-all.sh --list       print the gate table and exit
#   bash scripts/mutate-all.sh --preflight  check every mutant fragment (the same check a run starts with), run nothing
#   bash scripts/mutate-all.sh --only NAME  run one gate (e.g. window), or a comma list (--only harness,host,oracle)
#
# WHY THIS EXISTS. The gates used to be launched by hand from a comment in verify.sh. They are slow (one
# `cargo test` per mutant, about 370 mutants), they edit source files in place, and a gate that was forgotten or
# half-run reads exactly like a gate that passed. This script is the one place that knows every gate, its
# mutant list, the cargo root it is judged in and the judge it uses, and it exits non-zero unless EVERY gate
# printed `MUTATION GATE OK`.
#
# TWO LANES, because that is what can safely overlap:
#   lane A: the oracle gate. It edits oracle/src only and has its own cargo root, lock and target directory,
#           and it reads the corpora the generator already wrote, so nothing it does can touch lane B.
#   lane B: every other gate, ONE AT A TIME. They edit the generator's or the harness's sources, and the
#           harness depends on the generator by path, so two of them at once would judge one mutant against
#           another's edit. Never run two lane-B gates together, and never push while any gate runs. (dom-gen's row
#           says A: the Rust runner judges it there, on a private snapshot of the crate; this tool runs it in lane B.)
#
# JUDGES. Each gate names the test targets that judge it, not "everything": a mutant is killed by any failing
# test, and what it costs is a rebuild plus one link per test binary (Boa is statically linked into each; measured
# 15 s apiece on this box), so a judge that links a binary that cannot see the mutant is pure cost. A narrowed
# judge can only ever produce MORE survivors than the full one, never fewer: a gate that still ends with zero
# survivors is at least as strong as the full-suite run was. If a narrowed gate shows a survivor, widen THAT
# gate's judge here and say so in the PRD; do not add an expected-survivor note to hide it.
# The crate's gates skip the suite's two trybuild modules (a build per case): typed_compile_fail is run by
# verify.sh, and typed_backstop, which BUILDS programs that bypass the sealed macros, is the backstop gate's whole
# judge, so only the rows it alone kills pay for its builds.
#
# GENERATED FILES carry no mutants: src/domain/ts_module/lib_class.rs, lib_type.rs and lib_generic.rs, and
# dom-gen/lib-names.txt, are written by dom-gen, and its freshness test (dom-gen/tests/fresh.rs, in the dom-gen gate's
# judge) fails on any byte that differs from what the generator writes, so every edit to them is killed by
# construction. Their generator's code is mutated instead (mutants-dom-gen.tsv).
#
# Revision History
# - 2026-12-14T07:56:45Z @AI(typewright-v1 0.2.0 Phase C P, on the owner's rulings "Sealed macros (Recommended)" and "New 20th gate (Recommended)"): the `backstop` gate, LAST in the table (mutate/src/gates.rs carries the same row, appended there too): list mutants-backstop.tsv, root `.`, judge `--all-features --test suite -- typed_backstop::`, lane B. The digest, sink, syntax and printer judges skip `typed_backstop::`, so its trybuild builds (88-151 s a mutant) no longer run inside every mutant of those four gates; the JUDGES paragraph says so.
# - 2026-11-30T19:32:35Z @AI(typewright-v1 SPD-1 step R10, found by the VM gate's first run): `target/` is made before the PRE-FLIGHT, whose
#   findings are written there; on a fresh tree the redirect failed, the findings file was never written, and the check passed in silence.
# - 2026-11-28T01:06:53Z @AI(typewright-v1 gate speed SPD-2, on the owner's ruling "dom-gen to lane A"): the `dom-gen` row says lane A, as mutate/src/gates.rs does (parity_gates compares them); this tool makes no snapshot, so it still runs dom-gen in lane B, live: lane B is every gate but the oracle.
# - 2026-11-27T23:50:33Z @AI(typewright-v1 SPD-4, on the owner's ruling "Root tests into one binary"): the digest, sink, syntax and printer judges name the crate's one test binary, `suite`, and skip its book_samples, examples_tour and typed_compile_fail modules (mutate/src/gates.rs says why and carries the same rows).
# - 2026-11-21T01:28:29Z @AI(typewright-v1 TW-7 step (b), on the owner's rulings "Refuse every lib name" and "Two tables"): the `dom-gen` gate's judge also runs `fresh`; the GENERATED FILES paragraph says why the generated lib tables carry no mutants. mutate/src/gates.rs carries the same row.
# - 2026-11-20T20:37:27Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): the `dom-gen` gate, LAST in the table (mutate/src/gates.rs carries the same row, appended there too). Lane B: it edits only dom-gen/src, but its agreement test reads the crate's src/rust and DomInterface table, which lane-B mutants edit.
# - 2026-11-19T15:56:14Z @AI(typewright-v1, the Rust front end, on the owner's ruling "Trace its serde impl"): the `printer` gate's judge builds with `--all-features`, so the `serde-trace` front end's library tests judge its mutants (as the `syntax` gate's does); mutate/src/gates.rs carries the same row.
# - 2026-10-26T05:50:00Z @AI(typewright-v1 P14 phase 1): the `mutate` gate (the orchestrator's own pure core, judged by its unit tests and the gate-table parity test; NOT by `parity_lists`, which reads live sources a concurrent gate may be editing, the design book ch15 §320).
# - 2026-10-26T10:30:00Z @AI(typewright-v1 P14 phase 2): the `mutate` gate's judge also runs `fixture_verdicts` (the end-to-end test on a copy of the fixture), the only test that kills a mutant in `run_mutant` or `applied_edit`.
# - 2026-10-28T16:20:00Z @AI(typewright-v1 P14 phase 4): the `mutate` gate's judge also runs `runner_fixture`, `runner_lanes` and `cli` (the Rust runner's end-to-end tests); `parity_gates` compares this table with the Rust one.
# - 2026-10-25T02:50:00Z @AI(typewright-v1 P1): the PRE-FLIGHT also refuses a mutant whose nth occurrence is in a commentor in `mod tests` (a no-op that "survives"); found when `TB03` of the fetch list did exactly that on the M1.
# - 2026-10-24T23:59:00Z @AI(typewright-v1 P1): the `fetch` gate (the harness's fetch, Response and Headers) and 20 core mutants for
#   FetchRequest, FetchMethod, FetchScript and FetchRow in `host-core`; `C04` retargeted to its nth 2 (the fetch request's `url:` line was inserted above the navigation's, so occurrence 1 no longer was the navigation).
# - 2026-10-24T23:30:00Z @AI(typewright-v1 P1): NEW. The table that scripts/verify.sh's header used to list by
# - 2026-10-24T22:50:00Z @AI(typewright-v1 P1): the oracle lane judges a PRIVATE SNAPSHOT of a corpus regenerated from the unmutated generator (the live one is rewritten by lane B's mutants: a race, found when an oracle baseline went red on stale files); no more "run verify.sh first".
# - 2026-10-24T22:00:00Z @AI(typewright-v1 P1): `--only a,b,c` takes a comma list of gates.
# - 2026-10-24T21:50:00Z @AI(typewright-v1 P1): the PRE-FLIGHT (every mutant fragment must occur nth times, counted as mutate.sh counts); it found `D01` stale after `closest` changed.
#   hand, two lanes, per-gate judges, and a summary that fails unless every gate held.

set -u
cd "$(dirname "$0")/.." || exit 1
ROOT=$(pwd)
OUT=$ROOT/target/mutation
CORPUS=$ROOT/target/tmp/typewright-corpus
HTML_CORPUS=$ROOT/target/tmp/typewright-html-corpus

# name | list | cargo root | judge flags (cargo test) | lane
GATES='digest|mutants-digest.tsv|.|--test suite -- --skip book_samples:: --skip examples_tour:: --skip typed_compile_fail:: --skip typed_backstop::|B
host-core|mutants-host-core.tsv|.|--lib|B
sink|mutants-sink.tsv|.|--lib --test suite -- --skip book_samples:: --skip examples_tour:: --skip typed_compile_fail:: --skip typed_backstop::|B
syntax|mutants-syntax.tsv|.|--all-features --lib --test suite -- --skip book_samples:: --skip examples_tour:: --skip typed_compile_fail:: --skip typed_backstop::|B
printer|mutants-printer.tsv|.|--all-features --lib --test suite -- --skip book_samples:: --skip examples_tour:: --skip typed_compile_fail:: --skip typed_backstop::|B
typed|mutants.tsv|harness|--lib --test suite|B
harness|mutants-harness.tsv|harness|--lib --test suite|B
host|mutants-host.tsv|harness|--lib --test suite|B
timers|mutants-timers.tsv|harness|--lib --test suite|B
window|mutants-window.tsv|harness|--lib --test suite|B
attributes|mutants-attributes.tsv|harness|--lib --test suite|B
sink-host|mutants-sink-host.tsv|harness|--lib --test suite|B
selectors|mutants-selectors.tsv|harness|--lib --test suite|B
nodelist|mutants-nodelist.tsv|harness|--lib --test suite|B
tree|mutants-tree.tsv|harness|--lib --test suite|B
fetch|mutants-fetch.tsv|harness|--lib --test suite|B
mutate|mutants-mutate.tsv|mutate|--lib --test parity_gates --test fixture_verdicts --test runner_fixture --test runner_lanes --test cli|B
oracle|mutants-oracle.tsv|oracle||A
dom-gen|mutants-dom-gen.tsv|dom-gen|--lib --test agreement --test model --test vendored --test fresh|A
backstop|mutants-backstop.tsv|.|--all-features --test suite -- typed_backstop::|B'
only=""
list=0
preflight=0
while [ $# -gt 0 ]; do
  case "$1" in
    --list) list=1; shift ;;
    --preflight) preflight=1; shift ;;
    --only) only=${2:-}; shift 2 ;;
    *) echo "unknown argument: $1" >&2; exit 2 ;;
  esac
done

if [ "$list" -eq 1 ]; then
  printf '%-11s %-26s %-8s %-4s %s\n' gate list root lane judge
  echo "$GATES" | while IFS='|' read -r name file root flags lane; do
    printf '%-11s %-26s %-8s %-4s %s\n' "$name" "$file" "$root" "$lane" "${flags:-(every oracle test)}"
  done
  exit 0
fi

# Never overlap with another run of the gates: they edit sources in place.
if pgrep -f "scripts/mutate.sh" >/dev/null 2>&1 || pgrep -f "scripts/mutate-all.sh" | grep -v "^$$\$" >/dev/null 2>&1; then
  echo "refusing: a mutation gate is already running (they edit source files in place)" >&2
  exit 2
fi
# Whether the gate `$1` was asked for: no --only means all, otherwise `--only a,b,c` names the gates wanted.
selected() {
  [ -z "$only" ] && return 0
  case ",$only," in *",$1,"*) return 0 ;; *) return 1 ;; esac
}

# The PRE-FLIGHT writes its findings under target/, which a fresh tree does not have yet: without it the redirect
# fails, no findings file is written, and the check passes in silence.
mkdir -p "$ROOT/target" || exit 1

# PRE-FLIGHT, in seconds, before any gate: every mutant's fragment must occur at least `nth` times in its file,
# counted exactly as mutate.sh counts them (index() over each line, strings passed through ENVIRON so a backslash
# is not interpreted). A stale fragment (the code it targeted moved) would otherwise stop its gate as NOT APPLIED
# after hours; the harness list lost `D01` this way when `closest` changed, and only this exact count saw it.
echo "$GATES" | while IFS='|' read -r name file root flags lane; do
  selected "$name" || continue
  awk -F'\t' '!/^#/ && NF >= 6 { print $1 "\t" $2 "\t" $3 "\t" $5 }' "scripts/$file" | while IFS=$'\t' read -r label target old nth; do
    seen=$(MUT_OLD="$old" awk 'BEGIN { o = ENVIRON["MUT_OLD"]; n = 0 }
      { l = $0; while ((i = index(l, o)) > 0) { n++; l = substr(l, i + length(o)) } }
      END { print n }' "$target" 2>/dev/null)
    if [ "${seen:-0}" -lt "$nth" ]; then
      echo "STALE $file $label: $seen occurrence(s) in $target, wanted $nth"
      continue
    fi
    # The nth occurrence must be CODE: one inside a comment or in the file's `mod tests` changes nothing the tests
    # run, so the mutant would "survive" for no reason (`TB03` did: occurrence 1 of its fragment was a doc comment).
    where=$(MUT_OLD="$old" MUT_NTH="$nth" awk 'BEGIN { o = ENVIRON["MUT_OLD"]; want = ENVIRON["MUT_NTH"] + 0; n = 0; hit = 0; ts = 0 }
      /^mod tests \{/ && !ts { ts = NR }
      { line[NR] = $0; if (!hit) { l = $0; while ((i = index(l, o)) > 0) { n++; if (n == want) { hit = NR; break } l = substr(l, i + length(o)) } } }
      END { if (!hit) exit; t = line[hit]; sub(/^[ \t]+/, "", t); if (substr(t, 1, 2) == "//") print "a comment"; else if (ts && hit > ts) print "the test module" }' "$target" 2>/dev/null)
    [ -z "$where" ] || echo "NOOP $file $label: occurrence $nth of the fragment in $target is in $where, so the mutant changes nothing the tests run"
  done
done > "$ROOT/target/.mutate-preflight" 2>&1
if [ -s "$ROOT/target/.mutate-preflight" ]; then
  cat "$ROOT/target/.mutate-preflight" >&2
  echo "refusing: stale or no-op mutant fragment(s) above (the code they target moved, or they target a comment or a test): retarget them first" >&2
  exit 2
fi
[ "$preflight" -eq 1 ] && { echo "pre-flight OK: every selected mutant fragment occurs, in code"; exit 0; }
mkdir -p "$OUT"
# THE ORACLE LANE READS A PRIVATE SNAPSHOT OF THE CORPUS, never the live one. The live corpus
# (target/tmp/typewright-corpus and -html-corpus) is written by every root-crate `cargo test`, and the printer, syntax,
# digest and sink gates run exactly those tests with a MUTANT compiled in, so while lane B runs the live directory holds
# mutated output. Reading it from lane A made the oracle gate race (a false red, or worse a false kill). So: regenerate
# the corpus from the UNMUTATED generator (the same command verify.sh uses), fail if that is red, and copy it; the
# oracle gate then judges against the copy. This also removes the old "run verify.sh first" ordering rule and the stale
# files a previous run left (a mutated printer once left a pair of the wrong kind, which failed an oracle baseline).
ORACLE_CORPUS=$OUT/oracle-corpus
ORACLE_HTML_CORPUS=$OUT/oracle-html-corpus
if selected oracle; then
  rm -rf "$CORPUS" "$HTML_CORPUS" "$ORACLE_CORPUS" "$ORACLE_HTML_CORPUS"
  echo "corpus: regenerating from the unmutated generator ..."
  if ! cargo test --locked --no-fail-fast -- --test-threads 1 >"$OUT/corpus-baseline.out" 2>&1; then
    echo "the UNMUTATED generator's tests fail, so there is no trustworthy corpus (see target/mutation/corpus-baseline.out)" >&2
    exit 4
  fi
  [ -d "$CORPUS" ] && [ -d "$HTML_CORPUS" ] || { echo "the generator wrote no corpus" >&2; exit 4; }
  cp -R "$CORPUS" "$ORACLE_CORPUS" && cp -R "$HTML_CORPUS" "$ORACLE_HTML_CORPUS" || { echo "could not snapshot the corpus" >&2; exit 4; }
  echo "corpus: snapshot taken ($(ls "$ORACLE_CORPUS" | wc -l | tr -d ' ') pair files, $(ls "$ORACLE_HTML_CORPUS" | wc -l | tr -d ' ') html files)"
fi

# Runs one gate; its whole output goes to $OUT/<name>.out and its exit code to $OUT/<name>.exit.
run_gate() {
  name=$1 file=$2 root=$3 flags=$4
  rm -f "$OUT/$name.exit"
  if [ "$name" = "oracle" ]; then
    TYPEWRIGHT_CORPUS="$ORACLE_CORPUS" TYPEWRIGHT_HTML_CORPUS="$ORACLE_HTML_CORPUS" \
      bash scripts/mutate.sh "scripts/$file" "$root" >"$OUT/$name.out" 2>&1
  else
    TYPEWRIGHT_ROOT="$ROOT" bash scripts/mutate.sh "scripts/$file" "$root" "$flags" >"$OUT/$name.out" 2>&1
  fi
  echo $? >"$OUT/$name.exit"
}

started=$(date +%s)
lane_a_pid=""
if selected oracle; then
  run_gate oracle mutants-oracle.tsv oracle "" &
  lane_a_pid=$!
  echo "lane A started: oracle (pid $lane_a_pid)"
fi

echo "$GATES" | while IFS='|' read -r name file root flags lane; do
  [ "$name" != "oracle" ] || continue
  selected "$name" || continue
  echo "lane B: $name ..."
  run_gate "$name" "$file" "$root" "$flags"
  code=$(cat "$OUT/$name.exit")
  echo "lane B: $name exit=$code ($(grep -E '^== [0-9]+ mutants' "$OUT/$name.out" | tail -1))"
  # A restore failure (exit 3) means a source file may be left mutated: stop everything.
  [ "$code" -ne 3 ] || { echo "RESTORE FAILED in $name: stopping" >&2; exit 3; }
done
lane_b_code=$?
[ -z "$lane_a_pid" ] || wait "$lane_a_pid"

echo
echo "== summary ($(( ($(date +%s) - started) / 60 )) min)"
echo "$GATES" | while IFS='|' read -r name file root flags lane; do
  selected "$name" || continue
  if [ -f "$OUT/$name.exit" ] && [ "$(cat "$OUT/$name.exit")" -eq 0 ] && grep -q "^MUTATION GATE OK" "$OUT/$name.out"; then
    printf '  OK      %-11s %s\n' "$name" "$(grep -E '^== [0-9]+ mutants' "$OUT/$name.out" | tail -1)"
  else
    printf '  FAILED  %-11s see %s\n' "$name" "target/mutation/$name.out"
    echo 1 >"$OUT/.failed"
  fi
done
if [ -f "$OUT/.failed" ]; then rm -f "$OUT/.failed"; echo "MUTATION GATES FAILED"; exit 1; fi
[ "$lane_b_code" -eq 0 ] || { echo "MUTATION GATES FAILED (lane B stopped)"; exit 1; }
echo "ALL MUTATION GATES OK"
