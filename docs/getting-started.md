# Getting started

How to build OxidANT, read its API docs and run its CI steps on your own machine.

## Prerequisites

- The Rust toolchain named by `RUST_VERSION` in the hub's
  [`versions.env`](https://github.com/Kataglyphis/ANTfrastructure/blob/develop/linux/scripts/01-core/versions.env)
  (`third_party/ANTfrastructure/linux/scripts/01-core/versions.env` in a checkout).
- A C++ compiler for `cxx`, which `crates/cxx_bridge` and `crates/accel_bridge` build. On Windows that is the
  Visual Studio C++ build tools, which the MSVC Rust toolchain needs to link anyway.
- GStreamer's development files and the chain-built ONNX Runtime. The family images carry both; on a bare
  host see [crates.md § System dependencies](crates.md#system-dependencies).

## Build

```bash
git clone --recurse-submodules --branch develop https://github.com/Kataglyphis/OxidANT.git
cd OxidANT
cargo build --workspace --locked
```

The profiles in `Cargo.toml`:

| Profile | Command | What it is |
| --- | --- | --- |
| dev | `cargo build --workspace --locked` | Debug |
| `release` | `cargo build --workspace --locked --release` | Fat LTO, one codegen unit, `panic = "abort"`, stripped |
| `profile` | `cargo build --workspace --locked --profile profile` | `release` plus line tables for a profiler and the timing spans of `crates/probes`, for the app's profile build |
| `observant` | `cargo build --locked --profile observant -p kataglyphis_observant` | `release`, but a panic unwinds |
| `knowledge` | `cargo build --locked --profile knowledge -p kataglyphis_knowledge_cli` | `release`, but a panic unwinds, so a broken file is an error in the index |
| `bridge` | `cargo build --locked --profile bridge -p kataglyphis_cxx_bridge` | `release`, but a panic unwinds, so `guarded()` catches it |

What each target builds:
[crates.md § No features](crates.md#no-features-the-target-decides). Running what you built:
[running.md](running.md); testing it: [testing.md](testing.md).

## API docs

```bash
cargo doc --open
```

`docs.yml` publishes the API docs and the guides in `docs/` to <https://rust.jonasheinle.de>.
The nightly run publishes `develop`; a push to `main` publishes `main` ([ci.md](ci.md#tiers)). Locally:

- `bash scripts/linux/ci-container-steps.sh docs` builds the API pages alone into `target/doc`.
- `bash scripts/linux/check-docs-site.sh` builds the whole site into `.docs-markdown/html` and runs the link gate. Its known
  exceptions are in `docs/site-links.allow`.

The `oxidant` crate's front page is `README.md` (`src/lib.rs`), so the README links absolutely and gives
every code block a language ([AGENTS.md § 6](../AGENTS.md#6-docs-owned-by-this-repo)).

## On a Windows checkout

- A CRLF checkout breaks bash in the container at `set: pipefail\r: invalid option name`. `.gitattributes`
  pins `*.sh`, the workflows and `models.lock` to LF; an older checkout needs the one-time fix in
  [the hub's linux-cross-failures.md](https://github.com/Kataglyphis/ANTfrastructure/blob/develop/docs/linux-cross-failures.md#set-pipefailr-invalid-option-name).
- A box without the MSVC C++ build tools links nothing:
  [§ Verifying locally on a Windows box](#verifying-locally-on-a-windows-box-no-msvc-required).
- The Windows container build is [windows.md](windows.md).

## Linux containers locally (Rancher Desktop)

Every local build, test and CI step runs in the family Linux image. Run it from the checkout's root,
in Git Bash, WSL or Linux ([ci.md](ci.md)):

```bash
bash scripts/linux/run-in-container.sh bash scripts/linux/ci-container-steps.sh fmt-clippy
bash scripts/linux/run-in-container.sh bash scripts/linux/run-lint-gates.sh
```

- **It wraps the hub's `run-in-ci-image.sh`.** That adds both sccache levels, `RUSTC_WRAPPER` and
  `KATAGLYPHIS_IN_CONTAINER=1`, and its status line names the levels
  ([sccache standard](../third_party/ANTfrastructure/docs/sccache-standard.md#local-container-runs)).
  The build and package scripts refuse a run without that marker.
- **`target/`, the cargo home and sccache's disk are volumes**: `ox-target`, `ox-cargo-home`, `ox-sccache`.
  The `docs` step copies into `./target/doc`. The volume keeps the Linux build off an MSVC `target/`.
- **`run-lint-gates.sh` needs git.** A worktree's or a submodule's `.git` points outside the mount: use a clone.
- Shell scripts must be LF: [§ On a Windows checkout](#on-a-windows-checkout).

`nerdctl` rather than `docker`, `:latest`, Git Bash's path mangling and an empty mount: ANTfrastructure's
[`linux-containers-on-windows.md`](https://github.com/Kataglyphis/ANTfrastructure/blob/develop/docs/linux-containers-on-windows.md).

## Verifying locally on a Windows box (no MSVC required)

Without the MSVC "C++ build tools" workload **nothing links**. In Git Bash, `/usr/bin/link.exe` is coreutils'
`link`, which shadows the MSVC linker and dies with `link: missing operand after '\377\376'`. That is an
environment fault, never a code fault. Verify in WSL instead:

```bash
# once, as root inside the distro
apt-get install -y build-essential pkg-config curl git libssl-dev \
    libgstreamer1.0-dev libgstreamer-plugins-base1.0-dev gstreamer1.0-plugins-base libgtk-4-dev
# optional: a software Vulkan adapter so the headless golden tests actually run
apt-get install -y mesa-vulkan-drivers vulkan-tools
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs -o /tmp/ri.sh
# the toolchain is the hub's, read from the submodule
RUST_VERSION="$(. third_party/ANTfrastructure/linux/scripts/01-core/versions.env; echo "$RUST_VERSION")"
sh /tmp/ri.sh -y --profile minimal --default-toolchain "$RUST_VERSION" -c rustfmt -c clippy
```

Then, from the repo root, put `CARGO_TARGET_DIR` on a Linux-native path, never the slow 9p-mounted Windows tree:

```bash
export CARGO_TARGET_DIR=/root/kt
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
KATAGLYPHIS_REQUIRE_GPU=1 cargo test --workspace --locked
```

`KATAGLYPHIS_REQUIRE_GPU=1` is the CI lanes' flag ([testing.md](testing.md#the-whole-suite)): without it the golden
tests pass having rendered nothing. The ORT tests need the chain ORT, which WSL lacks and the image has.
