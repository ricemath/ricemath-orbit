# tools/oracle

Python tools that make the fixtures. They need mpmath, numpy and scipy (the oracle environment of the
ricemath projects; no package is installed for this repository). The gate does not run them; it checks
their output with `tools/check_fixtures.py`.

| File | Job |
|---|---|
| `formulas.py` | The only Python text of the oracle: route O (the defining relations in mpmath at 60 digits, with an mpmath bisection for each equation), route S (an independent mpmath calculation: quadrature of the derivative relations, the integral forms of the Stumpff functions, the numerical integration of the two-body equations with `mpmath.odefun` at 35 digits for arcs up to 2 radians of mean motion and `|dt| <= 2` and the element route for longer arcs, the round trips of the element sets, the propagation residual of the Lambert solution, vis-viva, the orbit average of the J2 disturbing function) and route X (numpy float64 of the textbook forms, `scipy.optimize.brentq`, `scipy.integrate.solve_ivp`). |
| `gen_fixtures.py` | The grids, the input error rows, the condition scales and the tolerance factors. Writes `values.tsv`, `values_f32.tsv` and `MANIFEST`. It stops when routes O and S differ. |

Run from the repository root (about 3 minutes):

```
nice -n 10 <python with mpmath, numpy, scipy> -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
python3 -I tools/check_fixtures.py
```

A change of `formulas.py` or `gen_fixtures.py` changes their sha256 in `MANIFEST`, so the gate fails until
the generator is run again. Function rows do not run it and do not edit this directory.
