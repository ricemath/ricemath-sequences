# Exact numbers in Rust

An exact number has no measurement in it: an integer, a fraction of integers in a
formula, a number defined by a standard, or a mathematical constant such as pi or
ln 10. Round it to the float type only once.

- a. Write a fraction as two integers and one division in the float type:
  `1.0 / 3.0`, never `0.3333333333333333`.
- b. Combine exact factors before rounding: `(2/3) * (9/4)` becomes the single
  fraction `3/2`.
- c. Use the fewest roundings: for `1/q`, divide by the integer (`x / 3.0`);
  otherwise multiply by one constant.
- d. Use a product or `powi` for an integer exponent, `sqrt` for `1/2`, and `cbrt`
  for `1/3`. For another fixed `p/q`, use `pow` with one constant.
- e. Take mathematical constants from `core::f64::consts` or `core::f32::consts`,
  or write one constant with 17 significant digits and its exact formula in a
  comment. Write all the digits of a number defined by a standard.
- f. Write a power of ten as `1eN`, with `N` nonnegative. For a negative power,
  divide instead: `x / 1e7`.
- g. A measured, fitted, or chosen number is not exact. Write it as its source
  prints it and mark it `cited`.

The gate runs `python3 -I tools/check_exact_numbers.py --self-test` followed by
`python3 -I tools/check_exact_numbers.py`. The checker uses exact rational
arithmetic to accept integer decimal values and values with a reduced denominator
that is a power of two. It skips comments, strings, raw strings, character
literals, and code from a line containing only `#[cfg(test)]` onward. Tuple
indices, ranges, method calls on integers, and nondecimal integer literals are
not float literals.

A line comment must start with its mark after `//` and optional whitespace:

- `// cited: <source>` permits measured, fitted, or chosen values on that line;
  the source cites their documentation.
- `// cited-begin: <source>` through `// cited-end` permits those values across
  several lines.
- `// exact-ok: <reason>` permits only an algorithm tolerance or limit, never a
  formula coefficient.
- `// exact-ok-begin: <reason>` through `// exact-ok-end` permits only a table of
  mathematical constants from rule e. Give the exact formula or generator in the
  reason.

Empty sources and reasons are errors. These marks declare the reason for an
exception; reviewers must check that the stated use fits the rule. The checker
recognizes the marks but cannot establish their mathematical or source meaning.
It checks decimal literals, rather than proving every algebraic rewrite in
rules a through g.

`tools/exact_scope.txt` contains 17 sorted paths. Every tracked hand-written Rust
source file under `src/` is in the scope; no hand-written source file is left out.
Generated files are excluded. The change preserves every existing library number
and public name. A task that adds a source file with new functions adds its path
to the scope.
