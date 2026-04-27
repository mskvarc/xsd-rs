use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use xsd_rs::{
    Datatype,
    XSD_DATE,
    XSD_DATE_TIME,
    XSD_DECIMAL,
    XSD_DOUBLE,
    XSD_DURATION,
    XSD_INTEGER,
    lexical::{Date, DateTime, Decimal, Double, Duration, Float, Integer, LexicalFormOf, Time},
};

const DECIMALS: &[&str] = &[
    "0",
    "3.14",
    "-12345.6789",
    "+0.0001",
    "3.141592653589793238462643383279502884",
    "-9999999999999999999999.99999999",
];

const INTEGERS: &[&str] = &["0", "42", "-1", "9223372036854775807", "-9223372036854775808", "123456789012345678901234567890"];

const DOUBLES: &[&str] = &["0.0", "1.5e10", "-3.14e-7", "INF", "-INF", "NaN", "1.7976931348623157E308"];

const DATES: &[&str] = &["2026-04-27", "1999-12-31", "2026-04-27Z", "2026-04-27+02:00", "-0044-03-15"];

const DATE_TIMES: &[&str] = &[
    "2026-04-27T12:34:56",
    "2026-04-27T12:34:56Z",
    "2026-04-27T12:34:56.789+02:00",
    "1999-12-31T23:59:59.000000Z",
];

const TIMES: &[&str] = &["00:00:00", "12:34:56", "23:59:59.999Z", "08:15:00-05:00"];

const DURATIONS: &[&str] = &["P1Y", "PT1H", "P1Y2M3DT4H5M6S", "-P10D", "PT0.5S"];

fn bench_lexical_validate(c: &mut Criterion) {
    let mut group = c.benchmark_group("lexical/validate");
    group.bench_function("decimal", |b| {
        b.iter(|| {
            for s in DECIMALS {
                Decimal::new(black_box(*s)).unwrap();
            }
        });
    });
    group.bench_function("integer", |b| {
        b.iter(|| {
            for s in INTEGERS {
                Integer::new(black_box(*s)).unwrap();
            }
        });
    });
    group.bench_function("double", |b| {
        b.iter(|| {
            for s in DOUBLES {
                Double::new(black_box(*s)).unwrap();
            }
        });
    });
    group.bench_function("float", |b| {
        b.iter(|| {
            for s in DOUBLES {
                Float::new(black_box(*s)).unwrap();
            }
        });
    });
    group.bench_function("date", |b| {
        b.iter(|| {
            for s in DATES {
                <Date as xsd_rs::lexical::Lexical>::parse(black_box(*s)).unwrap();
            }
        });
    });
    group.bench_function("date_time", |b| {
        b.iter(|| {
            for s in DATE_TIMES {
                <DateTime as xsd_rs::lexical::Lexical>::parse(black_box(*s)).unwrap();
            }
        });
    });
    group.bench_function("time", |b| {
        b.iter(|| {
            for s in TIMES {
                <Time as xsd_rs::lexical::Lexical>::parse(black_box(*s)).unwrap();
            }
        });
    });
    group.bench_function("duration", |b| {
        b.iter(|| {
            for s in DURATIONS {
                <Duration as xsd_rs::lexical::Lexical>::parse(black_box(*s)).unwrap();
            }
        });
    });
    group.finish();
}

fn bench_value_parse(c: &mut Criterion) {
    let mut group = c.benchmark_group("value/parse");
    group.bench_function("decimal", |b| {
        b.iter(|| {
            for s in DECIMALS {
                let _: xsd_rs::Decimal = black_box(*s).parse().unwrap();
            }
        });
    });
    group.bench_function("integer", |b| {
        b.iter(|| {
            for s in INTEGERS {
                let _: xsd_rs::Integer = black_box(*s).parse().unwrap();
            }
        });
    });
    group.bench_function("double", |b| {
        b.iter(|| {
            for s in DOUBLES {
                let lex = Double::new(*s).unwrap();
                let _ = black_box(lex).value();
            }
        });
    });
    group.bench_function("date_time", |b| {
        b.iter(|| {
            for s in DATE_TIMES {
                let lex = <DateTime as xsd_rs::lexical::Lexical>::parse(*s).unwrap();
                let _: xsd_rs::DateTime = black_box(lex).try_as_value().unwrap();
            }
        });
    });
    group.bench_function("duration", |b| {
        b.iter(|| {
            for s in DURATIONS {
                let lex = <Duration as xsd_rs::lexical::Lexical>::parse(*s).unwrap();
                let _: xsd_rs::Duration = black_box(lex).try_as_value().unwrap();
            }
        });
    });
    group.finish();
}

fn bench_decimal_helpers(c: &mut Criterion) {
    let mut group = c.benchmark_group("decimal/helpers");
    let lex = Decimal::new("3.141592653589793238462643383279502884").unwrap();
    group.bench_function("sign", |b| {
        b.iter(|| black_box(lex).sign());
    });
    group.bench_function("is_zero", |b| {
        b.iter(|| black_box(lex).is_zero());
    });
    let trim = Decimal::new("000123.456000").unwrap();
    group.bench_function("integer_part", |b| {
        b.iter(|| black_box(trim).integer_part());
    });
    group.bench_function("trimmed_fractional", |b| {
        b.iter(|| black_box(trim).trimmed_fractional_part());
    });
    group.finish();
}

fn bench_double_format(c: &mut Criterion) {
    let mut group = c.benchmark_group("double/format");
    let inputs: Vec<xsd_rs::Double> = ["0.0", "1.5e10", "-3.14e-7", "1.7976931348623157E308"]
        .iter()
        .map(|s| Double::new(s).unwrap().value())
        .collect();
    group.bench_function("to_string", |b| {
        b.iter(|| {
            for v in &inputs {
                let _ = black_box(v).to_string();
            }
        });
    });
    group.finish();
}

fn bench_datatype_dispatch(c: &mut Criterion) {
    let mut group = c.benchmark_group("datatype/dispatch_parse");
    let cases: &[(Datatype, &str)] = &[
        (Datatype::from_iri(&XSD_DECIMAL).unwrap(), "3.14"),
        (Datatype::from_iri(&XSD_INTEGER).unwrap(), "42"),
        (Datatype::from_iri(&XSD_DOUBLE).unwrap(), "1.5e10"),
        (Datatype::from_iri(&XSD_DATE).unwrap(), "2026-04-27"),
        (Datatype::from_iri(&XSD_DATE_TIME).unwrap(), "2026-04-27T12:34:56Z"),
        (Datatype::from_iri(&XSD_DURATION).unwrap(), "P1Y2M3DT4H5M6S"),
    ];
    group.bench_function("mixed", |b| {
        b.iter(|| {
            for (dt, s) in cases {
                let _ = black_box(dt).parse(black_box(*s)).unwrap();
            }
        });
    });
    group.finish();
}

criterion_group!(
    benches,
    bench_lexical_validate,
    bench_value_parse,
    bench_decimal_helpers,
    bench_double_format,
    bench_datatype_dispatch,
);
criterion_main!(benches);
