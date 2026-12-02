use core::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayoutError {
    /// A field has `bits == 0`.
    ZeroBits,
    /// A field has more than [`MAX_BITS`](crate::MAX_BITS) bits.
    TooManyBits,
    /// `min` or `max` is NaN or infinite.
    NonFiniteBound,
    /// `min >= max`.
    EmptyRange,
    /// `max - min` overflows to infinity.
    SpanOverflow,
    /// The quantization step is smaller than `f64` can resolve at the
    /// magnitude of the bounds; use fewer bits or a range closer to zero.
    ResolutionTooFine,
    /// The layout has no fields.
    NoFields,
    /// The fields' bit widths sum to more than [`MAX_BITS`](crate::MAX_BITS).
    TotalBitsExceeded,
}

impl LayoutError {
    const fn message(self) -> &'static str {
        match self {
            Self::ZeroBits => "field bit width must be at least 1",
            Self::TooManyBits => "field bit width must be at most 53",
            Self::NonFiniteBound => "field bounds must be finite",
            Self::EmptyRange => "field min must be strictly less than max",
            Self::SpanOverflow => "field max - min overflows f64",
            Self::ResolutionTooFine => {
                "field quantization step is finer than f64 can resolve at these bounds"
            }
            Self::NoFields => "layout must contain at least one field",
            Self::TotalBitsExceeded => "layout total bit width exceeds 53",
        }
    }
}

impl fmt::Display for LayoutError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.message())
    }
}

impl core::error::Error for LayoutError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValueError {
    NonFinite,
    OutOfRange,
}

impl fmt::Display for ValueError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NonFinite => "value is NaN or infinite",
            Self::OutOfRange => "value is outside the field range",
        })
    }
}

impl core::error::Error for ValueError {}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Error {
    Value { field: usize, error: ValueError },
    QuantizedOutOfRange { field: usize, value: u64 },
    InvalidPacked(f64),
}

impl Error {
    #[must_use]
    pub const fn field(&self) -> Option<usize> {
        match *self {
            Self::Value { field, .. } | Self::QuantizedOutOfRange { field, .. } => Some(field),
            Self::InvalidPacked(_) => None,
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Value { field, error } => write!(f, "field {field}: {error}"),
            Self::QuantizedOutOfRange { field, value } => {
                write!(
                    f,
                    "field {field}: quantized value {value} exceeds bit width"
                )
            }
            Self::InvalidPacked(v) => write!(f, "packed value {v} is not a valid encoding"),
        }
    }
}

impl core::error::Error for Error {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Value { error, .. } => Some(error),
            _ => None,
        }
    }
}
