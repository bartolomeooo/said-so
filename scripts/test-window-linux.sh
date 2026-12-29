#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
app=target/release/said-so
export DISPLAY=:99
export XDG_RUNTIME_DIR="${XDG_RUNTIME_DIR:-$(mktemp -d)}"
if [ -z "${DBUS_SESSION_BUS_ADDRESS:-}" ]; then
  exec dbus-run-session -- "$0"
fi
Xvfb :99 -screen 0 1000x700x24 &
screen=$!
trap 'kill $screen $window 2>/dev/null || true' EXIT
window=
sleep 1
pulseaudio --start --exit-idle-time=-1
pactl load-module module-null-sink sink_name=speech >/dev/null
pactl set-default-source speech.monitor

settings="${XDG_CONFIG_HOME:-$HOME/.config}/said-so/config.json"
"$app" &
window=$!
for _ in $(seq 1 150); do
  sleep 2
  ! grep -q '"prepared_for": "' "$settings" 2>/dev/null || break
done
"$app" --toggle
sleep 6
paplay --device=speech tests/jfk.wav
import -window root target/recording.png
"$app" --toggle
copied=
for _ in $(seq 1 240); do
  sleep 2
  place=$(xdotool search --name '^Said So$' getwindowgeometry --shell | tail -5)
  eval "$place"
  xdotool mousemove $((X + WIDTH - 80)) $((Y + HEIGHT - 46)) click 1
  sleep 0.5
  copied=$(timeout 2 xclip -selection clipboard -o 2>/dev/null || true)
  [ -z "$copied" ] || break
done
import -window root target/done.png
echo "$copied"
case "$copied" in
  *"what your country can do for you"*) echo "The window works" ;;
  *) echo "The copied text is wrong." >&2; exit 1 ;;
esac
