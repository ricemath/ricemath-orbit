"""C ABI declarations and deterministic shared-library loading."""

import ctypes as c
import os
import sys
from pathlib import Path


class LibraryNotFoundError(OSError):
    """The configured library or repository build could not be loaded."""


def load() -> c.CDLL:
    """Load the explicit override, or the repository release build."""
    filename = (
        "ricemath_orbit_capi.dll"
        if sys.platform == "win32"
        else "libricemath_orbit_capi" + (".dylib" if sys.platform == "darwin" else ".so")
    )
    default = Path(__file__).resolve().parents[2] / "target/release" / filename
    override = os.environ.get("RICEMATH_ORBIT_LIB")
    try:
        return c.CDLL(override if override is not None else str(default))
    except OSError as error:
        message = f"Library not found: RICEMATH_ORBIT_LIB={override!r}; repository build={default}"
        raise LibraryNotFoundError(message) from error


class ErrorDetail(c.Structure):
    """Caller-owned C error detail, including numeric validity flags."""

    _fields_ = [
        ("code", c.c_int32),
        ("set", c.c_uint32),
        ("expected", c.c_uint64),
        ("found", c.c_uint64),
        ("index", c.c_uint64),
        ("expected_value", c.c_double),
        ("found_value", c.c_double),
        ("field", c.c_char * 32),
        ("reason", c.c_char * 128),
    ]


LIB = load()
STRUCTS = {}
for _suffix, _float in (("", c.c_double), ("_f32", c.c_float)):
    for _name, _fields in {
        "State": "r v",
        "Classical": "p e i raan argp nu",
        "Equinoctial": "p f g h k l",
        "Lambert": "v1 v2",
        "Hohmann": "dv1 dv2 tof",
        "BiElliptic": "dv1 dv2 dv3 tof",
        "J2Rates": "raan_dot argp_dot mean_anomaly_dot",
    }.items():
        STRUCTS[_name + _suffix] = type(
            _name + _suffix,
            (c.Structure,),
            {
                "_fields_": [
                    (field, _float * 3 if _name in {"State", "Lambert"} else _float)
                    for field in _fields.split()
                ]
            },
        )

# Export order matches capi/src/lib.rs; each declaration ends in out, detail.
DECLARATIONS = [
    (name, params, kinds, result)
    for name, params, kinds, result in (
        line.split("|")
        for line in """\
true_from_eccentric|eccentric_anomaly e||float
eccentric_from_true|true_anomaly e||float
mean_from_eccentric|eccentric_anomaly e||float
true_from_hyperbolic|hyperbolic_anomaly e||float
hyperbolic_from_true|true_anomaly e||float
mean_from_hyperbolic|hyperbolic_anomaly e||float
eccentric_from_mean|mean_anomaly e||float
hyperbolic_from_mean|mean_anomaly e||float
true_from_parabolic_mean|mean_anomaly||float
parabolic_mean_from_true|true_anomaly||float
true_from_mean|mean_anomaly e||float
stumpff_c2|psi||float
stumpff_c3|psi||float
classical_to_state|elements mu|0:*Classical|State
state_to_classical|state mu|0:*State|Classical
equinoctial_to_state|elements mu|0:*Equinoctial|State
state_to_equinoctial|state mu|0:*State|Equinoctial
classical_to_equinoctial|elements|0:*Classical|Equinoctial
equinoctial_to_classical|elements|0:*Equinoctial|Classical
propagate|state dt mu|0:*State|State
j2_rates|a e i mu j2 r_eq||J2Rates
hohmann|r1 r2 mu||Hohmann
bielliptic|r1 rb r2 mu||BiElliptic
plane_change|v angle||float
combined_plane_change|v1 v2 angle||float
universal_anomaly|r0 rv0 alpha dt mu||float
sun_synchronous_inclination|a e raan_dot mu j2 r_eq||float
lambert|r1 r2 tof mu direction|0:*float,1:*float,4:i32|Lambert
nodal_period|a e i mu j2 r_eq||float
apsidal_period|a e i mu j2 r_eq||float
sun_synchronous_semi_major_axis|e i raan_dot mu j2 r_eq||float
time_of_flight|p e nu1 nu2 mu||float
true_at_time|p e nu0 dt mu||float
departure_delta_v|r v_inf mu||float
rendezvous_phase_angle|r1 r2 mu||float
phasing|r phase revs mu|2:u32|Hohmann
""".splitlines()
    )
]
PROTOTYPES = {}
for _name, _args, _return in (
    ("error_kind", [c.c_int32], c.c_int32),
    ("error_kind_name", [c.c_int32], c.c_char_p),
    ("version", [], c.c_char_p),
):
    _function = getattr(LIB, "rm_orbit_" + _name)
    for _attribute, _value in (("argtypes", _args), ("restype", _return)):
        setattr(_function, _attribute, _value)
    PROTOTYPES["rm_orbit_" + _name] = (_function, _return)
for _name, _params, _kinds, _result in DECLARATIONS:
    for _suffix, _float in (("", c.c_double), ("_f32", c.c_float)):
        _types = {
            "float": _float,
            "u32": c.c_uint32,
            "i32": c.c_int32,
            **{
                key: value
                for key, value in STRUCTS.items()
                if key.endswith("_f32") == bool(_suffix)
            },
        }
        _types.update({key.removesuffix("_f32"): value for key, value in list(_types.items())})
        _output = _types[_result]
        _function = getattr(LIB, "rm_orbit_" + _name + _suffix)
        _args = [
            c.POINTER(_types[kind[1:]]) if kind.startswith("*") else _types[kind]
            for kind in (
                dict(item.split(":") for item in _kinds.split(",") if item).get(str(i), "float")
                for i, _ in enumerate(_params.split())
            )
        ] + [c.POINTER(_output), c.POINTER(ErrorDetail)]
        for _attribute, _value in (("argtypes", _args), ("restype", c.c_int32)):
            setattr(_function, _attribute, _value)
        PROTOTYPES[_function.__name__] = (_function, _output)
