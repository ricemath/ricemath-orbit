# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| mpmath | 1.4.1 | BSD-3-Clause | documentation | the oracle (routes O and S, including `mpmath.odefun` for the numerical integration of the two-body equations), imported by `tools/oracle/formulas.py` |
| numpy | 2.5.5 | BSD-3-Clause | documentation | route X values (float64 of the textbook forms) |
| scipy (`scipy.optimize.brentq`, `scipy.integrate.solve_ivp`) | 1.18.1 | BSD-3-Clause | documentation | route X values of the equations and of the propagation; source not read |
| Vallado, D. A., Fundamentals of Astrodynamics and Applications | as published | book (cite, no text copied) | text | named by the plan as a source; not read for the seed (`read: none`), not on the machine of the seed session |
| Izzo, D., Revisiting Lambert's problem (2015) | as published | paper (cite, no text copied) | text | named by the plan; not read; release 0.1 uses the universal-variable method instead |
| Walker, Ireland and Owens, A set of modified equinoctial orbit elements (1985) | as published | paper (cite, no text copied) | text | the usual source of the modified equinoctial set; not read |

The oracle packages live in a separate Python environment (owner approval 2026-11-30). The seed session
CALLED mpmath, numpy and scipy for values only; it did not READ their source to write the Rust code. The
Rust code is written new from the mathematical relations (Kepler's equation, the conic equation, the
universal Kepler equation with the Stumpff functions, the f and g functions, the perifocal frame, the
equinoctial frame, vis-viva, the time-of-flight equation of the universal-variable Lambert method, the
first-order secular J2 rates). No upstream code is ported. The stable forms of the stub docs (for example
`M = (1 - e) E + e (E - sin E)` with a series, the half-angle forms of the Stumpff functions, the stable
`g` function, `i = atan2(hypot(hx, hy), hz)`, the quotient forms of the Hohmann burns and
`A = sqrt(2 n1 n2) cos(theta / 2)` of the Lambert method) were derived in the seed session from these
relations and checked against the oracle.

The Python package poliastro (MIT, archived, named by the plan as a source): no poliastro code was read
or copied for this repository, and poliastro was not installed where the fixtures were made. There is no
independent astrodynamics package among the validation routes of the seed. A later row may add a
comparison with published test cases when a session reads them; that row adds the source as read in the
table above first.

Do not read (owner rule, see `AGENTS.md`): Numerical Recipes (any edition, also its code), GSL and any other
GPL or LGPL code. Their existence may be named; their text and code may not be read or copied.

Statement: the authors did not read, translate or run the source or tests of any LGPL or GPL library, of
Numerical Recipes or of poliastro while writing this repository. Nothing was downloaded.

## Citations

The citation table of the Rust page. The `Read` column says whether the text of the source was read for this
repository. A locator is the place in the source (chapter, section or page) that a claim cites; `missing`
means that no locator was read.

| Source | Read | Locator | Use |
|---|---|---|---|
| D. A. Vallado, *Fundamentals of Astrodynamics and Applications* | none | missing | Named by the plan. No text read. |
| D. Izzo, *Revisiting Lambert's problem* (2015) | none | missing | The Lambert function uses universal variables. It does not implement Izzo's method. |
| M. J. H. Walker, B. Ireland and J. Owens, *A set of modified equinoctial orbit elements* (1985) | none | missing | The usual source of the modified equinoctial set. No text read. |
| poliastro | none | missing | Named by the plan. No code read or copied. No validation comparison with that package. |
| Two-body mathematical relations | none | missing | No source text read. |
| numpy and scipy | none | reference values only | Reference values of validation route X. Source not read. |
| mpmath | none | reference values only | Reference values of validation routes O and S. Source not read. |
| D. A. Vallado, P. J. Crawford, R. Hujsak and T. S. Kelso, *Revisiting Spacetrack Report #3* (AIAA, 2006) | none | missing | Approved by the owner (question c6a8ed98) as the source of the two-line-element mean elements. Text not on the machine of the x09 run; no formula, locator or table read. |

A citation in this table does not claim that its text was read.
| https://celestrak.org/publications/AIAA/2006-6753/AIAA-2006-6753-Rev3.pdf | 2026-12-22 | 3720341442fcda0d22c51c1803700e0921b63872e85f9576772ba28d4ec1d07d | docs/sources/aiaa-2006-6753-rev3.pdf |
| https://celestrak.org/NORAD/documentation/spacetrk.pdf | 2026-12-22 | 0ac48df7724b857c14431764a7baa0bf9aa64e570e3941b7244a15cdaea708bd | docs/sources/spacetrack-report-3.pdf |
