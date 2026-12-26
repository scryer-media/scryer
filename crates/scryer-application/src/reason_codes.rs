//! Reason codes as closed enums.
//!
//! A reason is a variant everywhere in Rust. Its code, the string that is
//! stored and that clients read, is written once, beside the variant, and is
//! converted once each way. A code this build does not know, such as one a
//! newer build stored, is kept as it was written by [`StoredReason`].

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// A closed set of reasons, each with one stable code.
pub trait ReasonCode: Copy + Eq + 'static {
    /// The stable code clients read.
    fn code(self) -> &'static str;
    /// The reason a code names; `None` for a code that is not one of them.
    fn parse(code: &str) -> Option<Self>;
}

/// What an error constructor takes as its reason: a variant of an area's
/// reasons, or the code of a reason that is still a string constant.
pub trait IntoReasonCode {
    fn into_reason_code(self) -> &'static str;
}

impl<R: ReasonCode> IntoReasonCode for R {
    fn into_reason_code(self) -> &'static str {
        self.code()
    }
}

impl IntoReasonCode for &'static str {
    fn into_reason_code(self) -> &'static str {
        self
    }
}

/// Declares an area's reasons: the variants with their codes. It gives the
/// enum `ALL`, `CODES`, `code`, `parse`, and `of`, which reads the reason of
/// an application error.
#[macro_export]
macro_rules! reason_codes {
    (
        $(#[$outer:meta])*
        $vis:vis enum $name:ident {
            $($(#[$inner:meta])* $variant:ident => $code:literal,)+
        }
    ) => {
        $(#[$outer])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        $vis enum $name {
            $($(#[$inner])* $variant,)+
        }

        impl $name {
            /// Every reason of the area.
            pub const ALL: &'static [Self] = &[$(Self::$variant,)+];
            /// Every reason's code, in the order of [`Self::ALL`].
            pub const CODES: &'static [&'static str] = &[$($code,)+];

            /// The stable code clients read.
            pub const fn code(self) -> &'static str {
                match self {
                    $(Self::$variant => $code,)+
                }
            }

            /// The reason a code names; `None` for a code that is not one of
            /// the area's.
            pub fn parse(code: &str) -> Option<Self> {
                match code {
                    $($code => Some(Self::$variant),)+
                    _ => None,
                }
            }

            /// The reason an error names, when it is one of the area's.
            pub fn of(error: &$crate::AppError) -> Option<Self> {
                error.reason().and_then(Self::parse)
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(self.code())
            }
        }

        impl serde::Serialize for $name {
            fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.serialize_str(self.code())
            }
        }

        impl $crate::reason_codes::ReasonCode for $name {
            fn code(self) -> &'static str {
                Self::code(self)
            }

            fn parse(code: &str) -> Option<Self> {
                Self::parse(code)
            }
        }
    };
}

/// Declares the reasons of several areas as one: a variant per area, holding
/// that area's reason. Each code belongs to exactly one area.
#[macro_export]
macro_rules! reason_union {
    (
        $(#[$outer:meta])*
        $vis:vis enum $name:ident {
            $($(#[$inner:meta])* $variant:ident($area:ty),)+
        }
    ) => {
        $(#[$outer])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        $vis enum $name {
            $($(#[$inner])* $variant($area),)+
        }

        impl $name {
            /// The stable code clients read.
            pub const fn code(self) -> &'static str {
                match self {
                    $(Self::$variant(reason) => reason.code(),)+
                }
            }

            /// The reason a code names; `None` for a code of no area here.
            pub fn parse(code: &str) -> Option<Self> {
                None$(.or_else(|| <$area>::parse(code).map(Self::$variant)))+
            }

            /// The reason an error names, when it is one of these areas'.
            pub fn of(error: &$crate::AppError) -> Option<Self> {
                error.reason().and_then(Self::parse)
            }
        }

        $(impl From<$area> for $name {
            fn from(reason: $area) -> Self {
                Self::$variant(reason)
            }
        }

        impl From<$area> for $crate::reason_codes::StoredReason<$name> {
            fn from(reason: $area) -> Self {
                Self::Known($name::$variant(reason))
            }
        })+

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(self.code())
            }
        }

        impl serde::Serialize for $name {
            fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.serialize_str(self.code())
            }
        }

        impl $crate::reason_codes::ReasonCode for $name {
            fn code(self) -> &'static str {
                Self::code(self)
            }

            fn parse(code: &str) -> Option<Self> {
                Self::parse(code)
            }
        }
    };
}

/// A reason read from where it was stored or sent: one this build knows, or
/// the code as it was written.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum StoredReason<R> {
    Known(R),
    /// A code this build does not know, byte for byte.
    Unknown(Box<str>),
}

impl<R: ReasonCode> StoredReason<R> {
    /// The reason a stored code names.
    pub fn parse(code: &str) -> Self {
        R::parse(code).map_or_else(|| Self::Unknown(code.into()), Self::Known)
    }

    /// The code, as it is stored and sent.
    pub fn code(&self) -> &str {
        match self {
            Self::Known(reason) => reason.code(),
            Self::Unknown(code) => code,
        }
    }

    /// The reason, when this build knows it.
    pub fn known(&self) -> Option<R> {
        match self {
            Self::Known(reason) => Some(*reason),
            Self::Unknown(_) => None,
        }
    }

    /// Whether this is `reason`.
    pub fn is(&self, reason: impl Into<R>) -> bool {
        self.known() == Some(reason.into())
    }
}

impl<R: ReasonCode> std::fmt::Display for StoredReason<R> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.code())
    }
}

impl<R> From<R> for StoredReason<R> {
    fn from(reason: R) -> Self {
        Self::Known(reason)
    }
}

impl<R: ReasonCode> Serialize for StoredReason<R> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.code())
    }
}

impl<'de, R: ReasonCode> Deserialize<'de> for StoredReason<R> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let code = std::borrow::Cow::<'de, str>::deserialize(deserializer)?;
        Ok(Self::parse(&code))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    crate::reason_codes! {
        /// Two reasons of no area.
        pub enum SampleReason {
            /// The first.
            First => "SAMPLE_FIRST",
            /// The second.
            Second => "SAMPLE_SECOND",
        }
    }

    #[test]
    fn a_code_reads_as_its_variant_and_an_unknown_one_is_kept() {
        for (reason, code) in SampleReason::ALL.iter().zip(SampleReason::CODES) {
            assert_eq!(reason.code(), *code);
            assert_eq!(SampleReason::parse(code), Some(*reason));
            assert_eq!(
                StoredReason::<SampleReason>::parse(code),
                StoredReason::Known(*reason)
            );
        }
        let newer = StoredReason::<SampleReason>::parse("SAMPLE_THIRD");
        assert_eq!(newer.code(), "SAMPLE_THIRD");
        assert_eq!(newer.known(), None);
    }

    #[test]
    fn a_stored_reason_is_its_code_in_json() {
        type Stored = Vec<StoredReason<SampleReason>>;
        let written = r#"["SAMPLE_SECOND","SAMPLE_THIRD"]"#;
        let read: Stored = scryer_codec::json::from_str(written).expect("decode");
        assert_eq!(read[0].known(), Some(SampleReason::Second));
        assert_eq!(read[1].known(), None);
        assert_eq!(
            scryer_codec::json::to_string(&read).expect("encode"),
            written
        );
    }

    #[test]
    fn an_errors_reason_is_read_only_when_it_is_the_areas() {
        let of = |code| SampleReason::of(&crate::AppError::validation_refused(code, "no"));
        assert_eq!(of("SAMPLE_FIRST"), Some(SampleReason::First));
        assert_eq!(of("OTHER"), None);
    }
}
