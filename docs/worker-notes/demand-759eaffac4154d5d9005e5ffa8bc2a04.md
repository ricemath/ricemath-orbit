I will inspect the retained package test failures and current number form docs.
I will fix the missing helper reference and README example coverage within scope.
I will run the focused Rust tests and relevant number form/lint checks, not the full gate.
The package-only test had a missing helper module; test now checks Python inline and skips when tools/ is absent.
I added matching runnable snippets for README number-form examples after the review found an example mismatch.
Focused checks are running; broad docs tests hit unrelated missing C library, and lint baseline join is absent.
