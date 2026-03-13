use crate::{Fixed, HowIsFixed, IsAFixedType, UsefulInt};

use num_traits::{ConstOne, ConstZero, One, Zero};

impl<T: UsefulInt, const N: usize> Zero for Fixed<T, N>
where
    IsAFixedType<T, N>: HowIsFixed<T>,
{
    fn is_zero(&self) -> bool {
        self == &Self::ZERO
    }
    fn zero() -> Self {
        Self::ZERO
    }
}

impl<T: UsefulInt, const N: usize> ConstZero for Fixed<T, N>
where
    IsAFixedType<T, N>: HowIsFixed<T>,
{
    const ZERO: Self = Self { value: T::ZERO };
}

impl<T: UsefulInt, const N: usize> One for Fixed<T, N>
where
    IsAFixedType<T, N>: HowIsFixed<T>,
{
    fn is_one(&self) -> bool {
        self == &Self::ONE
    }
    fn one() -> Self {
        Self::ONE
    }
}

impl<T: UsefulInt, const N: usize> ConstOne for Fixed<T, N>
where
    IsAFixedType<T, N>: HowIsFixed<T>,
{
    const ONE: Self = Self {
        value: <IsAFixedType<T, N> as HowIsFixed<T>>::ONE,
    };
}
