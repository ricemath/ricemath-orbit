"""Vulture allowlist: public OrbitError attributes that user code reads."""

from pyrmathorbit import OrbitError, check

# Read by callers as e.kind and e.position; set in OrbitError.__init__.
_ = OrbitError.kind
_ = OrbitError.position
_ = OrbitError.expected
_ = OrbitError.found
_ = OrbitError.index
_ = OrbitError.expected_value
_ = OrbitError.found_value

# Public raise helper used by _functions.py.
_ = check
