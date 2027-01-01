# Exact numbers use integer fractions; cited: sources, exact-ok: limits, begin/end: tables.
"""Check decimal Rust literals without rounding their values to binary floats."""

from __future__ import annotations


def check_text(text: str, name: str) -> list[str]:
    """Return exact-number diagnostics for Rust source text."""
    return []


def self_test() -> None:
    """Check the diagnostic of an unmarked rounded fraction first."""
    assert check_text("fn f() { 0.3333333333333333; }", "case.rs") == [
        "case.rs:1: literal 0.3333333333333333 is not exact; use a fraction or mark"
    ]


if __name__ == "__main__":
    self_test()
