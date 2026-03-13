use fixed_pt::UsefulIntTrig;
mod utils;
use fixed_pt::functions::i32_28;
#[test]
fn test_sincos() {
    fn i32_28(angle: f32) -> i32 {
        (angle * 2.0_f32.powi(28)) as i32
    }
    fn from_i32_28(angle: i32) -> f32 {
        (angle as f32) / 2.0_f32.powi(28)
    }
    let to_float = from_i32_28;
    let from_float = i32_28;
    for t in utils::float_iter::<f32>(10) {
        let angle_f32: f32 = std::f32::consts::FRAC_PI_2 * t;
        let (s_f32, c_f32) = angle_f32.sin_cos();
        let angle: i32 = from_float(angle_f32);
        let (s_i32, c_i32) = i32_28::sincos_first_quad(angle);

        eprintln!(
            "{angle:08x} {s_i32:08x} {c_i32:08x} {angle_f32} {s_f32} {c_f32} {} {}",
            to_float(s_i32),
            to_float(c_i32),
        );
        assert!(
            (to_float(s_i32) - s_f32).abs() < 1.0E-6,
            "{t} s_i32={s_i32:08x} s_f32={:08x} ({} {s_f32}) - Mismatch in sine of angle",
            from_float(s_f32),
            to_float(s_i32)
        );
        assert!(
            (to_float(c_i32) - c_f32).abs() < 1.0E-6,
            "{t} c_i32={c_i32:08x} c_f32={:08x} ({} {c_f32}) - Mismatch in cosine of angle",
            from_float(c_f32),
            to_float(c_i32)
        );
    }
}
