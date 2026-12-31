# instant 0.1.13, replaced by a web-time shim

The root `[patch.crates-io]` entry selects this directory for `instant`. It is not the published crate: it is a
two-line crate of OxidANT's own that re-exports `web_time::Instant` and `Duration`.

## Why

`kataglyphis_text_web` builds llguidance for wasm32 with its `wasm` feature, since std's `Instant::now()` panics in
a browser. That feature takes `instant` 0.1, which RustSec lists as unmaintained (RUSTSEC-2024-0384). llguidance
uses only `instant::Instant` (`src/lib.rs`), so web-time, already in the lockfile through winit, gives the same
clock: `performance.now()` on wasm32, std's elsewhere.

## Bumping

When llguidance moves to a version without `instant`, delete this directory and its patch entry.
