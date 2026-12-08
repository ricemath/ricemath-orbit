# pyrmathorbit wheels

## Wheels that the workflow builds

The workflow `.github/workflows/wheels.yml` builds one wheel on each platform below.
It uses `PyO3/maturin-action`.
Each wheel is an abi3 wheel for Python 3.11 and later.
The Python tag is `cp311` and the ABI tag is `abi3`.

| Operating system | CPU | Runner | Wheel platform tag |
|---|---|---|---|
| Linux | x86_64 | `ubuntu-24.04` | `manylinux_*_x86_64` |
| Linux | aarch64 | `ubuntu-24.04-arm` | `manylinux_*_aarch64` |
| macOS | x86_64 | `macos-15-intel` | `macosx_*_x86_64` |
| macOS | arm64 | `macos-15` | `macosx_*_arm64` |
| Windows | x64 | `windows-2022` | `win_amd64` |

The workflow sets `manylinux: auto` for the Linux wheels.
It builds the C library inside the manylinux container.
So the glibc version of the library matches the wheel tag.
The workflow sets no minimum macOS version.
A musllinux wheel is not built.
A wheel with `py3-none` tags is not built.

## What is inside a wheel

- The compiled pyo3 module `pyrmathorbit/_native_pyo3` (the file `_native_pyo3.abi3.so` on Linux).
- The C library of `capi/` and its header in `pyrmathorbit/_lib/`.
- The ctypes layer: `_native.py`, `_functions.py` and `_errors.py`.
- `__init__.py` and the stub files `__init__.pyi` and `_native_pyo3.pyi`.
- The marker file `py.typed`.
- The files `LICENSE-MIT` and `LICENSE-APACHE` in the `.dist-info` folder.

`import pyrmathorbit` uses the compiled module.
It uses the ctypes layer when the compiled module cannot be imported.
`pyrmathorbit.BACKEND` is `"pyrmathorbit._native_pyo3"` or `"ctypes"`.

## Dependencies

The package has no runtime dependency.
The `dependencies` list in `python/pyproject.toml` is empty.
The build needs `maturin` 1.7 or later and before 2.

## Source distribution

No workflow step builds a source distribution.
To build from source, see [python-install.md](python-install.md).

## How a release is made

The workflow starts on a tag that begins with `py-v` and on a manual start.
Each `wheels` job builds the C library and the wheel.
It installs the wheel and runs `python/tests/test_replay.py` and `python/tests/test_import_fallback.py`.
The workflow keeps the wheels as workflow artifacts.
The `publish` job runs only on a `py-v*` tag.
It checks that the version in `python/pyproject.toml` equals the tag.
It uploads the wheels to PyPI with PyPI trusted publishing.
The workflow uses no token and no secret.
The steps of a release are in [python-release.md](python-release.md).
