"""Check that user-facing pages do not say a package is absent from a registry."""

import re
import sys
from pathlib import Path

PATTERN = re.compile(
    r"\b(?:not on|not yet on|not in)\b[^.\n]*\b(?:nuget|maven central|npm|cpan|pypi|crates\.io)\b",
    re.IGNORECASE,
)

USER_ROOTS = (
    "README.md",
    "docs",
    "csharp",
    "vb",
    "java",
    "kotlin",
    "perl",
    "wasm",
    "python",
    "excel",
    "go",
    "r",
    "php",
    "swift",
    "fortran",
    "cobol",
    "ada",
    "matlab",
    "capi",
    "excel-xll",
)


def iter_pages(root: Path) -> list[Path]:
    """Yield user-facing markdown files under ``root``."""
    pages: list[Path] = []
    for entry in USER_ROOTS:
        target = root / entry
        if not target.exists():
            continue
        if target.is_file():
            pages.append(target)
        else:
            for path in sorted(target.rglob("*.md")):
                if "worker-notes" in path.parts:
                    continue
                pages.append(path)
    return pages


def check_root(root: Path) -> list[str]:
    """Return formatted errors for pages under ``root`` that mention absent registries."""
    errors: list[str] = []
    for page in iter_pages(root):
        text = page.read_text(encoding="utf-8", errors="replace")
        for lineno, line in enumerate(text.splitlines(), start=1):
            stripped = line.lstrip()
            if stripped.startswith("|"):
                continue
            if PATTERN.search(line):
                rel = page.relative_to(root)
                errors.append(f"{rel}:{lineno}: {stripped}")
    return errors


def main(argv: list[str]) -> int:
    """CLI entry point."""
    root = Path(argv[1]) if len(argv) > 1 else Path.cwd()
    errors = check_root(root)
    if errors:
        for err in errors:
            print(f"install-texts: {err}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
