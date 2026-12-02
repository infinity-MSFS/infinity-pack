//! Tests for automatic bit allocation: more fields means less precision.

mod common;

use common::{Rng, tolerance};
use infinity_pack::*;

fn random_layout_roundtrip<const N: usize>(rng: &mut Rng) {
    let mut ranges = [(0.0, 1.0); N];
    for r in &mut ranges {
        let mag = 10f64.powi((rng.next_u64() % 9) as i32 - 4);
        let a = rng.range(-mag, mag);
        *r = (a, a + rng.range(mag * 1e-3, 2.0 * mag));
    }
    let layout = Layout::auto(ranges);
    // Every packed integer decodes, and re-encodes to the identical double.
    for _ in 0..200 {
        let raw = rng.next_u64() & ((1u64 << layout.total_bits()) - 1);
        let p = raw as f64;
        assert_eq!(layout.encode(layout.decode(p).unwrap()).unwrap(), p);
    }
    // Random values round-trip within half a step.
    for _ in 0..200 {
        let mut vals = [0.0; N];
        for (v, &(lo, hi)) in vals.iter_mut().zip(&ranges) {
            *v = rng.range(lo, hi);
        }
        let got = layout.decode(layout.encode(vals).unwrap()).unwrap();
        for (i, (v, g)) in vals.iter().zip(got).enumerate() {
            let f = layout.field(i);
            let tol = tolerance(f);
            assert!((v - g).abs() <= tol);
        }
    }
}

#[test]
fn random_auto_layouts() {
    let mut rng = Rng(7);
    for _ in 0..300 {
        random_layout_roundtrip::<1>(&mut rng);
        random_layout_roundtrip::<2>(&mut rng);
        random_layout_roundtrip::<3>(&mut rng);
        random_layout_roundtrip::<4>(&mut rng);
        random_layout_roundtrip::<7>(&mut rng);
        random_layout_roundtrip::<13>(&mut rng);
    }
}

fn uniform_layout<const N: usize>() -> Layout<N> {
    Layout::auto([(-180.0, 180.0); N])
}

#[test]
fn more_fields_less_precision() {
    let bits = [
        uniform_layout::<1>().field(0).bits(),
        uniform_layout::<2>().field(0).bits(),
        uniform_layout::<3>().field(0).bits(),
        uniform_layout::<4>().field(0).bits(),
        uniform_layout::<5>().field(0).bits(),
        uniform_layout::<6>().field(0).bits(),
        uniform_layout::<8>().field(0).bits(),
    ];
    // One field is capped by f64 resolution at magnitude 180.
    assert_eq!(bits, [50, 27, 18, 14, 11, 9, 7]);
    let res = [
        uniform_layout::<2>().field(1).resolution(),
        uniform_layout::<3>().field(2).resolution(),
        uniform_layout::<4>().field(3).resolution(),
        uniform_layout::<6>().field(5).resolution(),
    ];
    assert!(res.windows(2).all(|w| w[0] < w[1]), "{res:?}");
}

#[test]
fn auto_split_is_even_and_uses_all_bits() {
    let l = uniform_layout::<4>();
    let b: Vec<u32> = l.fields().iter().map(Field::bits).collect();
    assert_eq!(b, [14, 13, 13, 13]);
    assert_eq!(l.total_bits(), 53);
    let l = uniform_layout::<53>();
    assert!(l.fields().iter().all(|f| f.bits() == 1));
    assert_eq!(
        Layout::<54>::try_auto([(0.0, 1.0); 54]),
        Err(LayoutError::TotalBitsExceeded)
    );
}

#[test]
fn auto_redistributes_capped_surplus() {
    // A narrow range far from zero can only use few bits; the rest go to the other field.
    let l = Layout::auto([(1e6, 1e6 + 1e-3), (0.0, 1.0)]);
    let cap = Field::max_bits_for(1e6, 1e6 + 1e-3).unwrap();
    assert!(cap < 26);
    assert_eq!(l.field(0).bits(), cap);
    assert_eq!(l.field(1).bits(), 53 - cap);
    assert_eq!(l.total_bits(), 53);
}
