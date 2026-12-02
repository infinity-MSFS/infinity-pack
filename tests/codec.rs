//! Tests for the quantized encode/decode API.

use infinity_pack::*;

#[test]
fn quantized_api() {
    let l = Layout::new([Field::new(0.0, 1.0, 3), Field::new(0.0, 1.0, 5)]);
    let p = l.encode_quantized([5, 17]).unwrap();
    assert_eq!(p, f64::from(5 | (17 << 3)));
    assert_eq!(l.decode_quantized(p).unwrap(), [5, 17]);
    assert_eq!(
        l.encode_quantized([8, 0]).unwrap_err(),
        Error::QuantizedOutOfRange { field: 0, value: 8 }
    );
}

#[test]
fn single_bit_flag() {
    let l = Layout::new([Field::new(0.0, 1.0, 1), Field::new(-10.0, 10.0, 16)]);
    let p = l.encode([1.0, 3.0]).unwrap();
    assert_eq!(l.decode(p).unwrap()[0], 1.0);
    assert_eq!(l.decode(l.encode([0.0, 3.0]).unwrap()).unwrap()[0], 0.0);
}
