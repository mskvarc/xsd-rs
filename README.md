# `xsd-rs`

`xsd-rs` checks, reads, compares and writes the datatypes of XML Schema, such as `dateTime`, `decimal` and `duration`. It knows that `2002-02-30` isn't a date, that `12:00:00Z` equals `13:00:00+01:00`, and that `+0012.50` is written as `12.5`.

It has all 49 datatypes of XSD 1.1, and you can define your own with every facet of the standard. No input makes a function panic. `xsd-rs` works without the standard library but needs an allocator, and it uses SIMD on AArch64 and x86-64.

<!-- badges: alloc xsd/1.1=https://www.w3.org/TR/xmlschema11-2/ xpath/2.0=https://www.w3.org/TR/xpath20/ -->

<p>
  <a href="https://crates.io/crates/xsd-rs"><img alt="latest version on crates.io" src="https://img.shields.io/crates/v/xsd-rs?style=plastic&amp;labelColor=14284c&amp;label=crates.io&amp;color=005fb9"></a>
  <a href="https://docs.rs/xsd-rs"><img alt="documentation on docs.rs" src="https://img.shields.io/static/v1?style=plastic&amp;labelColor=14284c&amp;label=docs&amp;message=docs.rs&amp;color=005fb9"></a>
  <a href="#licence"><img alt="licence" src="https://img.shields.io/crates/l/xsd-rs?style=plastic&amp;labelColor=14284c&amp;label=licence&amp;color=1f7a37"></a>
  <a href="#stability"><img alt="oldest supported rust version" src="https://img.shields.io/crates/msrv/xsd-rs?style=plastic&amp;labelColor=14284c&amp;label=rust&amp;color=b45309"></a>
  <a href="#features"><img alt="supports no_std + alloc" src="https://img.shields.io/static/v1?style=plastic&amp;labelColor=14284c&amp;label=supports&amp;message=no_std+%2B+alloc&amp;color=b45309"></a>
  <br>
  <a href="https://github.com/mskvarc/xsd-rs/actions/workflows/tests.yaml?query=branch%3Amain"><img alt="tests" src="https://img.shields.io/github/actions/workflow/status/mskvarc/xsd-rs/tests.yaml?style=plastic&amp;labelColor=14284c&amp;branch=main&amp;event=push&amp;label=tests"></a>
  <a href="https://github.com/mskvarc/xsd-rs/actions/workflows/miri.yaml?query=branch%3Amain"><img alt="miri" src="https://img.shields.io/github/actions/workflow/status/mskvarc/xsd-rs/miri.yaml?style=plastic&amp;labelColor=14284c&amp;branch=main&amp;event=push&amp;label=miri"></a>
  <a href="https://www.w3.org/TR/xmlschema11-2/"><img alt="implements xsd 1.1" src="https://img.shields.io/static/v1?style=plastic&amp;labelColor=14284c&amp;label=xsd&amp;message=1.1&amp;color=6f42c1"></a>
  <a href="https://www.w3.org/TR/xpath20/"><img alt="implements xpath 2.0" src="https://img.shields.io/static/v1?style=plastic&amp;labelColor=14284c&amp;label=xpath&amp;message=2.0&amp;color=6f42c1"></a>
</p>

**Use** &nbsp;[Getting&nbsp;started](#getting-started) · [Types](#choose-a-type) · [IRIs](#find-a-datatype-by-its-iri) · [Errors](#show-what-is-wrong) · [Whitespace](#handle-whitespace) · [Compare](#compare-and-sort) · [Define](#define-your-own-datatypes) · [Prefixes](#read-names-with-a-prefix) · [Convert](#convert-to-the-types-of-other-crates) · [Serde](#store-values-with-serde) · [Examples](#complete-examples)<br>
**Details** &nbsp;[Where&nbsp;it&nbsp;fits](#where-it-fits) · [Comparison](#comparison) · [Standards](#standards) · [Features](#features) · [Stability](#stability) · [Correctness](#correctness) · [Benchmarks](#benchmarks)<br>
**Project** &nbsp;[Upgrading](#upgrading-from-0x) · [Community](#community) · [Licence](#licence)

## What is a datatype

A datatype says which texts are valid, which value each of them stands for, and how two values compare. XML documents use the datatypes of XML Schema, and so do RDF, JSON-LD and SPARQL. Their names often have the prefix `xs:` or `xsd:`.

| Kind | Some of the datatypes |
|---|---|
| Numbers | `decimal`, `integer`, `int`, `double` |
| Dates and times | `dateTime`, `date`, `gYear`, `duration` |
| Text and names | `string`, `token`, `language`, `QName` |
| Others | `boolean`, `hexBinary`, `anyURI` |

## Getting started

```bash
cargo add xsd-rs
```

If you know the datatype, read the text into its Rust type. If you learn it when the program runs, use `Datatype`.

```rust
use xsd_rs::{Datatype, Value, temporal::Date};

fn main() -> Result<(), xsd_rs::Error> {
    let day: Date = xsd_rs::parse("2025-06-01")?;
    assert_eq!(day.year(), 2025);

    let price = Datatype::Decimal.parse("+0012.50")?;
    assert!(matches!(price, Value::Decimal(_)));
    assert_eq!(price.to_string(), "12.5");

    let error = Datatype::Date.validate("2002-02-30").unwrap_err();
    assert_eq!(
        error.to_string(),
        "not an xs:date at byte 8, because February 2002 has 28 days"
    );
    Ok(())
}
```

The full API is on [docs.rs](https://docs.rs/xsd-rs), with a table of the Rust type for each datatype. There are also [complete examples](#complete-examples) for tasks that need more than one call.

## Usage

### Choose a type

| Type | What it is for |
|---|---|
| `Date`, `Decimal`, `i64` and so on | Values of a datatype that you know |
| `Datatype` | One of the 49 datatypes, chosen when the program runs |
| `SimpleType` | The same for a datatype that you defined |
| `Value` | A value of any datatype |
| `TypedValue` | A value together with its datatype |
| `Lexical` | A valid text that stays as it was written |

A `Value` is an enum, and you can match on it without a wildcard. `Value::from` takes every one of the Rust types, and `try_from` goes back.

```rust
use xsd_rs::{Datatype, Value, temporal::Date};

fn main() -> Result<(), xsd_rs::Error> {
    let day: Date = xsd_rs::parse("2025-06-01")?;
    let values = [Value::from(day), Value::from(42), Value::from(true)];
    let texts = values.each_ref().map(|value| match value {
        Value::Date(date) => format!("a day in {}", date.year()),
        Value::Decimal(number) => format!("the number {number}"),
        other => format!("something else, {other}"),
    });
    assert_eq!(texts, ["a day in 2025", "the number 42", "something else, true"]);

    assert_eq!(i64::try_from(&values[1])?, 42);
    assert!(u8::try_from(Datatype::Integer.parse("300")?).is_err());
    Ok(())
}
```

The page on [the types](docs/types.md) says more about each of them, and why they are made this way.

### Find a datatype by its IRI

RDF and JSON-LD name a datatype by its IRI. `canonicalize` checks a text and returns the one spelling to store, and `validate` only checks it.

```rust
use xsd_rs::Datatype;

fn main() -> Result<(), xsd_rs::Error> {
    let iri = "http://www.w3.org/2001/XMLSchema#integer";
    let datatype = Datatype::from_iri(iri).unwrap();
    assert_eq!(datatype, Datatype::Integer);
    assert_eq!("xs:integer".parse(), Ok(datatype));

    assert_eq!(datatype.canonicalize("+007")?, "7");
    assert!(datatype.validate("7.0").is_err());
    Ok(())
}
```

An RDF literal is its text and its datatype, so keep the text if you have to give it back. The example [for RDF literals](examples/rdf_literal.rs) does that.

### Show what is wrong

An error has the datatype and the reason. If the mistake is in one place, it also has the position in bytes. `is_violation` tells a wrong text from one that `xsd-rs` can't hold, such as a year with 20 digits.

```rust
use xsd_rs::{Datatype, error::ErrorKind};

fn main() {
    let error = Datatype::Time.validate("10:61:00").unwrap_err();
    assert_eq!(error.position(), Some(3));
    assert_eq!(error.reason().to_string(), "a minute is a number from 00 to 59");
    assert!(error.is_violation());

    let error = Datatype::GYear.parse("12345678901234567890").unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Unsupported);
    assert!(!error.is_violation());
}
```

### Handle whitespace

`parse` and `validate` never remove whitespace, so a space before `42` is an error for an `integer`. RDF works that way too. For text from an XML document or from a form, call `normalize_white_space` first.

```rust
use xsd_rs::Datatype;

fn main() {
    assert!(Datatype::Integer.validate("\n  42 ").is_err());
    assert_eq!(Datatype::Integer.normalize_white_space("\n  42 "), "42");
}
```

### Compare and sort

`==` and `<` follow the standard. Two equal times can have different offsets, and some pairs can't be compared. `total_cmp` orders those too, so you can sort.

```rust
use xsd_rs::{XsdType, temporal::DateTime};

fn main() -> Result<(), xsd_rs::Error> {
    let london: DateTime = xsd_rs::parse("2025-03-01T12:00:00Z")?;
    let paris: DateTime = xsd_rs::parse("2025-03-01T13:00:00+01:00")?;
    assert!(london == paris && !london.identical(&paris));

    // Without an offset, nobody knows which one is earlier.
    let somewhere: DateTime = xsd_rs::parse("2025-03-01T12:30:00")?;
    assert_eq!(london.partial_cmp(&somewhere), None);

    let mut times = [somewhere, london];
    times.sort_by(DateTime::total_cmp);
    assert_eq!(times[0], london);
    Ok(())
}
```

As the key of a map or in a database, use `equality_key`. Equal values have the same key, whatever their spelling was. For RDF, use `identity_key`, because the two times above are different values there.

### Define your own datatypes

You can restrict a datatype, or make a list or a union. Every facet of the standard has a method. A `pattern` has to match the whole text. An assertion is a test in XPath 2.0, with the value as `$value`.

```rust
use xsd_rs::{Datatype, SimpleType};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let percentage = Datatype::Integer
        .restrict()
        .min_inclusive(0)
        .max_inclusive(100)
        .build()?;
    let error = percentage.validate("101").unwrap_err();
    assert_eq!(error.reason().to_string(), "the largest value is 100");

    let postcode = Datatype::Token.restrict().pattern("[0-9]{5}").build()?;
    assert!(postcode.validate("10115").is_ok());

    let shares = SimpleType::list_of(&percentage)?
        .restrict()
        .assertion("sum($value) = 100")
        .build()?;
    assert!(shares.validate("10 25 65").is_ok());
    assert!(shares.validate("10 25 60").is_err());
    Ok(())
}
```

A pattern or an assertion can take a lot of memory or time. If you take definitions from people you don't trust, set smaller `Limits`, and limit the length of the texts too.

### Read names with a prefix

The value of a `QName` depends on the namespaces around it. A `Context` holds them, and every operation that can need one has a second form that ends in `_in`.

```rust
use xsd_rs::{Context, name::QName};

fn main() -> Result<(), xsd_rs::Error> {
    let context = Context::new().namespace("ex", "http://example.org/");
    let name: QName = xsd_rs::parse_in("ex:colour", &context)?;
    assert_eq!(name.namespace(), Some("http://example.org/"));
    assert_eq!(name.local_part(), "colour");
    Ok(())
}
```

### Convert to the types of other crates

`xsd-rs` doesn't calculate with numbers and knows no time zones. For that, there are conversions from and to `bigdecimal`, `num-bigint`, `jiff` and `chrono`, each behind a [feature](#features).

```rust
use bigdecimal::BigDecimal;
use jiff::Timestamp;
use xsd_rs::{numeric::Decimal, temporal::DateTimeStamp};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let price: Decimal = xsd_rs::parse("19.90")?;
    let total = BigDecimal::from(price) * 3;
    assert_eq!(Decimal::try_from(total)?.to_string(), "59.7");

    let start: DateTimeStamp = xsd_rs::parse("2025-06-01T09:30:00+02:00")?;
    let instant = Timestamp::try_from(start)?;
    assert_eq!(instant.to_string(), "2025-06-01T07:30:00Z");
    Ok(())
}
```

If a value doesn't fit the other type, the conversion returns an error. A `Timestamp` is only the instant, so it doesn't keep the offset. `to_f64_nearest` returns the nearest float of a `Decimal`.

### Store values with serde

With the `serde` feature, every type that holds a value can be a field of yours. Dates, decimals and most others are written as their canonical text, which is checked when it is read. The integers of Rust and `bool` stay what they are in serde.

```rust
use xsd_rs::numeric::Decimal;

fn main() -> Result<(), serde_json::Error> {
    let prices: Vec<Decimal> = serde_json::from_str(r#"["12.50", "3"]"#)?;
    assert_eq!(serde_json::to_string(&prices)?, r#"["12.5","3"]"#);
    Ok(())
}
```

A `Decimal` is a string in JSON as well, so no reader can round it. The number `12.5` without quotation marks is an error.

### Complete examples

Each of these programs answers one question and points out a mistake that is easy to make. The command `cargo run --all-features --example check_a_date` runs the first one.

- [Show a person where the mistake in a date is](examples/check_a_date.rs)
- [Check the fields of a form and say why one is refused](examples/define_datatypes.rs)
- [Check a rule that no facet has](examples/assertions.rs)
- [Read the typed elements of an XML document](examples/read_xml.rs)
- [Keep an RDF literal as it was written and compare it by value](examples/rdf_literal.rs)
- [Turn values into JSON without losing digits](examples/values_to_json.rs)
- [Store one spelling of each value](examples/canonical_spelling.rs)
- [Find a value in a map or a database by any of its spellings](examples/index_values.rs)
- [Sort times when some have no offset](examples/sort_date_times.rs)
- [Choose a column type for each datatype](examples/datatype_kinds.rs)
- [Store values with serde](examples/store_with_serde.rs)
- [Hand an exact price to a database](examples/price_to_database.rs)
- [Convert dates and times to `jiff` and back](examples/instants_with_jiff.rs)

## Where it fits

`xsd-rs` is a good fit in these cases.

- You read RDF, JSON-LD or XML from others, and have to accept and refuse exactly what XSD 1.1 does.
- You want to tell people what is wrong with their text, and where. The error has the reason, and the position if there is one.
- You need datatypes of your own, such as a percentage or a postcode, and want to define them in Rust.
- You go through a lot of typed data, for example when you import RDF. By the [times for real timestamps](docs/benchmarks.md#texts-that-i-never-tuned-for), one core reads a billion of them in 22 seconds. With [`purrdf-xsd`](https://crates.io/crates/purrdf-xsd), that takes more than three minutes.

Something else is a better fit in these.

- You have an `.xsd` file and want to check documents with it. `xsd-rs` doesn't read schemas. Use [`xsd-schema`](https://crates.io/crates/xsd-schema), or libxml2 or Xerces.
- You evaluate SPARQL or XPath, and have to add numbers of different datatypes. [`oxsdatatypes`](https://crates.io/crates/oxsdatatypes) and `purrdf-xsd` are made for that.
- You only need dates and times, and want to calculate with them. Use [`jiff`](https://crates.io/crates/jiff), which knows time zones.
- You need the same answers as a processor for XSD 1.0. It refuses `+INF` and the year `0000`, for example. The [page on the standard](docs/standards.md#where-other-processors-differ) lists more differences.

## Comparison

These crates also read the datatypes of XML Schema. The versions are `oxsdatatypes` 0.2.5, `purrdf-xsd` 5.1.5 and [`xsd-types`](https://crates.io/crates/xsd-types) 0.12.0.

| | `xsd-rs` | `oxsdatatypes` | `purrdf-xsd` | `xsd-types` |
|---|---|---|---|---|
| Datatypes | all 49 | numbers, `boolean`, dates, times and durations | 35, without names, lists and `language` | 42, without lists, entities and `NOTATION` |
| Your own datatypes | every facet, lists and unions | no | data ranges of OWL 2 | no |
| Integer with 40 digits | kept | an error | kept | kept |
| `inf` as a `double` | an error | accepted | an error | an error |
| `12025-06-01` as a `date` | accepted | accepted | accepted | an error |
| An error has | datatype, reason, and position if there is one | reason | datatype and reason | datatype |
| Calculating | dates and durations, else after a conversion | yes | yes | integers and floats |
| 13 digits after the point of a second | an error in `parse` | kept | kept | cut to 9 |

The 49 include the two special datatypes `anySimpleType` and `anyAtomicType`, which only `xsd-rs` has.

## Standards

| Standard | What `xsd-rs` covers |
|---|---|
| [XSD&nbsp;1.1 Part&nbsp;2](https://www.w3.org/TR/xmlschema11-2/) | All datatypes and all facets |
| [XPath&nbsp;2.0](https://www.w3.org/TR/xpath20/) | The expressions in assertions, without paths into a document |
| [XPath functions](https://www.w3.org/TR/xpath-functions/) | The functions and operators for these expressions |
| [XSD&nbsp;1.1 Part&nbsp;1](https://www.w3.org/TR/xmlschema11-1/) | How an assertion on a datatype is evaluated |
| [XML&nbsp;1.0](https://www.w3.org/TR/xml/) | Which characters a text and a name can have |

`Datatype` and `SimpleType` have the operations of Part 2, and `definition` has the facets. XPath needs the `assertions` feature, and it isn't part of the API. `xsd-rs` claims minimal conformance to XSD 1.1 Part 2, independent of any host language. It doesn't read schema documents.

The standard leaves some choices open, and XSD 1.0 has other rules in places. The [details for each rule](docs/standards.md) show what `xsd-rs` does with unusual input, which limits it has, and which section decides it.

## Features

| Feature | What it adds |
|---|---|
| `std` | The system clock for assertions. Dependencies pick SIMD instructions at run time |
| `patterns` | The facet `pattern`, with the crate `regex` |
| `assertions` | The facet `assertions`. Turns on `patterns` |
| `serde` | `Serialize` and `Deserialize` |
| `bigdecimal-0_4` | Conversions with `BigDecimal` |
| `num-bigint-0_4` | Conversions with `BigInt` of version 0.4 |
| `num-bigint-0_5` | Conversions with `BigInt` of version 0.5 |
| `chrono-0_4` | Conversions with the dates and times of `chrono` |
| `jiff-1` | Conversions with the dates and times of `jiff` |

`std`, `patterns` and `assertions` are on by default. With default features off, `xsd-rs` still needs an allocator. It then has all 49 datatypes and every facet except those two. The last five features have the version of the other crate in their names, so a new version of it can get a new feature.

## Stability

`xsd-rs` follows [Semantic Versioning](https://semver.org). It needs Rust 1.96.0 or later, and I only raise that in a minor release.

You can store what `xsd-rs` writes. The canonical texts, the texts of the keys, the forms of serde, and the kinds and positions of errors stay the same in every 1.x release. Each of these promises has a test in [`tests/frozen`](tests/frozen/), and CI checks that none of them changes. If `xsd-rs` disagrees with the standard, that is a bug, and a patch release corrects it.

A minor release can add items and raise a limit. Any release can change the wording of an error, the `Debug` output, the value of a hash and the size of a type in memory. It can also change how long something takes, and the version of Unicode in patterns and assertions.

## Correctness

`xsd-rs` runs the [test suites of the W3C](https://github.com/w3c/xsdtests) for XML Schema and XPath. It can run 31,842 of the cases about datatypes, and 31,817 have the result that the suite expects. For XPath, 14,044 of the 14,074 cases that need no document do. The other 55 are listed with the text of the standard that decides them, for [datatypes](tests/suites/xsdtests/expected-differences.md) and for [XPath](src/xpath/tests/qt3/expected-differences.md). There are also about 6,000 cases from the tests of 21 other projects, such as Xerces, .NET and Jena. The [list of test sources](tests/corpus/sources.md) says where they come from.

- Every rule taken from the standard has a test that is named after it. Property tests and fuzzing check that the operations agree with each other.
- Every SIMD version is tested against portable code.
- CI runs the tests on Linux, macOS and Windows, and on x86-64, AArch64, i686 and big-endian s390x.
- `unsafe` is denied by default. It is allowed only in the module with the SIMD code, and Miri runs that module for x86-64.
- No input makes a function panic. The operations of the 49 datatypes take time in proportion to the length of the text. A pattern or an assertion can take longer. `Limits` bounds the size of a compiled pattern and the steps of an assertion.

## Benchmarks

I measured the average time per text, on an Intel Core i9-9980HK at 2.4&nbsp;GHz. Lower is better.

<!-- table: short Read read:dateTime read:decimal -->

| Read | `dateTime` | `decimal` |
|---|--:|--:|
| **`xsd-rs`** | **31&nbsp;ns** | **27&nbsp;ns** |
| `purrdf-xsd` 5.1.5 | 200&nbsp;ns | 71&nbsp;ns |
| `xsd-types` 0.12.0 | 208&nbsp;ns | 1,294&nbsp;ns |
| `oxsdatatypes` 0.2.5 | 241&nbsp;ns | 94&nbsp;ns |
| `xsd` 0.5.0 | 302&nbsp;ns | 36&nbsp;ns |

<!-- /table -->

<!-- table: short Check check_run:dateTime check_run:decimal -->

| Check | `dateTime` | `decimal` |
|---|--:|--:|
| **`xsd-rs`** | **27&nbsp;ns** | **19&nbsp;ns** |
| libxml2 (C) 2.15.4 | 168&nbsp;ns | 69&nbsp;ns |
| Xerces (C++) 3.3.0 | 206&nbsp;ns | 98&nbsp;ns |
| `xsd-types` 0.12.0 | 233&nbsp;ns | 1,325&nbsp;ns |
| `purrdf-xsd` 5.1.5 | 244&nbsp;ns | 69&nbsp;ns |
| `xsd` 0.5.0 | 317&nbsp;ns | 65&nbsp;ns |

<!-- /table -->

<!-- table: short Write write:dateTime write:decimal -->

| Write | `dateTime` | `decimal` |
|---|--:|--:|
| **`xsd-rs`** | **72&nbsp;ns** | **60&nbsp;ns** |
| `xsd` 0.5.0 | 360&nbsp;ns | 128&nbsp;ns |
| `xsd-types` 0.12.0 | 420&nbsp;ns | 882&nbsp;ns |
| `purrdf-xsd` 5.1.5 | 627&nbsp;ns | 256&nbsp;ns |
| `oxsdatatypes` 0.2.5 | 1,353&nbsp;ns | 604&nbsp;ns |

<!-- /table -->

The times and numbers are generated. The first table has a Rust type for each datatype. In the second, the datatype is chosen when the program runs, as in a validator. On an Apple M3 Max, `xsd-rs` also has the lowest time in each of these columns.

The crates don't all do the same work. `oxsdatatypes` and `xsd` limit the digits of a `decimal`, and `xsd-types` and `xsd` refuse years after 9999. libxml2 and Xerces are written in C and C++.

Crates that only do one job are faster in places. `zmij` and `lexical-core` write floats and short integers in less time, and `const-hex` writes hexadecimal digits in about half the time. `xsd` reads a `boolean` faster, and `purrdf-xsd` and `xsd-datatypes` refuse many wrong texts sooner.

All of these libraries are quick, and even the slowest one here reads a thousand prices in less than two milliseconds. The difference matters if you process a lot of data.

The [full benchmark results](docs/benchmarks.md) cover both CPUs, more libraries, every datatype and the cases where others are faster. The program behind these tables isn't published yet.

### What makes it fast

Most literals are short. Of 38,203 different ones from a month of earthquakes and a list of towns, 80% have 16 bytes or fewer, and 98% have 32 or fewer. `xsd-rs` has fast code for the usual form of such text.

- In a `dateTime`, almost all digits and separators have a fixed place. SIMD instructions compare 16 of these characters at once with the expected form, and compute the month, the day and the time from them.
- Eight characters of a number fit in one register of the CPU. A few steps of arithmetic test all of them and join them to a number, so there is no loop over the digits. Longer numbers of up to 19 digits are read in two or three such pieces.
- For names and other text, SIMD instructions test 16 or 32 bytes at once. This also works for names with letters beyond ASCII.
- Everything unusual, such as a year with five digits, goes to a slower reader that knows the whole standard. It also finds the place of a mistake, so a date or a number with a mistake near its end is read twice.
- `xsd-rs` checks once what an x86-64 CPU can do, and then uses AVX2, SSSE3 or SSE2. That only matters for longer text, for names beyond ASCII and for writing Base64. Targets other than x86-64 and AArch64 have no SIMD code, but they read numbers in the same way.

The [design of the SIMD code](docs/simd.md) describes this in more detail, and also what didn't work. There are also [times for older CPUs](docs/benchmarks.md#older-x86-cpus).

## Upgrading from 0.x

Version 1.0 is a complete rewrite and shares no code with [`xsd-types`](https://crates.io/crates/xsd-types) by Timothée Haudebourg, which 0.x was forked from. Most 0.x code doesn't compile unchanged. Code that calls `Datatype::parse` can compile again and give another result.

- A `decimal` is now written in its canonical form. Version 0.12 wrote `0.10` as `0.10`, and version 1.0 writes `0.1`.
- A `QName` needs a `Context` with the namespaces. `parse` of `ex:a` is now an error, and `parse_in` reads it.
- Some texts are valid now that 0.12 refused, such as the date `12025-06-01`, the duration `P400000Y` and an `anyURI` with a space.

The [notes on version 1.0.0](CHANGELOG.md#100---2026-12-29) show how to change your code, and list the most important new names.

## Community

- Ask questions in [discussions](https://github.com/mskvarc/xsd-rs/discussions).
- Report bugs and suggest features in [issues](https://github.com/mskvarc/xsd-rs/issues). If something is slower than it should be, that belongs there too.
- [Contributing](CONTRIBUTING.md) covers the setup and the checks that a pull request has to pass.
- Please report security problems privately, as the [security policy](SECURITY.md) explains.

Everyone here follows the [Code of Conduct](CODE_OF_CONDUCT.md).

## Licence

Licensed under either of the [Apache License, Version 2.0](LICENSE-APACHE.md) or the [MIT licence](LICENSE-MIT.md), at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
