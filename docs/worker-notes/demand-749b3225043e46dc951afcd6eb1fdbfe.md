Plan: add parse_tle, tle_checksum, sgp4_init to python/ (ctypes, new module _tle.py) and perl/ (FFI wrapper), with tests against tests/data/tle.tsv.
Perl cannot be run here (no FFI::Platypus); Perl tests are written but unrun.
Python done+tested; Perl code/tests/docs written but not run (no FFI::Platypus here). Now running gate pieces.
