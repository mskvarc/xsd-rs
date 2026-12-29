#[cfg(feature = "assertions")]
use crate::xpath::error_code::ErrorCode;
use crate::{
    Context,
    Datatype,
    Error,
    Primitive,
    SimpleType,
    TypedValue,
    XsdType,
    error::{
        ErrorKind,
        Limit,
        cause::{Cause, Declaration, Index, Requirement},
    },
    facet::FacetKind,
    literal::Lexical,
    name::{Entities, Entity, IdRefs, NmTokens, Notation, QName},
    numeric::{Double, Integer, NegativeInteger, NonNegativeInteger, NonPositiveInteger, PositiveInteger},
    scan::fault::{Expected, Fault, Field},
    temporal::{Date, DateTime, DayTimeDuration, Duration, GYear, GYearMonth, Time, YearMonthDuration},
    text::{Language, Token},
};
use alloc::{
    format,
    string::{String, ToString},
};
use core::{fmt::Display, mem::size_of, time};

#[test]
fn another_kind_keeps_the_place_and_the_rest() {
    let error = Error::because(ErrorKind::Facet, Datatype::Token, FacetKind::Pattern).in_item(4..7);
    let changed = error.with_kind(ErrorKind::ValueSpace);
    assert_eq!(changed.kind(), ErrorKind::ValueSpace);
    assert_eq!((changed.item_range(), changed.simple_type()), (Some(4..7), &SimpleType::from(Datatype::Token)));
    assert_eq!((changed.facet(), changed.limit()), (Some(FacetKind::Pattern), None));
}

#[test]
fn an_error_names_the_facet_or_the_limit_that_it_was_given() {
    let bound = Error::because(ErrorKind::Facet, Datatype::Byte, FacetKind::MaxInclusive);
    assert_eq!(
        (bound.kind(), bound.facet(), bound.limit()),
        (ErrorKind::Facet, Some(FacetKind::MaxInclusive), None)
    );
    let year = Error::unsupported(Datatype::Date, Limit::Year);
    assert_eq!((year.kind(), year.facet(), year.limit()), (ErrorKind::Unsupported, None, Some(Limit::Year)));
}

#[test]
fn an_error_is_shown_with_the_place_that_it_reports() {
    let error = Error::lexical(
        Datatype::Token,
        Fault {
            position: 2,
            reason: Expected::Word,
        },
    );
    assert!(format!("{error:?}").contains("position: 2"), "{error:?}");
    assert!(!format!("{:?}", Error::new(ErrorKind::Lexical, Datatype::Byte)).contains("position"));
}

#[test]
fn four_kinds_say_that_a_rule_is_broken() {
    let violation = |kind| Error::new(kind, Datatype::Date).is_violation();
    for kind in [ErrorKind::Lexical, ErrorKind::Facet, ErrorKind::ValueSpace, ErrorKind::Undeclared] {
        assert!(violation(kind), "{kind:?}");
    }
    for kind in [
        ErrorKind::Unsupported,
        ErrorKind::NeedsContext,
        ErrorKind::NotationNotEnumerated,
        ErrorKind::NoCanonicalForm,
        ErrorKind::NoSingleValue,
        ErrorKind::NoCounterpart,
    ] {
        assert!(!violation(kind), "{kind:?}");
    }
}

/// The kinds of errors that can hold nothing more, with the text of such an error.
const MESSAGES: [(ErrorKind, &str); 6] = [
    (ErrorKind::Lexical, "not an xs:date, because the datatype has no such literal"),
    (ErrorKind::ValueSpace, "not an xs:date, because the datatype has no such value"),
    (
        ErrorKind::NotationNotEnumerated,
        "no literal of xs:date, because only a restriction with an enumeration has literals",
    ),
    (
        ErrorKind::NoCanonicalForm,
        "no canonical representation under xs:date, because XML Schema defines no canonical representation for the datatype",
    ),
    (
        ErrorKind::NoSingleValue,
        "no single value of xs:date, because the literal stands for several values",
    ),
    (
        ErrorKind::NoCounterpart,
        "no exact counterpart of an xs:date, because the other type cannot hold the value",
    ),
];

#[test]
fn a_kind_that_holds_nothing_more_has_a_message_with_the_datatype_and_a_reason() {
    for (kind, message) in MESSAGES {
        assert_eq!(Error::new(kind, Datatype::Date).to_string(), message);
    }
}

#[test]
fn a_value_whose_canonical_representation_is_refused_has_none() {
    let refused = Error::because(ErrorKind::NoCanonicalForm, Datatype::Byte, FacetKind::Pattern).to_string();
    assert!(refused.starts_with("no canonical representation under xs:byte, because "), "{refused}");
}

#[test]
fn a_clause_never_points_to_the_rest_of_the_message() {
    let bare = MESSAGES.map(|(kind, _)| kind);
    let kinds = [ErrorKind::Facet, ErrorKind::Unsupported, ErrorKind::NeedsContext, ErrorKind::Undeclared]
        .into_iter()
        .chain(bare);
    let facets = FacetKind::all().map(Cause::from);
    let limits = [
        Limit::Year,
        Limit::SecondFraction,
        Limit::DurationMonths,
        Limit::DurationSeconds,
        Limit::Exponent,
        Limit::PatternSize,
        Limit::Nesting,
        Limit::AssertionTestLength,
        Limit::AssertionBudget,
        Limit::AssertionDigits,
        Limit::UnionMembers,
        Limit::EnumeratedValues,
    ];
    let declarations = [
        Declaration::Prefix,
        Declaration::DefaultNamespace,
        Declaration::Notation,
        Declaration::UnparsedEntity,
    ];
    let requirements = [
        Requirement::HourOfDay,
        Requirement::FractionOfSecond,
        Requirement::SameSign,
        Requirement::MonthsAlone,
        Requirement::SecondsAlone,
        Requirement::NotNegative,
        Requirement::WholeNanoseconds,
        Requirement::LengthInRange,
        Requirement::OffsetOfBoth,
        Requirement::OneOffset,
        Requirement::Instant,
        Requirement::WholeNumber,
        Requirement::OtherPrimitive(Primitive::Date),
        Requirement::OneItem,
    ];
    let causes = facets
        .into_iter()
        .chain(limits.map(Cause::from))
        .chain(declarations.map(Cause::from))
        .chain(requirements.map(Cause::from));
    let index = Index::new(0);
    let causes = causes.chain([
        Cause::Facet(FacetKind::Pattern, index),
        Cause::Facet(FacetKind::Assertions, index),
        Cause::OtherMemberType(index),
    ]);
    #[cfg(feature = "assertions")]
    let causes = causes.chain([
        Cause::RaisedError(Some(ErrorCode::TYPE), index),
        Cause::RaisedError(None, index),
        Cause::NoCurrentTime,
    ]);
    let with_cause = causes.flat_map(|cause| kinds.clone().map(move |kind| Error::because(kind, Datatype::Date, cause)));
    for error in with_cause.chain(bare.map(|kind| Error::new(kind, Datatype::Date))) {
        let clause = error.reason().to_string();
        assert!(!clause.split_whitespace().any(|word| word == "it"), "{clause}");
        assert!(!clause.contains("allows none"), "{clause}");
    }
}

#[test]
fn a_facet_refuses_a_literal_a_value_or_a_canonical_representation() {
    let clause = |kind, facet| Error::because(kind, Datatype::Token, facet).reason().to_string();
    for (kind, facet, subject) in [
        (ErrorKind::Facet, FacetKind::Pattern, "the literal"),
        (ErrorKind::Facet, FacetKind::MaxLength, "the value"),
        (ErrorKind::ValueSpace, FacetKind::Pattern, "the value"),
        (ErrorKind::NoCanonicalForm, FacetKind::Pattern, "the canonical representation"),
    ] {
        assert_eq!(clause(kind, facet), format!("the facet {facet} does not allow {subject}"));
    }
    let white_space = "the literal has whitespace that is not normalized";
    assert_eq!(clause(ErrorKind::Facet, FacetKind::WhiteSpace), white_space);
}

#[test]
fn a_message_about_a_missing_offset_says_what_cannot_be_done() {
    let offset = Error::no_counterpart(Datatype::DateTime, Requirement::OffsetOfBoth).to_string();
    assert_eq!(
        offset,
        "no time between two values of xs:dateTime, because only one of them has a time zone offset"
    );
    let instant = Error::no_counterpart(Datatype::DateTime, Requirement::Instant).to_string();
    assert_eq!(
        instant,
        "no exact counterpart of an xs:dateTime, because a value without a time zone offset is no instant"
    );
}

/// The message for a text that is not a literal of `T`.
fn refused<T: XsdType>(literal: &str) -> String {
    Lexical::<T>::new(literal).map_or_else(|error| error.to_string(), |literal| format!("{literal:?} is a literal"))
}

/// The message for a literal of `T` that has no value in the context.
fn message<T: XsdType>(literal: &str, context: &Context<'_>) -> String {
    crate::parse_in::<T>(literal, context).map_or_else(|error| error.to_string(), |value| format!("{literal:?} is {value:?}"))
}

#[test]
fn err_10_a_message_has_the_datatype_the_place_and_the_reason() {
    let refused = |datatype, position, reason| Error::lexical(datatype, Fault { position, reason }).to_string();
    let february = |year| Expected::DayOfMonth { year, month: 2, days: 28 };
    let last_of = |month| Expected::DayOfMonth { year: 2002, month, days: 30 };
    let day = |month, days| Expected::DayOfMonthAlone { month, days };
    let offset = "only a time zone offset, as in `Z` or `+01:00`, can follow";
    let cases = [
        (Datatype::Date, 8, february(2002), "February 2002 has 28 days".into()),
        (Datatype::Date, 7, february(-45), "February of the year -45 has 28 days".into()),
        (Datatype::Date, 7, february(1), "February of the year 1 has 28 days".into()),
        (Datatype::Date, 7, february(999), "February of the year 999 has 28 days".into()),
        (Datatype::Date, 8, february(1000), "February 1000 has 28 days".into()),
        (Datatype::Date, 8, last_of(6), "June 2002 has 30 days".into()),
        (Datatype::Date, 8, last_of(9), "September 2002 has 30 days".into()),
        (Datatype::Date, 8, last_of(11), "November 2002 has 30 days".into()),
        (Datatype::Date, 14, day(2, 28), "February has 28 days in that year".into()),
        (Datatype::GMonthDay, 5, day(2, 29), "February has at most 29 days".into()),
        (Datatype::GMonthDay, 6, day(4, 30), "April has 30 days".into()),
        (Datatype::Date, 10, Expected::OffsetAfter(Field::Day), format!("{offset} the day")),
        (Datatype::GMonth, 4, Expected::OffsetAfter(Field::Month), format!("{offset} the month")),
        (Datatype::GYear, 4, Expected::OffsetAfter(Field::Year), format!("{offset} the year")),
        (
            Datatype::Time,
            8,
            Expected::OffsetAfter(Field::Second),
            format!("{offset} seconds such as `05` or `05.25`"),
        ),
        (Datatype::Time, 0, Expected::Digit, "a digit is expected".into()),
        (Datatype::Time, 2, Expected::Character(b':'), "`:` is expected".into()),
        (Datatype::Boolean, 4, Expected::End, "nothing can follow a complete literal".into()),
    ];
    for (datatype, position, reason, clause) in cases {
        assert_eq!(
            refused(datatype, position, reason),
            format!("not an {datatype} at byte {position}, because {clause}")
        );
    }
    let bound = Error::because(ErrorKind::Facet, Datatype::Byte, FacetKind::MaxInclusive);
    assert_eq!(bound.to_string(), "not an xs:byte, because the largest value is 127");
    let year = Error::unsupported(Datatype::Date, Limit::Year);
    assert_eq!(year.to_string(), "unsupported xs:date, because the year does not fit 32 bits");
}

#[test]
fn a_message_shows_the_form_of_the_datatype_that_refused() {
    let cases = [
        (
            refused::<YearMonthDuration>("P1D"),
            "xs:yearMonthDuration at byte 2, because a duration of years and months is written as in `P1Y2M`",
        ),
        (
            refused::<DayTimeDuration>("P1M"),
            "xs:dayTimeDuration at byte 2, because a duration of days and times is written as in `P3DT4H5M6.7S`",
        ),
        (
            refused::<Duration>("1D"),
            "xs:duration at byte 0, because a duration is written as in `P1Y2M3DT4H5M6.7S`",
        ),
        (
            refused::<DateTime>("2002-10-10T12:00:00+14:30"),
            "xs:dateTime at byte 23, because a time zone offset is at most 14:00 in either direction",
        ),
        (
            refused::<DateTime>("2002-10-10T12:00:00+05:75"),
            "xs:dateTime at byte 23, because a minute is a number from 00 to 59",
        ),
        (
            refused::<GYear>("2002-10-10"),
            "xs:gYear at byte 7, because a time zone offset is written as in `Z` or `+01:00`",
        ),
        (
            refused::<GYearMonth>("2002-10-31"),
            "xs:gYearMonth at byte 8, because a time zone offset is at most 14:00 in either direction",
        ),
        (
            refused::<i32>("1,000"),
            "xs:int at byte 1, because an integer is written with digits alone, after an optional sign",
        ),
        (
            refused::<Double>("nan"),
            "xs:double at byte 0, because a floating-point number is written as in `-1.5E3`, `INF`, `-INF` or `NaN`",
        ),
        (
            refused::<Language>("en_US"),
            "xs:language at byte 2, because a language tag is written as in `en`, `en-US` or `zh-Hant-TW`",
        ),
        (
            refused::<Token>("a  b"),
            "xs:token at byte 2, because a space is allowed only between two words, and only one",
        ),
        (
            refused::<NmTokens>("a  b"),
            "xs:NMTOKENS at byte 2, because a single space separates two items of a list, and no other whitespace does",
        ),
    ];
    for (message, expected) in cases {
        assert_eq!(message, format!("not an {expected}"));
    }
}

/// Asserts that a message gives the bounds of `T`, which are those of the type of Rust.
fn assert_range<T: Copy + Display + XsdType>(least: T, largest: T, below: &str, above: &str) {
    let name = T::DATATYPE;
    let expected = format!("not an {name}, because the number is not an integer from {least} to {largest}");
    assert_eq!((refused::<T>(below), refused::<T>(above)), (expected.clone(), expected));
}

#[test]
fn a_message_about_a_number_out_of_range_gives_the_range() {
    assert_range(i8::MIN, i8::MAX, "-129", "128");
    assert_range(i16::MIN, i16::MAX, "-32769", "32768");
    assert_range(i32::MIN, i32::MAX, "-2147483649", "2147483648");
    assert_range(i64::MIN, i64::MAX, "-9223372036854775809", "9223372036854775808");
    assert_range(u8::MIN, u8::MAX, "-1", "256");
    assert_range(u16::MIN, u16::MAX, "-1", "65536");
    assert_range(u32::MIN, u32::MAX, "-1", "4294967296");
    assert_range(u64::MIN, u64::MAX, "-1", "18446744073709551616");
    let cases = [
        (refused::<NonPositiveInteger>("1"), "xs:nonPositiveInteger", "at most 0"),
        (refused::<NegativeInteger>("0"), "xs:negativeInteger", "at most -1"),
        (refused::<NonNegativeInteger>("-1"), "xs:nonNegativeInteger", "at least 0"),
        (refused::<PositiveInteger>("0"), "xs:positiveInteger", "at least 1"),
    ];
    for (message, name, range) in cases {
        assert_eq!(message, format!("not an {name}, because the number is not an integer of {range}"));
    }
    let value = Error::new(ErrorKind::ValueSpace, Datatype::Byte).to_string();
    assert_eq!(value, "not an xs:byte, because the number is not an integer from -128 to 127");
    let undecided = Error::new(ErrorKind::NoSingleValue, Datatype::Byte).to_string();
    assert_eq!(undecided, "no single value of xs:byte, because the literal stands for several values");
}

#[test]
fn a_message_about_a_value_that_no_literal_has_gives_the_reason() {
    let message = |error: Option<Error>| error.map(|error| error.to_string()).unwrap_or_default();
    let hour = "because an hour is a number from 0 to 23, and 24 is only a way to write midnight";
    assert_eq!(message(Time::new(24, 0, 0).err()), format!("not an xs:time, {hour}"));
    assert_eq!(message(DateTime::new(2002, 10, 10, 24, 0, 0).err()), format!("not an xs:dateTime, {hour}"));
    let late = Time::new(0, 0, 0).and_then(|time| time.with_nanosecond(1_000_000_000));
    assert_eq!(
        message(late.err()),
        "not an xs:time, because the fraction of a second has at most 999,999,999 nanoseconds"
    );
    assert_eq!(
        message(Duration::from_months_and_seconds(1, -1).err()),
        "not an xs:duration, because the months and the seconds of a duration cannot have different signs"
    );
    let duration = Duration::from_months_and_seconds(1, 1);
    assert_eq!(
        message(duration.clone().and_then(YearMonthDuration::try_from).err()),
        "not an xs:yearMonthDuration, because the duration has days or a time, and only years and months are allowed"
    );
    assert_eq!(
        message(duration.and_then(DayTimeDuration::try_from).err()),
        "not an xs:dayTimeDuration, because the duration has years or months, and only days and a time are allowed"
    );
    let (day, time) = (crate::parse::<Date>("2002-10-10Z").unwrap(), crate::parse::<Time>("12:00:00+01:00").unwrap());
    assert_eq!(
        message(day.at(time).err()),
        "not an xs:dateTime, because the date and the time have different time zone offsets"
    );
}

#[test]
fn a_message_about_a_value_of_another_datatype_says_what_is_wrong_with_it() {
    let value = |datatype: Datatype, literal| datatype.parse(literal).unwrap();
    let half = value(Datatype::Decimal, "1.5");
    let fraction = "the number has a fraction, and an integer has none";
    let list = "the value is a list, and only a list of one item is an atomic value";
    for (datatype, given, reason) in [
        (Datatype::Integer, &half, fraction),
        (Datatype::Byte, &half, "the number is not an integer from -128 to 127"),
        (Datatype::NonNegativeInteger, &half, "the number is not an integer of at least 0"),
        (Datatype::Boolean, &half, "the value is an xs:decimal"),
        (Datatype::Token, &half, "the value is an xs:decimal"),
        (Datatype::Byte, &value(Datatype::Token, "1"), "the value is an xs:string"),
        (Datatype::Double, &value(Datatype::Float, "1"), "the value is an xs:float"),
        (Datatype::DateTimeStamp, &value(Datatype::Date, "2002-10-10"), "the value is an xs:date"),
        (Datatype::NcName, &value(Datatype::Token, "a:b"), "a colon is not allowed"),
        (Datatype::NcName, &value(Datatype::NmTokens, "a b"), list),
        (
            Datatype::DateTimeStamp,
            &value(Datatype::DateTime, "2002-10-10T12:00:00"),
            "a time zone offset, as in `Z` or `+01:00`, is expected",
        ),
        (
            Datatype::DayTimeDuration,
            &value(Datatype::Duration, "P1M"),
            "the duration has years or months, and only days and a time are allowed",
        ),
    ] {
        let error = TypedValue::new(datatype, given.clone()).unwrap_err();
        assert_eq!((error.kind(), *error.simple_type() == datatype), (ErrorKind::ValueSpace, true));
        assert_eq!(error.reason().to_string(), reason, "{given} as {datatype}");
    }
    // The conversions into the types of Rust say the same.
    let text = value(Datatype::Token, "1");
    let list = value(Datatype::NmTokens, "a b");
    let conversions = [
        (Integer::try_from(&half).err(), "xs:integer", fraction),
        (Integer::try_from(half).err(), "xs:integer", fraction),
        (u8::try_from(&text).err(), "xs:unsignedByte", "the value is an xs:string"),
        (u8::try_from(text).err(), "xs:unsignedByte", "the value is an xs:string"),
        (
            Token::try_from(&list).err(),
            "xs:token",
            "the value is a list, and only a list of one item is an atomic value",
        ),
        (
            Token::try_from(list).err(),
            "xs:token",
            "the value is a list, and only a list of one item is an atomic value",
        ),
    ];
    for (error, datatype, reason) in conversions {
        assert_eq!(error.map(|error| error.to_string()), Some(format!("not an {datatype}, because {reason}")));
    }
}

#[test]
fn a_message_about_a_length_that_core_does_not_have_gives_the_reason() {
    let cases = [
        ("-PT1S", "the duration is negative, and the other type holds no negative one"),
        (
            "PT0.0000000001S",
            "the seconds have more than nine fraction digits, and the other type holds whole nanoseconds",
        ),
        ("PT18446744073709551616S", "the duration is longer than the other type can hold"),
    ];
    for (literal, reason) in cases {
        let length = crate::parse::<DayTimeDuration>(literal).and_then(time::Duration::try_from);
        let message = length.map_or_else(|error| error.to_string(), |length| format!("{length:?}"));
        assert_eq!(message, format!("no exact counterpart of an xs:dayTimeDuration, because {reason}"), "{literal}");
    }
}

#[test]
fn a_message_about_an_item_of_a_list_has_the_place_of_the_fault_or_of_the_item() {
    let context = Context::new().unparsed_entity("logo");
    assert_eq!(
        message::<IdRefs>("one two:three", &context),
        "not an xs:IDREF at byte 7, because a colon is not allowed"
    );
    assert_eq!(
        message::<NmTokens>("a b1$", &context),
        "not an xs:NMTOKEN at byte 4, because a character that a name can hold is expected"
    );
    assert_eq!(
        message::<Entities>("logo photo", &context),
        "not an xs:ENTITY in the item at byte 5, because the unparsed entity is not declared"
    );
}

#[test]
fn a_message_says_which_declaration_is_missing() {
    let (unknown, nothing) = (Context::partial(), Context::new());
    let undecided = |datatype, name| format!("undecided xs:{datatype}, because no context says whether the {name} is declared");
    assert_eq!(message::<QName>("dc:title", &unknown), undecided("QName", "prefix"));
    assert_eq!(message::<QName>("title", &unknown), undecided("QName", "default namespace"));
    assert_eq!(message::<Entity>("logo", &unknown), undecided("ENTITY", "unparsed entity"));
    for literal in ["dc:title", "xmlns:a"] {
        assert_eq!(
            message::<QName>(literal, &nothing),
            "not an xs:QName, because the prefix is not declared",
            "{literal}"
        );
    }
    let notation = |literal, context: &Context<'_>| Notation::resolve(literal, context).map_or_else(|error| error.to_string(), |_| String::new());
    assert_eq!(notation("gif", &unknown.clone().default_namespace("")), undecided("NOTATION", "notation"));
    assert_eq!(notation("gif", &nothing), "not an xs:NOTATION, because the notation is not declared");
    assert_eq!(notation("p:gif", &nothing), "not an xs:NOTATION, because the prefix is not declared");
}

#[test]
fn a_message_about_a_part_of_a_value_has_no_place() {
    let refused = |namespace, local_part| QName::new(namespace, local_part).unwrap_err();
    let error = refused("http://example.org/", "ex:colour");
    assert_eq!((error.kind(), error.position()), (ErrorKind::ValueSpace, None));
    assert_eq!(error.to_string(), "not an xs:QName, because a colon is not allowed");
    assert_eq!(refused("\0", "a").to_string(), "not an xs:QName, because XML 1.0 does not allow the character");
}

#[test]
fn an_error_has_the_place_that_it_was_given() {
    let fault = |position| Fault {
        position,
        reason: Expected::End,
    };
    for position in [0, 1, 8, isize::MAX.unsigned_abs()] {
        let error = Error::lexical(Datatype::Int, fault(position));
        assert_eq!((error.kind(), error.position()), (ErrorKind::Lexical, Some(position)));
    }
    assert_eq!(Error::new(ErrorKind::Lexical, Datatype::Int).position(), None);
}

#[test]
fn an_error_of_an_item_counts_in_the_list_and_loses_every_place_with_the_literal() {
    let reason = Expected::Integer;
    let at_byte = Error::lexical(Datatype::Int, Fault { position: 1, reason });
    let in_list = at_byte.clone().in_item(3..5);
    assert_eq!((at_byte.position(), at_byte.item_range()), (Some(1), None));
    assert_eq!((in_list.position(), in_list.item_range()), (Some(4), Some(3..5)));
    let without = Error::because(ErrorKind::Lexical, Datatype::Int, reason);
    let in_list_without = without.clone().in_item(3..5);
    assert_eq!((in_list_without.position(), in_list_without.item_range()), (None, Some(3..5)));
    for error in [at_byte, in_list, in_list_without] {
        assert_eq!(error.reason().to_string(), without.reason().to_string());
        assert_eq!(error.without_place(), without);
    }
}

#[test]
fn the_number_of_an_assertion_has_two_bytes() {
    let error = |index: Option<usize>| {
        let cause = Cause::Facet(FacetKind::Assertions, Index::new(index));
        Error::because(ErrorKind::Facet, Datatype::Integer, cause)
    };
    for index in [None, Some(0), Some(1), Some(65_534)] {
        assert_eq!(error(index).facet_index(), index);
        assert_eq!(error(index).in_item(4..7).facet_index(), index);
    }
    assert_eq!((error(Some(65_535)).facet_index(), error(Some(usize::MAX)).facet_index()), (None, None));
    assert_eq!(error(Some(65_535)).facet(), Some(FacetKind::Assertions));
}

#[test]
fn an_error_under_the_name_of_another_datatype_loses_the_number() {
    let (integer, list) = (SimpleType::from(Datatype::Integer), SimpleType::from(Datatype::NmTokens));
    let index = Index::new(3);
    let causes = [
        Cause::Facet(FacetKind::Pattern, index),
        Cause::Facet(FacetKind::Assertions, index),
        Cause::OtherMemberType(index),
    ];
    #[cfg(feature = "assertions")]
    let causes = causes.into_iter().chain([Cause::RaisedError(Some(ErrorCode::TYPE), index)]);
    for cause in causes {
        let error = Error::because(ErrorKind::Facet, Datatype::Integer, cause);
        for error in [error.clone(), error.in_item(4..7)] {
            assert_eq!(error.facet_index(), Some(3));
            assert_eq!(error.clone().named(&integer), error);
            let named = error.clone().named(&list);
            assert_eq!(
                (named.facet_index(), named.facet(), named.item_range()),
                (None, error.facet(), error.item_range())
            );
        }
    }
}

#[test]
fn an_error_is_small() {
    assert!(size_of::<Error>() <= 40, "{} bytes", size_of::<Error>());
}
