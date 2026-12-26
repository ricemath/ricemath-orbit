"""Bibliography register of the public functions (standard library only).

  python3 -I tools/bibliography.py --check   fail when the register is wrong or a file is stale
  python3 -I tools/bibliography.py --write   write works.bib, the bibliography page, the rustdoc
                                             "# References" parts, the "Sources" lines of the
                                             function page and the README line
  --root DIR                                 use another tree (the tests use a small sample)

Inputs: docs/bibliography/works.toml, docs/bibliography/functions.toml,
docs/bibliography/first-gaps.txt, docs/missing-citations.txt, docs/methods/<module>.md,
src/*.rs, spec/*.yaml. See docs/bibliography/README.md.
"""

import argparse
import pathlib
import re
import sys
import tomllib
from typing import Any

Entry = dict[str, Any]

READ_RANK = {"none": 0, "via": 1, "direct": 2}
KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
WORK_KINDS = {"paper", "book", "standard", "report", "dataset", "web", "code"}
MARK_START = "<!-- bibliography:start -->"
MARK_END = "<!-- bibliography:end -->"
BASE = "https://github.com/ricemath/ricemath-orbit/blob/main/"
IMPL = re.compile(r"^impl(?:<[^>]*>)?\s+(?:[\w:<>, ]+?\s+for\s+)?(\w+)")
IMPL_ANY = re.compile(r"^impl(?:<[^>]*>)?\s+(?:[\w:<>, ]+?\s+for\s+)?(\w+)", re.MULTILINE)
PUBFN = re.compile(r"^(\s*)pub fn (\w+)")
READ_WORDS = {
    "direct": "the text was read",
    "via": "known only through another work that was read",
    "none": "nobody read it; the register keeps it as a named source only",
}
HOW = "run python3 -I tools/bibliography.py --write"


def slug(heading: str) -> str:
    """Return the anchor of a heading, as GitHub writes it."""
    return re.sub(r"[^\w\- ]", "", heading.strip().lower()).replace(" ", "-")


def scan_src(root: pathlib.Path) -> dict[str, tuple[pathlib.Path, int]]:
    """Return name -> (path, line index) of every public function outside test modules."""
    found: dict[str, tuple[pathlib.Path, int]] = {}
    for path in sorted((root / "src").glob("*.rs")):
        owner = None
        for number, line in enumerate(path.read_text(encoding="utf-8").split("\n")):
            if line.startswith("#[cfg(test)]"):
                break
            match = IMPL.match(line)
            if match:
                owner = match.group(1)
            elif line.startswith("}"):
                owner = None
            match = PUBFN.match(line)
            if match:
                name = match.group(2)
                if match.group(1) and owner:
                    name = f"{owner}::{name}"
                found[name] = (path, number)
    return found


def type_names(root: pathlib.Path) -> set[str]:
    """Return the names of the types that src/ declares or implements."""
    names: set[str] = set()
    for path in (root / "src").glob("*.rs"):
        text = path.read_text(encoding="utf-8")
        names.update(re.findall(r"^\s*(?:pub )?(?:struct|enum|trait) (\w+)", text, re.MULTILINE))
        names.update(IMPL_ANY.findall(text))
    return names


def load_toml(path: pathlib.Path) -> dict[str, Any]:
    """Return the tables of a TOML file, or an empty dict when it is missing."""
    if not path.exists():
        return {}
    return tomllib.loads(path.read_text(encoding="utf-8"))


def load_names(path: pathlib.Path) -> dict[str, str]:
    """Return name -> reason for each line of a name list."""
    out: dict[str, str] = {}
    if path.exists():
        for line in path.read_text(encoding="utf-8").split("\n"):
            if line.strip():
                name, _, reason = line.partition("\t")
                out[name] = reason
    return out


def split_sections(text: str) -> dict[str, str]:
    """Return anchor -> body for each heading of a Markdown text."""
    parts: dict[str, str] = {}
    head: str | None = None
    body: list[str] = []
    for line in text.split("\n"):
        heading = re.match(r"^#{1,6} (.+)$", line)
        if heading:
            if head is not None:
                parts[head] = "\n".join(body)
            head, body = slug(heading.group(1)), []
        else:
            body.append(line)
    if head is not None:
        parts[head] = "\n".join(body)
    return parts


class Register:
    """The register files and the public functions of one tree."""

    def __init__(self, root: pathlib.Path) -> None:
        """Read the register files and scan src/ under root."""
        self.root = root
        bib = root / "docs/bibliography"
        self.works = load_toml(bib / "works.toml")
        self.functions = load_toml(bib / "functions.toml")
        self.first = load_names(bib / "first-gaps.txt")
        self.gaps = load_names(root / "docs/missing-citations.txt")
        self.src = scan_src(root)
        self.types = type_names(root)
        self.sections: dict[str, dict[str, str]] = {}
        self.memo: dict[str, bool] = {}

    def method_text(self, entry: Entry) -> str | None:
        """Return the text of the section that the method key names, or None."""
        file_part, _, fragment = entry.get("method", "").partition("#")
        path = self.root / file_part
        if not file_part or not fragment or not path.exists():
            return None
        if file_part not in self.sections:
            self.sections[file_part] = split_sections(path.read_text(encoding="utf-8"))
        return self.sections[file_part].get(fragment)

    def complete(self, name: str, depth: int = 0) -> bool:
        """Say whether the function has a full source or a full derivation."""
        if name in self.memo:
            return self.memo[name]
        entry = self.functions.get(name)
        result = False
        if entry is not None and depth < 8:
            kind = entry.get("kind")
            text = self.method_text(entry)
            if kind == "same-as":
                result = self.complete(entry.get("of", ""), depth + 1)
            elif kind in ("definition", "derived"):
                word = "Definition" if kind == "definition" else "Derivation"
                pattern = re.compile(rf"^{word}\.", re.MULTILINE)
                result = text is not None and pattern.search(text) is not None
            else:
                result = any(
                    ref.get("read") in ("direct", "via")
                    and ref.get("locator", "missing") not in ("", "missing")
                    for ref in entry.get("refs", [])
                )
        self.memo[name] = result
        return result

    def complete_or_covered(self, name: str) -> bool:
        """Say whether the function is complete itself or through its Type::* entry."""
        return self.complete(name) or self.complete(name.partition("::")[0] + "::*")

    def work_read(self) -> dict[str, str]:
        """Return the strongest read state of each work, over every ref."""
        state = dict.fromkeys(self.works, "none")
        for entry in self.functions.values():
            for ref in entry.get("refs", []):
                work, read = ref.get("work"), ref.get("read", "none")
                if work in state and READ_RANK.get(read, 0) > READ_RANK[state[work]]:
                    state[work] = read
        return state

    def covered(self, name: str) -> bool:
        """Say whether a name exists in src/ (a Type::* name needs the type)."""
        if name in self.src:
            return True
        owner, sep, member = name.partition("::")
        return bool(sep) and member == "*" and owner in self.types


def check_missing(reg: Register) -> list[str]:
    """Return an error for each public function that has no entry and no gap line."""
    errors = []
    for name in sorted(reg.src):
        star = name.partition("::")[0] + "::*"
        if name not in reg.functions and star not in reg.functions and name not in reg.gaps:
            errors.append(
                f"{name}: public function has no entry in docs/bibliography/functions.toml "
                f"and is not in docs/missing-citations.txt; add an entry with kind, method "
                f"and refs, or add the line '{name}<TAB>reason'",
            )
    return errors


def check_ref(reg: Register, name: str, ref: Entry) -> list[str]:
    """Return the errors of one ref of one function."""
    work, read = ref.get("work"), ref.get("read")
    errors = []
    if work not in reg.works:
        errors.append(f"{name}: ref names work '{work}' that is not in works.toml")
    if ref.get("role") not in ROLES:
        errors.append(f"{name}: ref to '{work}' needs role one of {sorted(ROLES)}")
    if read not in READ_RANK:
        errors.append(f"{name}: ref to '{work}' needs read = direct, via or none")
    if read == "via" and ref.get("via") not in reg.works:
        errors.append(f"{name}: ref to '{work}' has read = via but 'via' is missing or unknown")
    if read in ("direct", "via") and ref.get("locator", "missing") in ("", "missing"):
        errors.append(
            f"{name}: ref to '{work}' is read {read} but has no locator; "
            f"write the page, section or equation",
        )
    return errors


def check_entry(reg: Register, name: str, entry: Entry) -> list[str]:
    """Return the errors of one function entry."""
    errors = []
    if not reg.covered(name):
        errors.append(f"{name}: does not exist in src/; remove the entry or fix the name")
    if entry.get("kind") not in KINDS:
        errors.append(f"{name}: kind must be one of {sorted(KINDS)}")
    if entry.get("kind") == "same-as":
        if entry.get("of") not in reg.functions:
            errors.append(f"{name}: same-as needs of = a function that has an entry")
        return errors
    if reg.method_text(entry) is None:
        errors.append(
            f"{name}: method key '{entry.get('method', '')}' names no file or no heading; "
            f"write the section in docs/methods/<module>.md",
        )
    for ref in entry.get("refs", []):
        errors.extend(check_ref(reg, name, ref))
    if name in reg.gaps and reg.complete(name):
        errors.append(f"{name}: is complete; remove it from docs/missing-citations.txt")
    if name not in reg.gaps and not reg.complete(name):
        errors.append(
            f"{name}: is not complete (no derivation and no read ref with a locator); "
            f"add '{name}<TAB>reason' to docs/missing-citations.txt",
        )
    return errors


def check_gaps(reg: Register) -> list[str]:
    """Return the errors of the gap list."""
    errors = []
    for name in sorted(reg.gaps):
        if name not in reg.first:
            errors.append(
                f"{name}: gap name is not in docs/bibliography/first-gaps.txt; "
                f"that list only gets shorter",
            )
        if not reg.covered(name):
            errors.append(f"{name}: gap name does not exist in src/")
    return errors


def check_works(reg: Register) -> list[str]:
    """Return the errors of the works table."""
    errors = []
    for key, work in sorted(reg.works.items()):
        if work.get("kind") not in WORK_KINDS:
            errors.append(f"work {key}: kind must be one of {sorted(WORK_KINDS)}")
        errors.extend(
            f"work {key}: missing '{field}'"
            for field in ("authors", "title", "year", "checked")
            if field not in work
        )
    return errors


def check_specs(reg: Register) -> list[str]:
    """Return the errors of the work: keys of the spec citations."""
    errors = []
    state = reg.work_read()
    for path in sorted((reg.root / "spec").glob("*.yaml")):
        lines = path.read_text(encoding="utf-8").split("\n")
        for number, line in enumerate(lines):
            match = re.match(r"^\s+work:\s*(\S+)", line)
            if not match:
                continue
            key = match.group(1)
            where = f"{path.name}:{number + 1}"
            if key not in reg.works:
                errors.append(f"{where}: citation names work '{key}' that is not in works.toml")
                continue
            for after in lines[number + 1 : number + 4]:
                read = re.match(r"^\s+read:\s*(\S+)", after)
                if read and READ_RANK.get(read.group(1), 0) > READ_RANK[state[key]]:
                    errors.append(
                        f"{where}: read {read.group(1)} says more than the register "
                        f"({state[key]}) for work '{key}'",
                    )
    return errors


def check_written(reg: Register) -> list[str]:
    """Return an error for each written file that differs from what --write gives."""
    errors = []
    for path, text in render(reg).items():
        target = reg.root / path
        if not target.exists() or target.read_text(encoding="utf-8") != text:
            errors.append(f"{path}: differs from what --write gives; {HOW}")
    return errors


def check(root: pathlib.Path) -> list[str]:
    """Return every problem of the register under root."""
    reg = Register(root)
    errors = check_missing(reg)
    for name, entry in sorted(reg.functions.items()):
        errors.extend(check_entry(reg, name, entry))
    errors.extend(check_gaps(reg))
    errors.extend(check_works(reg))
    errors.extend(check_specs(reg))
    errors.extend(check_written(reg))
    return errors


def author_short(work: Entry) -> str:
    """Return the short author text of a work."""
    names = [a.split(",")[0].strip() for a in work["authors"]]
    if len(names) > 2:
        return f"{names[0]} et al."
    return " and ".join(names)


def cite(work: Entry) -> str:
    """Return the full citation of a work."""
    text = f"{', '.join(work['authors'])} ({work['year']}). {work['title']}."
    for field in ("container", "volume", "issue", "pages", "publisher", "edition"):
        if field in work:
            text += f" {field}: {work[field]}."
    if "doi" in work:
        text += f" doi:{work['doi']}."
    return text


def bib(reg: Register) -> str:
    """Return the text of works.bib."""
    out = ["% Generated by tools/bibliography.py --write. Do not edit by hand.\n"]
    for key, work in sorted(reg.works.items()):
        kind = {"paper": "article", "book": "book", "report": "techreport"}.get(
            work["kind"],
            "misc",
        )
        out.extend(
            (
                f"@{kind}{{{key},",
                "  author = {" + " and ".join(work["authors"]) + "},",
                "  title = {" + work["title"] + "},",
            ),
        )
        out.append(f"  year = {{{work['year']}}},")
        tags = (
            ("container", "journal" if kind == "article" else "note"),
            ("volume", "volume"),
            ("issue", "number"),
            ("pages", "pages"),
            ("publisher", "publisher"),
            ("edition", "edition"),
            ("doi", "doi"),
            ("url", "url"),
        )
        out.extend(f"  {tag} = {{{work[field]}}}," for field, tag in tags if field in work)
        out.append("}\n")
    return "\n".join(out) + "\n"


def page(reg: Register) -> str:
    """Return the text of the bibliography page."""
    state = reg.work_read()
    users: dict[str, list[str]] = {key: [] for key in reg.works}
    for name, entry in sorted(reg.functions.items()):
        for ref in entry.get("refs", []):
            if ref.get("work") in users and name not in users[ref["work"]]:
                users[ref["work"]].append(name)
    done = sum(1 for name in reg.src if reg.complete_or_covered(name))
    out = [
        "# Bibliography",
        "",
        "Generated by `tools/bibliography.py --write`. Do not edit by hand.",
        "",
        (
            f"Public functions: {len(reg.src)}. With a complete source and method: {done}. "
            f"In the gap list: {len(reg.gaps)}."
        ),
        "",
    ]
    for key, work in sorted(reg.works.items()):
        names = ", ".join(f"`{n}`" for n in users[key]) or "none"
        out += [
            f"## {key}",
            "",
            cite(work),
            "",
            f"- Kind: {work['kind']}.",
            f"- Publication data checked: {work['checked']}.",
            f"- Read state: {state[key]}: {READ_WORDS[state[key]]}.",
            f"- Functions: {names}.",
            "",
        ]
    return "\n".join(out)


def ref_line(work: Entry, ref: Entry) -> str:
    """Return the rustdoc line of one ref."""
    note = f"{author_short(work)} ({work['year']}), {work['title']}"
    if ref.get("locator", "missing") not in ("", "missing"):
        note += f", {ref['locator']}"
    else:
        note += ", locator missing"
    via = f" via {ref.get('via')}" if ref.get("read") == "via" else ""
    return f"/// - {note}; role: {ref.get('role')}; read: {ref.get('read')}{via}."


def references(reg: Register, name: str) -> list[str] | None:
    """Return the lines of the rustdoc "# References" part, or None when no entry exists."""
    entry = reg.functions.get(name)
    if entry is None:
        return None
    lines = ["/// # References", "///"]
    if entry.get("kind") == "same-as":
        lines.append(f"/// - Same method as [`{entry['of']}`]; see its references.")
    else:
        lines.extend(
            ref_line(reg.works[ref["work"]], ref)
            for ref in entry.get("refs", [])
            if ref.get("work") in reg.works
        )
        lines.append(f"/// - Method: `{entry['method']}`.")
    if name in reg.gaps:
        lines.append(f"/// - Gap: {reg.gaps[name]}.")
    elif reg.complete(name):
        lines.append("/// - Status: complete.")
    return lines


def put_block(lines: list[str], number: int, block: list[str]) -> None:
    """Put the References block at the end of the doc comment of the function at number."""
    top = number
    while top > 0 and lines[top - 1].lstrip().startswith("#["):
        top -= 1
    start = top
    while start > 0 and lines[start - 1].startswith("///"):
        start -= 1
    if start == top:
        return
    for index in range(start, top):
        if lines[index] == "/// # References":
            cut = index - 1 if lines[index - 1] == "///" else index
            del lines[cut:top]
            top = cut
            break
    lines[top:top] = ["///", *block]


def rewrite_rust(reg: Register) -> dict[str, str]:
    """Return the new text of each Rust file that has functions with entries."""
    edits: dict[pathlib.Path, list[tuple[int, list[str]]]] = {}
    for name, (path, number) in reg.src.items():
        block = references(reg, name)
        if block is not None:
            edits.setdefault(path, []).append((number, block))
    out = {}
    for path, items in edits.items():
        lines = path.read_text(encoding="utf-8").split("\n")
        for number, block in sorted(items, reverse=True):
            put_block(lines, number, block)
        out[str(path.relative_to(reg.root))] = "\n".join(lines)
    return out


def strip_sources(lines: list[str]) -> list[str]:
    """Return the page lines without the Sources lines (and the blank line before each)."""
    out: list[str] = []
    for line in lines:
        if line.startswith("**Sources:**"):
            if out and out[-1] == "":
                out.pop()
            continue
        out.append(line)
    return out


def heading_lines(lines: list[str]) -> list[int]:
    """Return the line numbers of the headings that are not inside a code fence."""
    found, fence = [], False
    for index, line in enumerate(lines):
        if line.startswith("```"):
            fence = not fence
        if not fence and re.match(r"^#{1,6} ", line):
            found.append(index)
    return found


def rewrite_page(reg: Register) -> dict[str, str]:
    """Return the function page with one Sources line at the end of each function section."""
    path = reg.root / "docs/pages/functions.md"
    if not path.exists():
        return {}
    lines = strip_sources(path.read_text(encoding="utf-8").split("\n"))
    heads = heading_lines(lines)
    inserts: dict[int, str] = {}
    for position, start in enumerate(heads):
        heading = re.match(r"^### (\w+)$", lines[start])
        if not heading or heading.group(1) not in reg.functions:
            continue
        name = heading.group(1)
        end = heads[position + 1] if position + 1 < len(heads) else len(lines)
        while end > start + 1 and lines[end - 1] == "":
            end -= 1
        state = "gap: " + reg.gaps[name] if name in reg.gaps else "complete"
        method = reg.functions[name]["method"].split("/", 2)[2]
        inserts[end] = f"**Sources:** [{name} method](../methods/{method}); {state}."
    result: list[str] = []
    for index, line in enumerate(lines):
        if index in inserts:
            result.extend(["", inserts[index]])
        result.append(line)
    return {"docs/pages/functions.md": "\n".join(result)}


def readme_line(reg: Register) -> str:
    """Return the README block with the true counts."""
    done = sum(1 for name in reg.src if reg.complete_or_covered(name))
    return (
        f"{MARK_START}\n"
        f"Sources: {done} of {len(reg.src)} public functions show a complete source or "
        f"derivation and a method page. The other functions are listed, each with its reason, "
        f"in the [list of missing sources]({BASE}docs/missing-citations.txt). "
        f"The [bibliography]({BASE}docs/pages/bibliography.md) names every work.\n"
        f"{MARK_END}"
    )


def rewrite_readme(reg: Register) -> dict[str, str]:
    """Return the README with the Sources block."""
    path = reg.root / "README.md"
    if not path.exists():
        return {}
    text = path.read_text(encoding="utf-8")
    block = readme_line(reg)
    footer = "\n---\n**[justanyone"
    if MARK_START in text and MARK_END in text:
        head, _, rest = text.partition(MARK_START)
        text = head + block + rest.partition(MARK_END)[2]
    elif footer in text:
        head, sep, tail = text.rpartition(footer)
        text = head.rstrip("\n") + "\n\n" + block + "\n" + sep + tail
    else:
        text = text.rstrip("\n") + "\n\n" + block + "\n"
    return {"README.md": text}


def render(reg: Register) -> dict[str, str]:
    """Return the text of every written file, by path."""
    out = {"docs/bibliography/works.bib": bib(reg), "docs/pages/bibliography.md": page(reg)}
    out.update(rewrite_rust(reg))
    out.update(rewrite_page(reg))
    out.update(rewrite_readme(reg))
    return out


def main() -> int:
    """Run --check or --write."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--write", action="store_true")
    parser.add_argument("--root", default=str(pathlib.Path(__file__).resolve().parent.parent))
    args = parser.parse_args()
    root = pathlib.Path(args.root)
    if args.write:
        for rel, text in render(Register(root)).items():
            target = root / rel
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_text(text, encoding="utf-8")
        return 0
    if args.check:
        errors = check(root)
        sys.stdout.write("".join(f"bibliography: {error}\n" for error in errors))
        if errors:
            sys.stdout.write(f"bibliography: {len(errors)} problem(s)\n")
            return 1
        sys.stdout.write("bibliography: ok\n")
        return 0
    parser.print_help()
    return 2


if __name__ == "__main__":
    sys.exit(main())
