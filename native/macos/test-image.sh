#!/bin/sh
# Exercise the actual DMG on a clean, disposable Mac. Never change the input
# source list of a developer's own login session.
set -eu
if [ "${GITHUB_ACTIONS:-}" != true ] || [ "${RUNNER_ENVIRONMENT:-}" != github-hosted ]; then
    echo "This test requires a disposable GitHub-hosted runner." >&2
    exit 1
fi
cd "$(dirname "$0")/../.."
image=Uchitsugi-macOS-universal.dmg
(cd dist && shasum -a 256 -c "$image.sha256")
volume=$(mktemp -d "$RUNNER_TEMP/uchitsugi.XXXXXXXX")
hdiutil attach -readonly -nobrowse -mountpoint "$volume" "dist/$image"
trap 'hdiutil detach "$volume"' EXIT
setup="$volume/打継セットアップ.app"
app="$setup/Contents/Helpers/Uchitsugi.app"
cmp tools/try.html "$volume/打継の動作確認.html"
cmp native/macos/macOS.txt "$volume/使い方.txt"
codesign --verify --deep --strict "$setup"
codesign --verify --deep --strict "$app"
xcrun lipo "$setup/Contents/MacOS/Setup" -verify_arch arm64 x86_64
xcrun lipo "$app/Contents/MacOS/Uchitsugi" -verify_arch arm64 x86_64
echo "Verified mounted DMG on $(uname -m), macOS $(sw_vers -productVersion)"
# Compile only the test driver on the second host. The setup and IME
# binaries under test must always be those from the read-only volume.
mkdir -p target/macos
xcrun clang -fobjc-arc -O2 -Wall -Werror=objc-method-access -DUCHI_SETUP_TEST \
    native/macos/Setup.m -framework Cocoa -framework Carbon -o target/macos/check-image
target/macos/check-image "$setup" --hosted-runner
