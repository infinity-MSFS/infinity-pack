use crate::{LayoutError, MAX_BITS, MIN_STEP_IN_EPS, ValueError};

/// A linearly quantized value over `[min, max]` using `bits` bits.
///
/// `min` and `max` are represented exactly: encoding `min` decodes to `min`,
/// encoding `max` decodes to `max`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Field {
    min: f64,
    max: f64,
    bits: u32,
    max_q: u64,
    /// `(max - min) / max_q` — value per quantization step.
    step: f64,
    /// `max_q / (max - min)` — steps per unit value.
    scale: f64,
}

impl Field {
    /// Defines a field, panicking (a compile error in `const` context) if invalid.
    ///
    /// # Panics
    /// On any condition listed in [`LayoutError`] that applies to a field.
    #[must_use]
    pub const fn new(min: f64, max: f64, bits: u32) -> Self {
        match Self::try_new(min, max, bits) {
            Ok(f) => f,
            Err(LayoutError::ZeroBits) => panic!("field bit width must be at least 1"),
            Err(LayoutError::TooManyBits) => panic!("field bit width must be at most 53"),
            Err(LayoutError::NonFiniteBound) => panic!("field bounds must be finite"),
            Err(LayoutError::EmptyRange) => panic!("field min must be strictly less than max"),
            Err(LayoutError::SpanOverflow) => panic!("field max - min overflows f64"),
            Err(LayoutError::ResolutionTooFine) => {
                panic!("field quantization step is finer than f64 can resolve at these bounds")
            }
            Err(_) => panic!("invalid field"),
        }
    }

    /// Fallible version of [`Field::new`] for layouts built at runtime.
    ///
    /// # Errors
    /// See [`LayoutError`].
    pub const fn try_new(min: f64, max: f64, bits: u32) -> Result<Self, LayoutError> {
        if bits == 0 {
            return Err(LayoutError::ZeroBits);
        }
        if bits > MAX_BITS {
            return Err(LayoutError::TooManyBits);
        }
        if !min.is_finite() || !max.is_finite() {
            return Err(LayoutError::NonFiniteBound);
        }
        // Written so that it is also robust to NaN, even though excluded above.
        if !(min < max) {
            return Err(LayoutError::EmptyRange);
        }
        let span = max - min;
        if !span.is_finite() {
            return Err(LayoutError::SpanOverflow);
        }
        let max_q = (1u64 << bits) - 1;
        let step = span / max_q as f64;
        let max_abs = if min.abs() > max.abs() {
            min.abs()
        } else {
            max.abs()
        };
        if step < MIN_STEP_IN_EPS * max_abs * f64::EPSILON {
            return Err(LayoutError::ResolutionTooFine);
        }
        Ok(Self {
            min,
            max,
            bits,
            max_q,
            step,
            scale: max_q as f64 / span,
        })
    }

    /// Only used to initialise arrays in `const fn`; always overwritten.
    pub(crate) const PLACEHOLDER: Self = Self::new(0.0, 1.0, 1);

    /// The largest bit width `[min, max]` can use (at most 53) while keeping
    /// every quantization level distinct in `f64`.
    ///
    /// # Errors
    /// Any bound error from [`Field::try_new`], or
    /// [`LayoutError::ResolutionTooFine`] if not even one bit fits.
    pub const fn max_bits_for(min: f64, max: f64) -> Result<u32, LayoutError> {
        let mut bits = MAX_BITS;
        loop {
            match Self::try_new(min, max, bits) {
                Ok(_) => return Ok(bits),
                Err(LayoutError::ResolutionTooFine) if bits > 1 => bits -= 1,
                Err(e) => return Err(e),
            }
        }
    }

    /// Lower bound.
    #[must_use]
    pub const fn min(&self) -> f64 {
        self.min
    }

    /// Upper bound.
    #[must_use]
    pub const fn max(&self) -> f64 {
        self.max
    }

    /// Bit width.
    #[must_use]
    pub const fn bits(&self) -> u32 {
        self.bits
    }

    /// Largest quantized integer, `2^bits - 1`.
    #[must_use]
    pub const fn max_quantized(&self) -> u64 {
        self.max_q
    }

    /// Value difference between adjacent quantization levels. The worst-case
    /// round-trip error for an in-range value is half of this.
    #[must_use]
    pub const fn resolution(&self) -> f64 {
        self.step
    }

    /// Quantizes `v`, rejecting values outside `[min, max]`.
    ///
    /// # Errors
    /// [`ValueError::NonFinite`] or [`ValueError::OutOfRange`].
    #[inline]
    pub fn quantize(&self, v: f64) -> Result<u64, ValueError> {
        if !v.is_finite() {
            return Err(ValueError::NonFinite);
        }
        if v < self.min || v > self.max {
            return Err(ValueError::OutOfRange);
        }
        Ok(self.quantize_in_range(v))
    }

    /// Quantizes `v`, clamping finite values into `[min, max]`.
    ///
    /// # Errors
    /// [`ValueError::NonFinite`] for NaN or ±infinity.
    #[inline]
    pub fn quantize_saturating(&self, v: f64) -> Result<u64, ValueError> {
        if !v.is_finite() {
            return Err(ValueError::NonFinite);
        }
        Ok(self.quantize_in_range(v.clamp(self.min, self.max)))
    }

    /// Precondition: `min <= v <= max`.
    #[inline]
    fn quantize_in_range(&self, v: f64) -> u64 {
        // v >= min implies fl(v - min) >= 0, so t is non-negative and the
        // `as` cast below is a floor. Adding 0.5 rounds to nearest.
        let t = (v - self.min) * self.scale;
        let q = (t + 0.5) as u64;
        if q > self.max_q { self.max_q } else { q }
    }

    /// Maps a quantized integer back to a value. Inputs above
    /// [`max_quantized`](Self::max_quantized) saturate to `max`.
    #[inline]
    #[must_use]
    pub fn dequantize(&self, q: u64) -> f64 {
        if q >= self.max_q {
            self.max
        } else {
            self.min + q as f64 * self.step
        }
    }
}
