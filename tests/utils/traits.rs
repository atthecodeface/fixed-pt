use fixed_pt::IsFixed;

pub trait TestKind<I, const N: usize>:
    std::fmt::Debug
    + PartialOrd
    + Copy
    + std::borrow::Borrow<I>
    + std::borrow::BorrowMut<I>
    + num_traits::FromPrimitive
    + num_traits::Num
    + num_traits::ConstOne
    + num_traits::ConstZero
    + num_traits::Float
    + IsFixed<I, N>
{
}

impl<T, I, const N: usize> TestKind<I, N> for T where
    T: std::fmt::Debug
        + PartialOrd
        + Copy
        + std::borrow::Borrow<I>
        + std::borrow::BorrowMut<I>
        + num_traits::FromPrimitive
        + num_traits::Num
        + num_traits::ConstOne
        + num_traits::ConstZero
        + num_traits::Float
        + IsFixed<I, N>
{
}

pub trait BackingKind:
    num_traits::Num
    + num_traits::ConstOne
    + num_traits::ConstZero
    + std::fmt::Debug
    + num_traits::FromPrimitive
    + num_traits::ToPrimitive
    + PartialOrd
    + Copy
{
}

impl<T> BackingKind for T where
    T: num_traits::Num
        + num_traits::ConstOne
        + num_traits::ConstZero
        + std::fmt::Debug
        + num_traits::FromPrimitive
        + num_traits::ToPrimitive
        + PartialOrd
        + Copy
{
}
