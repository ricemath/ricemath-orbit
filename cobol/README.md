# COBOL

The programs call the C library (`libricemath_orbit_capi.a`) with GnuCOBOL (`cobc`).
Build the library with `cargo build --release -p ricemath-orbit-capi`, then:

```sh
mkdir -p target/cobol/lib && cp target/release/libricemath_orbit_capi.a target/cobol/lib/
cobc -x -free -I cobol/copybooks -o target/cobol/uex cobol/example/UEXAMPLE.cob \
  target/cobol/lib/libricemath_orbit_capi.a -lm -ldl -lpthread
./target/cobol/uex
```

The copybooks in `cobol/copybooks` are made by `cobol/tools/gen_cobol.py` (plain calls) and
`cobol/tools/gen_cobol_u.py` (the `-U` entries): do not edit them. `RMORBIT-U-DATA` holds the data items
and `RMORBIT-U-CALLS` holds one paragraph for each function. `cobol/tests/UREF.cob` replays
`tests/data/uncertain_reference.tsv`: run `python3 -I cobol/tools/gen_cobol_u.py --cases target/cobol/ucases.dat`
first. Plain calls do not change.
