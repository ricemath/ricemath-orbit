"""Write the Go page text of the three-body and covariance functions.

Reads docs/pages/functions.md (the canonical text) and go_snippets.py, runs the
snippets to get their output, then edits go/README.md, docs/go.md and writes
go/three_body_example_test.go. Run from the repository root.
"""
import re
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from go_snippets import S  # noqa: E402

ROOT = Path.cwd()
funcs = (ROOT / "docs/pages/functions.md").read_text()


def section(name):
    m = re.search(r"(?ms)^### %s\n(.*?)(?=^### |^## )" % re.escape(name), funcs)
    return m.group(1)


def field(body, label):
    m = re.search(r"(?ms)^\*\*%s:\*\* (.*?)(?=\n\n|\Z)" % re.escape(label), body)
    return m.group(1).strip()


def indent(code):
    return "".join("\t" + l + "\n" if l else "\n" for l in code.split("\n"))


def go_test_body(code):
    return "".join("\t" + l + "\n" for l in code.split("\n"))


# 1. run the snippets
harvest = 'package orbit_test\n\nimport (\n\t"fmt"\n\t"testing"\n\n\torbit "ricemath.com/orbit"\n)\n\nfunc TestHarvest(t *testing.T) {\n'
for k, v in S.items():
    harvest += '\tfmt.Println("@@%s")\n\t{\n%s\t}\n' % (k, "".join("\t\t" + l + "\n" for l in v["body"].split("\n")))
harvest += "}\n"
hp = ROOT / "go/zz_harvest_test.go"
hp.write_text(harvest)
res = subprocess.run(["go", "test", "-run", "Harvest", "-v", "."], cwd=ROOT / "go", capture_output=True, text=True)
subprocess.run(["git", "clean", "-fq", "go/zz_harvest_test.go"], cwd=ROOT)
outs, cur = {}, None
for line in res.stdout.splitlines():
    if line.startswith("@@"):
        cur = line[2:]
        outs[cur] = []
    elif cur and not re.match(r"(---|===|PASS|ok|FAIL)", line):
        outs[cur].append(line)
if set(outs) != set(S):
    sys.exit("harvest failed:\n" + res.stdout + res.stderr)

# 2. example tests
ex = 'package orbit_test\n\nimport (\n\t"fmt"\n\n\torbit "ricemath.com/orbit"\n)\n'
for k, v in S.items():
    ex += "\nfunc Example%s() {\n%s\t// Output:\n%s}\n" % (
        v["go"], go_test_body(v["body"]), "".join("\t// %s\n" % l for l in outs[k]))
(ROOT / "go/three_body_example_test.go").write_text(ex)

# 3. README sections
sections = ""
for k, v in S.items():
    b = section(k)
    rows = ""
    for name, text in re.findall(r"(?m)^- `([^`]+)`: (.*)$", field_block := b.split("**Inputs:**", 1)[1].split("**Result:**", 1)[0]):
        meaning, _, limits = text.partition("; ")
        unit = "-"
        mu = re.search(r"in `?([A-Za-z/^0-9 ]+?)`?(?:;|$|,)", meaning)
        gname = v["ren"].get(name, name)
        rows += "| `%s` | `%s` | %s | %s | %s |\n" % (gname, "T", unit, meaning, limits or "-")
    result = field(b, "Result")
    sections += (
        "### %s\n\n**In plain words:** %s\n\n**Call:** `%s`\n\n**Inputs:**\n\n"
        "| Name | Type | Unit | Meaning | Limits |\n|---|---|---|---|---|\n%s\n"
        "**Result:** %s\n\n**Errors:**\n\n"
        "- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.\n"
        "- `*NoValueError` (`ErrNoValue`): a calculated value is not finite. Choose inputs with a representable result.\n\n"
        "Causes for this call: %s\n\n**Example:**\n\n```go\n%s\n```\n\n```text\n%s\n```\n\n**Method:** %s\n\n"
    ) % (v["go"], field(b, "In plain words"), v["sig"], rows, result, field(b, "It fails when"),
         v["body"], "\n".join(outs[k]), field(b, "Method"))
rp = ROOT / "go/README.md"
r = rp.read_text()
if "### Cr3bpMassRatio" not in r:
    r = r.replace("### StumpffC2\n", sections + "### StumpffC2\n", 1)
    toc = "".join("- [%s](#%s)\n" % (v["go"], v["go"].lower()) for v in S.values())
    anchor = "- [SunSynchronousSemiMajorAxis](#sunsynchronoussemimajoraxis)\n"
    r = r.replace(anchor, anchor + toc, 1)
names = {k for k in S}
def drop(line_text, fmt):
    return line_text
def fix_not(text, quote):
    def sub(m):
        items = [t.strip() for t in m.group(1).split(",")]
        keep = [t for t in items if t.strip("`") not in names]
        return "Not in this language: " + ", ".join(keep)
    return re.sub(r"(?m)^Not in this language: (.+)$", sub, text)
r = fix_not(r, True)
rp.write_text(r)
# 4. docs/go.md
gp = ROOT / "docs/go.md"
g = gp.read_text()
row = "| `sun_synchronous_semi_major_axis` | `SunSynchronousSemiMajorAxis` |\n"
if "`cr3bp_mass_ratio`" not in g.split("Not in this language")[0]:
    g = g.replace(row, row + "".join("| `%s` | `%s` |\n" % (k, v["go"]) for k, v in S.items()), 1)
g = fix_not(g, True)
gp.write_text(g)
print("ok")
