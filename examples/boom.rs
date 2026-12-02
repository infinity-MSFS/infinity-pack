//! Boom transform packed into one L:var.
infinity_pack::packed_struct! {
    /// Boom transform.
    pub struct BoomTransform {
        /// Boom elevation.
        pub elevation_deg: { min: -40.0, max: 5.0 },
        /// Boom azimuth.
        pub azimuth_deg:   { min: -20.0, max: 20.0 },
        /// Telescope extension.
        pub extension_m:   { min: 0.0,   max: 6.0 },
    }
}

fn main() -> Result<(), infinity_pack::Error> {
    for (i, f) in BoomTransform::LAYOUT.fields().iter().enumerate() {
        println!(
            "{:<14} {:>2} bits  resolution {:.3e}",
            BoomTransform::FIELD_NAMES[i],
            f.bits(),
            f.resolution()
        );
    }
    let boom = BoomTransform {
        elevation_deg: -22.5,
        azimuth_deg: 3.25,
        extension_m: 4.1,
    };
    let packed = boom.pack()?; // write to e.g. (L:INF_BOOM_XFORM, number)
    println!("packed = {packed}");
    println!("{:?}", BoomTransform::unpack(packed)?);
    Ok(())
}
