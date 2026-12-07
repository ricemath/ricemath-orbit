"""Build the Rust C library and put it inside the pyrmorbit platform wheel."""

import os
import shutil
import sys
from pathlib import Path

from setuptools import setup
from setuptools.command.build_py import build_py
from setuptools.dist import Distribution

try:
    from setuptools.command.bdist_wheel import bdist_wheel
except ImportError:  # setuptools before 70.1
    from wheel.bdist_wheel import bdist_wheel

ROOT = Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi/include/ricemath_orbit.h"


def library_name() -> str:
    """Return the file name of the shared C library for this platform."""
    if sys.platform == "win32":
        return "ricemath_orbit_capi.dll"
    if sys.platform == "darwin":
        return "libricemath_orbit_capi.dylib"
    return "libricemath_orbit_capi.so"


class BuildWithLibrary(build_py):
    """Copy the Python files, then build and copy the C library into pyrmorbit/_lib/."""

    def run(self) -> None:
        """Run cargo in the repository root and copy the library and header."""
        super().run()
        # The manifest path runs cargo in the repository root, so target/ is the root's target/.
        manifest = str(ROOT / "Cargo.toml")
        options = ["--release", "--locked", "-p", "ricemath-orbit-capi"]
        self.spawn(["cargo", "build", "--manifest-path", manifest, *options])
        triple = os.environ.get("CARGO_BUILD_TARGET")
        release = ROOT / "target" / triple / "release" if triple else ROOT / "target/release"
        destination = Path(self.build_lib) / "pyrmorbit" / "_lib"
        destination.mkdir(parents=True, exist_ok=True)
        shutil.copy2(release / library_name(), destination / library_name())
        shutil.copy2(HEADER, destination / HEADER.name)


class PlatformWheel(bdist_wheel):
    """Tag the wheel py3-none-<platform>: one wheel per platform, any Python 3."""

    def get_tag(self) -> tuple[str, str, str]:
        """Keep the platform tag and drop the interpreter and ABI tags."""
        _, _, platform = super().get_tag()
        return "py3", "none", platform


class BinaryDistribution(Distribution):
    """Mark the distribution as platform specific, so the wheel is never -any."""

    def has_ext_modules(self) -> bool:
        """Report a native part: the bundled C library."""
        return True


setup(
    distclass=BinaryDistribution,
    cmdclass={"build_py": BuildWithLibrary, "bdist_wheel": PlatformWheel},
)
