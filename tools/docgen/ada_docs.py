"""Add the Ada sections of the three-body and covariance functions to docs/ada.md.

Reads docs/pages/functions.md (canonical text). Run from the repository root.
"""
import re
from pathlib import Path

ROOT = Path.cwd()
funcs = (ROOT / "docs/pages/functions.md").read_text()
EX = {
    "cr3bp_mass_ratio": ("T.Result", "Tb.Cr3bp_Mass_Ratio (5.972E24, 7.342E22)", "Tb.Cr3bp_Mass_Ratio(M1, M2 : Real) return Result"),
    "cr3bp_acceleration": ("T.Vector_Result", "Tb.Cr3bp_Acceleration ([0.8, 0.1, 0.05], [0.0, 0.2, 0.0], 0.01215058560962404)", "Tb.Cr3bp_Acceleration(R, V : Ty.Vector; M : Real) return Vector_Result"),
    "jacobi_constant": ("T.Result", "Tb.Jacobi_Constant ([0.8, 0.1, 0.05], [0.0, 0.2, 0.0], 0.01215058560962404)", "Tb.Jacobi_Constant(R, V : Ty.Vector; M : Real) return Result"),
    "lagrange_points": ("T.Points_Result", "Tb.Lagrange_Points (0.01215058560962404)", "Tb.Lagrange_Points(M : Real) return Points_Result"),
    "cr3bp_angular_rate": ("T.Result", "Tb.Cr3bp_Angular_Rate (4.035032E14, 3.844E8)", "Tb.Cr3bp_Angular_Rate(Mu_Total, A : Real) return Result"),
    "cr3bp_to_si": ("T.State_Result", "Tb.Cr3bp_To_Si (S, 3.844E8, 2.665E-6)", "Tb.Cr3bp_To_Si(State : Ty.State; A, N : Real) return State_Result"),
    "cr3bp_from_si": ("T.State_Result", "Tb.Cr3bp_From_Si (S, 3.844E8, 2.665E-6)", "Tb.Cr3bp_From_Si(State : Ty.State; A, N : Real) return State_Result"),
    "cr3bp_time_to_si": ("T.Result", "Tb.Cr3bp_Time_To_Si (6.283185307179586, 2.665E-6)", "Tb.Cr3bp_Time_To_Si(T, N : Real) return Result"),
    "cr3bp_time_from_si": ("T.Result", "Tb.Cr3bp_Time_From_Si (2.358E6, 2.665E-6)", "Tb.Cr3bp_Time_From_Si(T, N : Real) return Result"),
    "state_transition_matrix": ("C.Matrix_Result", "Cv.State_Transition_Matrix (S, 600.0, 398600.4418)", "Cv.State_Transition_Matrix(State : Ty.State; Dt, Mu : Real) return Matrix_Result"),
    "propagate_covariance": ("C.Matrix_Result", "Cv.Propagate_Covariance (S, P, 600.0, 398600.4418)", "Cv.Propagate_Covariance(State : Ty.State; Cov : Matrix6; Dt, Mu : Real) return Matrix_Result"),
    "propagate_covariance_with_noise": ("C.Matrix_Result", "Cv.Propagate_Covariance_With_Noise (S, P, P, 600.0, 398600.4418)", "Cv.Propagate_Covariance_With_Noise(State : Ty.State; Cov, Noise : Matrix6; Dt, Mu : Real) return Matrix_Result"),
}


def sec(name):
    return re.search(r"(?ms)^### %s\n(.*?)(?=^### |^## )" % name, funcs).group(1)


def field(b, label):
    return re.search(r"(?ms)^\*\*%s:\*\* (.*?)(?=\n\n|\Z)" % re.escape(label), b).group(1).strip()


out = ""
for k, (typ, call, sig) in EX.items():
    b = sec(k)
    inputs = b.split("**Inputs:**", 1)[1].split("**Result:**", 1)[0]
    ins = "; ".join(re.findall(r"(?m)^- (`.*)$", inputs)).replace("`: ", "`: ", 1)
    ada_name = "_".join(w.capitalize() for w in k.split("_")).replace("Si", "Si")
    ex_t = "Cv.Matrix_Result" if typ.startswith("C.") else "Tb." + typ[2:] if typ.startswith("T.") else typ
    out += (
        "### %s\n\n**In plain words:** %s\n"
        "**Call:** `%s`. **Inputs:** %s. **Units:** As stated for each input and result; otherwise dimensionless. "
        "**Result:** %s **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. %s "
        "**Example:** `Answer : constant %s := %s;`\n\n"
    ) % (ada_name, field(b, "In plain words"), sig, ins, field(b, "Result"), field(b, "It fails when"), ex_t, call)
p = ROOT / "docs/ada.md"
t = p.read_text()
if "### Cr3bp_Mass_Ratio" not in t:
    t = t.replace("### Newton\n", out + "### Newton\n", 1)
names = set(EX)
def sub(m):
    return "Not in this language: " + ", ".join(x for x in re.split(r",\s*", m.group(1)) if x.strip() not in names)
t = re.sub(r"(?m)^Not in this language: (.+)$", sub, t)
p.write_text(t)
