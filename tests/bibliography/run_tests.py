#!/usr/bin/env python3
"""Tests of tools/bibliography.py --check on a small sample tree (standard library only)."""
import pathlib
import shutil
import subprocess
import sys
import tempfile
import unittest

TOOL = pathlib.Path(__file__).resolve().parent.parent.parent / "tools" / "bibliography.py"

SRC = "/// Doc.\npub fn alpha() {}\n\n/// Doc.\npub fn beta() {}\n"
WORKS = '[smith2001]\nkind = "paper"\nauthors = ["Smith, A."]\ntitle = "A paper"\nyear = 2001\nchecked = "no"\n\n[jones1999]\nkind = "book"\nauthors = ["Jones, B."]\ntitle = "A book"\nyear = 1999\nchecked = "no"\n'
FUNCS = (
    '["alpha"]\nkind = "published"\nmethod = "docs/methods/m.md#alpha"\n'
    'refs = [ { work = "smith2001", locator = "section 2, eq. 4", read = "direct", role = "formula" } ]\n\n'
    '["beta"]\nkind = "textbook"\nmethod = "docs/methods/m.md#beta"\n'
    'refs = [ { work = "jones1999", locator = "missing", read = "none", role = "formula" } ]\n'
)
METHODS = "# Methods\n\n## alpha\n\nWhat alpha does.\n\n## beta\n\nWhat beta does.\n"


def run(root, flag):
    done = subprocess.run([sys.executable, "-I", str(TOOL), flag, "--root", str(root)], capture_output=True, text=True)
    return done.returncode, done.stdout + done.stderr


class Sample(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.mkdtemp(prefix="bibtest")
        self.root = pathlib.Path(self.dir)
        self.put("src/m.rs", SRC)
        self.put("docs/bibliography/works.toml", WORKS)
        self.put("docs/bibliography/functions.toml", FUNCS)
        self.put("docs/bibliography/first-gaps.txt", "beta\n")
        self.put("docs/missing-citations.txt", "beta\tno source was read\n")
        self.put("docs/methods/m.md", METHODS)
        self.write()

    def tearDown(self):
        shutil.rmtree(self.dir)

    def put(self, rel, text):
        path = self.root / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")

    def write(self):
        code, out = run(self.root, "--write")
        self.assertEqual(code, 0, out)

    def fails(self, *words):
        code, out = run(self.root, "--check")
        self.assertEqual(code, 1, out)
        for word in words:
            self.assertIn(word, out)

    def test_good_sample_passes(self):
        code, out = run(self.root, "--check")
        self.assertEqual(code, 0, out)

    def test_function_without_entry_fails_and_is_named(self):
        self.put("src/m.rs", SRC + "\npub fn gamma() {}\n")
        self.fails("gamma", "no entry")

    def test_complete_function_in_gap_list_fails(self):
        self.put("docs/missing-citations.txt", "alpha\treason\nbeta\treason\n")
        self.put("docs/bibliography/first-gaps.txt", "alpha\nbeta\n")
        self.fails("alpha", "is complete")

    def test_incomplete_function_outside_gap_list_fails(self):
        self.put("docs/missing-citations.txt", "")
        self.fails("beta", "not complete")

    def test_gap_name_not_in_first_gaps_fails(self):
        self.put("docs/bibliography/first-gaps.txt", "")
        self.fails("beta", "first-gaps.txt")

    def test_name_missing_from_src_fails(self):
        self.put("docs/bibliography/functions.toml", FUNCS + '\n["ghost"]\nkind = "textbook"\nmethod = "docs/methods/m.md#alpha"\n')
        self.fails("ghost", "does not exist in src/")

    def test_ref_to_unknown_work_fails(self):
        self.put("docs/bibliography/functions.toml", FUNCS.replace('work = "smith2001"', 'work = "nobody2000"'))
        self.fails("nobody2000", "not in works.toml")

    def test_via_without_work_fails(self):
        self.put("docs/bibliography/functions.toml", FUNCS.replace('read = "direct"', 'read = "via"'))
        self.fails("alpha", "via")

    def test_missing_heading_fails(self):
        self.put("docs/methods/m.md", "# Methods\n\n## beta\n\nText.\n")
        self.fails("alpha", "heading")

    def test_direct_ref_without_locator_fails(self):
        self.put("docs/bibliography/functions.toml", FUNCS.replace('locator = "section 2, eq. 4"', 'locator = "missing"'))
        self.fails("alpha", "no locator")

    def test_stale_written_file_fails(self):
        self.put("docs/pages/bibliography.md", "old\n")
        self.fails("docs/pages/bibliography.md", "--write")

    def test_stale_rustdoc_fails(self):
        self.put("src/m.rs", SRC.replace("/// Doc.\npub fn beta", "/// Doc.\n///\n/// # References\n///\n/// - old\npub fn beta"))
        self.fails("src/m.rs", "--write")

    def test_spec_read_stronger_than_register_fails(self):
        self.put("spec/s.yaml", 'citations:\n  - source: "A book"\n    work: jones1999\n    locator: "p. 1"\n    read: direct\n')
        self.fails("s.yaml", "says more than the register")

    def test_spec_work_unknown_fails(self):
        self.put("spec/s.yaml", 'citations:\n  - source: "X"\n    work: nobody2000\n    read: none\n')
        self.fails("nobody2000")

    def test_write_twice_gives_the_same_files(self):
        before = (self.root / "src/m.rs").read_text()
        self.write()
        self.assertEqual(before, (self.root / "src/m.rs").read_text())
        self.assertIn("# References", before)


if __name__ == "__main__":
    unittest.main(verbosity=1)
