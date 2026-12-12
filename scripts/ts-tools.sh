#!/usr/bin/env bash
# scripts/ts-tools.sh: the pinned TypeScript tools that scripts/ts-check.sh (verify.sh step 13) runs, fetched into
# .gate/ts-tools/ with NO system install. THIN GLUE, FAIL-CLOSED: every download is checked against a hash pinned in
# THIS file before it is unpacked, a mismatch is a hard failure, and a host with no pinned Node.js build is a failure
# too (a gate that cannot run has not passed).
#
#   bash scripts/ts-tools.sh        fetch what is missing, check what runs, print one `ts tools:` line
#
# IDEMPOTENT. A tool whose directory is in place under a stamp (.gate/ts-tools/stamps/) holding its pinned hash is used
# as it is; anything else (no stamp, a stamp for another pin, a half-unpacked directory) is removed and fetched again.
# The stamp is written last, after the hash check and the unpack, so an interrupted fetch never leaves a tool that looks
# complete.
#
# The pins (bump a version and its hash together, never one alone):
#   node              v26.15.0, the newest LTS ("Lithium"): the release tarball for the host (darwin-arm64 on a Mac,
#                     linux-arm64 in the M1's Ubuntu gate VM, which has no node), checked against the value the
#                     release's SHASUMS256.txt gives for it; only bin/node is unpacked
#   typescript        6.0.3, the compiler; checked against the npm registry's sha512 integrity
#   @types/chrome     0.3.10, the real extension API declarations; the same check
#   @types/har-format 1.2.16, the one dependency @types/chrome 0.3.10 declares (`"*"`, pinned here; its devtools
#                     declarations import it); the same check
#
# The layout, which ts-check.sh reads:
#   .gate/ts-tools/node/node                                    the Node.js binary
#   .gate/ts-tools/node_modules/typescript/                     the compiler (bin/tsc)
#   .gate/ts-tools/node_modules/@types/{chrome,har-format}/     the type roots
# An npm tarball's single top directory (`package/` for most, `chrome/` for @types/chrome) is stripped, whatever its
# name; a tarball with more than one top entry is refused.
#
# Needs: curl, tar (with gzip), base64, od, and sha256sum/sha512sum or shasum. .gate/ is gitignored.
#
# Revision History
# - 2026-12-12T16:50:03Z @AI(typewright-v1 0.2.0 Phase A, on the owner's ruling "Close all four as 0.2.0 (Recommended)"): NEW. The pinned
#   node, typescript, @types/chrome and @types/har-format of the strict TypeScript step, fetched and hash-checked with no system install.

set -u
cd "$(dirname "$0")/.." || exit 1
ROOT=$(pwd)
TOOLS=$ROOT/.gate/ts-tools

NODE_VERSION=v26.15.0
NODE_SHA256_DARWIN_ARM64=6de622de10ad1bd66a25d6d5d9cef09aafc9b9985a79e83dfa0d52f0c93be406
NODE_SHA256_LINUX_ARM64=7fee839b2ac4e5f1ed4cf56c2e484b317e9ca8e06b7829fa10ba465a98251e67
TYPESCRIPT_VERSION=6.0.3
TYPESCRIPT_INTEGRITY=sha512-y2TvuxSZPDyQakkFRPZHKFm+KKVqIisdg9/CZwm9ftvKXLP8NRWj38/ODjNbr43SsoXqNuAisEf1GdCxqWcdBw==
CHROME_VERSION=0.3.10
CHROME_INTEGRITY=sha512-hDbSZEGS5M89m2NiUliZNYjaLE9f2cKuJnjlk3gVMwtvTNvPA3xm3K8t0Pa6V5X9xsrvqJz3A5lGqUdaccoslw==
HAR_FORMAT_VERSION=1.2.16
HAR_FORMAT_INTEGRITY=sha512-fluxdy7ryD3MV6h8pTfTYpy/xQzCFC7m89nOH9y94cNqJ1mDIDPut7MnRHI3F6qRmh/cT2fUjG1MLdCNb4hE9A==

die() { echo "TS TOOLS FAILED: $*" >&2; exit 1; }
need() { command -v "$1" >/dev/null 2>&1 || die "missing tool: $1 (a gate that cannot run is not a pass)"; }

need curl
need tar
need base64
need od

# The lowercase hex digest of FILE under ALG (256 or 512).
digest_hex() {
  if command -v "sha$1sum" >/dev/null 2>&1; then
    "sha$1sum" "$2" | cut -d ' ' -f 1
  elif command -v shasum >/dev/null 2>&1; then
    shasum -a "$1" "$2" | cut -d ' ' -f 1
  else
    die "missing tool: sha$1sum or shasum"
  fi
}

# The lowercase hex of an npm `sha512-<base64>` integrity value.
integrity_hex() {
  case "$1" in sha512-*) ;; *) die "not a sha512 integrity value: $1" ;; esac
  printf '%s' "${1#sha512-}" | base64 --decode | od -An -v -tx1 | tr -d ' \n'
}

# Downloads URL to FILE, then refuses it unless its ALG digest is the pinned HEX.
fetch_checked() {
  url=$1 file=$2 alg=$3 hex=$4
  curl -fsSL --proto '=https' --tlsv1.2 --retry 3 -o "$file" "$url" || die "download failed: $url"
  got=$(digest_hex "$alg" "$file")
  [ -n "$hex" ] && [ "$got" = "$hex" ] || die "sha$alg mismatch for $url: pinned $hex, got $got"
}

# Whether the tool KEY is in place at DEST (relative to TOOLS) under its stamp for PIN.
cached() { [ -d "$TOOLS/$2" ] && [ -f "$TOOLS/stamps/$1" ] && [ "$(cat "$TOOLS/stamps/$1")" = "$3" ]; }

# Moves the unpacked DIR into place as the tool KEY at DEST (relative to TOOLS), then writes its stamp for PIN. The old
# stamp goes first, so a failure in between leaves no stamp.
install_tool() {
  key=$1 dir=$2 dest=$3 pin=$4
  mkdir -p "$TOOLS/stamps" "$(dirname "$TOOLS/$dest")" || die "cannot make the directories of $key"
  rm -f "$TOOLS/stamps/$key"
  rm -rf "${TOOLS:?}/$dest"
  mv "$dir" "$TOOLS/$dest" || die "cannot move $key into place"
  printf '%s\n' "$pin" >"$TOOLS/stamps/$key" || die "cannot write the stamp of $key"
}

case "$(uname -s)-$(uname -m)" in
  Darwin-arm64) platform=darwin-arm64; node_sha=$NODE_SHA256_DARWIN_ARM64 ;;
  Linux-aarch64 | Linux-arm64) platform=linux-arm64; node_sha=$NODE_SHA256_LINUX_ARM64 ;;
  *) die "no Node.js build is pinned for this host ($(uname -s) $(uname -m)): pin one here" ;;
esac

mkdir -p "$TOOLS" || die "cannot make $TOOLS"
scratch=$(mktemp -d "$TOOLS/.fetch.XXXXXX") || die "no scratch directory"
trap 'rm -rf "$scratch"' EXIT

# node: only bin/node is unpacked, from the release tarball whose SHASUMS256 value is pinned above.
node_name=node-$NODE_VERSION-$platform
if ! cached node node "$node_name $node_sha"; then
  fetch_checked "https://nodejs.org/dist/$NODE_VERSION/$node_name.tar.gz" "$scratch/node.tar.gz" 256 "$node_sha"
  mkdir "$scratch/node" || die "no unpack directory"
  tar -xzf "$scratch/node.tar.gz" -C "$scratch/node" --strip-components 2 "$node_name/bin/node" || die "cannot unpack $node_name"
  [ -x "$scratch/node/node" ] || die "$node_name holds no bin/node"
  install_tool node "$scratch/node" node "$node_name $node_sha"
fi

# An npm package NAME@VERSION from TARBALL, checked against INTEGRITY, unpacked to node_modules/NAME with its single top
# directory stripped.
npm_package() {
  name=$1 version=$2 tarball=$3 integrity=$4
  key=$(printf '%s' "$name" | tr '/@' '__')
  if cached "$key" "node_modules/$name" "$name@$version $integrity"; then return 0; fi
  fetch_checked "$tarball" "$scratch/$key.tgz" 512 "$(integrity_hex "$integrity")"
  tops=$(tar -tzf "$scratch/$key.tgz" | cut -d / -f 1 | sort -u)
  [ "$(printf '%s\n' "$tops" | wc -l | tr -d ' ')" = 1 ] || die "$name@$version has more than one top entry: $tops"
  mkdir "$scratch/$key" || die "no unpack directory"
  tar -xzf "$scratch/$key.tgz" -C "$scratch/$key" --strip-components 1 || die "cannot unpack $name@$version"
  [ -f "$scratch/$key/package.json" ] || die "$name@$version holds no package.json"
  install_tool "$key" "$scratch/$key" "node_modules/$name" "$name@$version $integrity"
}

npm_package typescript "$TYPESCRIPT_VERSION" \
  "https://registry.npmjs.org/typescript/-/typescript-$TYPESCRIPT_VERSION.tgz" "$TYPESCRIPT_INTEGRITY"
npm_package @types/chrome "$CHROME_VERSION" \
  "https://registry.npmjs.org/@types/chrome/-/chrome-$CHROME_VERSION.tgz" "$CHROME_INTEGRITY"
npm_package @types/har-format "$HAR_FORMAT_VERSION" \
  "https://registry.npmjs.org/@types/har-format/-/har-format-$HAR_FORMAT_VERSION.tgz" "$HAR_FORMAT_INTEGRITY"

# What runs is what was pinned: the binary's own version words, not the stamps alone.
ran_node=$("$TOOLS/node/node" --version) || die "the pinned node does not run on this host"
[ "$ran_node" = "$NODE_VERSION" ] || die "node says $ran_node, pinned $NODE_VERSION"
ran_tsc=$("$TOOLS/node/node" "$TOOLS/node_modules/typescript/bin/tsc" --version) || die "the pinned tsc does not run"
[ "$ran_tsc" = "Version $TYPESCRIPT_VERSION" ] || die "tsc says $ran_tsc, pinned $TYPESCRIPT_VERSION"
echo "ts tools: node $NODE_VERSION ($platform), typescript $TYPESCRIPT_VERSION, @types/chrome $CHROME_VERSION, @types/har-format $HAR_FORMAT_VERSION in $TOOLS"
