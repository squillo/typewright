#!/usr/bin/env bash
# scripts/mutate.sh: the mutation gate. THIN GLUE, FAIL-CLOSED: it breaks the code on purpose, one literal
# edit at a time, and requires the tests to notice. A test suite that stays green on broken code proves
# nothing, so a green run here is the evidence that the suite can FAIL.
#
#   bash scripts/mutate.sh                       every mutant in scripts/mutants.tsv, run in harness/
#   bash scripts/mutate.sh --only T0             only mutants whose label starts with "T0"
#   bash scripts/mutate.sh --list                list the mutants and exit
#   bash scripts/mutate.sh FILE.tsv DIR          another mutant list, another cargo root to run in
#   bash scripts/mutate.sh FILE.tsv DIR FLAGS    the same, with FLAGS added to `cargo test` (e.g. --all-features, for
#                                                code that only exists behind a feature: without the flag its tests
#                                                are not compiled and every mutant in it would falsely survive)
#
# mutants.tsv: one mutant per line, 6 TAB-separated columns, no empty column (use `1` and `-` as defaults):
#   label  file(relative to the repo root)  old(literal)  new(literal)  nth(1-based)  note
# `old` is a LITERAL one-line fragment (no regex), replaced at its nth occurrence in the file. A `note`
# other than `-` says why the mutant is EXPECTED to survive (an equivalent mutant, or one no program in the
# suite reaches); a survivor with a note is reported, not failed, and a note on a KILLED mutant is flagged
# because it is stale.
# A note whose first word is `refuses` is not a reason to survive but a REFUSAL DECLARATION, written exactly
#   refuses <CODE> <FILE>      e.g.  refuses E0599 src/examples/extension_popup.rs
# (`E` and four digits; FILE as rustc prints it after `-->`, relative to the judge's cargo root, with no whitespace):
# the row says the COMPILER rejects the mutant. It is REFUSED only if the build fails AND the log has a line
# `error[<CODE>]: ...` whose very next line is its primary span `--> <FILE>:<line>:<column>`. Any other compile failure
# is INVALID, and so is a declared refusal that COMPILED (a stale refusal, whether the tests then killed it or not):
# a compiled mutant proves the guarantee is gone. A note that begins with `refuses` but is not exactly that shape is
# NOT APPLIED (a malformed declaration must never read as an excuse to survive). A REFUSED line ends with its
# EVIDENCE, the SHA-256 of the first matching pair of lines exactly as rustc printed them, each ended by a line feed:
# the orchestrator computes the same digest, keeps it in a refusal record, and the receipt names it.
#
# Each verdict is one of:
#   KILLED       the tests failed or crashed: the suite noticed.
#   SURVIVED     the tests passed on broken code: a GAP, and the run fails.
#   EXPECTED     survived, and the note says why that is fine.
#   INVALID      the mutant did not compile: it tested nothing, and the run fails (fix the mutant).
#   NOT APPLIED  `old` was not found at that occurrence: the list is stale, and the run fails.
#   REFUSED      the compiler rejected the mutant as its row declares: counted with the KILLED ones (a line after
#                the count line says how many of the kills were refusals).
# The mutated file is ALWAYS restored (a trap), and the run verifies the restoration byte for byte.
# Before any mutant the judge is run once on the UNMUTATED tree and must pass (exit 4, "BASELINE RED", otherwise).
#
# Revision History
# - 2026-10-24T23:55:00Z @AI(typewright-v1 P1): the baseline check (exit 4), found while planning a run on a second
#   machine: without it a broken copy reports every mutant killed.
# - 2026-10-26T06:10:00Z @AI(typewright-v1 P14 phase 1): INVALID also requires that no `running N tests` line is in the
#   log (see the comment at the check). It can only turn a would-be INVALID into KILLED or SURVIVED, never change a
#   verdict this tool already reported as KILLED, SURVIVED or EXPECTED, and every earlier run of the 17 gates
#   reported 0 INVALID, so no earlier result changes.
# - 2026-10-26T11:40:00Z @AI(typewright-v1 P14 phase 2): a KILLED line now ends `by: <the failing tests>` (libtest's own list), or says no test was named. Found when two mutants changed verdict between runs with no code change and the tool could not say which test had killed them; the output format changes by that suffix only, so a consumer matching `^KILLED` is unaffected.
# - 2026-10-26T13:20:00Z @AI(typewright-v1 P14 phase 2): the `by:` list shows the first twelve failing tests and `(+N more)`, no longer a 110-character cut. libtest lists failures alphabetically, so the cut dropped exactly the names that sort last (and cut one in half): a mutant in `journal_write` showed `journal_remove::…` and hid its own module's tests, which is the very thing the list exists to show. Output format only; no verdict changes.
# - 2026-12-07T13:20:30Z @AI(typewright-v1 REFUSED verdict, on the owner's ruling "REFUSED verdict (Recommended)"): the REFUSED verdict. A row whose note is `refuses <CODE> <FILE>` is REFUSED (counted with the kills) when the build fails with that code, its primary span in that file; INVALID for any other compile failure or when it compiles (a stale refusal); a malformed declaration is NOT APPLIED. A gate with no refusal prints exactly what it printed before.
# - 2026-12-07T16:42:56Z @AI(typewright-v1 REFUSED record, on the owner's ruling "Add refusal record (Recommended)"): a REFUSED line ends `(evidence <sha256>)`, the digest of the matched compiler line pair (`shasum -a 256`), the same digest the orchestrator records; the verdicts are unchanged.

set -u
cd "$(dirname "$0")/.." || exit 1
ROOT=$(pwd)

only=""
list=0
while [ $# -gt 0 ]; do
  case "$1" in
    --only) only=${2:-}; shift 2 ;;
    --list) list=1; shift ;;
    *) break ;;
  esac
done
TSV=${1:-scripts/mutants.tsv}
RUN_DIR=${2:-harness}
CARGO_FLAGS=${3:-}
[ -f "$TSV" ] || { echo "no such mutant list: $TSV" >&2; exit 2; }
[ -d "$ROOT/$RUN_DIR" ] || { echo "no such directory: $RUN_DIR" >&2; exit 2; }

work=$(mktemp -d)
current_file=""
current_backup=""
restore() {
  if [ -n "$current_file" ] && [ -f "$current_backup" ]; then
    cp -- "$current_backup" "$ROOT/$current_file"
    current_file=""
  fi
}
cleanup() { restore; rm -rf -- "${work:?}"; }
trap cleanup EXIT INT TERM

# Replaces the nth occurrence of the LITERAL $1 with $2 in file $3, writing to $4. Prints the number of
# occurrences found. ENVIRON carries the strings so awk does no escape processing on them.
replace_nth() {
  MUT_OLD=$1 MUT_NEW=$2 MUT_NTH=$5 awk '
    BEGIN { old = ENVIRON["MUT_OLD"]; new = ENVIRON["MUT_NEW"]; nth = ENVIRON["MUT_NTH"] + 0; seen = 0 }
    {
      line = $0; out = ""
      while ((at = index(line, old)) > 0) {
        seen++
        out = out substr(line, 1, at - 1) ((seen == nth) ? new : old)
        line = substr(line, at + length(old))
      }
      print out line
    }
    END { print seen > "/dev/stderr" }
  ' "$3" >"$4" 2>"$work/count"
  cat "$work/count"
}

killed=0 survived=0 expected=0 invalid=0 stale=0 total=0 flagged=0 refused=0

# The failing tests a log names (libtest's own `failures:` list), as a KILLED line shows them: the first twelve, then
# `(+N more)`; or the words for a failure with none (a crash, a signal).
killers_of() {
  local names
  names=$(awk '/^failures:$/ {on=1; next} on && /^    / {gsub(/^ +/, ""); n++; if (n <= 12) names = names $0 " "; next} on {on=0} END {if (n > 12) names = names "(+" (n - 12) " more)"; printf "%s", names}' "$1")
  [ -n "$names" ] || names="(no failing test named: a crash or a signal; treat as suspect)"
  printf '%s' "$names"
}

# Whether log $3 shows the refusal: a line that begins `error[$1]: ` and, on the very next line, its primary span
# `--> $2:<line>:<column>` (after rustc's indentation). ENVIRON carries the strings so awk does no escape processing.
# On a match it prints the FIRST matching pair, both lines exactly as rustc printed them: the evidence is their digest.
refused_in() {
  REF_CODE=$1 REF_FILE=$2 awk '
    BEGIN { header = "error[" ENVIRON["REF_CODE"] "]: "; file = ENVIRON["REF_FILE"]; found = 0; pending = 0 }
    {
      if (pending && !found) {
        line = $0; sub(/^ +/, "", line)
        if (index(line, "--> ") == 1) {
          span = substr(line, 5)
          if (match(span, /:[0-9]+:[0-9]+$/) && substr(span, 1, RSTART - 1) == file) { found = 1; print previous; print $0 }
        }
      }
      pending = (index($0, header) == 1); previous = $0
    }
    END { exit !found }
  ' "$3"
}
survivors=""
echo "mutation gate: $TSV, tests run in $RUN_DIR/"
# BASELINE FIRST, FAIL-CLOSED. If the UNMUTATED tests already fail (a broken copy, a missing corpus, a toolchain
# that differs), every mutant would read KILLED and the gate would "pass" having proven nothing. So the judge runs
# once on the untouched tree and must pass before any file is edited. (--list does not run anything.)
if [ "$list" -eq 0 ]; then
  # shellcheck disable=SC2086  # CARGO_FLAGS is a list of flags on purpose: it must split into words
  if ! ( cd "$ROOT/$RUN_DIR" && cargo test --quiet $CARGO_FLAGS ) >"$work/baseline" 2>&1; then
    echo "BASELINE RED: the unmutated tests already fail, so every verdict would be meaningless; nothing was mutated" >&2
    tail -n 25 "$work/baseline" >&2
    exit 4
  fi
  echo "baseline: the unmutated tree passes its judge"
fi
while IFS=$'\t' read -r label file old new nth note; do
  case "$label" in ''|'#'*) continue ;; esac
  case "$label" in "$only"*) ;; *) continue ;; esac
  if [ "$list" -eq 1 ]; then printf '%-8s %s  [%s]\n' "$label" "$file" "$note"; continue; fi
  total=$((total + 1))
  if [ -z "$old" ] || [ -z "$new" ] || [ -z "$nth" ] || [ -z "$note" ]; then
    echo "NOT APPLIED  $label: a column is empty (use 1 and - as defaults)"; stale=$((stale + 1)); continue
  fi
  if [ ! -f "$ROOT/$file" ]; then echo "NOT APPLIED  $label: no file $file"; stale=$((stale + 1)); continue; fi
  refuse_code="" refuse_file=""
  case "$note" in
    refuses|"refuses "*|refuses$'\t'*)
      if ! printf '%s' "$note" | grep -qE '^refuses E[0-9]{4} [^[:space:]]+$'; then
        echo "NOT APPLIED  $label: the note \`$note\` begins with \`refuses\` but is not \`refuses E<four digits> <file>\`"
        stale=$((stale + 1)); continue
      fi
      refuse_code=${note#refuses }; refuse_file=${refuse_code#* }; refuse_code=${refuse_code%% *} ;;
  esac
  current_file=$file
  current_backup="$work/backup"
  cp -- "$ROOT/$file" "$current_backup"
  found=$(replace_nth "$old" "$new" "$ROOT/$file" "$work/mutated" "$nth")
  if [ "${found:-0}" -lt "$nth" ]; then
    echo "NOT APPLIED  $label: \`$old\` occurs ${found:-0} time(s) in $file, wanted occurrence $nth"
    stale=$((stale + 1)); restore; continue
  fi
  cp -- "$work/mutated" "$ROOT/$file"
  # shellcheck disable=SC2086  # CARGO_FLAGS is a list of flags on purpose: it must split into words
  ( cd "$ROOT/$RUN_DIR" && cargo test --quiet $CARGO_FLAGS ) >"$work/log" 2>&1
  status=$?
  restore
  cmp -s "$work/backup" "$ROOT/$file" || { echo "RESTORE FAILED for $file: stopping" >&2; exit 3; }
  # INVALID needs a compile error AND no test having started: libtest prints `running N tests` as a binary starts,
  # and cargo builds every target before running any, so a log with that line compiled. Without the second
  # condition, a failing test whose own assertion message begins a line with `error: aborting...` was reported
  # INVALID, which hides a real kill (found when the orchestrator's own gate called four kills INVALID).
  did_not_compile=0
  if grep -qE '^error(\[E[0-9]+\])?: (could not compile|aborting)|^error\[E[0-9]+\]' "$work/log" \
    && ! grep -qE '^running [0-9]+ tests?$' "$work/log"; then
    did_not_compile=1
  fi
  if [ -n "$refuse_code" ]; then
    # A declared refusal: REFUSED only for a failed build with the declared code and file; anything else is INVALID.
    if [ "$did_not_compile" -eq 1 ] && refused_in "$refuse_code" "$refuse_file" "$work/log" >"$work/pair"; then
      evidence=$(shasum -a 256 <"$work/pair" | cut -d ' ' -f 1)
      echo "REFUSED      $label  by: the compiler, $refuse_code at $refuse_file (evidence $evidence)"
      refused=$((refused + 1)); killed=$((killed + 1))
    elif [ "$did_not_compile" -eq 1 ]; then
      echo "INVALID      $label: did not compile, but not with $refuse_code at $refuse_file as \`$note\` says (it tested nothing)"
      invalid=$((invalid + 1))
    elif [ "$status" -ne 0 ]; then
      echo "INVALID      $label: compiled, so \`$note\` is a stale refusal; the tests killed it by: $(killers_of "$work/log")"
      invalid=$((invalid + 1))
    else
      echo "INVALID      $label: compiled, so \`$note\` is a stale refusal; the tests passed"
      invalid=$((invalid + 1))
    fi
    continue
  fi
  if [ "$did_not_compile" -eq 1 ]; then
    echo "INVALID      $label: did not compile (it tested nothing)"; invalid=$((invalid + 1))
  elif [ "$status" -ne 0 ]; then
    # Name the test(s) that failed: a kill is only as good as the test behind it, and a kill whose test is
    # unrelated to the mutant (a flaky or timing-dependent one) must be visible, not counted in silence. The
    # names are libtest's own `failures:` list; a failure with none (a crash, a signal) says so.
    killers=$(killers_of "$work/log")
    if [ "$note" != "-" ]; then echo "KILLED       $label  [STALE NOTE: it says this survives: $note]  by: $killers"; flagged=$((flagged + 1))
    else echo "KILLED       $label  by: $killers"; fi
    killed=$((killed + 1))
  elif [ "$note" != "-" ]; then
    echo "EXPECTED     $label  ($note)"; expected=$((expected + 1))
  else
    echo "SURVIVED     $label   <- the tests did not notice"; survived=$((survived + 1)); survivors="$survivors $label"
  fi
done <"$TSV"

[ "$list" -eq 1 ] && exit 0
counted=$((killed + survived))
echo
echo "== $total mutants: $killed KILLED, $survived SURVIVED, $expected EXPECTED, $invalid INVALID, $stale NOT APPLIED, $flagged stale note(s)"
if [ "$refused" -gt 0 ]; then
  echo "== of the $killed kills, $refused REFUSED: the compiler rejected the mutant with the error, and in the file, its row declares"
fi
if [ "$counted" -gt 0 ]; then
  echo "== kill rate over the mutants that count (killed / (killed + survived)): $killed of $counted"
fi
[ -z "$survivors" ] || echo "== SURVIVORS:$survivors"
if [ "$survived" -ne 0 ] || [ "$invalid" -ne 0 ] || [ "$stale" -ne 0 ] || [ "$total" -eq 0 ]; then
  echo "MUTATION GATE FAILED"; exit 1
fi
echo "MUTATION GATE OK"
