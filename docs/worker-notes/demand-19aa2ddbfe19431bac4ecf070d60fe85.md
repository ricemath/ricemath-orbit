I will resolve the three retained Python merge conflicts while preserving both interfaces.
I will inspect batch coverage and the retained R generator failure, then fix missing integration.
I will run focused Rust, Python, C and generator checks as applicable; the factory owns the full gate.
Resolved the two Python test conflicts; batch stubs now live in the generator input. Regeneration exposed the number-form generator's scalar-only assumption; added focused integration regressions before fixing it.
The R failure reproduced as AttributeError at parse_args; explicit unsupported batch exports now leave scalar generation unchanged and --check passes. Python generator now models buffer signatures without scalar dispatch; regenerated stubs preserve both merge sides. mw-test rejected Rust arguments, so focused cargo tests are running directly.
Rust batch bits and new integration tests pass; previous sverif documentation/count/replay failures also pass. Page, user-text, bibliography and language coverage checks pass. Added the repository-only integration test exclusion to the package list; checking C parity, no_std, lint and Python importers next.
