# Milestone ORBIT-MS-RELEASE-e4a609ee: Release: the next version

- ORBIT-MUTANTS-5-LAMBERT | Orbit tests: kill the 23 mutants that the tests do not catch in src/lambert.rs. | 4ff356f45ba98c6860a8606d11cca7ecbb82d94f
- ORBIT-MUTANTS-6-PROPAGATE-KEPLER | Orbit tests: kill the 39 mutants that the tests do not catch in src/propagate.rs and src/kepler.rs. | a56f54f68ebd6d1f75c937e24b4af9f326b4d312
- ORBIT-PYTHON-PYO3-PYRMATHORBIT | Python pyrmathorbit by pyo3: a compiled module with the same names as the ctypes package, inside the same wheel | none (closed without a recorded merge)
  - ORBIT-PYTHON-PYO3-PYRMATHORBIT-1 | pyo3 package python/pyo3 with module pyrmathorbit._native_pyo3 and the exception classes of _errors.py | 583d5cc1574580cac194d6dadcfb28643f3f5797
    - ORBIT-PYTHON-WHEEL-PYRMATHORBIT | Python wheel pyrmathorbit: the Rust C library inside a platform wheel, import package pyrmathorbit, gate step, wheel workflow | 6a302c004da3804a6a0d28ea69b692f2ebe10858
  - ORBIT-PYTHON-PYO3-PYRMATHORBIT-2 | pyo3 module: every public function of the ctypes package, with parity test and .pyi stubs | 27b28174ed4fb5b20eb1630b88aab28b8d25dc49
  - ORBIT-PYTHON-PYO3-PYRMATHORBIT-3 | pyo3 replay, __init__ switch, maturin wheel, wheels workflow, gate wheel step and docs | 59609e432e2410cb350f51372f3d9573236c2992
