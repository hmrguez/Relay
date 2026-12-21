#!/bin/bash
set -euo pipefail
source .github/scripts/updates.sh
umask 077
: "${RELAY_RELEASE:?Run swift scripts/setup-release.swift on the signing Mac first}"
: "${RUNNER_TEMP:?}" "${ARCHIVE:?}" "${TAG:?}"
secret=$RELAY_RELEASE
unset RELAY_RELEASE
work=$(mktemp -d "$RUNNER_TEMP/relay.XXXXXXXX")
keychain="$work/signing.keychain-db"
cleanup() {
    security delete-keychain "$keychain" >/dev/null 2>&1 || true
    rm -rf "$work"
}
trap cleanup EXIT

# GitHub only masks the complete secret. Mask each decoded field before use.
field() {
    local value
    value=$(printf '%s' "$secret" | base64 -D | jq -er --arg key "$1" '.[$key] | strings | select(length > 0)') || exit 1
    printf '::add-mask::%s\n' "$value" >&2
    printf '%s' "$value"
}
update_key=$(field updateKey)
public_key=$(field updatePublicKey)
if [[ -f dist/appcast.xml ]]; then
    # A different signing key would strand installations on the old feed.
    printf '%s\n' "$update_key" | target/sparkle/bin/sign_update --verify --ed-key-file - dist/appcast.xml
fi
team=$(field team)
apple_id=$(field appleID)
password=$(field password)
p12_password=$(field p12Password)
field p12 | base64 -D > "$work/identity.p12"
keychain_password=$(openssl rand -hex 32)
security create-keychain -p "$keychain_password" "$keychain"
security set-keychain-settings -lut 3600 "$keychain"
security unlock-keychain -p "$keychain_password" "$keychain"
security import "$work/identity.p12" -k "$keychain" -P "$p12_password" -T /usr/bin/codesign
security set-key-partition-list -S apple-tool:,apple: -k "$keychain_password" "$keychain" >/dev/null
security list-keychains -d user -s "$keychain"
identity=$(security find-identity -v -p codesigning "$keychain" |
    awk -v team="($team)" '/"Developer ID Application: / && index($0,team) {print $2}')
[[ "$identity" =~ ^[A-F0-9]{40}$ ]] || { echo "Expected one valid Developer ID Application identity for this team." >&2; exit 1; }

ditto -x -k "dist/$ARCHIVE" "$work"
app="$work/Relay.app"
embed_updater "$app" "$public_key" "$identity" --timestamp
ditto -c -k --keepParent "$app" "$work/submission.zip"
xcrun notarytool submit "$work/submission.zip" --wait --timeout 45m \
    --apple-id "$apple_id" --team-id "$team" --password "$password" \
    --output-format json | tee "$work/submission.json"
jq -e '.status == "Accepted"' "$work/submission.json" >/dev/null
xcrun stapler staple "$app"
xcrun stapler validate "$app"
spctl --assess --type execute --verbose=2 "$app"
mkdir -p release
ditto -c -k --keepParent "$app" "release/$ARCHIVE"
sign_feed release "$TAG" "$update_key"
