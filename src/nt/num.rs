use crate::UsefulInt;
use crate::{Fixed, HowIsFixed, IsAFixedType};

// num_traits::PrimInt - no, this is not an integer
// num_traits::Inv ?
// num_traits::Wrapping  Neg/Shl/Shr
// num_traits::Checked Neg/Shl/Shr

impl<T: UsefulInt, const N: usize> num_traits::Num for Fixed<T, N>
where
    IsAFixedType<T, N>: HowIsFixed<T>,
{
    type FromStrRadixErr = ();
    fn from_str_radix(_str: &str, _radix: u32) -> Result<Self, Self::FromStrRadixErr> {
        Ok(Self::default())
    }
}
