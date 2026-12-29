#!/bin/sh
set -eu
version=1.4.328.1
downloads="https://sdk.lunarg.com/sdk/download/$version"
mkdir -p "$1"
folder=$(cd "$1" && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"

fetch() {
  curl -fsSL --proto '=https' --retry 3 -o "$3" "$downloads/$1/$3"
  echo "$2  $3" | sha256sum -c -
}

case "$(uname -s)" in
  Linux)
    archive="vulkansdk-linux-x86_64-$version.tar.xz"
    fetch linux 241e75b56c91c0d210ed07a7c638ec05a3e5b0e4c66ba9f0ba0f102d823ad6bf "$archive"
    tar -xf "$archive" -C "$folder" --strip-components=2 "$version/x86_64/bin/glslc" "$version/x86_64/include"
    ;;
  *)
    installer="vulkansdk-windows-X64-$version.exe"
    runtime="VulkanRT-X64-$version-Components.zip"
    fetch windows a8675df6d538079c2a719a9373994948091db785b48f142e024254e76348d16c "$installer"
    fetch windows 293efbb2c11e60429df7770f40e3c5c811a7fa42af81de0cc41e8718ddb2b373 "$runtime"
    "./$installer" --root "$(cygpath -wl "$work")\sdk" --accept-licenses --default-answer \
      --confirm-command install copy_only=1
    "$(cygpath -S)/tar.exe" -xf "$runtime"
    mkdir -p "$folder/Bin" "$folder/Lib"
    cp sdk/Bin/glslc.exe "$folder/Bin/"
    cp sdk/Lib/vulkan-1.lib "$folder/Lib/"
    cp -R sdk/Include "$folder/"
    cp "VulkanRT-X64-$version-Components/x64/vulkan-1.dll" "$folder/"
    cp "VulkanRT-X64-$version-Components/VulkanRT-License.txt" "$folder/"
    ;;
esac
