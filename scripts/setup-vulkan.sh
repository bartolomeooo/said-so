#!/bin/sh
set -eu
version=1.4.370.0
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
    fetch linux bb620dd5874ca198e07aebaff9a5824af6dc15074927dc93c43dc525bf42fdc4 "$archive"
    tar -xf "$archive" -C "$folder" --strip-components=2 "$version/x86_64/bin/glslc" "$version/x86_64/include"
    ;;
  *)
    installer="vulkansdk-windows-X64-$version.exe"
    runtime="VulkanRT-X64-$version-Components.zip"
    fetch windows 05b984f7279c82b5e4cee9db326ade1f759230fa07a37f5f1f486f158f3a4102 "$installer"
    fetch windows c6da9e9a9cd77302e93fa4d1c5e1bbe7587abad80108d5dbebebe0d9ee9dd82f "$runtime"
    "./$installer" --root "$(cygpath -w "$work/sdk")" --accept-licenses --default-answer \
      --confirm-command install copy_only=1
    unzip -q "$runtime"
    mkdir -p "$folder/Bin" "$folder/Lib"
    cp sdk/Bin/glslc.exe "$folder/Bin/"
    cp sdk/Lib/vulkan-1.lib "$folder/Lib/"
    cp -R sdk/Include "$folder/"
    cp "VulkanRT-X64-$version-Components/x64/vulkan-1.dll" "$folder/"
    cp "VulkanRT-X64-$version-Components/VulkanRT-License.txt" "$folder/"
    ;;
esac
