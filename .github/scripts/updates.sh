# Sourced by notarize.sh and the packaging test.
embed_updater() {
    local app=$1 public_key=$2 identity=$3 timestamp=$4
    local framework="$app/Contents/Frameworks/Sparkle.framework"
    local version="$framework/Versions/B"
    mkdir -p "$app/Contents/Frameworks"
    ditto target/sparkle/Sparkle.framework "$framework"
    cp target/sparkle/LICENSE "$app/Contents/Resources/Sparkle-LICENSE.txt"
    plutil -insert SUPublicEDKey -string "$public_key" "$app/Contents/Info.plist"

    # Relay isn't App Sandbox enabled. Omit unused XPC services and SDK headers.
    rm -rf "$version/XPCServices" "$framework/XPCServices" \
        "$version/Headers" "$version/PrivateHeaders" "$version/Modules" \
        "$framework/Headers" "$framework/PrivateHeaders" "$framework/Modules"
    local target
    for target in "$version/Autoupdate" "$version/Updater.app" "$framework" "$app"; do
        codesign --force --options runtime --sign "$identity" "$timestamp" "$target"
    done
    codesign --verify --deep --strict --verbose=2 "$app"
}

sign_feed() {
    local directory=$1 tag=$2 key=$3
    local url="https://github.com/hmrguez/Relay/releases/download/$tag/"
    printf '%s\n' "$key" | target/sparkle/bin/generate_appcast --ed-key-file - \
        --download-url-prefix "$url" --link "https://github.com/hmrguez/Relay/releases/tag/$tag" \
        --maximum-deltas 0 "$directory"
    printf '%s\n' "$key" | target/sparkle/bin/sign_update --verify --ed-key-file - "$directory/appcast.xml"
}
