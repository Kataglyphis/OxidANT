#!/usr/bin/env python3
"""The CLI's part of the hub's Windows parity check: its command line, its ZIP, the photo and the lock."""

import importlib.util
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
spec = importlib.util.spec_from_file_location(
    "parity", ROOT / "scripts/windows/check_gpu_detector_parity.py"
)
if spec is None or spec.loader is None:
    raise ImportError("cannot load check_gpu_detector_parity.py")
parity = importlib.util.module_from_spec(spec)
spec.loader.exec_module(parity)


class ParityTest(unittest.TestCase):
    def test_the_packaged_cli_runs_on_the_photo_and_the_model_lock(self) -> None:
        launched, checked = [], []
        with tempfile.TemporaryDirectory() as temp:
            # The check resolves the stage, which expands an 8.3 TEMP such as RUNNER~1.
            base = Path(temp).resolve()
            stage = base / "stage"
            stage.mkdir()
            cli = stage / "kataglyphis_cli.exe"
            for path in (cli, stage / "onnxruntime.dll"):
                path.touch()

            def run(command: list[str], *, cwd: Path | None = None, env: dict[str, str] | None = None) -> None:
                if command[0] != str(cli):
                    checked.append([Path(command[2]).name, *command[3:]])
                    return
                options = {name: Path(value) for name, value in zip(command[2::2], command[3::2], strict=True)}
                launched.append([command[1], *(f"{name} {path.name}" for name, path in options.items())])
                self.assertEqual(options["--image"], ROOT / "crates/inference/tests/fixtures/two_cats.jpg")
                profile = options["--profile"]
                for written in (options["--output"], options["--repeat-output"], profile.with_name(f"{profile.name}_0.json")):
                    written.touch()

            parity.shared.check_package(parity.PRODUCT, stage, "cuda", "0", ROOT, base, run)
        self.assertEqual(launched, [
            ["onnx-detect", "--image two_cats.jpg", f"--output {label}.json", f"--profile {label}-profile",
             f"--repeat-output {label}-repeat.json"]
            for label in ("cpu", "gpu1", "gpu2")
        ])
        self.assertEqual(checked[0][0], "verify_locked_files.py")
        self.assertEqual(checked[0][-2:], ["--lock", str(ROOT / "resources/models/models.lock")])


if __name__ == "__main__":
    unittest.main()
