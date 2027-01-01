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
<<<<<<< HEAD
        # Caller-buffer batches are exposed by Rust, C and Python; Swift uses scalar calls.
        if (match and match.group(1) not in SPECIAL_FUNCTIONS
                and not match.group(1).endswith("_batch")):
=======
        if (match and match.group(1) not in SPECIAL_FUNCTIONS
                and (not match.group(1).endswith(("_ratio", "_i64"))
                     or match.group(1) == "rm_orbit_cr3bp_mass_ratio")):
>>>>>>> 8127b7ac3c3cdbae680d6a1572772c4dcb68a92d
            func = Func(match.group(1), parse_params(match.group(2)), group, *shape)
            model.functions.append(func)


def load_model() -> Model:
    """Read both headers."""
    model = Model()
    for name in HEADERS:
        parse_header((ROOT / name).read_text(), model)
    return model


def element_type(struct: Struct) -> str:
    """Return the Swift type of the elements of a struct."""
    if struct.element in SCALARS:
        return SCALARS[struct.element]
    return swift_struct(struct.element)


def field_type(struct: Struct, count: int) -> str:
    """Return the Swift type of a field."""
    element = element_type(struct)
    return element if count == 1 else f"[{element}]"


def from_raw(struct: Struct, expr: str) -> str:
    """Return the Swift expression that makes a field element from a raw element."""
    if struct.element in SCALARS:
        return expr
    return f"{element_type(struct)}(c: {expr})"


def to_raw(struct: Struct, expr: str) -> str:
    """Return the Swift expression that makes a raw element from a field element."""
    return expr if struct.element in SCALARS else f"{expr}.c"


def struct_init_lines(struct: Struct) -> list[str]:
    """Write the public initializer and the reader of a struct."""
    args = ", ".join(f"{camel_lower(n)}: {field_type(struct, c)}" for n, c in struct.fields)
    lines = [f"    public init({args}) {{"]
    lines += [f"        self.{camel_lower(n)} = {camel_lower(n)}" for n, _ in struct.fields]
    lines += ["    }", "", f"    init(c: {struct.cname}) {{"]
    lines.append(f"        let raw = withUnsafeBytes(of: c) {{ Array($0.bindMemory(to: "
                 f"{SCALARS.get(struct.element, struct.element)}.self)) }}")
    at = 0
    for name, count in struct.fields:
        swift = camel_lower(name)
        if count == 1:
            lines.append(f"        self.{swift} = {from_raw(struct, f'raw[{at}]')}")
        elif struct.element in SCALARS:
            lines.append(f"        self.{swift} = Array(raw[{at}..<{at + count}])")
        else:
            lines.append(f"        self.{swift} = raw[{at}..<{at + count}].map "
                         f"{{ {element_type(struct)}(c: $0) }}")
        at += count
    lines.append("    }")
    return lines


def struct_to_c_lines(struct: Struct) -> list[str]:
    """Write the conversion of a struct to its C form."""
    lines = [f"    func toC() throws -> {struct.cname} {{"]
    for name, count in struct.fields:
        if count > 1:
            lines.append(f'        try requireCount({camel_lower(name)}, {count}, "{name}")')
    lines.append(f"        var raw: [{SCALARS.get(struct.element, struct.element)}] = []")
    for name, count in struct.fields:
        swift = camel_lower(name)
        if count == 1:
            lines.append(f"        raw.append({to_raw(struct, swift)})")
        elif struct.element in SCALARS:
            lines.append(f"        raw.append(contentsOf: {swift})")
        else:
            lines.append(f"        raw.append(contentsOf: {swift}.map {{ $0.c }})")
    lines += [f"        var c = {struct.cname}()", "        raw.withUnsafeBytes { source in",
              "            withUnsafeMutableBytes(of: &c) { $0.copyMemory(from: source) }",
              "        }", "        return c", "    }"]
    return lines


def struct_values_lines(struct: Struct) -> list[str]:
    """Write the flat reader and the field table of a struct with number fields."""
    swift = SCALARS[struct.element]
    total = sum(count for _, count in struct.fields)
    lines = [f"    /// Reads the {total} numbers of the fields in order.",
             "    public init(flat: [Double]) {",
             f"        let raw: [{swift}] = flat.map {{ {swift}($0) }}"]
    at = 0
    for name, count in struct.fields:
        target = f"self.{camel_lower(name)}"
        lines.append(f"        {target} = raw[{at}]" if count == 1
                     else f"        {target} = Array(raw[{at}..<{at + count}])")
        at += count
    lines += ["    }", "", "    /// The numbers of each field, by the C name of the field.",
              "    public var fieldValues: [String: [Double]] {", "        ["]
    for name, count in struct.fields:
        value = f"[Double({camel_lower(name)})]" if count == 1 else \
            f"{camel_lower(name)}.map {{ Double($0) }}"
        lines.append(f'            "{name}": {value},')
    lines += ["        ]", "    }"]
    return lines


def struct_code(struct: Struct) -> str:
    """Write the Swift struct of one C struct."""
    lines = [f"public struct {swift_struct(struct.cname)}: Sendable, Equatable {{"]
    lines += [f"    public var {camel_lower(n)}: {field_type(struct, c)}" for n, c in struct.fields]
    lines += ["", *struct_init_lines(struct), "", *struct_to_c_lines(struct)]
    if struct.element in SCALARS:
        lines += ["", *struct_values_lines(struct)]
    return "\n".join([*lines, "}", ""])


def kind_of(param: Param) -> str:
    """Name the shape of a C parameter."""
    if param.ctype in SCALARS:
        return "scalar"
    if param.ctype == "int32_t":
        return "flag"
    if param.ctype.startswith("rm_measured"):
        return "measured"
    return "array" if param.ctype in ("const double *", "const float *") else "struct"


def swift_type(param: Param) -> str:
    """Return the Swift type of an input parameter."""
    kind = kind_of(param)
    if kind == "scalar":
        return SCALARS[param.ctype]
    if kind == "flag":
        return {"direction": "Direction", "right_branch": "Bool", "gravity": "Gravity"}[param.name]
    if kind == "measured":
        return swift_struct(param.ctype)
    if kind == "array":
        return "[Double]" if "double" in param.ctype else "[Float]"
    return swift_struct(param.ctype.removeprefix("const ").removesuffix("*").strip())


def convert(param: Param) -> tuple[list[str], str]:
    """Return the set-up lines and the call argument of an input parameter."""
    name, kind = camel_lower(param.name), kind_of(param)
    if kind == "array":
        return [f'try requireCount({name}, 3, "{param.name}")'], name
    if kind == "struct":
        return [f"var {name}Raw = try {name}.toC()"], f"&{name}Raw"
    if kind == "measured":
        return [], f"{name}.c"
    if kind == "flag":
        return [], {"direction": f"{name}.rawValue", "gravity": f"{name}.rawValue",
                    "right_branch": f"({name} ? 1 : 0)"}[param.name]
    return [], name


def out_type(param: Param) -> str:
    """Return the Swift result type for the output parameter."""
    pointee = param.ctype.removesuffix("*").strip()
    return SCALARS.get(pointee, swift_struct(pointee))


def signature(func: Func) -> str:
    """Return the Swift signature of a plain or measured function."""
    inputs = func.params[:-2]
    args = ", ".join(f"{camel_lower(p.name)}: {swift_type(p)}" for p in inputs)
    return f"{func.swift_name}({args}) throws -> {out_type(func.params[-2])}"


def function_code(func: Func) -> str:
    """Write the Swift wrapper of a plain or measured function."""
    inputs, out = func.params[:-2], func.params[-2]
    setup: list[str] = []
    args: list[str] = []
    for param in inputs:
        lines, arg = convert(param)
        setup += lines
        args.append(arg)
    result = out_type(out)
    scalar = result in SCALARS.values()
    declare = f"var out: {result} = 0" if scalar else f"var out = {out.ctype.split()[0]}()"
    if not scalar:
        declare = f"var out = {out.ctype.removesuffix('*').strip()}()"
    value = "out" if scalar else f"{result}(c: out)"
    call = ", ".join([*args, "&out", "&detail"])
    body = [*setup, "var detail = rm_orbit_error_detail()", declare,
            f"let status = {func.cname}({call})", "try checkStatus(status, detail)",
            f"return {value}"]
    text = [f"/// Calls `{func.cname}`; throws `OrbitError` when the call fails.",
            f"public func {signature(func)} {{"]
    return "\n".join([*text, *(f"    {line}" for line in body), "}", ""])


def propagate_code(func: Func) -> str:
    """Write the Swift wrapper of a propagate function."""
    swift = "Float" if func.is_f32 else "Double"
    extra = func.params[3:-5]
    names = ", ".join(f"{camel_lower(p.name)}: {swift_type(p)}" for p in extra)
    count_in, count_out = func.inputs, func.outputs
    result = "PropagateResultF32" if func.is_f32 else "PropagateResult"
    args = f"values: [{swift}], stdDevs: [{swift}], corr: [{swift}]? = nil"
    if names:
        args += f", {names}"
    middle = "".join(f"{convert(p)[1]}, " for p in extra)
    lines = [
        f"/// Calls `{func.cname}`: inputs that are linked by the matrix `corr`, or independent.",
        f"public func {func.swift_name}({args}) throws -> {result} {{",
        f'    try requireCount(values, {count_in}, "values")',
        f'    try requireCount(stdDevs, {count_in}, "stdDevs")',
        f'    if let corr {{ try requireCount(corr, {count_in * count_in}, "corr") }}',
        f"    var outValues = [{swift}](repeating: 0, count: {count_out})",
        f"    var outStdDevs = [{swift}](repeating: 0, count: {count_out})",
        f"    var outNotes = [Int32](repeating: 0, count: {count_out})",
        f"    var gradient = [{swift}](repeating: 0, count: {count_out * count_in})",
        "    var detail = rm_orbit_error_detail()",
        "    let linked = corr ?? []",
        "    let status = linked.withUnsafeBufferPointer { matrix in",
        (f"        {func.cname}(values, stdDevs, corr == nil ? nil : matrix.baseAddress, "
         f"{middle}&outValues, &outStdDevs, &outNotes, &gradient, &detail)"),
        "    }",
        "    try checkStatus(status, detail)",
        (f"    return {result}(values: outValues, stdDevs: outStdDevs, notes: outNotes, "
         "gradient: gradient)"),
        "}",
        "",
    ]
    return "\n".join(lines)


def replay_arg(param: Param, at: int, *, f32: bool) -> tuple[str, int]:
    """Return the argument expression for the replay table and the numbers it uses."""
    kind = kind_of(param)
    if kind == "scalar":
        swift = SCALARS[param.ctype]
        return (f"a[{at}]" if swift == "Double" else f"{swift}(a[{at}])"), 1
    if kind == "array":
        swift = "Float" if f32 else "Double"
        return f"a[{at}..<{at + 3}].map {{ {swift}($0) }}", 3
    if param.name == "direction":
        return 'variant.hasPrefix("retro") ? .retrograde : .prograde', 0
    return "", -1


def replay_case(func: Func, model: Model) -> str | None:
    """Write one case of the replay table, or None when the table cannot build the call."""
    args, at = [], 0
    for param in func.params[:-2]:
        kind = kind_of(param)
        if kind == "struct":
            struct = model.structs[param.ctype.removeprefix("const ").removesuffix("*").strip()]
            swift = swift_struct(struct.cname)
            if struct.cname.startswith("rm_orbit_matrix6"):
                args.append(f"{camel_lower(param.name)}: {swift}(flat: testCovariance)")
                continue
            width = sum(count for _, count in struct.fields)
            args.append(f"{camel_lower(param.name)}: {swift}(flat: Array(a[{at}..<{at + width}]))")
            at += width
            continue
        expr, used = replay_arg(param, at, f32=func.is_f32)
        if used < 0:
            return None
        args.append(f"{camel_lower(param.name)}: {expr}")
        at += used
    call = f"try {func.swift_name}({', '.join(args)})"
    result = out_type(func.params[-2])
    wrapped = f'["": [Double({call})]]' if result in SCALARS.values() else f"{call}.fieldValues"
    return f'    case "{func.base}":\n        return {wrapped}'


def replay_table(model: Model, *, f32: bool) -> str:
    """Write one dispatch function of the replay table."""
    name = "replayCall32" if f32 else "replayCall64"
    lines = [f"func {name}(_ function: String, _ variant: String, _ a: [Double]) throws",
             "    -> [String: [Double]]? {", "    switch function {"]
    for func in model.functions:
        if func.group == "plain" and func.is_f32 == f32:
            case = replay_case(func, model)
            if case:
                lines.append(case)
    return "\n".join([*lines, "    default:", "        return nil", "    }", "}", ""])


def reference_entries() -> dict[str, dict[str, str]]:
    """Read the plain words, inputs and result of each function of the shared page."""
    text = (ROOT / REFERENCE).read_text()
    entries: dict[str, dict[str, str]] = {}
    for name, body in re.findall(r"(?ms)^### (\w+)\n(.*?)(?=^#{2,3} |\Z)", text):
        words = re.search(r"\*\*In plain words:\*\*[ \t]*\n?([^\n]+(?:\n(?!\n|\*\*)[^\n]+)*)", body)
        inputs = re.search(r"\*\*Inputs:\*\*\n\n((?:- [^\n]*\n)+)", body)
        result = re.search(r"\*\*Result:\*\* ([^\n]+)", body)
        entries[name] = {
            "words": words.group(1).strip() if words else "",
            "inputs": "; ".join(
                line[2:].split(";")[0] for line in inputs.group(1).splitlines()
            ) if inputs else "none",
            "result": result.group(1) if result else "",
        }
    return entries


def cell(text: str) -> str:
    """Return text that is safe inside a table cell."""
    return text.replace("|", "/")


def forms(model: Model, rust: str) -> list[Func]:
    """Return the functions of the headers that belong to one function name."""
    return [f for f in model.functions if f.base == rust]


HAND_SIGNATURES = {
    "tle_checksum": "tleChecksum(line: String) throws -> UInt8",
    "parse_tle": "parseTle(line1: String, line2: String) throws -> Tle",
    "sgp4_init": "sgp4Init(tle: Tle, gravity: Gravity) throws -> Sgp4Model",
    "sgp4_propagate": "sgp4Propagate(model: Sgp4Model, minutes: Double) throws -> State",
}
HAND_ROWS = (
    ("version", "`version()`", "none", "the version text of the C library"),
    ("error_kind", "`errorKind(code:)`", "`code`: a status code", "the `ErrorKind` of the code"),
    ("error_kind_name", "`errorKindName(code:)`", "`code`: a status code", "the kind as text"),
    ("note_text", "`noteText(_:)`", "`note`: a note of a result with a standard deviation",
     "the note as text"),
)


def hand_lines(entries: dict[str, dict[str, str]]) -> tuple[list[str], list[str]]:
    """Write the table rows and sections of the calls that are written by hand."""
    rows, sections = [], []
    for rust, signature_text in HAND_SIGNATURES.items():
        info = entries.get(rust, {"words": "", "inputs": "", "result": ""})
        name = signature_text.split("(")[0]
        rows.append(f"| `{rust}` | `{name}` (`Double`) | {cell(info['inputs'])} "
                    f"| {cell(info['result'])} |")
        sections += [f"### {name}", "", f"**In plain words:** {info['words']}", "",
                     f"**Swift:** `{signature_text}`", ""]
    rows += [f"| `{rust}` | {call} | {inputs} | {result} |" for rust, call, inputs, result
             in HAND_ROWS]
    return rows, sections


def page_block(model: Model) -> str:
    """Write the function table and the function sections of the page."""
    entries = reference_entries()
    names = sorted({f.base for f in model.functions}, key=lambda n: list(entries).index(n)
                   if n in entries else len(entries))
    rows = ["| Function | Swift call | Inputs, with units | Result, with unit |",
            "| --- | --- | --- | --- |"]
    sections = []
    for rust in names:
        group = forms(model, rust)
        plain = next((f for f in group if f.group == "plain" and not f.is_f32), group[0])
        info = entries.get(rust, {"words": "", "inputs": "see the C page", "result": ""})
        calls = ", ".join(sorted({f"`{f.swift_name}`" for f in group}))
        label = "`Double` and `Float`" if any(f.is_f32 for f in group) else "`Double`"
        rows.append(f"| `{rust}` | {calls} ({label}) | {cell(info['inputs'])} "
                    f"| {cell(info['result'])} |")
        if info["words"]:
            sections += [f"### {camel_lower(rust)}", "",
                         f"**In plain words:** {info['words']}", "",
                         f"**Swift:** `{signature(plain) if plain.group != 'propagate' else rust}`",
                         ""]
    hand_rows, hand_sections = hand_lines(entries)
    rows += hand_rows
    sections += hand_sections
    missing = [n for n in entries if n not in names and n not in HAND_SIGNATURES]
    omitted = f"Not in this language: {', '.join(f'`{n}`' for n in missing)}"
    parts = ["## Functions", "", "Each line of the table is one function.",
             "The `Float` form and the form with a standard deviation (`Measured`, `Propagate`)",
             "share the line of the function.", "", *rows, "", *sections, omitted, ""]
    return "\n".join(parts)


def generated_files(model: Model) -> dict[str, str]:
    """Return the text of each generated file by path."""
    structs = "\n".join(struct_code(s) for s in model.structs.values())
    by_group = {
        group: "\n".join(function_code(f) if group != "propagate" else propagate_code(f)
                         for f in model.functions if f.group == group)
        for group in ("plain", "measured", "propagate")
    }
    header = BANNER + "import CRiceMathOrbit\n\n"
    replay = BANNER + "\n" + replay_table(model, f32=False) + "\n" + replay_table(model, f32=True)
    return {
        f"{SOURCES}/Structs.swift": header + structs,
        f"{SOURCES}/Functions.swift": header + by_group["plain"],
        f"{SOURCES}/MeasuredCalls.swift": header + by_group["measured"],
        f"{SOURCES}/PropagateCalls.swift": header + by_group["propagate"],
        f"{TESTS}/ReplayTable.swift": replay.replace(
            "func replayCall", "@testable import RiceMathOrbit\n\nfunc replayCall", 1),
    }


def page_text(model: Model) -> str:
    """Return the page with the generated block in place."""
    text = (ROOT / PAGE).read_text()
    if BEGIN not in text or END not in text:
        message = f"{PAGE} has no markers {BEGIN} and {END}"
        raise SystemExit(message)
    head, rest = text.split(BEGIN, 1)
    tail = rest.split(END, 1)[1]
    return f"{head}{BEGIN}\n{page_block(model)}\n{END}{tail}"


def main() -> int:
    """Write the files, or with --check compare them."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="fail when a file would change")
    options = parser.parse_args()
    model = load_model()
    files = generated_files(model)
    files[PAGE] = page_text(model)
    changed = []
    for name, text in files.items():
        path = ROOT / name
        if not path.exists() or path.read_text() != text:
            changed.append(name)
            if not options.check:
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(text)
    for name in changed:
        print(f"gen_swift: {'differs' if options.check else 'wrote'}: {name}", file=sys.stderr)
    return 1 if options.check and changed else 0


if __name__ == "__main__":
    sys.exit(main())
