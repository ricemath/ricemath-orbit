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
        ("R (under construction)", "docs/pages/under-construction.md#r"),
        ("Perl", "docs/perl.md"),
        ("Java (under construction)", "docs/pages/under-construction.md#java"),
        ("Ada (under construction)", "docs/pages/under-construction.md#ada"),
        ("Kotlin (under construction)", "docs/pages/under-construction.md#kotlin"),
        ("Fortran (under construction)", "docs/pages/under-construction.md#fortran"),
        ("MATLAB and Octave", "docs/matlab.md"),
        ("C# and .NET (under construction)", "docs/pages/under-construction.md#csharp"),
        ("Excel", "docs/excel.md"),
        ("PHP (under construction)", "docs/pages/under-construction.md#php"),
        ("Swift (under construction)", "docs/pages/under-construction.md#swift"),
        ("Visual Basic (under construction)", "docs/pages/under-construction.md#vb"),
    )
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
FIELDS = ("In plain words", "Inputs", "Result", "It fails when", "Method")


def normalize(name):
    """Compare Rust, camelCase and PascalCase names."""
    return name.replace("_", "").lower()


def sections(text):
    """Return level-three headings and their bodies, outside fenced examples."""
    text = re.sub(r"(?ms)^```[^\n]*\n.*?^```[^\n]*$", "", text)
    parts = re.split(r"(?m)^(#{2,3}) (.+)\n", text)
    return [(h, b) for level, h, b in zip(parts[1::3], parts[2::3], parts[3::3], strict=True) if level == "###"]


def words(body):
    """Extract exactly one paragraph after the shared label."""
    match = re.search(r"\*\*In plain words:\*\*[ \t]*(?:\n)?([^\n]+(?:\n(?!\n|\*\*)[^\n]+)*)", body)
    return match.group(1).strip() if match else ""


def public_names(root):
    """Read public module functions and methods of the re-exported Float trait."""
    lib = (root / "src/lib.rs").read_text()
    modules = re.findall(r"^pub mod (\w+);", lib, re.M)
    names = set(re.findall(r"^pub fn (\w+)", lib, re.M))
    for module in modules:
        names.update(re.findall(r"^pub fn (\w+)", (root / f"src/{module}.rs").read_text(), re.M))
    trait = (root / "src/float.rs").read_text().split("macro_rules!", 1)[0]
    names.update(re.findall(r"^    fn (\w+)", trait, re.M))
    return names


def check_page(name, text, canonical, required, reference=False):
    """Report each page fault with the page name and the function, if any."""
    if "<!-- user-page -->" not in text and not reference:
        return []
    faults = []
    if LANGUAGES not in text.splitlines():
        faults.append("missing Languages line")
    if not text.rstrip().endswith(FOOTER):
        faults.append("missing exact footer")
    special = pathlib.Path(name).name in ("functions.md", "under-construction.md")
    if not special and "## Release notes" not in text.splitlines():
        faults.append("missing Release notes section")
    technical = re.split(r"(?m)^## Technical notes\s*$", text)
    if len(technical) > 1 and re.search(r"(?m)^## ", technical[-1]):
        faults.append("Technical notes must be the last section")
    for banned in BANNED:
        if banned.lower() in technical[0].lower():
            faults.append(f"banned text: {banned}")
    found = {}
    for heading, body in sections(technical[0]):
        token = re.split(r"[\s(]", heading.strip("` "), maxsplit=1)[0].strip("`")
        key = normalize(token)
        if name.startswith("go/") and key.startswith("new"):
            key = key[3:]
        if key in canonical:
            if key in found:
                faults.append(f"duplicate function: {token}")
            found[key] = words(body)
            if found[key] != canonical[key] or not found[key]:
                faults.append(f"{token}: missing or changed In plain words paragraph")
            if reference:
                for field in FIELDS:
                    if f"**{field}:**" not in body:
                        faults.append(f"{token}: missing {field}")
    omitted = set()
    for line in re.findall(r"(?m)^Not in this language: (.+)$", text):
        for token in re.split(r"[,\s]+", line.strip()):
            key = normalize(token.strip("`"))
            if key not in canonical:
                faults.append(f"unknown omission: {token}")
            omitted.add(key)
    if reference or not special:
        for key in sorted(required - found.keys() - (set() if reference else omitted)):
            faults.append(f"missing function section: {key}")
    for key in omitted & found.keys():
        faults.append(f"function both documented and omitted: {key}")
    return [f"{name}: {fault}" for fault in faults]


def check(root):
    """Check the reference first, then only pages that opted into the page contract."""
    reference = root / "docs/pages/functions.md"
    if not reference.exists():
        return ["docs/pages/functions.md: missing reference page"]
    text = reference.read_text()
    canonical = {normalize(h): words(b) for h, b in sections(text)}
    required = {normalize(n) for n in public_names(root)}
    errors = check_page("docs/pages/functions.md", text, canonical, required, True)
    paths = [root / p for p in ("README.md", "python/README.md", "wasm/js/README.md", "go/README.md")]
    paths += sorted((root / "docs").glob("*.md")) + sorted((root / "docs/pages").glob("*.md"))
    for path in paths:
        if path.exists() and path != reference:
            errors.extend(check_page(path.relative_to(root).as_posix(), path.read_text(), canonical, required))
    return errors


def self_test():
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
    assert not check_page("go/README.md", good.replace("rafter_length", "NewRafterLength"), canonical, set(canonical))
    assert check_page("example.md", good.replace("rafter_length", "NewRafterLength"), canonical, set(canonical))
    print("check_pages: self-test passed")
    return 0


def main():
    """Run local checks or the fast fault tests."""
    if sys.argv[1:] == ["--self-test"]:
        return self_test()
    errors = check(pathlib.Path(__file__).resolve().parent.parent)
    for error in errors:
        print(error, file=sys.stderr)
    return int(bool(errors))


if __name__ == "__main__":
    sys.exit(main())
