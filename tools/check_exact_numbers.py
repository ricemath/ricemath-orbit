# Exact numbers use integer fractions; cited: sources, exact-ok: limits, begin/end: tables.
"""Check decimal Rust literals without rounding their values to binary floats."""

from __future__ import annotations

import argparse
import re
from collections import defaultdict
from fractions import Fraction
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Iterator

ROOT = Path(__file__).resolve().parent.parent
TOKEN = re.compile(
    r"(?P<comment>//[^\n]*)|(?P<block>/\*)"
    r'|(?P<raw>(?:br|cr|r)(?P<hashes>\#*)"[\s\S]*?"(?P=hashes))'
    r'|(?P<string>(?:b|c)?"(?:\\[\s\S]|[^"\\])*")'
    r"|(?P<char>b?'(?:\\(?:u\{[0-9a-fA-F_]+\}|x[0-9a-fA-F]{2}|.)|[^'\\\n])')"
    r"|(?P<base>0(?:x[0-9a-fA-F_]+|o[0-7_]+|b[01_]+)(?:[iu][0-9]+)?)"
    r"|(?P<number>[0-9][0-9_]*(?:\.(?:[0-9][0-9_]*|(?![.\w])))?"
    r"(?:[eE][+-]?[0-9][0-9_]*)?(?:f(?:32|64)|[iu](?:size|8|16|32|64|128))?)"
    r"|(?P<ident>[a-zA-Z_][a-zA-Z_0-9]*|'[a-zA-Z_][a-zA-Z_0-9]*)"
    r"|(?P<space>\s+)|(?P<punct>\.\.(?:=)?|.)"
)
MARK = re.compile(r"^(cited|exact-ok)(-begin|-end)?\s*(:.*)?$")


def block_end(text: str, start: int) -> int:
    """Find the end of a Rust block comment, including nested comments."""
    depth = 1
    pos = start + 2
    while pos < len(text) and depth:
        if text.startswith("/*", pos):
            depth += 1
            pos += 2
        elif text.startswith("*/", pos):
            depth -= 1
            pos += 2
        else:
            pos += 1
    return pos


def tokens(text: str) -> Iterator[tuple[str, str, int]]:
    """Yield tokens and their original line numbers, ignoring nested comment bodies."""
    pos, line = 0, 1
    lines = text.splitlines()
    while pos < len(text):
        match = TOKEN.match(text, pos)
        assert match is not None
        kind = match.lastgroup or "punct"
        end = block_end(text, pos) if kind == "block" else match.end()
        value = text[pos:end]
        if kind == "punct" and value == "#" and lines[line - 1].strip() == "#[cfg(test)]":
            return
        yield kind, value, line
        line += value.count("\n")
        pos = end


def decimal_value(literal: str) -> Fraction | None:
    """Return the exact decimal value of a float literal, or None for an integer token."""
    if re.fullmatch(r"[0-9][0-9_]*(?:[iu](?:size|8|16|32|64|128))?", literal):
        return None
    value = literal.replace("_", "")
    suffix = re.search(r"f(?:32|64)$", value)
    if suffix:
        value = value[: suffix.start()]
    elif not any(char in value for char in ".eE"):
        return None
    return Fraction(value)


def is_exact(literal: str) -> bool:
    """Test whether a decimal value has an integer or power-of-two denominator."""
    value = decimal_value(literal)
    return value is None or value.denominator & (value.denominator - 1) == 0


def line_mark(comment: str, where: str) -> tuple[str, str, list[str]]:
    """Parse a leading line-comment mark and reject an empty reason or source."""
    match = MARK.fullmatch(comment[2:].strip())
    if not match:
        return "", "", []
    name, action, reason = match.groups()
    if action != "-end" and (reason is None or not reason[1:].strip()):
        return "", "", [f"{where}: {name}{action or ''}: needs text after the colon"]
    return name, action or "", []


def source_lines(text: str) -> tuple[dict[int, list[str]], dict[int, str]]:
    """Collect code literals and real line comments, excluding tuple indices."""
    numbers: dict[int, list[str]] = defaultdict(list)
    comments: dict[int, str] = {}
    previous = ""
    for kind, value, line in tokens(text):
        if kind == "comment":
            comments[line] = value
        elif kind == "number" and previous != ".":
            numbers[line].append(value)
        if kind not in {"comment", "block", "space"}:
            previous = value
    return numbers, comments


def check_text(text: str, name: str) -> list[str]:
    """Return all exact-number and empty-mark diagnostics for Rust source text."""
    numbers, comments = source_lines(text)
    active: set[str] = set()
    errors: list[str] = []
    for line in sorted(numbers.keys() | comments.keys()):
        mark, action, faults = line_mark(comments.get(line, ""), f"{name}:{line}")
        errors.extend(faults)
        if action == "-begin":
            active.add(mark)
        elif action == "-end":
            active.discard(mark)
        if active or (mark and not action):
            continue
        errors.extend(
            f"{name}:{line}: literal {literal} is not exact; use a fraction or mark"
            for literal in numbers.get(line, [])
            if not is_exact(literal)
        )
    return errors


def self_test() -> None:
    """Exercise each required passing and failing lexical form in memory."""
    passes = [
        "1.0 / 3.0",
        "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1",
        "0.1; // cited: Smith 1990",
        "// cited-begin: Smith 1990\n0.1\n0.2\n// cited-end",
        "1e-18; // exact-ok: stop limit",
        "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end",
        "7; 0xFF; 0b1; 0o7; 1_000;",
        "pair.0 + pair.1.0; 1..2; 1.max(2); 3u8;",
        '"0.1"; // 0.1\n/* outer /* 0.1 */ 0.1 */ r#"0.3"#;',
        "3f64 + 2_f32 + 1_000.5",
        "1.0;\n#[cfg(test)]\n0.3;",
        "fn f<'a>(x: &'a f64) {}",
        "1u32; 1usize; 0xFF_f64; 1.; 0.125f32; 2.5e3;",
        "'x'; '0'; '\\n'; '\\u{30}'; b'0';",
        'br##"0.1 /*"##; c"0.1"; b"0.1";',
        "/*\n#[cfg(test)]\n*/\n1.0",
        '"\n#[cfg(test)]\n"; 1.0',
        "// cited: fake 0.1\n1.0",
        "1.0 /* 0.1 */ + 0.5",
        "0.125_0f64 + 1E+3 + 1.25e-1 + 0.0000",
        '"escaped \\" 0.1";',
        "// cited-begin: source\n// exact-ok-begin: table\n0.1\n// exact-ok-end\n0.2",
    ]
    fails = [
        "0.3333333333333333",
        "0.1_f64",
        "0.1f32",
        "1e-7",
        "2.5e-3",
        "3.1_41",
        "1_000.1",
        "1.1e0",
        "0.1; // cited:",
        "0.1; // exact-ok:",
        "// cited-begin:",
        "// cited-end\n0.1",
        "0.1; // note: cited: x",
        "// exact-ok-begin:",
        "// cited:   ",
        "// exact-ok:",
        "// exact-ok-begin: table\n0.3\n// exact-ok-end\n0.1",
        "// cited-begin: source\n0.3\n// cited-end\n0.1",
        "0..0.1",
        "0..=0.1",
        "..0.1",
        "1.0..0.1",
        "/* comment */ 0.1",
        '"escaped \\" 0.1"; 0.1',
        "fn f<'a>(x: &'a f64) { 0.1; }",
        "/*\n#[cfg(test)]\n*/\n0.1",
        '"\n#[cfg(test)]\n"; 0.1',
        'r#"\n#[cfg(test)]\n"#; 0.1',
        "0.1; /* cited: source */",
        "1e-7f64",
        "// cited-begin: source\n0.2\n// cited-end\n1.0\n0.3",
    ]
    for text in passes:
        assert not check_text(text, "case.rs"), text
    for text in fails:
        assert check_text(text, "case.rs"), text
    assert check_text("// header\n0.3333333333333333", "case.rs") == [
        "case.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"
    ]
    print("check_exact_numbers self-test: ok")


def check_scope(root: Path) -> list[str]:
    """Read each scope file relative to the repository and return its diagnostics."""
    errors: list[str] = []
    for line in (root / "tools/exact_scope.txt").read_text(encoding="utf-8").splitlines():
        name = line.strip()
        if not name:
            continue
        path = root / name
        if not path.is_file():
            errors.append(f"{name}: scope path is not a file")
            continue
        errors.extend(check_text(path.read_text(encoding="utf-8"), name))
    return errors


def main() -> int:
    """Run the self-test or check the declared scope, reporting failures with status one."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        self_test()
        return 0
    try:
        errors = check_scope(ROOT)
    except OSError as error:
        print(f"check_exact_numbers: {error}")
        return 1
    if errors:
        print("\n".join(errors))
        return 1
    print("check_exact_numbers: ok")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
