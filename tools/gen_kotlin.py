"""Write the Kotlin wrapper files and the function table of the Kotlin page from the Java sources.

Run `python3 tools/gen_kotlin.py` to write the files. Run it with `--check` to compare them:
a difference is an error. Only the Python standard library is used.
"""

import pathlib
import re
import sys
from dataclasses import dataclass

ROOT = pathlib.Path(__file__).resolve().parent.parent
JAVA_DIR = ROOT / "java/src/main/java/com/ricemath/orbit"
KOTLIN_DIR = ROOT / "kotlin/src/main/kotlin/com/ricemath/orbit/kotlin"
PAGE = ROOT / "kotlin/README.md"
FUNCTIONS_PAGE = ROOT / "docs/pages/functions.md"
BEGIN = "<!-- functions:begin -->"
END = "<!-- functions:end -->"
HEADER = "// DO NOT EDIT. Written by tools/gen_kotlin.py from the Java sources.\n"
TOP_TYPES = ("Direction", "ErrorKind", "Measured", "OrbitException", "UncertainResult")
PRIMITIVES = {"double": "Double", "float": "Float", "int": "Int", "long": "Long",
              "boolean": "Boolean", "String": "String", "void": "Unit", "byte": "Byte"}
KEYWORDS = frozenset({
    "as", "break", "class", "continue", "do", "else", "false", "for", "fun", "if", "in",
    "interface", "is", "null", "object", "package", "return", "super", "this", "throw", "true",
    "try", "typealias", "typeof", "val", "var", "when", "while",
})
METHOD = re.compile(
    r"/\*\*((?:(?!\*/).)*?)\*/\s*(?:@\w+(?:\([^)]*\))?\s*)*"
    r"public static ([\w.<>\[\]]+) (\w+)\(([^)]*)\)\s*(?:throws [\w., ]+)?\{",
    re.DOTALL,
)
PLAIN = re.compile(r"\*\*In plain words:\*\*[ \t]*(?:\n)?([^\n]+(?:\n(?!\n|\*\*)[^\n]+)*)")


@dataclass(frozen=True)
class Method:
    """One public static method of the Java class `Orbit`."""

    name: str
    returns: str
    params: tuple[tuple[str, str], ...]
    doc: str


def kt_type(java: str) -> str:
    """Give the Kotlin type of a Java type."""
    if java.endswith("[]"):
        inner = java[:-2]
        if inner in ("double", "float", "int", "long"):
            return PRIMITIVES[inner] + "Array"
        return f"Array<{kt_type(inner)}>"
    return PRIMITIVES.get(java, java.removeprefix("Orbit."))


def clean_doc(raw: str) -> list[str]:
    """Turn a Javadoc body into KDoc lines."""
    lines = [re.sub(r"^\s*\*\s?", "", line).rstrip() for line in raw.strip().splitlines()]
    text = "\n".join(lines)
    text = re.sub(r"\{@(?:code|link|linkplain) ([^}]*)\}", r"`\1`", text)
    text = re.sub(r"</?\w+>", "", text)
    return [line.replace("*/", "* /") for line in text.splitlines()]


def split_params(text: str) -> tuple[tuple[str, str], ...]:
    """Split a Java parameter list into (type, name) pairs."""
    out = []
    for part in (p.strip() for p in text.split(",")):
        if part:
            words = part.replace("final ", "").split()
            out.append((words[0], words[1]))
    return tuple(out)


def read_methods() -> list[Method]:
    """Read the public static methods of Orbit.java in file order."""
    source = (JAVA_DIR / "Orbit.java").read_text(encoding="utf-8")
    return [Method(m.group(3), m.group(2), split_params(m.group(4)), m.group(1))
            for m in METHOD.finditer(source)]


def read_nested_types() -> list[str]:
    """Read the names of the nested records and classes of Orbit.java."""
    source = (JAVA_DIR / "Orbit.java").read_text(encoding="utf-8")
    names = re.findall(r"^    public (?:static final )?(?:record|class) (\w+)", source,
                       re.MULTILINE)
    return sorted(set(names))


def param_name(name: str) -> str:
    """Escape a Kotlin keyword used as a parameter name."""
    return f"`{name}`" if name in KEYWORDS else name


def default_for(kind: str, name: str, *, last: bool) -> str:
    """Give the default value text of a parameter, or an empty text."""
    if name == "mu" and last:
        return {"Double": " = EARTH_MU", "Float": " = EARTH_MU_F32"}.get(kind, "")
    if kind == "Direction":
        return " = Direction.PROGRADE"
    return ""


def render_method(method: Method) -> list[str]:
    """Render one wrapper function with its KDoc."""
    lines = ["/**"] + [f" * {d}".rstrip() for d in clean_doc(method.doc)] + [" */"]
    params = []
    for index, (java, name) in enumerate(method.params):
        kind = kt_type(java)
        last = index == len(method.params) - 1
        params.append(f"{param_name(name)}: {kind}{default_for(kind, name, last=last)}")
    args = ", ".join(param_name(n) for _, n in method.params)
    ret = kt_type(method.returns)
    suffix = "" if ret == "Unit" else f": {ret}"
    lines.append(f"fun {method.name}({', '.join(params)}){suffix} = "
                 f"JavaOrbit.{method.name}({args})")
    return lines


def render_orbit(methods: list[Method]) -> str:
    """Render Orbit.kt."""
    out = [HEADER, "package com.ricemath.orbit.kotlin\n",
           "import com.ricemath.orbit.Orbit as JavaOrbit\n"]
    out.extend("\n".join(render_method(method)) + "\n" for method in methods)
    return "\n".join(out)


def render_types() -> str:
    """Render Types.kt."""
    out = [HEADER, "package com.ricemath.orbit.kotlin\n",
           "/** The gravity constant of the Earth in km^3/s^2: the default of `mu`. */",
           "const val EARTH_MU: Double = 398600.4418\n",
           "/** The gravity constant of the Earth in km^3/s^2, as a `Float`. */",
           "const val EARTH_MU_F32: Float = 398600.4418f\n"]
    out.extend(f"typealias {name} = com.ricemath.orbit.{name}" for name in TOP_TYPES)
    out.extend(f"typealias {name} = com.ricemath.orbit.Orbit.{name}"
               for name in read_nested_types())
    return "\n".join(out) + "\n"


def camel(snake: str) -> str:
    """Change snake_case to lowerCamelCase."""
    first, *rest = snake.split("_")
    return first + "".join(p[:1].upper() + p[1:] for p in rest)


def reference_sections() -> dict[str, str]:
    """Read the sections of the shared function page, keyed by the lowerCamelCase name."""
    text = FUNCTIONS_PAGE.read_text(encoding="utf-8")
    text = re.sub(r"(?ms)^```[^\n]*\n.*?^```[^\n]*$", "", text)
    parts = re.split(r"(?m)^### (.+)\n", text)
    return {camel(h.strip("` ")): b for h, b in zip(parts[1::2], parts[2::2], strict=True)}


def field_lines(body: str) -> tuple[list[str], str]:
    """Read the input lines and the result text of a function section."""
    block = re.search(r"\*\*Inputs:\*\*\n\n((?:- [^\n]*\n)+)", body)
    inputs = []
    for line in (block.group(1).splitlines() if block else []):
        match = re.match(r"- `(\w+)`: ([^;.]*)", line)
        if match:
            inputs.append(f"`{camel(match.group(1))}` ({match.group(2).strip()})")
    result = re.search(r"\*\*Result:\*\* ([^\n]*)", body)
    return inputs, (result.group(1).rstrip(".") if result else "")


def form_names(methods: list[Method], name: str) -> str:
    """Name the forms of one function: `Double`, `Float`, `Measured`, `propagate`."""
    forms = []
    for method in methods:
        if method.name == name:
            text = method.returns + " ".join(t for t, _ in method.params)
            forms.append("Measured" if "Measured" in text
                         else "Float" if "float" in text or "F32" in text else "Double")
    if any(m.name == name + "Propagate" for m in methods):
        forms.append("Propagate")
    return ", ".join(dict.fromkeys(forms)) or "Double"


def extra_rows(methods: list[Method], documented: set[str]) -> list[str]:
    """Render a table line for each wrapped function that the shared page does not describe."""
    rows = []
    seen = documented.copy()
    for method in methods:
        name = method.name
        if name in seen or name.removesuffix("Propagate") in documented:
            continue
        seen.add(name)
        inputs = "; ".join(f"`{n}` ({kt_type(t)})" for t, n in method.params if t != "Orbit")
        rows.append(f"| `{name}` | {form_names(methods, name)} | {inputs or 'none'} | "
                    f"{kt_type(method.returns)} |")
    return rows


def render_page_block(methods: list[Method]) -> str:
    """Render the function table and the function sections of the page."""
    names = {m.name for m in methods}
    sections = reference_sections()
    rows = ["| Function | Forms | Inputs, with units | Result, with unit |",
            "| --- | --- | --- | --- |"]
    detail = []
    omitted = []
    for name, body in sections.items():
        if name not in names:
            omitted.append(name)
            continue
        inputs, result = field_lines(body)
        plain = PLAIN.search(body)
        rows.append(f"| `{name}` | {form_names(methods, name)} | "
                    f"{'; '.join(inputs) or 'none'} | {result} |")
        words = plain.group(1).strip() if plain else ""
        detail.append(f"### {name}\n\n**In plain words:** {words}")
    rows.extend(extra_rows(methods, set(sections)))
    tail = [f"Not in this language: {', '.join(omitted)}"] if omitted else []
    return "\n".join([BEGIN, "", *rows, "", *tail, "", "\n\n".join(detail), "", END])


def render_page(methods: list[Method]) -> str:
    """Render the page with the block between the markers replaced."""
    text = PAGE.read_text(encoding="utf-8")
    start = text.index(BEGIN)
    stop = text.index(END) + len(END)
    return text[:start] + render_page_block(methods) + text[stop:]


def outputs() -> dict[pathlib.Path, str]:
    """Give each generated file with its text."""
    methods = read_methods()
    return {
        KOTLIN_DIR / "Orbit.kt": render_orbit(methods),
        KOTLIN_DIR / "Types.kt": render_types(),
        PAGE: render_page(methods),
    }


def main(argv: list[str]) -> int:
    """Write the files, or compare them with `--check`."""
    check = argv == ["--check"]
    status = 0
    for path, text in outputs().items():
        current = path.read_text(encoding="utf-8") if path.exists() else None
        if current == text:
            continue
        if check:
            message = f"gen_kotlin: {path.relative_to(ROOT)} is not up to date"
            print(message, file=sys.stderr)
            status = 1
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    return status


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
