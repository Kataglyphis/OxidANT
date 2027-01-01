# kataglyphis_speech

CPU speech to text: Whisper base on [candle](https://github.com/huggingface/candle), in pure Rust.
It reads a 16-bit PCM mono WAV file (any sample rate, resampled to 16 kHz), transcribes it on the CPU
and prints the text. The crate downloads nothing, and no GPU is used.

## Model files

Three files of the official [`openai/whisper-base`](https://huggingface.co/openai/whisper-base)
repository, kept in one directory: `${XDG_CACHE_HOME:-$HOME/.cache}/kataglyphis/whisper/base`
by default, and `%LOCALAPPDATA%\kataglyphis\whisper\base` on a Windows PC that sets neither variable.
`STT_MODEL_DIR` or `--model-dir` points at another directory.

| File | Size | Checked against |
| --- | --- | --- |
| `model.safetensors` | 290 403 936 bytes | SHA-256 `07cadb9f25677c8d50df603e66a98fbd842cce45047139baeb16e6219a1e807b`, the Hub's LFS value |
| `config.json` | 1 983 bytes | Hub blob ID `708cca09e7e8a9364e444efe8b4f9c2691fc5f51` |
| `tokenizer.json` | 2 480 466 bytes | Hub blob ID `1e95340ff836fad1b5932e800fb7b8c5e6d78a74` |

The Hub publishes SHA-256 values for LFS files only, so the two JSON files are checked by their git
blob IDs, which `git hash-object` computes. The `sha256sum` line prints the SHA-256 of all three.

Licence: Whisper's code is MIT (`openai/whisper` on GitHub). The `openai/whisper-base` model card
declares Apache-2.0, so the weights are used under that declaration. The weights are never committed.

OmniAccelerANT downloads the three files when a person asks for it: `speech_model_download` in
[`src/api/speech.rs`](../../src/api/speech.rs) reads
[`resources/models/speech.lock`](../../resources/models/speech.lock), checks each SHA-256 and puts the files where this
crate looks. By hand:

```bash
dir="${XDG_CACHE_HOME:-$HOME/.cache}/kataglyphis/whisper/base"
base=https://huggingface.co/openai/whisper-base/resolve/main
mkdir -p "$dir"
curl -fL -o "$dir/model.safetensors.part" "$base/model.safetensors"
echo "07cadb9f25677c8d50df603e66a98fbd842cce45047139baeb16e6219a1e807b  $dir/model.safetensors.part" | sha256sum -c -
mv "$dir/model.safetensors.part" "$dir/model.safetensors"
for name in config.json tokenizer.json; do
  curl -fL -o "$dir/$name" "$base/$name"
done
test "$(git hash-object "$dir/config.json")" = 708cca09e7e8a9364e444efe8b4f9c2691fc5f51
test "$(git hash-object "$dir/tokenizer.json")" = 1e95340ff836fad1b5932e800fb7b8c5e6d78a74
sha256sum "$dir/model.safetensors" "$dir/config.json" "$dir/tokenizer.json"
```

## Record a test sentence

`scripts/linux/record-test-sentence.sh [seconds] [file]` records 8 seconds by default from the
default capture device into `${XDG_CACHE_HOME:-$HOME/.cache}/kataglyphis/speech/test-sentence.wav`.
Set `STT_RECORD_DEVICE` to another device (`arecord -L` lists them). The same recording by hand:

```bash
arecord -q -f S16_LE -r 16000 -c 1 -t wav -d 8 "$HOME/.cache/kataglyphis/speech/test-sentence.wav"
```

## Transcribe

```bash
cargo run -p kataglyphis_speech --bin transcribe -- "$HOME/.cache/kataglyphis/speech/test-sentence.wav"
```

The transcript goes to stdout. `--language de` (or `en`) skips the language detection.

## Test

```bash
STT_TEST_WAV="$HOME/.cache/kataglyphis/speech/test-sentence.wav" \
STT_TEST_EXPECTED="the sentence you spoke" \
cargo test -p kataglyphis_speech --test transcribe_recording -- --nocapture
```

The test compares words: case, punctuation and spacing do not count. `STT_LANGUAGE` sets its
language. Without `STT_TEST_WAV` the test prints a `SKIP` line and passes, since no recording is
committed. The test for a clip without speech needs only the model. `cargo test -p
kataglyphis_speech` runs the WAV reader, resampler, filter bank and tokenizer tests on generated data.

## Scope

Whisper base only, with greedy decoding and no timestamps. Recordings longer than 30 seconds are
transcribed in 30-second windows and joined. A window that Whisper itself takes for silence or noise
adds no words. Other WAV layouts (stereo, 8-bit, float) are refused.
The browser build is not done yet; candle itself is pure Rust.
