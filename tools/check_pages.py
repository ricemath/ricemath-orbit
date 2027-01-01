"""Check shared user-page words and public API coverage, without third-party packages."""

import pathlib
import re
import sys

BASE = "https://github.com/ricemath/ricemath-orbit/blob/main/"
LANGUAGES = "**Languages:** " + " | ".join(
    f"[{label}]({BASE}{target})"
    for label, target in (
        ("Rust", "README.md"), ("Go", "go/README.md"),
        ("Python", "python/README.md"),
        ("JavaScript and TypeScript", "wasm/js/README.md"), ("C", "docs/c-api.md"),
        ("R", "r/README.md"),
        ("Perl", "docs/perl.md"),
        ("Java", "java/README.md"),
        ("Ada (under construction)", "docs/pages/under-construction.md#ada"),
        ("Kotlin", "kotlin/README.md"),
        ("Fortran", "fortran/README.md"),
        ("MATLAB and Octave", "docs/matlab.md"),
        ("C# and .NET", "csharp/README.md"),
        ("Excel", "docs/excel.md"),
        ("PHP", "php/README.md"),
        ("Swift", "swift/README.md"),
        ("Visual Basic", "vb/README.md"),
        ("COBOL", "cobol/README.md"),
    )
)
ADA_LANGUAGES = LANGUAGES.replace(
    f"[Ada (under construction)]({BASE}docs/pages/under-construction.md#ada)",
    f"[Ada]({BASE}docs/ada.md)",
)
FOOTER = (
    "---\n**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\nCopyright (c) 2026 Kevin J. Rice. Licensed under the "
    f"[MIT licence]({BASE}LICENSE-MIT) or the [Apache Licence 2.0]({BASE}LICENSE-APACHE), "
    "at your option.\n\n<!-- user-page -->"
)
BANNED = (
    "factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture",
    "route O", "route X", "not yet published", "names no overlap",
)
RUST_ONLY_MODULES = ("tle", "sgp4")
# Pages that must also cover the TLE and SGP4 functions: a section or a "Not in this language" line.
TLE_PAGES = {"python/README.md", "docs/c-api.md", "java/README.md"}
FULL_PAGES = {"go/README.md", "docs/go.md", "docs/ada.md", "wasm/js/README.md", "docs/wasm.md",
              "docs/excel.md"} | TLE_PAGES
PREPARING = "<!-- package: in preparation -->"
PREPARING_PAGES = {"kotlin/README.md", "php/README.md", "swift/README.md", "vb/README.md"}
FIELDS = ("In plain words", "Inputs", "Result", "It fails when", "Method")


def normalize(name: str, *, go: bool = False) -> str:
    """Compare Rust, camelCase and PascalCase names."""
    key = name.removeprefix("rm_orbit_").replace("_", "").lower()
    return key.removeprefix("new") if go else key


def sections(text: str) -> list[tuple[str, str]]:
    """Return level-three headings and their bodies, outside fenced examples."""
    text = re.sub(r"(?ms)^```[^\n]*\n.*?^```[^\n]*$", "", text)
    parts = re.split(r"(?m)^(#{2,3}) (.+)\n", text)
    return [(h, b) for level, h, b in
            zip(parts[1::3], parts[2::3], parts[3::3], strict=True) if level == "###"]


def words(body: str) -> str:
    """Extract exactly one paragraph after the shared label."""
    match = re.search(r"\*\*In plain words:\*\*[ \t]*(?:\n)?([^\n]+(?:\n(?!\n|\*\*)[^\n]+)*)", body)
    return match.group(1).strip() if match else ""


def public_names(root: pathlib.Path) -> set[str]:
    """Read public module functions and methods of the re-exported Float trait."""
    lib = (root / "src/lib.rs").read_text()
    modules = re.findall(
        r'(?:^#\[path\s*=\s*"([^"\n]+)"\]\s*\n)?^pub mod (\w+);',
        lib, re.MULTILINE,
    )
    names = set(re.findall(r"^pub fn (\w+)", lib, re.MULTILINE))
    for declared_path, module in modules:
        source = (root / "src" / (declared_path or f"{module}.rs")).read_text()
        names.update(re.findall(r"^pub fn (\w+)", source, re.MULTILINE))
    trait = (root / "src/float.rs").read_text().split("macro_rules!", 1)[0]
    names.update(re.findall(r"^    fn (\w+)", trait, re.MULTILINE))
    return names


def page_faults(text: str, *, special: bool) -> list[str]:
    """Check shared links, footer, releases and the final technical section."""
    faults = []
    if not any(line in text.splitlines() for line in (LANGUAGES, ADA_LANGUAGES)):
        faults.append("missing Languages line")
    if not text.rstrip().endswith(FOOTER):
        faults.append("missing exact footer")
    if not special and "## Release notes" not in text.splitlines():
        faults.append("missing Release notes section")
    technical = re.split(r"(?m)^## Technical notes\s*$", text)
    if len(technical) > 2 or (len(technical) == 2 and re.search(r"(?m)^## ", technical[-1])):
        faults.append("Technical notes must be the last section")
    faults.extend(f"banned text: {b}" for b in BANNED if b.lower() in technical[0].lower())
    return faults


def function_faults(name: str, text: str, canonical: dict[str, str],
                    required: set[str], *, reference: bool) -> list[str]:
    """Match function sections and explicitly named omissions."""
    faults, found = [], {}
    go = name.startswith("go/") or name == "docs/go.md"
    for heading, body in sections(text.split("## Technical notes", 1)[0]):
        token = re.split(r"[\s(]", heading.strip("` "), maxsplit=1)[0].strip("`")
        key = normalize(token, go=go)
        if key not in canonical:
            continue
        if key in found:
            faults.append(f"duplicate function: {token}")
        found[key] = words(body)
        if found[key] != canonical[key] or not found[key]:
            faults.append(f"{token}: missing or changed In plain words paragraph")
        if reference:
            faults.extend(f"{token}: missing {f}" for f in FIELDS if f"**{f}:**" not in body)
    omitted = {normalize(t.strip("`"), go=go)
               for line in re.findall(r"(?m)^Not in this language: (.+)$", text)
               for t in re.split(r"[,\s]+", line.strip())}
    faults.extend(f"unknown omission: {k}" for k in omitted - canonical.keys())
    missing = required - found.keys() - (set() if reference else omitted)
    faults.extend(f"missing function section: {k}" for k in sorted(missing))
    faults.extend(f"function both documented and omitted: {k}" for k in omitted & found.keys())
    return faults


def check_page(name: str, text: str, canonical: dict[str, str], required: set[str],
               *, reference: bool = False) -> list[str]:
    """Report each page fault with its page name."""
    if "<!-- user-page -->" not in text and not reference:
        return []
    special = pathlib.Path(name).name in ("functions.md", "under-construction.md",
                                       "numbers-with-an-uncertainty.md")
    faults = page_faults(text, special=special)
    preparing = name in PREPARING_PAGES and PREPARING in text.splitlines()
    if (reference or not special) and not preparing:
        faults.extend(function_faults(name, text, canonical, required, reference=reference))
    return [f"{name}: {fault}" for fault in faults]


def check(root: pathlib.Path) -> list[str]:
    """Check the reference first, then only pages that opted into the page contract."""
    reference = root / "docs/pages/functions.md"
    if not reference.exists():
        return ["docs/pages/functions.md: missing reference page"]
    text = reference.read_text()
    canonical = {normalize(h): words(b) for h, b in sections(text)}
    names = public_names(root)
    required = {normalize(n) for n in names}
    errors = check_page("docs/pages/functions.md", text, canonical, required, reference=True)
    headings = {h for h, _ in sections(text)}
    errors.extend(f"docs/pages/functions.md: missing Rust header: {n}" for n in names - headings)
    paths = [root / p for p in
             ("README.md", "python/README.md", "wasm/js/README.md", "go/README.md", "r/README.md",
              "java/README.md", "csharp/README.md", "fortran/README.md", "cobol/README.md",
              "kotlin/README.md", "php/README.md", "swift/README.md", "vb/README.md")]
    paths += sorted((root / "docs").glob("*.md")) + sorted((root / "docs/pages").glob("*.md"))
    paths.append(root / "docs/guide/numbers-with-an-uncertainty.md")
    # Bindings of these modules are checked where they are implemented.
    lib = (root / "src/lib.rs").read_text()
    rust_only = {normalize(n) for m in RUST_ONLY_MODULES if f"pub mod {m};" in lib
                 for n in re.findall(r"^pub fn (\w+)", (root / f"src/{m}.rs").read_text(),
                                     re.MULTILINE)}
    for path in paths:
        if path.exists() and path != reference:
            rel = path.relative_to(root).as_posix()
            errors.extend(check_page(rel, path.read_text(), canonical,
                                     required if rel in FULL_PAGES else required - rust_only))
    return errors


def self_test() -> int:
    """Given each damaged page, when checked, then report its path and specific fault."""
    canonical = {"rafterlength": "Tells you how long to cut a rafter."}
    body = "### rafter_length\n\n**In plain words:** Tells you how long to cut a rafter.\n\n"
    good = f"# Example\n{LANGUAGES}\n{body}## Release notes\nReady.\n\n{FOOTER}"
    cases = [(good, ""), (good.replace(body, ""), "missing function"),
             (good.replace("Tells you", "Shows you"), "changed In plain words"),
             (good.replace(FOOTER, "<!-- user-page -->"), "footer"),
             (good.replace(LANGUAGES, ""), "Languages"),
             (good.replace("## Release notes", "## Changes"), "Release notes")]
    cases += [(good.replace("Ready.", banned), "banned text") for banned in BANNED]
    cases += [(good.replace(body, "Not in this language: rafter_length\n"), ""),
              (good.replace("rafter_length", "RafterLength"), ""),
              (good.replace("rafter_length", "rafterLength"), ""),
              (good.replace("Ready.", "## Technical notes\nfixture"), ""),
              (good.replace("Ready.", "## Technical notes\nfixture\n## Later\n"), "last section")]
    for text, expected in cases:
        errors = check_page("example.md", text, canonical, set(canonical))
        assert (any(expected in e for e in errors) if expected else not errors), errors
        assert all(e.startswith("example.md:") for e in errors), errors
    assert not check_page("go/README.md", good.replace("rafter_length", "NewRafterLength"),
                          canonical, set(canonical))
    assert check_page("example.md", good.replace("rafter_length", "NewRafterLength"),
                          canonical, set(canonical))
    for name in ("go/README.md", "docs/go.md"):
        page = good.replace(body, "Not in this language: NewRafterLength\n")
        assert not check_page(name, page, canonical, set(canonical))
    assert not check_page("example.md", good.replace(LANGUAGES, ADA_LANGUAGES),
                          canonical, set(canonical))
    ref = good.replace(body, body + "".join(f"**{f}:** value\n\n" for f in FIELDS[1:]))
    assert not check_page("functions.md", ref, canonical, set(canonical), reference=True)
    for field in FIELDS[1:]:
        bad = ref.replace(f"**{field}:**", "")
        errors = check_page("functions.md", bad, canonical, set(canonical), reference=True)
        assert any(f"missing {field}" in e for e in errors), errors
    # Given a TLE page, when a function has no section and no omission line, then it fails.
    for name in sorted(TLE_PAGES):
        assert name in FULL_PAGES
        none = good.replace(body, "")
        errs = check_page(name, none, canonical, set(canonical))
        assert any("missing function section" in e for e in errs)
        line = good.replace(body, "Not in this language: rafter_length\n")
        assert not check_page(name, line, canonical, set(canonical))
    # Given a language page in preparation, when checked, then functions are not required.
    for name in sorted(PREPARING_PAGES):
        page = good.replace(body, PREPARING + "\n")
        assert not check_page(name, page, canonical, set(canonical))
        # Given the same page without the marker line, then it is a fault.
        errs = check_page(name, page.replace(PREPARING, ""), canonical, set(canonical))
        assert any("missing function section" in e for e in errs), errs
    print("check_pages: self-test passed")
    return 0


def main() -> int:
    """Run local checks or the fast fault tests."""
    if sys.argv[1:] == ["--self-test"]:
        return self_test()
    errors = check(pathlib.Path(__file__).resolve().parent.parent)
    for error in errors:
        print(error, file=sys.stderr)
    return int(bool(errors))


if __name__ == "__main__":
    sys.exit(main())
