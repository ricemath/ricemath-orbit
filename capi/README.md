# C library

See the [C API guide](../docs/c-api.md) for building, errors and function details.

## Number types

`rm_orbit_NAME` takes `double`. The `_f32` form takes `float`, including
its input and output struct fields. The `_ratio` form takes `rm_ratio`, declared
as `struct { int64_t num; int64_t den; }`, for each real argument. A denominator
of zero is an error; either sign is accepted. Other parameters keep their types.

The `_i64` form takes `int64_t` for each real argument. An `int32_t` fits with
no loss. This form is necessary because C converts an `int64_t` to `double`
without a message, including above 2^53. Rounded forms refuse integers that
`double` cannot represent exactly, including an integer supplied as a ratio
such as `{9007199254740993, 1}`. Other ratios round once to `double`.

The shared [number-form list](../docs/number-forms.tsv) selects the available forms.
A formula marked exact returns a reduced `rm_ratio`; numerator or denominator
overflow in that C result is an error. Other forms return the same output type
as the plain function. Errors leave the output untouched. A `float` result
outside its finite range is an error.

For example, these calls all return status 0 (with `detail` set to `NULL`):

```c
double wide;
float single;
rm_ratio exact;
rm_orbit_constant_acceleration_time(3.0, 0.5, &wide, NULL); /* wide = 6 */
rm_orbit_constant_acceleration_time_f32(3.0f, 0.5f, &single, NULL); /* single = 6 */
rm_orbit_constant_acceleration_time_ratio(
    (rm_ratio){3, 1}, (rm_ratio){1, 2}, &exact, NULL); /* exact = {6, 1} */
rm_orbit_constant_acceleration_time_i64(3, 1, &exact, NULL); /* exact = {3, 1} */
```

Functions with floating-point struct or array inputs keep their existing forms:
the ABI has no ratio/integer layout or conversion buffer for those inputs.
The [exclusion list](../docs/c-number-form-exclusions.md) names these functions and their
reasons. A dash in the shared list also means that form is absent.

