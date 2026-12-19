#!/bin/bash
# Run on the user's Mac with Xcode CLT, rustup, MinGW-w64 and authenticated gh.
# A launch agent invokes this on a timer. Publish only complete, verified assets.
set -euo pipefail
export PATH="${CARGO_HOME:-$HOME/.cargo}/bin:/opt/homebrew/bin:/usr/local/bin:/usr/bin:/bin:$PATH"
export GH_PROMPT_DISABLED=1 GIT_TERMINAL_PROMPT=0
repo=pichimail/hooop
base="${1:?Pass the dedicated build directory}"
mkdir -p "$base/source" "$base/releases"
# launchd serializes invocations; lock also protects manual invocations.
if ! mkdir "$base/publish.lock" 2>/dev/null; then
  old=$(cat "$base/publish.lock/pid" 2>/dev/null || true)
  if [[ "$old" =~ ^[0-9]+$ ]] && kill -0 "$old" 2>/dev/null; then exit 0; fi
  # Never remove a lock that may still be initializing.
  if [[ -z "$old" ]]; then echo "Publisher lock missing owner; inspect $base/publish.lock"; exit 1; fi
  rm -f "$base/publish.lock/pid"; rmdir "$base/publish.lock"; mkdir "$base/publish.lock"
fi
printf '%s\n' "$$" > "$base/publish.lock/pid"
trap 'rm -f "$base/publish.lock/pid"; rmdir "$base/publish.lock"' EXIT
cd "$base/source"
if [[ ! -d .git ]]; then
  git init -q
  git remote add origin "https://github.com/$repo.git"
fi
git fetch --quiet origin refs/heads/main:refs/remotes/origin/main
sha=$(git rev-parse refs/remotes/origin/main)
short=$(git rev-parse --short=12 "$sha")
version=$(git show "$sha:Cargo.toml" | grep -m1 '^version = ' | cut -d'"' -f2)
[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]
tag="desktop-v$version-$short"
latest=$(gh api "repos/$repo/releases/latest" --jq .tag_name)
# First manually published release uses a seven-character abbreviation.
if [[ "$latest" == "desktop-v$version-$short" || "$latest" == "desktop-v$version-${short:0:7}" ]]; then
  echo "Already current: $latest"; exit 0
fi
if gh release view "$tag" --repo "$repo" --json isDraft --jq '.isDraft' > "$base/draft-state" 2>/dev/null; then
  if [[ "$(cat "$base/draft-state")" == false ]]; then echo "Already published: $tag"; exit 0; fi
fi
# Dedicated checkout only; never touch the user's working projects.
git restore -- packaging/macos/AppIcon.icns packaging/macos/AppIcon-dark.icns 2>/dev/null || true
git checkout --quiet --detach "$sha"
git diff --quiet && git diff --cached --quiet
free=$(df -Pk "$base" | awk 'END {print $4}')
if (( free < 8*1024*1024 )); then echo "Less than 8 GiB free; preserving the existing downloads"; exit 1; fi
command -v x86_64-w64-mingw32-gcc
command -v x86_64-w64-mingw32-objdump
export RUSTUP_TOOLCHAIN="${RUSTUP_TOOLCHAIN:-1.95.0}"
rustup target add aarch64-apple-darwin x86_64-apple-darwin x86_64-pc-windows-gnu
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-6}" CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 CARGO_PROFILE_RELEASE_INCREMENTAL=false CARGO_PROFILE_RELEASE_STRIP=debuginfo
unset CARGO_TARGET_DIR
cargo fetch --locked --target aarch64-apple-darwin --target x86_64-apple-darwin --target x86_64-pc-windows-gnu
export CARGO_NET_OFFLINE=true FEATURES=gui,ble
caffeinate -i bash packaging/macos/make-app.sh --universal --dmg
git restore -- packaging/macos/AppIcon.icns packaging/macos/AppIcon-dark.icns
git diff --exit-code -- Cargo.lock
for bin in zigzag-studio zigzag zigzag-mcp; do
  lipo "dist/Hooop.app/Contents/MacOS/$bin" -verify_arch arm64 x86_64
done
codesign --verify --strict --deep dist/Hooop.app
hdiutil verify "dist/Hooop-$version.dmg"
out="$base/releases/$tag"
mkdir -p "$out"
if [[ -f examples/beadwork.svg ]]; then
  dist/Hooop.app/Contents/MacOS/zigzag convert examples/beadwork.svg -o "$out/beadwork.csv" -o "$out/beadwork.pes" -o "$out/beadwork.dst"
  test -s "$out/beadwork.csv" && test -s "$out/beadwork.pes" && test -s "$out/beadwork.dst"
fi
cp "dist/Hooop-$version.dmg" "$out/Hooop-Universal-macOS-Intel-AppleSilicon.dmg"
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc
export CC_x86_64_pc_windows_gnu=x86_64-w64-mingw32-gcc AR_x86_64_pc_windows_gnu=x86_64-w64-mingw32-ar
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUSTFLAGS="-C target-feature=+crt-static -C link-arg=-static"
caffeinate -i cargo build --locked --release --features gui,ble --target x86_64-pc-windows-gnu --bin zigzag-studio --bin zigzag --bin zigzag-mcp
stage="$out/Hooop-Windows-x64"
mkdir -p "$stage/companion"
bin=target/x86_64-pc-windows-gnu/release
cp "$bin/zigzag-studio.exe" "$stage/Hooop.exe"
cp "$bin/zigzag.exe" "$stage/zigzag-cli.exe"
cp "$bin/zigzag-mcp.exe" "$stage/zigzag-mcp.exe"
for exe in "$stage/"*.exe; do
  file "$exe" | grep -q 'PE32+ executable'
  x86_64-w64-mingw32-objdump -f "$exe" | grep -q 'i386:x86-64'
  if x86_64-w64-mingw32-objdump -p "$exe" | grep -Ei 'DLL Name: (libgcc_s|libstdc\+\+|libwinpthread)'; then
    echo "Unexpected external MinGW runtime required"; exit 1
  fi
done
cp LICENSE NOTICE THIRD-PARTY-NOTICES.md packaging/windows/README.txt "$stage/"
cp -R bridge web "$stage/companion/"
[[ ! -f examples/beadwork.svg ]] || cp examples/beadwork.svg "$stage/"
(cd "$stage"; shasum -a 256 *.exe > SHA256SUMS.txt)
cp "$stage/Hooop.exe" "$out/Hooop-Universal-Windows.exe"
(cd "$out"; rm -f Hooop-Universal-Windows-complete.zip; zip -q -r Hooop-Universal-Windows-complete.zip Hooop-Windows-x64; unzip -tq Hooop-Universal-Windows-complete.zip)
git diff --exit-code -- Cargo.lock
(cd "$out"; shasum -a 256 Hooop-Universal-* > SHA256SUMS.txt)
prev="${latest##*-}"
{
  printf '## Hooop %s · Desktop preview\n\nSource: %s\n\n' "$version" "$sha"
  if [[ "$prev" =~ ^[0-9a-f]{7,40}$ ]] && git cat-file -e "$prev^{commit}" 2>/dev/null && git merge-base --is-ancestor "$prev" "$sha"; then
    git log --no-merges --format='- %s (%h)' "$prev..$sha"
  else
    git log -1 --format='- %s (%h)' "$sha"
  fi
  printf '\nmacOS universal: binary architectures, ad-hoc signature and DMG verified. Windows x64: cross-compiled PE files and static runtime checks verified; physical Windows execution is untested. Compare SHA256SUMS.txt before installation. No Apple notarization or Authenticode. Built locally without GitHub Actions.\n'
} > "$out/notes.md"
assets=("$out/Hooop-Universal-macOS-Intel-AppleSilicon.dmg" "$out/Hooop-Universal-Windows.exe" "$out/Hooop-Universal-Windows-complete.zip" "$out/SHA256SUMS.txt")
if [[ "$(cat "$base/draft-state" 2>/dev/null || true)" == true ]]; then
  gh release upload "$tag" --repo "$repo" --clobber "${assets[@]}"
  gh release edit "$tag" --repo "$repo" --notes-file "$out/notes.md"
else
  gh release create "$tag" --repo "$repo" --target "$sha" --draft --title "Hooop $version · Desktop preview ($short)" --notes-file "$out/notes.md" "${assets[@]}"
fi
test "$(gh release view "$tag" --repo "$repo" --json assets --jq '[.assets[] | select(.state=="uploaded")] | length')" = 4
# Check GitHub storage digests against each original before publishing.
release_id=$(gh api "repos/$repo/releases" --paginate --jq ".[] | select(.tag_name==\"$tag\" and .draft==true) | .id")
[[ "$release_id" =~ ^[0-9]+$ ]]
for f in "${assets[@]}"; do
  name=$(basename "$f"); digest=$(shasum -a 256 "$f" | cut -d' ' -f1)
  actual=$(gh api "repos/$repo/releases/$release_id" --jq ".assets[] | select(.name==\"$name\") | .digest")
  [[ "$actual" == "sha256:$digest" ]]
done
# A push during a build will be handled next tick; keep latest pointing to the
# most recent main build that completed.
if [[ "$(git ls-remote origin refs/heads/main | cut -f1)" == "$sha" ]]; then
  gh release edit "$tag" --repo "$repo" --draft=false --latest
else
  gh release edit "$tag" --repo "$repo" --draft=false --latest=false
fi
echo "Published $tag"
