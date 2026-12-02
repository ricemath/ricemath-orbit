Repair attempt: resolve generator lint and function-budget findings.
Read repository rules and inspect generator before editing.
Preserve Lambert behavior and generated reference data; verify focused tests and gate.
Reproduced pyright, vulture, and refurb findings; graph index has no symbols, so inspected named files directly.
Reduced generator functions and reused formulas math context; lint exposed branch complexity, now split case construction from row evaluation.
All four reported lint tools pass; focused Rust tests pass in std and no_std modes. Regenerated both data files: SHA-256 unchanged.
Complete: generator now has five functions and no lambdas (eight with the three Lambert bound functions); pyright, vulture, refurb, and ruff pass. Both data hashes unchanged; focused std/no_std tests pass; full gate ends GATE GREEN.
