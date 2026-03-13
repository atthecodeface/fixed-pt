//! Fixed point values
mod arith_code;
pub use arith_code::ArithCode;

mod consts;
mod useful;
pub use consts::{UsefulConsts, u64_4};
pub use useful::{Int, UsefulInt, UsefulIntTrig, UsefulUInt};

pub mod functions;
mod trig;

mod fp_type;
pub use fp_type::{FPType, HowIsFixedPoint};

mod fixed;
pub use fixed::Fixed;

mod binary;
mod unary;

mod nt_casts;
mod nt_checked;
mod nt_consts;
mod nt_float;
mod nt_float_const;
mod nt_num_ops;
mod nt_overflowing;
mod nt_saturating;
mod nt_signed;
mod nt_wrapping;

mod nt_num;

/// A marker trait that is implemented for `Fixed<T,N>` for any type T providing a fixed point value with N fraction bits
///
/// This is implemented automatically when the trait `HowIsFixedPoint<T>` is implemented for `FPType<T,N>`.
///
/// Quite probably the [UsefulConsts] should be somehow part of this? But they are for T...
///
/// This should probably be sealed as external types *cannot* implement it?
pub trait IsFixed<T, const N: usize> {}
impl<T: UsefulInt, const N: usize> IsFixed<T, N> for Fixed<T, N> where
    FPType<T, N>: HowIsFixedPoint<T>
{
}

mod fp_impls;
