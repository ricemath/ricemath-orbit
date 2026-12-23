Plan: add parse_tle, tle_checksum, sgp4_init to python/ (ctypes, new module _tle.py) and perl/ (FFI wrapper), with tests against tests/data/tle.tsv.
Perl cannot be run here (no FFI::Platypus); Perl tests are written but unrun.
Python done+tested; Perl code/tests/docs written but not run (no FFI::Platypus here). Now running gate pieces.
- 2026-12-23T11:52:28Z launcher: no commit for 60 s; 191 s elapsed. Files changed so far: CHANGELOG.md, docs/expansion/x09-further-element-sets-two-lin.md, docs/python.md, docs/worker-notes/demand-749b3225043e46dc951afcd6eb1fdbfe.md, perl/MANIFEST, perl/lib/Math/RiceMath/Orbit.pm, perl/lib/Math/RiceMath/Orbit/FFI.pm, perl/t/04-tle.t, python/pyrmathorbit/__init__.pyi, python/pyrmathorbit/_functions.py, python/pyrmathorbit/_tle.py, python/tests/test_tle.py.
