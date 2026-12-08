# pyrmathorbit

Two-body orbital mechanics for Python: Kepler and Barker equations, universal-variable propagation,
orbital elements, Lambert transfers, Hohmann maneuvers and J2 rates, in f64 and f32.

The wheel holds the C library of the Rust crate `ricemath-orbit` and calls it through `ctypes`.
The package has no runtime dependency.

```
pip install pyrmathorbit
```

```python
import pyrmathorbit
```

See `docs/python.md` in the repository for the API.
