//! The memory for a value that is appended to a text, against the documentation of `XsdType::append_to`.

use allocation_counter::measure;
use xsd_rs::{Context, Datatype, Value, name::QName};

/// Literals of the datatypes whose texts are made in different ways, with short values and long ones.
const LITERALS: [(Datatype, &str); 38] = [
    (Datatype::String, "New York"),
    (Datatype::Boolean, "1"),
    (Datatype::Decimal, "-12.50"),
    (Datatype::Decimal, "12345678901234567890.123456789"),
    (Datatype::Decimal, "12345678901234567890123456789012345678901234567890.5"),
    (Datatype::Float, "0.1"),
    (Datatype::Float, "INF"),
    (Datatype::Double, "1234.5"),
    (Datatype::Double, "0.1234567890123456"),
    (Datatype::Double, "1024"),
    (Datatype::Double, "5E-324"),
    (Datatype::Double, "4503599627370497.5"),
    (Datatype::Double, "-0"),
    (Datatype::Double, "NaN"),
    (Datatype::Duration, "-P1Y2M3DT4H5M6.7S"),
    (Datatype::YearMonthDuration, "P0M"),
    (Datatype::DayTimeDuration, "PT36H"),
    (Datatype::DateTime, "2002-10-10T12:00:00.123456789-05:00"),
    (Datatype::DateTimeStamp, "2002-10-10T12:00:00Z"),
    (Datatype::Time, "12:00:00.5"),
    (Datatype::Date, "12002-10-10+14:00"),
    (Datatype::GYearMonth, "2002-10"),
    (Datatype::GYear, "-0044"),
    (Datatype::GMonthDay, "--10-10"),
    (Datatype::GDay, "---10Z"),
    (Datatype::GMonth, "--10"),
    (Datatype::HexBinary, "0fb7"),
    (Datatype::Base64Binary, "A QID"),
    (Datatype::AnyUri, "http://example.org/a b"),
    (Datatype::Token, "New York"),
    (Datatype::NcName, "colour"),
    (Datatype::Entity, "logo"),
    (Datatype::NmTokens, "10-inch 12-inch"),
    (Datatype::Entities, "logo photo"),
    (Datatype::Integer, "-0012"),
    (Datatype::Integer, "123456789012345678901234567890123456789012345678901234567890"),
    (Datatype::Long, "-9223372036854775808"),
    (Datatype::UnsignedByte, "+7"),
];

/// Asserts that something appends a text without an allocation when there is room for it.
fn assert_appends_in_place(what: &str, append: impl Fn(&mut String)) {
    let mut text = String::with_capacity(1_000);
    let info = measure(|| append(&mut text));
    assert_eq!((info.count_total, text.is_empty()), (0, false), "{what} makes {text:?}");
}

#[test]
fn a_value_is_appended_without_an_allocation() {
    let context = Context::new().unparsed_entity("logo").unparsed_entity("photo");
    for (datatype, literal) in LITERALS {
        let typed = datatype.parse_typed_in(literal, &context).unwrap();
        assert_appends_in_place(&format!("a typed {datatype}"), |text| typed.append_to(text));
        assert_appends_in_place(&format!("an {datatype}"), |text| typed.value().append_to(text));
    }
    let name = Value::from(QName::new("http://example.org/", "colour").unwrap());
    assert_appends_in_place("a name", |text| name.append_to(text));
}
