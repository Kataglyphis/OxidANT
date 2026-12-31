#!/usr/bin/env bash
# Records a test sentence for crates/speech: the default microphone, 16 kHz, mono, 16-bit WAV.
set -euo pipefail

seconds="${1:-8}"
file="${2:-${XDG_CACHE_HOME:-$HOME/.cache}/kataglyphis/speech/test-sentence.wav}"

if ! command -v arecord >/dev/null 2>&1; then
    echo "arecord is not installed (package alsa-utils)" >&2
    exit 1
fi
mkdir -p "$(dirname "$file")"
device=()
if [ -n "${STT_RECORD_DEVICE:-}" ]; then
    device=(-D "$STT_RECORD_DEVICE")
fi
echo "Recording ${seconds} s into ${file}: speak the sentence now." >&2
arecord "${device[@]}" -q -f S16_LE -r 16000 -c 1 -t wav -d "$seconds" "$file"
echo "Recorded ${file}" >&2
