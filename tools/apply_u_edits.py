import re

p = "src/uncertain.rs"
s = open(p).read()
s = s.replace(
    "/// A near-limit warning for `input` when `value +/- 2 std_dev` reaches the end `lo` or `hi`\n/// of its range (an open end counts as reached).",
    "/// A near-limit warning for `input` when `value +/- 2 std_dev` leaves the range: it goes\n/// below the closed end `lo` or reaches the open end `hi`.",
)
s = s.replace("value - w <= l", "value - w < l")
s = s.replace(
    "#[cfg(test)]\nmod tests {",
    "/// A near-limit warning for `input` when `cond` holds.\npub(crate) fn warn_if(cond: bool, input: &'static str) -> Option<Warning> {\n    cond.then_some(Warning {\n        kind: WarningKind::NearLimit,\n        input,\n    })\n}\n\n#[cfg(test)]\nmod tests {",
    1,
)
open(p, "w").write(s)

p = "src/lib.rs"
s = open(p).read()
s = s.replace("mod error;", "mod anomaly_u;\nmod error;", 1).replace(
    "pub mod tle;", "pub mod tle;\npub mod uncertain;", 1
)
open(p, "w").write(s)

p = "src/anomaly.rs"
s = open(p).read()
s = s.replace(
    "use crate::float::Float;\n",
    "use crate::float::Float;\n\npub use crate::anomaly_u::{\n    eccentric_from_true_propagate, eccentric_from_true_u, hyperbolic_from_true_propagate,\n    hyperbolic_from_true_u, mean_from_eccentric_propagate, mean_from_eccentric_u,\n    mean_from_hyperbolic_propagate, mean_from_hyperbolic_u, true_from_eccentric_propagate,\n    true_from_eccentric_u, true_from_hyperbolic_propagate, true_from_hyperbolic_u,\n};\n",
    1,
)
open(p, "w").write(s)
