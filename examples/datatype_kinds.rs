//! How do I choose a column type for each datatype?
//!
//! You need this when a program makes the tables of a database, or maps the datatypes to the types of another system.
//! Match on the primitive datatype, which leaves 19 cases and not 49. Leave out the wildcard, and the compiler tells you
//! if you forgot one.
//!
//! Don't take the name of a datatype for its size. An `xs:integer` has any number of digits, so it doesn't fit a `BIGINT`,
//! and neither does an `xs:unsignedLong`. `xs:long`, `xs:unsignedInt` and what derives from them always fit.

use xsd_rs::{Datatype, Primitive};

/// The column of SQL that holds every value of a datatype.
fn column(datatype: Datatype) -> &'static str {
    let within = |other| datatype == other || datatype.is_derived_from(other);
    if within(Datatype::Long) || within(Datatype::UnsignedInt) {
        return "BIGINT";
    }
    // A list has no primitive datatype, and neither have the two special datatypes at the top.
    let Some(primitive) = datatype.primitive() else { return "TEXT" };
    match primitive {
        Primitive::Boolean => "BOOLEAN",
        Primitive::Decimal => "NUMERIC",
        Primitive::Float | Primitive::Double => "DOUBLE PRECISION",
        Primitive::HexBinary | Primitive::Base64Binary => "BYTEA",
        // A date or a time can have an offset or none, and a column for timestamps loses that.
        Primitive::DateTime
        | Primitive::Date
        | Primitive::Time
        | Primitive::GYearMonth
        | Primitive::GYear
        | Primitive::GMonthDay
        | Primitive::GDay
        | Primitive::GMonth
        | Primitive::Duration
        | Primitive::String
        | Primitive::AnyUri
        | Primitive::QName
        | Primitive::Notation => "TEXT",
    }
}

fn main() {
    for (datatype, expected) in [
        (Datatype::Integer, "NUMERIC"),
        (Datatype::Int, "BIGINT"),
        (Datatype::UnsignedLong, "NUMERIC"),
        (Datatype::UnsignedShort, "BIGINT"),
        (Datatype::Float, "DOUBLE PRECISION"),
        (Datatype::DateTimeStamp, "TEXT"),
        (Datatype::NmTokens, "TEXT"),
    ] {
        assert_eq!(column(datatype), expected);
    }
    for datatype in Datatype::all() {
        println!("{datatype} {}", column(datatype));
    }
}
