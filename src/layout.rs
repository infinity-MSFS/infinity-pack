use crate::{Field, LayoutError, MAX_BITS};

/// An ordered set of fields packed into one `f64`. Field 0 occupies the least
/// significant bits.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Layout<const N: usize> {
    pub(crate) fields: [Field; N],
    pub(crate) shifts: [u32; N],
    total_bits: u32,
    /// `2^total_bits` as `f64` (exact). Packed values must be `< limit`.
    pub(crate) limit: f64,
}

impl<const N: usize> Layout<N> {
    /// Defines a layout, panicking (a compile error in `const` context) if the
    /// fields need more than 53 bits in total or there are none.
    ///
    /// # Panics
    /// On [`LayoutError::NoFields`] or [`LayoutError::TotalBitsExceeded`].
    #[must_use]
    pub const fn new(fields: [Field; N]) -> Self {
        match Self::try_new(fields) {
            Ok(l) => l,
            Err(LayoutError::NoFields) => panic!("layout must contain at least one field"),
            Err(LayoutError::TotalBitsExceeded) => panic!("layout total bit width exceeds 53"),
            Err(_) => panic!("invalid layout"),
        }
    }

    /// Builds a layout from `(min, max)` ranges, **splitting the 53 available
    /// bits evenly across the fields**. The more values you pack, the fewer
    /// bits — and the coarser the [`resolution`](Field::resolution) — each one
    /// gets.
    ///
    /// Allocation is round-robin, so widths differ by at most one bit (earlier
    /// fields get the remainder). A field whose range cannot use more bits
    /// (see [`LayoutError::ResolutionTooFine`]) is capped, and its surplus goes
    /// to the others.
    ///
    /// | fields | bits each   |
    /// |--------|-------------|
    /// | 1      | 53 (capped) |
    /// | 2      | 27 / 26     |
    /// | 3      | 18 / 18 / 17|
    /// | 4      | 14/13/13/13 |
    /// | 6      | 9 / 9 / ... |
    ///
    /// # Panics
    /// On any invalid range, or more than 53 fields.
    #[must_use]
    pub const fn auto(ranges: [(f64, f64); N]) -> Self {
        match Self::try_auto(ranges) {
            Ok(l) => l,
            Err(LayoutError::NoFields) => panic!("layout must contain at least one field"),
            Err(LayoutError::TotalBitsExceeded) => {
                panic!("more than 53 fields: cannot give each field at least one bit")
            }
            Err(LayoutError::NonFiniteBound) => panic!("field bounds must be finite"),
            Err(LayoutError::EmptyRange) => panic!("field min must be strictly less than max"),
            Err(LayoutError::SpanOverflow) => panic!("field max - min overflows f64"),
            Err(LayoutError::ResolutionTooFine) => {
                panic!("field range is too narrow for its magnitude to hold even one bit")
            }
            Err(_) => panic!("invalid layout"),
        }
    }

    /// Fallible version of [`Layout::auto`].
    ///
    /// # Errors
    /// See [`LayoutError`].
    pub const fn try_auto(ranges: [(f64, f64); N]) -> Result<Self, LayoutError> {
        if N == 0 {
            return Err(LayoutError::NoFields);
        }
        if N > MAX_BITS as usize {
            return Err(LayoutError::TotalBitsExceeded);
        }
        let mut caps = [0u32; N];
        let mut i = 0;
        while i < N {
            caps[i] = match Field::max_bits_for(ranges[i].0, ranges[i].1) {
                Ok(c) => c,
                Err(e) => return Err(e),
            };
            i += 1;
        }
        // Round-robin water filling: one bit per field per pass until the
        // budget is spent or every field hits its cap.
        let mut bits = [0u32; N];
        let mut total = 0u32;
        loop {
            let mut progressed = false;
            let mut i = 0;
            while i < N && total < MAX_BITS {
                if bits[i] < caps[i] {
                    bits[i] += 1;
                    total += 1;
                    progressed = true;
                }
                i += 1;
            }
            if !progressed || total == MAX_BITS {
                break;
            }
        }
        let mut fields = [Field::PLACEHOLDER; N];
        let mut i = 0;
        while i < N {
            fields[i] = match Field::try_new(ranges[i].0, ranges[i].1, bits[i]) {
                Ok(f) => f,
                Err(e) => return Err(e),
            };
            i += 1;
        }
        Self::try_new(fields)
    }

    /// Fallible version of [`Layout::new`].
    ///
    /// # Errors
    /// [`LayoutError::NoFields`] or [`LayoutError::TotalBitsExceeded`].
    pub const fn try_new(fields: [Field; N]) -> Result<Self, LayoutError> {
        if N == 0 {
            return Err(LayoutError::NoFields);
        }
        let mut shifts = [0u32; N];
        let mut total = 0u32;
        let mut i = 0;
        while i < N {
            shifts[i] = total;
            // Each field is <= 53 bits and we bail as soon as total > 53, so
            // this cannot overflow.
            total += fields[i].bits();
            if total > MAX_BITS {
                return Err(LayoutError::TotalBitsExceeded);
            }
            i += 1;
        }
        Ok(Self {
            fields,
            shifts,
            total_bits: total,
            limit: (1u64 << total) as f64,
        })
    }

    /// The fields, in packing order.
    #[must_use]
    pub const fn fields(&self) -> &[Field; N] {
        &self.fields
    }

    /// Field `i`.
    ///
    /// # Panics
    /// If `i >= N`.
    #[must_use]
    pub const fn field(&self, i: usize) -> &Field {
        &self.fields[i]
    }

    /// Bit offset of field `i` within the packed integer.
    ///
    /// # Panics
    /// If `i >= N`.
    #[must_use]
    pub const fn shift(&self, i: usize) -> u32 {
        self.shifts[i]
    }

    /// Bits used by all fields together (<= 53).
    #[must_use]
    pub const fn total_bits(&self) -> u32 {
        self.total_bits
    }

    /// Bits still available for more fields.
    #[must_use]
    pub const fn spare_bits(&self) -> u32 {
        MAX_BITS - self.total_bits
    }
}
