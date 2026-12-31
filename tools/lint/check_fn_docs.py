"""Require Usage, Examples, See also, and (for Result) Errors on public functions.

Run from anywhere with python3 -I tools/lint/check_fn_docs.py. Only the standard
library is used. Restricted visibility and trait methods are outside this check:
it checks explicit `pub fn` items, including qualified and multiline signatures.
Rustdoc itself validates examples and links in the gate.
"""

from __future__ import annotations

import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
TOKEN = re.compile(
    r"(?P<docs>(?:^[ \t]*///(?!/)[^\n]*(?:\n|$))+)"
    r'|r(?P<hashes>#{0,255})".*?"(?P=hashes)'
    r'|"(?:\\.|[^"\\])*"'
    r"|'(?:\\.|[^'\\\n])'"
    r"|//[^\n]*|/\*",
    re.MULTILINE | re.DOTALL,
)
FUNCTION = re.compile(r"\bpub\s+(?:(?:const|async|unsafe|extern)\s+)*fn\s+(\w+)")
RESULT = re.compile(r"->\s*(?:\w+\s*::\s*)*Result\s*<")
REQUIRED = ("Usage", "Examples", "See also")


def blank(text: str) -> str:
    """Mask text without changing offsets or line numbers."""
    return re.sub(r"[^\n]", " ", text)


def lexical_source(text: str) -> tuple[str, list[tuple[int, str]]]:
    """Mask comments and literals; retain actual outer line documentation blocks."""
    parts: list[str] = []
    docs: list[tuple[int, str]] = []
    position = 0
    while match := TOKEN.search(text, position):
        start, end = match.span()
        if match.group() == "/*":
            depth = 1
            while depth and (delimiter := re.search(r"/\*|\*/", text[end:])):
                depth += 1 if delimiter.group() == "/*" else -1
                end += delimiter.end()
            if depth:
                end = len(text)
        if match.group("docs") is not None:
            docs.append((end, match.group()))
        parts.extend((text[position:start], blank(text[start:end])))
        position = end
    parts.append(text[position:])
    return "".join(parts), docs


def mask_attributes(source: str) -> str:
    """Ignore item attributes, including multiline attributes and nested brackets."""
    chars = list(source)
    for match in re.finditer(r"#!?\s*\[", source):
        depth = 1
        end = match.end()
        while depth and end < len(source):
            if source[end] == "[":
                depth += 1
            elif source[end] == "]":
                depth -= 1
            end += 1
        chars[match.start() : end] = blank(source[match.start() : end])
    return "".join(chars)


def headings(doc: str) -> set[str]:
    """Return level-one section headings outside Markdown fenced code blocks."""
    found: set[str] = set()
    fence = ""
    for line in doc.splitlines():
        content = line.lstrip()[3:].strip()
        if fence:
            if re.fullmatch(re.escape(fence[0]) + "{" + str(len(fence)) + r",}\s*", content):
                fence = ""
        elif marker := re.match(r"`{3,}|~{3,}", content):
            fence = marker.group()
        elif heading := re.fullmatch(r"#\s+(.+?)(?:\s+#+)?", content):
            found.add(heading[1])
    return found


def check_source(path: str, text: str) -> list[str]:
    """Return file:line diagnostics for missing sections in one Rust source."""
    source, docs = lexical_source(text)
    source = mask_attributes(source)
    faults: list[str] = []
    for function in FUNCTION.finditer(source):
        doc = ""
        for end, candidate in docs:
            if end <= function.start() and not source[end : function.start()].strip():
                doc += candidate
        required = (*REQUIRED, "Errors") if returns_result(source[function.end() :]) else REQUIRED
        present = headings(doc)
        missing = [section for section in required if section not in present]
        if missing:
            line = text.count("\n", 0, function.start()) + 1
            faults.append(f"{path}:{line}: {function[1]}: missing " + ", ".join(missing))
    return faults


def returns_result(signature: str) -> bool:
    """Inspect the return type after the parameter list, excluding callback types."""
    angles = 0
    parentheses = 0
    for position, char in enumerate(signature):
        if char == "<":
            angles += 1
        elif char == ">" and signature[position - 1] != "-":
            angles -= 1
        elif char == "(" and (parentheses or not angles):
            parentheses += 1
        elif char == ")" and parentheses:
            parentheses -= 1
            if not parentheses:
                return RESULT.match(signature[position + 1 :].lstrip()) is not None
    return False


def main() -> int:
    """Check every Rust file beneath the crate's src directory."""
    faults: list[str] = []
    for path in sorted((ROOT / "src").rglob("*.rs")):
        if "generated" in path.relative_to(ROOT / "src").parts:
            continue  # the number-forms tool writes these files and their documentation
        faults.extend(check_source(path.relative_to(ROOT).as_posix(), path.read_text("utf-8")))
    for fault in faults:
        print(fault)
    if faults:
        return 1
    print("public function rustdoc sections: ok")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
