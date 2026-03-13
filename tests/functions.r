#[test]
fn test_u64_recip() {
    for (v, e) in [
        (2 << 40, 0x00000b504f333f9d),
        (2 << 32, 0x00000b504f333f9de),
        (1 << 32, 1 << 48),
        (1 << 36, 1 << 46),
        (1 << 8, 1 << 60),
        (1 << 0, u64::MAX),
        (2 << 0, 0xb504f333f9de6487),
    ] {
        let f2 = (v as f64) / ((1_u64 << 32) as f64);
        let r_s = recip_sqrt::<u64>(v);
        let r_f = (r_s as f64) / ((1_u64 << 48) as f64);
        let err = r_f - (1.0 / f2.sqrt());
        eprintln!("{v:016x} sqrt -> {r_s:016x} ({r_f:.6} err:{err})");
        assert_eq!(e, r_s);
    }
}

#[test]
fn test_u16() {
    for i in 0..16 {
        let v: u16 = 1 << i;
        let f2 = v as f64;
        let s = sqrt(v, false);
        let f = (s as f64) / ((1_u64 << 8) as f64);
        let err = f2.sqrt() - f;
        eprintln!("{v:016x} sqrt -> {:016x} ({f:.6} err:{err})", s);
        assert!(
            err < 1.0 / 256.0,
            "Err was {err}, max expected was {}",
            1.0 / 256.0
        );
    }
}

#[test]
fn test_u32() {
    for i in 0..32 {
        let v: u32 = 1 << i;
        let f2 = v as f64;
        let s = sqrt(v, false);
        let f = (s as f64) / ((1_u64 << 16) as f64);
        let err = f2.sqrt() - f;
        eprintln!("{v:016x} sqrt -> {:016x} ({f:.6} err:{err})", s);
        assert!(
            err < 1.0 / 65536.0,
            "Err was {err}, max expected was {}",
            1.0 / 65536.0
        );
    }
}

#[test]
fn test_u64() {
    for (v, e, somv2) in [
        (0, 0x0, 0x0),
        (1, 1 << 32, 0xffffffffffffffff),
        (2, 0x16a09e667, 0xffffffffffffffff),
        (3, 0x1bb67ae85, 0xffffffffffffffff),
        (4, 1 << 33, 0xffffffffffffffff),
        (1 << 16, 1 << 40, 0xffffffffffffffff),
        (2 << 16, 0x16a09e667f3, 0xffffffffffffffff),
        (4 << 16, 2 << 40, 0xffffffffffffffff),
        (1 << 32, 1 << 48, 0xffffffffffffffff),
        (2 << 32, 0x16a09e667f3bc, 0xfffffffffffffffd),
        (4 << 32, 2 << 48, 0xfffffffffffffff7),
        (1 << 56, 1 << 60, 0xffff7fffdfffefff),
        (2 << 56, 0x16a09e667f3bcc90, 0xfffdfffdfffbfff5),
        (1 << 60, 1 << 62, 0xff7fdfeff5f8fabb),
        (2 << 60, 0x5a827999fcef3242, 0xfdfdfbf5e3aaf49a),
        (4 << 60, 0x8000000000000000, 0xf7def58a7a76cd8b),
        (8 << 60, 0xb504f333f9de6484, 0xddb3d742c265539d),
        (0xb504f333f9de6484, 0xd744fccad69d6af4, 0xb504f333f9de6484), // 1/sqrt(2) - so sqrt(1-x^2) = sqrt(1-1/2) = 1/sqrt(2)
        (12 << 60, 0xddb3d742c265539d, 0xa953fd4e97c74dbc),           // 3/4, so sqrt(3)/2
        (0xddb3d742c265539d, 0xee3c1ebb579acafb, 0x8000000000000000), // sqrt(3)/2 - so sqrt(1-x^2) = sqrt(1-3/4) = sqrt(1/4) = 1/2
        (u64::MAX - 1, 0xfffffffffffffffe, 0x00000001ffffffff),
        (u64::MAX, 0xffffffffffffffff, 0x000000016a09e667),
    ] {
        let f2 = v as f64;
        let s = sqrt(v, false);
        let c = sqrt_max_minus_x_sq(v);
        let f = (s as f64) / ((1_u64 << 32) as f64);
        let err = f2.sqrt() - f;
        eprintln!("{v:016x} sqrt -> {s:016x} ({f:.6} err:{err}) {c:016x}");
        assert_eq!(
            e, s,
            "Mismatch in expected value of square-root for {v:08x}"
        );
        assert_eq!(
            somv2, c,
            "Mismatch in expected value of square-root of one minus x squared for {v:08x}"
        );
    }
}

#[test]
fn test_i32_28_exp() {
    fn i32_28(f: f64) -> i32 {
        (f * 2.0_f64.powi(28)) as i32
    }
    fn from_i32_28(i: i32) -> f64 {
        (i as f64) / 2.0_f64.powi(28)
    }
    let to_float = from_i32_28;
    let from_float = i32_28;

    // for l_f in [1.2, 1.0, 0.75, 0.5, 0.25, 0.125, 0.0625] {
    for i in 1..=500 {
        let l_f = ((i as f64) / 500.0) * 1.4;
        let l = from_float(l_f);
        let e = i32_28::exp(l).expect("Should have managed exp");
        let e_f = to_float(e);

        let e_r = i32_28::exp_m(l).expect("Should have managed exp_m");
        let e_r_f = to_float(e_r);

        if false {
            eprintln!(
                "l:{l_f} e^l:{e_f} {} 1/e^l:{e_r_f} {}",
                l_f.exp(),
                e_r_f * e_f
            );
        }

        assert!(
            (l_f.exp() - e_f).abs() < 1E-5,
            "Exp(l) versus float version should be equal",
        );
        assert!(
            (e_r_f * e_f - 1.0).abs() < 1E-5,
            "Exp(l) * exp(-l) should be 1.0"
        );
    }

    for i in 1..=500 {
        let e_f = ((i as f64) / 500.0) * 3.5 + 1.0;
        //    for e_f in [
        //        1.0, 1.05, 1.1, 1.15, 1.2, 1.3, 1.4, 1.5, 1.6, 1.7, 1.8, 1.9, 2.0, 2.2, 2.4, 2.6, 2.8, 3.0,
        //        3.2, 3.4, 3.8, 4.5,
        //    ] {
        let e = from_float(e_f);
        let e_r = from_float(1.0 / e_f);
        let l = i32_28::ln(e).expect("Should have managed ln");
        let l_f = to_float(l);

        let l_r = i32_28::ln_recip(e_r).expect("Should have managed ln_m");
        let l_r_f = to_float(l_r);

        if false {
            eprintln!(
                "e:{e_f} ln(e):{l_f} {l:08x} {} {l_r_f} {}",
                e_f.ln(),
                l_r_f - l_f
            );
        }
        assert!(
            (l_f - e_f.ln()).abs() < 1E-5,
            "Ln(e) versus float version should be equal",
        );
        assert!((l_r_f - l_f).abs() < 1E-5, "Ln(e) + ln(1/e) should be 0.0");
    }
    assert!(true, "Force failure");
}

#[test]
fn test_i32_28_trig() {
    fn i32_28(angle: f64) -> i32 {
        (angle * 2.0_f64.powi(28)) as i32
    }
    fn from_i32_28(angle: i32) -> f64 {
        (angle as f64) / 2.0_f64.powi(28)
    }
    let to_float = from_i32_28;
    let from_float = i32_28;

    // Vector is overflowing when it is 0.707 * 1<<30 = 0x2d413ccc and we add 0x3243f6a9 (for +atan(0.5)=26.56 degrees twice)
    let x = i32_28::atan2(1 << 27, 1 << 27);
    let x_f = to_float(x);
    eprintln!("{x:x} {x_f} {}", x_f.to_degrees());
    let e = i32_28::HALF_PI_U32_28 as i32 / 2;
    let err = (e - x).abs();
    assert!(
        err < 4,
        "atan2 of 1,1 is PI/4 (got {x:08x} expected {e:08x}"
    );

    let x = i32_28::atan2(1 << 28, 0);
    let x_f = to_float(x);

    eprintln!("{x:x} {x_f} {}", x_f.to_degrees());
    let e = i32_28::HALF_PI_U32_28 as i32;
    let err = (e - x).abs();
    assert!(
        err < 4,
        "atan2 of 1,0 is PI/2 (got {x:08x} expected {e:08x}"
    );

    let x = i32_28::atan2(1 << 28, 0x376cf5d0 >> 1);
    let x_f = to_float(x);
    eprintln!("{x:x} {x_f} {}", x_f.to_degrees());
    let e = i32_28::HALF_PI_U32_28 as i32 / 3;
    let err = (e - x).abs();
    assert!(
        err < 4,
        "atan2 of 1, sqrt(3) is PI/6 (got {x:08x} expected {e:08x}"
    );

    let x = i32_28::asin(0x2d413ccc >> 2);
    let x_f = to_float(x);
    eprintln!("{x:x} {x_f} {}", x_f.to_degrees());
    let e = i32_28::HALF_PI_U32_28 as i32 / 2;
    let err = (e - x).abs();
    assert!(
        err < 4,
        "asin of 1/sqrt(2) is PI/4 (got {x:08x} expected {e:08x}"
    );

    for i in -20..=20 {
        let i_f = (i as f64) / 20.0;
        let angle_f = core::f64::consts::FRAC_PI_2 * i_f;
        let angle = from_float(angle_f);
        let (s, c) = i32_28::sincos_first_quad(angle);
        let s_f = to_float(s);
        let c_f = to_float(c);
        let e_s_f = angle_f.sin();
        let e_c_f = angle_f.cos();
        eprintln!(
            "{:8.3} sin/cos {s:x}/{c:x} = {s_f}/{c_f} expected {e_s_f}/{e_c_f}",
            angle_f.to_degrees()
        );
        assert!((e_s_f - s_f).abs() < 1E-4, "Error in sin too large");
        assert!((e_c_f - c_f).abs() < 1E-4, "Error in cos too large");
    }
    assert!(true, "Force failure");
}
