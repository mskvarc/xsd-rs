//! Every operation on a literal, for each built-in datatype.

use crate::{
    literals::{Generator, Spelling, binary, date_time, duration, literals, name, number, text},
    row::Row,
    section::{Column, Section},
};
use xsd_rs::{
    TypedValue,
    XsdType,
    binary::{Base64Binary, HexBinary},
    literal::Lexical,
    name::{Entities, Entity, Id, IdRef, IdRefs, Name, NcName, NmToken, NmTokens, QName},
    numeric::{Decimal, Double, Float, Integer, NegativeInteger, NonNegativeInteger, NonPositiveInteger, PositiveInteger},
    temporal::{Date, DateTime, DateTimeStamp, DayTimeDuration, Duration, GDay, GMonth, GMonthDay, GYear, GYearMonth, Time, YearMonthDuration},
    text::{Language, NormalizedString, Token, XmlString},
    uri::AnyUri,
};

/// The check with a Rust type.
const CHECK: &str = "`Lexical::new`";
/// The value of a Rust type.
const PARSE: &str = "`parse`";
/// The value of a Rust type, and its datatype.
const PARSE_TYPED: &str = "`parse`, `TypedValue::from`";
/// The check with a datatype that is known at run time.
const DYNAMIC_CHECK: &str = "`Datatype::validate`";
/// The value with a datatype that is known at run time.
const DYNAMIC_PARSE: &str = "`Datatype::parse`";
/// The value and its datatype, with a datatype that is known at run time.
const DYNAMIC_PARSE_TYPED: &str = "`Datatype::parse_typed`";
/// The check of literals that are canonical.
const CHECK_CANONICAL: &str = "canonical, `Lexical::new`";
/// The canonical spelling of literals that have it already.
const CANONICALIZE: &str = "canonical, `canonicalize`";

/// The checks of the datatype of `T`.
fn checks<T: XsdType + 'static>(literal: Generator) -> Vec<Row> {
    let name = T::DATATYPE.name();
    let as_sent = move || literals(name, |draw| literal(draw, Spelling::AsSent));
    vec![
        Row::new(CHECK, name, as_sent, |text| Lexical::<T>::new(text)),
        Row::new(DYNAMIC_CHECK, name, as_sent, |text| T::DATATYPE.validate(text)),
    ]
}

/// The readers of the datatype of `T`.
fn readers<T: XsdType + 'static>(literal: Generator) -> Vec<Row> {
    let name = T::DATATYPE.name();
    let as_sent = move || literals(name, |draw| literal(draw, Spelling::AsSent));
    vec![
        Row::new(PARSE, name, as_sent, |text| xsd_rs::parse::<T>(text)),
        Row::new(PARSE_TYPED, name, as_sent, |text| xsd_rs::parse::<T>(text).map(Into::<TypedValue>::into)),
        Row::new(DYNAMIC_PARSE, name, as_sent, |text| T::DATATYPE.parse(text)),
        Row::new(DYNAMIC_PARSE_TYPED, name, as_sent, |text| T::DATATYPE.parse_typed(text)),
    ]
}

/// The canonical spelling in the datatype of `T`, for literals that have it already.
fn canonical<T: XsdType + 'static>(literal: Generator) -> Vec<Row> {
    let name = T::DATATYPE.name();
    let canonical = move || literals(name, |draw| literal(draw, Spelling::Canonical));
    vec![
        Row::new(CHECK_CANONICAL, name, canonical, |text| Lexical::<T>::new(text)),
        Row::new(CANONICALIZE, name, canonical, |text| T::DATATYPE.canonicalize(text)),
    ]
}

/// Every operation on the datatype of `T`.
fn all<T: XsdType + 'static>(literal: Generator) -> Vec<Row> {
    [checks::<T>(literal), readers::<T>(literal), canonical::<T>(literal)]
        .into_iter()
        .flatten()
        .collect()
}

/// The table of one family.
fn family(title: &'static str, rows: impl IntoIterator<Item = Vec<Row>>) -> Section {
    Section {
        title,
        input: "Datatype",
        columns: vec![
            Column::Cost(CHECK),
            Column::Cost(DYNAMIC_CHECK),
            Column::Cost(PARSE),
            Column::Cost(DYNAMIC_PARSE),
            Column::Cost(PARSE_TYPED),
            Column::Cost(DYNAMIC_PARSE_TYPED),
            Column::Cost(CHECK_CANONICAL),
            Column::Cost(CANONICALIZE),
            Column::Ratio(CANONICALIZE, CHECK_CANONICAL),
        ],
        rows: rows.into_iter().flatten().collect(),
    }
}

/// The tables of the families.
///
/// A value of `ENTITY`, `ENTITIES` or `QName` needs a context, so these three are only checked.
pub(crate) fn sections() -> Vec<Section> {
    vec![
        family(
            "Texts, names and addresses",
            [
                all::<XmlString>(text::sentence),
                all::<NormalizedString>(text::sentence),
                all::<Token>(text::sentence),
                all::<Language>(text::language),
                all::<Name>(name::name),
                all::<NcName>(name::name),
                all::<Id>(name::name),
                all::<IdRef>(name::name),
                all::<IdRefs>(name::list),
                checks::<Entity>(name::name),
                canonical::<Entity>(name::name),
                checks::<Entities>(name::list),
                canonical::<Entities>(name::list),
                all::<NmToken>(name::name),
                all::<NmTokens>(name::list),
                all::<AnyUri>(text::uri),
                checks::<QName>(name::qualified),
            ],
        ),
        family(
            "Numbers and `boolean`",
            [
                all::<bool>(number::boolean),
                all::<Decimal>(number::decimal),
                all::<Integer>(number::integer),
                all::<NonPositiveInteger>(number::negative),
                all::<NegativeInteger>(number::negative),
                all::<NonNegativeInteger>(number::positive),
                all::<PositiveInteger>(number::positive),
                all::<i64>(number::signed::<9_223_372_036_854_775_807>),
                all::<i32>(number::signed::<2_147_483_647>),
                all::<i16>(number::signed::<32_767>),
                all::<i8>(number::signed::<127>),
                all::<u64>(number::unsigned::<18_446_744_073_709_551_615>),
                all::<u32>(number::unsigned::<4_294_967_295>),
                all::<u16>(number::unsigned::<65_535>),
                all::<u8>(number::unsigned::<255>),
                all::<Float>(number::floating),
                all::<Double>(number::floating),
            ],
        ),
        family(
            "Dates, times and durations",
            [
                all::<DateTime>(date_time::date_time),
                all::<DateTimeStamp>(date_time::stamp),
                all::<Date>(date_time::date),
                all::<Time>(date_time::time),
                all::<GYearMonth>(date_time::year_month),
                all::<GYear>(date_time::year),
                all::<GMonthDay>(date_time::month_day),
                all::<GDay>(date_time::day_of_month),
                all::<GMonth>(date_time::month),
                all::<Duration>(duration::duration),
                all::<YearMonthDuration>(duration::year_month),
                all::<DayTimeDuration>(duration::day_time),
            ],
        ),
        family("Binary data", [all::<HexBinary>(binary::hex), all::<Base64Binary>(binary::base64)]),
    ]
}
