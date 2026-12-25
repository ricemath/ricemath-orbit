#!/usr/bin/env python3
"""Bibliography register of the public functions (standard library only).

  python3 -I tools/bibliography.py --check   fail when the register is wrong or a written file is stale
  python3 -I tools/bibliography.py --write   write works.bib, the bibliography page, the rustdoc
                                             "# References" parts, the "Sources" lines of the function
                                             page and the README line
  --root DIR                                 use another tree (the tests use a small sample)

Inputs: docs/bibliography/works.toml, docs/bibliography/functions.toml, docs/bibliography/first-gaps.txt,
docs/missing-citations.txt, docs/methods/<module>.md, src/*.rs, spec/*.yaml. See docs/bibliography/README.md.
"""
import argparse
import pathlib
import re
import sys
import tomllib

READ_RANK = {"none": 0, "via": 1, "direct": 2}
KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
WORK_KINDS = {"paper", "book", "standard", "report", "dataset", "web", "code"}
MARK_START = "<!-- bibliography:start -->"
MARK_END = "<!-- bibliography:end -->"
IMPL = re.compile(r"^impl(?:<[^>]*>)?\s+(?:[\w:<>, ]+?\s+for\s+)?(\w+)")
PUBFN = re.compile(r"^(\s*)pub fn (\w+)")


def slug(heading):
    text = re.sub(r"[^\w\- ]", "", heading.strip().lower())
    return text.replace(" ", "-")


def scan_src(root):
    """name -> (path, line index) of every public function outside test modules."""
    found = {}
    for path in sorted((root / "src").glob("*.rs")):
        owner = None
        lines = path.read_text(encoding="utf-8").split("\n")
        for number, line in enumerate(lines):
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


def type_names(root):
    names = set()
    for path in (root / "src").glob("*.rs"):
        text = path.read_text(encoding="utf-8")
        names.update(re.findall(r"^\s*(?:pub )?(?:struct|enum|trait) (\w+)", text, re.MULTILINE))
        names.update(re.findall(r"^impl(?:<[^>]*>)?\s+(?:[\w:<>, ]+?\s+for\s+)?(\w+)", text, re.MULTILINE))
    return names


class Register:
    def __init__(self, root):
        self.root = root
        bib = root / "docs/bibliography"
        self.works = self.load(bib / "works.toml")
        self.functions = self.load(bib / "functions.toml")
        self.first = self.names(bib / "first-gaps.txt", False)
        self.gaps = self.names(root / "docs/missing-citations.txt", True)
        self.src = scan_src(root)
        self.types = type_names(root)
        self.sections = {}
        self.memo = {}

    @staticmethod
    def load(path):
        if not path.exists():
            return {}
        return tomllib.loads(path.read_text(encoding="utf-8"))

    @staticmethod
    def names(path, with_reason):
        out = {}
        if path.exists():
            for line in path.read_text(encoding="utf-8").split("\n"):
                if line.strip():
                    name, _, reason = line.partition("\t")
                    out[name] = reason
        return out

    def method_text(self, entry):
        """Text of the section named by the method key, or None."""
        target = entry.get("method", "")
        file_part, _, fragment = target.partition("#")
        path = self.root / file_part
        if not file_part or not fragment or not path.exists():
            return None
        if file_part not in self.sections:
            parts, head, body = {}, None, []
            for line in path.read_text(encoding="utf-8").split("\n"):
                heading = re.match(r"^#{1,6} (.+)$", line)
                if heading:
                    if head is not None:
                        parts[head] = "\n".join(body)
                    head, body = slug(heading.group(1)), []
                else:
                    body.append(line)
            if head is not None:
                parts[head] = "\n".join(body)
            self.sections[file_part] = parts
        return self.sections[file_part].get(fragment)

    def complete(self, name, depth=0):
        if name in self.memo:
            return self.memo[name]
        entry = self.functions.get(name)
        result = False
        if entry is not None and depth < 8:
            kind = entry.get("kind")
            text = self.method_text(entry)
            if kind == "same-as":
                result = self.complete(entry.get("of", ""), depth + 1)
            elif kind == "definition":
                result = text is not None and re.search(r"^Definition\.", text, re.MULTILINE) is not None
            elif kind == "derived":
                result = text is not None and re.search(r"^Derivation\.", text, re.MULTILINE) is not None
            else:
                result = any(
                    ref.get("read") in ("direct", "via") and ref.get("locator", "missing") not in ("", "missing")
                    for ref in entry.get("refs", [])
                )
        self.memo[name] = result
        return result

    def work_read(self):
        """Strongest read state of each work, over every ref."""
        state = {key: "none" for key in self.works}
        for entry in self.functions.values():
            for ref in entry.get("refs", []):
                work, read = ref.get("work"), ref.get("read", "none")
                if work in state and READ_RANK.get(read, 0) > READ_RANK[state[work]]:
                    state[work] = read
        return state

    def covered(self, name):
        if name in self.src:
            return True
        owner, sep, member = name.partition("::")
        return bool(sep) and member == "*" and owner in self.types


def check(root):
    reg = Register(root)
    errors = []
    for name in sorted(reg.src):
        owner = name.partition("::")[0] + "::*"
        if name not in reg.functions and owner not in reg.functions and name not in reg.gaps:
            errors.append(f"{name}: public function has no entry in docs/bibliography/functions.toml and is not in docs/missing-citations.txt; add an entry with kind, method and refs, or add the line '{name}<TAB>reason'")
    for name, entry in sorted(reg.functions.items()):
        if not reg.covered(name):
            errors.append(f"{name}: does not exist in src/; remove the entry or fix the name")
        if entry.get("kind") not in KINDS:
            errors.append(f"{name}: kind must be one of {sorted(KINDS)}")
        if entry.get("kind") == "same-as":
            if entry.get("of") not in reg.functions:
                errors.append(f"{name}: same-as needs of = a function that has an entry")
            continue
        if reg.method_text(entry) is None:
            errors.append(f"{name}: method key '{entry.get('method', '')}' names no file or no heading; write the section in docs/methods/<module>.md")
        for ref in entry.get("refs", []):
            work = ref.get("work")
            if work not in reg.works:
                errors.append(f"{name}: ref names work '{work}' that is not in works.toml")
            if ref.get("role") not in ROLES:
                errors.append(f"{name}: ref to '{work}' needs role one of {sorted(ROLES)}")
            read = ref.get("read")
            if read not in READ_RANK:
                errors.append(f"{name}: ref to '{work}' needs read = direct, via or none")
            if read == "via" and ref.get("via") not in reg.works:
                errors.append(f"{name}: ref to '{work}' has read = via but 'via' is missing or names no work")
            if read in ("direct", "via") and ref.get("locator", "missing") in ("", "missing"):
                errors.append(f"{name}: ref to '{work}' is read {read} but has no locator; write the page, section or equation")
        if name in reg.gaps and reg.complete(name):
            errors.append(f"{name}: is complete; remove it from docs/missing-citations.txt")
        if name not in reg.gaps and not reg.complete(name):
            errors.append(f"{name}: is not complete (no derivation and no read ref with a locator); add '{name}<TAB>reason' to docs/missing-citations.txt")
    for name in sorted(reg.gaps):
        if name not in reg.first:
            errors.append(f"{name}: gap name is not in docs/bibliography/first-gaps.txt; that list only gets shorter")
        if not reg.covered(name):
            errors.append(f"{name}: gap name does not exist in src/")
    for key, work in sorted(reg.works.items()):
        if work.get("kind") not in WORK_KINDS:
            errors.append(f"work {key}: kind must be one of {sorted(WORK_KINDS)}")
        for field in ("authors", "title", "year", "checked"):
            if field not in work:
                errors.append(f"work {key}: missing '{field}'")
    errors.extend(check_specs(reg))
    for path, text in render(reg).items():
        target = root / path
        if not target.exists() or target.read_text(encoding="utf-8") != text:
            errors.append(f"{path}: differs from what --write gives; run python3 -I tools/bibliography.py --write")
    return errors


def check_specs(reg):
    errors = []
    state = reg.work_read()
    for path in sorted((reg.root / "spec").glob("*.yaml")):
        lines = path.read_text(encoding="utf-8").split("\n")
        for number, line in enumerate(lines):
            match = re.match(r"^\s+work:\s*(\S+)", line)
            if not match:
                continue
            key = match.group(1)
            if key not in reg.works:
                errors.append(f"{path.name}:{number + 1}: citation names work '{key}' that is not in works.toml")
                continue
            for after in lines[number + 1 : number + 4]:
                read = re.match(r"^\s+read:\s*(\S+)", after)
                if read and READ_RANK.get(read.group(1), 0) > READ_RANK[state[key]]:
                    errors.append(f"{path.name}:{number + 1}: read {read.group(1)} says more than the register ({state[key]}) for work '{key}'")
    return errors


def author_short(work):
    names = [a.split(",")[0].strip() for a in work["authors"]]
    if len(names) > 2:
        return f"{names[0]} et al."
    return " and ".join(names)


def cite(work):
    text = f"{', '.join(work['authors'])} ({work['year']}). {work['title']}."
    for field in ("container", "volume", "issue", "pages", "publisher", "edition"):
        if field in work:
            text += f" {field}: {work[field]}."
    if "doi" in work:
        text += f" doi:{work['doi']}."
    return text


def bib(reg):
    out = ["% Generated by tools/bibliography.py --write. Do not edit by hand.\n"]
    for key, work in sorted(reg.works.items()):
        kind = {"paper": "article", "book": "book", "report": "techreport"}.get(work["kind"], "misc")
        out.append(f"@{kind}{{{key},")
        out.append("  author = {" + " and ".join(work["authors"]) + "},")
        out.append("  title = {" + work["title"] + "},")
        out.append(f"  year = {{{work['year']}}},")
        for field, tag in (("container", "journal" if kind == "article" else "note"), ("volume", "volume"), ("issue", "number"), ("pages", "pages"), ("publisher", "publisher"), ("edition", "edition"), ("doi", "doi"), ("url", "url")):
            if field in work:
                out.append(f"  {tag} = {{{work[field]}}},")
        out.append("}\n")
    return "\n".join(out) + "\n"


READ_WORDS = {
    "direct": "the text was read",
    "via": "known only through another work that was read",
    "none": "nobody read it; the register keeps it as a named source only",
}


def page(reg):
    state = reg.work_read()
    users = {key: [] for key in reg.works}
    for name, entry in sorted(reg.functions.items()):
        for ref in entry.get("refs", []):
            if ref.get("work") in users and name not in users[ref["work"]]:
                users[ref["work"]].append(name)
    out = ["# Bibliography", "", "Generated by `tools/bibliography.py --write`. Do not edit by hand.", ""]
    total = len(reg.src)
    done = sum(1 for name in reg.src if reg.complete(name) or reg.complete(name.partition("::")[0] + "::*"))
    out += [f"Public functions: {total}. With a complete source and method: {done}. In the gap list: {len(reg.gaps)}.", ""]
    for key, work in sorted(reg.works.items()):
        out.append(f"## {key}")
        out.append("")
        out.append(cite(work))
        out.append("")
        out.append(f"- Kind: {work['kind']}.")
        out.append(f"- Publication data checked: {work['checked']}.")
        out.append(f"- Read state: {state[key]}: {READ_WORDS[state[key]]}.")
        names = users[key]
        out.append("- Functions: " + (", ".join(f"`{n}`" for n in names) if names else "none") + ".")
        out.append("")
    return "\n".join(out)


def references(reg, name):
    entry = reg.functions.get(name)
    if entry is None:
        return None
    lines = ["/// # References", "///"]
    if entry.get("kind") == "same-as":
        lines.append(f"/// - Same method as [`{entry['of']}`]; see its references.")
    else:
        for ref in entry.get("refs", []):
            work = reg.works.get(ref.get("work"))
            if not work:
                continue
            note = f"{author_short(work)} ({work['year']}), {work['title']}"
            if ref.get("locator", "missing") not in ("", "missing"):
                note += f", {ref['locator']}"
            else:
                note += ", locator missing"
            via = f" via {ref.get('via')}" if ref.get("read") == "via" else ""
            lines.append(f"/// - {note}; role: {ref.get('role')}; read: {ref.get('read')}{via}.")
        lines.append(f"/// - Method: `{entry['method']}`.")
    if name in reg.gaps:
        lines.append(f"/// - Gap: {reg.gaps[name]}.")
    elif reg.complete(name):
        lines.append("/// - Status: complete.")
    return lines


def rewrite_rust(reg):
    edits = {}
    for name, (path, number) in reg.src.items():
        block = references(reg, name)
        if block is not None:
            edits.setdefault(path, []).append((number, block))
    out = {}
    for path, items in edits.items():
        lines = path.read_text(encoding="utf-8").split("\n")
        for number, block in sorted(items, reverse=True):
            top = number
            while top > 0 and lines[top - 1].lstrip().startswith("#["):
                top -= 1
            end = top
            start = end
            while start > 0 and lines[start - 1].startswith("///"):
                start -= 1
            if start == end:
                continue
            for index in range(start, end):
                if lines[index] == "/// # References":
                    cut = index - 1 if lines[index - 1] == "///" else index
                    del lines[cut:end]
                    end = cut
                    break
            lines[end:end] = ["///"] + block
        out[str(path.relative_to(reg.root))] = "\n".join(lines)
    return out


def rewrite_page(reg):
    path = reg.root / "docs/pages/functions.md"
    if not path.exists():
        return {}
    lines = path.read_text(encoding="utf-8").split("\n")
    out = []
    for line in lines:
        if line.startswith("**Sources:**"):
            if out and out[-1] == "":
                out.pop()
            continue
        out.append(line)
    sections, fence = [], False
    for index, line in enumerate(out):
        if line.startswith("```"):
            fence = not fence
        if not fence and re.match(r"^#{1,6} ", line):
            sections.append(index)
    inserts = {}
    for position, start in enumerate(sections):
        heading = re.match(r"^### (\w+)$", out[start])
        if not heading or heading.group(1) not in reg.functions:
            continue
        name = heading.group(1)
        entry = reg.functions[name]
        end = sections[position + 1] if position + 1 < len(sections) else len(out)
        while end > start + 1 and out[end - 1] == "":
            end -= 1
        state = "gap: " + reg.gaps[name] if name in reg.gaps else "complete"
        inserts[end] = f"**Sources:** [{name} method](../methods/{entry['method'].split('/', 2)[2]}); {state}."
    result = []
    for index, line in enumerate(out):
        if index in inserts:
            result.extend(["", inserts[index]])
        result.append(line)
    return {"docs/pages/functions.md": "\n".join(result)}


BASE = "https://github.com/ricemath/ricemath-orbit/blob/main/"


def readme_line(reg):
    total = len(reg.src)
    done = sum(1 for name in reg.src if reg.complete(name) or reg.complete(name.partition("::")[0] + "::*"))
    return (
        f"{MARK_START}\n"
        f"Sources: {done} of {total} public functions show a complete source or derivation and a method page. "
        f"The other functions are listed, each with its reason, in the [list of missing sources]({BASE}docs/missing-citations.txt). "
        f"The [bibliography]({BASE}docs/pages/bibliography.md) names every work.\n"
        f"{MARK_END}"
    )


def rewrite_readme(reg):
    path = reg.root / "README.md"
    if not path.exists():
        return {}
    text = path.read_text(encoding="utf-8")
    block = readme_line(reg)
    if MARK_START in text and MARK_END in text:
        head, _, rest = text.partition(MARK_START)
        _, _, tail = rest.partition(MARK_END)
        text = head + block + tail
    elif "\n---\n**[justanyone" in text:
        head, sep, tail = text.rpartition("\n---\n**[justanyone")
        text = head.rstrip("\n") + "\n\n" + block + "\n" + sep + tail
    else:
        text = text.rstrip("\n") + "\n\n" + block + "\n"
    return {"README.md": text}


def render(reg):
    out = {"docs/bibliography/works.bib": bib(reg), "docs/pages/bibliography.md": page(reg)}
    out.update(rewrite_rust(reg))
    out.update(rewrite_page(reg))
    out.update(rewrite_readme(reg))
    return out


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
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
        for error in errors:
            print(f"bibliography: {error}")
        if errors:
            print(f"bibliography: {len(errors)} problem(s)")
            return 1
        print("bibliography: ok")
        return 0
    parser.print_help()
    return 2


if __name__ == "__main__":
    sys.exit(main())
