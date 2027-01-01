# Exact numbers in Rust

An exact number has no measurement in it: an integer, a fraction of integers in a
formula, a number defined by a standard, or a mathematical constant. Round it to
the float type once only. This gate check covers new numbers in the declared
scope; it does not correct existing numbers or change library results.

a. Write a fraction as two integers and one division in the float type, such as
   `1.0 / 3.0`, rather than rounded decimal text.
b. Combine exact factors before rounding: `(2/3) * (9/4)` becomes `3/2`.
c. Use the fewest roundings: for `1/q`, divide by the integer (`x / 3.0`);
   otherwise multiply by one constant.
d. Use a product or `powi` for an integer exponent, `sqrt` for `1/2`, `cbrt` for
   `1/3`, and `pow` with one constant for another fixed `p/q`.
e. Take mathematical constants from `core::f64::consts` or `core::f32::consts`,
   or use one constant with 17 significant digits and its exact formula in a
   comment. Keep all digits of a number defined by a standard.
f. Write a power of ten as `1eN` with nonnegative `N`; divide instead of using a
   negative power of ten (`x / 1e7`).
g. A measured, fitted or chosen number is not exact. Write it as its source prints
   it, and mark it `cited`.

## Check and marks

Run `python3 -I tools/check_exact_numbers.py --self-test` for the in-memory
regression tests, and `python3 -I tools/check_exact_numbers.py` for the scope.
The gate part `tools/gate.d/15-exact-numbers.sh` runs both in that order.

The checker reads paths from `tools/exact_scope.txt`, relative to the repository
root, ignoring empty lines and rejecting paths that are not files. It ignores
comments (including nested block comments), strings, raw strings, character
literals and code after a line consisting of `#[cfg(test)]`. Lifetimes remain
code. It distinguishes decimal float literals from integer and base-prefixed
literals, tuple indices, ranges and integer method calls.

A decimal passes without a mark if its exact decimal value is an integer or has
a power-of-two denominator. Underscores and float suffixes do not affect that
value. Other decimals require one of these line-comment marks:

- `// cited: <source>` on the literal's line: measured, fitted or chosen numbers
  with the citation of their documentation.
- `// cited-begin: <source>` through `// cited-end`: the same rule over a block.
- `// exact-ok: <reason>` on the literal's line: only an algorithm tolerance or
  limit, never a formula number.
- `// exact-ok-begin: <reason>` through `// exact-ok-end`: only a table of
  mathematical constants from rule e; give the exact formula or generator.

A mark must start the line comment (after whitespace); `// note: cited: x` is
not a mark. A source or reason after the colon must contain text. Marks identify
facts for review: the lexical checker cannot prove a source, formula, or the
purpose of a constant. In particular, it does not prove factor simplification,
operation choice, or rounding counts.

An unmarked refused decimal produces exit code 1 and
`<file>:<line>: literal <literal> is not exact; use a fraction or mark`.
Success prints `check_exact_numbers: ok`.

## Initial scope and deferred source

The scope contains **32 hand-written Rust source files**, sorted by path. These
are all the passing hand-written files among the 33 tracked Rust files outside
folders named `generated`. Files in `src/generated/` are generated and excluded.
No other source has a first comment declaring that a tool writes it.

| Hand-written source outside the scope | Refused literals |
| --- | ---: |
| `src/sgp4.rs` | 19 |

The excluded source is unchanged. Its existing numbers require a later task.
A task adding a source file with new functions adds its path to the scope.
