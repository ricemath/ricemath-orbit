# pyrmathorbit: notes for Python users

## Number types

The standard functions take Python floats and integers.
They use double precision (f64).
The functions with the suffix `_f32` use single precision.
An `_f32` function rounds each input to single precision.
All scalar results are Python floats.

```python
import pyrmathorbit as orbit

print(orbit.stumpff_c2(1.0))
print(orbit.stumpff_c2(1))
print(orbit.stumpff_c2_f32(1.0))
```

## Sequences and buffers

A vector, an element set or a state is a sequence of numbers.
A state is the position, then the velocity.
You can give a list, a tuple, an `array.array` or a `memoryview`.
A sequence with the wrong length raises `ValueError`.
The package does not use NumPy.

```python
import array

import pyrmathorbit as orbit

print(orbit.norm((3.0, 4.0, 0.0)))
print(orbit.norm(array.array("d", [3.0, 4.0, 0.0])))
print(orbit.norm(memoryview(array.array("d", [3.0, 4.0, 0.0]))))
```

## NaN and infinity

An input that is NaN or infinite is not valid.
The function raises `InvalidInputError`.
The error has the name of the argument in `name` and its zero-based place in `position`.

```python
import math

import pyrmathorbit as orbit

try:
    orbit.stumpff_c2(math.nan)
except orbit.InvalidInputError as error:
    print(error.name, error.position)
```

## Errors

Every failed calculation raises a subclass of `OrbitError`.
The class depends on the error kind of the C status.

| Rust error | C status | Python class | Also a |
|---|---|---|---|
| `InvalidInput` | 1 | `InvalidInputError` | `ValueError` |
| `NoValue` | 2 | `NoValueError` | `ArithmeticError` |
| `NoConvergence` | 3 | `NoConvergenceError` | `ArithmeticError` |
| null pointer (C library) | 4 | `NullPointerError` | `ValueError` |
| panic | 5 | `PanicError` | `ArithmeticError` |
| other error | 6 | `UnknownError` | `ArithmeticError` |

An error has the fields `status`, `kind`, `kind_name`, `position`, `name` and `reason`.
For an invalid input, `status` adds 256 times the position plus 1 to the kind.
It also has the fields `expected`, `found`, `index`, `expected_value` and `found_value`.
A field is `None` when the library does not set it.
`revs` must be an `int` in the `uint32_t` range.
Another value raises `ValueError`.

```python
import pyrmathorbit as orbit

try:
    orbit.hohmann(-1.0, 2.0, 1.0)
except orbit.InvalidInputError as error:
    print(error.kind_name, error.name, error.position)
    print(isinstance(error, ValueError))
```

## Keyword arguments

Each argument has the name of the C function argument.
You can give an argument by position or by keyword.

```python
import pyrmathorbit as orbit

print(orbit.hohmann(r1=7000.0, r2=42164.0, mu=398600.4418).tof)
print(orbit.add(a=(1.0, 2.0, 3.0), b=(4.0, 5.0, 6.0)))
```

## Results

A function that returns one number returns a `float`.
A vector, a state or an element set is a tuple of floats.
`hohmann` and `phasing` return a `Hohmann`.
`bielliptic` returns a `BiElliptic`.
`j2_rates` returns a `J2Rates`.
These three classes are frozen dataclasses, so you cannot change a field.
`direction` is `Direction.PROGRADE` or `Direction.RETROGRADE`.
`Direction` is an `IntEnum`.

## Threads and the GIL

The compiled module releases the GIL while it runs the Rust code.
The ctypes layer calls the C library through `ctypes`, which also releases the GIL.
The C library has no state.
Calls from 8 threads give the same bits as serial calls.

## Compiled module or ctypes layer

The wheel has a compiled pyo3 module and a ctypes layer.
The package uses the compiled module when it can import it.
Otherwise it uses the ctypes layer.
Both give the same names, error classes, messages and result bits.
`pyrmathorbit.BACKEND` names the module in use.

```python
import pyrmathorbit as orbit

print(orbit.BACKEND)
```

The value is `"pyrmathorbit._native_pyo3"` or `"ctypes"`.
The package loads the C library in both cases.
So `RICEMATH_ORBIT_LIB` applies to both.

## Differences from the Rust API

- The Python name of a function is the name of the Rust function.
- The `f64` function has the plain name. The `f32` function has the suffix `_f32`. Rust uses one generic function.
- A Rust `State` is a sequence of 6 numbers: `r`, then `v`.
- A Rust `Error` is an exception class of the table above.
- The Rust `Direction` enum is the Python `Direction` `IntEnum`.
- The package does no unit conversion. Use one length unit and one time unit. Angles are in radians.

## Measured inputs

`python/pyrmathorbit/_uncertain.py` wraps each function that has a C `_propagate` export. The wrapper
runs the plain call first and looks for `nominal` and `std_dev` only after a `TypeError` or
`ctypes.ArgumentError`, so the plain path adds no attribute probing. The C library gives the value,
the gradient and the notes; the caller's operators build each output. The two functions
`classical_to_equinoctial` and `equinoctial_to_classical` are in the scope list but have no C
`_propagate` export yet, so they reject measured numbers.

## Source package and free-threaded wheels

The source package holds the Rust sources of the library, of `capi/` and of the pyo3 module, and no
built library. The pyo3 module links the C crate as a Rust library, and `python/pyo3/src/keep.rs`
(made by `tools/gen_keep.py`) keeps every exported C function in the module file, so the ctypes layer
loads that file when no `_lib/` copy exists. The free-threaded wheels for Python 3.14t are built with
`--no-default-features --features free-threaded` (no abi3, and the module declares `gil_used = false`).
