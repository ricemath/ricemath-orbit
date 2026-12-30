"""Extract published SGP4 verification data without calling the crate under test.

First fetch both PDFs (addresses and sha256 in PROVENANCE.md), convert both with pdftotext -layout, then pass their text paths
with --aiaa-text and --str3-text. Requires pdftotext (Poppler) for conversion.
Only mathematical verification inputs/results are
extracted: Appendix D/E of AIAA 2006-6753 Rev 3 and section 13 of Report 3.
No program listing is used. Regenerate using this script with those two arguments.
"""

from __future__ import annotations

import argparse
import pathlib
import platform
import re

ROOT = pathlib.Path(__file__).resolve().parents[2]
AIAA_NAME = "aiaa-2006-6753-rev3.pdf"
AIAA_ADDRESS = "https://celestrak.org/publications/AIAA/2006-6753/AIAA-2006-6753-Rev3.pdf"
AIAA_SHA256 = "3720341442fcda0d22c51c1803700e0921b63872e85f9576772ba28d4ec1d07d"
STR3_NAME = "spacetrack-report-3.pdf"
STR3_ADDRESS = "https://celestrak.org/NORAD/documentation/spacetrk.pdf"
STR3_SHA256 = "0ac48df7724b857c14431764a7baa0bf9aa64e570e3941b7244a15cdaea708bd"
# The register (PROVENANCE.md) keeps the same address and sha256 of each source.
DIGESTS = {AIAA_NAME: AIAA_SHA256, STR3_NAME: STR3_SHA256}


def report(name: str, text_path: pathlib.Path) -> tuple[str, str]:
    """Return the report text and its stored digest; no PDF is read (none is kept in git)."""
    return text_path.read_text(encoding="utf-8"), DIGESTS[name]


def inputs(text: str) -> dict[int, list[str]]:
    """Extract numeric elements from Appendix D (independent of Rust parsing)."""
    section = text.split("Appendix D \u2013 Test Case Listing", 1)[1].split(
        "Appendix E \u2013 Test Case Results Listing",
        1,
    )[0]
    lines = section.splitlines()
    elements = {}
    bstar = ""
    for line in lines:
        if line.startswith("1 "):
            matches = re.findall(r" ([+-]?\d{5})([+-]\d)(?=\s)", line)
            match = matches[-1] if matches else None
            if match is None:
                msg = f"Cannot extract Bstar: {line}"
                raise ValueError(msg)
            bstar = f"{int(match[0]) / 1e5}e{int(match[1])}"
        if not line.startswith("2 "):
            continue
        fields = line.split()
        sat = int(fields[1])
        motion = re.match(r"\d+\.\d{8}", fields[7])
        if motion is None:
            msg = f"Cannot extract mean motion: {line}"
            raise ValueError(msg)
        elements[sat] = [*fields[2:7], motion[0], bstar]
    return elements


def results(text: str, elements: dict[int, list[str]]) -> list[str]:
    """Extract near-Earth output rows, retaining the published decimal strings."""
    section = text.split("Appendix E \u2013 Test Case Results Listing", 1)[1].split(
        "Appendix F",
        1,
    )[0]
    sat = None
    rows = []
    for line in section.splitlines():
        header = re.fullmatch(r"\s*(\d+) xx\s*", line)
        if header:
            sat = int(header[1])
            continue
        fields = line.split()
        if sat not in elements or len(fields) < 7:
            continue
        if float(elements[sat][5]) <= 1440 / 225:
            continue
        if not all(re.fullmatch(r"[+-]?\d+\.\d+", f) for f in fields[:7]):
            continue
        # The paper prints position to 1e-8 km and velocity to 1e-9 km/s.
        # Use one unit of the last printed place to allow decimal rounding
        # and different floating-point evaluation orders.
        rows.extend(
            "\t".join([function, "aiaa", str(sat), *elements[sat], *fields[:7], "1e-8", "1e-9"])
            for function in ("sgp4_init", "sgp4_propagate")
        )
    return rows


def legacy(text: str, elements: dict[int, list[str]]) -> list[str]:
    """Extract the low precision original Report 3 SGP4 test, section 13."""
    section = text.split("SGP4 TSINCE", 1)[1].split("SDP4 TSINCE", 1)[0]
    position = []
    velocity = []
    for line in section.splitlines():
        fields = line.split()
        if len(fields) == 4 and all(re.fullmatch(r"[+-]?\d+\.(?:\d+)?", f) for f in fields):
            position.append(fields)
        if len(fields) == 3 and all(re.fullmatch(r"[+-]?\d+\.\d+", f) for f in fields):
            velocity.append(fields)
    if len(position) != 5 or len(velocity) != 5:
        msg = "Report 3 must contain five SGP4 vectors"
        raise ValueError(msg)
    # Section 13 specifies only 5-6 significant digits after a day; its error
    # expression also accounts for epoch mean-motion conversion precision.
    return [
        "\t".join(["sgp4_propagate", "str3", "88888", *elements[88888], *p, *v, "0.1", "0.0001"])
        for p, v in zip(position, velocity, strict=True)
    ]


def main() -> None:
    """Write the independent published-vector replay table."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--aiaa-text", type=pathlib.Path, required=True)
    parser.add_argument("--str3-text", type=pathlib.Path, required=True)
    args = parser.parse_args()
    aiaa, digest_aiaa = report(AIAA_NAME, args.aiaa_text)
    str3, digest_str3 = report(STR3_NAME, args.str3_text)
    elements = inputs(aiaa)
    rows = results(aiaa, elements) + legacy(str3, elements)
    header = [
        "# generator: tools/oracle/gen_sgp4.py version 1; Python " + platform.python_version(),
        "# generation date: 2026-12-22; mpmath/numpy/scipy: not used; precision: as printed",
        "# Published decimal data; no oracle package or crate execution; precision as printed.",
        "# AIAA sha256 " + digest_aiaa,
        "# STR3 sha256 " + digest_str3,
        (
            "# AIAA: one last printed place (rounding and evaluation order); "
            "STR3: section 13 five-digit accuracy."
        ),
        (
            "# function source sat inclination node eccentricity_digits arg mean motion bstar "
            "minutes rx ry rz vx vy vz rtol_km vtol_km_s"
        ),
    ]
    (ROOT / "tests" / "data" / "sgp4.tsv").write_text(
        "\n".join([*header, *rows]) + "\n",
        encoding="utf-8",
    )
    print(f"SGP4: extracted {len(rows)} published rows")


if __name__ == "__main__":
    main()
