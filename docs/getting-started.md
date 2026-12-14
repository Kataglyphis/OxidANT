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
| `profile` | `cargo build --workspace --locked --profile profile` | `release` plus debuginfo |
| `observant` | `cargo build --locked --profile observant -p kataglyphis_observant` | `release`, but a panic unwinds |
| `bridge` | `cargo build --locked --profile bridge -p kataglyphis_cxx_bridge` | `release`, but a panic unwinds, so `guarded()` catches it |

What each target builds:
[crates.md § No features](crates.md#no-features-the-target-decides). Running what you built:
[running.md](running.md); testing it: [testing.md](testing.md).

## API docs

```bash
cargo doc --open
```

`docs.yml` publishes the API docs and the guides in `docs/` to <https://rust.jonasheinle.de> on every
push to `develop` or `main` ([ci.md](ci.md#lane-facts-that-cost-debugging-time)). Locally:

- `bash scripts/linux/ci-container-steps.sh docs` builds the API pages into `target/doc`, without the guides.
- `bash scripts/linux/check-docs-site.sh` builds the whole site and runs the link gate. Its known
  exceptions are in `docs/site-links.allow`.

The `oxidant` crate's front page is `README.md` (`src/lib.rs`), so the README links absolutely and gives
every code block a language ([AGENTS.md § 6](../AGENTS.md#6-docs-owned-by-this-repo)).

## On a Windows checkout

- A CRLF checkout breaks bash in the container at `set: pipefail\r: invalid option name`. `.gitattributes`
  pins `*.sh`, the workflows and `models.lock` to LF; an older checkout needs the one-time fix in
  [the hub's failure-modes.md](https://github.com/Kataglyphis/ANTfrastructure/blob/develop/docs/failure-modes.md#set-pipefailr-invalid-option-name).
- A box without the MSVC C++ build tools links nothing:
  [§ Verifying locally on a Windows box](#verifying-locally-on-a-windows-box-no-msvc-required).
- The Windows container build is [windows.md](windows.md).

## Linux containers locally (Rancher Desktop)

Any CI step runs as `bash scripts/linux/ci-container-steps.sh <step>` in the family Linux
image ([ci.md](ci.md)). From PowerShell, with `target/` and the cargo home on named volumes:

```pwsh
$image = bash third_party/ANTfrastructure/linux/scripts/ci-image-ref.sh
nerdctl run --rm --platform linux/amd64 `
  -v "C:\path\to\OxidANT:/workspace" -w /workspace `
  --mount type=volume,source=ox-target,target=/workspace/target `
  --mount type=volume,source=ox-cargo-home,target=/tmp/cargo-home -e CARGO_HOME=/tmp/cargo-home `
  $image bash -lc 'bash scripts/linux/ci-container-steps.sh fmt-clippy'
```

On a Linux host, from the checkout:

```bash
image=$(bash third_party/ANTfrastructure/linux/scripts/ci-image-ref.sh)
nerdctl run --rm -v "$PWD:/workspace" -w /workspace \
  --mount type=volume,source=ox-target,target=/workspace/target \
  --mount type=volume,source=ox-cargo-home,target=/tmp/cargo-home -e CARGO_HOME=/tmp/cargo-home \
  "$image" bash -lc 'bash scripts/linux/ci-container-steps.sh fmt-clippy'
```

- **`target/` is a volume, not a `CARGO_TARGET_DIR` elsewhere**: the `docs` step copies
  into `./target/doc`. The volume also keeps the Linux build off the checkout's MSVC `target/`.
- **A new volume belongs to root**; the image runs as uid 1001, so chown it once:
  `nerdctl run --rm --user root --entrypoint chown --mount type=volume,source=<vol>,target=/vol $image -R 1001:1001 /vol`.
- **The cargo steps need no git; `run-lint-gates.sh` does.** In a submodule checkout `.git`
  points outside the mount, so run that gate in Git Bash on the host.
- Shell scripts must be LF: [§ On a Windows checkout](#on-a-windows-checkout).

`nerdctl` rather than `docker`, `:latest`, Git Bash's path mangling, `-v name:/path` and an
empty mount: ANTfrastructure's
[`rancher-desktop-linux-containers.md`](https://github.com/Kataglyphis/ANTfrastructure/blob/develop/docs/rancher-desktop-linux-containers.md).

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
