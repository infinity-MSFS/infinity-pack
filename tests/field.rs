//! Tests for single-field quantization and layout validation.

use infinity_pack::*;

#[test]
fn awkward_bounds_endpoints_exact() {
    // min + (max - min) != max in floating point for these bounds.
    let f = Field::new(-0.1, 0.3, 20);
    assert_eq!(f.dequantize(f.quantize(0.3).unwrap()), 0.3);
    assert_eq!(f.dequantize(f.quantize(-0.1).unwrap()), -0.1);
}

#[test]
fn exhaustive_small_fields_idempotent_and_monotonic() {
    for &(min, max) in &[
        (-1.0, 1.0),
        (0.0, 360.0),
        (-0.1, 0.3),
        (1000.0, 1000.5),
        (-1e6, -1e5),
    ] {
        for bits in 1..=14 {
            let f = Field::new(min, max, bits);
            let mut prev = f64::NEG_INFINITY;
            for q in 0..=f.max_quantized() {
                let v = f.dequantize(q);
                assert!(v > prev, "not strictly monotonic at q={q}");
                assert!(v >= min && v <= max);
                assert_eq!(f.quantize(v).unwrap(), q);
                prev = v;
            }
        }
    }
}

#[test]
fn layout_validation() {
    assert_eq!(Field::try_new(0.0, 1.0, 0), Err(LayoutError::ZeroBits));
    assert_eq!(Field::try_new(0.0, 1.0, 54), Err(LayoutError::TooManyBits));
    assert_eq!(
        Field::try_new(f64::NAN, 1.0, 8),
        Err(LayoutError::NonFiniteBound)
    );
    assert_eq!(
        Field::try_new(0.0, f64::INFINITY, 8),
        Err(LayoutError::NonFiniteBound)
    );
    assert_eq!(Field::try_new(1.0, 1.0, 8), Err(LayoutError::EmptyRange));
    assert_eq!(Field::try_new(2.0, 1.0, 8), Err(LayoutError::EmptyRange));
    assert_eq!(
        Field::try_new(-f64::MAX, f64::MAX, 8),
        Err(LayoutError::SpanOverflow)
    );
    // 53 uniform bits over [0, 1] is finer than ulp(1).
    assert_eq!(
        Field::try_new(0.0, 1.0, 53),
        Err(LayoutError::ResolutionTooFine)
    );
    assert_eq!(
        Field::try_new(1e6, 1e6 + 1.0, 40),
        Err(LayoutError::ResolutionTooFine)
    );
    assert!(Field::try_new(0.0, 1.0, 48).is_ok());

    let f = Field::new(0.0, 1.0, 27);
    assert_eq!(Layout::<0>::try_new([]), Err(LayoutError::NoFields));
    assert_eq!(Layout::try_new([f, f]), Err(LayoutError::TotalBitsExceeded));
    assert!(Layout::try_new([f, Field::new(0.0, 1.0, 26)]).is_ok());
}
