//! The casts (XPath 2.0 section 3.10, and XQuery 1.0 and XPath 2.0 Functions and Operators sections 5 and 17).

use crate::{
    Datatype,
    Value,
    definition::Limits,
    name::{Notation, QName},
    xpath::tests::{assert_results, result, result_with, values_of},
};
use std::{format, string::String, vec::Vec};

/// The table of section 17.1 as the standard prints it, with a row for each source type and a column for each target type.
const TABLE: &str = include_str!("casting-table.txt");

/// The types of the table by their codes, each with a literal and with values. For the string types the literals are used as
/// values.
const TYPES: [(&str, &str, &str, &[&str]); 23] = [
    ("uA", "xs:untypedAtomic", "a", &[]),
    ("str", "xs:string", "a", &[]),
    ("flt", "xs:float", "1.5", &["-0", "7", "0.1", "3.4028235E38", "1E-45", "INF", "-INF", "NaN"]),
    (
        "dbl",
        "xs:double",
        "1.5",
        &["-0", "7", "0.1", "1.7976931348623157E308", "5E-324", "INF", "-INF", "NaN"],
    ),
    ("dec", "xs:decimal", "1.50", &["0", "-0.5", "7", "340282366920938463463374607431768211456.5"]),
    ("int", "xs:integer", "+7", &["0", "-1", "340282366920938463463374607431768211456"]),
    ("dur", "xs:duration", "P1M2D", &["P0M", "-P1Y", "PT0.5S"]),
    ("yMD", "xs:yearMonthDuration", "P1Y2M", &["P0M", "-P1M"]),
    ("dTD", "xs:dayTimeDuration", "PT1.5S", &["PT0S", "-P1D"]),
    (
        "dT",
        "xs:dateTime",
        "2000-02-29T24:00:00Z",
        &["-0001-01-01T00:00:00.5", "12000-12-31T23:59:59-14:00"],
    ),
    ("tim", "xs:time", "12:00:00Z", &["24:00:00", "23:59:59.999999999+14:00"]),
    ("dat", "xs:date", "2000-02-29", &["-0001-01-01Z", "12000-12-31+14:00"]),
    ("gYM", "xs:gYearMonth", "2000-02", &["-0001-01Z"]),
    ("gYr", "xs:gYear", "2000", &["-0001Z"]),
    ("gMD", "xs:gMonthDay", "--02-29", &["--12-31Z"]),
    ("gDay", "xs:gDay", "---31", &["---01Z"]),
    ("gMon", "xs:gMonth", "--02", &["--12Z"]),
    ("bool", "xs:boolean", "true", &["0"]),
    ("b64", "xs:base64Binary", "AAEC", &[""]),
    ("hxB", "xs:hexBinary", "0a", &[""]),
    ("aURI", "xs:anyURI", "http://example.org/", &["a b"]),
    ("QN", "xs:QName", "ex:a", &["a"]),
    ("NOT", "xs:NOTATION", "a", &[]),
];

/// The expressions whose values are cast to a target type. For a string type these are a literal of the target and a text
/// that is not a literal of any type.
fn sources(code: &str, target_literal: &str) -> Vec<String> {
    let (_, name, literal, others) = TYPES.into_iter().find(|(known, ..)| *known == code).unwrap();
    match code {
        "uA" => [target_literal, "?"].map(|literal| format!("xs:untypedAtomic('{literal}')")).to_vec(),
        "str" => [target_literal, "?"].map(|literal| format!("'{literal}'")).to_vec(),
        "NOT" => [String::from("$value")].to_vec(),
        _other => [literal].iter().chain(others).map(|literal| format!("{name}('{literal}')")).collect(),
    }
}

#[test]
fn xp_28_each_cell_of_the_printed_table_holds() {
    let notation = [Value::from(Notation::assume_declared(QName::new("", "a").unwrap()))];
    let notation_type = Datatype::Notation.into();
    let evaluated = |expression: &str| result_with(expression, values_of(&notation, &notation_type), &Limits::new());
    let mut lines = TABLE.lines().map(|line| line.split_whitespace().collect::<Vec<_>>());
    let columns = lines.next().unwrap().split_off(1);
    assert_eq!(columns, TYPES.map(|(code, ..)| code));
    let mut cells = 0;
    for mut row in lines {
        let letters = row.split_off(1);
        for (letter, column) in letters.iter().zip(&columns) {
            let (_, target, literal, _) = TYPES.into_iter().find(|(known, ..)| known == column).unwrap();
            let results = sources(row[0], literal)
                .iter()
                .map(|source| evaluated(&format!("({source} cast as {target}) instance of {target}")))
                .collect::<Vec<_>>();
            let cell = format!("{} to {target}, {letter}: {results:?}", row[0]);
            cells += 1;
            if target == "xs:NOTATION" {
                assert!(results.iter().all(|result| result.starts_with("XPST0080")), "{cell}");
            } else if *letter == "N" {
                assert!(results.iter().all(|result| result == "XPTY0004"), "{cell}");
            } else if *letter == "Y" || target == "xs:anyURI" {
                // In XSD 1.1 every text of XML characters is an `xs:anyURI`, so this cast from a string never fails.
                assert!(results.iter().all(|result| result == "(true)"), "{cell}");
            } else {
                assert_eq!(*letter, "M", "{cell}");
                let code = if ["uA", "str"].contains(&row[0]) { "FORG0001" } else { "FOCA0002" };
                assert_eq!(results[0], "(true)", "{cell}");
                assert_eq!(results.last().unwrap(), code, "{cell}");
                assert!(results.iter().all(|result| result == "(true)" || result == code), "{cell}");
            }
        }
    }
    assert_eq!(cells, 23 * 23);
}

#[test]
fn xp_27_a_constructor_function_is_a_cast_that_keeps_the_empty_sequence() {
    let of_types = Datatype::all()
        .into_iter()
        .filter(|datatype| datatype.primitive().is_some() && *datatype != Datatype::Notation);
    let types = of_types
        .map(|datatype| format!("{datatype}"))
        .chain([String::from("xs:untypedAtomic")])
        .collect::<Vec<_>>();
    // These are the 19 primitive datatypes without `NOTATION`, the 25 other atomic datatypes, and `xs:untypedAtomic`.
    assert_eq!(types.len(), 18 + 25 + 1);
    for name in types {
        assert_eq!(result(&format!("{name}(())")), "()", "{name}");
        assert_eq!(result(&format!("() cast as {name}")), "XPTY0004", "{name}");
        assert_eq!(result(&format!("{name}((1, 2))")), "XPTY0004", "{name}");
        for source in [
            "7",
            "true()",
            "'P1Y'",
            "'a'",
            "xs:date('2000-01-01Z')",
            "xs:untypedAtomic('2000-01-01T00:00:00Z')",
        ] {
            let (called, cast) = (result(&format!("{name}({source})")), result(&format!("{source} cast as {name}?")));
            assert_eq!(called, cast, "{name}({source})");
        }
    }
    assert_results(&[
        ("xs:unsignedInt('13')", "(xs:unsignedInt(13))"),
        ("xs:unsignedInt('12') instance of xs:nonNegativeInteger", "(true)"),
        ("xs:float('INF')", "(xs:float(INF))"),
        ("xs:date('2003-01-01') eq ('2003-01-01' cast as xs:date?)", "(true)"),
    ]);
}

#[test]
fn xp_29_a_string_is_read_as_a_literal_after_its_whitespace_is_processed() {
    assert_results(&[
        ("xs:decimal(' +01.50\n')", "(xs:decimal(1.5))"),
        ("xs:untypedAtomic('\t13 ') cast as xs:integer", "(13)"),
        ("xs:decimal('1 3')", "FORG0001"),
        ("xs:decimal('')", "FORG0001"),
        ("xs:normalizedString(' a\tb ')", "(xs:normalizedString( a b ))"),
        ("xs:token(' a\t b ')", "(xs:token(a b))"),
        // A value of a type derived from `xs:string` is a string too.
        ("xs:token(xs:normalizedString(' a  b '))", "(xs:token(a b))"),
        ("xs:NCName(xs:token('a b'))", "FORG0001"),
        ("xs:string(' a ')", "(\" a \")"),
        // Literals that XSD 1.1 allows and XSD 1.0 does not.
        ("xs:double('+INF')", "(xs:double(INF))"),
        ("xs:gYear('0000')", "(xs:gYear(0000))"),
        ("xs:dateTimeStamp('2000-01-01T00:00:00')", "FORG0001"),
        ("xs:float('1e400')", "(xs:float(INF))"),
        ("xs:ENTITY('a')", "(xs:ENTITY(a))"),
        ("xs:ENTITY('1')", "FORG0001"),
        // A valid literal that exceeds a limit of the crate.
        ("xs:date('2147483648-01-01')", "Year"),
        ("xs:date('2147483648-01-01') instance of xs:date", "Year"),
        ("'2147483648-01-01' castable as xs:date", "Year"),
        ("'2147483648-01-32' castable as xs:date", "(false)"),
        ("xs:yearMonthDuration('P18446744073709551616M')", "DurationMonths"),
        ("xs:dayTimeDuration('PT340282366920938463463374607431768211456S')", "DurationSeconds"),
        ("xs:time('12:00:00.0000000001')", "SecondFraction"),
    ]);
}

#[test]
fn xp_29_a_value_of_one_string_type_is_read_as_a_literal_of_another_one() {
    assert_results(&[
        ("xs:token(xs:normalizedString(' a  b '))", "(xs:token(a b))"),
        ("xs:normalizedString(xs:untypedAtomic(' a\tb '))", "(xs:normalizedString( a b ))"),
        ("xs:NCName(xs:normalizedString(' a '))", "(xs:NCName(a))"),
        (
            "xs:NMTOKEN(xs:language(' en ')), xs:language(xs:NMTOKEN(' en '))",
            "(xs:NMTOKEN(en), xs:language(en))",
        ),
        // A cast to a type that the source is derived from leaves the characters as they are.
        ("xs:string(xs:normalizedString(' a  b '))", "(\" a  b \")"),
    ]);
}

#[test]
fn xp_30_a_number_is_written_as_xpath_requires_and_not_in_its_canonical_form() {
    assert_results(&[
        ("string(1e0)", "(\"1\")"),
        ("string(1e100)", "(\"1.0E100\")"),
        ("string(1.5e0)", "(\"1.5\")"),
        ("string(999999.5e0)", "(\"999999.5\")"),
        ("string(1000000e0)", "(\"1.0E6\")"),
        ("string(0.000001e0)", "(\"0.000001\")"),
        ("string(0.0000009e0)", "(\"9.0E-7\")"),
        ("string(-0e0)", "(\"-0\")"),
        ("string(0e0)", "(\"0\")"),
        ("string(xs:float('0.1'))", "(\"0.1\")"),
        ("string(xs:float('1.26743223E15'))", "(\"1.2674322E15\")"),
        ("string(xs:double('INF'))", "(\"INF\")"),
        ("string(xs:float('-INF'))", "(\"-INF\")"),
        ("string(xs:double('NaN'))", "(\"NaN\")"),
        // The digits are those of the canonical mapping. 2^89 is one of 48 powers of two for which it writes one digit more
        // than necessary.
        ("string(6.189700196426902e26)", "(\"6.1897001964269014E26\")"),
        // As an `xs:decimal` the number has all of its digits.
        ("string(0.1e0)", "(\"0.1\")"),
        ("string(xs:decimal(0.1e0))", "(\"0.1000000000000000055511151231257827021181583404541015625\")"),
        ("string(1.0)", "(\"1\")"),
        ("string(-01.50)", "(\"-1.5\")"),
        ("string(1000000)", "(\"1000000\")"),
        ("string(true())", "(\"true\")"),
        ("string(xs:duration('P0M'))", "(\"PT0S\")"),
        ("string(xs:yearMonthDuration('P0Y'))", "(\"P0M\")"),
        ("string(xs:dayTimeDuration('P0D'))", "(\"PT0S\")"),
        ("string(xs:duration('-P1Y15M0DT25H0.50S'))", "(\"-P2Y3M1DT1H0.5S\")"),
        ("string(xs:dateTime('1999-12-31T24:00:00.0-00:00'))", "(\"2000-01-01T00:00:00Z\")"),
        ("string(xs:time('24:00:00'))", "(\"00:00:00\")"),
        ("string(xs:date('0012-01-01+14:00'))", "(\"0012-01-01+14:00\")"),
        ("string(xs:hexBinary('0a'))", "(\"0A\")"),
        ("string(xs:base64Binary('A A A A'))", "(\"AAAA\")"),
        ("string(xs:anyURI('a b'))", "(\"a b\")"),
        ("xs:untypedAtomic(1e100)", "(xs:untypedAtomic(1.0E100))"),
    ]);
}

#[test]
fn xp_28_a_number_keeps_its_value_or_loses_its_fraction() {
    assert_results(&[
        // Section 17.1.3.4.
        ("xs:integer(3.1456)", "(3)"),
        ("xs:integer(-17.89)", "(-17)"),
        ("xs:integer(3.124E1)", "(31)"),
        ("xs:integer(-0.9e0)", "(0)"),
        ("xs:integer(1e23)", "(99999999999999991611392)"),
        ("xs:integer(xs:float('1e10'))", "(10000000000)"),
        (
            "xs:integer(99999999999999999999999999999999999999999.9)",
            "(99999999999999999999999999999999999999999)",
        ),
        ("xs:integer(true())", "(1)"),
        // The decimal number closest to a binary number is the binary number itself.
        ("xs:decimal(0.1e0)", "(xs:decimal(0.1000000000000000055511151231257827021181583404541015625))"),
        ("xs:decimal(xs:float('0.1'))", "(xs:decimal(0.100000001490116119384765625))"),
        ("xs:decimal(-1.5e0)", "(xs:decimal(-1.5))"),
        ("xs:decimal(1e3)", "(xs:decimal(1000))"),
        ("xs:decimal(-0e0)", "(xs:decimal(0))"),
        ("xs:decimal(false())", "(xs:decimal(0))"),
        ("xs:decimal(7) instance of xs:integer", "(false)"),
        ("xs:double(18014398509481985)", "(xs:double(1.8014398509481984E16))"),
        ("xs:double(true())", "(xs:double(1))"),
        ("xs:double(xs:float('0.1'))", "(xs:double(0.10000000149011612))"),
        ("xs:float(0.1)", "(xs:float(0.1))"),
        ("xs:float(false())", "(xs:float(0))"),
        (
            "for $x in (0, 0.0, -0e0, xs:float('NaN'), 0.1, -1, xs:double('INF')) return xs:boolean($x)",
            "(false, false, false, false, true, true, true)",
        ),
        ("xs:boolean(100000000000000000000000000000000000000000.1)", "(true)"),
    ]);
}

#[test]
fn cost_4_an_exact_number_has_every_digit_of_the_smallest_and_of_the_largest_double() {
    // 2^-1074 is 5^1074 / 10^1074, so it has the 751 digits of 5^1074. The largest double has 309 digits.
    let digits = |expression: &str| result(expression).bytes().filter(u8::is_ascii_digit).count();
    assert_eq!(digits("xs:decimal(5e-324)"), 1075);
    assert_eq!(digits("xs:decimal(1.7976931348623157e308)"), 309);
    assert_eq!(result("xs:double(xs:decimal(5e-324)) eq 5e-324"), "(true)");
    assert_eq!(result("xs:double(xs:decimal(1.7976931348623157e308)) eq 1.7976931348623157e308"), "(true)");
}

#[test]
fn xp_28_a_double_loses_the_bits_that_do_not_fit_a_float() {
    assert_results(&[
        ("xs:float(1.5e0)", "(xs:float(1.5))"),
        // The nearest `xs:float` is 0.1, but the section truncates the mantissa instead of rounding it.
        ("xs:float(0.1e0)", "(xs:float(0.099999994))"),
        ("xs:float(-0.1e0)", "(xs:float(-0.099999994))"),
        // 0.7 is closer to the smaller one of its two neighbours.
        ("xs:float(0.7e0)", "(xs:float(0.7))"),
        ("xs:float(16777217e0)", "(xs:float(1.6777216E7))"),
        ("xs:float(16777219e0)", "(xs:float(1.6777218E7))"),
        ("xs:float(3.4028235677973366e38)", "(xs:float(3.4028235E38))"),
        ("xs:float(3.402823669209385e38)", "(xs:float(INF))"),
        ("xs:float(-1e300)", "(xs:float(-INF))"),
        // 2^-126, the smallest normal number, and 2^-149, the smallest one.
        ("xs:float(1.1754943508222875e-38)", "(xs:float(1.1754944E-38))"),
        ("xs:float(1.401298464324817e-45)", "(xs:float(1.0E-45))"),
        // 2^-127 is the largest power of two that is a subnormal number.
        ("xs:float(5.877471754111438e-39) eq xs:float('5.877471754111438e-39')", "(true)"),
        ("xs:float(7.006492321624085e-46)", "(xs:float(0))"),
        // 2^-140 needs a single bit of the mantissa, so no bit is lost.
        ("xs:float(7.174648137343064e-43)", "(xs:float(7.17E-43))"),
        // This number needs 24 bits, and the last one is worth less than 2^-149.
        ("xs:float(1e-40)", "(xs:float(0))"),
        ("xs:float(-1e-40)", "(xs:float(-0))"),
        ("xs:float('1e-40') gt 0", "(true)"),
        ("xs:float(-0e0)", "(xs:float(-0))"),
        ("xs:float(xs:double('NaN'))", "(xs:float(NaN))"),
        ("xs:float(xs:double('-INF'))", "(xs:float(-INF))"),
    ]);
}

#[test]
fn xp_28_a_date_or_a_time_keeps_its_local_fields_and_its_offset() {
    let moment = "xs:dateTime('-0044-03-15T10:20:30.5+01:00')";
    for (target, expected) in [
        ("xs:time", "10:20:30.5+01:00"),
        ("xs:date", "-0044-03-15+01:00"),
        ("xs:gYearMonth", "-0044-03+01:00"),
        ("xs:gYear", "-0044+01:00"),
        ("xs:gMonthDay", "--03-15+01:00"),
        ("xs:gDay", "---15+01:00"),
        ("xs:gMonth", "--03+01:00"),
    ] {
        assert_eq!(result(&format!("{target}({moment})")), format!("({target}({expected}))"));
        if target != "xs:time" {
            assert_eq!(result(&format!("{target}(xs:date({moment}))")), format!("({target}({expected}))"));
        }
    }
    assert_results(&[
        ("xs:dateTime(xs:date('2000-02-29'))", "(xs:dateTime(2000-02-29T00:00:00))"),
        ("xs:dateTime(xs:date('2000-02-29-14:00'))", "(xs:dateTime(2000-02-29T00:00:00-14:00))"),
        ("xs:gMonthDay(xs:date('2000-02-29'))", "(xs:gMonthDay(--02-29))"),
        // Section 17.1.4.
        ("xs:yearMonthDuration(xs:duration('-P1Y2M3DT4H'))", "(xs:yearMonthDuration(-P1Y2M))"),
        ("xs:dayTimeDuration(xs:duration('-P1Y2M3DT4H'))", "(xs:dayTimeDuration(-P3DT4H))"),
        ("xs:dayTimeDuration(xs:yearMonthDuration('P1Y'))", "(xs:dayTimeDuration(PT0S))"),
        ("xs:yearMonthDuration(xs:dayTimeDuration('P400D'))", "(xs:yearMonthDuration(P0M))"),
        ("xs:duration(xs:yearMonthDuration('P0M'))", "(xs:duration(PT0S))"),
        // Section 17.1.7.
        ("xs:hexBinary(xs:base64Binary('AAEC'))", "(xs:hexBinary(000102))"),
        ("xs:base64Binary(xs:hexBinary('000102'))", "(xs:base64Binary(AAEC))"),
    ]);
}

#[test]
fn xp_31_a_derived_type_checks_its_facets_after_the_cast_to_its_primitive_type() {
    assert_results(&[
        // Casts within one branch of the type hierarchy, sections 17.3 and 17.4.
        ("xs:unsignedShort(xs:byte('127'))", "(xs:unsignedShort(127))"),
        ("xs:unsignedShort(xs:byte('-1'))", "FORG0001"),
        ("xs:byte(xs:unsignedShort('128'))", "FORG0001"),
        ("xs:byte(xs:unsignedShort('127')) instance of xs:short", "(true)"),
        ("xs:integer(xs:byte('7')) instance of xs:byte", "(false)"),
        ("xs:positiveInteger(0)", "FORG0001"),
        (
            "xs:negativeInteger(-340282366920938463463374607431768211456)",
            "(xs:negativeInteger(-340282366920938463463374607431768211456))",
        ),
        (
            "xs:dateTimeStamp(xs:dateTime('2000-01-01T00:00:00Z'))",
            "(xs:dateTimeStamp(2000-01-01T00:00:00Z))",
        ),
        ("xs:dateTimeStamp(xs:dateTime('2000-01-01T00:00:00'))", "FORG0001"),
        ("xs:dateTime(xs:dateTimeStamp('2000-01-01T00:00:00Z')) instance of xs:dateTimeStamp", "(false)"),
        ("xs:ID(xs:NCName('a'))", "(xs:ID(a))"),
        ("xs:ENTITY(xs:NCName('a'))", "(xs:ENTITY(a))"),
        // Casts to another branch, section 17.5. A cast to an integer drops the fraction.
        ("xs:byte(3.7)", "(xs:byte(3))"),
        ("xs:byte(-3.7e0)", "(xs:byte(-3))"),
        ("xs:byte(128.5)", "FORG0001"),
        ("xs:unsignedByte(xs:float('NaN'))", "FOCA0002"),
        ("xs:unsignedByte(true())", "(xs:unsignedByte(1))"),
        ("xs:dateTimeStamp(xs:date('2000-01-01Z'))", "(xs:dateTimeStamp(2000-01-01T00:00:00Z))"),
        ("xs:dateTimeStamp(xs:date('2000-01-01'))", "FORG0001"),
        ("xs:token(7)", "(xs:token(7))"),
        ("xs:language(7)", "FORG0001"),
        ("xs:language(true())", "(xs:language(true))"),
        ("xs:NCName(xs:QName('a'))", "(xs:NCName(a))"),
        ("xs:NCName(xs:QName('ex:a'))", "FORG0001"),
        ("xs:Name(xs:QName('ex:a'))", "(xs:Name(ex:a))"),
        ("xs:token(xs:anyURI('a b'))", "(xs:token(a b))"),
        ("xs:byte(xs:date('2000-01-01'))", "XPTY0004"),
    ]);
}
