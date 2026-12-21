# Windows: build and test in the Stevedore container

The workspace builds and tests inside the [Kataglyphis ANTfrastructure](https://github.com/Kataglyphis/ANTfrastructure)
Windows developer image, with [Stevedore](https://github.com/slonopotamus/stevedore)'s
`docker.exe`.

**No image reference is written in this repository**, this file and other prose included. The
driver's `-Image` defaults to empty and is filled in by the hub's `Get-CiImageReference -Windows`,
which composes `IMAGE_REGISTRY_PREFIX` + `CI_IMAGE_WINDOWS_TAG` from the submodule's
`third_party/ANTfrastructure/linux/scripts/01-core/versions.env`, so a tag bump arrives here with no edit; pass `-Image` for a
one-off. `verify_ci_image_refs.py` check D fails a build on a copy in any tracked `*.sh`, `*.ps1`,
`*.psm1` or workflow YAML. The current value:
`pwsh -c "Import-Module third_party/ANTfrastructure/windows/scripts/modules/WindowsContainerImage.Common.psm1; Get-CiImageReference -Windows"`.

## The driver

`scripts\windows\container\Invoke-StevedoreBuild.ps1` hands its spec to the hub's
`Invoke-RepoContainerBuild.ps1`, which **streams this repository into a reused container**
(`kata-rust-build`, workspace `C:\ws`), `third_party/` included, and the artifacts back out;
nothing is bind-mounted. The in-container scripts (`Build-RustAll.ps1`, `Test-RustAll.ps1`)
import ANTfrastructure modules through `Resolve-BuildModule.ps1` like every other script here.
It builds all three profiles (`dev`/debug, `profile` = release + debuginfo,
`release` = fat LTO) and optionally runs the debug test suite:

The driver passes its root-only Rust output exclusions to the shared runner.
The runner selects the top-level entries without a recursive tar pattern and
fails before starting Docker if nothing remains to stream.
It selects again for the test phase; the build returns only excluded `target`,
`logs`, `debug`, `profile` and `release` roots.

```pwsh
# build debug + profile + release in the container
pwsh -ExecutionPolicy Bypass -File .\scripts\windows\container\Invoke-StevedoreBuild.ps1

# build AND run cargo test --workspace (unit + integration + proptest fuzz + doc)
pwsh -ExecutionPolicy Bypass -File .\scripts\windows\container\Invoke-StevedoreBuild.ps1 -Test

# print the in-container commands, start nothing
pwsh -ExecutionPolicy Bypass -File .\scripts\windows\container\Invoke-StevedoreBuild.ps1 -Test -WhatIf
```

`-TestOnly` skips the build. Both phases compile C and C++ with the image's clang-cl (`CC`,
`CXX`), as the CI lanes do. The test run fetches the model (`Get-Models.ps1`) and sets
`KATAGLYPHIS_REQUIRE_MODEL=1`, so the real-model tests cannot pass by skipping. It leaves out
the WebGPU renderer, whose tests cannot start in Server Core: [testing.md § On Windows the renderer's tests run outside the container](testing.md#on-windows-the-renderers-tests-run-outside-the-container).
The container keeps cargo's target (`C:\ct`) and home (`C:\ch`), so a second run is
incremental; `-FreshContainer` discards it. Without a bind mount, a host whose Dev Drive
filters were never allowed builds as well (the old driver needed `-StageSources` there).

## What it leaves behind

Artifacts land in `target\container\{debug,profile,release}`, mirrored to the
(gitignored) repo-root `debug\`, `profile\`, `release\` folders; each holds the CLI and
ObservANT exes, the `oxidant` and renderer cdylibs (`.dll` + import lib), the `oxidant`
and `kataglyphis_cxx_bridge` staticlibs (`.lib`) and their pdbs. The run fails when an exe built
in the container is missing on the host. The in-container logs come back as
`logs\in-container-build.log` and `logs\in-container-test.log`, a failed run's too.
Last verified run (2026-10-21, rustc 1.99.0, clang-cl, a new container): debug 3m36s, profile
14m11s, release 11m01s, then 382 tests, the real-model ones included. On 2026-10-19 a second
build-only run in the kept container took 12 s. The binaries run on the host:

```pwsh
.\release\kataglyphis_cli.exe stats --path .\README.md
```

The driver does not run the CI lane. To reproduce a lane, start a container of the image and
run `scripts/windows/Invoke-WindowsLane.ps1` in it by hand; no local driver does that yet
([ci.md](ci.md)).

## The rules, and the host side

The requested arm64 lane runs `Stage-CrossTests.ps1` to collect its Cargo test binaries.
It resets the test destination through ANTfrastructure's `Initialize-BuildDirectory -Empty`
before copying files. `scripts/windows/tests/StageDirectoryReuse.Tests.ps1` runs in lint gates
and checks both stale-file cleanup and failed directory creation through the shared
`WindowsStageDirectory.Fixture.psm1`; keep both checks armed. This repo supplies its Cargo stage script and reset
callback; ANTfrastructure owns the common AST and filesystem checks.
The same staging script copies `shaders/forward` into the artifact because the renderer's
native shader-constant tests read `forward_lighting.slang` relative to the embedded `CARGO_MANIFEST_DIR`.
`CrossTestSources.Tests.ps1` executes that source-copy loop against a small fixture and proves
the shader is absent when its path is removed from the loop. It does not build Cargo tests.
The suite uses ANTfrastructure's `Get-TestSourceCopyLoopText` and
`Invoke-TestSourceCopyLoop` for parsed selection and execution; the shader list and
assertions stay here, with the removed-shader case. `Build-Windows.ps1` uses the hub's `Get-BuildWorkspaceConfig`
for config-file and workspace-root selection, then validates the path locally.
Both Windows build workflows request direct submodules, so their checkouts do not
descend through ANTfrastructure's cyclic documentation subtree.

The container rules this driver follows (the tar-pipe, cargo's trees outside the workspace,
the delivery check):
[§ Inside the Stevedore Windows container](#inside-the-stevedore-windows-container).
**ANTfrastructure is the authority on the host side.** Read it before changing the driver, and
never copy its commands back here: the last copied `fsutil devdrv` line was malformed through
several edits.
[Setting up a Windows host for Stevedore](https://github.com/Kataglyphis/ANTfrastructure/blob/develop/docs/windows-host-setup.md)
(services, `docker-users`, CNI nat conf),
[Windows container internals](https://github.com/Kataglyphis/ANTfrastructure/blob/develop/docs/windows-builds.md)
(wcifs/bindFlt, why bind-mount writes fail while reads succeed, what `--isolation process` does
to the CPU count, the wcifs teardown lock, hcsshim client-pipe drops, the layer-commit bug, and
why Stevedore's `docker.exe` rather than nerdctl),
[Dev Drive filter setup and bind mount vs tar-pipe](https://github.com/Kataglyphis/ANTfrastructure/blob/develop/docs/windows-container-build-performance.md),
[Linux containers on Windows](https://github.com/Kataglyphis/ANTfrastructure/blob/develop/docs/linux-containers-on-windows.md)
and [wiring a new project to all of it](https://github.com/Kataglyphis/ANTfrastructure/blob/develop/docs/adopting-in-a-new-project.md).
The rest: [AGENTS.md § 2](../AGENTS.md#2-what-antfrastructure-owns--links-only).

## Inside the Stevedore Windows container

Because cargo is what makes it bite:

- **The sources go in, and the artifacts come out, by tar-pipe** (since 2026-10-19).
  `Invoke-StevedoreBuild.ps1` is a spec for the hub's `Invoke-RepoContainerBuild.ps1`: it
  passes root-only exclusions to the shared selector, never a private file enumeration;
  streams the tree into `C:\ws` of a reused, named container (`kata-rust-build`), without
  `.git`, `target`, `dist`, `logs` and the root mirrors, and streams
  `target\container\<profile>` and `logs` back. Nothing is bind-mounted, so a host's Dev
  Drive filters do not matter and the old `-StageSources` and `C:\ws-mnt` are gone.
- **cargo's trees stay outside the workspace**: `CARGO_TARGET_DIR=C:\ct`,
  `CARGO_HOME=C:\ch`. The runner prunes `C:\ws` before each run and the container keeps
  both, so the next run builds incrementally; `-FreshContainer` starts from nothing.
- sccache caches the compiles. The build and test scripts put sccache in front of the
  compilers. They wait for the uploads before the container command ends.
- **Container plumbing comes from the hub, never inline**: the runner resolves docker and
  the image, sets the isolation and memory, and with `-VerifyDirs` runs
  `Test-BuildArtifactsDelivered`, which fails when an exe built in the container did not
  reach the host (a green build is not proof of delivery). The in-container logs land in
  the workspace's `logs\` and come back on a failed run too. `-WhatIf` prints the
  in-container commands and starts nothing.
- **Everything here is `pwsh` (PowerShell 7+).** Every script under `scripts/windows/`
  carries `#requires -Version 7.0`, so a surviving "Windows PowerShell 5.1" comment is
  wrong: those scripts would not start under it. Keep `$ErrorActionPreference` at
  `Continue` in the in-container scripts and check `$LASTEXITCODE` manually anyway.
- **Still not adopted:** `Test-ContainerBindMount`, which the runner calls only under its
  `-UseBindMount`; the tar-pipe needs no probe.
