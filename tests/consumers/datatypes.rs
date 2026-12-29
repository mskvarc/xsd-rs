//! Datatypes sorted into kinds.

use crate::Outcome;
use xsd_rs::{Datatype, Primitive, facet::Variety};

/// How a program treats the values of a datatype.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    /// A number.
    Number,
    /// True or false.
    Boolean,
    /// A date, a time or a duration.
    Time,
    /// Octets.
    Binary,
    /// Everything else.
    Text,
}

/// The kind of the values of a datatype. A new datatype would not compile here, and there will be none.
fn kind(datatype: Datatype) -> Kind {
    let Some(primitive) = datatype.primitive() else { return Kind::Text };
    match primitive {
        Primitive::Decimal | Primitive::Float | Primitive::Double => Kind::Number,
        Primitive::Boolean => Kind::Boolean,
        Primitive::Duration
        | Primitive::DateTime
        | Primitive::Time
        | Primitive::Date
        | Primitive::GYearMonth
        | Primitive::GYear
        | Primitive::GMonthDay
        | Primitive::GDay
        | Primitive::GMonth => Kind::Time,
        Primitive::HexBinary | Primitive::Base64Binary => Kind::Binary,
        Primitive::String | Primitive::AnyUri | Primitive::QName | Primitive::Notation => Kind::Text,
    }
}

/// Every IRI of a datatype leads to a kind, without a wildcard.
pub(crate) fn every_datatype_has_a_kind() -> Outcome {
    let kind_of = |iri: &str| Datatype::from_iri(iri).map(kind).ok_or("no such datatype");
    assert_eq!(kind_of("http://www.w3.org/2001/XMLSchema#unsignedByte")?, Kind::Number);
    assert_eq!(kind_of("http://www.w3.org/2001/XMLSchema#boolean")?, Kind::Boolean);
    assert_eq!(kind_of("http://www.w3.org/2001/XMLSchema#dateTimeStamp")?, Kind::Time);
    assert_eq!(kind_of("http://www.w3.org/2001/XMLSchema#hexBinary")?, Kind::Binary);
    assert_eq!(kind_of("http://www.w3.org/2001/XMLSchema#NMTOKENS")?, Kind::Text);
    assert!(kind_of("http://example.org/colour").is_err());

    let count = |wanted: Kind| Datatype::all().into_iter().filter(|datatype| kind(*datatype) == wanted).count();
    assert_eq!([Kind::Number, Kind::Boolean, Kind::Time, Kind::Binary].map(count), [16, 1, 12, 2]);
    assert_eq!(Datatype::NmTokens.variety(), Some(Variety::List));
    Ok(())
}
