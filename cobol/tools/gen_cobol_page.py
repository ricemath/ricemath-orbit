"""Make cobol/README.md, the user page of the COBOL programs.

Usage: python3 -I cobol/tools/gen_cobol_page.py --write | --check
Standard library only. The function sections come from docs/pages/functions.md (the shared
reference) and from the names in capi/include/ricemath_orbit.h; the example output comes from
cobol/example/EXAMPLE.cob, which the gate builds and compares with the block of this page.
"""

import importlib
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(ROOT / "tools"))
check_pages = importlib.import_module("check_pages")

FIELDS = ("Inputs", "Result", "It fails when")
EXAMPLE_OUTPUT = """first burn (km/s):        2.336795
second burn (km/s):       1.433931
flight time (s):      19178.154205
bad radius: kind 0001 field r1"""

THREE_OUTPUT = """mass ratio:           0.012144
L1 x:                 0.836943
Jacobi at L1:         3.188287
bad mass: kind 0001 field m2"""

HEAD = """# orbit, for COBOL

{languages}

This library helps you calculate how a satellite moves around a planet.
It can tell you where the satellite will be after a given time.
It can also help you plan a change from one path to another.
Engineers, scientists and students can use it in their programs.
Most calculations use gravity from one central body and ignore air resistance.
Some calculations also estimate the slow effect of a planet's bulge.

A COBOL program calls the C library of this project with `CALL STATIC`.
The call names are `rm_orbit_` and the function name, for example `rm_orbit_hohmann`.
The copybooks in `cobol/copybooks` give the data items. You need GnuCOBOL 3 or later (`cobc`).

## Install

Build the C library, copy it, and compile your program with the copybook folder:

```sh
git clone https://github.com/ricemath/ricemath-orbit
cd ricemath-orbit
cargo build --release -p ricemath-orbit-capi
mkdir -p target/cobol/lib && cp target/release/libricemath_orbit_capi.a target/cobol/lib/
cobc -x -free -I cobol/copybooks -o target/cobol/example cobol/example/EXAMPLE.cob \\
  target/cobol/lib/libricemath_orbit_capi.a -lm -ldl -lpthread
./target/cobol/example
```

Put `COPY RMORBIT-STATUS.` and `COPY RMORBIT-STRUCTS.` in the `WORKING-STORAGE SECTION` of your \
program.
Do not edit the copybooks: `cobol/tools/gen_cobol.py` makes them from the C header.

## Quick start

This program plans a transfer between two circular orbits (7000 km and 42164 km from the centre).
Then it calls the same function with a radius that is not allowed. The file is \
`cobol/example/EXAMPLE.cob`.

```cobol
@@EXAMPLE@@```

The program prints:

```text
@@OUTPUT@@
```

The three numbers are the first burn, the second burn and the flight time of the transfer.
The last line shows an error: kind 1 is `invalid_input` and the field is `r1`, the radius that \
failed.

## Three-body example

This program finds the mass ratio of the Earth and the Moon, the Lagrange points, and \
the Jacobi constant of a body at rest at L1.
Then it calls the mass ratio with a mass that is not allowed. \
The file is `cobol/example/THREEBODY.cob`.
Build it like the first program, with `cobol/example/THREEBODY.cob` as the source.

```cobol
@@THREE@@```

The program prints:

```text
@@THREEOUT@@
```

## How to read an error

Every call returns a status. Use `RETURNING` to get it.
The status is 0 when the call worked. The result area is then set.
When the status is not 0, do not use the result area.

- `FUNCTION MOD(status, 256)` gives the kind: `RM-ORBIT-INVALID-INPUT` (1) when an input is not \
allowed,
  `RM-ORBIT-NO-VALUE` (2) when the inputs are allowed but no answer exists,
  `RM-ORBIT-NO-CONVERGENCE` (3) when an iteration did not finish,
  `RM-ORBIT-NULL-POINTER` (4) when a required pointer is null.
- `RM-ORBIT-ERROR-DETAIL` is the last argument of each call. Set it to `LOW-VALUES` before the call.
  `RM-ORBIT-ERROR-DETAIL-FIELD` names the input that failed and `RM-ORBIT-ERROR-DETAIL-REASON` \
gives a short text.
- An error in the library never stops your program. The call returns and the status tells what \
happened.

## Units and types

Lengths, times and gravity use any one set of units you choose, for example km, s and km^3/s^2.
Angles are in radians. Each number is a `COMP-2` (double precision) item.
Pass numbers `BY VALUE`, pass vectors and result areas `BY REFERENCE`, and end the list with the \
error-detail area.
A function with several results fills a record of `RMORBIT-STRUCTS`, for example \
`RM-ORBIT-VECTOR` or `RM-ORBIT-LAMBERT-RESULT`.
A direction is 0 for prograde and 1 for retrograde.
A vector is three `COMP-2` items one after the other.

## Numbers with a standard deviation

Each function also has a call with a standard deviation for each input. The copybook \
`RMORBIT-U-CALLS` has
one paragraph for each function, named with the function name and `-U`, for example \
`TRUE-FROM-ECCENTRIC-U`.
`cobol/example/UEXAMPLE.cob` shows the use. The plain calls do not change.

## Library version

Declare `01 VERSION-PTR USAGE POINTER.` in working storage, then call
`CALL STATIC "rm_orbit_version" RETURNING VERSION-PTR`.
The pointer refers to a null-terminated version string owned by the library.
Do not free or modify it. This call has no arguments, status or error detail.
`cobol/tests/REPLAY.cob` checks that the returned pointer is not null.

## Functions

@@FUNCTIONS@@
## Release notes

- 0.1.0: the COBOL calls cover every function of the C library, with the element-set functions
  (`parse_tle`, `tle_checksum`, `sgp4_init`) and the user page.

Source: https://github.com/ricemath/ricemath-orbit/tree/main/cobol

## Technical notes

### Tests

The gate builds and runs three programs against the C library:
`cobol/tests/REPLAY.cob` (every case of the reference files in `tests/data/` and of the main \
reference file),
`cobol/tests/TLETEST.cob` (element-set text and its check digit) and `cobol/tests/UREF.cob` \
(numbers with a standard deviation).
Each program ends with a line that says PASSED.

"""


def field(body: str, name: str) -> str:
    """Return the text of one labelled paragraph or list of a reference section."""
    pattern = rf"\*\*{re.escape(name)}:\*\*[ \t]*\n?(.*?)(?=\n\*\*[A-Z]|\Z)"
    match = re.search(pattern, body, re.DOTALL)
    return match.group(1).strip() if match else ""



def functions(text: str, header: str) -> tuple[str, list[str]]:
    """Return the function sections and the names that COBOL does not expose."""
    # COBOL scalar wrappers do not expose the caller-buffer batch API.
    c_names = {n for n in re.findall(r"^int32_t rm_orbit_(\w+)\(", header, re.MULTILINE)
               if not n.endswith("_batch")}
    out, omitted = [], []
    for heading, body in check_pages.sections(text.split("## Technical notes", 1)[0]):
        token = re.split(r"[\s(]", heading.strip("` "), maxsplit=1)[0].strip("`")
        if check_pages.normalize(token) not in {check_pages.normalize(n) for n in c_names} or (
            token not in c_names
        ):
            omitted.append(token)
            continue
        part = [f"### {token}", "", f"**In plain words:** {check_pages.words(body)}", ""]
        part.extend((f'**Call:** `CALL STATIC "rm_orbit_{token}"`', ""))
        for name in FIELDS:
            value = field(body, name)
            inline = "\n" not in value
            part.extend([f"**{name}:** {value}" if inline else f"**{name}:**\n\n{value}", ""])
        out.append("\n".join(part))
    return "\n".join(out) + "\n", omitted


def build() -> str:
    """Return the page text."""
    reference = (ROOT / "docs/pages/functions.md").read_text()
    header = (ROOT / "capi/include/ricemath_orbit.h").read_text()
    body, omitted = functions(reference, header)
    example = (ROOT / "cobol/example/EXAMPLE.cob").read_text()
    head = HEAD.replace("{languages}", check_pages.LANGUAGES)
    head = head.replace("@@EXAMPLE@@", example).replace("@@OUTPUT@@", EXAMPLE_OUTPUT)
    three = (ROOT / "cobol/example/THREEBODY.cob").read_text()
    head = head.replace("@@THREE@@", three).replace("@@THREEOUT@@", THREE_OUTPUT)
    note = ""
    if omitted:
        note = (
            "Some Rust calls are not offered: COBOL has its own `FUNCTION` set for "
            "plain maths helpers; use scalar calls for table rows.\n\n"
            f"Not in this language: {', '.join(sorted(omitted))}\n\n"
        )
    if any(name.endswith("_u") for name in omitted):
        note += (
            "## Forms with uncertainty\n\n"
            "The Rust forms ending in `_u` listed above are not exported in this language. "
            "Their C and COBOL forms come with their own task. "
            "The plain functions remain available.\n\n"
        )
    head = head.replace("@@FUNCTIONS@@\n", body + "\n" + note)
    return head + check_pages.FOOTER + "\n"


def main() -> int:
    """Run the command line."""
    page = ROOT / "cobol/README.md"
    if sys.argv[1:] == ["--write"]:
        page.write_text(build())
    elif sys.argv[1:] == ["--check"]:
        if page.read_text() != build():
            print("gen_cobol_page: cobol/README.md is out of date", file=sys.stderr)
            return 1
    else:
        print(__doc__)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())
