"""Vulture allowlist: public OrbitError attributes that user code reads."""

# Read by callers as e.kind and e.position; set in OrbitError.__init__.
OrbitError.kind  # noqa: B018
OrbitError.position  # noqa: B018
OrbitError.expected  # noqa: B018
OrbitError.found  # noqa: B018
OrbitError.index  # noqa: B018
OrbitError.expected_value  # noqa: B018
OrbitError.found_value  # noqa: B018
check  # noqa: B018 - public raise helper used by _functions.py
