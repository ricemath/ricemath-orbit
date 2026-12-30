"""Tests of tools/bibliography.py --check on a small sample tree (standard library only).

Each case builds a sample tree, breaks one rule and checks that --check fails and names it.
"""

import contextlib
import importlib.util
import io
import pathlib
import sys
import tempfile
from collections.abc import Callable

TOOL = pathlib.Path(__file__).resolve().parent.parent.parent / "tools" / "bibliography.py"

SRC = "/// Doc.\npub fn alpha() {}\n\n/// Doc.\npub fn beta() {}\n"
WORKS = (
    '[smith2001]\nkind = "paper"\nauthors = ["Smith, A."]\ntitle = "A paper"\nyear = 2001\n'
    'checked = "no"\n\n[jones1999]\nkind = "book"\nauthors = ["Jones, B."]\n'
    'title = "A book"\nyear = 1999\nchecked = "no"\n'
)
FUNCS = (
    '["alpha"]\nkind = "published"\nmethod = "docs/methods/m.md#alpha"\n'
    'refs = [ { work = "smith2001", locator = "section 2, eq. 4", read = "direct",'
    ' role = "formula" } ]\n\n'
    '["beta"]\nkind = "textbook"\nmethod = "docs/methods/m.md#beta"\n'
    'refs = [ { work = "jones1999", locator = "missing", read = "none", role = "formula" } ]\n'
)
METHODS = "# Methods\n\n## alpha\n\nWhat alpha does.\n\n## beta\n\nWhat beta does.\n"
SPEC = 'citations:\n  - source: "A book"\n    work: {work}\n    locator: "p. 1"\n    read: {read}\n'


def run(root: pathlib.Path, flag: str) -> tuple[int, str]:
    """Run the tool on a tree and return the exit code and the output."""
    spec = importlib.util.spec_from_file_location("bibliography_tool", TOOL)
    if spec is None or spec.loader is None:
        raise RuntimeError("cannot load " + str(TOOL))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    out = io.StringIO()
    old_argv = sys.argv
    sys.argv = [str(TOOL), flag, "--root", str(root)]
    try:
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(out):
            code = module.main()
    except SystemExit as stop:
        code = stop.code if isinstance(stop.code, int) else 1
    finally:
        sys.argv = old_argv
    return code, out.getvalue()


def put(root: pathlib.Path, rel: str, text: str) -> None:
    """Write one file of the sample tree."""
    path = root / rel
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8")


def sample(root: pathlib.Path) -> None:
    """Build the good sample tree and write its generated files."""
    put(root, "src/m.rs", SRC)
    put(root, "docs/bibliography/works.toml", WORKS)
    put(root, "docs/bibliography/functions.toml", FUNCS)
    put(root, "docs/bibliography/first-gaps.txt", "beta\n")
    put(root, "docs/missing-citations.txt", "beta\tno source was read\n")
    put(root, "docs/methods/m.md", METHODS)
    code, out = run(root, "--write")
    assert code == 0, out


def must_fail(root: pathlib.Path, *words: str) -> None:
    """Check that --check fails and the output has each word."""
    code, out = run(root, "--check")
    assert code == 1, out
    for word in words:
        assert word in out, f"{word!r} not in {out!r}"


def case_good_sample_passes(root: pathlib.Path) -> None:
    """Given a good register, when checked, then it passes."""
    code, out = run(root, "--check")
    assert code == 0, out


def case_function_without_entry(root: pathlib.Path) -> None:
    """Given a new public function with no entry, when checked, then it fails and names it."""
    put(root, "src/m.rs", SRC + "\npub fn gamma() {}\n")
    must_fail(root, "gamma", "no entry")


def case_complete_function_in_gap_list(root: pathlib.Path) -> None:
    """Given a complete function in the gap list, when checked, then it fails."""
    put(root, "docs/missing-citations.txt", "alpha\treason\nbeta\treason\n")
    put(root, "docs/bibliography/first-gaps.txt", "alpha\nbeta\n")
    must_fail(root, "alpha", "is complete")


def case_incomplete_function_outside_gap_list(root: pathlib.Path) -> None:
    """Given an unread ref and no derivation, when not in the gap list, then it fails."""
    put(root, "docs/missing-citations.txt", "")
    must_fail(root, "beta", "not complete")


def case_gap_name_not_in_first_gaps(root: pathlib.Path) -> None:
    """Given a gap name that first-gaps.txt lacks, when checked, then it fails."""
    put(root, "docs/bibliography/first-gaps.txt", "")
    must_fail(root, "beta", "first-gaps.txt")


def case_name_missing_from_src(root: pathlib.Path) -> None:
    """Given an entry for a name that src/ lacks, when checked, then it fails."""
    extra = '\n["ghost"]\nkind = "textbook"\nmethod = "docs/methods/m.md#alpha"\n'
    put(root, "docs/bibliography/functions.toml", FUNCS + extra)
    must_fail(root, "ghost", "does not exist in src/")


def case_ref_to_unknown_work(root: pathlib.Path) -> None:
    """Given a ref to a work that works.toml lacks, when checked, then it fails."""
    text = FUNCS.replace('work = "smith2001"', 'work = "nobody2000"')
    put(root, "docs/bibliography/functions.toml", text)
    must_fail(root, "nobody2000", "not in works.toml")


def case_via_without_work(root: pathlib.Path) -> None:
    """Given read = via with no via key, when checked, then it fails."""
    put(root, "docs/bibliography/functions.toml", FUNCS.replace('read = "direct"', 'read = "via"'))
    must_fail(root, "alpha", "via")


def case_missing_heading(root: pathlib.Path) -> None:
    """Given a method key whose heading is absent, when checked, then it fails."""
    put(root, "docs/methods/m.md", "# Methods\n\n## beta\n\nText.\n")
    must_fail(root, "alpha", "heading")


def case_direct_ref_without_locator(root: pathlib.Path) -> None:
    """Given a direct ref with locator missing, when checked, then it fails."""
    text = FUNCS.replace('locator = "section 2, eq. 4"', 'locator = "missing"')
    put(root, "docs/bibliography/functions.toml", text)
    must_fail(root, "alpha", "no locator")


def case_stale_written_file(root: pathlib.Path) -> None:
    """Given a stale made file, when checked, then it is written and not compared."""
    put(root, "docs/pages/bibliography.md", "old\n")
    code, text = run(root, "--check")
    assert code == 0, text
    assert (root / "docs/pages/bibliography.md").read_text(encoding="utf-8") != "old\n"


def case_stale_rustdoc(root: pathlib.Path) -> None:
    """Given a stale rustdoc References part, when checked, then it fails."""
    old = "/// Doc.\n///\n/// # References\n///\n/// - old\npub fn beta"
    put(root, "src/m.rs", SRC.replace("/// Doc.\npub fn beta", old))
    must_fail(root, "src/m.rs", "--write")


def case_spec_read_stronger_than_register(root: pathlib.Path) -> None:
    """Given a spec read that says more than the register, when checked, then it fails."""
    put(root, "spec/s.yaml", SPEC.format(work="jones1999", read="direct"))
    must_fail(root, "s.yaml", "says more than the register")


def case_spec_work_unknown(root: pathlib.Path) -> None:
    """Given a spec citation of an unknown work, when checked, then it fails."""
    put(root, "spec/s.yaml", SPEC.format(work="nobody2000", read="none"))
    must_fail(root, "nobody2000")


def case_write_twice_is_stable(root: pathlib.Path) -> None:
    """Given --write run twice, when compared, then the files are the same."""
    before = (root / "src/m.rs").read_text(encoding="utf-8")
    code, out = run(root, "--write")
    assert code == 0, out
    assert before == (root / "src/m.rs").read_text(encoding="utf-8")
    assert "# References" in before


CASES: list[Callable[[pathlib.Path], None]] = [
    case_good_sample_passes,
    case_function_without_entry,
    case_complete_function_in_gap_list,
    case_incomplete_function_outside_gap_list,
    case_gap_name_not_in_first_gaps,
    case_name_missing_from_src,
    case_ref_to_unknown_work,
    case_via_without_work,
    case_missing_heading,
    case_direct_ref_without_locator,
    case_stale_written_file,
    case_stale_rustdoc,
    case_spec_read_stronger_than_register,
    case_spec_work_unknown,
    case_write_twice_is_stable,
]


def main() -> int:
    """Run every case on its own sample tree."""
    failed = 0
    for case in CASES:
        with tempfile.TemporaryDirectory(prefix="bibtest") as tmp:
            root = pathlib.Path(tmp)
            sample(root)
            try:
                case(root)
            except AssertionError as error:
                failed += 1
                sys.stdout.write(f"FAIL {case.__name__}: {error}\n")
    sys.stdout.write(f"{len(CASES) - failed} of {len(CASES)} cases passed\n")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
