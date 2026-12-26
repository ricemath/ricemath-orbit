"""Generate the MATLAB bindings from the C declarations (standard library only)."""

import argparse
import difflib
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DEST = ROOT / "matlab/generated"
COPYRIGHT = "Copyright (c) 2026 Kevin J. Rice"
# The first 55 names are the public header at b32964dacb69.
# The last 11 are relative motion and low thrust.
NAMES = [
    "true_from_eccentric", "eccentric_from_true", "mean_from_eccentric", "true_from_hyperbolic",
    "hyperbolic_from_true", "mean_from_hyperbolic", "eccentric_from_mean",
    "hyperbolic_from_mean", "true_from_parabolic_mean", "parabolic_mean_from_true",
    "true_from_mean", "stumpff_c2", "stumpff_c3", "classical_to_state", "state_to_classical",
    "equinoctial_to_state", "state_to_equinoctial", "classical_to_equinoctial",
    "equinoctial_to_classical", "propagate", "j2_rates", "hohmann", "bielliptic",
    "plane_change", "combined_plane_change", "universal_anomaly", "sun_synchronous_inclination",
    "nodal_period", "apsidal_period", "sun_synchronous_semi_major_axis", "time_of_flight",
    "true_at_time", "departure_delta_v", "rendezvous_phase_angle", "phasing",
    "flight_path_angle", "radius_at_true", "speed_at_true", "true_at_radius",
    "mean_longitude_from_true", "eccentric_longitude_from_mean", "true_longitude_from_mean",
    "propagate_j2_secular", "add", "sub", "scale", "dot", "cross", "norm",
    "classical_to_delaunay", "delaunay_to_classical", "lambert_multi", "lambert_min_energy",
    "lambert_parabolic_time", "lambert", "lambert_izzo", "lambert_izzo_multi",
    "cr3bp_mass_ratio", "cr3bp_angular_rate", "cr3bp_time_to_si", "cr3bp_time_from_si",
    "cr3bp_to_si", "cr3bp_from_si", "cr3bp_acceleration", "jacobi_constant",
    "lagrange_points", "state_transition_matrix", "propagate_covariance",
    "propagate_covariance_with_noise",
    "hill_drift_per_orbit", "hill_drift_rate", "edelbaum_delta_v", "edelbaum_start_yaw",
    "constant_acceleration_time", "oberth_excess_speed", "ground_track_shift",
    "cw_state_transition", "cw_propagate", "cw_two_impulse",
    "repeat_ground_track_semi_major_axis",
]
# Functions whose result is a plain array of more than one number (row by row in C).
WIDE_RESULT = {"cw_state_transition": 36}
HAND_WRITTEN = [
    ("tle_checksum", "line",
     ("Input: one TLE line, a char row. "
     "Output: the checksum digit 0 to 9 (modulo 10 sum), a double.")),
    ("parse_tle", "line1, line2",
     ("Inputs: the two TLE lines, char rows. "
     "Output: scalar struct of the C field names; angles degrees.")),
    ("sgp4_init", "tle, gravity",
     ("Inputs: a parse_tle struct; gravity 0 (WGS-72) or 1 (WGS-84). "
     "Output: struct with uint64 words.")),
]


def fields(kind: str, structs: dict) -> list:
    """Expand a C value into its named numeric fields."""
    return structs.get(kind, [("", 3 if kind.startswith("const ") else 1)])


def invocation(args: list, structs: dict, *, single: bool) -> tuple[str, list]:
    """Emit one typed call without relying on C struct layout."""
    suffix, real = ("_f32", "float") if single else ("", "double")
    lines, actual, offset = [], [], 0
    for index, (kind, _) in enumerate(args):
        base = kind.replace("const ", "").replace("*", "").strip()
        ctype = base + suffix if base in structs else real if base == "double" else base
        vector = kind.startswith("const double")
        lines.append(f"{ctype} a{index}" + ("[3];" if vector else ";"))
        for field, width in fields(base if not vector else kind, structs):
            for component in range(width):
                target = f"a{index}" + (f".{field}" if field else "")
                target += f"[{component}]" if width > 1 else ""
                value = f"in[{offset}]"
                if base in {"uint32_t", "int32_t"}:
                    value = f"integer_value({value}, {'1' if base == 'uint32_t' else '0'})"
                cast = ctype if base not in structs else real
                value = f"({cast}){value}" if cast != "double" else value
                lines.append(f"{target} = {value};")
                offset += 1
        actual.append(f"&a{index}" if base in structs else f"a{index}")
    return "\n".join(lines), actual


def binding(name: str, declarations: list, structs: dict) -> str:
    """Emit channel metadata and both precision routes for a function."""
    inputs, output = declarations[:-2], declarations[-2][0].replace("*", "").strip()
    chunks = []
    for single in (False, True):
        suffix = "_f32" if single else ""
        code, actual = invocation(inputs, structs, single=single)
        ctype = output + suffix if output in structs else "float" if single else "double"
        wide = WIDE_RESULT.get(name, 0)
        chunks.append(f"static int32_t call_{name}{suffix}(const double *in, double *out, "
                      f"rm_orbit_error_detail *detail) {{\n{code}\n{ctype} result"
                      f"{f'[{wide}]' if wide else ''};\n"
                      f"int32_t status = rm_orbit_{name}{suffix}"
                      f"({', '.join([*actual, 'result' if wide else '&result', 'detail'])});")
        chunks.append("if (status == 0) {")
        offset = 0
        for field, width in ([("", wide)] if wide else fields(output, structs)):
            for component in range(width):
                value = "result" + (f".{field}" if field else "")
                value += f"[{component}]" if width > 1 else ""
                cast = "(double)" if single else ""
                chunks.append(f"out[{offset}] = {cast}{value};")
                offset += 1
        chunks.append("}\nreturn status;\n}")
    channels = []
    for index, (kind, _) in enumerate(inputs):
        for field, width in fields(kind.replace("const ", "").replace("*", "").strip()
                                   if "rm_orbit_" in kind else kind, structs):
            channels.append(f'{{{index}, "{field}", {width}}}')
    outs = [f'{{0, "{field}", {width}}}'
            for field, width in ([("", wide)] if wide else fields(output, structs))]
    chunks.append(f'static const ChannelSpec in_{name}[] = {{{", ".join(channels)}}};\n'
                  f'static const ChannelSpec out_{name}[] = {{{", ".join(outs)}}};')
    return "\n".join(chunks)


def measured_wrappers(name: str, args: list, structs: dict) -> tuple[str, int]:
    """Emit the flat measured calls (both precisions) and the input labels of one function."""
    inputs = args[:-2]
    revs = next((i for i, (_, arg) in enumerate(inputs) if arg == "revs"), -1)
    labels = []
    for index, (kind, arg) in enumerate(inputs):
        if index == revs:
            continue
        base = kind.replace("const ", "").replace("*", "").strip()
        if base in structs:
            labels += [f'"{arg}.{field}"' for field, _ in structs[base]]
        else:
            labels.append(f'"{arg}"')
    extra = "(uint32_t)revs, " if revs >= 0 else ""
    chunks = [f"static const char *const mlab_{name}[] = {{{', '.join(labels)}}};",
              (f"static int32_t mcall_{name}(const double *v, const double *u, double revs, "
               "double *ov, double *ou, int32_t *note, double *grad, "
               "rm_orbit_error_detail *detail) {\n(void)revs;\n"
               f"return rm_orbit_{name}_propagate(v, u, NULL, "
               f"{extra}ov, ou, note, grad, detail);\n}}")]
    chunks.append(f"static int32_t mcall_{name}_f32(const double *v, const double *u, double revs, "
                  "double *ov, double *ou, int32_t *note, double *grad, "
                  "rm_orbit_error_detail *detail) {\n(void)revs;\n"
                  "float fv[16] = {0}, fu[16] = {0}, fo[8] = {0}, fs[8] = {0}, fg[128] = {0};\n"
                  f"for (size_t k = 0; k < {len(labels)}; ++k) {{ "
                  f"fv[k] = (float)v[k]; fu[k] = (float)u[k]; }}\n"
                  f"int32_t status = rm_orbit_{name}_propagate_f32(fv, fu, NULL, "
                  f"{extra}fo, fs, note, fg, detail);\n"
                  "if (status == 0) {\n"
                  "for (size_t k = 0; k < 8; ++k) { "
                  "ov[k] = (double)fo[k]; ou[k] = (double)fs[k]; }\n"
                  "for (size_t k = 0; k < 128; ++k) { grad[k] = (double)fg[k]; }\n"
                  "}\nreturn status;\n}")
    return "\n".join(chunks), revs


def generate() -> dict:
    """Build every generated artifact in memory."""
    header = (ROOT / "capi/include/ricemath_orbit.h").read_text()
    structs = {name: [(field, int(size) if size else 1) for field, size in
                     re.findall(r"double (\w+)(?:\[(\d+)\])?;", body)]
               for body, name in re.findall(r"typedef struct \{ ([^}]+) \} (\w+);", header)
               if "double " in body}
    functions = {name: [tuple(part.strip().rsplit(" ", 1)) for part in args.split(", ")]
                 for name, args in re.findall(r"int32_t rm_orbit_(\w+)\(([^;]+)\);", header)}
    functions = {name: [(kind + (" *" if arg.startswith("*") else ""), arg.lstrip("*"))
                        for kind, arg in functions[name]] for name in NAMES}
    uncertain = (ROOT / "capi/include/ricemath_orbit_uncertain.h").read_text()
    measured = set(re.findall(r"int32_t rm_orbit_(\w+)_propagate\(", uncertain))
    revs_of = {}
    table = ["/* Generated by tools/matlab/gen_mex.py; do not edit. */"]
    files = {"miss_hit.cfg": "enable: false\n"}
    for name, args in functions.items():
        table.append(binding(name, args, structs))
        if name in measured:
            text, revs_of[name] = measured_wrappers(name, args, structs)
            table.append(text)
        params = ", ".join(arg for _, arg in args[:-2])
        files[f"+ricemath/+orbit/{name}.m"] = (
            f"function [result, err] = {name}({params})\n    % {name.upper()} C library {name}.\n"
            f"    % Usage: result = ricemath.orbit.{name}({params})\n"
            f"    % Inputs: {params}. Real single/double arrays; singleton broadcasting.\n"
            "    % Units: lengths L, times t, mu L^3/t^2, angles radians, rates radians/t.\n"
            "    % Vectors: 3-by-... arrays. Struct inputs: scalar structs of arrays.\n"
            "    % Output: numeric array or struct retaining the C field names and input shape.\n"
            + ("    % Measured: scalar structs with value and std_dev may replace numbers; "
               "the result\n"
               "    % is a struct with value, std_dev and gradient (see docs/matlab.md).\n"
               if name in measured else "") +
            "    % Errors: ricemath:orbit:<C kind name>, with C detail field and reason.\n"
            f"    % {COPYRIGHT}\n"
            f"    [result, err] = ricemath_orbit_call(nargout, '{name}', {params});\nend\n")
    table.append("static const Binding bindings[] = {")
    for name, args in functions.items():
        tail = (f", mcall_{name}, mcall_{name}_f32, {revs_of[name] + 1}, mlab_{name}"
                if name in measured else ", NULL, NULL, 0, NULL")
        table.append(f'{{"{name}", {len(args)-2}, in_{name}, COUNT(in_{name}), '
                     f'out_{name}, COUNT(out_{name}), call_{name}, call_{name}_f32{tail}}},')
    table.append("};\n")
    files["ricemath_orbit_mex_table.h"] = "\n".join(table)
    # Text and record functions: the C code of matlab/src/mex_tle.h is written by hand.
    for name, params, note in HAND_WRITTEN:
        files[f"+ricemath/+orbit/{name}.m"] = (
            f"function [result, err] = {name}({params})\n    % {name.upper()} C library {name}.\n"
            f"    % Usage: result = ricemath.orbit.{name}({params})\n    % {note}\n"
            "    % Errors: ricemath:orbit:<C kind name>, with C detail field and reason.\n"
            f"    % {COPYRIGHT}\n"
            f"    [result, err] = ricemath_orbit_call(nargout, '{name}', {params});\nend\n")
    files["+ricemath/+orbit/version.m"] = (
        "function [result, err] = version()\n    % VERSION Return the C library version.\n"
        f"    % {COPYRIGHT}\n    [result, err] = ricemath_orbit_call(nargout, 'version');\nend\n")
    return files


def main() -> int:
    """Write outputs, list names, or report all differences without writing."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--list", action="store_true")
    options = parser.parse_args()
    if options.list:
        print("\n".join([*NAMES, *(row[0] for row in HAND_WRITTEN), "version"]))
        return 0
    files = generate()
    present = {str(path.relative_to(DEST)) for path in DEST.rglob("*") if path.is_file()}
    different = False
    for name in sorted(files.keys() | present):
        path = DEST / name
        old, new = path.read_text() if path.exists() else "", files.get(name, "")
        if old == new and name in files:
            continue
        different = True
        if options.check:
            print(f"generated file differs: {name}")
            print("".join(difflib.unified_diff(old.splitlines(keepends=True),
                                             new.splitlines(keepends=True),
                                             fromfile=name, tofile=f"generated/{name}")))
        elif name not in files:
            parser.error(f"stale generated file: {name}")
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(new)
    return int(options.check and different)


if __name__ == "__main__":
    raise SystemExit(main())
