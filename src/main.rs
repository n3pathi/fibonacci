fn main() {
    for i in 0..=1000 {
        match fibonacci(i) {
            Some(f) => println!("fibonacci({}) = {}", i, f),
            None => break,
        }
    }
}

/// Returns the `n`th Fibonacci number, with F(0) = 0 and F(1) = 1,
/// or `None` if it does not fit in a `u128`.
fn fibonacci(n: u128) -> Option<u128> {
    // Start from F(-1) = 1 and F(0) = 0, so no term past F(n) is ever computed.
    let (mut prev, mut current) = (1u128, 0u128);
    for _ in 0..n {
        let next = current.checked_add(prev)?;
        prev = current;
        current = next;
    }
    Some(current)
}

#[cfg(test)]
mod tests {
    use crate::fibonacci;
    use proptest::prelude::*;

    /// Largest `n` for which `fibonacci(n)` fits in a `u128`.
    const MAX_N: u128 = 186;

    #[test]
    fn test_fibonacci() {
        assert_eq!(fibonacci(0), Some(0));
        assert_eq!(fibonacci(1), Some(1));
        assert_eq!(fibonacci(2), Some(1));
        assert_eq!(fibonacci(3), Some(2));
        assert_eq!(fibonacci(4), Some(3));
    }

    /// Mixes values near the overflow boundary with the full `u128` range.
    fn any_index() -> impl Strategy<Value = u128> {
        prop_oneof![0..=2 * MAX_N, MAX_N - 2..=MAX_N + 3, any::<u128>()]
    }

    proptest! {
        #[test]
        fn each_term_is_sum_of_previous_two(n in 2..=MAX_N) {
            let sum = fibonacci(n - 1).unwrap() + fibonacci(n - 2).unwrap();
            prop_assert_eq!(fibonacci(n), Some(sum));
        }

        // Addition identity: F(m + n) = F(m) * F(n + 1) + F(m - 1) * F(n)
        #[test]
        fn satisfies_addition_identity(
            (m, n) in (1..MAX_N).prop_flat_map(|m| (Just(m), 1..=MAX_N - m))
        ) {
            let f = |i| fibonacci(i).unwrap();
            prop_assert_eq!(f(m + n), f(m) * f(n + 1) + f(m - 1) * f(n));
        }

        #[test]
        fn returns_none_exactly_when_result_overflows(n in any_index()) {
            prop_assert_eq!(fibonacci(n).is_some(), n <= MAX_N);
        }
    }
}
