#!/bin/sh
set -eu

downloads="https://github.com/bartolomeooo/said-so/releases/latest/download"

fail() {
  echo "$1" >&2
  exit 1
}

case "$(uname -s) $(uname -m)" in
  Darwin*) archive="said-so-macos-universal.zip" ;;
  "Linux x86_64") archive="said-so-linux-x86_64.tar.gz" ;;
  *) fail "There is no ready-made version for $(uname -s) $(uname -m). See the README to build it." ;;
esac

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"

echo "Downloading Said So"
curl -fsSL --proto '=https' --retry 2 -O "$downloads/SHA256SUMS"
grep " $archive\$" SHA256SUMS > checksum || fail "The latest version is not ready for your system yet. See the README to build it."
curl -fsSL --proto '=https' --retry 2 -O "$downloads/$archive"
if command -v sha256sum >/dev/null; then
  sha256sum -c checksum >/dev/null || fail "The downloaded file is damaged."
else
  shasum -a 256 -c checksum >/dev/null || fail "The downloaded file is damaged."
fi

install_macos() {
  if [ "$(sw_vers -productVersion | cut -d. -f1)" -lt 13 ]; then
    fail "Said So needs macOS 13 or newer."
  fi
  folder=/Applications
  [ -w "$folder" ] || folder="$HOME/Applications"
  app="$folder/Said So.app"
  mkdir -p "$folder"
  ditto -x -k "$archive" new
  codesign --verify --strict "new/Said So.app" || fail "The app has a broken signature."
  if pgrep -xq said-so; then
    fail "Close Said So and run this again."
  fi
  rm -rf "$app"
  mv "new/Said So.app" "$app"
  echo "Installed in $app"
  [ -n "${SAID_SO_NO_OPEN:-}" ] || open "$app"
}

install_linux() {
  mkdir new
  tar -xzf "$archive" -C new
  data="${XDG_DATA_HOME:-$HOME/.local/share}"
  bin="$HOME/.local/bin"
  mkdir -p "$bin" "$data/applications" "$data/icons/hicolor/scalable/apps"
  rm -f "$bin/said-so"
  install -m 755 new/said-so "$bin/said-so"
  install -m 644 new/logo.svg "$data/icons/hicolor/scalable/apps/said-so.svg"
  cat > "$data/applications/said-so.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=Said So
Comment=Speak, and get the text
Exec="$bin/said-so"
Icon=said-so
Categories=AudioVideo;Audio;Utility;
EOF
  if ldd "$bin/said-so" | grep -q "not found"; then
    sound=libasound2
    if apt-cache show libasound2t64 >/dev/null 2>&1; then
      sound=libasound2t64
    fi
    echo "Some system libraries are missing. On Debian or Ubuntu, run:"
    echo "  sudo apt install libwebkit2gtk-4.1-0 libvulkan1 $sound"
    ldd "$bin/said-so" | grep "not found"
  fi
  echo "Installed in $bin/said-so. You can start it from the app menu."
}

case "$archive" in
  *macos*) install_macos ;;
  *linux*) install_linux ;;
esac
