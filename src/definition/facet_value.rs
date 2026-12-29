//! A bound or an enumerated value, as a caller gives it.

use crate::{
    Error,
    List,
    SimpleType,
    Value,
    assess::{call::Call, entity::EntityCheck, literal::read, value::check_value},
    binary::{Base64Binary, HexBinary},
    error::ErrorKind,
    name::{Entities, Entity, Id, IdRef, IdRefs, Name, NcName, NmToken, NmTokens, Notation, QName},
    numeric::{Decimal, Double, Float, Integer, NegativeInteger, NonNegativeInteger, NonPositiveInteger, PositiveInteger},
    temporal::{Date, DateTime, DateTimeStamp, DayTimeDuration, Duration, GDay, GMonth, GMonthDay, GYear, GYearMonth, Time, YearMonthDuration},
    text::{Language, NormalizedString, Token, XmlString},
    uri::AnyUri,
    value::assessed::Assessed,
};
use alloc::{
    borrow::ToOwned,
    string::{String, ToString},
};

/// A bound or an enumerated value, given as a literal of the base type or as a value.
///
/// The methods of [`Restriction`](crate::definition::Restriction) take everything that converts into it, so a caller
/// seldom names the type.
///
/// - A text is a literal. It is read as the base type reads one, in the context of the restriction.
/// - A number of Rust is written as a literal, so `100` is a bound of `xs:double` as well as of `xs:decimal`. The
///   infinities and NaN are `INF`, `-INF` and `NaN`.
/// - A [`Value`], a `bool` and every type of this crate that holds a value are taken as they are. They have to be in the
///   value space of the base type, as [`SimpleType::contains_in`] says. For an enumerated value that is not a text, a pattern
///   can leave that open. The definition is then refused. Give a literal instead of the value to settle it.
///
/// The patterns of the base type say nothing about a bound. A pattern is about the way in which a literal is written, and a
/// bound is a value. So `100` is a bound of a price that is always written as in `100.00`.
///
/// A name for `xs:ENTITY` is not checked against a declaration, whichever way it is given. The value space of that datatype
/// is scoped to one instance document (XSD 1.1 Part 2 section 3.4.11), and a definition belongs to none. The literals of the
/// new datatype are checked where they are read. In a union every such name is a value of `xs:ENTITY`, so a later member type
/// of another primitive datatype gives it no value.
///
/// A reference to any of these converts in the same way, so `enumeration(&sizes)` takes a list that the caller keeps.
///
/// ```
/// # #[cfg(feature = "patterns")] {
/// use xsd_rs::{Datatype, name::QName, temporal::Date};
///
/// let red = QName::new("http://example.org/", "red")?;
/// let warning = Datatype::QName.restrict().enumeration([red]).build()?;
/// assert_eq!(warning.facets().enumeration().map(<[_]>::len), Some(1));
///
/// let opening: Date = xsd_rs::parse("2025-06-01")?;
/// let season = Datatype::Date
///     .restrict()
///     .min_inclusive(opening)
///     .max_exclusive("2025-09-01")
///     .build()?;
/// assert!(season.validate("2025-05-31").is_err());
///
/// // A bound of one datatype is given to another one.
/// if let Some(bound) = season.facets().min_inclusive() {
///     let later = Datatype::Date.restrict().min_inclusive(bound).build()?;
///     assert!(later.validate("2025-09-01").is_ok());
/// }
///
/// // The pattern says how a literal is written, and it refuses no bound.
/// let price = Datatype::Decimal
///     .restrict()
///     .pattern(r"[0-9]+\.[0-9]{2}")
///     .build()?;
/// let cheap = price.restrict().max_inclusive(100).build()?;
/// assert!(cheap.validate("99.95").is_ok());
/// assert!(cheap.validate("100.05").is_err());
/// # }
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Clone, Debug)]
pub struct FacetValue(Given);

/// The two ways to give a value.
#[derive(Clone, Debug)]
enum Given {
    /// A literal of the base type.
    Literal(String),
    /// A value.
    Value(Value),
}

impl FacetValue {
    /// The value of a bound, which is in the value space of `base`.
    ///
    /// The patterns of `base` are not asked. A bound has to be a value of the base type (XSD 1.1 Part 2 section 4.3.7), and no
    /// rule asks whether the text that gives it is a literal there, as the one for an enumerated value does (section 4.3.5.3).
    pub(super) fn read_bound_in(self, base: &SimpleType, call: &Call<'_>) -> Result<Value, Error> {
        let kind = match self.0 {
            Given::Literal(_) => ErrorKind::Facet,
            Given::Value(_) => ErrorKind::ValueSpace,
        };
        let value = self.read_as(&SimpleType::from(base.nearest_built_in()), call);
        let value = value.map_err(|error| error.named(base))?;
        let answer = base.facets().check_value(Assessed::new(value.items(), base, None), call);
        answer.map_err(|error| error.violation_as(kind))?;
        Ok(value)
    }

    /// The value in the value space of `base`, where the context of `call` resolves the names of a literal.
    ///
    /// Whether a document declares an entity is left open, because a definition belongs to no document (XSD 1.1 Part 2 section
    /// 3.4.11).
    pub(super) fn read_in(self, base: &SimpleType, call: &Call<'_>) -> Result<Value, Error> {
        match &self.0 {
            Given::Literal(literal) if base.is_open_notation() => read_notation(literal, base, call),
            Given::Literal(_) | Given::Value(_) => self.read_as(base, call),
        }
    }

    /// The value in the value space of `simple_type`. No document declares an entity for it.
    fn read_as(self, simple_type: &SimpleType, call: &Call<'_>) -> Result<Value, Error> {
        let environment = call.accepting(EntityCheck::NoDocument);
        match self.0 {
            Given::Literal(literal) => read(simple_type, &literal, environment),
            Given::Value(value) => check_value(simple_type, value.items(), environment).map(|()| value),
        }
    }
}

/// The notation that a literal of a restriction names, whose base type enumerates none yet (XSD 1.1 Part 2 section 3.3.19).
///
/// `xs:NOTATION` validates no other literal. The facets that the base type has hold for this one too.
fn read_notation(literal: &str, base: &SimpleType, call: &Call<'_>) -> Result<Value, Error> {
    let value = Notation::resolve(literal, call.context).map(Value::from).map_err(|error| error.named(base))?;
    let facets = base.facets();
    facets.check_literal(literal).map_err(|facet| Error::because(ErrorKind::Facet, base, facet))?;
    facets.check_value(Assessed::new(value.items(), base, None), call)?;
    Ok(value)
}

/// Writes `From` for each form of a text, by the function that makes it an owned one.
macro_rules! text {
    ($($type:ty, $own:expr;)*) => {
        $(
            /// A literal of the base type.
            impl From<$type> for FacetValue {
                fn from(literal: $type) -> FacetValue {
                    FacetValue(Given::Literal($own(literal)))
                }
            }
        )*
    };
}

/// Writes `From` for each integer of Rust and for a reference to one.
macro_rules! integer {
    ($($type:ty),*) => {
        $(
            /// A literal of the base type.
            impl From<$type> for FacetValue {
                fn from(number: $type) -> FacetValue {
                    FacetValue(Given::Literal(number.to_string()))
                }
            }

            /// A literal of the base type.
            impl From<&$type> for FacetValue {
                fn from(number: &$type) -> FacetValue {
                    FacetValue::from(*number)
                }
            }
        )*
    };
}

/// Writes `From` for each type that holds a value and for a reference to one.
macro_rules! value {
    ($($type:ty),* $(,)?) => {
        $(
            /// The value itself.
            impl From<$type> for FacetValue {
                fn from(value: $type) -> FacetValue {
                    FacetValue(Given::Value(Value::from(value)))
                }
            }

            /// The value itself, copied.
            impl From<&$type> for FacetValue {
                fn from(value: &$type) -> FacetValue {
                    FacetValue::from(value.clone())
                }
            }
        )*
    };
}

/// Writes `From` for a floating-point type, whose infinities XSD names in its own way, and for a reference to one.
macro_rules! floating_point {
    ($($type:ident),*) => {
        $(
            /// A literal of the base type, the shortest one that reads as this number.
            impl From<$type> for FacetValue {
                fn from(number: $type) -> FacetValue {
                    if number == $type::INFINITY {
                        FacetValue::from("INF")
                    } else if number == $type::NEG_INFINITY {
                        FacetValue::from("-INF")
                    } else {
                        FacetValue::from(number.to_string())
                    }
                }
            }

            /// A literal of the base type, the shortest one that reads as this number.
            impl From<&$type> for FacetValue {
                fn from(number: &$type) -> FacetValue {
                    FacetValue::from(*number)
                }
            }
        )*
    };
}

text! {
    &str, str::to_owned;
    &&str, |literal: &&str| (*literal).to_owned();
    String, |literal| literal;
    &String, String::clone;
}

integer!(i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize);
floating_point!(f32, f64);

value! {
    Value, List, XmlString, NormalizedString, Token, Language, NmToken, NmTokens, Name, NcName, Id, IdRef, IdRefs, Entity,
    Entities, bool, Decimal, Integer, NonPositiveInteger, NegativeInteger, NonNegativeInteger, PositiveInteger, Float, Double,
    Duration, YearMonthDuration, DayTimeDuration, DateTime, DateTimeStamp, Time, Date, GYearMonth, GYear, GMonthDay, GDay, GMonth,
    HexBinary, Base64Binary, AnyUri, QName, Notation,
}

#[cfg(test)]
mod tests {
    use crate::{
        Value,
        definition::{FacetValue, facet_value::Given},
        numeric::Double,
    };
    use alloc::{string::String, vec::Vec};

    /// The literal, or `None` for a value.
    fn literal(value: impl Into<FacetValue>) -> Option<String> {
        match value.into().0 {
            Given::Literal(literal) => Some(literal),
            Given::Value(_) => None,
        }
    }

    #[test]
    fn a_text_and_a_number_of_rust_are_literals() {
        let words = [String::from("S"), String::from("007")];
        assert_eq!(words.iter().map(literal).collect::<Option<Vec<_>>>(), Some(words.to_vec()));
        assert_eq!(literal("007").as_deref(), Some("007"));
        assert_eq!(literal(i128::MIN).as_deref(), Some("-170141183460469231731687303715884105728"));
        assert_eq!(literal(100_u8).as_deref(), Some("100"));
    }

    #[test]
    fn a_floating_point_number_is_written_as_xsd_has_it() {
        assert_eq!(literal(f64::INFINITY).as_deref(), Some("INF"));
        assert_eq!(literal(f32::NEG_INFINITY).as_deref(), Some("-INF"));
        assert_eq!(literal(f64::NAN).as_deref(), Some("NaN"));
        assert_eq!(literal(0.5).as_deref(), Some("0.5"));
        assert_eq!(literal(0.1_f32).as_deref(), Some("0.1"));
        assert_eq!(literal(-1e21).as_deref(), Some("-1000000000000000000000"));
    }

    #[test]
    fn a_reference_converts_like_what_it_refers_to() {
        let literals = |sizes: &[u32]| sizes.iter().map(literal).collect::<Vec<_>>();
        assert_eq!(literals(&[36, 38]), ["36", "38"].map(|size| Some(String::from(size))));
        let infinity = [f64::INFINITY];
        assert_eq!(infinity.iter().map(literal).collect::<Vec<_>>(), [Some(String::from("INF"))]);
        let one = [Double::new(1.0)];
        assert_eq!(one.iter().map(literal).collect::<Vec<_>>(), [None]);
    }

    #[test]
    fn a_value_stays_a_value() {
        let one = Double::new(1.0);
        for value in [FacetValue::from(one), FacetValue::from(&Value::from(one)), FacetValue::from(Value::from(one))] {
            assert!(matches!(value.0, Given::Value(Value::Double(number)) if number == one));
        }
    }
}
