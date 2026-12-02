//! The [`packed_struct!`](crate::packed_struct) macro.

/// Defines a struct of named `f64` fields with a packed `f64` representation.
///
/// Generates:
/// - the struct (deriving `Debug, Clone, Copy, PartialEq`; add others with
///   your own attributes),
/// - `LAYOUT: Layout<N>` built with [`Layout::auto`](crate::Layout::auto) — the 53 bits are split
///   evenly, so adding fields lowers every field's precision — and `FIELD_NAMES: [&str; N]` associated constants,
/// - `pack`, `pack_saturating` and `unpack` methods.
///
/// The layout is validated at compile time.
///
/// ```
/// infinity_pack::packed_struct! {
///     pub struct Gimbal {
///         pub pitch: { min: -90.0, max: 90.0 },
///         pub yaw:   { min: -180.0, max: 180.0 },
///     }
/// }
/// let g = Gimbal::unpack(Gimbal { pitch: 12.0, yaw: -45.0 }.pack()?)?;
/// assert!((g.yaw + 45.0).abs() < 1e-5);
/// # Ok::<(), infinity_pack::Error>(())
/// ```
#[macro_export]
macro_rules! packed_struct {
    (
        $(#[$meta:meta])*
        $vis:vis struct $name:ident {
            $(
                $(#[$fmeta:meta])*
                $fvis:vis $field:ident : {
                    min: $min:expr,
                    max: $max:expr $(,)?
                }
            ),+ $(,)?
        }
    ) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq)]
        $vis struct $name {
            $( $(#[$fmeta])* $fvis $field: f64, )+
        }

        impl $name {
            /// Packing layout for this struct, in field declaration order.
            pub const LAYOUT: $crate::Layout<{ [$(stringify!($field)),+].len() }> =
                $crate::Layout::auto([ $( ($min, $max) ),+ ]);

            /// Field names, indexable by [`Error::field`]($crate::Error::field).
            pub const FIELD_NAMES: [&'static str; { [$(stringify!($field)),+].len() }] =
                [$(stringify!($field)),+];

            /// Packs into one `f64`, rejecting out-of-range or non-finite values.
            ///
            /// # Errors
            /// See [`Layout::encode`]($crate::Layout::encode).
            #[inline]
            pub fn pack(&self) -> ::core::result::Result<f64, $crate::Error> {
                Self::LAYOUT.encode([$(self.$field),+])
            }

            /// Packs into one `f64`, clamping out-of-range values; still
            /// rejects NaN and infinities.
            ///
            /// # Errors
            /// See [`Layout::encode_saturating`]($crate::Layout::encode_saturating).
            #[inline]
            pub fn pack_saturating(&self) -> ::core::result::Result<f64, $crate::Error> {
                Self::LAYOUT.encode_saturating([$(self.$field),+])
            }

            /// Unpacks from one `f64`.
            ///
            /// # Errors
            /// See [`Layout::decode`]($crate::Layout::decode).
            #[inline]
            pub fn unpack(packed: f64) -> ::core::result::Result<Self, $crate::Error> {
                let [$($field),+] = Self::LAYOUT.decode(packed)?;
                ::core::result::Result::Ok(Self { $($field),+ })
            }
        }

        // Force compile-time layout validation even if the struct is unused.
        const _: () = { let _ = $name::LAYOUT; };
    };
}
