# Language coverage

Each language folder of this library should have each function of the C header. A few functions are
not yet in some languages. The functions of each language are in `tools/language_gaps/LANGUAGE.txt`. It only
becomes shorter. A function that a language cannot have gets a row in the table below, with the
technical reason. The tool `tools/check_language_functions.py` checks the table and the list.

| language | function | reason |
| --- | --- | --- |

The f64 caller-buffer batch contract is exposed in Rust, C and Python. Other
bindings retain their scalar calls; these four table wrappers are outside their
current API scope.

| Language | Function | Reason |
|---|---|---|
| wasm | eccentric_from_mean_batch | Caller-buffer table API is scoped to Rust, C and Python; use scalar calls in this binding. |
| wasm | true_from_mean_batch | Caller-buffer table API is scoped to Rust, C and Python; use scalar calls in this binding. |
| wasm | stumpff_c2_batch | Caller-buffer table API is scoped to Rust, C and Python; use scalar calls in this binding. |
| wasm | cr3bp_angular_rate_batch | Caller-buffer table API is scoped to Rust, C and Python; use scalar calls in this binding. |
| go | eccentric_from_mean_batch | Caller-buffer table API is scoped to Rust, C and Python; use scalar calls in this binding. |
| go | true_from_mean_batch | Caller-buffer table API is scoped to Rust, C and Python; use scalar calls in this binding. |
| go | stumpff_c2_batch | Caller-buffer table API is scoped to Rust, C and Python; use scalar calls in this binding. |
| go | cr3bp_angular_rate_batch | Caller-buffer table API is scoped to Rust, C and Python; use scalar calls in this binding. |
| ada | eccentric_from_mean_batch | Caller-buffer table API is scoped to Rust, C and Python; use scalar calls in this binding. |
| ada | true_from_mean_batch | Caller-buffer table API is scoped to Rust, C and Python; use scalar calls in this binding. |
| ada | stumpff_c2_batch | Caller-buffer table API is scoped to Rust, C and Python; use scalar calls in this binding. |
| ada | cr3bp_angular_rate_batch | Caller-buffer table API is scoped to Rust, C and Python; use scalar calls in this binding. |
| r | eccentric_from_mean_batch | Caller-buffer table API is scoped to Rust, C and Python; use scalar calls in this binding. |
| r | true_from_mean_batch | Caller-buffer table API is scoped to Rust, C and Python; use scalar calls in this binding. |
| r | stumpff_c2_batch | Caller-buffer table API is scoped to Rust, C and Python; use scalar calls in this binding. |
| r | cr3bp_angular_rate_batch | Caller-buffer table API is scoped to Rust, C and Python; use scalar calls in this binding. |
| java | eccentric_from_mean_batch | Caller-buffer table API is scoped to Rust, C and Python; use scalar calls in this binding. |
| java | true_from_mean_batch | Caller-buffer table API is scoped to Rust, C and Python; use scalar calls in this binding. |
| java | stumpff_c2_batch | Caller-buffer table API is scoped to Rust, C and Python; use scalar calls in this binding. |
| java | cr3bp_angular_rate_batch | Caller-buffer table API is scoped to Rust, C and Python; use scalar calls in this binding. |
| csharp | eccentric_from_mean_batch | Caller-buffer table API is scoped to Rust, C and Python; use scalar calls in this binding. |
| csharp | true_from_mean_batch | Caller-buffer table API is scoped to Rust, C and Python; use scalar calls in this binding. |
| csharp | stumpff_c2_batch | Caller-buffer table API is scoped to Rust, C and Python; use scalar calls in this binding. |
| csharp | cr3bp_angular_rate_batch | Caller-buffer table API is scoped to Rust, C and Python; use scalar calls in this binding. |
| fortran | eccentric_from_mean_batch | Caller-buffer table API is scoped to Rust, C and Python; use scalar calls in this binding. |
| fortran | true_from_mean_batch | Caller-buffer table API is scoped to Rust, C and Python; use scalar calls in this binding. |
| fortran | stumpff_c2_batch | Caller-buffer table API is scoped to Rust, C and Python; use scalar calls in this binding. |
| fortran | cr3bp_angular_rate_batch | Caller-buffer table API is scoped to Rust, C and Python; use scalar calls in this binding. |
| cobol | eccentric_from_mean_batch | Caller-buffer table API is scoped to Rust, C and Python; use scalar calls in this binding. |
| cobol | true_from_mean_batch | Caller-buffer table API is scoped to Rust, C and Python; use scalar calls in this binding. |
| cobol | stumpff_c2_batch | Caller-buffer table API is scoped to Rust, C and Python; use scalar calls in this binding. |
| cobol | cr3bp_angular_rate_batch | Caller-buffer table API is scoped to Rust, C and Python; use scalar calls in this binding. |
| perl | eccentric_from_mean_batch | Caller-buffer table API is scoped to Rust, C and Python; use scalar calls in this binding. |
| perl | true_from_mean_batch | Caller-buffer table API is scoped to Rust, C and Python; use scalar calls in this binding. |
| perl | stumpff_c2_batch | Caller-buffer table API is scoped to Rust, C and Python; use scalar calls in this binding. |
| perl | cr3bp_angular_rate_batch | Caller-buffer table API is scoped to Rust, C and Python; use scalar calls in this binding. |
| matlab | eccentric_from_mean_batch | Caller-buffer table API is scoped to Rust, C and Python; use scalar calls in this binding. |
| matlab | true_from_mean_batch | Caller-buffer table API is scoped to Rust, C and Python; use scalar calls in this binding. |
| matlab | stumpff_c2_batch | Caller-buffer table API is scoped to Rust, C and Python; use scalar calls in this binding. |
| matlab | cr3bp_angular_rate_batch | Caller-buffer table API is scoped to Rust, C and Python; use scalar calls in this binding. |
| excel | eccentric_from_mean_batch | Caller-buffer table API is scoped to Rust, C and Python; use scalar calls in this binding. |
| excel | true_from_mean_batch | Caller-buffer table API is scoped to Rust, C and Python; use scalar calls in this binding. |
| excel | stumpff_c2_batch | Caller-buffer table API is scoped to Rust, C and Python; use scalar calls in this binding. |
| excel | cr3bp_angular_rate_batch | Caller-buffer table API is scoped to Rust, C and Python; use scalar calls in this binding. |
| excel-xll | eccentric_from_mean_batch | Caller-buffer table API is scoped to Rust, C and Python; use scalar calls in this binding. |
| excel-xll | true_from_mean_batch | Caller-buffer table API is scoped to Rust, C and Python; use scalar calls in this binding. |
| excel-xll | stumpff_c2_batch | Caller-buffer table API is scoped to Rust, C and Python; use scalar calls in this binding. |
| excel-xll | cr3bp_angular_rate_batch | Caller-buffer table API is scoped to Rust, C and Python; use scalar calls in this binding. |
| excel-xll | sgp4_init | Returns an opaque rm_orbit_sgp4 record of 64 uint64 words; numeric cells cannot preserve every word exactly and this XLL has no opaque model handle interface. |
| wasm | *_i64 | bigint integers use the same Ratio entry points as exact ratios; JavaScript has no separate i64 input type |
| go | *_ratio | the forms of this language come with its own task |
| go | *_i64 | the forms of this language come with its own task |
| ada | *_ratio | the forms of this language come with its own task |
| ada | *_i64 | the forms of this language come with its own task |
| r | *_ratio | the forms of this language come with its own task |
| r | *_i64 | the forms of this language come with its own task |
| java | *_ratio | the forms of this language come with its own task |
| java | *_i64 | the forms of this language come with its own task |
| csharp | *_ratio | the forms of this language come with its own task |
| csharp | *_i64 | the forms of this language come with its own task |
| fortran | *_ratio | the forms of this language come with its own task |
| fortran | *_i64 | the forms of this language come with its own task |
| cobol | *_ratio | the forms of this language come with its own task |
| cobol | *_i64 | the forms of this language come with its own task |
| perl | *_ratio | the forms of this language come with its own task |
| perl | *_i64 | the forms of this language come with its own task |
| matlab | *_ratio | the forms of this language come with its own task |
| matlab | *_i64 | the forms of this language come with its own task |
| excel | *_ratio | the forms of this language come with its own task |
| excel | *_i64 | the forms of this language come with its own task |
| excel-xll | *_ratio | the forms of this language come with its own task |
| excel-xll | *_i64 | the forms of this language come with its own task |
