"""Write the C adapters, R wrappers and manual pages of the R package from the C header.

Usage: python3 -I r/data-raw/gen_wrappers.py [--check | --readme]
Input: capi/include/ricemath_orbit.h and docs/pages/functions.md.
Output: r/src/calls.h, r/R/functions.R, r/NAMESPACE and r/man/*.Rd.
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
SKIP = {
    "rm_orbit_error_kind", "rm_orbit_error_kind_name", "rm_orbit_version",
    # Text and opaque-model arguments do not fit the flat numeric R wrappers.
    "rm_orbit_tle_checksum", "rm_orbit_parse_tle", "rm_orbit_sgp4_init", "rm_orbit_sgp4_propagate",
    # row ORBIT-RELATIVE-MOTION-R-FORTRAN adds it: the 11 relative-motion and low-thrust functions.
    "rm_orbit_constant_acceleration_time", "rm_orbit_constant_acceleration_time_f32",
    "rm_orbit_cw_propagate", "rm_orbit_cw_propagate_f32", "rm_orbit_cw_state_transition",
    "rm_orbit_cw_state_transition_f32", "rm_orbit_cw_two_impulse", "rm_orbit_cw_two_impulse_f32",
    "rm_orbit_edelbaum_delta_v", "rm_orbit_edelbaum_delta_v_f32", "rm_orbit_edelbaum_start_yaw",
    "rm_orbit_edelbaum_start_yaw_f32", "rm_orbit_ground_track_shift",
    "rm_orbit_ground_track_shift_f32", "rm_orbit_hill_drift_per_orbit",
    "rm_orbit_hill_drift_per_orbit_f32", "rm_orbit_hill_drift_rate",
    "rm_orbit_hill_drift_rate_f32", "rm_orbit_oberth_excess_speed",
    "rm_orbit_oberth_excess_speed_f32", "rm_orbit_repeat_ground_track_semi_major_axis",
    "rm_orbit_repeat_ground_track_semi_major_axis_f32",
}
PROPAGATE: set = set()
INT_RANGE = {"uint32_t": (0, 4294967295), "int32_t": (-2147483648, 2147483647)}
FIELD_RE = re.compile(
    r"\*\*(In plain words|Inputs|Result|It fails when|Method|More detail|How it fits):\*\*"
)


def read_header() -> tuple[dict, dict]:
    """Return the struct table and the function list of the header."""
    text = (ROOT / "capi/include/ricemath_orbit.h").read_text()
    structs = {}
    for body, name in re.findall(r"typedef struct \{(.*?)\} (rm_orbit_\w+);", text):
        fields = []
        for ctype, fname, count in re.findall(r"(\w+) (\w+)(?:\[(\d+)\])?;", body):
            fields.append((ctype, fname, int(count) if count else 1))
        structs[name] = fields
    functions = {}
    for name, args in re.findall(r"^int32_t (rm_orbit_\w+)\((.*)\);$", text, re.MULTILINE):
        if name not in SKIP:
            functions[name] = [a.strip() for a in args.split(",")]
    return structs, functions


def read_propagate() -> set:
    """Return the base names that have a `_propagate` export in the uncertainty header."""
    text = (ROOT / "capi/include/ricemath_orbit_uncertain.h").read_text()
    return set(re.findall(r"^int32_t rm_orbit_(\w+)_propagate\(", text, re.MULTILINE))


def p_adapter(name: str, prec: str, n_in: int, n_out: int, has_revs: bool) -> str:
    """Write one C adapter for a `_propagate` export; the f32 form converts the buffers."""
    revs = "revs, " if has_revs else ""
    head = (f"static int32_t p{prec[1:]}_{name}(const double *v, const double *s, const double *c, "
            "uint32_t revs, double *ov, double *os, int32_t *on, double *og, "
            "rm_orbit_error_detail *d)\n{")
    if prec == "f64":
        return "\n".join([head, "    (void)revs;",
                          (f"    return rm_orbit_{name}_propagate("
                           f"v, s, c, {revs}ov, os, on, og, d);"),
                           "}", ""])
    return "\n".join([
        head, "    (void)revs;",
        (f"    float fv[{n_in}], fs[{n_in}], fc[{n_in * n_in}], fov[{n_out}], fos[{n_out}], "
         f"fog[{n_out * n_in}];"),
        "    int32_t st;",
        f"    for (int k = 0; k < {n_in}; k++) {{",
        "        fv[k] = (float)v[k];",
        "        fs[k] = (float)s[k];",
        "    }",
        "    if (c != NULL) {",
        f"        for (int k = 0; k < {n_in * n_in}; k++) {{",
        "            fc[k] = (float)c[k];",
        "        }",
        "    }",
        (f"    st = rm_orbit_{name}_propagate_f32(fv, fs, c != NULL ? fc : NULL, "
         f"{revs}fov, fos, on, fog, d);"),
        "    if (st == 0) {",
        f"        for (int k = 0; k < {n_out}; k++) {{",
        "            ov[k] = (double)fov[k];",
        "            os[k] = (double)fos[k];",
        "        }",
        f"        for (int k = 0; k < {n_out * n_in}; k++) {{",
        "            og[k] = (double)fog[k];",
        "        }",
        "    }",
        "    return st;",
        "}", ""])


def parse_args(raw: list, structs: dict) -> tuple[list, dict]:
    """Turn declaration strings into argument records and the output record."""
    args = []
    for item in raw[:-2]:
        match = re.fullmatch(r"(const )?(\w+) (\*)?(\w+)", item)
        ctype, star, name = match.group(2), match.group(3), match.group(4)
        if star and ctype in ("double", "float"):
            args.append({"name": name, "kind": "vector", "ctype": ctype, "size": 3})
        elif star:
            size = sum(c for _, _, c in structs[ctype])
            args.append({"name": name, "kind": "struct", "ctype": ctype, "size": size})
        else:
            kind = "scalar" if ctype in ("double", "float") else ctype
            args.append({"name": name, "kind": kind, "ctype": ctype, "size": 1})
    out = re.fullmatch(r"(\w+) \*out", raw[-2]).group(1)
    if out in ("double", "float"):
        outrec = {"ctype": out, "shape": "scalar", "size": 1, "fields": [], "sizes": []}
    else:
        fields = structs[out]
        shape = "named"
        if out.startswith("rm_orbit_vector"):
            shape = "vector"
        elif any(count > 1 for _, _, count in fields):
            shape = "list"
        outrec = {"ctype": out, "shape": shape, "size": sum(c for _, _, c in fields),
                  "fields": [f for _, f, _ in fields], "sizes": [c for _, _, c in fields]}
    return args, outrec


def c_adapter(name: str, prec: str, args: list, outrec: dict) -> str:
    """Write one C adapter that reads flat doubles and writes flat doubles."""
    real = "float" if prec == "f32" else "double"
    lines = [(f"static int32_t c{prec[1:]}_{name}(const double *a, double *o, "
              "rm_orbit_error_detail *d)"), "{"]
    decl, load, call = [], [], []
    offset = 0
    for index, arg in enumerate(args):
        var = f"x{index}"
        if arg["kind"] == "scalar":
            call.append(f"({real})a[{offset}]")
        elif arg["kind"] in INT_RANGE:
            low, high = INT_RANGE[arg["kind"]]
            load.append(f'    if (!rmo_whole(a[{offset}], {low}.0, {high}.0)) '
                        f'return rmo_bad(d, {index}, "{arg["name"]}");')
            call.append(f"({arg['kind']})a[{offset}]")
        elif arg["kind"] == "vector":
            decl.append(f"    {real} {var}[3];")
            load.append(f"    RMO_LOAD({real}, {var}, a + {offset}, 3);")
            call.append(var)
        else:
            decl.append(f"    {arg['ctype']} {var};")
            load.append(f"    RMO_LOAD({real}, {var}, a + {offset}, {arg['size']});")
            call.append(f"&{var}")
        offset += arg["size"]
    if outrec["shape"] == "scalar":
        decl.append(f"    {real} y;")
        call.append("&y")
        store = "    o[0] = (double)y;"
    else:
        decl.append(f"    {outrec['ctype']} y;")
        call.append("&y")
        store = f"    RMO_STORE({real}, y, o, {outrec['size']});"
    call.append("d")
    lines += ["    int32_t st;", *decl, *load]
    lines.append(f"    st = rm_orbit_{name}{'_f32' if prec == 'f32' else ''}({', '.join(call)});")
    lines += ["    if (st == 0) {", "    " + store, "    }", "    return st;", "}", ""]
    return "\n".join(lines)


def build_model() -> tuple[list, dict]:
    """Pair each double function with its f32 twin and record the shapes."""
    structs, functions = read_header()
    model = []
    for full, raw in functions.items():
        if full.endswith("_f32"):
            continue
        name = full.removeprefix("rm_orbit_")
        args, outrec = parse_args(raw, structs)
        twin_args, twin_out = parse_args(functions[full + "_f32"], structs)
        assert [a["size"] for a in args] == [a["size"] for a in twin_args], name
        assert twin_out["size"] == outrec["size"], name
        model.append({"name": name, "args": args, "out": outrec, "twin": (twin_args, twin_out),
                      "structs": structs})
    return model, structs


def arg_fields(arg: dict, structs: dict) -> tuple[list, list]:
    """Return field names and sizes of a struct argument."""
    base = arg["ctype"].removesuffix("_f32")
    return [f for _, f, _ in structs[base]], [c for _, _, c in structs[base]]


def read_docs() -> dict:
    """Read the function sections of docs/pages/functions.md."""
    text = (ROOT / "docs/pages/functions.md").read_text()
    docs = {}
    for part in re.split(r"(?m)^### ", text)[1:]:
        heading, _, body = part.partition("\n")
        body = re.split(r"(?m)^## ", body)[0]
        pieces = FIELD_RE.split(body)
        record = {"raw": body}
        for label, value in zip(pieces[1::2], pieces[2::2], strict=True):
            record[label] = value.strip()
        docs[heading.strip("` ")] = record
    return docs


def rd_escape(text: str) -> str:
    """Escape text for an Rd file and turn backticks into code marks."""
    text = text.replace("\\", "\\\\").replace("%", "\\%").replace("{", "\\{").replace("}", "\\}")
    return re.sub(r"`([^`]+)`", r"\\code{\1}", text)


def r_code(entry: dict, structs: dict) -> str:
    """Write the R wrapper of one function (double and f32)."""
    names = [a["name"] for a in entry["args"]]
    out = entry["out"]
    pieces = []
    for index, arg in enumerate(entry["args"]):
        label = arg["name"]
        if arg["kind"] == "struct":
            fields, sizes = arg_fields(arg, structs)
            fl = ", ".join(f'"{f}"' for f in fields)
            sl = ", ".join(str(s) for s in sizes)
            pieces.append(f'.rmo_struct({label}, c({fl}), c({sl}), "{label}")')
        elif label == "direction":
            pieces.append(f".rmo_direction({label})")
        else:
            pieces.append(f'.rmo_num({label}, {arg["size"]}L, "{label}")')
        del index
    onames = ", ".join(f'"{f}"' for f in out["fields"]) or "character()"
    osizes = ", ".join(str(s) for s in out["sizes"]) or "integer()"
    out_text = f'"{out["shape"]}", c({onames}), c({osizes})'
    text = []
    kinds = []
    for arg in entry["args"]:
        if arg["kind"] == "struct":
            fields, sizes = arg_fields(arg, structs)
            kinds.append('list(kind = "struct", fields = c(' + ", ".join(f'"{f}"' for f in fields)
                         + "), sizes = c(" + ", ".join(str(z) for z in sizes) + "))")
        elif arg["kind"] in INT_RANGE or arg["name"] == "direction":
            kinds.append('list(kind = "int")')
        elif arg["kind"] == "vector":
            kinds.append('list(kind = "vector")')
        else:
            kinds.append('list(kind = "scalar")')
    quick = " || ".join(f"is.object({n}) || is.list({n})" if a["kind"] in ("vector", "struct")
                        else f"is.object({n})" for n, a in zip(names, entry["args"], strict=True))
    given = ", ".join(f"{n} = {n}" for n in names)
    mode = "TRUE" if entry["name"] in PROPAGATE else "FALSE"
    for suffix, flag in (("", "FALSE"), ("_f32", "TRUE")):
        full = entry["name"] + suffix
        guard = [f"  if ({quick}) {{",
                 f"    if (.rmo_any_u(list({', '.join(names)}))) {{",
                 f'      return(.rmo_measured("{entry["name"]}", {flag}, list({given}),',
                 f"        list({', '.join(kinds)}), {mode},",
                 f"        {out_text}))",
                 "    }", "  }"]
        text.extend((f"{full} <- function({', '.join(names)}) {{", *guard,
                     f'  .rmo_run("{entry["name"]}", {flag}, list(',
                     "    " + ",\n    ".join(pieces) + "),",
                     f"    {out_text})",
                     "}\n"))
    return "\n".join(text)


def spec_text(entry: dict, structs: dict) -> str:
    """Describe the flat layout of the arguments for the tests."""
    parts = []
    for arg in entry["args"]:
        if arg["kind"] == "struct":
            fields, sizes = arg_fields(arg, structs)
            fl = ", ".join(f'"{f}"' for f in fields)
            sl = ", ".join(str(s) for s in sizes)
            parts.append(f'list(kind = "struct", fields = c({fl}), sizes = c({sl}))')
        elif arg["kind"] == "vector":
            parts.append('list(kind = "vector")')
        else:
            parts.append('list(kind = "scalar")')
    return f'  {entry["name"]} = list(' + ", ".join(parts) + ")"


def rd_page(entry: dict, docs: dict) -> str:
    """Write the manual page of one function."""
    name = entry["name"]
    doc = docs.get(name, {})
    plain = doc.get("In plain words", name)
    title = plain.split(". ")[0].rstrip(".")
    names = [a["name"] for a in entry["args"]]
    items = {}
    for line in doc.get("Inputs", "").splitlines():
        match = re.match(r"- `(\w+)`: (.*)", line)
        if match:
            items[match.group(1)] = match.group(2)
    lines = [f"\\name{{{name}}}", f"\\alias{{{name}}}", f"\\alias{{{name}_f32}}",
             f"\\title{{{rd_escape(title)}}}",
             (f"\\description{{{rd_escape(plain)}\n\n"
              f"The function \\code{{{name}_f32}} does the same in single precision: "
              "it rounds each input to a 32-bit float and returns the result as a double.}"),
             f"\\usage{{\n{name}({', '.join(names)})\n{name}_f32({', '.join(names)})\n}}",
             "\\arguments{"]
    for arg in entry["args"]:
        text = items.get(arg["name"], "See the function page of the library.")
        lines.append(f"\\item{{{arg['name']}}}{{{rd_escape(text)}}}")
    lines.append("}")
    result = doc.get("Result", "The result of the calculation.")
    fails = doc.get("It fails when", "An input breaks its limits.")
    lines.extend((f"\\value{{{rd_escape(result)}}}",
                  (f"\\section{{Errors}}{{It fails when: {rd_escape(fails)} "
                   "The error has the class \\code{ricemath_orbit_error}.}"),
                  "\\examples{\n# See the README of the package for a complete example.\n}"))
    return "\n".join(lines) + "\n"


def generate() -> dict:
    """Return a map from path to text for every generated file."""
    global PROPAGATE
    PROPAGATE = read_propagate()
    model, structs = build_model()
    docs = read_docs()
    files = {}
    c_text = ["/* Generated by r/data-raw/gen_wrappers.py. Do not edit by hand. */", ""]
    table = []
    for entry in model:
        for prec in ("f64", "f32"):
            args, outrec = (entry["args"], entry["out"]) if prec == "f64" else entry["twin"]
            c_text.append(c_adapter(entry["name"], prec, args, outrec))
        n_in = sum(a["size"] for a in entry["args"])
        table.append(f'    {{"{entry["name"]}", {n_in}, {entry["out"]["size"]}, '
                     f'c64_{entry["name"]}, c32_{entry["name"]}}},')
    ptable = []
    for entry in model:
        if entry["name"] in PROPAGATE:
            n_in = sum(a["size"] for a in entry["args"] if a["kind"] not in INT_RANGE)
            revs = any(a["kind"] in INT_RANGE for a in entry["args"])
            n_out = entry["out"]["size"]
            for prec in ("f64", "f32"):
                c_text.append(p_adapter(entry["name"], prec, n_in, n_out, revs))
            ptable.append(f'    {{"{entry["name"]}", {n_in}, {n_out}, p64_{entry["name"]}, '
                          f'p32_{entry["name"]}}},')
    c_text.append("static const rmo_pentry rmo_ptable[] = {")
    c_text += [*ptable, "    {NULL, 0, 0, NULL, NULL}", "};", ""]
    c_text.append("static const rmo_entry rmo_table[] = {")
    c_text += [*table, "    {NULL, 0, 0, NULL, NULL}", "};", ""]
    files["r/src/calls.h"] = "\n".join(c_text)
    r_text = ["# Generated by r/data-raw/gen_wrappers.py. Do not edit by hand.", ""]
    r_text += [r_code(e, structs) for e in model]
    specs = ",\n".join(spec_text(e, structs) for e in model)
    r_text.append(f".rmo_specs <- list(\n{specs}\n)\n")
    files["r/R/functions.R"] = "\n".join(r_text)
    exports = [e["name"] + s for e in model for s in ("", "_f32")]
    ns = ["# Generated by r/data-raw/gen_wrappers.py. Do not edit by hand.",
          'useDynLib(ricemathorbit, .registration = TRUE, .fixes = "C_")',
          "export(orbit_version, error_kind, error_kind_name)"]
    ns += [f"export({n})" for n in exports]
    files["r/NAMESPACE"] = "\n".join(ns) + "\n"
    for entry in model:
        files[f"r/man/{entry['name']}.Rd"] = rd_page(entry, docs)
    sections = []
    for entry in model:
        name, doc = entry["name"], docs[entry["name"]]
        names = ", ".join(a["name"] for a in entry["args"])
        sections.append("\n".join([
            f"### {name}\n", f"**In plain words:** {doc['In plain words']}\n",
            f"**R call:** `{name}({names})`; the single-precision form is `{name}_f32`.\n",
            f"**Inputs:**\n\n{doc['Inputs']}\n", f"**Result:** {doc['Result']}\n",
            f"**It fails when:** {doc['It fails when']}\n"]))
    files["r/data-raw/readme_functions.md"] = "\n".join(sections)
    return files


def main() -> int:
    """Write the files, check them, or print the function sections."""
    files = generate()
    if sys.argv[1:] == ["--readme"]:
        sys.stdout.write(files["r/data-raw/readme_functions.md"])
        return 0
    files.pop("r/data-raw/readme_functions.md")
    if sys.argv[1:] == ["--check"]:
        bad = [p for p, t in files.items()
               if not (ROOT / p).exists() or (ROOT / p).read_text() != t]
        for path in bad:
            print(f"gen_wrappers: out of date: {path}", file=sys.stderr)
        return int(bool(bad))
    for path, text in files.items():
        target = ROOT / path
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(text)
    return 0


if __name__ == "__main__":
    sys.exit(main())
