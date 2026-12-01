Document the 14 requested public functions using repository specs and implementation only.
Preserve summaries, signatures, behavior, tests, and fixtures; add concise usage, errors, examples, and related links.
Validate runnable examples, rustdoc links, and the declared project gate.
Read the five specs and implementation docs; confirmed the exact 14-function scope and existing precision edge cases. Next: add sections and root-path doctests without changing executable code.
- 2026-12-01T17:03:04Z launcher: no commit for 60 s; 91 s elapsed. Files changed so far: docs/worker-notes/demand-7eb6c93d3a04488c9a3ee45bd6dd561a.md.
Added Usage and See also to all 14 functions, plural Examples with crate-root imports, and explicit inherited errors. Focused doctests are running; next review documentation-only diff and run the full gate.
All 31 doctests passed; all 14 requested docs have the required heading order and Usage within eight lines. Full gate has passed fixture/spec, formatting, and lint checks and is running the complete test suites.
Full default/no_std suites passed; rustdoc rejected ambiguous function/module links for lambert and propagate. Made link targets explicitly functions, removed duplicate blank doc lines, and will rerun the gate.
Final verification: tools/gate.sh ended GATE GREEN, including all 31 doctests in default/no_std modes, warning-free rustdoc, fixture/report integrity, clippy, and the microcontroller build. Diff review confirms only function rustdoc changes in the five requested modules plus this required work note; work complete.
