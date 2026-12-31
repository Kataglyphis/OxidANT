# suite-lane-only: the command python, which the Windows scripts call
"""Exercise Windows GPU image preflight with shared modules and synthetic wheels."""

from __future__ import annotations

import hashlib
import os
import re
import shutil
import struct
import subprocess
import tempfile
import unittest
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
HUB = Path(
    os.environ.get("ANTFRASTRUCTURE_DIR", ROOT / "third_party" / "ANTfrastructure")
)

# The chain's ONNX Runtime DLLs, and what the hub stages beside the DNNL provider.
CHAIN_ORT = (
    "onnxruntime.dll",
    "onnxruntime_providers_shared.dll",
    "DirectML.dll",
    "onnxruntime_providers_cuda.dll",
    "onnxruntime_providers_dnnl.dll",
)
ONEDNN = (
    "dnnl.dll",
    "licenses/third-party/onednn/LICENSE",
    "licenses/third-party/onednn/THIRD-PARTY-PROGRAMS",
)
# The chain's own copy of those texts, which the hub wants beside the provider.
CHAIN_ONEDNN_TEXTS = (
    "licenses/onednn/LICENSE",
    "licenses/onednn/THIRD-PARTY-PROGRAMS",
)
CRATE_TEXT = "licenses/crates/serde-1.0/LICENSE"

# The model files a finished archive must carry unchanged.
MODEL_FILES = (
    "resources/models/deim_dfine_n_coco.onnx",
    "resources/models/deim_dfine_n_coco.LICENSE",
    "resources/models/deim_dfine_n_coco.NOTICE",
)


def rewrite_archive(
    archive: Path, files: dict[str, bytes], name: str, *, drop: bool
) -> None:
    """Writes `files` back to `archive` with `name` dropped, or with its bytes changed."""
    with zipfile.ZipFile(archive, "w") as output:
        for entry, content in files.items():
            if entry == name and drop:
                continue
            output.writestr(entry, b"changed" if entry == name else content)


def plain_diagnostic(text: str) -> str:
    """Normalize PowerShell colour and wrapped diagnostic gutters."""
    text = re.sub(r"\x1b\[[0-9;]*m", "", text)
    text = re.sub(r"(?m)^\s*\|\s?", " ", text)
    return " ".join(text.split())


def pe(machine: int, marker: int = 0) -> bytes:
    data = bytearray(512)
    struct.pack_into("<I", data, 0x3C, 128)
    struct.pack_into("<IH", data, 128, 0x4550, machine)
    data[200] = marker
    return bytes(data)


class GpuPreflight(unittest.TestCase):
    def setUp(self) -> None:
        self.temp = tempfile.TemporaryDirectory(prefix="oxidant gpu fixture ")
        self.root = Path(self.temp.name)
        scripts = self.root / "scripts" / "windows"
        scripts.mkdir(parents=True)
        for name in (
            "Resolve-BuildModule.ps1",
            "Test-GpuCandidateInputs.ps1",
            "New-GpuCandidate.ps1",
            "Test-GpuCandidateArchive.ps1",
            "Get-ModelLockFile.ps1",
        ):
            shutil.copy2(ROOT / "scripts" / "windows" / name, scripts)
        self.hub = self.root / "third_party" / "ANTfrastructure"
        shutil.copytree(
            HUB / "windows" / "scripts" / "modules",
            self.hub / "windows" / "scripts" / "modules",
        )
        binary = self.hub / "linux" / "scripts" / "verify_package_binary.py"
        binary.parent.mkdir(parents=True)
        shutil.copy2(HUB / "linux" / "scripts" / binary.name, binary)
        shutil.copy2(HUB / "linux/scripts/verify_package_license.py", binary.parent)
        for relative in (
            "shared/python/verify_locked_files.py",
            "linux/scripts/lib/fetch-data-lock.py",
        ):
            target = self.hub / relative
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(HUB / relative, target)
        self.bin = self.root / "onnx" / "bin"
        self.bin.mkdir(parents=True)
        self.lib = self.root / "onnx" / "lib"
        self.lib.mkdir()
        for number, name in enumerate((*CHAIN_ORT, "dnnl.dll")):
            (self.bin / name).write_bytes(pe(0x8664, number))
        for name in CHAIN_ONEDNN_TEXTS:
            path = self.root / "onnx" / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text("oneDNN fixture text", encoding="utf-8")
        self.wheels = self.root / "wheels"
        self.wheels.mkdir()
        wheel_path = self.wheels / "onnxruntime_gpu-1.31.0-cp315-cp315-win_amd64.whl"
        with zipfile.ZipFile(wheel_path, "w") as wheel:
            for name in CHAIN_ORT:
                wheel.writestr(
                    f"onnxruntime/capi/{name}", (self.bin / name).read_bytes()
                )
            for name in ("LICENSE", "ThirdPartyNotices.txt"):
                wheel.writestr(f"onnxruntime/{name}", "fixture license")

    def tearDown(self) -> None:
        self.temp.cleanup()

    def run_preflight(
        self, image: bool = True, provider: str = "directml"
    ) -> subprocess.CompletedProcess[str]:
        env = os.environ | {
            "ONNX_ROOT": str(self.root / "onnx"),
            "PYTHON_WHEELS": str(self.wheels),
            "TEMP": str(self.root),
            "TMP": str(self.root),
        }
        command = [
            "pwsh",
            "-NoProfile",
            "-File",
            str(self.root / "scripts/windows/Test-GpuCandidateInputs.ps1"),
            "-Provider",
            provider,
        ]
        if image:
            command.append("-Image")
        return subprocess.run(
            command, env=env, text=True, capture_output=True, check=False
        )

    def test_matching_image_and_host_preflight(self) -> None:
        for provider in ("directml", "cuda"):
            for image in (False, True):
                result = self.run_preflight(image, provider)
                self.assertEqual(result.returncode, 0, result.stdout + result.stderr)

    def test_missing_verifier_fails_before_image_check(self) -> None:
        (self.hub / "linux/scripts/verify_package_binary.py").unlink()
        result = self.run_preflight(False)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("lacks the finished-package binary verifier", result.stderr)

    def test_older_runtime_proof_is_rejected(self) -> None:
        module = self.hub / "windows/scripts/modules/WindowsOrtGpu.Common.psm1"
        module.write_text(
            "function Assert-ChainOrtGpuRuntime { param($Provider, $OnnxRoot, $WheelDir) }\n"
            "Export-ModuleMember -Function Assert-ChainOrtGpuRuntime\n",
            encoding="utf-8",
        )
        result = self.run_preflight(False)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn(
            "lacks the GPU runtime proof of a bundle", plain_diagnostic(result.stderr)
        )

    def test_missing_package_check_fails_before_image_or_archive_checks(self) -> None:
        module = self.hub / "windows/scripts/modules/WindowsPackageBinary.Common.psm1"
        source = module.read_text(encoding="utf-8")
        self.assertIn("Assert-PackagePayload", source)
        module.write_text(
            source.replace("Assert-PackagePayload", "Assert-LegacyPayload"),
            encoding="utf-8",
        )
        result = self.run_preflight(False)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn(
            "lacks finished-package verification",
            plain_diagnostic(result.stderr),
        )
        bundle, archive = self.make_archive_fixture()
        (bundle / "resources/models/deim_dfine_n_coco.onnx").unlink()
        result = self.run_archive_check(bundle, archive)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn(
            "lacks finished-package verification",
            plain_diagnostic(result.stderr),
        )

    def test_wrong_provider_bytes_are_rejected(self) -> None:
        (self.bin / "onnxruntime_providers_shared.dll").write_bytes(pe(0x8664, 7))
        result = self.run_preflight()
        self.assertNotEqual(result.returncode, 0)
        self.assertIn(
            "differs from the matching wheel", plain_diagnostic(result.stderr)
        )

    def test_cuda_provider_must_match_the_same_wheel(self) -> None:
        (self.bin / "onnxruntime_providers_cuda.dll").write_bytes(pe(0x8664, 9))
        result = self.run_preflight(provider="cuda")
        self.assertNotEqual(result.returncode, 0)
        self.assertIn(
            "differs from the matching wheel", plain_diagnostic(result.stderr)
        )

    def test_directml_must_match_the_same_wheel(self) -> None:
        (self.bin / "DirectML.dll").write_bytes(pe(0x8664, 9))
        result = self.run_preflight(provider="directml")
        self.assertNotEqual(result.returncode, 0)
        self.assertIn(
            "differs from the matching wheel", plain_diagnostic(result.stderr)
        )

    def test_missing_cuda_provider_is_rejected(self) -> None:
        (self.bin / "onnxruntime_providers_cuda.dll").unlink()
        result = self.run_preflight(provider="cuda")
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("onnxruntime_providers_cuda.dll", result.stderr)

    def test_cuda_and_bridge_are_resolved_from_lib(self) -> None:
        for name in (
            "onnxruntime_providers_shared.dll",
            "onnxruntime_providers_cuda.dll",
        ):
            (self.bin / name).rename(self.lib / name)
        result = self.run_preflight(provider="cuda")
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)

    def test_bin_provider_takes_precedence_over_lib(self) -> None:
        (self.lib / "onnxruntime_providers_cuda.dll").write_bytes(pe(0x8664, 9))
        result = self.run_preflight(provider="cuda")
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        (self.bin / "onnxruntime_providers_cuda.dll").write_bytes(pe(0x8664, 7))
        result = self.run_preflight(provider="cuda")
        self.assertNotEqual(result.returncode, 0)

    def test_arm64_provider_is_rejected(self) -> None:
        (self.bin / "DirectML.dll").write_bytes(pe(0xAA64))
        result = self.run_preflight()
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("Windows GPU packages require x64", plain_diagnostic(result.stderr))

    def test_arm64_cuda_provider_is_rejected(self) -> None:
        (self.bin / "onnxruntime_providers_cuda.dll").write_bytes(pe(0xAA64))
        result = self.run_preflight(provider="cuda")
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("Windows GPU packages require x64", plain_diagnostic(result.stderr))

    def make_cuda_candidate_fixture(self) -> tuple[Path, Path]:
        """Skip the import census and the provenance scan, which need real binaries; the hub's staging runs."""
        module = self.hub / "windows/scripts/modules/WindowsOrtPayload.Common.psm1"
        content = module.read_text(encoding="utf-8")
        self.assertEqual(content.count("\nExport-ModuleMember "), 1)
        module.write_text(
            content.replace(
                "\nExport-ModuleMember ",
                "\nfunction Test-PayloadLoadsOrt { param($ExePath, $IncludeDirectory) return $true }\n"
                "function Assert-ChainOrtTree { param($Root) }\n"
                "Export-ModuleMember ",
            ),
            encoding="utf-8",
        )
        source = self.root / "source"
        source.mkdir()
        (source / "kataglyphis_cli.exe").write_bytes(pe(0x8664, 4))
        for name in (*CHAIN_ORT, "dnnl.dll"):
            if name != "onnxruntime_providers_cuda.dll":
                shutil.copy2(self.bin / name, source / name)
        for name in (
            "LICENSE",
            "resources/models/deim_dfine_n_coco.onnx",
            "resources/models/deim_dfine_n_coco.LICENSE",
            "resources/models/deim_dfine_n_coco.NOTICE",
            "licenses/onnxruntime/LICENSE",
            "licenses/onnxruntime/ThirdPartyNotices.txt",
            *ONEDNN[1:],
        ):
            path = source / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text("fixture license", encoding="utf-8")
        lock = self.root / "resources/models/models.lock"
        lock.parent.mkdir(parents=True, exist_ok=True)
        models = source / "resources/models"
        lock.write_text(
            "".join(
                f"{hashlib.sha256(path.read_bytes()).hexdigest()} {path.name} https://example.invalid/{path.name}\n"
                for path in sorted(models.iterdir())
            ),
            encoding="utf-8",
        )
        assets = self.root / "packaging/windows"
        assets.mkdir(parents=True)
        for name in (
            "oxidant-cuda.cmd",
            "CUDA-README.txt",
            "oxidant-directml.cmd",
            "DIRECTML-README.txt",
        ):
            shutil.copy2(ROOT / "packaging/windows" / name, assets)
        return source, self.root / "candidate"

    def run_cuda_candidate(
        self, source: Path, destination: Path, provider: str = "cuda"
    ) -> subprocess.CompletedProcess[str]:
        env = os.environ | {
            "ONNX_ROOT": str(self.root / "onnx"),
            "PYTHON_WHEELS": str(self.wheels),
            "TEMP": str(self.root),
            "TMP": str(self.root),
        }
        return subprocess.run(
            [
                "pwsh",
                "-NoProfile",
                "-File",
                str(self.root / "scripts/windows/New-GpuCandidate.ps1"),
                "-SourceBundle",
                str(source),
                "-Destination",
                str(destination),
                "-Provider",
                provider,
            ],
            env=env,
            text=True,
            capture_output=True,
            check=False,
        )

    def test_cuda_candidate_stages_provider_without_mutating_source(self) -> None:
        source, destination = self.make_cuda_candidate_fixture()
        (self.bin / "onnxruntime_providers_cuda.dll").rename(
            self.lib / "onnxruntime_providers_cuda.dll"
        )
        result = self.run_cuda_candidate(source, destination)
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertEqual(
            (destination / "onnxruntime_providers_cuda.dll").read_bytes(),
            (self.lib / "onnxruntime_providers_cuda.dll").read_bytes(),
        )
        self.assertFalse((source / "onnxruntime_providers_cuda.dll").exists())
        self.assertTrue((destination / "oxidant-cuda.cmd").is_file())

    def test_cuda_candidate_refuses_bad_provider_before_copy(self) -> None:
        source, destination = self.make_cuda_candidate_fixture()
        (self.bin / "onnxruntime_providers_cuda.dll").write_bytes(pe(0x8664, 9))
        result = self.run_cuda_candidate(source, destination)
        self.assertNotEqual(result.returncode, 0)
        self.assertFalse(destination.exists())

    def test_directml_candidate_rejects_changed_bundle_dll(self) -> None:
        source, destination = self.make_cuda_candidate_fixture()
        (source / "DirectML.dll").write_bytes(pe(0x8664, 9))
        result = self.run_cuda_candidate(source, destination, "directml")
        self.assertNotEqual(result.returncode, 0)
        self.assertIn(
            "has another DirectML.dll than the chain", plain_diagnostic(result.stderr)
        )

    def test_finished_candidate_passes_the_archive_check(self) -> None:
        source, destination = self.make_cuda_candidate_fixture()
        for provider in ("cuda", "directml"):
            with self.subTest(provider=provider):
                candidate = destination.with_name(f"candidate-{provider}")
                result = self.run_cuda_candidate(source, candidate, provider)
                self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
                archive = Path(
                    shutil.make_archive(str(candidate), "zip", root_dir=candidate)
                )
                result = self.run_archive_check(candidate, archive, provider)
                self.assertEqual(result.returncode, 0, result.stdout + result.stderr)

    def run_model_lock(self, *args: str) -> subprocess.CompletedProcess[str]:
        return subprocess.run(
            [
                "pwsh",
                "-NoProfile",
                "-File",
                str(self.root / "scripts/windows/Get-ModelLockFile.ps1"),
                *args,
            ],
            capture_output=True,
            text=True,
            check=False,
        )

    def test_the_lock_names_the_model_whatever_it_is_called(self) -> None:
        lock = self.root / "fixture.lock"
        sha = "0" * 64
        lock.write_text(
            f"# {sha} retired.onnx https://example.invalid/r\n"
            f"{sha}  renamed.onnx  https://example.invalid/m\n"
            f"{sha}  renamed.LICENSE  https://example.invalid/l\n",
            encoding="utf-8",
        )
        everything = self.run_model_lock("-Lock", str(lock))
        self.assertEqual(everything.stdout.split(), ["renamed.onnx", "renamed.LICENSE"])
        model = self.run_model_lock("-Lock", str(lock), "-Suffix", ".onnx")
        self.assertEqual(model.stdout.split(), ["renamed.onnx"])
        self.assertNotEqual(
            self.run_model_lock("-Lock", str(lock), "-Suffix", ".NOTICE").returncode, 0
        )
        with lock.open("a", encoding="utf-8") as output:
            output.write(f"{sha} second.onnx https://example.invalid/s\n")
        self.assertNotEqual(
            self.run_model_lock("-Lock", str(lock), "-Suffix", ".onnx").returncode, 0
        )
        self.assertNotEqual(
            self.run_model_lock("-Lock", str(self.root / "absent.lock")).returncode, 0
        )

    def test_candidate_rejects_missing_or_changed_locked_models(self) -> None:
        source, destination = self.make_cuda_candidate_fixture()
        for name in (
            "deim_dfine_n_coco.onnx",
            "deim_dfine_n_coco.LICENSE",
            "deim_dfine_n_coco.NOTICE",
        ):
            model = source / "resources/models" / name
            original = model.read_bytes()
            for mutation in ("missing", "changed"):
                with self.subTest(name=name, mutation=mutation):
                    if mutation == "missing":
                        model.unlink()
                    else:
                        model.write_bytes(b"changed")
                    result = self.run_cuda_candidate(source, destination)
                    self.assertNotEqual(result.returncode, 0)
                    self.assertFalse(destination.exists())
                    model.write_bytes(original)
        result = self.run_cuda_candidate(source, destination, "directml")
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)

    def test_candidate_fails_closed_when_lock_verification_inputs_are_missing(
        self,
    ) -> None:
        source, destination = self.make_cuda_candidate_fixture()
        for path in (
            self.root / "resources/models/models.lock",
            self.hub / "shared/python/verify_locked_files.py",
            self.hub / "linux/scripts/lib/fetch-data-lock.py",
        ):
            with self.subTest(path=path.name):
                saved = path.with_name(path.name + ".saved")
                path.rename(saved)
                try:
                    result = self.run_cuda_candidate(source, destination)
                    self.assertNotEqual(result.returncode, 0)
                    self.assertFalse(destination.exists())
                finally:
                    saved.rename(path)

    def make_archive_fixture(self, provider: str = "cuda") -> tuple[Path, Path]:
        bundle = self.root / "bundle"
        bundle.mkdir()
        files = {
            "kataglyphis_cli.exe": b"application",
            "LICENSE": b"project license",
            "resources/models/deim_dfine_n_coco.onnx": b"model",
            "resources/models/deim_dfine_n_coco.LICENSE": b"model license",
            "resources/models/deim_dfine_n_coco.NOTICE": b"model notice",
            f"oxidant-{provider}.cmd": b"launcher",
            f"{provider.upper()}-README.txt": b"readme",
            "licenses/onnxruntime/LICENSE": b"fixture license",
            "licenses/onnxruntime/ThirdPartyNotices.txt": b"fixture license",
            CRATE_TEXT: b"crate license",
            **dict.fromkeys(ONEDNN[1:], b"oneDNN fixture text"),
        }
        for name in (*CHAIN_ORT, "dnnl.dll"):
            if provider == "cuda" or name != "onnxruntime_providers_cuda.dll":
                files[name] = (self.bin / name).read_bytes()
        for name, content in files.items():
            path = bundle / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(content)
        lock = self.root / "resources/models/models.lock"
        lock.parent.mkdir(parents=True, exist_ok=True)
        models = bundle / "resources/models"
        lock.write_text(
            "".join(
                f"{hashlib.sha256(path.read_bytes()).hexdigest()} {path.name} https://example.invalid/{path.name}\n"
                for path in sorted(models.iterdir())
            ),
            encoding="utf-8",
        )
        archive = self.root / "candidate.zip"
        with zipfile.ZipFile(archive, "w") as output:
            for name, content in files.items():
                output.writestr(name, content)
        return bundle, archive

    def run_archive_check(
        self, bundle: Path, archive: Path, provider: str = "cuda"
    ) -> subprocess.CompletedProcess[str]:
        return subprocess.run(
            [
                "pwsh",
                "-NoProfile",
                "-File",
                str(self.root / "scripts/windows/Test-GpuCandidateArchive.ps1"),
                "-Bundle",
                str(bundle),
                "-Archive",
                str(archive),
                "-Provider",
                provider,
            ],
            env=os.environ
            | {
                "ONNX_ROOT": str(self.root / "onnx"),
                "PYTHON_WHEELS": str(self.wheels),
                "TEMP": str(self.root),
                "TMP": str(self.root),
            },
            text=True,
            capture_output=True,
            check=False,
        )

    def test_finished_cuda_archive_matches_proven_bundle(self) -> None:
        bundle, archive = self.make_archive_fixture()
        result = self.run_archive_check(bundle, archive)
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)

    def test_bundle_and_archive_with_same_wrong_runtime_fail_wheel_proof(self) -> None:
        bundle, archive = self.make_archive_fixture()
        with zipfile.ZipFile(archive) as original:
            files = {name: original.read(name) for name in original.namelist()}
        for name in (
            *CHAIN_ORT,
            "licenses/onnxruntime/LICENSE",
            "licenses/onnxruntime/ThirdPartyNotices.txt",
        ):
            with self.subTest(name=name):
                original = (bundle / name).read_bytes()
                (bundle / name).write_bytes(b"mutated runtime payload")
                with zipfile.ZipFile(archive, "w") as output:
                    for entry, content in files.items():
                        output.writestr(
                            entry,
                            b"mutated runtime payload" if entry == name else content,
                        )
                try:
                    result = self.run_archive_check(bundle, archive)
                    self.assertNotEqual(
                        result.returncode, 0, result.stdout + result.stderr
                    )
                finally:
                    (bundle / name).write_bytes(original)

    def test_directml_archive_rechecks_matching_wheel(self) -> None:
        bundle, archive = self.make_archive_fixture("directml")
        result = self.run_archive_check(bundle, archive, "directml")
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        with zipfile.ZipFile(archive) as original:
            files = {name: original.read(name) for name in original.namelist()}
        (bundle / "DirectML.dll").write_bytes(b"changed DirectML")
        with zipfile.ZipFile(archive, "w") as output:
            for name, content in files.items():
                output.writestr(
                    name, b"changed DirectML" if name == "DirectML.dll" else content
                )
        result = self.run_archive_check(bundle, archive, "directml")
        self.assertNotEqual(result.returncode, 0, result.stdout + result.stderr)

    def test_archive_without_the_dnnl_library_or_any_text_is_rejected(self) -> None:
        bundle, archive = self.make_archive_fixture()
        with zipfile.ZipFile(archive) as original:
            files = {name: original.read(name) for name in original.namelist()}
        for name in (*ONEDNN, CRATE_TEXT):
            with self.subTest(name=name):
                rewrite_archive(archive, files, name, drop=True)
                result = self.run_archive_check(bundle, archive)
                self.assertNotEqual(result.returncode, 0, result.stdout + result.stderr)

    def test_extra_or_nested_ort_family_files_are_rejected(self) -> None:
        bundle, archive = self.make_archive_fixture()
        with zipfile.ZipFile(archive) as original:
            files = {name: original.read(name) for name in original.namelist()}
        for name in (
            "onnxruntime_genai.dll",
            "lib/onnxruntime.dll",
            "lib\\onnxruntime.dll",
        ):
            for location in ("bundle-and-archive", "archive-only", "bundle-only"):
                with self.subTest(name=name, location=location):
                    unexpected = bundle / name.replace("\\", "/")
                    unexpected.parent.mkdir(parents=True, exist_ok=True)
                    if location != "archive-only":
                        unexpected.write_bytes(b"unproven")
                    with zipfile.ZipFile(archive, "w") as output:
                        for entry, content in files.items():
                            output.writestr(entry, content)
                        if location != "bundle-only":
                            output.writestr(name, b"unproven")
                    try:
                        result = self.run_archive_check(bundle, archive)
                        self.assertNotEqual(
                            result.returncode, 0, result.stdout + result.stderr
                        )
                    finally:
                        unexpected.unlink(missing_ok=True)

    def test_extra_provider_in_finished_archive_is_rejected(self) -> None:
        bundle, archive = self.make_archive_fixture()
        with zipfile.ZipFile(archive, "a") as output:
            output.writestr("onnxruntime_providers_other.dll", b"extra provider")
        result = self.run_archive_check(bundle, archive)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("unexpected or duplicate ORT family archive file", result.stderr)

    def test_changed_provider_in_finished_archive_is_rejected(self) -> None:
        bundle, archive = self.make_archive_fixture()
        (bundle / "onnxruntime_providers_cuda.dll").write_bytes(b"changed source")
        result = self.run_archive_check(bundle, archive)
        self.assertNotEqual(result.returncode, 0)

    def test_finished_archive_rejects_missing_or_changed_model_files(self) -> None:
        bundle, archive = self.make_archive_fixture()
        with zipfile.ZipFile(archive) as original:
            files = {name: original.read(name) for name in original.namelist()}
        for name in MODEL_FILES:
            for mutation in ("missing", "changed"):
                with self.subTest(name=name, mutation=mutation):
                    rewrite_archive(archive, files, name, drop=mutation == "missing")
                    result = self.run_archive_check(bundle, archive)
                    self.assertNotEqual(
                        result.returncode, 0, result.stdout + result.stderr
                    )

    def test_bundle_and_archive_with_same_wrong_model_fail_the_lock(self) -> None:
        bundle, archive = self.make_archive_fixture()
        with zipfile.ZipFile(archive) as original:
            files = {name: original.read(name) for name in original.namelist()}
        for name in MODEL_FILES:
            with self.subTest(name=name):
                path = bundle / name
                path.write_bytes(b"changed in both")
                with zipfile.ZipFile(archive, "w") as output:
                    for entry, content in files.items():
                        output.writestr(
                            entry, b"changed in both" if entry == name else content
                        )
                result = self.run_archive_check(bundle, archive)
                self.assertNotEqual(result.returncode, 0, result.stdout + result.stderr)
                self.assertIn("do not match models.lock", result.stderr)
                path.write_bytes(files[name])

    def test_provider_missing_from_bundle_is_rejected(self) -> None:
        bundle, archive = self.make_archive_fixture()
        (bundle / "onnxruntime_providers_cuda.dll").unlink()
        result = self.run_archive_check(bundle, archive)
        self.assertNotEqual(result.returncode, 0)


if __name__ == "__main__":
    unittest.main()
