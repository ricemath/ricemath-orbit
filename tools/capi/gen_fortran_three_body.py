"""Write fortran/src/ricemath_orbit_three_body.f90 from a table of the C header signatures.

The table lists each C function of the three-body and covariance group. Run it from the root.
"""

from pathlib import Path

# (name, [(argument, kind)], result kind). Kinds: s scalar, v vector of 3, S state, M matrix,
# L Lagrange points (result only), V vector (result only).
F = [
    ("cr3bp_mass_ratio", [("m1", "s"), ("m2", "s")], "s"),
    ("cr3bp_angular_rate", [("mu_total", "s"), ("a", "s")], "s"),
    ("cr3bp_time_to_si", [("t", "s"), ("n", "s")], "s"),
    ("cr3bp_time_from_si", [("t", "s"), ("n", "s")], "s"),
    ("lagrange_points", [("m", "s")], "L"),
    ("cr3bp_to_si", [("state", "S"), ("a", "s"), ("n", "s")], "S"),
    ("cr3bp_from_si", [("state", "S"), ("a", "s"), ("n", "s")], "S"),
    ("state_transition_matrix", [("state", "S"), ("dt", "s"), ("mu", "s")], "M"),
    ("propagate_covariance", [("state", "S"), ("cov", "M"), ("dt", "s"), ("mu", "s")], "M"),
    (
        "propagate_covariance_with_noise",
        [("state", "S"), ("cov", "M"), ("noise", "M"), ("dt", "s"), ("mu", "s")],
        "M",
    ),
    ("cr3bp_acceleration", [("r", "v"), ("v", "v"), ("m", "s")], "V"),
    ("jacobi_constant", [("r", "v"), ("v", "v"), ("m", "s")], "s"),
]
KIND = {"f64": ("c_double", ""), "f32": ("c_float", "_f32")}
SUFFIX = {"f64": "", "f32": "_f32"}


def decl(k: str, sfx: str, intent: str, name: str) -> str:
    """Return the Fortran declaration of one argument."""
    kind, tsfx = KIND[sfx]
    t = {
        "s": f"real({kind})",
        "v": f"real({kind})",
        "S": f"type(orbit_state{tsfx})",
        "M": f"type(orbit_matrix6{tsfx})",
        "L": f"type(orbit_lagrange{tsfx})",
        "V": f"type(orbit_vector{tsfx})",
    }[k]
    dim = "(3)" if k == "v" else ""
    return f"{t}, intent({intent}) :: {name}{dim}"


def cdecl(k: str, sfx: str, name: str, *, is_out: bool) -> str:
    """Return the declaration of one argument of a C interface."""
    if k == "s":
        return f"real({KIND[sfx][0]}), {'intent(out)' if is_out else 'value'} :: {name}"
    return decl(k, sfx, "out" if is_out else "in", name)


def header() -> list[str]:
    """Return the module head: the types and the generic names."""
    out = [
        "! Fortran binding of the three-body and covariance functions of the orbit C library.",
        "! Written by tools/capi/gen_fortran_three_body.py; do not edit by hand.",
        '! Every subroutine ends with "status" (0 = success) and an optional "detail".',
        "module ricemath_orbit_three_body",
        "  use, intrinsic :: iso_c_binding",
        "  use ricemath_orbit, only: orbit_error_detail, orbit_state, orbit_state_f32, &",
        "    orbit_vector, orbit_vector_f32",
        "  implicit none",
        "  private",
        "  type, bind(C), public :: orbit_matrix6",
        "    real(c_double) :: m(36)",
        "  end type orbit_matrix6",
        "  type, bind(C), public :: orbit_matrix6_f32",
        "    real(c_float) :: m(36)",
        "  end type orbit_matrix6_f32",
        "  type, bind(C), public :: orbit_lagrange",
        "    real(c_double) :: l1(3); real(c_double) :: l2(3); real(c_double) :: l3(3)",
        "    real(c_double) :: l4(3); real(c_double) :: l5(3)",
        "  end type orbit_lagrange",
        "  type, bind(C), public :: orbit_lagrange_f32",
        "    real(c_float) :: l1(3); real(c_float) :: l2(3); real(c_float) :: l3(3)",
        "    real(c_float) :: l4(3); real(c_float) :: l5(3)",
        "  end type orbit_lagrange_f32",
    ]
    for name, _, _ in F:
        out += [
            f"  interface orbit_{name}",
            f"    module procedure orbit_{name}_f64, orbit_{name}_f32",
            f"  end interface orbit_{name}",
            f"  public :: orbit_{name}",
        ]
    return out


def interfaces() -> list[str]:
    """Return the interface block of the C functions."""
    out = ["  interface"]
    for name, args, res in F:
        for sfx in ("f64", "f32"):
            cn = "c_" + name + SUFFIX[sfx]
            al = ", ".join([a for a, _ in args] + ["out", "detail"])
            out.extend((
                f"    function {cn}({al}) &",
                f'      bind(C, name="rm_orbit_{name}{SUFFIX[sfx]}") result(code)',
            ))
            out.append("      import")
            out += ["      " + cdecl(k, sfx, a, is_out=False) for a, k in args]
            out.extend((
                "      " + cdecl(res, sfx, "out", is_out=True),
                "      type(orbit_error_detail), intent(out), optional :: detail",
                "      integer(c_int32_t) :: code",
                f"    end function {cn}",
            ))
    out.append("  end interface")
    return out


def procedures() -> list[str]:
    """Return the subroutines."""
    out = ["contains"]
    for name, args, res in F:
        for sfx in ("f64", "f32"):
            cn = "c_" + name + SUFFIX[sfx]
            al = ", ".join([a for a, _ in args] + ["out", "status", "detail"])
            out.append(f"  subroutine orbit_{name}_{sfx}({al})")
            out += ["    " + decl(k, sfx, "in", a) for a, k in args]
            out.extend((
                "    " + decl(res, sfx, "out", "out"),
                "    integer(c_int32_t), intent(out) :: status",
                "    type(orbit_error_detail), intent(out), optional :: detail",
            ))
            cl = ", ".join([a for a, _ in args] + ["out", "detail"])
            out.extend((
                f"    status = {cn}({cl})",
                f"  end subroutine orbit_{name}_{sfx}",
            ))
    out.append("end module ricemath_orbit_three_body")
    return out


if __name__ == "__main__":
    text = "\n".join(header() + interfaces() + procedures()) + "\n"
    Path("fortran/src/ricemath_orbit_three_body.f90").write_text(text)
