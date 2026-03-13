mod consts;
mod useful;
pub use consts::UsefulConsts;
pub use useful::{Int, UsefulInt, UsefulIntTrig, UsefulUInt};
mod fp_type;
pub use fp_type::{HowIsFixed, IsAFixedType};
mod fp_impls;
