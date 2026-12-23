"""Regenerate plain API characterization pins, never independent accuracy values.

Run: python3 -I tools/oracle/gen_plain_api.py
The Rust test file also compiles as a read-only snapshot emitter. Only this generator
writes tests/data/plain_api.txt. No oracle fixture or library source is changed.
"""

import json
import os
import shutil
import subprocess
import tempfile
from pathlib import Path


def main() -> None:
    """Build the current library, emit its signatures/results and write the snapshot."""
    root = Path(__file__).resolve().parents[2]
    build = subprocess.check_output(
        args=[
            shutil.which("nice") or "/usr/bin/nice",
            "-n",
            "10",
            "cargo",
            "build",
            "--offline",
            "--locked",
            "-j",
            "2",
            "--lib",
            "--message-format=json",
        ],
        cwd=root,
        text=True,
    )
    artifacts = [json.loads(line) for line in build.splitlines()]
    libraries = [
        Path(name)
        for item in artifacts
        if item.get("reason") == "compiler-artifact"
        for name in item["filenames"]
        if name.endswith(".rlib")
    ]
    dependencies = sorted({str(path.parent) for path in libraries})
    library = next(path for path in libraries if path.name.startswith("libricemath_orbit"))
    metadata = json.loads(
        subprocess.check_output(
            args=[shutil.which("cargo") or "/usr/bin/cargo", "metadata", "--offline", "--locked", "--no-deps", "--format-version=1"],
            cwd=root,
            text=True,
        )
    )
    target = Path(metadata["target_directory"])
    with tempfile.TemporaryDirectory(prefix="plain-api-", dir=target) as work:
        binary = Path(work) / "snapshot"
        subprocess.run(
            args=[
                shutil.which("nice") or "/usr/bin/nice",
                "-n",
                "10",
                "rustc",
                "--edition=2024",
                str(root / "tests/plain_api_unchanged.rs"),
                "--extern",
                f"ricemath_orbit={library}",
                *[flag for directory in dependencies for flag in ("-L", f"dependency={directory}")],
                "-o",
                str(binary),
            ],
            cwd=root,
            env={**os.environ, "CARGO_MANIFEST_DIR": str(root)},
            check=True,
        )
        data = subprocess.check_output(args=[str(binary)], cwd=root)
    destination = root / "tests/data/plain_api.txt"
    destination.parent.mkdir(exist_ok=True)
    destination.write_bytes(data)


if __name__ == "__main__":
    main()
