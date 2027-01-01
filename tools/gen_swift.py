"""Write the Swift wrappers and the function table of the Swift page from the C headers."""

import argparse
import pathlib
import re
import sys
from dataclasses import dataclass, field

ROOT = pathlib.Path(__file__).resolve().parent.parent
HEADERS = ("capi/include/ricemath_orbit.h", "capi/include/ricemath_orbit_uncertain.h")
SOURCES = "swift/Sources/RiceMathOrbit"
TESTS = "swift/tests/RiceMathOrbitTests"
PAGE = "swift/README.md"
REFERENCE = "docs/pages/functions.md"
BEGIN = "<!-- BEGIN functions (written by tools/gen_swift.py) -->"
END = "<!-- END functions -->"
BANNER = "// DO NOT EDIT: written by tools/gen_swift.py from the C headers.\n"
SPECIAL_STRUCTS = {"rm_ratio", "rm_orbit_error_detail", "rm_orbit_tle", "rm_orbit_sgp4"}
SPECIAL_FUNCTIONS = {
    "rm_orbit_error_kind", "rm_orbit_error_kind_name", "rm_orbit_version", "rm_orbit_note_text",
    "rm_orbit_tle_checksum", "rm_orbit_parse_tle", "rm_orbit_sgp4_init", "rm_orbit_sgp4_propagate",
}
SCALARS = {"double": "Double", "float": "Float", "uint32_t": "UInt32"}
FUNC_RE = re.compile(r"^(?:int32_t|const char \*) ?(rm_orbit_\w+)\((.*)\);$")
SHAPE_RE = re.compile(r"N=(\d+)(?: measured)?(?: inputs?)?, (\d+) (?:measured )?outputs?")
TYPEDEF_RE = re.compile(r"typedef struct \{([^{}]*)\} (\w+);")
PARAM_RE = re.compile(r"^(.*?[ *])(\w+)$")


@dataclass(frozen=True)
class Param:
    """One parameter of a C function."""

    ctype: str
    name: str


@dataclass
class Func:
    """One function of a header."""

    cname: str
    params: list[Param]
    group: str
    inputs: int = 0
    outputs: int = 0

    @property
    def base(self) -> str:
        """Return the C name without the prefix and the form suffixes."""
        text = self.cname.removeprefix("rm_orbit_")
        if self.group == "measured":
            text = text.removesuffix("_u")
        if self.group == "propagate":
            text = text.removesuffix("_f32").removesuffix("_propagate")
        return text.removesuffix("_f32")

    @property
    def is_f32(self) -> bool:
        """Return true for the Float form."""
        return self.cname.removesuffix("_u").endswith("_f32")

    @property
    def swift_name(self) -> str:
        """Return the Swift name."""
        suffix = {"plain": "", "measured": "Measured", "propagate": "Propagate"}[self.group]
        return camel_lower(self.base) + suffix


@dataclass
class Struct:
    """One homogeneous struct of a header."""

    cname: str
    fields: list[tuple[str, int]]
    element: str


@dataclass
class Model:
    """The functions and structs of the headers."""

    functions: list[Func] = field(default_factory=list)
    structs: dict[str, Struct] = field(default_factory=dict)


def camel_upper(name: str) -> str:
    """Return UpperCamelCase text of a snake_case name."""
    return "".join(part.capitalize() for part in name.split("_"))


def camel_lower(name: str) -> str:
    """Return lowerCamelCase text of a snake_case name."""
    text = camel_upper(name)
    return text[0].lower() + text[1:]


def swift_struct(ctype: str) -> str:
    """Return the Swift type name of a C struct type."""
    return camel_upper(ctype.removeprefix("rm_orbit_").removeprefix("rm_"))


def parse_params(text: str) -> list[Param]:
    """Split the parameter list of a prototype."""
    params = []
    for part in text.split(","):
        match = PARAM_RE.match(part.strip())
        if match:
            params.append(Param(match.group(1).strip(), match.group(2)))
    return params


def parse_struct(body: str, cname: str) -> Struct | None:
    """Read a struct whose fields have one element type."""
    fields: list[tuple[str, int]] = []
    types = set()
    for decl in filter(None, (d.strip() for d in body.split(";"))):
        ctype, rest = decl.split(None, 1)
        types.add(ctype)
        for item in rest.split(","):
            found = re.fullmatch(r"\s*(\w+)(?:\[(\d+)\])?\s*", item)
            if found is None:
                return None
            fields.append((found.group(1), int(found.group(2) or 1)))
    return Struct(cname, fields, types.pop()) if len(types) == 1 else None


def parse_header(text: str, model: Model) -> None:
    """Add the functions and structs of one header to the model."""
    for body, cname in TYPEDEF_RE.findall(text):
        if cname in SPECIAL_STRUCTS or cname.startswith("rm_measured"):
            continue
        parsed = parse_struct(body, cname)
        if parsed is not None:
            model.structs[cname] = parsed
    group, shape = "plain", (0, 0)
    for line in text.splitlines():
        if "BEGIN propagate exports" in line:
            group = "propagate"
        elif "BEGIN measured exports" in line:
            group = "measured"
        elif line.startswith("/* END "):
            group = "plain"
        found = SHAPE_RE.search(line)
        if found:
            shape = (int(found.group(1)), int(found.group(2)))
        match = FUNC_RE.match(line)
        # Caller-buffer batches and exact-number forms have separate binding scope.
        if (match and match.group(1) not in SPECIAL_FUNCTIONS
                and not match.group(1).endswith("_batch")
                and (not match.group(1).endswith(("_ratio", "_i64"))
                     or match.group(1) == "rm_orbit_cr3bp_mass_ratio")):
