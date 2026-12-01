#!/usr/bin/env bash
# Where cargo writes and the wasm32 browser build read from there, so no script reparses cargo metadata itself.

# cargo_target_dir: the workspace's target directory, wherever CARGO_TARGET_DIR or a cargo config moves it.
cargo_target_dir() {
    cargo metadata --locked --no-deps --format-version 1 \
        | python3 -c 'import json, sys; print(json.load(sys.stdin)["target_directory"])'
}

# wasm_web_tools: the wasm32 target and Cargo.lock's wasm-bindgen CLI that wasm_web_build needs; 2 when either is missing.
wasm_web_tools() {
    # cargo install puts the pinned CLI here, which the image's PATH leaves out.
    export PATH="${CARGO_HOME:-${HOME}/.cargo}/bin:${PATH}"
    antfrastructure_source linux/scripts/lib/rust-toolchain.sh
    # A bare runner's rustup has the host target only, and rustc then fails on cfg-if with "can't find crate for core".
    ensure_wasm32_target || return 2
    ensure_wasm_bindgen Cargo.lock || return 2
}

# wasm_web_build PACKAGE OUT_DIR TARGET_DIR: the package's release wasm32 module, bound for a browser into OUT_DIR.
wasm_web_build() {
    cargo build --locked -p "$1" --target wasm32-unknown-unknown --release || return $?
    wasm-bindgen "$3/wasm32-unknown-unknown/release/$1.wasm" --out-dir "$2" --target web
}

# wasm_test PACKAGE TEST: one integration test built for wasm32 and run in node by Cargo.lock's wasm-bindgen-test-runner.
wasm_test() {
    CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUNNER=wasm-bindgen-test-runner         cargo test --locked -p "$1" --target wasm32-unknown-unknown --test "$2"
}
