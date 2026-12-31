# X09: two-line element sets and near-Earth SGP4

## Native ports and WebAssembly

Go and Ada now provide native `tle_checksum` and `parse_tle` ports (using each
language's naming conventions). WebAssembly/JavaScript calls the Rust functions;
Excel provides `ORBIT.TLE_CHECKSUM` and `ORBIT.PARSE_TLE`, including text fields.
All four replay `tests/data/tle.tsv` in place at the Rust test tolerance and check
invalid inputs. Go and Ada also have native `sgp4_init` and `sgp4_propagate` ports (`Sgp4Init`/`Sgp4Propagate`, `Sgp4_Init`/`Sgp4_Propagate`), replayed against `tests/data/sgp4.tsv` at the Rust bounds, with named errors. WebAssembly, Excel and the other languages do not have the propagator yet.
The older status notes below describe earlier tasks, before the Rust parser existed.

## Update, task ORBIT-SGP4-RS (Rust only)

Rust now provides `tle::tle_checksum`, `tle::parse_tle`, `sgp4_init` and
`sgp4_propagate`. The propagator is exported at the crate root with `Sgp4`,
`Sgp4Error` and `GravityConstants`. It is f64 only, allocation-free and no_std.

`sgp4_init(&Tle, GravityConstants)` prepares an immutable model.
`sgp4_propagate(&Sgp4, minutes)` returns TEME of date position in km and
velocity in km/s. WGS-72 is the default; WGS-84 is selectable. The recovered
period must be below 225 minutes; periods of 225 minutes or more return
`DeepSpaceNotSupported`, never a near-Earth result.

Named errors cover eccentricity out of range, negative/nonfinite mean motion,
decayed satellites, unsupported deep-space orbits and invalid numerical input.
Calls may use positive, negative or zero minutes in any order.

The implementation uses the equations of Spacetrack Report No. 3 section 6
and the safeguards and constants of AIAA 2006-6753 Rev 3 sections IV.A/B/E.
No program listing was ported or translated. `tests/sgp4.rs` replays all nine
near-Earth cases from Appendix D/E (158 vectors), plus five original Report 3
vectors, extracted by `tools/oracle/gen_sgp4.py` into `tests/data/sgp4.tsv`.
The modern results match within one last printed decimal place; the original
results use their section 13 precision note. See `spec/sgp4.yaml`.

Open work: deep-space SDP4, for periods of 225 minutes or more, including
lunar-solar and resonance terms, needs the equations of Hoots, Schumacher
and Glover (2004), a source that remains unavailable and unverified.
State-to-TLE fitting is also open. C, wasm, Python, Go, MATLAB, Excel, Ada,
Perl and Java SGP4 bindings are not supplied by this Rust row.
Excel has `ORBIT.PARSE_TLE` and `ORBIT.TLE_CHECKSUM`. It does not offer `sgp4_init`: the model is an opaque struct that a cell cannot hold (see `docs/excel-xll.md`).

To regenerate the table offline: a person fetches the AIAA paper from the address in `PROVENANCE.md`, compares its sha256 with the value there, and keeps the copy outside the repository. Report 3 is fetched the same way from its address in `PROVENANCE.md`. Neither PDF is not kept in the repository.

```sh
pdftotext -layout <downloaded AIAA paper> /tmp/orbit-aiaa.txt
pdftotext -layout <downloaded Report 3> /tmp/orbit-report3.txt
python3 tools/oracle/gen_sgp4.py --aiaa-text /tmp/orbit-aiaa.txt --str3-text /tmp/orbit-report3.txt
```

## Languages with the TLE functions

`parse_tle`, `tle_checksum` and `sgp4_init` are now in Python and Perl (as well as Rust, C, Go and Ada; the WebAssembly, JavaScript and Excel pages give the exceptions, see below).
`sgp4_propagate` is not in Python or Perl yet.

## Update, task ORBIT-LANG-REST-WASM-EXCEL

`sgp4_init` and `sgp4_propagate` are now in WebAssembly/JavaScript (`sgp4_init`, `sgp4_propagate`, `sgp4_free`, with a model handle) and in Excel (`SGP4_INIT`, `SGP4_PROPAGATE`). Go and Ada have native ports.
