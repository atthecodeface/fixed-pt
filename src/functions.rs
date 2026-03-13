#![allow(dead_code)]
use super::{UsefulInt, UsefulUInt};
use num_traits::{ConstOne, ConstZero};

/// Takes a value that is an integer
///
/// Returns a value that is the same type but top half integer, bottom half
/// fractional (e.g. u64_32)
///
/// i.e. `x^2 -> x * 2^32` for u64
pub fn sqrt_dbl<F: UsefulUInt>(value: F::Dbl) -> F {
    let mut est_sqrt = F::ZERO;
    let mut est_sqrt_sq = F::Dbl::ZERO;
    for i in (0..F::NB).rev() {
        let new_est_sqrt_sq =
            est_sqrt_sq + (est_sqrt.as_dbl() << (i + 1)) + (F::Dbl::ONE << (2 * i));
        if new_est_sqrt_sq <= value {
            est_sqrt_sq = new_est_sqrt_sq;
            est_sqrt += F::ONE << i;
        }
    }
    est_sqrt
}

/// Takes a value `x_sq` that is an `N` bit unsigned integer such as u64
///
/// Returns a value that is the same type, whose value is `x * 2^N`
///
/// i.e. `x^2 -> x * 2^32` for u64 (or u64_32)
///
/// If 'x_sq' is an N-bit fixed point number with `2B` fractional bits, such as u64_60,
/// then x_sq is really `y_sq*2^(2B)`; the sqrt of this is really `y*2^B`, and the return result
/// is `y * 2^(N/2+B)` (i.e. u64_62)
///
/// If 'x_sq' is an N-bit fixed point number with `2B+1` fractional bits, such as
/// u64_59, then x_sq is really `y_sq*2^(2B+1)`; the sqrt of this would be
/// 'y*sqrt(2)*2^B'. However, we want y*2^B, so first divide by 2 then calculate
/// the sqrt giving `y * 2^(N/2+B)` (i.e. u64_61)
///
/// For example, a u32_24 input produces a u32_28 output; a u64_0 (pure integer)
/// produces a u64_32 output; a 32_17 input produces a 32_24 output.
#[inline]
pub fn sqrt<F: UsefulUInt>(x_sq: F, fractional_is_odd: bool) -> F {
    if fractional_is_odd {
        sqrt_dbl(x_sq.as_dbl() << (F::NB - 1))
    } else {
        sqrt_dbl(x_sq.as_dbl() << F::NB)
    }
}

/// Given a pure fractional value of type `F` (i.e. one is F::MAX+1), return sqrt(1-x^2)
///
/// If x is zero then this will return zero
///
/// This works fine if F is `i64 as u64`
pub fn sqrt_max_minus_x_sq<F: UsefulUInt>(x: F) -> F {
    if x.is_zero() {
        F::ZERO
    } else {
        let mut x_sq = x.as_dbl();
        x_sq *= x_sq;
        sqrt_dbl::<F>((!x_sq) + F::Dbl::ONE)
    }
}

/// Takes a value that is a fixed point value, and returns 1/sqrt()
///
/// Returns a value that is the same type - if input is I.F fixed point then result is (F/2).(I+F/2) fixed point.
///
/// If the input value is considered to be u64_32 then the result is u64_48, as
/// the smallest input value (2^-32) squarerooted (2^-16) has a reciprocal of
/// 2^16, hence the largest value of the result is 2^16 (actually, 2^16-1 in the
/// implementation).
pub fn recip_sqrt<F: UsefulUInt>(x: F) -> F {
    // est_r_sqrt = 1 / sqrt(x) => est_r_sqrt^2 * x = 1
    //
    // If est_r_sqrt has '1<<i' added to it, then
    // est_r_sqrt_sq += (est_r_sq<<(i+1)) + (1<<(2*i))
    // x_times_est_r_sqrt_sq += ((x*est_r_sq)<<(i+1)) + (x<<(2*i))
    //
    // So this needs to maintain x*est_r_sq too, and when est_r_sqrt has `1<<i` added to it:
    //
    // x_times_est_r_sq += x<<i
    //
    // This operation is peformed for each bit i in the possible answer, from top bit down, provided est_r_sqrt^2*x remains less than or equal to 1
    let mut est_r_sqrt = F::ZERO; // x is u32_8 => u32_24
    let mut x_times_est_r_sqrt = F::Dbl::ZERO; // x is u32_8 => u64_32
    let mut x_times_est_r_sqrt_sq = F::Dbl::ZERO; // in theory x is u32_8 => u96_56; in practice u64_24
    let x_shift_fbits = x.as_dbl(); // _upper();
    let one = F::Dbl::ONE << F::NB;
    for i in (0..F::NB).rev() {
        let new_xtesq = {
            if 2 * i < F::NB {
                x_times_est_r_sqrt_sq
                    + (x_times_est_r_sqrt >> (F::NB - i - 1))
                    + (x_shift_fbits >> (F::NB - 2 * i))
            } else {
                x_times_est_r_sqrt_sq
                    + (x_times_est_r_sqrt >> (F::NB - i - 1))
                    + (x_shift_fbits << (2 * i - F::NB))
            }
        };
        let cmp = new_xtesq.cmp(&one);
        if cmp != core::cmp::Ordering::Greater {
            x_times_est_r_sqrt_sq = new_xtesq;
            x_times_est_r_sqrt += (x.as_dbl() << F::NB) >> (F::NB - i);
            est_r_sqrt += F::ONE << i;
            if cmp == core::cmp::Ordering::Equal {
                return est_r_sqrt;
            }
        }
    }
    est_r_sqrt
}

/// Apply a log table to find log(value/one), where 0<value/one<2
///
/// If F is u64_60 then `value`, `one` and the log table (each of 1+2^power) should be in those units.
///
/// The log table can be in any base; normally N is 1,
pub fn apply_log_table<F: UsefulInt, const N: usize>(
    value: F,
    one: F,
    log_table: &[F],
    pow2_table: &[u8],
) -> F {
    let mut log = F::ZERO;
    let mut exp = one;
    for (l, p) in log_table.iter().zip(pow2_table.iter().copied()) {
        for _ in 0..N {
            let new_exp = exp + (exp >> p);
            let cmp = new_exp.cmp(&value);
            if cmp != core::cmp::Ordering::Greater {
                exp = new_exp;
                log += *l;
                if cmp == core::cmp::Ordering::Equal {
                    return log;
                }
            }
        }
    }
    log
}

/// Apply a log table to find -log(one/value), where 0<one/value<2*one
///
pub fn apply_m_log_table<F: UsefulInt, const N: usize>(
    value: F,
    one: F,
    log_table: &[F],
    pow2_table: &[u8],
) -> F {
    let mut log = F::ZERO;
    let mut exp = one;
    for (l, p) in log_table.iter().zip(pow2_table.iter().copied()) {
        for _ in 0..N {
            let new_exp = exp - (exp >> (p + 1));
            let cmp = new_exp.cmp(&value);
            if cmp != core::cmp::Ordering::Less {
                exp = new_exp;
                log += *l;
                if cmp == core::cmp::Ordering::Equal {
                    return log;
                }
            }
        }
    }
    log
}

/// Apply a log table to find log(value)
pub fn apply_inv_log_table<F: UsefulInt, const N: usize>(
    value: F,
    one: F,
    log_table: &[F],
    pow2_table: &[u8],
) -> F {
    let mut log = F::ZERO;
    let mut exp = one;
    for (l, p) in log_table.iter().zip(pow2_table.iter().copied()) {
        for _ in 0..N {
            let new_log = log + *l;
            let cmp = new_log.cmp(&value);
            if cmp != core::cmp::Ordering::Greater {
                log = new_log;
                exp += exp >> p;
                if cmp == core::cmp::Ordering::Equal {
                    return exp;
                }
            }
        }
    }
    exp
}

pub fn apply_inv_m_log_table<F: UsefulInt, const N: usize>(
    value: F,
    one: F,
    log_table: &[F],
    pow2_table: &[u8],
) -> F {
    let mut log = F::ZERO;
    let mut exp = one;
    for (l, p) in log_table.iter().zip(pow2_table.iter().copied()) {
        for _ in 0..N {
            let new_log = log + *l;
            let cmp = new_log.cmp(&value);
            if cmp != core::cmp::Ordering::Greater {
                log = new_log;
                exp -= exp >> (p + 1);
                if cmp == core::cmp::Ordering::Equal {
                    return exp;
                }
            }
        }
    }
    exp
}

pub fn apply_rotation_table<F: UsefulInt, const N: usize>(
    mut angle: F,
    mut vector: (F, F),
    value_table: &[F],
    rotate_table_pow2: &[u8],
) -> (F, (F, F)) {
    // vector.0 should *always* be positive; vector.1 may be negative
    for (v, p) in value_table.iter().zip(rotate_table_pow2.iter().copied()) {
        for _ in 0..N {
            // This loop ought to be able to bail out early
            if angle >= F::ZERO {
                angle -= *v;
                vector = (vector.0 - (vector.1 >> p), vector.1 + (vector.0 >> p));
            } else {
                angle += *v;
                vector = (vector.0 + (vector.1 >> p), vector.1 - (vector.0 >> p));
            }
        }
    }
    (angle, vector)
}

pub fn apply_rotation_table_inv<F: UsefulInt, const N: usize>(
    mut vector: (F, F),
    atan_angles: &[F],
    tan_powers: &[u8],
) -> (F, (F, F)) {
    let mut angle = F::ZERO;
    for (atan, power) in atan_angles.iter().zip(tan_powers.iter().copied()) {
        for _ in 0..N {
            //eprintln!(
            //    "angle {angle:x} atan {atan:x} vector:{:x},{:x}",
            //    vector.0, vector.1,
            //);
            // Note that ths loop cannot bail early, as the angle *must* go
            // through the same number of iterations as it will be scaled
            // dependent on the iterations
            if vector.1 <= F::ZERO {
                angle -= *atan;
                vector = (
                    vector.0 - (vector.1 >> power),
                    vector.1 + (vector.0 >> power),
                );
            } else {
                angle += *atan;
                vector = (
                    vector.0 + (vector.1 >> power),
                    vector.1 - (vector.0 >> power),
                );
            }
        }
    }
    (angle, vector)
}

pub mod i32_28 {
    use crate::functions::{
        apply_inv_log_table, apply_inv_m_log_table, apply_log_table, apply_m_log_table,
        apply_rotation_table, apply_rotation_table_inv,
    };

    pub const NEG_POW2_I32_30: &[u8] = &[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
        25, 26, 27, 28, 29, 30,
    ];
    pub const ATAN_ANGLES_I32_30: &[i32] = &[
        0x3243f6a9, 0x1dac6705, 0xfadbafd, 0x7f56ea7, 0x3feab77, 0x1ffd55c, 0xfffaab, 0x7fff55,
        0x3fffeb, 0x1ffffd, 0x100000, 0x80000, 0x40000, 0x20000, 0x10000, 0x8000, 0x4000, 0x2000,
        0x1000, 0x800, 0x400, 0x200, 0x100, 0x80, 0x40, 0x20, 0x10, 0x8, 0x4, 0x2, 0x1,
    ];
    pub const NEG_POW2_LOG_I32_30: &[u8] = &[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
        25, 26, 27, 28, 29, 30,
    ];
    pub const LOG_POWER_I32_30: &[i32] = &[
        0x2c5c85fe, 0x19f323ed, 0xe47fbe4, 0x789c1dc, 0x3e14618, 0x1f829b1, 0xfe0546, 0x7f80aa,
        0x3fe015, 0x1ff803, 0xffe00, 0x7ff80, 0x3ffe0, 0x1fff8, 0xfffe, 0x8000, 0x4000, 0x2000,
        0x1000, 0x800, 0x400, 0x200, 0x100, 0x80, 0x40, 0x20, 0x10, 0x8, 0x4, 0x2, 0x1,
    ];
    pub const INV_LOG_POWER_I32_30: &[i32] = &[
        0x2c5c85fe, 0x12696211, 0x88bc741, 0x421662d, 0x2082bb1, 0x1020566, 0x8080ac, 0x402015,
        0x200803, 0x100200, 0x80080, 0x40020, 0x20008, 0x10002, 0x8001, 0x4000, 0x2000, 0x1000,
        0x800, 0x400, 0x200, 0x100, 0x80, 0x40, 0x20, 0x10, 0x8, 0x4, 0x2, 0x1, 0x1,
    ];
    pub const HALF_PI_U32_30: u32 = 0x6487ed51;
    pub const COS_SCALE_U32_30: u32 = 0x26dd3b6a;

    pub const NEG_POW2_LOG_I32_28: &[u8] = &[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
        25, 26, 27, 28,
    ];
    // log_table[i] = ln(1 + 2^-i),
    pub const LOG_POWER_I32_28: &[i32] = &[
        0xb17217f, 0x67cc8fb, 0x391fef9, 0x1e27077, 0xf85186, 0x7e0a6c, 0x3f8151, 0x1fe02a,
        0xff805, 0x7fe01, 0x3ff80, 0x1ffe0, 0xfff8, 0x7ffe, 0x4000, 0x2000, 0x1000, 0x800, 0x400,
        0x200, 0x100, 0x80, 0x40, 0x20, 0x10, 0x8, 0x4, 0x2, 0x1, 0x0, 0x0,
    ];
    // inv_log_table[i] = ln(1 - 1/(2^(i + 1))
    pub const INV_LOG_POWER_I32_28: &[i32] = &[
        0xb17217f, 0x49a5884, 0x222f1d0, 0x108598b, 0x820aec, 0x408159, 0x20202b, 0x100805,
        0x80201, 0x40080, 0x20020, 0x10008, 0x8002, 0x4001, 0x2000, 0x1000, 0x800, 0x400, 0x200,
        0x100, 0x80, 0x40, 0x20, 0x10, 0x8, 0x4, 0x2, 0x1, 0x1, 0x0, 0x0,
    ];
    pub const NEG_POW2_I32_28: &[u8] = &[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
        25, 26, 27, 28,
    ];
    pub const ATAN_ANGLES_I32_28: &[i32] = &[
        0xc90fdaa, 0x76b19c1, 0x3eb6ebf, 0x1fd5baa, 0xffaade, 0x7ff557, 0x3ffeab, 0x1fffd5,
        0xffffb, 0x7ffff, 0x40000, 0x20000, 0x10000, 0x8000, 0x4000, 0x2000, 0x1000, 0x800, 0x400,
        0x200, 0x100, 0x80, 0x40, 0x20, 0x10, 0x8, 0x4, 0x2, 0x1,
    ];
    pub const HALF_PI_U32_28: u32 = 0x6487ed51 >> 2;
    pub const COS_SCALE_U32_28: u32 = 0x9b74edb;

    /// Calculate sin and cos of an angle in the range -PI/2 to +PI/2
    ///
    /// Should clamp in range
    pub fn sincos_first_quad(angle: i32) -> (i32, i32) {
        let (c, s) = apply_rotation_table::<_, 1>(
            angle,
            (COS_SCALE_U32_28 as i32, 0),
            ATAN_ANGLES_I32_28,
            NEG_POW2_I32_28,
        )
        .1;
        (s, c)
    }

    /// Calculate atan2(y,x), returning a result in the range -PI/2 to PI/2
    pub fn atan2(y: i32, x: i32) -> i32 {
        let result_is_neg = (x < 0) != (y < 0);

        let x = x.abs();
        let y = y.abs();
        match (x == 0, y == 0) {
            (true, _) => {
                if result_is_neg {
                    -(HALF_PI_U32_28 as i32)
                } else {
                    HALF_PI_U32_28 as i32
                }
            }
            (_, true) => 0,
            _ => {
                if x > y {
                    apply_rotation_table_inv::<_, 2>((x, y), ATAN_ANGLES_I32_28, NEG_POW2_I32_28).0
                } else {
                    HALF_PI_U32_28 as i32
                        - apply_rotation_table_inv::<_, 2>(
                            (y, x),
                            ATAN_ANGLES_I32_28,
                            NEG_POW2_I32_28,
                        )
                        .0
                }
            }
        }
    }

    pub fn asin(s: i32) -> i32 {
        if s == 0 {
            0
        } else {
            let c = (super::sqrt_max_minus_x_sq((s << 4) as u32) >> 4) as i32;
            atan2(s, c)
        }
    }

    pub fn acos(c: i32) -> i32 {
        if c == 0 {
            HALF_PI_U32_28 as i32
        } else {
            let s = (super::sqrt_max_minus_x_sq((c << 4) as u32) as i32) >> 4;
            atan2(s, c)
        }
    }

    pub fn sqrt(x_sq: i32) -> Option<i32> {
        if x_sq < 0 {
            None
        } else {
            // This is overkill probably - could use just sqrt(x_sq) (which returns a u32_30) and >>2
            //
            // super::sqrt takes a u64_60 and returns a u64_62.
            let x_sq_u64_60 = (x_sq as u64) << 32;
            let x_est_u64_62 = super::sqrt(x_sq_u64_60, false);
            Some((x_est_u64_62 >> 34) as i32)
        }
    }
    pub fn ln(x: i32) -> Option<i32> {
        Some(apply_log_table::<_, 1>(
            x,
            1 << 28,
            LOG_POWER_I32_28,
            NEG_POW2_LOG_I32_28,
        ))
    }

    pub fn ln_recip(x: i32) -> Option<i32> {
        Some(apply_m_log_table::<_, 2>(
            x,
            1 << 28,
            INV_LOG_POWER_I32_28,
            NEG_POW2_LOG_I32_28,
        ))
    }

    /// Range supported: ???
    pub fn exp(x: i32) -> Option<i32> {
        Some(apply_inv_log_table::<_, 1>(
            x,
            1 << 28,
            LOG_POWER_I32_28,
            NEG_POW2_LOG_I32_28,
        ))
    }

    /// Range supported: ???
    pub fn exp_m(x: i32) -> Option<i32> {
        Some(apply_inv_m_log_table::<_, 2>(
            x,
            1 << 28,
            INV_LOG_POWER_I32_28,
            NEG_POW2_LOG_I32_28,
        ))
    }
    /*    fn cbrt(self) -> Self {
            0
        }
        fn recip(self) -> Self {
            0
        }
        fn recip_sqrt(self) -> Self {
            0
        }
        fn hypot(self) -> Self {
            0
        }
    */
}
