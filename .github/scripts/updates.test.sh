#!/bin/bash
set -euo pipefail
source .github/scripts/updates.sh
work=$(mktemp -d "$PWD/target/relay-test.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
app="$work/Relay.app"
ditto "${1:-dist/Relay.app}" "$app"
version=$(plutil -extract CFBundleVersion raw -o - "$app/Contents/Info.plist")
archive="Relay-$version-macos-arm64.zip"
# Ephemeral test key. No Apple account or developer keychain needed.
read -r seed public < <(node -e '
const { privateKey } = require("node:crypto").generateKeyPairSync("ed25519");
const { d, x } = privateKey.export({format: "jwk"});
console.log(...[d,x].map(value => Buffer.from(value, "base64url").toString("base64")));
')
embed_updater "$app" "$public" - --timestamp=none
mkdir "$work/feed"
ditto -c -k --keepParent "$app" "$work/feed/$archive"
sign_feed "$work/feed" "v$version" "$seed"
xml="$work/feed/appcast.xml"
grep -Fq "https://github.com/hmrguez/Relay/releases/download/v$version/$archive" "$xml"
grep -Fq '<sparkle:bundleIdentifier>dev.relay.ide</sparkle:bundleIdentifier>' "$xml"
signature=$(xmllint --xpath 'string(//enclosure/@*[local-name()="edSignature"])' "$xml")
printf '%s\n' "$seed" | target/sparkle/bin/sign_update --verify --ed-key-file - "$work/feed/$archive" "$signature"

# Exercise the exact dynamic loading path without replacing a real installation.
plutil -replace CFBundleIdentifier -string dev.relay.ide.updater-test "$app/Contents/Info.plist"
clang -fobjc-arc -framework AppKit tests/updates.m -o "$app/Contents/MacOS/Relay"
codesign --force --sign - "$app"
"$app/Contents/MacOS/Relay"
