//! Checks every hand-written lexical space, and those of the durations that
//! `tempora` reads, against a regular expression of its XSD pattern, on inputs
//! built from fragments near its boundaries, and that duration values print as
//! lexical forms denoting themselves.
//!
//! It also checks that every decimal, float and double lexical form converts
//! to a value without panicking, and that the value prints as a lexical form
//! denoting itself.

use regex::Regex;

/// Deterministic xorshift generator, so failures reproduce.
struct Rng(u64);

impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
}

/// Every concatenation of up to `exhaustive` fragments, then `random`
/// concatenations of up to `max` fragments.
fn inputs(fragments: &[&str], exhaustive: usize, random: usize, max: usize) -> Vec<String> {
    let mut result = vec![String::new()];
    let mut layer = vec![String::new()];
    for _ in 0..exhaustive {
        layer = layer.iter().flat_map(|prefix| fragments.iter().map(move |f| format!("{prefix}{f}"))).collect();
        result.extend(layer.iter().cloned());
    }

    let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
    for _ in 0..random {
        let len = 1 + rng.below(max);
        result.push((0..len).map(|_| fragments[rng.below(fragments.len())]).collect());
    }

    result
}

/// Every string made of one candidate per slot.
fn product(slots: &[&[&str]]) -> Vec<String> {
    slots.iter().fold(vec![String::new()], |prefixes, candidates| {
        prefixes
            .iter()
            .flat_map(|prefix| candidates.iter().map(move |c| format!("{prefix}{c}")))
            .collect()
    })
}

/// `count` random single-character edits of `seeds`: deletions, insertions,
/// replacements and swaps, with characters drawn from `alphabet`.
fn mutations(seeds: &[String], alphabet: &str, count: usize) -> Vec<String> {
    let alphabet: Vec<char> = alphabet.chars().collect();
    let mut rng = Rng(0x2545_f491_4f6c_dd1d);
    (0..count)
        .map(|_| {
            let mut chars: Vec<char> = seeds[rng.below(seeds.len())].chars().collect();
            let i = rng.below(chars.len() + 1);
            let c = alphabet[rng.below(alphabet.len())];
            match rng.below(4) {
                0 if i < chars.len() => {
                    chars.remove(i);
                }
                1 if i + 1 < chars.len() => chars.swap(i, i + 1),
                2 if i < chars.len() => chars[i] = c,
                _ => chars.insert(i, c),
            }
            chars.into_iter().collect()
        })
        .collect()
}

/// Structured inputs from `slots`, and mutations of the accepted ones.
fn structured(slots: &[&[&str]], accepts: impl Fn(&str) -> bool, alphabet: &str) -> Vec<String> {
    let mut inputs = product(slots);
    let seeds: Vec<String> = inputs.iter().filter(|s| accepts(s)).cloned().collect();
    inputs.extend(mutations(&seeds, alphabet, 50_000));
    inputs
}

/// Asserts that `accepts` agrees with `pattern` on every input, and that the
/// inputs exercise both sides of it.
fn assert_lexical_space(accepts: impl Fn(&str) -> bool, pattern: &str, inputs: &[String]) {
    let regex = Regex::new(&format!(r"\A(?:{pattern})\z")).unwrap();

    let wrong: Vec<_> = inputs.iter().filter(|s| accepts(s) != regex.is_match(s)).collect();
    assert!(
        wrong.is_empty(),
        "{} of {} inputs disagree with `{pattern}`, e.g. {:?}",
        wrong.len(),
        inputs.len(),
        &wrong[..wrong.len().min(10)]
    );

    let accepted = inputs.iter().filter(|s| accepts(s)).count();
    assert!(
        accepted > 0 && accepted < inputs.len(),
        "inputs for `{pattern}` are all accepted or all rejected"
    );
}

#[test]
fn language() {
    let fragments = ["a", "Z", "q", "0", "9", "-", "é", " ", "abcdefgh", "abcdefg"];
    assert_lexical_space(
        |s| xsd_rs::Language::new(s).is_ok(),
        "[a-zA-Z]{1,8}(-[a-zA-Z0-9]{1,8})*",
        &inputs(&fragments, 4, 50_000, 8),
    );
}

mod calendar {
    use super::{assert_lexical_space, structured};

    /// XSD 1.1 Part 2, `yearFrag`.
    const YEAR: &str = "-?([1-9][0-9]{3,}|0[0-9]{3})";
    const MONTH: &str = "(0[1-9]|1[0-2])";
    const DAY: &str = "(0[1-9]|[12][0-9]|3[01])";
    const TIME: &str = r"(([01][0-9]|2[0-3]):[0-5][0-9]:[0-5][0-9](\.[0-9]+)?|24:00:00(\.0+)?)";
    const TIMEZONE: &str = "([+-]((0[0-9]|1[0-3]):[0-5][0-9]|14:00)|Z)";

    const YEARS: &[&str] = &[
        "2002", "-2002", "0002", "0000", "-0000", "1", "12", "123", "0", "00", "000", "01", "001", "10000", "02002", "-1", "+2002", "20a2", "99999", "-0001",
        "",
    ];
    const FEW_YEARS: &[&str] = &["2002", "-2002", "0000", "1", "012", "10000", "02002", ""];
    const MONTHS: &[&str] = &["01", "09", "10", "12", "00", "13", "1", "001", "1a"];
    const DAYS: &[&str] = &["01", "09", "10", "29", "31", "00", "32", "1", "3"];
    const TIMES: &[&str] = &[
        "13:07:12",
        "00:00:00",
        "23:59:59",
        "24:00:00",
        "24:00:00.0",
        "24:00:00.000",
        "24:00:00.1",
        "24:00:01",
        "25:00:00",
        "12:60:00",
        "12:00:60",
        "12:00:00.",
        "12:00:00.5",
        "12:00:00.123456789012",
        "1:00:00",
        "12:0:00",
        "12:00",
    ];
    const TIMEZONES: &[&str] = &[
        "", "Z", "z", "+01:00", "-05:30", "+13:59", "+14:00", "-14:00", "+14:01", "+15:00", "+1:00", "+01:60", "01:00", "+0100", "-00:00",
    ];
    const ALPHABET: &str = "0123456789-:+.TZz ";

    fn check(accepts: impl Fn(&str) -> bool, pattern: &str, slots: &[&[&str]]) {
        assert_lexical_space(&accepts, pattern, &structured(slots, &accepts, ALPHABET));
    }

    #[test]
    fn date() {
        check(
            |s| xsd_rs::lexical::Date::new(s).is_ok(),
            &format!("{YEAR}-{MONTH}-{DAY}{TIMEZONE}?"),
            &[YEARS, &["-"], MONTHS, &["-"], DAYS, TIMEZONES],
        );
    }

    #[test]
    fn time() {
        check(|s| xsd_rs::lexical::Time::new(s).is_ok(), &format!("{TIME}{TIMEZONE}?"), &[TIMES, TIMEZONES]);
    }

    #[test]
    fn date_time() {
        check(
            |s| xsd_rs::lexical::DateTime::new(s).is_ok(),
            &format!("{YEAR}-{MONTH}-{DAY}T{TIME}{TIMEZONE}?"),
            &[FEW_YEARS, &["-"], MONTHS, &["-"], DAYS, &["T", "t", " "], TIMES, TIMEZONES],
        );
    }

    #[test]
    fn date_time_stamp() {
        check(
            |s| xsd_rs::lexical::DateTimeStamp::new(s).is_ok(),
            &format!("{YEAR}-{MONTH}-{DAY}T{TIME}{TIMEZONE}"),
            &[FEW_YEARS, &["-"], MONTHS, &["-"], DAYS, &["T", "t", " "], TIMES, TIMEZONES],
        );
    }

    #[test]
    fn g_year() {
        check(|s| xsd_rs::lexical::GYear::new(s).is_ok(), &format!("{YEAR}{TIMEZONE}?"), &[YEARS, TIMEZONES]);
    }

    #[test]
    fn g_year_month() {
        check(
            |s| xsd_rs::lexical::GYearMonth::new(s).is_ok(),
            &format!("{YEAR}-{MONTH}{TIMEZONE}?"),
            &[YEARS, &["-"], MONTHS, TIMEZONES],
        );
    }

    #[test]
    fn g_month() {
        check(
            |s| xsd_rs::lexical::GMonth::new(s).is_ok(),
            &format!("--{MONTH}{TIMEZONE}?"),
            &[&["--", "-", "---", ""], MONTHS, TIMEZONES],
        );
    }

    #[test]
    fn g_month_day() {
        check(
            |s| xsd_rs::lexical::GMonthDay::new(s).is_ok(),
            // XSD 1.1, `gMonthDayLexicalRep` with "Day-of-month Representations".
            &format!("--((0[13578]|1[02])-(0[1-9]|[12][0-9]|3[01])|(0[469]|11)-(0[1-9]|[12][0-9]|30)|02-(0[1-9]|[12][0-9])){TIMEZONE}?"),
            &[&["--", "-", "---", ""], MONTHS, &["-", ""], DAYS, TIMEZONES],
        );
    }

    #[test]
    fn g_day() {
        check(
            |s| xsd_rs::lexical::GDay::new(s).is_ok(),
            &format!("---{DAY}{TIMEZONE}?"),
            &[&["---", "--", "----", ""], DAYS, TIMEZONES],
        );
    }
}

mod duration {
    use super::{assert_lexical_space, structured};
    use std::fmt::{Debug, Display};
    use xsd_rs::lexical::LexicalFormOf;

    const SECOND: &str = r"([0-9]+(\.[0-9]*)?|\.[0-9]+)S";

    fn time() -> String {
        format!("T([0-9]+H([0-9]+M)?({SECOND})?|[0-9]+M({SECOND})?|{SECOND})")
    }

    fn day_time() -> String {
        format!("([0-9]+D({time})?|{time})", time = time())
    }

    const YEAR_MONTH: &str = "([0-9]+Y([0-9]+M)?|[0-9]+M)";

    const SIGNS: &[&str] = &["", "-", "+"];
    const DESIGNATORS: &[&str] = &["P", "p", ""];
    const YEARS: &[&str] = &["", "1Y", "12Y", "Y", "0Y"];
    const MONTHS: &[&str] = &["", "2M", "M"];
    const DAYS: &[&str] = &["", "3D", "D", "3.5D"];
    const TIMES: &[&str] = &[
        "", "T", "T1H", "T1H2M", "T1H2M3S", "T2M", "T3S", "T3.S", "T.5S", "T.S", "T3.25S", "TH", "T1H3S", "T1M1H", "T1.5H", "T2M.5S", "t1H",
    ];
    const ALPHABET: &str = "0123456789-+.PYMDTHS ";

    fn check(accepts: impl Fn(&str) -> bool, pattern: &str, slots: &[&[&str]]) {
        assert_lexical_space(&accepts, pattern, &structured(slots, &accepts, ALPHABET));
    }

    #[test]
    fn duration() {
        check(
            |s| xsd_rs::lexical::Duration::new(s).is_ok(),
            &format!("-?P({YEAR_MONTH}({day_time})?|{day_time})", day_time = day_time()),
            &[SIGNS, DESIGNATORS, YEARS, MONTHS, DAYS, TIMES],
        );
    }

    #[test]
    fn day_time_duration() {
        check(
            |s| xsd_rs::lexical::DayTimeDuration::new(s).is_ok(),
            &format!("-?P{day_time}", day_time = day_time()),
            &[SIGNS, DESIGNATORS, &["", "1Y"], &["", "2M"], DAYS, TIMES],
        );
    }

    #[test]
    fn year_month_duration() {
        check(
            |s| xsd_rs::lexical::YearMonthDuration::new(s).is_ok(),
            &format!("-?P{YEAR_MONTH}"),
            &[SIGNS, DESIGNATORS, YEARS, MONTHS, &["", "3D"], &["", "T1H", "T"]],
        );
    }

    const VALUE_YEARS: &[&str] = &["", "0Y", "1Y", "19998Y", "19999Y", "99999999999999999999Y"];
    const VALUE_MONTHS: &[&str] = &["", "0M", "11M", "12M", "25M"];
    const VALUE_DAYS: &[&str] = &["", "0D", "1D", "7304484D", "7304485D", "106751991167301D"];
    const VALUE_TIMES: &[&str] = &[
        "",
        "T0S",
        "T.5S",
        "T3.S",
        "T0.000000001S",
        "T1.1234567891S",
        "T1.1234567890S",
        "T23H59M59.999999999S",
        "T24H60M60S",
        "T9223372036854775807S",
        "T99999999999999999999H",
    ];

    /// Asserts that every value parsed from the inputs prints as a lexical
    /// form that parses back to it, and that parsing never panics.
    fn assert_round_trip<V: Display + PartialEq + Debug, E>(parse: impl Fn(&str) -> Option<Result<V, E>>, slots: &[&[&str]]) {
        let inputs = structured(slots, |s| parse(s).is_some(), ALPHABET);
        let mut values = 0;

        for input in &inputs {
            if let Some(Ok(value)) = parse(input) {
                let printed = value.to_string();
                match parse(&printed) {
                    Some(Ok(reparsed)) => assert_eq!(reparsed, value, "{input} prints as {printed}"),
                    _ => panic!("{input} prints as {printed}, which does not parse back"),
                }
                values += 1;
            }
        }

        assert!(values > 0 && values < inputs.len());
    }

    #[test]
    fn duration_values() {
        assert_round_trip(
            |s| xsd_rs::lexical::Duration::new(s).ok().map(|l| l.try_as_value()),
            &[&["", "-"], &["P"], VALUE_YEARS, VALUE_MONTHS, VALUE_DAYS, VALUE_TIMES],
        );
    }

    #[test]
    fn day_time_duration_values() {
        assert_round_trip(
            |s| xsd_rs::lexical::DayTimeDuration::new(s).ok().map(|l| l.try_as_value()),
            &[&["", "-"], &["P"], VALUE_DAYS, VALUE_TIMES],
        );
    }

    #[test]
    fn year_month_duration_values() {
        assert_round_trip(
            |s| xsd_rs::lexical::YearMonthDuration::new(s).ok().map(|l| l.try_as_value()),
            &[&["", "-"], &["P"], VALUE_YEARS, VALUE_MONTHS],
        );
    }
}

mod numbers {
    use super::{assert_lexical_space, structured};
    use std::panic::{AssertUnwindSafe, catch_unwind};
    use xsd_rs::lexical::{Decimal, Double, Float, Integer, NegativeInteger, NonNegativeInteger, NonPositiveInteger};

    /// XSD 1.1 Part 2, `decimalLexicalRep`.
    const DECIMAL: &str = r"(\+|-)?([0-9]+(\.[0-9]*)?|\.[0-9]+)";

    /// XSD 1.1 Part 2, `floatRep`, which `doubleRep` repeats.
    const FLOAT: &str = r"(\+|-)?([0-9]+(\.[0-9]*)?|\.[0-9]+)([Ee](\+|-)?[0-9]+)?|(\+|-)?INF|NaN";

    const SIGNS: &[&str] = &["", "+", "-", "--", "+-"];
    const MANTISSAS: &[&str] = &[
        "", "0", "7", "42", "007", "1.", "0.", ".5", ".05", "1.5", "12.50", ".", "..5", "1..5", "1.5.", "a", "1a", " 1", "1 ", "INF", "+INF", "-INF", "NaN",
        "+NaN", "-NaN", "inf", "Inf", "INFINITY", "nan", "NAN", "+.", "-.", "-.E6", "1.e5", ".5E-1", "E5", "1E", "1E+",
    ];
    const EXPONENTS: &[&str] = &[
        "",
        "E6",
        "e5",
        "E+5",
        "e-5",
        "E-1",
        "E0",
        "E",
        "e",
        "E+",
        "e-",
        "E5.",
        "E.5",
        "E1.5",
        "EE5",
        "E+-5",
        "E99999999999999999999",
        "e-99999999999999999999",
        "E 5",
        "x",
    ];
    const ALPHABET: &str = "0123456789+-.EeINFaf ";

    fn check(accepts: impl Fn(&str) -> bool, pattern: &str) {
        assert_lexical_space(&accepts, pattern, &structured(&[SIGNS, MANTISSAS, EXPONENTS], &accepts, ALPHABET));
    }

    #[test]
    fn decimal() {
        check(|s| Decimal::new(s).is_ok(), DECIMAL);
    }

    fn check_integer(accepts: impl Fn(&str) -> bool, pattern: &str) {
        const DIGITS: &[&str] = &["", "0", "00", "1", "9", "10", "05", "007", "0a", "5.", "5.0", " 5", "99999999999999999999"];
        assert_lexical_space(&accepts, pattern, &structured(&[SIGNS, DIGITS], &accepts, "0123456789+-. "));
    }

    /// `xsd:negativeInteger` holds the integers below zero, so `-0` is not in
    /// its lexical space.
    #[test]
    fn negative_integer() {
        check_integer(|s| NegativeInteger::new(s).is_ok(), "-0*[1-9][0-9]*");
    }

    /// Zero may have either sign or none, other numbers must have a `-`.
    #[test]
    fn non_positive_integer() {
        check_integer(|s| NonPositiveInteger::new(s).is_ok(), r"-[0-9]+|\+?0+");
    }

    /// Zero may have either sign or none, other numbers a `+` or none.
    #[test]
    fn non_negative_integer() {
        check_integer(|s| NonNegativeInteger::new(s).is_ok(), r"\+?[0-9]+|-0+");
    }

    #[test]
    fn float() {
        check(|s| Float::new(s).is_ok(), FLOAT);
    }

    #[test]
    fn double() {
        check(|s| Double::new(s).is_ok(), FLOAT);
    }

    // Mantissas and exponents near the limits of `f32` and `f64`: the
    // largest finite values, the smallest subnormals and half of them, and
    // exponents too long for any integer type.
    const VALUE_SIGNS: &[&str] = &["", "+", "-"];
    const VALUE_MANTISSAS: &[&str] = &[
        "0",
        "1",
        "1.",
        ".5",
        "1.4",
        "7",
        "2.4",
        "4.9",
        "3.4028235",
        "3.40282357",
        "1.7976931348623157",
        "1.8",
        "123456789012345678901234567890",
        "0.000000000000000000000000000001",
        "INF",
        "NaN",
    ];
    const VALUE_EXPONENTS: &[&str] = &[
        "",
        "E0",
        "e5",
        "E-1",
        "E38",
        "E39",
        "E-45",
        "E-46",
        "E308",
        "E309",
        "E-324",
        "E-325",
        "E99999999999999999999",
        "E-99999999999999999999",
    ];

    /// What a float or double lexical form and its value say about it.
    struct Reading {
        nan: bool,
        infinite: bool,
        finite: bool,
        mantissa: Option<String>,
        exponent: Option<String>,
        bits: u64,
        value_nan: bool,
        value_infinite: bool,
        value_negative: bool,
        printed: String,
    }

    fn read_float(s: &str) -> Option<Reading> {
        let l = Float::new(s).ok()?;
        let v = l.value();
        assert_eq!(v.into_f32().to_bits(), xsd_rs::Float::from(l.to_owned()).into_f32().to_bits(), "{s}");
        assert_eq!(f64::from(l).to_bits(), f64::from(l.to_owned()).to_bits(), "{s}");
        Some(Reading {
            nan: l.is_nan(),
            infinite: l.is_infinite(),
            finite: l.is_finite(),
            mantissa: l.mantissa().map(|m| m.as_str().to_owned()),
            exponent: l.exponent().map(|e| e.as_str().to_owned()),
            bits: v.into_f32().to_bits().into(),
            value_nan: v.is_nan(),
            value_infinite: v.is_infinite(),
            value_negative: v.is_negative(),
            printed: v.to_string(),
        })
    }

    fn read_double(s: &str) -> Option<Reading> {
        let l = Double::new(s).ok()?;
        let v = l.value();
        assert_eq!(v.into_f64().to_bits(), xsd_rs::Double::from(l.to_owned()).into_f64().to_bits(), "{s}");
        Some(Reading {
            nan: l.is_nan(),
            infinite: l.is_infinite(),
            finite: l.is_finite(),
            mantissa: l.mantissa().map(|m| m.as_str().to_owned()),
            exponent: l.exponent().map(|e| e.as_str().to_owned()),
            bits: v.into_f64().to_bits(),
            value_nan: v.is_nan(),
            value_infinite: v.is_infinite(),
            value_negative: v.is_negative(),
            printed: v.to_string(),
        })
    }

    /// Reads `s`, naming it if reading panics.
    fn read_or_name(read: &impl Fn(&str) -> Option<Reading>, s: &str) -> Option<Reading> {
        catch_unwind(AssertUnwindSafe(|| read(s))).unwrap_or_else(|_| panic!("reading {s:?} panics"))
    }

    /// Asserts, for every accepted input, that the lexical form splits into
    /// a decimal mantissa and an integer exponent exactly when it is
    /// numeric, that its special forms agree with its value, that its value
    /// keeps the sign it was written with, and that the value prints as a
    /// canonical lexical form that reads back to the same bits.
    fn assert_values(read: impl Fn(&str) -> Option<Reading>) {
        let inputs = structured(&[VALUE_SIGNS, VALUE_MANTISSAS, VALUE_EXPONENTS], |s| read_or_name(&read, s).is_some(), ALPHABET);
        let mut values = 0;

        for s in &inputs {
            let Some(r) = read_or_name(&read, s) else { continue };
            values += 1;

            assert_eq!(r.finite, !r.nan && !r.infinite, "{s}");
            assert_eq!(r.nan, r.value_nan, "{s}");
            assert!(!r.infinite || r.value_infinite, "{s}");
            if !r.nan {
                assert_eq!(r.value_negative, s.starts_with('-'), "{s}");
            }

            assert_eq!(r.mantissa.is_some(), r.finite, "{s}");
            if let Some(m) = &r.mantissa {
                assert!(Decimal::new(m).is_ok(), "{s} has mantissa {m}");
                match &r.exponent {
                    Some(e) => {
                        assert!(Integer::new(e).is_ok(), "{s} has exponent {e}");
                        assert!(s.len() == m.len() + 1 + e.len() && s.starts_with(m.as_str()) && s.ends_with(e.as_str()), "{s}");
                    }
                    None => assert_eq!(s, m),
                }
            }

            match read_or_name(&read, &r.printed) {
                Some(p) => {
                    assert_eq!(p.bits, r.bits, "{s} prints as {}", r.printed);
                    assert_eq!(p.printed, r.printed, "{s} prints as {}", r.printed);
                }
                None => panic!("{s} prints as {}, which does not parse back", r.printed),
            }
        }

        assert!(values > 0 && values < inputs.len());
    }

    #[test]
    fn float_values() {
        assert_values(read_float);
    }

    #[test]
    fn double_values() {
        assert_values(read_double);
    }

    /// Asserts that every decimal lexical form is also a double lexical form,
    /// converts to a value without panicking, and prints as written, and
    /// that the printed form reads back to the same value.
    #[test]
    fn decimal_values() {
        let accepts = |s: &str| Decimal::new(s).is_ok();
        let inputs = structured(&[VALUE_SIGNS, VALUE_MANTISSAS, VALUE_EXPONENTS], accepts, ALPHABET);
        let mut values = 0;

        for s in inputs.iter().filter(|s| accepts(s)) {
            values += 1;
            let l = Decimal::new(s).unwrap();
            assert!(Double::new(s).is_ok(), "{s}");
            assert!(f64::try_from(l).is_ok(), "{s}");

            let value = catch_unwind(|| l.value()).unwrap_or_else(|_| panic!("reading {s:?} panics"));
            let printed = value.to_string();
            assert_eq!(&printed, s);
            assert_eq!(printed.parse::<xsd_rs::Decimal>().unwrap(), value, "{s}");
        }

        assert!(values > 0 && values < inputs.len());
    }
}

mod names {
    use super::assert_lexical_space;

    /// XML 1.0 (Fifth Edition), `NameStartChar` minus `:`.
    const NC_NAME_START_CHAR: &str = r"A-Za-z_\x{C0}-\x{D6}\x{D8}-\x{F6}\x{F8}-\x{2FF}\x{370}-\x{37D}\x{37F}-\x{1FFF}\x{200C}-\x{200D}\x{2070}-\x{218F}\x{2C00}-\x{2FEF}\x{3001}-\x{D7FF}\x{F900}-\x{FDCF}\x{FDF0}-\x{FFFD}\x{10000}-\x{EFFFF}";

    /// XML 1.0 (Fifth Edition), `NameChar` minus `NameStartChar`.
    const NC_NAME_CHAR: &str = r"\-.0-9\x{B7}\x{300}-\x{36F}\x{203F}-\x{2040}";

    fn nc_name() -> String {
        format!("[{NC_NAME_START_CHAR}][{NC_NAME_START_CHAR}{NC_NAME_CHAR}]*")
    }

    /// Strings of one or two characters, and prefixed ones, over every code
    /// point up to U+3100 and a sample of the rest.
    fn inputs() -> Vec<String> {
        let chars = (0..=0x3100)
            .chain((0x3100..=0x10ffff).step_by(61))
            .chain([0xd7ff, 0xe000, 0xf8ff, 0xf900, 0xfffd, 0xfffe, 0xeffff, 0xf0000]);
        let mut result: Vec<String> = ["", "a", "a:b", ":a", "a:", "a::b", "a:b:c", "_:_", "a b", "-a", ".a", "1a", "a1", "a-b.c_d"]
            .map(String::from)
            .to_vec();
        for c in chars.filter_map(char::from_u32) {
            result.extend([format!("{c}"), format!("a{c}"), format!("p:{c}"), format!("{c}:a")]);
        }
        result
    }

    fn check(accepts: impl Fn(&str) -> bool, pattern: &str) {
        assert_lexical_space(accepts, pattern, &inputs());
    }

    #[test]
    fn name() {
        check(
            |s| xsd_rs::Name::new(s).is_ok(),
            &format!("[:{NC_NAME_START_CHAR}][:{NC_NAME_START_CHAR}{NC_NAME_CHAR}]*"),
        );
    }

    #[test]
    fn nc_name_id_idref() {
        check(|s| xsd_rs::NCName::new(s).is_ok(), &nc_name());
        check(|s| xsd_rs::Id::new(s).is_ok(), &nc_name());
        check(|s| xsd_rs::IdRef::new(s).is_ok(), &nc_name());
    }

    #[test]
    fn nmtoken() {
        check(|s| xsd_rs::NMToken::new(s).is_ok(), &format!("[:{NC_NAME_START_CHAR}{NC_NAME_CHAR}]+"));
    }

    #[test]
    fn q_name() {
        check(
            |s| xsd_rs::lexical::QName::new(s).is_ok(),
            &format!("({nc_name}:)?{nc_name}", nc_name = nc_name()),
        );
    }
}

mod strings {
    use super::{assert_lexical_space, inputs};

    const FRAGMENTS: &[&str] = &["a", "é", " ", "  ", "\t", "\n", "\r", "\u{a0}", "b c"];

    #[test]
    fn normalized_string() {
        assert_lexical_space(|s| xsd_rs::NormalizedStr::new(s).is_ok(), r"[^\t\n\r]*", &inputs(FRAGMENTS, 4, 20_000, 8));
    }

    #[test]
    fn token() {
        assert_lexical_space(
            |s| xsd_rs::Token::new(s).is_ok(),
            r"([^\t\n\r ]+( [^\t\n\r ]+)*)?",
            &inputs(FRAGMENTS, 4, 20_000, 8),
        );
    }
}

mod binary {
    use super::{assert_lexical_space, inputs};
    use xsd_rs::lexical::{Base64Binary, HexBinary};

    #[test]
    fn hex_binary() {
        let inputs = inputs(&["0", "a", "F", "g", "00", " ", "ff", "-"], 5, 20_000, 10);
        assert_lexical_space(|s| HexBinary::new(s).is_ok(), "([0-9a-fA-F]{2})*", &inputs);

        for s in inputs.iter().filter(|s| HexBinary::new(s).is_ok()) {
            assert_eq!(HexBinary::new(s).unwrap().value(), xsd_rs::HexBinaryBuf::decode(s).unwrap(), "{s}");
        }
    }

    #[test]
    fn base64_binary() {
        let inputs = inputs(&["A", "Q", "B", "w", "x", "0", "+", "/", "=", "==", " ", "Zm9v", "-", "é"], 4, 100_000, 12);
        assert_lexical_space(
            |s| Base64Binary::new(s).is_ok(),
            "((([A-Za-z0-9+/] ?){4})*(([A-Za-z0-9+/] ?){3}[A-Za-z0-9+/]|([A-Za-z0-9+/] ?){2}[AEIMQUYcgkosw048] ?=|[A-Za-z0-9+/] ?[AQgw] ?= ?=))?",
            &inputs,
        );

        for s in inputs.iter().filter(|s| Base64Binary::new(s).is_ok()) {
            let expected = xsd_rs::Base64BinaryBuf::decode(s.replace(' ', "")).unwrap();
            assert_eq!(Base64Binary::new(s).unwrap().value(), expected, "{s}");
        }
    }
}
