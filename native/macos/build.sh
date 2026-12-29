#!/bin/sh
# All build inputs must already be available. No system-wide installation here.
set -eu
cd "$(dirname "$0")/../.."
test "$(uname -s)" = Darwin || { echo 'macOS SDK が必要です' >&2; exit 1; }
export MACOSX_DEPLOYMENT_TARGET=13.0
out=target/macos
disk="$out/disk"
setup="$disk/打継セットアップ.app"
app="$setup/Contents/Helpers/Uchitsugi.app"
# Only clean the generated staging folder (never ~/Library/Input Methods).
rm -rf "$disk"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources" "$setup/Contents/MacOS" \
    "$setup/Contents/Resources" "$out/Uchitsugi.iconset" dist
for triple in aarch64-apple-darwin x86_64-apple-darwin; do
    cargo build --release --locked --offline --workspace --target "$triple"
done
for file in libuchitsugi_native.a uchitsugi; do
    xcrun lipo -create "target/aarch64-apple-darwin/release/$file" \
        "target/x86_64-apple-darwin/release/$file" -output "$out/$file"
done
python3 tools/notices.py
xcrun clang -fobjc-arc -framework Cocoa native/macos/Icon.m -o "$out/icon"
"$out/icon" "$out/Uchitsugi.iconset"
iconutil -c icns "$out/Uchitsugi.iconset" -o "$out/Uchitsugi.icns"
cp native/macos/Info.plist "$app/Contents/Info.plist"
cp native/macos/Setup.plist "$setup/Contents/Info.plist"
for bundle in "$app" "$setup"; do
    plutil -lint "$bundle/Contents/Info.plist"
    cp "$out/Uchitsugi.icns" "$bundle/Contents/Resources/"
done
notices="$app/Contents/Resources/NOTICES"
mkdir -p "$notices"
for name in THIRD-PARTY.txt Mozc-LICENSE.txt dependencies.json uchitsugi.cdx.json; do
    cp "target/notices/$name" "$notices"
done
if test -f target/notices/COPYRIGHT-library.html; then
    cp target/notices/COPYRIGHT-library.html "$notices"
fi
cp tools/try.html "$disk/打継の動作確認.html"
cp native/macos/macOS.txt "$disk/使い方.txt"
compile() {
    xcrun clang -fobjc-arc -O2 -Wall -Werror=objc-method-access -Inative/include "$@" -framework Cocoa -framework Carbon
}
ime() {
    compile native/macos/Uchitsugi.m "$out/libuchitsugi_native.a" \
      -framework InputMethodKit -framework Security -framework SystemConfiguration "$@"
}
ime -arch arm64 -arch x86_64 -o "$app/Contents/MacOS/Uchitsugi"
compile -arch arm64 -arch x86_64 native/macos/Setup.m -o "$setup/Contents/MacOS/Setup"
xcrun lipo "$app/Contents/MacOS/Uchitsugi" -verify_arch arm64 x86_64
xcrun lipo "$setup/Contents/MacOS/Setup" -verify_arch arm64 x86_64
for binary in "$out/uchitsugi" "$app" "$setup"; do
    codesign --force --sign - "$binary"
    codesign --verify --strict --deep "$binary"
done
fixture="$out/Fixture.app/Contents"
mkdir -p "$fixture/MacOS"
cp native/macos/Info.plist "$fixture/Info.plist"
plutil -replace CFBundleIdentifier -string local.uchitsugi.Fixture "$fixture/Info.plist"
if test "${RUNNER_ENVIRONMENT:-}" = github-hosted && test "${GITHUB_ACTIONS:-}" = true; then
    # The fixture is a foreground client for WebKit, independent of the IME.
    plutil -remove LSBackgroundOnly "$fixture/Info.plist"
    plutil -remove LSUIElement "$fixture/Info.plist"
    ime -DUCHI_APP_TEST -DUCHI_WEB_TEST -framework WebKit -o "$fixture/MacOS/Uchitsugi"
else
    ime -DUCHI_APP_TEST -o "$fixture/MacOS/Uchitsugi"
fi
compile -DUCHI_SETUP_TEST native/macos/Setup.m -o "$out/check-setup"
"$fixture/MacOS/Uchitsugi"
"$out/check-setup" "$PWD/$setup"
# Scan a read-only disk image, then include its digest alongside it.
dmg=Uchitsugi-macOS-universal.dmg
hdiutil create -ov -volname 'Uchitsugi' -srcfolder "$disk" -fs HFS+ -format UDZO "dist/$dmg"
hdiutil verify "dist/$dmg"
(cd dist && shasum -a 256 "$dmg" >"$dmg.sha256")
