"""Check that each language folder has each function of the C header.

Usage: check_language_functions.py [--write | --self-test | --exports LIBRARY.so]
docs/language-coverage.md has the exceptions: a table with rows `| language | function | reason |`.
The function may be a pattern (`*_u`). A reason such as "later" is refused.
tools/language_gaps/LANGUAGE.txt has the functions that LANGUAGE does not have yet, one a line.
The lists only become shorter: --write takes lines away from the file of a language, removes an
empty file, and makes the folder when there is none.
--exports compares the header with the names in the compiled C library.
"""

import os
import re
import shutil
import struct
import subprocess
import sys
import tempfile
from collections import Counter
from fnmatch import fnmatch
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TABLE = "docs/language-coverage.md"
GAPS = "tools/language_gaps"
LANGUAGES = {  # folder: the endings of its source files
    "wasm": (".rs", ".js", ".ts", ".mjs"),
    "python": (".py", ".pyi", ".rs"),
    "go": (".go",),
    "ada": (".ads", ".adb"),
    "r": (".R", ".r", ".c"),
    "java": (".java",),
    "csharp": (".cs",),
    "fortran": (".f90", ".F90", ".inc"),
    "cobol": (".cpy", ".cob", ".cbl", ".md"),
    "perl": (".pm", ".pl"),
    "matlab": (".m", ".c"),
    "excel": (".ts", ".js", ".mjs", ".json"),
    "excel-xll": (".c", ".h", ".rs"),
}
SKIP = re.compile(r"(^|/)(tests?|t|examples?|package-tests|target|node_modules|build|obj|man)/")
TEST = re.compile(r"_test\.go$|Test\.java$|(^|/)test_|\.test\.")
NAME = re.compile(r"\b(rm_\w+)\s*\(")
WORD = re.compile(r"[A-Za-z0-9_]+")
HELPER = re.compile(
    r"((status|detail|note|error)_?(message|text|name|kind|kind_name)|status|abi_version"
    r"|settings_(align|size|apply_env\w*)|(scratch|work)_len\w*|last_error\w*)$"
)
ENDINGS = {
    "_u": ("u", "uncertain", "uncertainty", "withuncertainty", "measured"),
    "_propagate": ("propagate", "propagated", "p"),
    "_f32": ("f32", "float32", "single", "f"),
}
BAD_REASON = re.compile(
    r"not written|to ?do|tbd|later|missing|not done|under construction", re.IGNORECASE
)
Row = tuple[str, str, str]


def plain(name: str) -> str:
    """Return a name in lower case without underscores."""
    return name.lower().replace("_", "")


def c_names(root: Path) -> set[str]:
    """Return the names of the functions in the C headers."""
    found: set[str] = set()
    for path in root.glob("capi/include/*.h"):
        text = path.read_text(encoding="utf-8")
        text = re.sub(r"/\*.*?\*/|//[^\n]*|^\s*#.*?$", " ", text, flags=re.DOTALL | re.MULTILINE)
        found |= set(NAME.findall(text))
    return found


def functions(root: Path) -> list[str]:
    """Return the functions without the common start of their C names and without helpers."""
    parts = [name.split("_")[1:] for name in c_names(root)]
    own = {plain(p.stem.removesuffix("_uncertain")) for p in root.glob("capi/include/*.h")}
    own |= {name.removeprefix("ricemath") for name in own}
    for pieces in parts:  # the start `rm_LIBRARY_`, where LIBRARY can have underscores
        size = next((i for i in (3, 2, 1) if "".join(pieces[:i]) in own and len(pieces) > i), 0)
        del pieces[:size]
    while parts:  # another start that nine of ten names have
        first, count = Counter(p[0] for p in parts).most_common(1)[0]
        if count < max(0.9 * len(parts), 3):
            break
        parts = [p[1:] if p[0] == first and len(p) > 1 else p for p in parts]
    return sorted({n for p in parts if not HELPER.fullmatch(n := "_".join(p))})


def spellings(name: str) -> set[str]:
    """Return the names that another language can have for a function."""
    out = {""}
    again = True
    while again:
        again = False
        for ending, words in ENDINGS.items():
            if name.endswith(ending):
                name, again = name.removesuffix(ending), True
                out = {word + rest for word in words for rest in out}
    return {plain(name) + rest for rest in out}


def names(root: Path, language: str) -> set[str]:
    """Return the names in the sources of a language, also without the start of the C name."""
    found: set[str] = set()
    folder = root / language
    for path in folder.rglob("*"):
        name = str(path.relative_to(folder))
        if path.suffix not in LANGUAGES[language] or SKIP.search(name) or TEST.search(name):
            continue
        text = path.read_text(encoding="utf-8", errors="replace")
        if path.suffix == ".md":
            text = re.sub(r"(?m)^Not in this language:.*$", "", text)
        for word in {path.stem, *WORD.findall(text)}:
            pieces = word.split("_")
            found |= {plain("_".join(pieces[i:])) for i in range(min(len(pieces), 6))}
    return found


def exceptions(root: Path) -> list[Row]:
    """Return the rows of the table of exceptions."""
    path = root / TABLE
    text = path.read_text(encoding="utf-8") if path.is_file() else ""
    rows = [[c.strip(" `") for c in x.strip("| ").split("|", 2)] for x in text.splitlines()]
    return [(r[0], r[1], r[2]) for r in rows if len(r) == 3 and r[0] in LANGUAGES]


def absent(all_names: list[str], have: dict[str, set[str]]) -> set[tuple[str, str]]:
    """Return each language with each function that it does not have."""
    return {(x, n) for x, there in have.items() for n in all_names if not spellings(n) & there}


def check(lost: set[tuple[str, str]], rows: list[Row], gaps: set[tuple[str, str]]) -> list[str]:
    """Return the functions with no reason and no gap line, and the lines that are wrong."""
    out = [f"{x}: {f}: this is no reason: {why}" for x, f, why in rows if BAD_REASON.search(why)]
    excused = {(x, n) for x, n in lost if any(x == r[0] and fnmatch(n, r[1]) for r in rows)}
    out += [f"{x}: {n} is absent" for x, n in sorted(lost - excused - gaps)]
    out += [f"{x}: {n} is there: run --write" for x, n in sorted(gaps - (lost - excused))]
    unused = [r for r in rows if not any(x == r[0] and fnmatch(n, r[1]) for x, n in lost)]
    return out + [f"{r[0]}: {r[1]}: the exception is not necessary" for r in unused]


HEAD = (
    "# Functions of the C header that this language does not have yet. Write them; add no line.\n"
)
FIX = (
    "fix it with `python3 -I tools/check_language_functions.py --write` after taking the base "
    "version (or `git rm` when the base has none), and `git rm tools/language_gaps.txt`"
)


def read_gaps(folder: Path) -> set[tuple[str, str]]:
    """Return the functions that are not written yet: one file for each language."""
    found: set[tuple[str, str]] = set()
    if (folder.parent / "language_gaps.txt").exists():
        sys.exit(f"tools/language_gaps.txt is the old list; use {folder.name}/LANGUAGE.txt: {FIX}")
    for path in sorted(folder.glob("*")) if folder.is_dir() else []:
        if path.suffix != ".txt" or path.stem not in LANGUAGES:
            sys.exit(f"{folder.name}/{path.name}: the file name is not a language: {FIX}")
        text = path.read_text(encoding="utf-8")
        found |= {(path.stem, x.strip()) for x in text.splitlines() if x.strip() and x[0] != "#"}
    return found


def write_gaps(folder: Path, lost: set[tuple[str, str]], rows: list[Row]) -> None:
    """Write the files of the languages whose list changes; a list only becomes shorter."""
    now = {(x, n) for x, n in lost if not any(x == r[0] and fnmatch(n, r[1]) for r in rows)}
    old = read_gaps(folder) if folder.is_dir() else None
    if old is not None:
        now &= old
    folder.mkdir(exist_ok=True)
    for language in sorted(LANGUAGES):
        mine = {n for x, n in now if x == language}
        if old is not None and mine == {n for x, n in old if x == language}:
            continue
        path = folder / f"{language}.txt"
        if mine:
            path.write_text(HEAD + "".join(f"{n}\n" for n in sorted(mine)), encoding="utf-8")
        elif path.exists():
            path.unlink()


def gap_tests() -> list[str]:
    """Test the gap files in a temporary tree."""
    out: list[str] = []
    rows: list[Row] = []
    with tempfile.TemporaryDirectory() as tmp:
        folder = Path(tmp) / "language_gaps"
        both = {("go", "f"), ("java", "f"), ("java", "g")}
        write_gaps(folder, both, rows)
        if sorted(p.name for p in folder.iterdir()) != ["go.txt", "java.txt"]:
            out.append("self-test: two languages with one function must give two files")
        before = (folder / "java.txt").read_bytes()
        write_gaps(folder, {("go", "f"), ("java", "f"), ("java", "g"), ("r", "h")}, rows)
        if read_gaps(folder) != both:
            out.append("self-test: --write added a line")
        write_gaps(folder, {("java", "f"), ("java", "g")}, rows)
        if (folder / "go.txt").exists() or (folder / "java.txt").read_bytes() != before:
            out.append("self-test: --write must remove only the file of go")
        (folder / "xx.txt").write_text("f\n", encoding="utf-8")
        for bad in ("xx.txt", "../language_gaps.txt"):
            (folder / "xx.txt").unlink(missing_ok=True)
            (folder.parent / "language_gaps.txt").unlink(missing_ok=True)
            (folder / bad if bad == "xx.txt" else folder.parent / "language_gaps.txt").write_text(
                "f\n", encoding="utf-8"
            )
            try:
                read_gaps(folder)
                out.append(f"self-test: {bad} must be an error")
            except SystemExit as error:
                if "--write" not in str(error):
                    out.append(f"self-test: {bad}: the message has no command")
        out += merge_test(Path(tmp) / "repo")
    return out


def merge_test(repo: Path) -> list[str]:
    """Two branches that each take the same function from another language merge cleanly."""
    if shutil.which("git") is None or shutil.which("sh") is None:
        return []
    repo.mkdir()
    done = subprocess.run(
        [
            "/usr/bin/env",
            "sh",
            "-c",
            """set -e
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t
git init -q
mkdir gaps
printf '%sf\\ng\\n' "$HEAD" > gaps/go.txt
printf '%sf\\ng\\n' "$HEAD" > gaps/java.txt
git add -A
git commit -q -m base
git checkout -q -b go
printf '%sg\\n' "$HEAD" > gaps/go.txt
git commit -q -a -m go
git checkout -q -b java HEAD~1
printf '%sg\\n' "$HEAD" > gaps/java.txt
git commit -q -a -m java
git merge -q --no-edit go
""",
        ],
        cwd=repo,
        env={**os.environ, "HEAD": HEAD},
        capture_output=True,
        check=False,
    )
    if done.returncode != 0:
        return ["self-test: two branches with one function in two languages must merge"]
    return []


def self_test(all_names: list[str], have: dict[str, set[str]]) -> list[str]:
    """Take one function away from each language; the check must name it."""
    out = []
    # An explicit documentation omission must never prove an implementation exists.
    with tempfile.TemporaryDirectory() as folder:
        root = Path(folder)
        (root / "cobol").mkdir()
        page = root / "cobol/README.md"
        page.write_text("Not in this language: example_batch\n", encoding="utf-8")
        if "examplebatch" in names(root, "cobol"):
            out.append("self-test: COBOL omission counted as an implementation")
        page.write_text('**Call:** `CALL STATIC "rm_orbit_example_batch"`\n', encoding="utf-8")
        if "examplebatch" not in names(root, "cobol"):
            out.append("self-test: COBOL call was not found")
    for language, there in have.items():
        name = next((n for n in all_names if spellings(n) & there), None)
        if name is None:
            out.append(f"self-test: {language}: no function was found")
            continue
        lost = absent(all_names, {language: there - spellings(name)})
        if f"{language}: {name} is absent" not in check(lost, [], set()):
            out.append(f"self-test: {language}: the absent function {name} was not found")
    return out


def dynamic_names(library: Path) -> set[str]:
    """Return the `rm_` names that an ELF 64-bit little-endian library defines."""
    data = library.read_bytes()
    if data[:4] != b"\x7fELF" or data[4:6] != b"\x02\x01":
        sys.exit(f"{library}: not an ELF64 little-endian library")
    (shoff,) = struct.unpack_from("<Q", data, 0x28)
    shentsize, shnum = struct.unpack_from("<HH", data, 0x3A)
    sections = [
        struct.unpack_from("<IIQQQQIIQQ", data, shoff + i * shentsize) for i in range(shnum)
    ]
    found: set[str] = set()
    for _, kind, _, _, offset, size, link, _, _, entry in sections:
        if kind != 11:  # SHT_DYNSYM
            continue
        strings = sections[link][4]
        for pos in range(offset, offset + size, entry):
            name, _, _, index, _, _ = struct.unpack_from("<IBBHQQ", data, pos)
            if index:
                end = data.index(b"\0", strings + name)
                text = data[strings + name : end].decode("ascii", "replace")
                if text.startswith("rm_"):
                    found.add(text)
    return found


def exports(root: Path, library: str) -> list[str]:
    """Compare the names in the header with the names in the compiled library."""
    there = dynamic_names(Path(library))
    want = c_names(root)
    out = [f"{n} is in the header and not in the library" for n in sorted(want - there)]
    return out + [f"{n} is in the library and not in the header" for n in sorted(there - want)]


def main() -> None:
    """Run the check that the arguments name."""
    all_names, rows, gap_file = functions(ROOT), exceptions(ROOT), ROOT / GAPS
    if not all_names:
        sys.exit("no function in capi/include/")
    have = {x: names(ROOT, x) for x in LANGUAGES if (ROOT / x).is_dir()}
    mode = sys.argv[1] if sys.argv[1:] else ""
    if mode == "--exports":
        errors = exports(ROOT, sys.argv[2])
    elif mode == "--self-test":
        errors = self_test(all_names, have) + gap_tests()
    else:
        lost = absent(all_names, have)
        if mode == "--write":
            write_gaps(gap_file, lost, rows)
        errors = check(lost, rows, read_gaps(gap_file))
    if errors:
        sys.exit("\n".join(errors))
    print(f"languages: good, {len(all_names)} functions, {len(have)} languages")


if __name__ == "__main__":
    main()
