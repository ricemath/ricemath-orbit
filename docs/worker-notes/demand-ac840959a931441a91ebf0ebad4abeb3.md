Trim the Lambert bounds implementation to the 400-line budget.
Preserve public behavior, independent oracle routes, and fixture coverage.
Inspect the existing changes, reuse oracle helpers, then run focused tests and the project gate.
Focused tests pass; consolidating repeated energy/domain checks and keeping all 48 successful geometries per precision.
Moved energy properties into oracle replay so the same tilted geometries drive all three routes; consolidated generator error cases without changing their order.
Both feature modes pass; shortening shared documentation and retaining all replay/domain/energy checks before full gate validation.
Gate rejected compact YAML because its spec reader requires block entries; restored those and simplified private geometry direction to a boolean.
