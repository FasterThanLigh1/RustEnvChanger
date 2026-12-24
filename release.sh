#!/bin/sh
# ./release.sh v1.0.1   tests, builds, tags and publishes a GitHub release.
set -eu
cd "$(dirname "$0")"
stop() { echo "error: $*" >&2; exit 1; }

tag=${1:-}
echo "$tag" | grep -Eqx 'v[0-9]+\.[0-9]+\.[0-9]+' || stop "usage: ./release.sh v1.0.1"
version=${tag#v}

# Check everything that could fail before changing anything.
gh auth status >/dev/null 2>&1 || stop "sign in first: gh auth login"
[ "$(git branch --show-current)" = main ] || stop "switch to main first"
[ -z "$(git status --porcelain)" ] || stop "commit or remove your changes first"
git fetch --quiet --tags origin
[ "$(git rev-parse HEAD)" = "$(git rev-parse origin/main)" ] || stop "main does not match GitHub: pull or push first"
! git rev-parse --quiet --verify "refs/tags/$tag" >/dev/null || stop "$tag already exists"

# Nothing is committed until the build works, so a failure only has to undo the version.
trap 'git checkout --quiet HEAD -- Cargo.toml Cargo.lock' EXIT
sed -i '' "s/^version = \".*\"/version = \"$version\"/" Cargo.toml
cargo test
./bundle.sh dmg
dmg="target/EnvChanger-$tag.dmg"
mv EnvChanger.dmg "$dmg"

git add Cargo.toml Cargo.lock
git diff --cached --quiet || git commit --quiet -m "Release $tag"
trap - EXIT
git tag -a "$tag" -m "EnvChanger $tag"
git push --atomic origin main "$tag" ||
  stop "committed and tagged here, but not pushed. Finish with: git push --atomic origin main $tag && gh release create $tag $dmg --verify-tag --generate-notes"

notes='**Install:** open the `.dmg` and drag EnvChanger to Applications. The app is not notarized by Apple, so macOS blocks it the first time. To allow it, go to **System Settings > Privacy & Security** and click **Open Anyway**.'
gh release create "$tag" "$dmg" --verify-tag --title "EnvChanger $tag" --notes "$notes" --generate-notes ||
  stop "$tag is pushed but not published. Finish with: gh release create $tag $dmg --verify-tag --generate-notes"
