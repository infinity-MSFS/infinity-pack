use crate::{Error, Field, Layout, ValueError};

impl<const N: usize> Layout<N> {
    /// Packs `values`, rejecting any that lie outside their field's range.
    ///
    /// # Errors
    /// [`Error::Value`] identifying the first offending field.
    #[inline]
    pub fn encode(&self, values: [f64; N]) -> Result<f64, Error> {
        self.encode_with(values, Field::quantize)
    }

    /// Packs `values`, clamping out-of-range finite values to their bounds.
    ///
    /// # Errors
    /// [`Error::Value`] with [`ValueError::NonFinite`] for NaN or ±infinity.
    #[inline]
    pub fn encode_saturating(&self, values: [f64; N]) -> Result<f64, Error> {
        self.encode_with(values, Field::quantize_saturating)
    }

    #[inline]
    fn encode_with(
        &self,
        values: [f64; N],
        quantize: impl Fn(&Field, f64) -> Result<u64, ValueError>,
    ) -> Result<f64, Error> {
        let mut raw = 0u64;
        for (i, (field, v)) in self.fields.iter().zip(values).enumerate() {
            let q = quantize(field, v).map_err(|error| Error::Value { field: i, error })?;
            raw |= q << self.shifts[i];
        }
        Ok(raw as f64) // exact: raw < 2^53
    }

    /// Packs already-quantized integers.
    ///
    /// # Errors
    /// [`Error::QuantizedOutOfRange`] if any integer exceeds its field width.
    pub fn encode_quantized(&self, quantized: [u64; N]) -> Result<f64, Error> {
        let mut raw = 0u64;
        for (i, (field, q)) in self.fields.iter().zip(quantized).enumerate() {
            if q > field.max_quantized() {
                return Err(Error::QuantizedOutOfRange { field: i, value: q });
            }
            raw |= q << self.shifts[i];
        }
        Ok(raw as f64)
    }

    /// Unpacks into values.
    ///
    /// # Errors
    /// [`Error::InvalidPacked`] if `packed` is not a whole number in
    /// `[0, 2^total_bits)`.
    #[inline]
    pub fn decode(&self, packed: f64) -> Result<[f64; N], Error> {
        let q = self.decode_quantized(packed)?;
        let mut out = [0.0; N];
        for ((o, field), q) in out.iter_mut().zip(&self.fields).zip(q) {
            *o = field.dequantize(q);
        }
        Ok(out)
    }

    /// Unpacks into the raw quantized integers.
    ///
    /// # Errors
    /// [`Error::InvalidPacked`] if `packed` is not a whole number in
    /// `[0, 2^total_bits)`.
    #[inline]
    pub fn decode_quantized(&self, packed: f64) -> Result<[u64; N], Error> {
        let raw = self.packed_to_raw(packed)?;
        let mut out = [0u64; N];
        for ((o, field), &shift) in out.iter_mut().zip(&self.fields).zip(&self.shifts) {
            *o = (raw >> shift) & field.max_quantized();
        }
        Ok(out)
    }

    /// Validates `packed` and returns its integer value.
    #[inline]
    fn packed_to_raw(&self, packed: f64) -> Result<u64, Error> {
        // Negated comparison so NaN is rejected too. `-0.0` passes and maps to 0.
        if !(packed >= 0.0 && packed < self.limit) {
            return Err(Error::InvalidPacked(packed));
        }
        let raw = packed as u64; // truncates; exact for whole numbers < 2^53
        if raw as f64 != packed {
            return Err(Error::InvalidPacked(packed)); // had a fractional part
        }
        Ok(raw)
    }
}
