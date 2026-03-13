#![allow(dead_code)]

mod traits;
use num_bigint::BigUint;
pub use num_traits::{Float, FromPrimitive};
pub use traits::{BackingKind, TestKind};
pub mod calculate_constants;

/// Iterate in 'n' steps from t0 to t1 inclusive
pub fn float_iter_between<N: Float + FromPrimitive + std::fmt::Debug>(
    t0: N,
    t1: N,
    n: usize,
) -> impl Iterator<Item = N> {
    assert!(
        n >= 2,
        "Float iterator must have at least two steps for begin and end"
    );
    let r = t1 - t0;
    assert!(r >= N::zero(), "Float range must be positive");
    (0..n).map(move |i: usize| t0 + r * N::from_usize(i).unwrap() / N::from_usize(n - 1).unwrap())
}

/// Iterate in 'n' steps from 0 to 1 inclusive
pub fn float_iter<F: Float + FromPrimitive + std::fmt::Debug>(n: usize) -> impl Iterator<Item = F> {
    float_iter_between(F::from_usize(0).unwrap(), F::from_usize(1).unwrap(), n)
}

pub fn big_uint_with_bit_set(n: usize) -> BigUint {
    BigUint::from_u8(1).unwrap() << n
}

pub fn int_bits<T, I, const N: usize>(_t: &T) -> usize
where
    T: TestKind<I, N>,
    I: BackingKind,
{
    std::mem::size_of::<I>() * 8 - N - 1
}

/// Compare the most significant `Float_bits` of the value with the `top_bits`
///
/// The integer_decode yields the most significant bits in 'm'; this can be
/// shifted until the top bit that is set is 'Float_bits-1`
pub fn matches_float<T, I, const N: usize>(value: T, f: f64) -> bool
where
    T: TestKind<I, N> + Float,
    I: BackingKind,
{
    let (m, e, s) = value.integer_decode();
    let value_f = (m as f64) * (s as f64) * 2.0_f64.powi(e as i32);
    let diff = (value_f - f).abs();
    let epsilon = 2.0_f64.powi(-(N as i32));
    diff <= epsilon
}

/// Compare values to be nearly equal - to within `frac_value*2^-N`
///
/// The value from integer_decode is m*2^e, so:
///
/// * if e==-N then compare m and frac_value
///
/// * if e+k==-N then compare m and frac_value<<k
///
/// * if e==k-N then compare m<<k and frac_value
pub fn nearly_equal<T, I, const N: usize>(t: T, e: T, frac_value: u64) -> bool
where
    T: TestKind<I, N> + Float,
    I: BackingKind,
{
    let diff = (t - e).abs();
    let (m, e, s) = diff.integer_decode();
    assert_eq!(s, 1, "Sign of absolute value must be positive");
    let e_diff = e + N as i16;
    dbg!(m, e, s, N, frac_value, e_diff);
    if m == 0 {
        true
    } else if e_diff >= 0 {
        if m << e_diff == 0 {
            false
        } else {
            m << e_diff <= frac_value
        }
    } else {
        m <= frac_value << -e_diff
    }
}
