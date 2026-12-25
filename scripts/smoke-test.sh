#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
text=$("$1" --transcribe tests/jfk.wav)
echo "$text"
case "$text" in
  *"what your country can do for you"*) echo "Transcription works" ;;
  *) echo "The text is wrong." >&2; exit 1 ;;
esac
