# Gate step of the function lists of the languages. Sourced by tools/gate.sh, after the C library is built.
step "Languages: each function of the C header, and the names of the C library"
python3 -I tools/check_language_functions.py --self-test
python3 -I tools/check_language_functions.py
python3 -I tools/check_language_functions.py --exports target/release/libricemath_orbit_capi.so
