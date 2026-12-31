# Gate step of the descriptions for assistants. Sourced by tools/gate.sh, after the C library is built.
step "Assistants: an entry for each Python function, true examples, a word search that finds them"
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_ORBIT_LIB="$PWD/target/release/libricemath_orbit_capi.so" python3 tools/check_assistant.py pyrmathorbit --self-test
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_ORBIT_LIB="$PWD/target/release/libricemath_orbit_capi.so" python3 tools/check_assistant.py pyrmathorbit
