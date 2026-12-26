"""Check the vendored ricemath-core copy against its SNAPSHOT file (standard library only).

Usage: check_core_snapshot.py [folder]   (default: vendor/generated/num-core)
       check_core_snapshot.py --self-test (works on copies below target/)
Each `file <sha256> <path>` line must match: no missing, extra, changed or linked file.
"""

import hashlib
import os
import pathlib
import shutil
import sys

DEFAULT = "vendor/generated/num-core"


def read_expected(snap: pathlib.Path) -> dict[str, str]:
    """Return {path: sha256} from the SNAPSHOT file."""
    expected = {}
    for line in snap.read_text(encoding="utf-8").splitlines():
        parts = line.split(" ", 2)
        if len(parts) == 3 and parts[0] == "file":
            expected[parts[2]] = parts[1]
    return expected


def walk(root: pathlib.Path) -> tuple[list[str], set[str]]:
    """Return (problems, seen): links found and the relative paths of plain files."""
    problems = []
    seen = set()
    for dirpath, dirnames, filenames in os.walk(root, followlinks=False):
        base = pathlib.Path(dirpath)
        problems += [
            f"{base / n}: is a link" for n in dirnames + filenames if (base / n).is_symlink()
        ]
        for name in filenames:
            full = base / name
            rel = full.relative_to(root).as_posix()
            if rel != "SNAPSHOT" and not full.is_symlink():
                seen.add(rel)
    return problems, seen


def compare(root: pathlib.Path, expected: dict[str, str], seen: set[str]) -> list[str]:
    """Return problems for extra, missing and changed files."""
    problems = [f"{rel}: extra file" for rel in sorted(seen - expected.keys())]
    for rel, digest in sorted(expected.items()):
        if rel not in seen:
            problems.append(f"{rel}: missing file")
        elif hashlib.sha256((root / rel).read_bytes()).hexdigest() != digest:
            problems.append(f"{rel}: changed file")
    return problems


def check(folder: str | pathlib.Path) -> list[str]:
    """Return a list of problems for the folder (empty when it matches)."""
    root = pathlib.Path(folder)
    snap = root / "SNAPSHOT"
    if not snap.is_file() or snap.is_symlink():
        return [f"{snap}: SNAPSHOT is missing"]
    problems, seen = walk(root)
    return problems + compare(root, read_expected(snap), seen)


def self_test() -> str | None:
    """Check that a clean copy passes and each kind of damage fails and names the file."""
    base = pathlib.Path("target/check_core_snapshot_selftest")
    if base.exists():
        shutil.rmtree(base)
    base.mkdir(parents=True)
    copy = base / "copy"
    shutil.copytree(DEFAULT, copy)
    if check(copy):
        return "clean copy fails"
    target = copy / "src" / "measured.rs"
    target.write_bytes(target.read_bytes() + b" ")
    if not any("src/measured.rs" in p and "changed" in p for p in check(copy)):
        return "changed byte not found"
    shutil.copy(DEFAULT + "/src/measured.rs", target)
    (copy / "extra.txt").write_text("x")
    if not any("extra.txt" in p for p in check(copy)):
        return "extra file not found"
    (copy / "extra.txt").unlink()
    (copy / "src" / "rules.rs").unlink()
    if not any("src/rules.rs" in p and "missing" in p for p in check(copy)):
        return "missing file not found"
    shutil.copy(DEFAULT + "/src/rules.rs", copy / "src" / "rules.rs")
    (copy / "link.rs").symlink_to("src/lib.rs")
    if not any("link.rs" in p for p in check(copy)):
        return "link not found"
    shutil.rmtree(base)
    return None


def main(argv: list[str]) -> int:
    """Run the check or the self-test; return the exit code."""
    if argv[1:] == ["--self-test"]:
        err = self_test()
        if err:
            print(f"check_core_snapshot self-test: {err}")
            return 1
        print("check_core_snapshot self-test: ok")
        return 0
    problems = check(argv[1] if len(argv) > 1 else DEFAULT)
    for p in problems:
        print(p)
    if problems:
        return 1
    print("core snapshot: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
