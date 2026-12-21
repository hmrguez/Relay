#!/bin/bash
# Called before exposing the release secret. Check the digest from the official
# Sparkle release before unpacking or executing its tools.
set -euo pipefail
version=2.11.0
sha=34940e60a4f8a0b1c3bcbb8a6ecc15a0708b55d0b667e9a3bfc732df354bb89e
mkdir -p target/sparkle
file="target/Sparkle-$version.tar.xz"
curl -fsSL --retry 3 -o "$file" "https://github.com/sparkle-project/Sparkle/releases/download/$version/Sparkle-$version.tar.xz"
echo "$sha  $file" | shasum -a 256 -c -
tar -xJf "$file" -C target/sparkle
