//! The conversions with the types of other crates.

#[cfg(feature = "bigdecimal-0_4")]
mod bigdecimal;
#[cfg(feature = "chrono-0_4")]
mod chrono;
mod dependencies;
#[cfg(feature = "jiff-1")]
mod jiff;
#[cfg(any(feature = "num-bigint-0_4", feature = "num-bigint-0_5"))]
mod num_bigint;

/// Asserts that a value of `$datatype` converts into no value of another crate, or into none of this one, with the reason in
/// the message.
#[cfg(any(feature = "bigdecimal-0_4", feature = "chrono-0_4", feature = "jiff-1"))]
macro_rules! assert_refused {
    ($result:expr, $kind:ident, $datatype:ident, $reason:literal) => {{
        let error = $result.map(|value| format!("{value:?}")).unwrap_err();
        let kind = xsd_rs::error::ErrorKind::$kind;
        assert_eq!((error.kind(), error.position()), (kind, None), "{error}");
        assert_eq!(*error.simple_type(), xsd_rs::Datatype::$datatype, "{error}");
        assert!(error.to_string().ends_with(concat!(", because ", $reason)), "{error}");
    }};
}

#[cfg(any(feature = "bigdecimal-0_4", feature = "chrono-0_4", feature = "jiff-1"))]
use assert_refused;
