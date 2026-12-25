#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
if [ "${1:-}" = "--universal" ]; then
  cargo build --release --locked --target aarch64-apple-darwin
  GGML_SSE42=ON GGML_AVX=ON GGML_AVX2=ON GGML_BMI2=ON GGML_FMA=ON GGML_F16C=ON \
    cargo build --release --locked --target x86_64-apple-darwin
  mkdir -p target/release
  lipo -create -output target/release/said-so \
    target/aarch64-apple-darwin/release/said-so target/x86_64-apple-darwin/release/said-so
else
  cargo build --release --locked
fi
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
app="dist/Said So.app"
rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp target/release/said-so "$app/Contents/MacOS/said-so"
iconset=target/SaidSo.iconset
mkdir -p "$iconset"
for size in 16 32 128 256 512; do
  sips -z $size $size assets/icon.png --out "$iconset/icon_${size}x$size.png" >/dev/null
  double=$((size * 2))
  sips -z $double $double assets/icon.png --out "$iconset/icon_${size}x$size@2x.png" >/dev/null
done
iconutil -c icns "$iconset" -o "$app/Contents/Resources/SaidSo.icns"
cp LICENSE "$app/Contents/Resources/LICENSE.txt"
cp THIRD-PARTY.md "$app/Contents/Resources/THIRD-PARTY.md"
cat > "$app/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>Said So</string>
  <key>CFBundleIdentifier</key><string>io.github.said-so</string>
  <key>CFBundleExecutable</key><string>said-so</string>
  <key>CFBundleIconFile</key><string>SaidSo</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$version</string>
  <key>CFBundleVersion</key><string>$version</string>
  <key>LSMinimumSystemVersion</key><string>13.0</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>NSMicrophoneUsageDescription</key>
  <string>Said So listens while you record and turns your speech into text on this Mac.</string>
</dict>
</plist>
EOF
codesign --force --sign - "$app"
echo "Built $app"
