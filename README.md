# fibonacci

A small Rust program that prints every Fibonacci number that fits in a `u128`,
from F(0) to F(186). It is tested with
[proptest](https://docs.rs/proptest), a property-based testing library.

```sh
cargo run    # print the sequence
cargo test   # run the tests
```

`fibonacci(n)` returns `Option<u128>`: `Some(F(n))` up to `n = 186`, and `None`
beyond that, where the result would overflow.

## Why proptest?

An example-based test checks inputs chosen by hand, such as
`fibonacci(4) == Some(3)`. A property-based test states a rule that should hold
for *every* input, and proptest checks it against randomly generated ones
(10,000 cases per test in this project). When a case fails, proptest *shrinks* it to a
simpler input that still fails.

Fibonacci numbers suit this well because they satisfy known identities, so the
tests can check results without a table of expected values.

## The properties

The tests are in `src/main.rs`. `test_fibonacci` pins F(0) to F(4) by hand;
the rest are properties:

| Test | Property |
|---|---|
| `each_term_is_sum_of_previous_two` | F(n) = F(n - 1) + F(n - 2) |
| `satisfies_addition_identity` | F(m + n) = F(m) · F(n + 1) + F(m - 1) · F(n) |
| `returns_none_exactly_when_result_overflows` | The result is `Some` if and only if `n <= 186` |

The hand-written examples still matter: a function that always returned
`Some(0)` would satisfy both identities.

## Generating inputs

Proptest calls an input generator a *strategy*. The tests use three kinds:

- **Ranges:** `n in 2..=MAX_N` picks a value from the range.
- **Dependent values:** the addition identity needs `m + n <= MAX_N`, so
  `prop_flat_map` picks `m` first, then an `n` that fits.
- **Mixed sources:** `any_index()` uses `prop_oneof!` to combine small values,
  values next to the overflow boundary, and the full `u128` range. Sampling
  only the full range would almost never land near 186, where an off-by-one
  error would show up.

`any_index()` is a separate function because the IDE reported false errors when
`prop_oneof!` was written directly inside the `proptest!` block.

## Regression seeds

When a test fails, proptest saves the failing case's seed in
`proptest-regressions/main.txt` and replays it before generating new cases on
later runs. Commit this file so everyone reruns the same cases.

## Number of cases

`.cargo/config.toml` sets `PROPTEST_CASES` to 10,000, up from proptest's default
of 256. Cargo applies it to every `cargo test` run in this project.

To use a different number for one run, set the variable in your shell, which
takes precedence:

```sh
PROPTEST_CASES=100000 cargo test
```
