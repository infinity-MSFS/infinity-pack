//! Shared test helpers.

#![allow(dead_code)] // each test binary uses a different subset

/// `SplitMix64`: tiny deterministic PRNG so tests need no dependencies.
pub struct Rng(pub u64);
impl Rng {
    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    pub fn unit(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.unit()
    }
}

infinity_pack::packed_struct! {
    pub struct Boom {
        pub elevation_deg: { min: -40.0, max: 5.0 },
        pub azimuth_deg:   { min: -20.0, max: 20.0 },
        pub extension_m:   { min: 0.0,   max: 6.0 },
    }
}

/// Worst-case round-trip error allowed for a field: half a step plus float noise.
pub fn tolerance(f: &infinity_pack::Field) -> f64 {
    f.resolution() * 0.5 + 4.0 * f.max().abs().max(f.min().abs()) * f64::EPSILON
}
