#!/bin/bash
# Builds and tests a release, then uploads it to GitHub Releases as a draft.
# The tag and version come from Cargo.toml. A draft is hidden from the public
# until you publish it with the command printed at the end.
#
# Needs everything scripts/release.sh --full needs, including Docker, plus the GitHub CLI (gh), logged in.
set -euo pipefail
cd "$(dirname "$0")/.."

fail() { echo "error: $*" >&2; exit 1; }

version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
tag="v$version"

gh auth status >/dev/null 2>&1 || fail "GitHub CLI is not logged in: gh auth login"
[ -z "$(git status --porcelain)" ] || fail "commit your changes first"
git fetch --quiet
commit=$(git rev-parse HEAD)
[ "$commit" = "$(git rev-parse '@{upstream}')" ] || fail "push your commits first"
releases=$(gh release list --limit 1000 --json tagName --jq '.[].tagName')
if grep -qxF "$tag" <<< "$releases"; then
    fail "$tag already exists, raise the version in Cargo.toml"
fi

scripts/release.sh --full
[ -z "$(git status --porcelain)" ] || fail "the build changed tracked files"

(cd release && shasum -a 256 crypt-*) > target/SHA256SUMS
gh release create "$tag" release/crypt-* target/SHA256SUMS \
    --draft --target "$commit" --title "crypt $version" --generate-notes

echo "==> Draft created. Check it on GitHub, then make it public with:"
echo "    gh release edit $tag --draft=false"
