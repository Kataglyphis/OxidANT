#!/usr/bin/env python3
"""Check CPU/GPU detector parity for the extracted Windows ZIP of the CLI; the check is the hub's."""

from __future__ import annotations

import importlib
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO / "third_party/ANTfrastructure/shared/python"))

# ty resolves no import through the path above, so a static import fails the strict Python lane.
shared = importlib.import_module("check_detector_parity")


def detector_command(executable: Path, photo: Path, output: Path, repeat: Path, profile: Path) -> list[str]:
    """The packaged CLI as the candidate launcher starts it."""
    paths = {"--image": photo, "--output": output, "--profile": profile, "--repeat-output": repeat}
    return [str(executable), "onnx-detect", *(str(word) for pair in paths.items() for word in pair)]


PRODUCT = shared.Product(name="oxidant", executable="kataglyphis_cli.exe", command=detector_command)

if __name__ == "__main__":
    raise SystemExit(shared.main(PRODUCT, REPO))
