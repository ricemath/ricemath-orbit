"""Write the JavaScript and module text of the three-body and covariance functions.

Reads docs/pages/functions.md (canonical text); runs the examples with the built
module (target/wasm/ricemath_orbit_wasm.wasm) to get their output. Run from the repository root.
"""
import json
import re
import subprocess
from pathlib import Path

ROOT = Path.cwd()
funcs = (ROOT / "docs/pages/functions.md").read_text()
M = "0.01215058560962404"
ST = "{ r: [0.8, 0.1, 0.05], v: [0, 0.2, 0] }"
ORB = "{ r: [7000, 0, 0], v: [0, 7.5, 1] }"
COV = "Array.from({ length: 6 }, (_, i) => Array.from({ length: 6 }, (_, j) => (i === j ? 1e-6 : 0)))"
# rust name: (number, member, call args, example expression, unit list)
F = {
    "cr3bp_mass_ratio": (62, "cr3bpMassRatio", "m1, m2", "f64.cr3bpMassRatio(5.972e24, 7.342e22)", "m1, m2"),
    "cr3bp_acceleration": (63, "cr3bpAcceleration", "r, v, m", f"f64.cr3bpAcceleration([0.8, 0.1, 0.05], [0, 0.2, 0], {M})", "r (x, y, z), v (x, y, z), m"),
    "jacobi_constant": (64, "jacobiConstant", "r, v, m", f"f64.jacobiConstant([0.8, 0.1, 0.05], [0, 0.2, 0], {M})", "r (x, y, z), v (x, y, z), m"),
    "lagrange_points": (65, "lagrangePoints", "m", f"f64.lagrangePoints({M})", "m"),
    "cr3bp_angular_rate": (66, "cr3bpAngularRate", "mu_total, a", "f64.cr3bpAngularRate(4.035032e14, 3.844e8)", "mu_total, a"),
    "cr3bp_to_si": (67, "cr3bpToSi", "state, a, n", f"f64.cr3bpToSi({ST}, 3.844e8, 2.665e-6)", "state (r, v), a, n"),
    "cr3bp_from_si": (68, "cr3bpFromSi", "state, a, n", "f64.cr3bpFromSi({ r: [3.0752e8, 3.844e7, 1.922e7], v: [0, 204.9, 0] }, 3.844e8, 2.665e-6)", "state (r, v), a, n"),
    "cr3bp_time_to_si": (69, "cr3bpTimeToSi", "t, n", "f64.cr3bpTimeToSi(6.283185307179586, 2.665e-6)", "t, n"),
    "cr3bp_time_from_si": (70, "cr3bpTimeFromSi", "t, n", "f64.cr3bpTimeFromSi(2.358e6, 2.665e-6)", "t, n"),
    "state_transition_matrix": (71, "stateTransitionMatrix", "state, dt, mu", f"f64.stateTransitionMatrix({ORB}, 600, 398600.4418)[3][4]", "state (r, v), dt, mu"),
    "propagate_covariance": (72, "propagateCovariance", "state, cov, dt, mu", f"f64.propagateCovariance({ORB}, {COV}, 600, 398600.4418)[0][0]", "state (r, v), cov (36 values, by rows), dt, mu"),
    "propagate_covariance_with_noise": (73, "propagateCovarianceWithNoise", "state, cov, noise, dt, mu", f"f64.propagateCovarianceWithNoise({ORB}, {COV}, {COV}, 600, 398600.4418)[0][0]", "state (r, v), cov (36 values), noise (36 values), dt, mu"),
}


def sec(name):
    return re.search(r"(?ms)^### %s\n(.*?)(?=^### |^## )" % name, funcs).group(1)


def field(b, label):
    return re.search(r"(?ms)^\*\*%s:\*\* (.*?)(?=\n\n|\Z)" % re.escape(label), b).group(1).strip()


# harvest example outputs
js = "import { readFileSync } from 'node:fs';\nimport { load } from './wasm/js/orbit.js';\n"
js += "const m = await load(readFileSync('target/wasm/ricemath_orbit_wasm.wasm'));\nconst f64 = m.f64;\nconst out = {};\n"
for k, v in F.items():
    js += f"out['{k}'] = JSON.stringify({v[3]});\n"
js += "console.log(JSON.stringify(out));\n"
tmp = ROOT / "wasm/tests/zz_harvest.mjs"
tmp.write_text(js.replace("./wasm/js/orbit.js", "../js/orbit.js"))
res = subprocess.run(["node", str(tmp)], cwd=ROOT, capture_output=True, text=True)
subprocess.run(["git", "clean", "-fq", str(tmp)], cwd=ROOT)
outs = json.loads(res.stdout)

sections = ""
for k, (num, member, args, expr, _) in F.items():
    b = sec(k)
    rows = ""
    for name, text in re.findall(r"(?m)^- `([^`]+)`: (.*)$", b.split("**Inputs:**", 1)[1].split("**Result:**", 1)[0]):
        meaning, _, limits = text.partition("; ")
        rows += "| `%s` | %s | see meaning | %s | %s |\n" % (name, "number" if name not in ("r", "v", "state", "cov", "noise") else ("record" if name == "state" else "array"), meaning, limits or "-")
    sections += (
        "### `%s`\n\n**In plain words:** %s\n\n**Call:** `f64.%s(%s)`, or `f32.%s(%s)`\n\n**Inputs:**\n\n"
        "| Name | Type | Unit | Meaning | Limits |\n|------|------|------|---------|--------|\n%s\n"
        "**Result:** %s\n\n**Errors:** It throws `OrbitError` when this happens: %s The `code` is `invalid_input` when an input is outside its limits and `no_value` for a result that is not finite.\n\n"
        "**Example:**\n\n```js\nconsole.log(JSON.stringify(%s));\n```\n\n```text\n%s\n```\n\n**Method:** %s\n\n"
        "**Single precision:** `f32.%s` takes the same arguments. The module rounds each input to `f32` and calculates in `f32`.\n\n"
    ) % (member, field(b, "In plain words"), member, args, member, args, rows, field(b, "Result"),
         field(b, "It fails when"), expr, outs[k], field(b, "Method"), member)

rp = ROOT / "wasm/js/README.md"
r = rp.read_text()
if "### `cr3bpMassRatio`" not in r:
    i = r.index("### `sunSynchronousSemiMajorAxis`")
    j = r.index("\n### `", i + 10)
    r = r[: j + 1] + sections + r[j + 1:]
    toc = "".join("- [`%s`](#%s)\n" % (v[1], v[1].lower()) for v in F.values())
    a = "- [`sunSynchronousSemiMajorAxis`](#sunsynchronoussemimajoraxis)\n"
    r = r.replace(a, a + toc, 1)
names = set(F)
def not_in(text):
    return re.sub(r"(?m)^Not in this language: (.+)$",
                  lambda m: "Not in this language: " + ", ".join(x for x in re.split(r",\s*", m.group(1)) if x.strip() not in names), text)
r = not_in(r)
rp.write_text(r)

dp = ROOT / "docs/wasm.md"
d = dp.read_text()
if "`cr3bp_mass_ratio`" not in d.split("Not in this language")[0]:
    m56 = re.search(r"(?m)^\| 54 \|.*\n", d)
    rows = "".join("| %d | `%s` | %s | value or fields |\n" % (v[0], k, v[4]) for k, v in F.items())
    d = d[: m56.end()] + rows + d[m56.end():]
    anchor = "| `sunSynchronousSemiMajorAxis` | `sun_synchronous_semi_major_axis` |\n"
    d = d.replace(anchor, anchor + "".join("| `%s` | `%s` |\n" % (v[1], k) for k, v in F.items()), 1)
    d = d.replace("## SGP4 model handle", "The functions 62 to 73 are the three-body and covariance functions. A matrix is 36 numbers by rows in the module and an array of six rows in JavaScript. `lagrange_points` returns the points `l1` to `l5` as 15 numbers.\n\n## SGP4 model handle", 1)
d = not_in(d)
dp.write_text(d)
print("ok")
