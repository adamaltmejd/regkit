#!/usr/bin/env bash
# Release steps 8a-8e: build the catalog at this checkout (8a), then compare its ids with
# the previous release's (8b; 8a's build has already verified the file), diff it (8c) and
# run release conformance (8d) in parallel, and compress and checksum the asset (8e)
# only when all three pass. Run from the repository root of a clean checkout at the
# release commit, by `.github/workflows/release.yml`'s `catalog` job. The script sets
# <version> in the tree itself (`scripts/set-version.sh`) once `reg-build` is compiled.
#
#     bash scripts/release-build.sh <version> <previous reg_meta.db> <evidence> <inputs> <assets>
#
# <previous reg_meta.db> is the previous published release's catalog, decompressed.
# <evidence> must not exist: every run gets a new evidence directory. <inputs> is a clean
# checkout of the inputs repository at the commit `curation/inputs.toml` pins, and
# <assets> its pinned release assets as <release>/<path>. The script uploads nothing.
#
# With RELEASE_BUILD_PRIVATE=<dir> (GitHub Actions), the output of `reg-build build` and
# `compare` and the build report, which can quote the private inputs, and the JSON diff,
# which holds every changed text in full, go to files in <dir> instead of the terminal and
# the evidence: build.log, build-report.json, catalog-verify.txt, catalog-verify.err and
# catalog-diff.json. The evidence keeps the text diff, catalog-diff.txt. The terminal then
# gets fixed lines only (steps, exit codes, counts). reg-build has no stable error codes,
# so a failure names the step and its exit code.
#
# The evidence records the commit in `source-revision`, the catalog's digest in
# `base.sha256` and 8c's verdict in `8c` (`unchanged` or `changed`). Exit status:
# 0 when every check passed and 8e wrote the asset, 1 when a check failed, 2 on a setup or
# build error.
set -euo pipefail
trap 'exit 2' ERR

if [ "$#" -ne 5 ]; then
	echo "usage: bash scripts/release-build.sh <version> <previous reg_meta.db> <evidence> <inputs> <assets>" >&2
	exit 2
fi
version=$1 prev=$2 evidence=$3 inputs=$4 assets=$5

fail() {
	echo "release-build: $*" >&2
	if [ "${GITHUB_ACTIONS:-}" = true ]; then echo "::error::$*"; fi
}

[ -z "$(git status --porcelain)" ] || { fail "the checkout is not clean"; exit 2; }
[ -f "$prev" ] || { fail "previous catalog $prev not found"; exit 2; }

# Where `build` and `compare` write (and the build report and the JSON diff): the evidence
# and the terminal, or the private folder.
private=${RELEASE_BUILD_PRIVATE:-}
if [ -n "$private" ]; then mkdir -p "$private"; private=$(cd "$private" && pwd); fi
mkdir "$evidence"
evidence=$(cd "$evidence" && pwd)
mkdir "$evidence/catalog"
db=$evidence/catalog/reg_meta.db
git rev-parse HEAD > "$evidence/source-revision"
cargo build --release --locked -p reg-build

# The release version in the runner's tree only (main says 0.0.0-dev), for `reg-meta`,
# which 8d runs. The builder does not read it: the catalog takes --catalog-version.
bash scripts/set-version.sh "$version" > /dev/null
cargo build --release --locked -p reg-meta

pin=$(sed -n 's/^commit = "\([0-9a-f]*\)"$/\1/p' curation/inputs.toml)
[ -n "$pin" ] || { fail "curation/inputs.toml has no inputs commit"; exit 2; }
[ "$(git -C "$inputs" rev-parse HEAD)" = "$pin" ] ||
	{ fail "$inputs is not at the pinned inputs commit $pin"; exit 2; }
[ -z "$(git -C "$inputs" status --porcelain --untracked-files=all)" ] ||
	{ fail "$inputs is not clean"; exit 2; }
echo "== 8a build ($(git rev-parse HEAD), inputs $pin)"
args=(build --inputs "$inputs" --assets "$assets"
	--curation curation --out "$db"
	--catalog-version "$version" --report "${private:-$evidence}/build-report.json" --release)
status=0
if [ -n "$private" ]; then
	target/release/reg-build "${args[@]}" > "$private/build.log" 2>&1 || status=$?
else
	target/release/reg-build "${args[@]}" || status=$?
fi
[ "$status" = 0 ] || { fail "8a build failed (exit $status)"; exit 2; }
# Counts and the generation id only: the warnings quote the private inputs.
jq -r '"build report: \(.warnings | length) warnings, \(.refusals | length) refusals, generation \(.generation_id)"' \
	"${private:-$evidence}/build-report.json"
shasum -a 256 "$db" > "$evidence/base.sha256"
base_sha=$(cut -d' ' -f1 "$evidence/base.sha256")
echo "base $base_sha"

# 8b, 8c and 8d read the same base; each records its exit status in its own file.
echo "== 8b compare, 8c diff, 8d conformance (in parallel)"
verify_out=${private:-$evidence}
(
	status=0
	target/release/reg-build compare "$db" --previous "$prev" > "$verify_out/catalog-verify.txt" \
		2> "$verify_out/catalog-verify.err" || status=$?
	echo "$status" > "$evidence/.8b"
) &
(
	# Exit 0: no changes, 1: changes to review, 2: error.
	status=0
	target/release/reg-build diff "$prev" "$db" -n 1000000 > "$evidence/catalog-diff.txt" \
		2> "$evidence/catalog-diff.err" || status=$?
	json=0
	target/release/reg-build diff "$prev" "$db" --json > "$verify_out/catalog-diff.json" \
		2>> "$evidence/catalog-diff.err" || json=$?
	[ "$json" = "$status" ] || status=2
	echo "$status" > "$evidence/.8c"
) &
(
	status=0
	REG_META_BIN=$PWD/target/release/reg-meta REG_ARTIFACT_DIR=$evidence/catalog \
		cargo test -p reg-conformance --test release --locked -- --nocapture \
		> "$evidence/conformance.txt" 2>&1 || status=$?
	echo "$status" > "$evidence/.8d"
) &
wait

failed=0
s8b=$(cat "$evidence/.8b") s8c=$(cat "$evidence/.8c") s8d=$(cat "$evidence/.8d")
rm "$evidence/.8b" "$evidence/.8c" "$evidence/.8d"
if [ "$s8b" = 0 ]; then
	echo "8b compare: pass"
	# Its fixed-format summary lines carry only counts and schema numbers.
	grep -E '^previous release(: cross-schema comparison: previous schema [0-9]+, current schema [0-9]+| \(pre-v1\): id changes: [0-9]+)$' \
		"$verify_out/catalog-verify.txt" || true
else
	fail "8b compare failed (exit $s8b): catalog-verify.txt, catalog-verify.err in $verify_out"
	failed=1
fi
case $s8c in
0) echo "8c diff: no changes"; echo unchanged > "$evidence/8c" ;;
1) echo "8c diff: changes to review in catalog-diff.txt"; echo changed > "$evidence/8c" ;;
*) fail "8c diff failed (exit $s8c): catalog-diff.err"; failed=1 ;;
esac
if [ "$s8d" = 0 ]; then
	echo "8d conformance: pass; $(grep -m1 '^release order:' "$evidence/conformance.txt" || echo 'no release order line')"
else
	fail "8d conformance failed (exit $s8d): conformance.txt"
	failed=1
fi
[ "$failed" = 0 ] || exit 1

echo "== 8e compress"
[ "$(shasum -a 256 "$db" | cut -d' ' -f1)" = "$base_sha" ] ||
	{ fail "8e: the base no longer matches base.sha256"; exit 1; }
# zstd's multithreaded mode (-T1, its default, and up) writes the same bytes for any
# thread count, so -T0 keeps the asset byte-identical across machines. --single-thread
# would not.
zstd -q -19 -T0 "$db" -o "$evidence/reg_meta.db.zst"
shasum -a 256 "$evidence/reg_meta.db.zst" > "$evidence/assets.sha256"
echo "asset $(cut -d' ' -f1 "$evidence/assets.sha256")"
echo "8c: catalog-diff.txt is reviewed after publish (release skill)"
