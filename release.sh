#!/bin/sh
# ./release.sh v1.0.1   tests, builds for Mac and Windows, tags and publishes a GitHub release.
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

# Nothing is tagged until the Windows build works too. After a failure, fix it and run this again.
git push origin main
commit=$(git rev-parse HEAD)
echo "Waiting for GitHub to build the Windows version. This can take 20 minutes."
run=
for _ in 1 2 3 4 5 6 7 8 9 10 11 12; do
  run=$(gh run list --workflow windows.yml --branch main --commit "$commit" --limit 1 --json databaseId --jq '.[].databaseId')
  [ -z "$run" ] || break
  sleep 5
done
[ -n "$run" ] || stop "GitHub did not start the Windows build"
gh run watch "$run" --interval 20 --exit-status >/dev/null || stop "the Windows build failed: gh run view $run --log-failed"
exe="target/EnvChanger-$tag.exe"
rm -rf target/windows
gh run download "$run" --name EnvChanger.exe --dir target/windows
mv target/windows/envchanger.exe "$exe"

git tag -a "$tag" -m "EnvChanger $tag"
git push origin "$tag"

notes='**Mac:** open the `.dmg` and drag EnvChanger to Applications. macOS blocks it the first time because it is not notarized by Apple. To allow it, go to **System Settings > Privacy & Security** and click **Open Anyway**.

**Windows:** download the `.exe`, put it where you want to keep it, and open it. If Windows says it protected your PC, click **More info > Run anyway**. The icon appears near the clock, or behind the **^** arrow.'
gh release create "$tag" "$dmg" "$exe" --verify-tag --title "EnvChanger $tag" --notes "$notes" --generate-notes ||
  stop "$tag is pushed but not published. Finish with: gh release create $tag $dmg $exe --verify-tag --generate-notes"
