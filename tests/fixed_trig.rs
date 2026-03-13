use fixed_pt::{Fixed, UsefulIntTrig};
use num_traits::FromPrimitive;
#[test]
fn test_thing() {
    for n in 0..100 {
        let angle_f = (n as f32) * core::f32::consts::PI / 12.0;
        let angle: Fixed<i32, 16> = angle_f.try_into().unwrap();
        let (sin, cos) = angle.sincos();
        eprintln!(
            "{angle_f} sin:{}=={} cos:{}=={}",
            angle_f.sin(),
            sin as f32 / (1_u64 << 28) as f32,
            angle_f.cos(),
            cos as f32 / (1_u64 << 28) as f32,
        );

        let sin_diff = (angle_f.sin() - (sin as f32 / (1_u64 << 28) as f32)).abs();
        let cos_diff = (angle_f.cos() - (cos as f32 / (1_u64 << 28) as f32)).abs();
        assert!(
            sin_diff < 1E-4,
            "Maximum difference in sin should be less than 1E-4"
        );
        assert!(
            cos_diff < 1E-4,
            "Maximum difference in cos should be less than 1E-4"
        );
    }
    // assert!(false, "Force failure");
}
