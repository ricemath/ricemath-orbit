"""Write the uncertainty inventory and seam calculations from local formulas.

Run: python3 -I tools/oracle/gen_uncertainty_scope.py
Uses mpmath at 50 decimal digits, never the Rust library. Existing accuracy
fixtures and their manifest are not changed. All formulas are derived from src/.
"""

import operator
import re
import struct
from collections.abc import Callable, Iterator
from pathlib import Path

import mpmath as mp

ROOT = Path(__file__).resolve().parents[2]

# Limits and seam identifiers were checked against the named source modules.
LIMITS = {
    "true_from_eccentric": (
        "finite angle; 0 <= e < 1; turns retained",
        "No internal branch; smooth including e=0",
    ),
    "eccentric_from_true": (
        "finite angle; 0 <= e < 1; turns retained",
        "No internal branch; smooth including e=0",
    ),
    "mean_from_eccentric": (
        "finite E; 0 <= e < 1",
        "A: E=±1, ten-term residual series",
    ),
    "true_from_hyperbolic": (
        "finite H; e > 1",
        "No internal branch; asymptote approached only at infinite H",
    ),
    "hyperbolic_from_true": (
        "finite nu; e > 1; abs(nu) < pi and abs(sqrt((e-1)/(e+1))*tan(nu/2)) < 1",
        "D: hyperbolic asymptote; domain edge",
    ),
    "mean_from_hyperbolic": ("finite H; e > 1", "A: H=±1, ten-term residual series"),
    "stumpff_c2": (
        "finite psi; finite output; negative overflow about -5.24e5 f64, -9.7e3 f32",
        "S: psi=±1; no seam at zero",
    ),
    "stumpff_c3": (
        "finite psi; finite output; negative overflow about -5.33e5 f64, -1.07e4 f32",
        "S: psi=±1; L: sinh overflow fallback",
    ),
    "eccentric_from_mean": (
        "finite M; 0 <= e < 1; finite output",
        (
            "I: e=0, reduced M=0 and ±pi, turn reduction, cubic bracket and "
            "safeguarded Newton; inherits A"
        ),
    ),
    "hyperbolic_from_mean": (
        "finite M; e > 1; finite output",
        (
            "I: M=0, minimum of linear/cubic/asinh brackets and safeguarded Newton; inherits A"
        ),
    ),
    "true_from_parabolic_mean": (
        "finite M; finite intermediate 3*M/2 and output",
        "No internal branch; smooth at M=0",
    ),
    "parabolic_mean_from_true": (
        "finite nu; abs(nu) < real pi; finite output; f64 PI inside, f32 PI outside",
        "D: ±pi domain edges; absolute value/sign restoration is smooth at zero",
    ),
    "true_from_mean": (
        "finite M; e >= 0; conic-specific M convention",
        "E: e=1 regime changes; inherits I and A",
    ),
    "time_of_flight": (
        "p,mu > 0; e >= 0; finite nu1,nu2; open-conic angles within asymptotes",
        (
            "T: e=1; abs(1-e)=1/64; abs((1-e)/(1+e))*tan(nu/2)^2=1/16; ellipse time"
            " wraps at each period; inherits A and I"
        ),
    ),
    "true_at_time": (
        "p,mu > 0; e >= 0; finite nu0,dt; open-conic initial angle within asymptotes",
        (
            "W: output ±pi; T: e=1 (continuous physical time); inherits A, I and E "
            "with rescaled mean"
        ),
    ),
    "universal_anomaly": (
        "r0,mu > 0; finite rv0,alpha,dt; bracket/residual representable",
        (
            "U: dt=0; doubling bracket, safeguarded Newton, 2-epsilon step/bracket "
            "and 256-epsilon cycle stops; inherits S,L"
        ),
    ),
    "flight_path_angle": (
        "e >= 0; finite nu; 1+e*cos(nu) > 0",
        "No internal branch; D: conic asymptote domain edge",
    ),
    "radius_at_true": (
        "p > 0; e >= 0; finite nu; 1+e*cos(nu) > 0",
        "No internal branch; D: conic asymptote domain edge",
    ),
    "speed_at_true": (
        "p,mu > 0; e >= 0; finite nu; 1+e*cos(nu) > 0",
        "No internal branch; D: conic asymptote domain edge",
    ),
    "true_at_radius": (
        "p,r > 0; e >= 0; abs((p/r-1)/e) <= 1 when e > 0; e=0 requires r=p",
        "R: e=0 circular convention; acos endpoints are domain edges",
    ),
    "mean_longitude_from_true": (
        "finite f,g,longitude; hypot(f,g) < 1",
        "Q: circular e=0 shortcut, W: [0,2pi) input/output wraps",
    ),
    "eccentric_longitude_from_mean": (
        "finite f,g,longitude; hypot(f,g) < 1",
        (
            "Q: circular shortcut; W: [0,2pi) wraps; I: safeguarded Newton with "
            "2-epsilon step and 100 iterations"
        ),
    ),
    "true_longitude_from_mean": (
        "finite f,g,longitude; hypot(f,g) < 1",
        "Q: circular shortcut; W: [0,2pi) wrap; inherits I",
    ),
    "hohmann": (
        "r1,r2,mu > 0; finite results",
        "No internal branch; signed burns cross zero smoothly at r1=r2",
    ),
    "bielliptic": (
        "r1,rb,r2,mu > 0; rb >= max(r1,r2); finite results",
        "D: rb=max(r1,r2) domain edge; signed burns remain smooth",
    ),
    "plane_change": (
        "v >= 0; 0 <= angle <= f64 pi; finite results",
        "No internal branch; angle=0,pi and v=0 are domain edges",
    ),
    "combined_plane_change": (
        "v1,v2 >= 0; 0 <= angle <= f64 pi; finite results",
        "C: angle=0 and v1=v2 gives absolute speed-difference corner",
    ),
    "departure_delta_v": (
        "r,mu > 0; v_inf >= 0; finite results",
        "No internal branch; hypot/rationalized difference smooth at v_inf=0",
    ),
    "phasing": (
        (
            "r,mu > 0; abs(phase) < f64 tau; integer revs > 0; "
            "fraction=-phase/(tau*revs) > -1; gap < 1"
        ),
        (
            "P: phase=0 absolute-value burn corner; fraction=-1 and gap=1 domain "
            "edges; revs is exact, never differentiated"
        ),
    ),
    "rendezvous_phase_angle": (
        "r1,r2,mu > 0; finite output",
        "No internal branch; zero at r1=r2 is smooth",
    ),
    "j2_rates": (
        "a,mu,r_eq > 0; 0 <= e < 1; 0 <= i <= f64 pi; finite j2",
        "No internal branch; critical inclinations and j2=0 are smooth",
    ),
    "sun_synchronous_inclination": (
        "a,mu,r_eq > 0; 0 <= e < 1; finite rate,j2; K != 0; abs(-rate/K) <= 1",
        "D: K=0, acos endpoints; no clamp",
    ),
    "nodal_period": (
        "j2_rates limits; mean_anomaly_dot+argp_dot > 0",
        "D: rate=0 pole, nonpositive rate returns error",
    ),
    "apsidal_period": (
        "j2_rates limits; abs(argp_dot) > 0",
        (
            "D: argp_dot=0 pole (including critical inclinations) and absolute-value regimes"
        ),
    ),
    "sun_synchronous_semi_major_axis": (
        (
            "0 <= e < 1; 0 <= i <= f64 pi; mu,r_eq > 0; finite rate,j2; rate != 0; "
            "-j2*cos(i)/rate > 0"
        ),
        "D: rate=0 or base<=0; no clamp",
    ),
    "classical_to_state": (
        (
            "finite Classical fields; p,mu > 0; e >= 0; 0 <= i <= f64 pi; "
            "1+e*cos(nu)>0; open-conic abs(nu)<pi"
        ),
        "No internal branch; D: physical conic boundary",
    ),
    "classical_to_delaunay": (
        "finite Classical fields; p,mu > 0; 0 <= e < 1; 0 <= i <= f64 pi",
        "No angle wrap; inherits A through eccentric anomaly",
    ),
    "delaunay_to_classical": (
        "finite fields; L > 0; 0 < G <= L; abs(H) <= G; mu > 0; computed e<1,p>0",
        "D: action boundaries; abs(H) factorization agrees across H=0; inherits I",
    ),
    "classical_to_equinoctial": (
        "finite fields; p > 0; e >= 0; 0 <= i <= f64 pi; finite converted fields",
        "W: true longitude [0,2pi); D: retrograde i=pi singularity",
    ),
    "equinoctial_to_classical": (
        "finite fields; p > 0; finite hypot(f,g),hypot(h,k)",
        (
            "V: e=0 sets periapsis longitude=0; h=k=0 sets raan=0; W: angles wrap; "
            "no unique derivative at circular/equatorial origin"
        ),
    ),
    "equinoctial_to_state": (
        "finite fields; p,mu > 0; 1+f*cos(l)+g*sin(l)>0",
        "No internal branch; D: zero radial denominator",
    ),
    "propagate_j2_secular": (
        "finite Classical fields,dt,j2; p,mu,r_eq > 0; 0 <= e < 1; 0 <= i <= f64 pi",
        (
            "W: raan,argp [0,2pi), nu (-pi,pi]; H: angle reduction changes at "
            "abs(angle)>1/epsilon; inherits A,I"
        ),
    ),
}

OUT = {
    "vector": "array input/output; vector operation",
    "lambert": "array inputs; transfer solver",
    "lambert_izzo": "array inputs; transfer solver",
    "tle": "text parsing or exact integer checksum",
    "sgp4": "initialization/model helper with non-real structured input",
}
ARRAY_RECORDS = {"state_to_classical", "state_to_equinoctial", "propagate"}


def public_functions() -> Iterator[tuple[str, str, int]]:
    """Extract the same public surface that the library exports, without reading dependencies."""
    lib = (ROOT / "src/lib.rs").read_text()
    for module in re.findall(r"^pub mod (\w+);", lib, re.MULTILINE):
        path = ROOT / f"src/{module}.rs"
        source = path.read_text()
        for match in re.finditer(r"^pub fn (\w+)", source, re.MULTILINE):
            yield module, match[1], source.count("\n", 0, match.start()) + 1
    source = (ROOT / "src/float.rs").read_text().split("macro_rules!", 1)[0]
    for match in re.finditer(r"^    fn (\w+)", source, re.MULTILINE):
        yield "Float", match[1], source.count("\n", 0, match.start()) + 1


def number(value) -> str:
    """Show reproducible values; computation retains 50 digits."""
    return str(mp.nstr(value, 15))


def seam_row(
    name: str,
    coordinate: str,
    left: Callable,
    right: Callable,
    at,
    *,
    sigma: str = "1e-6",
    step=None,
) -> str:
    """Calculate value step and one-sided formula slopes at a named join."""
    lv, rv = left(at), right(at)
    delta = rv - lv if step is None else step
    dl, dr = mp.diff(left, at), mp.diff(right, at)
    kind = "corner" if abs(delta) <= mp.mpf("0.01") * mp.mpf(sigma) else "jump"
    return (
        f"| {name} | {coordinate} | {number(lv)} | {number(rv)} | {number(delta)} | "
        f"{number(dl)} | {number(dr)} | {sigma} | {kind} |"
    )


def series(x, first: int):
    """Exactly the degree-12 polynomial in src/stumpff.rs, in high precision."""
    return mp.fsum((-x) ** k / mp.factorial(2 * k + first) for k in range(13))


def stumpff(x, first: int):
    """Analytic continuation of the two Stumpff functions at nonzero x."""
    s = mp.sqrt(abs(x))
    if first == 2:
        return 2 * ((mp.sin(s / 2) if x > 0 else mp.sinh(s / 2)) / s) ** 2
    return (s - mp.sin(s)) / (x * s) if x > 0 else (mp.sinh(s) - s) / (-x * s)


def residual(x, eccentricity, sign: int):
    """Exactly ten odd-tail terms used by src/anomaly.rs."""
    tail = mp.fsum(
        sign ** (k - 1) * x ** (2 * k + 1) / mp.factorial(2 * k + 1)
        for k in range(1, 11)
    )
    return (
        (1 - eccentricity) if sign < 0 else (eccentricity - 1)
    ) * x + eccentricity * tail


def stumpff_seams() -> list[str]:
    """Evaluate both polynomial joins of each Stumpff function."""
    rows = []
    for first in (2, 3):
        for edge in (-1, 1):

            def polynomial(x, first: int = first):
                return series(x, first)

            def closed(x, first: int = first):
                return stumpff(x, first)

            left, right = (closed, polynomial) if edge < 0 else (polynomial, closed)
            rows.append(
                seam_row(f"S c{first}", f"psi={edge}", left, right, mp.mpf(edge))
            )
    return rows


def seam_rows() -> list[str]:
    """Evaluate fixed formula joins and representative nonsmooth limits."""
    rows = []
    for sign, e, label in (
        (-1, mp.mpf("0.4"), "elliptic"),
        (1, mp.mpf("1.5"), "hyperbolic"),
    ):
        closed = (
            (lambda x, e=e: x - e * mp.sin(x))
            if sign < 0
            else (lambda x, e=e: e * mp.sinh(x) - x)
        )

        def polynomial(x, e=e, sign: int = sign):
            return residual(x, e, sign)

        for edge in (-1, 1):
            left, right = (closed, polynomial) if edge < 0 else (polynomial, closed)
            rows.append(
                seam_row(
                    "A " + label, f"anomaly={edge}; e={e}", left, right, mp.mpf(edge)
                )
            )
    rows += stumpff_seams()
    for bits, exponent, digits in ((32, 128, 24), (64, 1024, 53)):
        largest = (2 - mp.mpf(2) ** (1 - digits)) * mp.mpf(2) ** (exponent - 1)
        s = mp.asinh(largest)

        def full(x):
            return (mp.sinh(x) - x) / x**3

        def large(x):
            return mp.exp(x) / (2 * x**3)

        omitted = 1 / s**2 + mp.exp(-s) / (2 * s**3)
        sigma = number(full(s) * mp.mpf("1e-6"))
        rows.append(
            seam_row(
                "L c3",
                f"s=sqrt(-psi)={number(s)} (f{bits})",
                full,
                large,
                s,
                sigma=sigma,
                step=omitted,
            )
        )
    rows.append(
        seam_row(
            "C combined burn",
            "v1=2, v2=2+x, angle=0; x=0",
            operator.neg,
            lambda x: x,
            mp.mpf(0),
        )
    )
    # phase derivative at zero of circular*abs(gap)/(sqrt(1-gap)+1).
    slope = 1 / (6 * mp.pi)
    rows.extend(
        (
            seam_row(
                "P phasing burn",
                "r=mu=revs=1; phase=0",
                lambda x: -slope * x,
                lambda x: slope * x,
                mp.mpf(0),
            ),
            seam_row(
                "W signed angle",
                "unwrapped angle=pi",
                lambda x: x,
                lambda x: x - 2 * mp.pi,
                mp.pi,
            ),
            seam_row(
                "W positive angle",
                "unwrapped angle=2pi",
                lambda x: x,
                lambda x: x - 2 * mp.pi,
                2 * mp.pi,
            ),
        )
    )
    # Exact limiting values on either side of e=1 at a fixed nonzero conic mean.
    nu = 2 * mp.atan(2 * mp.sinh(mp.asinh(mp.mpf("0.75")) / 3))
    rows.extend(
        (
            f"| E fixed M | e=1, M=0.5: left / point / right | {number(mp.pi)} | "
            f"{number(nu)} / {number(mp.pi)} | point excursion {number(nu - mp.pi)} | "
            "+infinity | -infinity | 1e-6 | jump at point |",
            # Undefined circular inverse: all nu have radius p at e=0.
            "| R circular inverse | p=r=2, e=0; vary r at fixed e=0 | error | 0 "
            "only at r=p | undefined | undefined | undefined | 1e-6 | singular "
            "domain |",
            # Common root identities at the special solver branches.
            seam_row(
                "I elliptic root",
                "M=0, e=0.4",
                lambda x: x / mp.mpf("0.6"),
                lambda x: x / mp.mpf("0.6"),
                mp.mpf(0),
            ),
            seam_row(
                "I hyperbolic root",
                "M=0, e=1.5",
                lambda x: 2 * x,
                lambda x: 2 * x,
                mp.mpf(0),
            ),
            seam_row(
                "U universal root",
                "dt=0; r0=2, mu=1, rv0=0.1, alpha=0.4",
                lambda x: x / 2,
                lambda x: x / 2,
                mp.mpf(0),
            ),
            seam_row(
                "Q circular longitude",
                "f=g=0, longitude=1; vary longitude",
                lambda x: x,
                lambda x: x,
                mp.mpf(1),
            ),
        )
    )
    return rows + time_seams() + huge_angle_seams()


def time_series(e, nu, start: int = 0):
    """Evaluate the source time series (p=mu=1), or its tail from term 100."""
    a, b = 1 + e, 1 - e
    d = mp.tan(nu / 2)
    beta = b / a

    def term(k: int):
        return (
            (k + 1)
            * (-beta) ** k
            * (d ** (2 * k + 1) / (2 * k + 1) + d ** (2 * k + 3) / (2 * k + 3))
        )

    if start:
        return 2 / a**2 * mp.nsum(term, [start, mp.inf])
    return 2 / a**2 * mp.fsum(term(k) for k in range(100))


def physical_time(e, nu):
    """Independent time integral, p=mu=1, shared by all three conics."""
    return mp.quad(lambda x: 1 / (1 + e * mp.cos(x)) ** 2, [0, nu])


def time_seams() -> list[str]:
    """Calculate both fixed switches of the near-parabolic series."""
    rows = []
    for side in (-1, 1):
        edge = 1 + mp.mpf(side) / 64

        # Left/right branches as eccentricity increases through the regime edge.
        def short(e):
            return time_series(e, mp.mpf(1))

        def full(e):
            return physical_time(e, mp.mpf(1))

        before, after = (full, short) if side < 0 else (short, full)
        tail = time_series(edge, mp.mpf(1), 100)
        rows.append(
            seam_row(
                "T eccentricity switch",
                f"e={edge}; nu=1; p=mu=1",
                before,
                after,
                edge,
                step=-tail if side < 0 else tail,
            )
        )
        beta = (1 - edge) / (1 + edge)
        nu = 2 * mp.atan(mp.sqrt(1 / (16 * abs(beta))))

        def left(x, e=edge):
            return time_series(e, x)

        def right(x, e=edge):
            return physical_time(e, x)

        rows.append(
            seam_row(
                "T series ratio switch",
                f"nu={number(nu)}; e={edge}; p=mu=1",
                left,
                right,
                nu,
                step=time_series(edge, nu, 100),
            )
        )
    rows.append(
        seam_row(
            "T parabolic limit",
            "e=1; nu=1; p=mu=1",
            lambda e: physical_time(e, mp.mpf(1)),
            lambda e: physical_time(e, mp.mpf(1)),
            mp.mpf(1),
        )
    )
    return rows


def huge_angle_seams() -> list[str]:
    """Measure the represented-tau reduction versus high-precision trig reduction."""
    rows = []
    for bits, digits, encoding in ((32, 23, "f"), (64, 52, "d")):

        def rounded(x, encoding: str = encoding):
            return mp.mpf(struct.unpack(encoding, struct.pack(encoding, float(x)))[0])

        at = mp.mpf(2) ** digits
        tau = rounded(2 * mp.pi)
        count = mp.floor(rounded(at / tau) + mp.mpf("0.5"))
        reduced = rounded(at - rounded(tau * count))
        if reduced <= -mp.pi:
            reduced += tau
        if reduced > mp.pi:
            reduced -= tau
        right_value = mp.atan2(mp.sin(at), mp.cos(at))
        # Linear tangent forms avoid differentiating the quantization operation.
        rows.append(
            seam_row(
                "H angle reduction",
                f"angle=2^{digits} (f{bits})",
                lambda x, y=reduced, a=at: y + x - a,
                lambda x, y=right_value, a=at: y + x - a,
                at,
            )
        )
    return rows


def inherited_notes() -> list[str]:
    """Explain inherited joins and domain boundaries."""
    return [
        "",
        "## Inherited and parameterized seams",
        "",
        "A uses exactly the ten terms through anomaly power 21 in src/anomaly.rs.",
        (
            "S uses exactly the 13 terms through psi power 12 in src/stumpff.rs. Their tiny"
        ),
        (
            "nonzero steps are truncation effects, not a discontinuity of the full "
            "defining functions."
        ),
        (
            "An inverse solver inherits A: its root step is approximately minus the residual step"
        ),
        (
            "divided by dM/dE=1-e*cos(E) or dM/dH=e*cosh(H)-1; its slopes are the reciprocals."
        ),
        "At the representative e values above the denominators at anomaly=1 are",
        f"{number(1 - mp.mpf('0.4') * mp.cos(1))} and {number(mp.mpf('1.5') * mp.cosh(1) - 1)}.",
        "",
        (
            "I bracket minima, cubic starting guesses, midpoint/Newton selection and convergence"
        ),
        (
            "stops change the route to the same unique root. In exact arithmetic their step is zero"
        ),
        (
            "and both slopes equal the implicit derivative. At reduced M=±pi the elliptic derivative"
        ),
        (
            "is 1/(1+e); at e=0 it is 1. Complete turns retain the value, so turn reduction itself"
        ),
        (
            "has zero step. A solver can instead return NoConvergence at its iteration limit."
        ),
        (
            "U has dchi/ddt=sqrt(mu)/r at the solution, hence 0.5 in the row above. S and L"
        ),
        (
            "are inherited through psi=alpha*chi^2. These roots are corners by the stated rule"
        ),
        "when their inherited truncation step is below the caller's 1% threshold.",
        "",
        "T uses a near-parabolic time series when 0<abs(1-e)<=1/64 and",
        (
            "abs((1-e)/(1+e))*tan(nu/2)^2<=1/16. The series stops at unchanged sum or 100 terms."
        ),
        (
            "The series and conic expression are the same time integral in the infinite-sum limit;"
        ),
        (
            "the finite 100-term truncation step and representative slopes are in the T rows."
        ),
        "",
        (
            "W has step -2*pi for increasing angle across each wrap (repeat at every full turn)."
        ),
        (
            "For a composed angular map both slopes multiply by its local derivative. For time"
        ),
        (
            "of flight, replace 2*pi with the orbital period: at nu2=nu1 the left time is one"
        ),
        (
            "period and the right time is zero. With p=mu=1,e=0 the step is -2*pi and both"
        ),
        (
            "slopes dt/dnu2 are 1, exactly the W row. Unwrap before linear uncertainty propagation."
        ),
        "",
        (
            "E is a special hazard: the point e=1 uses Barker mean anomaly, whereas the adjacent"
        ),
        (
            "regimes use elliptic/hyperbolic means. At fixed M=0.5 both neighboring limits are pi"
        ),
        (
            "but the point value differs. No single continuous uncertainty model crosses this input"
        ),
        (
            "convention. At fixed physical time with fixed p, e=1 is continuous instead (T)."
        ),
        "",
        (
            "V has path-dependent coordinate limits at e=hypot(f,g)=0 and at h=k=0. For example,"
        ),
        (
            "approach (f,g)=(0,0) along positive f: periapsis longitude is 0; along positive g:"
        ),
        (
            "it is pi/2. Along either ray its radial slope is 0; between paths the angle step is"
        ),
        "pi/2, a jump for std_dev=1e-6 rad. No unique gradient exists at the origin.",
        (
            "At h=k=0 the same two rays give raan 0 and pi/2 with radial slopes 0. Wrapped"
        ),
        (
            "argp and nu inherit these convention changes. Physical Cartesian states stay regular."
        ),
        "",
        (
            "D is a domain edge: nonpositive dimensions, e outside its conic interval, unreachable"
        ),
        (
            "radius, retrograde equinoctial pole, hyperbolic/parabolic asymptote, zero secular"
        ),
        (
            "rate or nonfinite output. One side has an error, so a numeric step and two slopes"
        ),
        (
            "do not exist and the corner/jump rule does not apply. At acos endpoints the valid"
        ),
        (
            "side slope diverges; at conic radius and period poles the value diverges too."
        ),
        "",
        (
            "H switches secular angle reduction at 1/epsilon: 2^23 for f32 and 2^52 for f64."
        ),
        (
            "The H rows include represented tau and rounded multiply/subtract on the left;"
        ),
        (
            "the right uses high-precision trigonometric reduction. Both slopes are 1 away"
        ),
        "from wraps, but the finite constant error makes a measurable step here.",
        (
            "At these enormous angles finite-precision subtraction is no longer a small-angle"
        ),
        "uncertainty model; retain turns separately. Wraps remain W jumps.",
        "",
        "## Reproduction",
        "",
        (
            "Generated by `python3 -I tools/oracle/gen_uncertainty_scope.py` using only local"
        ),
        (
            f"source formulas and mpmath {mp.__version__}, 50 digits. "
            "No external source text was read."
        ),
        (
            "The generator never calls the crate. `tests/plain_api_unchanged.rs` checks the table"
        ),
        "against public modules and the re-exported Float trait.",
        "",
    ]


def c_inventory() -> list[str]:
    """List both precisions of every C declaration, including exact helpers."""
    rows = [
        "",
        "## C entry points",
        "",
        "The C status return is exact. Scope applies to the numeric output and",
        "real inputs of the matching Rust function; pointers do not change that scope.",
        "",
        "| Public C function | Scope | Corresponding Rust operation or exclusion |",
        "|---|---|---|",
    ]
    scopes = {}
    for module, name, _ in public_functions():
        reason = "Float helper" if module == "Float" else OUT.get(module)
        if name in ARRAY_RECORDS:
            reason = "array fields in State input"
        scopes[name] = ("out: " + reason if reason else "in scope", f"{module}::{name}")
    header = (ROOT / "capi/include/ricemath_orbit.h").read_text()
    for line in header.splitlines():
        match = re.search(r"\b(rm_orbit_\w+)\(", line)
        if match and line.endswith(");"):
            name = match[1]
            short = name.removeprefix("rm_orbit_").removesuffix("_f32")
            scope, operation = scopes.get(
                short, ("out: exact helper", "status or version helper")
            )
            rows.append(f"| `{name}` | {scope} | {operation} |")
    return rows


def main() -> None:
    """Generate the complete inventory and the computed seam appendix."""
    text = [
        "# Uncertainty scope for orbit",
        "",
        (
            "Plain calls retain their signatures and results. This inventory defines the proposed"
        ),
        "uncertainty surface; it adds no uncertainty type or library behavior.",
        "",
        (
            "All real inputs must be finite. Units follow the caller's consistent "
            "length/time system;"
        ),
        (
            "angles are radians. Real fields of small records count as real inputs. Array inputs,"
        ),
        (
            "text/model helpers and Float helpers are outside this pilot. Integer selectors such as"
        ),
        "phasing revolutions stay exact even when the real arguments are in scope.",
        "",
        (
            "| Public function | Scope | Input limits or exclusion | Seams or exclusion | Source |"
        ),
        "|---|---|---|---|---|",
    ]
    for module, name, line in public_functions():
        path = "float" if module == "Float" else module
        source = f"[src/{path}.rs:{line}](../src/{path}.rs#L{line})"
        if module == "Float" or module in OUT or name in ARRAY_RECORDS:
            reason = (
                "floating-point helper; uncertainty plumbing is separate"
                if module == "Float"
                else "array fields in State input"
                if name in ARRAY_RECORDS
                else OUT[module]
            )
            text.append(
                f"| `{module}::{name}` | out: {reason} | {reason} | not applicable | {source} |"
            )
        else:
            limits, seams = LIMITS[name]
            text.append(
                f"| `{module}::{name}` | in scope | {limits} | {seams} | {source} |"
            )
    text += [
        "",
        "## How to read a seam",
        "",
        (
            "A step is right-hand value minus left-hand value at the same boundary; slopes"
        ),
        (
            "are with respect to the coordinate in the second column, holding other inputs fixed."
        ),
        "Calculations use mpmath at 50 decimal digits and show 15 significant digits.",
        (
            "The typical caller standard deviation is 1e-6 in output units (radians for angles)."
        ),
        (
            "For the very large L rows it is 1e-6 relative to the output, shown explicitly."
        ),
        (
            "Following the owner's rule, `corner` means abs(step) <= 0.01*std_dev, including"
        ),
        (
            "smooth joins; it does not assert that the two slopes differ. `jump` exceeds that"
        ),
        "threshold. A caller with a different standard deviation must classify again.",
        "",
        "The numbers are mathematical formula limits, before rounding in f32 or f64.",
        (
            "Rounding of every arithmetic operation is not itself an additional physical seam."
        ),
        (
            "No lookup tables or result clamps occur in the in-scope functions. Validation"
        ),
        "failures are domain boundaries, not a numeric value on the rejected side.",
        "",
        (
            "| Seam | Coordinate and fixed inputs | Left value | Right value | Step"
            " | Left slope | Right slope | Typical std_dev | Result |"
        ),
        "|---|---|---|---|---|---|---|---|---|",
    ]
    text += seam_rows()
    text += inherited_notes()
    text += [
        "",
        "For time_of_flight with nu2<nu1, the ellipse selects a forward full-turn arrival.",
        "As e approaches 1 from below that time diverges with the period, while the",
        "parabolic/hyperbolic signed time is finite and negative: an unbounded regime jump.",
        "The finite T rows describe forward nonwrapping arcs from nu1=0 to nu2>0.",
    ]
    text += c_inventory()
    (ROOT / "docs/uncertainty-scope.md").write_text("\n".join(text))


if __name__ == "__main__":
    with mp.workdps(50):
        main()
