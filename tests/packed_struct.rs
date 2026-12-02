//! Tests for the `packed_struct!` macro and the generated pack/unpack API.

mod common;

use common::{Boom, Rng, tolerance};
use infinity_pack::*;

#[test]
fn macro_layout() {
    assert_eq!(Boom::LAYOUT.total_bits(), 53);
    assert_eq!(Boom::LAYOUT.spare_bits(), 0);
    assert_eq!(
        Boom::FIELD_NAMES,
        ["elevation_deg", "azimuth_deg", "extension_m"]
    );
    assert_eq!(Boom::LAYOUT.shift(0), 0);
    assert_eq!(Boom::LAYOUT.shift(1), 18);
    assert_eq!(Boom::LAYOUT.shift(2), 36);
}

#[test]
fn endpoints_exact() {
    let lo = Boom {
        elevation_deg: -40.0,
        azimuth_deg: -20.0,
        extension_m: 0.0,
    };
    let hi = Boom {
        elevation_deg: 5.0,
        azimuth_deg: 20.0,
        extension_m: 6.0,
    };
    assert_eq!(lo.pack().unwrap(), 0.0);
    assert_eq!(hi.pack().unwrap(), ((1u64 << 53) - 1) as f64);
    assert_eq!(Boom::unpack(lo.pack().unwrap()).unwrap(), lo);
    assert_eq!(Boom::unpack(hi.pack().unwrap()).unwrap(), hi);
}

#[test]
fn random_roundtrip_error_bound() {
    let mut rng = Rng(1);
    for _ in 0..200_000 {
        let b = Boom {
            elevation_deg: rng.range(-40.0, 5.0),
            azimuth_deg: rng.range(-20.0, 20.0),
            extension_m: rng.range(0.0, 6.0),
        };
        let p = b.pack().unwrap();
        assert_eq!(p, p.trunc());
        assert!(p < (1u64 << 53) as f64);
        let d = Boom::unpack(p).unwrap();
        let vals = [b.elevation_deg, b.azimuth_deg, b.extension_m];
        let got = [d.elevation_deg, d.azimuth_deg, d.extension_m];
        for (i, (v, g)) in vals.iter().zip(got).enumerate() {
            let f = Boom::LAYOUT.field(i);
            let tol = tolerance(f);
            assert!((v - g).abs() <= tol, "field {i}: {v} -> {g}");
        }
        // Idempotent: re-packing decoded values yields the same double.
        assert_eq!(d.pack().unwrap(), p);
    }
}

#[test]
fn rejects_bad_values() {
    let ok = Boom {
        elevation_deg: 0.0,
        azimuth_deg: 0.0,
        extension_m: 1.0,
    };
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let b = Boom {
            azimuth_deg: bad,
            ..ok
        };
        let e = b.pack().unwrap_err();
        assert_eq!(
            e,
            Error::Value {
                field: 1,
                error: ValueError::NonFinite
            }
        );
        assert_eq!(b.pack_saturating().unwrap_err(), e);
        assert_eq!(Boom::FIELD_NAMES[e.field().unwrap()], "azimuth_deg");
    }
    let b = Boom {
        extension_m: 6.000_001,
        ..ok
    };
    assert_eq!(
        b.pack().unwrap_err(),
        Error::Value {
            field: 2,
            error: ValueError::OutOfRange
        }
    );
    let s = Boom::unpack(b.pack_saturating().unwrap()).unwrap();
    assert_eq!(s.extension_m, 6.0);
    let s = Boom::unpack(
        Boom {
            elevation_deg: -1e9,
            ..ok
        }
        .pack_saturating()
        .unwrap(),
    )
    .unwrap();
    assert_eq!(s.elevation_deg, -40.0);
}

#[test]
fn rejects_bad_packed() {
    let limit = (1u64 << 53) as f64;
    for bad in [
        -1.0,
        0.5,
        12.25,
        limit,
        limit * 2.0,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        -f64::MIN_POSITIVE,
        5e-324,
    ] {
        assert!(
            matches!(Boom::unpack(bad), Err(Error::InvalidPacked(_))),
            "{bad}"
        );
    }
    assert!(Boom::unpack(-0.0).is_ok());

    let small = Layout::new([Field::new(0.0, 1.0, 4)]);
    assert!(small.decode(15.0).is_ok());
    assert!(matches!(small.decode(16.0), Err(Error::InvalidPacked(_))));
}
