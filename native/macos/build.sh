#!/bin/sh
# Build a local test bundle, without installation or registration.
set -eu
cd "$(dirname "$0")/../.."
test "$(uname -s)" = Darwin || { echo 'macOS SDK が必要です' >&2; exit 1; }
cargo build --release --locked -p uchitsugi-native
app=target/Uchitsugi.app/Contents
mkdir -p "$app/MacOS"
cp native/macos/Info.plist "$app/Info.plist"
plutil -lint "$app/Info.plist"
xcrun clang -fobjc-arc -Wall -Inative/include native/macos/Uchitsugi.m \
  target/release/libuchitsugi_native.a -framework Cocoa -framework Carbon \
  -framework InputMethodKit -framework Security -framework SystemConfiguration \
  -o "$app/MacOS/Uchitsugi"
