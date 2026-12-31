# Worker Notes: demand-5e6caccc0faf48aab74665fe0af74bfc
Task: ORBIT-INSTALL-TEXTS-STAY-TRUE-AFTER-A-RELEASE
Plan:
1. Search user-facing pages (README.md, docs/, language folders) for "not on", "not yet on", "not in" with NuGet, Maven Central, npm, CPAN, PyPI, or crates.io, and check csharp/*.csproj for Authors.
2. Update install texts to show the install command with Cargo.toml version first, then "If the registry does not have this version, build it from the source:" and build steps.
3. Add a gate check (and test) that fails when a user page says "not on", "not yet on", or "not in" with those registries, and update any existing check that expects the old wording.
4. Run focused tests and page checks, commit, and report.
