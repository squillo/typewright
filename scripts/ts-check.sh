#!/usr/bin/env bash
# scripts/ts-check.sh: the pinned TypeScript compiler, strict, over every typed-layer program of a corpus (verify.sh step
# 13). THIN GLUE, FAIL-CLOSED: a typed program that strict `tsc` reports anything about is DIRTY and fails the run, and a
# corpus with no typed program fails too (a gate that checked nothing has proven nothing).
#
#   bash scripts/ts-check.sh CORPUS IMPORTS
#
# CORPUS is the directory the crate's tests write (verify.sh's target/tmp/typewright-corpus). A typed-layer program is a
# stem `<name>.<kind>` whose `<name>.<kind>.layer` marker holds `typed`: its `.ts` and its `.audit.ts` are each checked,
# ALONE (two classic scripts share one global scope, so checked together they would collide), and a typed stem missing
# either file is a failure. Untagged (model-layer) programs are not checked: they are the printer's stress programs.
#
# IMPORTS is the directory beside the corpus that holds, under `<name>.<kind>/`, the files a program imports, at the
# paths it imports them from (`wasm/shim.d.ts`, `bindings/SharedItem.ts`); the tests write them there because the
# oracle refuses any entry of the corpus directory that is not a corpus file. Each file is checked in a scratch
# directory of its own, holding the program and its stem's imports and nothing else, so no program sees another's.
#
# The compiler and the type roots are the ones scripts/ts-tools.sh pins and fetches (this script runs it first):
#   node tsc --strict --noEmit --target ES2022 --lib es2022,dom --module esnext --moduleResolution bundler
#            --types chrome --typeRoots .gate/ts-tools/node_modules/@types --pretty false FILE
# so the only ambient declarations are the standard library, the DOM and the real @types/chrome (with @types/har-format,
# which it imports). The files are checked in parallel (TS_CHECK_JOBS processes; default CARGO_BUILD_JOBS, else 4) and
# reported in name order: one line `CLEAN FILE` or `DIRTY FILE` each, a DIRTY one followed by the compiler's
# diagnostics, then the count line `ts check: N typed file(s) checked, C CLEAN, D DIRTY`.
#
# Revision History
# - 2026-12-12T17:05:08Z @AI(typewright-v1 0.2.0 Phase A, on the owner's ruling "Close all four as 0.2.0 (Recommended)"): NEW. The strict
#   TypeScript check of the typed layer's printed programs, so a type error in printed TypeScript fails verify.sh.

set -u

die() { echo "TS CHECK FAILED: $*" >&2; exit 1; }

[ $# -eq 2 ] || die "usage: bash scripts/ts-check.sh CORPUS IMPORTS"
[ -d "$1" ] || die "no corpus directory at $1"
corpus=$(cd "$1" && pwd) || die "cannot enter $1"
# IMPORTS may be absent (no program imports a module), but its parent must exist.
imports_parent=$(cd "$(dirname "$2")" && pwd) || die "no directory holds $2"
imports=$imports_parent/$(basename "$2")
cd "$(dirname "$0")/.." || exit 1
ROOT=$(pwd)
TOOLS=$ROOT/.gate/ts-tools
jobs=${TS_CHECK_JOBS:-${CARGO_BUILD_JOBS:-4}}
case "$jobs" in '' | *[!0-9]* | 0) die "TS_CHECK_JOBS is not a positive number: $jobs" ;; esac

bash "$ROOT/scripts/ts-tools.sh" || die "the pinned tools are not in place"

work=$(mktemp -d "${TMPDIR:-/tmp}/typewright-ts-check.XXXXXX") || die "no scratch directory"
trap 'rm -rf "$work"' EXIT

# The typed files, one per line: every `.ts` and `.audit.ts` of a stem labelled `typed`.
: >"$work/files"
for layer in "$corpus"/*.layer; do
  [ -f "$layer" ] || continue
  [ "$(cat "$layer")" = typed ] || continue
  stem=${layer%.layer}
  for file in "$stem.ts" "$stem.audit.ts"; do
    [ -f "$file" ] || die "the typed program $(basename "$stem") has no $(basename "$file")"
    basename "$file" >>"$work/files"
  done
done
total=$(wc -l <"$work/files" | tr -d ' ')
[ "$total" -gt 0 ] || die "no typed-layer program in $corpus: a check of nothing is not a pass"

# Checks one corpus file NAME in a scratch directory of its own; writes `<NAME>.status` (CLEAN or DIRTY) and
# `<NAME>.out` (the compiler's words) into the results directory.
check_one() {
  name=$1
  stem=${name%.ts}
  stem=${stem%.audit}
  dir=$TS_CHECK_WORK/stage/$name
  out=$TS_CHECK_WORK/results/$name.out
  if ! { mkdir -p "$dir" && cp "$TS_CHECK_CORPUS/$name" "$dir/$name" &&
    { [ ! -d "$TS_CHECK_IMPORTS/$stem" ] || cp -R "$TS_CHECK_IMPORTS/$stem/." "$dir/"; }; } >"$out" 2>&1; then
    echo "(the file and its imports could not be staged)" >>"$out"
    echo DIRTY >"$TS_CHECK_WORK/results/$name.status"
    return 0
  fi
  # CLEAN is an exit status of 0 AND no output: the compiler says nothing about a program it accepts.
  if (cd "$dir" && "$TS_CHECK_TOOLS/node/node" "$TS_CHECK_TOOLS/node_modules/typescript/bin/tsc" \
    --strict --noEmit --target ES2022 --lib es2022,dom --module esnext --moduleResolution bundler \
    --types chrome --typeRoots "$TS_CHECK_TOOLS/node_modules/@types" --pretty false "$name") \
    >"$out" 2>&1 && [ ! -s "$out" ]; then
    echo CLEAN >"$TS_CHECK_WORK/results/$name.status"
  else
    echo DIRTY >"$TS_CHECK_WORK/results/$name.status"
  fi
}
export -f check_one
mkdir "$work/stage" "$work/results" || die "no scratch directories"
TS_CHECK_WORK=$work TS_CHECK_CORPUS=$corpus TS_CHECK_IMPORTS=$imports TS_CHECK_TOOLS=$TOOLS \
  xargs -P "$jobs" -n 1 bash -c "check_one \"\$1\"" _ <"$work/files" || die "a check could not run"

clean=0
dirty=0
while IFS= read -r name; do
  status=$(cat "$work/results/$name.status" 2>/dev/null) || die "no verdict for $name"
  echo "$status $name"
  if [ "$status" = CLEAN ]; then
    clean=$((clean + 1))
  else
    dirty=$((dirty + 1))
    sed 's/^/    /' "$work/results/$name.out"
  fi
done < <(sort "$work/files")
echo "ts check: $total typed file(s) checked, $clean CLEAN, $dirty DIRTY"
[ "$dirty" -eq 0 ] || exit 1
