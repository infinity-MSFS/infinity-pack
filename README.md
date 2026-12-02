# infinity-pack

Packs multiple bounded floats into a single `f64`, so you can send several values through one MSFS var.

Values are quantized and stored as a whole number below 2^53, which an `f64` holds exactly. `no_std`, no dependencies.

## Install

Requires Rust 1.93 or newer.

```toml
[dependencies]
infinity-pack = { path = "../infinity-pack" }
```

## Usage

```rust
infinity_pack::packed_struct! {
    pub struct BoomTransform {
        pub elevation_deg: { min: -40.0, max: 5.0 },
        pub azimuth_deg:   { min: -20.0, max: 20.0 },
        pub extension_m:   { min: 0.0,   max: 6.0 },
    }
}

fn main() -> Result<(), infinity_pack::Error> {
    let boom = BoomTransform {
        elevation_deg: -22.5,
        azimuth_deg: 3.25,
        extension_m: 4.1,
    };

    let packed = boom.pack()?; // write this to the var
    let boom = BoomTransform::unpack(packed)?;
    println!("{boom:?}");
    Ok(())
}
```

`pack` returns an error if a value is out of range. `pack_saturating` clamps it instead. Both reject NaN and infinity.

To choose the bit widths yourself, use `Layout` and `Field` directly:

```rust
use infinity_pack::{Field, Layout};

const LAYOUT: Layout<2> = Layout::new([
    Field::new(0.0, 1.0, 10),
    Field::new(-180.0, 180.0, 20),
]);
```

## Precision

Packing is lossy. The 53 bits are split evenly between fields, so more fields means less precision for each. The worst-case error is about half of `Field::resolution()`.

In the example above, the angles resolve to under 0.0002 degrees and the extension to under 0.00005 m.

Both sides need the same struct definition. Changing the ranges, order or number of fields changes the packed format.

## Development

```sh
cargo run --example boom
cargo test
```

## License

MIT
