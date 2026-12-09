"""Check the action pins of the workflow files.

Fails when a workflow pins pypa/gh-action-pypi-publish to the commit that does not
exist (the old pin), or when a `uses: owner/repo@<sha>` line has a sha that is not
40 lowercase hex characters. Standard library only; no network.
Run with --self-test to check the three cases: the bad pin, a short sha, a correct file.
"""

import pathlib
import re
import sys

BAD_PIN = "pypa/gh-action-pypi-publish@" + "aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"
USES = re.compile(r"^\s*-?\s*uses:\s*([^\s@]+)@(\S+)")
FULL_SHA = re.compile(r"^[0-9a-f]{40}$")


def check_text(name: str, text: str) -> list[str]:
    """Return the error list for one workflow text; each entry names the file and line."""
    errors = []
    for number, line in enumerate(text.splitlines(), start=1):
        if BAD_PIN in line:
            errors.append(f"{name}:{number}: pins {BAD_PIN}, a commit that does not exist")
            continue
        found = USES.match(line)
        if found and not FULL_SHA.match(found.group(2)):
            errors.append(
                f"{name}:{number}: action {found.group(1)} sha {found.group(2)} "
                "is not 40 lowercase hex characters"
            )
    return errors


def self_test() -> int:
    """Check the three self-test cases. Return 0 when all behave as expected."""
    good_pin = "pypa/gh-action-pypi-publish@" + "7245906fb61fa33a13554f9d5fb856fe61758086"
    good = "      - uses: " + good_pin + " # v1.14.3\n"
    short = "      - uses: actions/checkout@11bd719 # v4.2.2\n"
    bad = "      - uses: " + BAD_PIN + " # v1.14.3\n"
    failures = []
    if not check_text("bad.yml", bad):
        failures.append("the bad pin was accepted")
    if not check_text("short.yml", short):
        failures.append("a short sha was accepted")
    if check_text("good.yml", good):
        failures.append("a correct file was rejected")
    for failure in failures:
        print(f"self-test: {failure}", file=sys.stderr)
    if failures:
        return 1
    print("check_action_pins self-test: ok")
    return 0


def main() -> int:
    """Check every workflow file of .github/workflows. Return 1 on any error."""
    if "--self-test" in sys.argv[1:]:
        return self_test()
    errors = []
    for path in sorted(pathlib.Path(".github/workflows").glob("*.yml")):
        errors.extend(check_text(str(path), path.read_text(encoding="utf-8")))
    for error in errors:
        print(error, file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
