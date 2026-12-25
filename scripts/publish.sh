#!/bin/sh
set -eu
cd "$(dirname "$0")/.."

fail() {
  echo "$1" >&2
  exit 1
}

tag="v$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
git fetch -q origin master
[ -z "$(git status --porcelain)" ] || fail "Commit or stash your changes first."
[ "$(git rev-parse HEAD)" = "$(git rev-parse origin/master)" ] || fail "Switch to the latest master first."
if gh release list --exclude-drafts --limit 1000 --json tagName --jq '.[].tagName' | grep -qxF "$tag"; then
  fail "$tag is already published. Raise the version with ./scripts/release.sh."
fi

./scripts/check.sh
rm -rf dist/files
for system in "$@"; do
  ./scripts/package.sh "$system"
done
cd dist/files
shasum -a 256 -- * > SHA256SUMS
cat SHA256SUMS
gh release delete "$tag" --yes 2>/dev/null || true
gh release create "$tag" ./* --draft --target "$(git rev-parse HEAD)" --title "$tag" --generate-notes
gh release edit "$tag" --draft=false --latest
