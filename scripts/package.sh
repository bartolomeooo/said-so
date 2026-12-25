#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
files=$PWD/dist/files
case "$1" in
  macos)
    ./scripts/bundle-macos.sh --universal
    ./scripts/smoke-test.sh "dist/Said So.app/Contents/MacOS/said-so"
    mkdir -p "$files"
    ditto -c -k --keepParent "dist/Said So.app" "$files/said-so-macos-universal.zip"
    ;;
  linux)
    folder=dist/linux
    rm -rf "$folder"
    mkdir -p "$folder" "$files"
    if [ "$(uname -s)" = Linux ]; then
      cargo build --release --locked
      ./scripts/smoke-test.sh target/release/said-so
      cp target/release/said-so "$folder/"
    else
      docker build --platform linux/amd64 -f scripts/linux.Dockerfile --output "$folder" .
    fi
    cp assets/logo.svg LICENSE THIRD-PARTY.md "$folder/"
    COPYFILE_DISABLE=1 tar --no-xattrs -czf "$files/said-so-linux-x86_64.tar.gz" -C "$folder" said-so logo.svg LICENSE THIRD-PARTY.md
    ;;
  windows)
    folder=dist/windows
    rm -rf "$folder"
    mkdir -p "$folder" "$files"
    cargo build --release --locked
    cp target/release/said-so.exe .vulkan/vulkan-1.dll .vulkan/VulkanRT-License.txt THIRD-PARTY.md "$folder/"
    cp LICENSE "$folder/LICENSE.txt"
    ./scripts/smoke-test.sh "$folder/said-so.exe"
    7z a "$files/said-so-windows-x86_64.zip" "./$folder/*"
    ;;
esac
