mod utils;

use fixed_pt::Fixed;
use utils::{BackingKind, TestKind};

/// An explicit test that requires add to work, that tests 0, 1, 2, 4, 6 and half, using a small amount of raw
///
/// This will not try to test 2, or 4 and 6, if the number of integer bits is too small
pub fn simple_constants<T, I, const N: usize>()
where
    T: TestKind<I, N>,
    I: BackingKind,
{
    let int_bits = utils::int_bits(&T::ZERO);

    let z = T::ZERO;
    let o = T::ONE;

    eprintln!(
        "Simple_constants test on type {} with {N} fractional bits {int_bits} integer bits",
        std::any::type_name::<I>()
    );

    assert!(z.is_zero(), "Zero must be zero");
    assert!(o.is_one(), "One must be one");

    eprintln!("Zero {z:?} One {o:?}");

    assert_ne!(z, o, "One is not zero");

    assert_eq!(z, T::from_u8(0).unwrap(), "Zero must be zero");
    assert_eq!(o, T::from_u8(1).unwrap(), "One must be one");

    assert_eq!(z.integer_decode().0, 0, "Zero encoded as 0");
    assert_eq!(o.integer_decode().2, 1, "One encoded as positive");
    assert_eq!(
        o.integer_decode().0 >> (-o.integer_decode().1),
        1,
        "One encoded as 1<<N"
    );

    if int_bits > 1 {
        let t = o + o;
        assert_eq!(t, T::from_u8(2).unwrap(), "Two must be two");

        eprintln!("Zero {z:?} One {o:?} Two {t:?}");

        assert!(t > o, "2>1");
        assert!(o < t, "1<2");

        if int_bits > 2 {
            let f = t + t;
            assert_eq!(f, T::from_u8(4).unwrap(), "Four must be four");

            assert!(f > t, "4>2");
            assert!(t < f, "2<4");

            let s = t + f;
            assert_eq!(s, T::from_u8(6).unwrap(), "Six must be six");

            assert!(s > f, "6>4");
            assert!(f < s, "4<6");
        }
    }
}

#[test]
fn basic() {
    simple_constants::<Fixed<i8, 4>, i8, 4>();
    simple_constants::<Fixed<i8, 2>, i8, 2>();
    simple_constants::<Fixed<i8, 6>, i8, 6>();

    // float_constants::<Fixed<i8, 4>, i8, 4>();

    // float_constants::<Fixed<i64, 60>, i64, 60>();
    // constants::float_constants::<Fixed<IntN<4>, 240>, IntN<4>, 240>();

    //    assert!(false, "Forced failure");
}
