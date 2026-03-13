//! Fixed point values
#![no_std]
mod arith_code;
pub use arith_code::ArithCode;

pub mod functions;
mod trig;

mod fixed;
pub use fixed::Fixed;

mod nt;
// mod nt_num_ops;

mod support;
pub use support::{HowIsFixed, IsAFixedType};
pub use support::{UsefulConsts, UsefulInt, UsefulIntTrig, UsefulUInt};

/// A marker trait that is implemented for `Fixed<T,N>` for any type T providing a fixed point value with N fraction bits
///
/// This is implemented automatically when the trait `HowIsFixed<T>` is implemented for `IsAFixedType<T,N>`.
///
/// Quite probably the [UsefulConsts] should be somehow part of this? But they are for T...
///
/// This should probably be sealed as external types *cannot* implement it?
pub trait IsFixed<T, const N: usize> {}
impl<T: UsefulInt, const N: usize> IsFixed<T, N> for Fixed<T, N> where
    IsAFixedType<T, N>: HowIsFixed<T>
{
}
