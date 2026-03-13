#![allow(dead_code)]
use crate::functions::{i32_28, sqrt};

pub trait Roots: Sized {
    fn sqrt(self) -> Option<Self>;
    fn cbrt(self) -> Self;
    fn recip(self) -> Self;
    fn recip_sqrt(self) -> Self;
    fn hypot(self) -> Self;
}

pub trait Trig: Sized {
    fn sincos_first_quad(self) -> (Self, Self);
    fn atan2(self, x: Self) -> Self;
    fn asin(self) -> Self;
    fn acos(self) -> Self;
}

// i32 as i32_30 for now
impl Roots for i32 {
    fn sqrt(self) -> Option<Self> {
        if self < 0 {
            None
        } else {
            // value is u64_60 with top bit clear, i.e. max of 2<<60
            let value = (self as u64) << 30;
            // Treats value as u64, i.e. value * 2^62
            let sqrt_est_u64_32 = sqrt(value, false);
            // sqrt_est_u64_32 is sqrt * 2^31, max of 1.4<<30
            Some((sqrt_est_u64_32 >> 30) as i32)
        }
    }
    fn cbrt(self) -> Self {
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
}

// i32 as i32_28 for now
impl Trig for i32 {
    fn sincos_first_quad(self) -> (i32, i32) {
        i32_28::sincos_first_quad(self)
    }

    fn atan2(self, x: i32) -> i32 {
        i32_28::atan2(self, x)
    }

    fn asin(self) -> i32 {
        i32_28::asin(self)
    }

    fn acos(self) -> i32 {
        i32_28::acos(self)
    }
}
