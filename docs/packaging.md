# Packages

The existing CPU packages carry the GStreamer libraries and the GUI's plugins,
the chain-built ONNX Runtime, the model, and on Linux the image's C and C++ runtime. On
Windows the MSIX, the MSI and the NSIS setup are steps of `Build-Windows.ps1`, beside the portable bundle in
`dist\windows-<x64|arm64>\` ([ci.md](ci.md));
on Linux `scripts/linux/package-linux.sh` packs one bundle four ways
([§ Linux](#linux-tar-deb-appimage-flatpak)).

## GPU package candidates

Two workflows build our GPU packages. They run by hand, on `[ci gpu]` in a commit message and for every release:

| Workflow | Builds |
| --- | --- |
| [Linux GPU](https://github.com/Kataglyphis/OxidANT/actions/workflows/linux-gpu-candidates.yml) | tar, deb and AppImage for NVIDIA x64 and arm64 and for AMD x64 |
| [Windows GPU](https://github.com/Kataglyphis/OxidANT/actions/workflows/windows-gpu-candidates.yml) | one portable ZIP each for NVIDIA x64 and AMD x64 |

To get one, open a successful run and download its artifact under Artifacts (sign-in required). It needs the host's
GPU driver and runtime. Its name starts with `unverified`, because no GPU has run it yet.

The input `gpu-tuple` or `gpu-vendor` selects one variant. One variant's failed build does not stop the others. Calls
that overlap in one run need their own
[`invocation-scope`](../third_party/ANTfrastructure/docs/gpu-artifact-receipts.md#reusable-workflow-invocation-scopes).

### From a candidate to a release

A release ships a GPU package only after it ran on a GPU. No hosted runner has one, so the owner's machine proves it.
ANTfrastructure describes the [receipts](../third_party/ANTfrastructure/docs/gpu-hand-receipts.md) in full, and
`.github/gpu-packages.json` names our packages and their checks:

1. The workflow builds the packages. Its `clean-host` job runs the same bytes on a runner without a GPU: the model and
   the media pipeline on the CPU. On Linux the program must also refuse the GPU there, and name the vendor library that
   is missing.
2. On a machine with the card, check out the run's commit and check the same run's packages:

   ```bash
   python3 third_party/ANTfrastructure/shared/python/gpu_hand_run.py RUN_ID linux-amd-x64
   ```

   The other variants are `linux-nvidia-x64`, `windows-nvidia-x64` and `windows-amd-x64`. Windows starts it with
   `python`. `--device-index` names another card than the first.
3. A release waits for the owner's approval. Its `gpu-promote` job then compares both receipts with the packages, and
   without them the release fails.

Nobody has a Linux arm64 machine with an NVIDIA card. Those packages are built and checked on the CPU, but no release
ships them.

### The check on a GPU

`scripts/linux/profile-gpu-packages.sh` checks the tarball, the extracted DEB and the AppImage, each through its own
launcher. It needs `dpkg-deb`, and no FUSE. `scripts/windows/Test-GpuPackage.ps1` checks the ZIP. Both do this:

- They run `onnx-check` and want model operators on the GPU's provider in its profile. For AMD on Linux the provider is
  called `MIGraphX`, the name of AMD's plugin module.
- They detect the two cats of `two_cats.jpg` on the CPU and on the GPU, and repeat each inference in its session. All
  results must agree: every detection above 0.25 has a partner of its class, with a box IoU of at least 0.90 and a
  score difference of at most 0.05. The CPU must find two separate cats.

These tolerances are provisional until a card has run the check.

### How the GPU packages are built

`package-linux.sh --ort-variant nvidia` selects the chain GPU ORT and its CUDA provider.
`--ort-variant amd` selects the chain CPU ORT and AMD's plugin module `libmigraphx-ep.so` from
the image's `$ORT_AMDGPU_EP_ROOT/lib`; the hub's `stage_ort_runtime` puts the module in the
bundle's `lib/`, beside the ONNX Runtime library, where the detector looks for it
([running.md](running.md)). The module stays byte for byte the image's, and the image's plugin
tree of licence texts and its `provenance.txt` travel in `licenses/onnxruntime-ep-amdgpu/`: no
wheel carries them, so the hub's `stage_plugin_ep_notices` stages them and
`verify-gpu-packages.sh` compares them with the image's in every format. An AMD package holds no
`libonnxruntime_providers_*` file; the check refuses one that does. The variants append
`+gpu-nvidia` or `+gpu-amd` to the version.
The DEBs all use the `oxidant` package identity and install the `oxidant` command;
installing a different variant replaces the existing one rather than installing both.
Finished GPU DEBs are checked for that embedded package identity, the requested target
architecture and the vendor suffix in their version, independently of the filename.
Linux GPU builds target NVIDIA on x64 and arm64, and AMD on x64; arm64 ROCm is skipped.
Pass `--package-types tar,deb,appimage`: Flatpak is excluded because these builds
require vendor libraries from the host. The launcher defaults to `cuda` or `migraphx`
and an explicit `KATAGLYPHIS_ORT_DEVICE` overrides it. The host must install a
compatible GPU driver and CUDA/cuDNN or ROCm/MIGraphX runtime, including its complete
transitive libraries and dynamic-loader configuration. These packages do not bundle
those vendor runtimes. Missing GPU support is an inference error, not a silent switch
to tract; ORT may execute individual unsupported operators on CPU.

The build job checks each package before its upload. No card answers there, so an AMD package must fail on
`KATAGLYPHIS_ORT_DEVICE=migraphx` with `ProviderUnavailable: MIGraphX failed to register`, naming the packaged module,
and `auto` must run on the CPU. The build uses the image's GTK 4 and installs no package in the container. The ROCm
image's 74.75 GB make a hosted runner's disk tight, even after the shared full cleanup.

To see where operators run on a GPU host, run the packaged command with `onnx-check --profile /tmp/oxidant-profile` and
the wanted `KATAGLYPHIS_ORT_DEVICE`. Then run
`python3 third_party/ANTfrastructure/shared/python/verify_ort_profile.py <generated-json> --device migraphx` from this
checkout (use `cuda` for NVIDIA). It proves that at least one model operator used that provider, not that every operator
did.

Linux bundles include the GTK4 library closure and `gtk4paintablesink` from the
image's actual plugin location, which can differ from GStreamer's pkg-config directory.
The existing bundled-element check requires that sink to load from the package itself.

Each format includes the exact project `LICENSE`; the shared staging helpers reject a
missing or empty source. This check does not prove coverage of every native dependency's
license.
The Linux tar, DEB, AppImage and Flatpak, the Windows bundle, MSIX, MSI and setup are read back by the shared
license verifier. Reading an MSI or a setup needs 7-Zip. The MSI's texts are found by their installed path. AppImage verification unpacks the image once on a matching native host;
cross-architecture verification fails rather than skipping the check.

Linux packaging also matches every bundled `libonnxruntime*.so*` against one
wheel, directly or after target-compatible stripping, and includes that wheel's
original `LICENSE` and `ThirdPartyNotices.txt` in each finished format. Set
`ORT_CHAIN_WHEEL_DIR` to override `/opt/onnxruntime-wheels` and `STRIP` to select
the target's strip tool. Missing, changed or ambiguous matches fail the build;
other native dependency obligations still require their own provenance checks.

Every format also carries `licenses/cargo/`: the original license files of every crate in
`kataglyphis_cli`'s normal dependency graph for that package's target, staged by
ANTfrastructure's `stage-cargo-licenses.py` with a `manifest.json` of names, versions,
sources and SHA-256s. A crate whose archive ships no license file, and every compound `AND`
expression, is resolved in `packaging/cargo-license-policy.json`: each entry names an
original text vendored under `packaging/licenses/cargo/<owner>-<repo>-<commit>/` (fetched
from the commit in the crate's `.cargo_vcs_info.json`) or a file inside the crate, with its
SHA-256 and source URL. Two crates publish no text, and the owner allowed a stand-in for each: `prefetch-index` gets
SPDX's MIT text, `fxhash` the Rust project's originals. A crate without a reviewed text fails the package step, so a
dependency bump that adds one needs a policy entry first; `scripts/linux/tests/test-cargo-license-policy.sh`
stages all four packaged targets and fails on a missing, changed or unreferenced text.
The same policy covers `kataglyphis_cxx_bridge`, whose graph BeschleunigerBallett links and
stages on its own packaged targets, riscv64 included, `kataglyphis_accel_bridge`, whose graph
AccelerANTgine will link on the same targets, and `kataglyphis_webgpu_renderer` for
`wasm32-unknown-unknown`, the WebGPU demo on BeschleunigerBallett's docs site; the test stages these roots too.
OmniAccelerANT's licence inventory reads this policy as well, so the test stages the app, ObservANT and the browser
modules on their targets. A new crate without a text fails here and not in OmniAccelerANT's next update.
Every Linux and Windows format reads back all files below `licenses/` and the model's `LICENSE`.
Linux also checks the model's `NOTICE`. A Windows payload that ships the
chain `onnxruntime.dll` also carries the matching wheel's `LICENSE` and
`ThirdPartyNotices.txt` (`Copy-OrtWheelLicenses`).

Every Linux and Windows format lists its native libraries in `THIRD-PARTY-NOTICES.txt` below `licenses/`, with their
texts beside it. `packaging/third-party/components.json` names each library by its `id` in the hub's
[license catalogue](../third_party/ANTfrastructure/docs/native-license-catalogue.md), which has the licenses.
On Linux the libraries of Ubuntu, GTK, GLib and glibc among them, are listed by their Debian package instead.
For a library under a GNU or Mozilla license the list names the source of exactly the shipped version.
The versions are those of the image (`/opt/scripts/core/versions.env`) and of the Windows DLL, because the pinned recipe
may already be ahead. An older version than the recipe's needs its address in the row's `shipped_sources`.
A library without a row, a package or that address fails the build: add its file name to the row of its library, or a new row.

The MSIX uses only `images/logo.png`. The shared MSIX stager rejects a missing,
malformed or fully transparent image instead of replacing it with another logo.
The MSI's installed `License.rtf` is generated from the current project `LICENSE`
by ANTfrastructure's CMake encoder; its existing installer flow is unchanged.

## Windows GPU portable candidates

After a Windows x64 CPU bundle has been built in the family image, create a separate
portable candidate. GPU candidates are x64 only; Windows ARM64 CPU packages
remain available. The destination must not already exist:

```powershell
pwsh -File scripts/windows/New-GpuCandidate.ps1 `
  -SourceBundle dist/windows-x64/bundle -Destination dist/windows-x64-gpu/bundle `
  -Provider cuda # or directml
```

The script requires the chain ORT, model and wheel notices; it checks ORT provenance,
copies the bundle, and matches the core and bridge to one wheel. CUDA additionally
stages and matches the CUDA provider from that wheel; DirectML requires DirectML.dll.
The source bundle is left unchanged. The GPU APIs in ANTfrastructure are required.

`windows-gpu-candidates.yml` builds one ZIP in each of the registry's x64 GPU images: CUDA for NVIDIA, DirectML for AMD.
It checks the pinned packaging APIs before it pulls an image, then the image's inputs and the finished ZIP. The rest is
[the way to a release](#from-a-candidate-to-a-release). The provenance and the terms of the image's DirectML DLL remain
to be checked; ANTfrastructure's `BACKLOG.md` has that entry.

Run `oxidant-cuda.cmd gui` or `oxidant-directml.cmd gui` from the matching candidate;
either launcher also accepts `onnx-check`. The launchers request their named GPU by
default; `KATAGLYPHIS_ORT_DEVICE=cpu` selects CPU inference. CUDA requires the matching
NVIDIA driver and CUDA/cuDNN runtimes on the host; DirectML requires a compatible
DirectX 12 device and drivers. There is no GPU installer for Windows, only the ZIP.

## MSIX

Needs the Windows SDK (`makeappx`, `signtool`), located by ANTfrastructure's
`Resolve-WindowsSdkToolPath`, which honours VsDevCmd's `WindowsSdkVerBinPath` /
`WindowsSDKVersion`, and PowerShell 7+ (`pwsh`): every script here carries
`#requires -Version 7.0` and will not start under 5.1. The pack is ANTfrastructure's
`Invoke-MsixPackage`; this repo supplies only the staging directory (the release exe,
the DLLs beside it, `resources/`) and the token map.

**The route is `Build-Windows.ps1`'s MSIX Packaging step.** It takes every value from
the `Msix` block of `scripts/windows/Build-Windows.config.psd1`, and an environment
variable overrides each one (`MSIX_PACKAGE_NAME`, `MSIX_DISPLAY_NAME`, …); `-SkipMsix`
turns it off. The package lands in `dist\windows-<x64|arm64>\msix\`.

```pwsh
pwsh -ExecutionPolicy Bypass -File .\scripts\windows\Build-Windows.ps1
```

Run it inside the family's Windows image, which holds `wix.exe`, GStreamer under `C:\runtime`
and the chain ORT under `$env:ONNX_ROOT`. Set `CC` and `CXX` to `clang-cl` first, as
`Invoke-WindowsLane.ps1` does for the lanes ([ci.md](ci.md)). `-TargetArch arm64` cross-builds;
`-SkipBuild`, `-SkipTests` and `-SkipMsi` skip their steps, and `-Clean` runs `cargo clean` first.

**The same step signs**, with the first `*.pfx` at the repository root (`*.pfx` is
gitignored) and `MSIX_PFX_PASSWORD`, then verifies the signature. With no `.pfx` it warns
and the package stays unsigned, which is what CI builds. ANTfrastructure's
`GenerateCertificateMSIX.ps1` makes a test certificate; its `-Publisher` must be the
manifest's publisher, `CN=Kataglyphis` (the `Msix` block's `Publisher`):

```pwsh
pwsh -File .\third_party\ANTfrastructure\windows\scripts\certificates\GenerateCertificateMSIX.ps1 `
  -Password '<TEST_CERT_PASSWORD>' -Publisher 'CN=Kataglyphis' -PfxPath .\Kataglyphis.OxidANT.testcert.pfx
$env:MSIX_PFX_PASSWORD = '<TEST_CERT_PASSWORD>'
pwsh -ExecutionPolicy Bypass -File .\scripts\windows\Build-Windows.ps1
```

An existing PFX works the same way; its subject must match the publisher too. The
package is `dist\windows-<arch>\msix\Kataglyphis.OxidANT_<VERSION>_<arch>.msix`, with
`Cargo.toml`'s `[workspace.package]` version padded to four parts (`3.0.0` becomes
`3.0.0.0`). ANTfrastructure's standalone `New-MsixPackage.ps1` cannot package this repo:
it fills `__PACKAGE_NAME__`-style tokens, while `packaging/msix/AppxManifest.template.xml`
carries the `__MSIX_*__` tokens that `Build-Windows.ps1` fills.

Installing a test-signed package needs its certificate trusted machine-wide first, in
`LocalMachine\Root` and `LocalMachine\TrustedPeople`, from an elevated PowerShell.
The steps and the errors they prevent (`0x800B0109`, `Access denied`, `Get-AppxLog`):
[ANTfrastructure's certificates README](https://github.com/Kataglyphis/ANTfrastructure/blob/develop/windows/scripts/certificates/README.md#trust-it-then-install-a-test-signed-package).
With this repo's names (repo-relative, so they hold in any checkout):

```pwsh
Add-AppxPackage -Path 'dist\windows-x64\msix\Kataglyphis.OxidANT_3.0.0.0_x64.msix'
```

Check, launch, update, remove:

```pwsh
Get-AppxPackage -Name Kataglyphis.OxidANT | Select-Object Name, PackageFullName, Status

$pkg = Get-AppxPackage -Name Kataglyphis.OxidANT
Start-Process "shell:AppsFolder\$($pkg.PackageFamilyName)!App"

# update: raise the version in Cargo.toml, rebuild and sign, then install it the same way
Add-AppxPackage -Path dist\windows-x64\msix\Kataglyphis.OxidANT_<NEW_VERSION>_x64.msix

Get-AppxPackage -Name Kataglyphis.OxidANT | Remove-AppxPackage
```

**The package identity changed on 2026-09-05** from `Kataglyphis.RustProjectTemplate`
to `Kataglyphis.OxidANT`. Windows treats the two as different applications, so it does
not upgrade an installation from before that date: uninstall it first.

## MSI

The **MSI Packaging** step of `Build-Windows.ps1` (off with `-SkipMsi`, or
`Msi.Enabled = $false` in `scripts/windows/Build-Windows.config.psd1`).

Output: `dist\windows-<x64|arm64>\packages\kataglyphis_cli-<VERSION>-<x64|arm64>.msi`

It installs the portable bundle's tree: the exe with every DLL of its closure beside it
(the chain ONNX Runtime and the VC++ runtime included), the GStreamer plugins in
`lib\gstreamer-1.0` and `resources\` with the model. Each file is a component of its own.
The WiX source is the family's
([its page](https://github.com/Kataglyphis/ANTfrastructure/blob/develop/docs/msi-packages.md)).
`Build-Windows.ps1` hands it OxidANT's names, icon and shortcut.

It replaces an installed older version and any other build of its own version, and a newer
version stops it. Both Windows lanes install the released MSI first and check that.

The shared icon helper wraps `images/logo.png` as an ICO for the Start-menu shortcut
and Add/Remove Programs. The ICO is generated for each build from the project source.
The CLI's Windows executable also embeds `images/logo.ico` through the hub's Rust build
helper; the icon test checks that this checked-in ICO matches `images/logo.png`.

Built with the WiX Toolset's `wix.exe build`, not `cargo-wix`: cargo-wix drives WiX
v3's `candle.exe`/`light.exe` even in its newest release (0.3.9), while the image ships
WiX as a single `wix.exe` (`WIX_VERSION` in ANTfrastructure's `versions.env`).

## NSIS setup

The **NSIS Setup** step of `Build-Windows.ps1` (off with `-SkipNsis`; the GPU candidates pass it).

Output: `dist\windows-<x64|arm64>\packages\kataglyphis_cli-<VERSION>-<x64|arm64>-setup.exe`

It installs the portable bundle as it is, per machine under `Program Files\OxidANT`, with an
all-users Start-menu shortcut that starts `gui`, as the MSI's and the MSIX's shortcuts do. The
hub's `Invoke-NsisPackage` builds it from its `setup.nsi`, with zlib and the makensis at
`NSIS_VERSION`
([NSIS setups](https://github.com/Kataglyphis/ANTfrastructure/blob/develop/docs/adopting-in-a-new-project.md#nsis-setups)).

- One setup per architecture, both on NSIS's x86 stub. The x64 setup stops on ARM64 and names
  the arm64 one; a silent refusal exits 2.
- An installed MSI of OxidANT stops it too: both take their `UpgradeCode` from `Build-Windows.config.psd1`.
- An upgrade runs the old uninstaller in place, found under the stable key `Kataglyphis.OxidANT`.
- The licence page is `LICENSE` plus the VC++ runtime's end-user notice, since the bundle carries
  that runtime. The bundle, the MSI and the MSIX ship both texts in `licenses\msvc-runtime\`, and
  the build reads each package back for the notice.
- A throwaway test certificate made for each build signs the setup and its uninstaller, so
  Windows names an unknown publisher until the real certificate exists. Its random password
  reaches makensis's signer only through the environment.
- The build reads the finished setup back with the licence and MSVC runtime gates.
  On x64, `Test-NsisSetup.ps1` also checks the upgrade, the shortcut and the uninstall key.
- Both lanes install the setup and the MSI on a runner without the image, start the CLI and
  uninstall them ([the check](https://github.com/Kataglyphis/ANTfrastructure/blob/develop/docs/windows-installed-package-check.md)).

The release publishes both setups beside the MSI and the MSIX.

## Linux: tar, deb, AppImage, flatpak

The lanes' *Create packages* step, inside the family Linux image (`--privileged`, which
flatpak-builder needs), after the release build:

```bash
bash scripts/linux/package-linux.sh --binary-path target/release/kataglyphis_cli \
  --version 3.0.0 --arch x64 --platform linux/amd64
```

It stages the bundle `oxidant/` (the CLI as `oxidant`, `lib/` with its closure and
`lib/gstreamer-1.0/`, `resources/models`), proves it (`elf-closure.sh --check`, the G6
census, `gstreamer-bundle.sh check`, and the bundle's own `--help`, `onnx-runtime` and
`media-check` in an emptied environment), then packs `dist/oxidant-<version>-linux_<arch>-<x64|arm64>.tar.gz`,
the `.deb` (`/opt/oxidant`, `/usr/bin/oxidant`), the AppImage and the flatpak
(`org.kataglyphis.oxidant`, with `--device=all` for the camera). The rules behind each
part: [§ The bin was renamed](#the-bin-was-renamed-not-the-lib--do-not-undo-it).
The `clean-host` job then installs, unpacks and starts them on a bare Ubuntu 26.04 runner.

## The bin was renamed, not the lib — do not undo it

**The pdb collision is fixed; do not bring it back by renaming the bin.** Cargo warned that the root **lib** and the CLI **bin**, both then named `kataglyphis_rustprojecttemplate`, wrote the same `kataglyphis_rustprojecttemplate.pdb` (from the lib's `cdylib` crate type, not the rlib), and that this *"may become a hard error in the future"* ([rust-lang/cargo#6313](https://github.com/rust-lang/cargo/issues/6313)). A bin named `oxidant` today would collide on `oxidant.pdb`.

The bin was renamed, not the lib, on purpose. The consumers name the lib (then the C++ Vulkan engine through Corrosion, today OmniAccelerANT's Cargokit and frb loader), so `[lib] name` decides DLL/LIB filenames another repository depends on. What moved with the bin: `Msix.Binary` and `Msi.OutputName` in `scripts/windows/Build-Windows.config.psd1`, `File Name=` in the MSI's own WiX source of that time, `BINARY_FILE` in the Linux lane (`reusable-linux.yml` today) and `BINARY` in the Windows one (then `rust_windows2025.yml`), the `-Binary` default in `Invoke-AppProfiles.ps1`, and `--bin` in `scripts/linux/run-person-detection.sh`. The Windows lanes set no `BINARY`; the exe name sits in their `artifact-name`, `host-command` and `run-command` (`windows-x64.yml`, `windows-arm64-cross.yml`).

**`[lib] name` changed once**, when the repository became OxidANT: `[package] name` and `[lib] name` are both `oxidant`, so the artefacts are `oxidant.dll` / `liboxidant.so` / `liboxidant.a`. That is the outside-this-repo break the paragraph above warns about, and it was safe only because every consumer moved in the same commit: OmniAccelerANT's Cargokit wiring, podspecs, `Get-WindowsBuildConfig.ps1` and the committed `frb_generated.dart` loader stem, plus BeschleunigerBallett's Corrosion import. Another rename means finding them again: [Consumers](crates.md#consumers).

**`BINARY` means different things per platform.** On **Windows** it is an optional environment override of `Msix.Binary`, the executable `Build-Windows.ps1` builds and packages (`kataglyphis_cli`). In the **Linux** workflow (`reusable-linux.yml`, which both Linux lanes call) it is `oxidant` and names every Linux package and the command each installs: `scripts/linux/package-linux.sh` puts `target/release/$BINARY_FILE` into the bundle `oxidant/` as `oxidant`, packs that directory as the tar, `/opt/oxidant/` behind `/usr/bin/oxidant` in the deb, the AppImage's payload, and `org.kataglyphis.oxidant`'s command in the flatpak. So `BINARY_FILE` is the cargo artefact, `BINARY` what a user invokes.

**The Linux packages carry their runtime closure**, by the hub's rules ([`linux-build-basics.md` § *Linux packages that run outside the image*](../third_party/ANTfrastructure/docs/linux-build-basics.md#linux-packages-that-run-outside-the-image)), since the CLI links GStreamer and loads ORT: the hub's `elf-closure.sh` puts the image's GStreamer, GLib, FFmpeg and GCC runtime into `lib/` with `$ORIGIN` RUNPATHs, the chain ORT goes in unpatched, `gstreamer-bundle.sh` copies the GUI pipeline's plugins into `lib/gstreamer-1.0/`, `bundle-loader.sh --beside` leaves the image's glibc for an older host, and the model sits in `resources/models`. Before packing, `elf-closure.sh --check`, the G6 census, `gstreamer-bundle.sh check` and the bundle's own `--help`, `onnx-runtime` and `media-check` must pass; the `clean-host` job then installs the `.deb`, unpacks the tarball and starts the AppImage on a bare runner. `kataglyphis_media::ensure_gst_initialized` sets the four GStreamer variables that keep a package to its own plugins, each only when unset.

Every Linux and Windows package carries the project's `LICENSE`, staged with ANTfrastructure's shared helpers; a missing or empty source is fatal.
One call per Windows format compares the project's `LICENSE`, the model's terms and the whole `licenses` folder with the finished package (`Assert-PayloadTexts`). An MSI's texts are found by installed path, since crate trees repeat the `LICENSE` basename. The AppImage verifier runs on the matching native architecture and checks every text.
The MSIX uses only `images/logo.png`; missing, malformed or transparent project logos fail the selected package step.
The MSI's installed RTF is generated from the repository `LICENSE` through ANTfrastructure's CMake encoder; retain the existing installer flow.
Linux packages verify every bundled ORT ELF against one wheel before shipping that wheel's original license and notices; retain the shared verifier and mutation workflow.
MSI packaging converts `images/logo.png` with the hub icon module and passes it to WiX for the shortcut and Add/Remove Programs.
The CLI's Windows PE resource uses the hub Rust build helper and `images/logo.ico`; the icon fixture rejects drift from `images/logo.png`.
Every package carries `licenses/cargo/` from the hub's `stage-cargo-licenses.py` for the CLI's target graph. A crate without a license file or with an `AND` expression needs an entry in `packaging/cargo-license-policy.json` naming an original upstream text under `packaging/licenses/cargo/`; never write or reconstruct a notice ([docs/packaging.md](packaging.md)).
