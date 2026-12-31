I will inspect the retained package test failures and current number form docs.
I will fix the missing helper reference and README example coverage within scope.
I will run the focused Rust tests and relevant number form/lint checks, not the full gate.
The package-only test had a missing helper module; test now checks Python inline and skips when tools/ is absent.
I added matching runnable snippets for README number-form examples after the review found an example mismatch.
Focused checks are running; broad docs tests hit unrelated missing C library, and lint baseline join is absent.
Extracted packaged crate test passed: 2/2 tests, including offline-safe skip behavior with tools/ absent.
README example matcher passed after formatting the added ratio snippet; number-form check and fmt check passed.
Clippy and focused ruff checks are running; no full gate run per session instruction.
Clippy, ruff, rustfmt, complete number-form check, direct test, README matcher, and packaged test all passed.
The full tools/gate.sh remains unrun because this session explicitly reserves it for factory merge checks.
