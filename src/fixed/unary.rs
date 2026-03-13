use super::{Fixed, HowIsFixed, IsAFixedType, UsefulInt};
use core::ops::*;

impl<T: UsefulInt, const N: usize> Neg for Fixed<T, N>
where
    IsAFixedType<T, N>: HowIsFixed<T>,
{
    type Output = Self;
    fn neg(self) -> Self::Output {
        Self { value: -self.value }
    }
}

impl<T: UsefulInt, const N: usize> Not for Fixed<T, N>
where
    IsAFixedType<T, N>: HowIsFixed<T>,
{
    type Output = Self;
    fn not(self) -> Self::Output {
        Self { value: !self.value }
    }
}
