# Install pyrmathorbit

## Install from PyPI

Run this command:

```sh
pip install pyrmathorbit
```

The package needs Python 3.11 or later.
It has no runtime dependency.
The wheel has the tag `cp311-abi3`.
One wheel works with Python 3.11 and with later versions on the same platform.

## Use a virtual environment

On Linux and macOS:

```sh
python3 -m venv .venv
. .venv/bin/activate
pip install pyrmathorbit
```

On Windows:

```bat
py -m venv .venv
.venv\Scripts\activate
pip install pyrmathorbit
```

## Check the install

Run this code.
It uses the example of the package README.

```python
import pyrmathorbit as orbit

transfer = orbit.hohmann(7000.0, 42164.0, 398600.4418)
print(f"dv1 = {transfer.dv1:.4f} km/s")
```

It prints this line:

```text
dv1 = 2.3368 km/s
```

## Build from source

Use this procedure when no wheel matches your platform.
The steps are for Linux.

1. Install the Rust version that `rust-toolchain.toml` names (the `stable` channel).
2. Install `maturin`.
3. Build the C library in the root folder of the repository:

   ```sh
   cargo build --release --locked -p ricemath-orbit-capi
   ```

4. Copy the C library and the C header:

   ```sh
   mkdir -p python/pyrmathorbit/_lib
   cp target/release/libricemath_orbit_capi.so capi/include/ricemath_orbit.h python/pyrmathorbit/_lib/
   ```

5. Build the wheel with the command of `tools/gate.sh`:

   ```sh
   cd python
   maturin build --release --locked --offline --compatibility linux --out ../target/wheels
   ```

6. Install the wheel:

   ```sh
   pip install ../target/wheels/pyrmathorbit-*.whl
   ```

The option `--offline` stops network use.
Fetch the Rust crates before you run the command.
On macOS, copy `libricemath_orbit_capi.dylib`.
On Windows, copy `ricemath_orbit_capi.dll`.

## Use your own C library

The package loads a C library through `ctypes`.
It looks in this order:

1. The file that the environment variable `RICEMATH_ORBIT_LIB` names.
2. The folder `_lib/` next to `_native.py` (an installed wheel).
3. The folder `target/release/` of the repository.

When `RICEMATH_ORBIT_LIB` is set, the package tries only that file.
Set it to the path of a library that you built:

```sh
RICEMATH_ORBIT_LIB=target/release/libricemath_orbit_capi.so python3 -c "import pyrmathorbit"
```

## Error when no library is found

When no library loads, `import pyrmathorbit` raises `LibraryNotFoundError`.
This error is a subclass of `OSError`.
The message names the value of `RICEMATH_ORBIT_LIB`, the wheel library and the repository library.
It has this form:

```text
Library not found: RICEMATH_ORBIT_LIB=None; installed wheel=<path>; repository build=<path>
```

## Uninstall

Run this command:

```sh
pip uninstall pyrmathorbit
```
