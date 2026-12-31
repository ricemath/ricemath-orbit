# Language coverage

Each language folder of this library should have each function of the C header. A few functions are
not yet in some languages. The functions of each language are in `tools/language_gaps/LANGUAGE.txt`. It only
becomes shorter. A function that a language cannot have gets a row in the table below, with the
technical reason. The tool `tools/check_language_functions.py` checks the table and the list.

| language | function | reason |
| --- | --- | --- |
| excel-xll | sgp4_init | Returns an opaque rm_orbit_sgp4 record of 64 uint64 words; numeric cells cannot preserve every word exactly and this XLL has no opaque model handle interface. |
