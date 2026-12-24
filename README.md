# xsd-rs

[![Crate](https://img.shields.io/crates/v/xsd-rs.svg?style=flat-square)](https://crates.io/crates/xsd-rs)
[![Docs](https://img.shields.io/docsrs/xsd-rs?style=flat-square)](https://docs.rs/xsd-rs)
[![MSRV](https://img.shields.io/crates/msrv/xsd-rs?style=flat-square)](https://crates.io/crates/xsd-rs)
[![License](https://img.shields.io/crates/l/xsd-rs.svg?style=flat-square)](#license)

Safe Rust representations of [XSD built-in data types](https://www.w3.org/TR/xmlschema-2/#built-in-datatypes) — `decimal`, `integer`, `double`, `dateTime`, `duration`, `base64Binary`, `hexBinary`, and the rest.

For each datatype, two families of types: one for the *lexical space* (the textual form, in [`lexical`](https://docs.rs/xsd-rs/latest/xsd_rs/lexical/)), one for the *value space* (the parsed value, in [`value`](https://docs.rs/xsd-rs/latest/xsd_rs/value/)).

```rust
let string = "3.141592653589793";

// Parse the lexical representation (lexical domain).
let lexical_repr = xsd_rs::lexical::Decimal::new(string).unwrap();

// Interpret the lexical representation (value domain).
use xsd_rs::lexical::LexicalFormOf;
let value_repr: xsd_rs::Decimal = lexical_repr.try_as_value().unwrap();
```

Or straight to the value domain via `FromStr`:

```rust
let value_repr: xsd_rs::Decimal = "3.141592653589793".parse().unwrap();
```

---

## Why this fork

Fork of [`xsd-types`](https://crates.io/crates/xsd-types) 0.9.6 by [Timothée Haudebourg](https://github.com/timothee-haudebourg/xsd-types). Same datatypes, but not a drop-in replacement: dates, times and durations use `jiff` (in place of `chrono` for dates and times), and numbers, names and binary data follow XSD 1.1 where `xsd-types` 0.9.6 departs from it. This fork adds:

- Rust 2024 edition, MSRV 1.96.
- Renamed crate: `xsd-types` → `xsd-rs`. Depends on [`iri-rs`](https://crates.io/crates/iri-rs) (fork of `iref`) instead of `iref`, which is the point of the fork.
- `build.rs`-driven generation of the `Datatype` / `Value` enums and IRI constants — single source of truth.
- Date and time values built on [`jiff`](https://crates.io/crates/jiff) in place of `chrono`. Years in `date`, `dateTime`, `dateTimeStamp`, `gYear` and `gYearMonth` values must lie in -9999..=9999, the range of `jiff`. XSD sets no bound on years, and XSD 1.1 Part 2 §5.4 requires every processor to support 0 to 9999. A year outside the range is a valid lexical form, but turning it into a value fails with `UnsupportedYear`.
- Duration values built on `jiff` too: `duration` and `yearMonthDuration` on `jiff::Span`, `dayTimeDuration` on `jiff::SignedDuration`. They support up to 239,976 months and 631,107,417,600 seconds (`dayTimeDuration`: `i64::MAX` seconds) either way, past the 119,999 months and 31,622,400 seconds XSD 1.1 Part 2 §5.4 requires. A longer duration is a valid lexical form, but turning it into a value fails with `UnsupportedDuration`. Duration lexical forms are read with [`tempora`](https://crates.io/crates/tempora).
- Seconds held in nanoseconds, as in `jiff`, past the milliseconds XSD 1.1 Part 2 §5.4 requires. A `time`, `dateTime`, `dateTimeStamp`, `duration` or `dayTimeDuration` with a nonzero digit past the ninth fraction digit fails with `UnsupportedPrecision` instead of being cut off.
- `24:00:00` mapped to midnight, as XSD 1.1 does: in a `time` it is `00:00:00`, and in a `dateTime` or `dateTimeStamp` it is the first instant of the next day, with the offset unchanged. A day past `9999-12-31` fails with `UnsupportedYear`.
- Numbers read as XSD 1.1 defines them. `5.` and `.5` are `decimal` values instead of a panic, and `-5.25` is no longer read as `-4.75`. `float` and `double` take `+INF`. `nonPositiveInteger`, `nonNegativeInteger` and the unsigned types take zero with either sign or none, and `negativeInteger` refuses `-0`.
- `hexBinary` and `base64Binary` lexical spaces checked in full. `hexBinary` takes only pairs of hexadecimal digits, where `abc` used to panic. `base64Binary` refuses incomplete groups such as `TQ=`, and takes single spaces between characters.
- `Name`, `NCName`, `ID`, `IDREF` and `NMTOKEN` with the name characters of XML 1.0 fifth edition, as `QName` already had.
- SIMD-accelerated `base64Binary` (via [`base64-simd`](https://crates.io/crates/base64-simd)) and `hexBinary` (via [`faster-hex`](https://crates.io/crates/faster-hex)) encode/decode.
- Criterion bench suite (`parse`, `binary`).

Credit and history preserved — see [Attribution](#attribution).

## Install

```sh
cargo add xsd-rs
```

## Feature flags

| Flag    | Default | Enables                                                        |
| ------- | :-----: | -------------------------------------------------------------- |
| `serde` |         | `Serialize` / `Deserialize` for all types                       |
| `time`  |         | Interop with the [`time`](https://crates.io/crates/time) crate  |

## Any value

The `Value` type represents *any* XSD value. Pick the datatype by IRI, parse the string, get a typed value back:

```rust
use xsd_rs::{XSD_DATE, Datatype, Value};

let dt = Datatype::from_iri(&XSD_DATE).unwrap();
let value: Value = dt.parse("1758-12-25").unwrap(); // Halley is back!
```

## Benchmarks

```sh
cargo bench
```

Criterion output: `target/criterion/`.

## MSRV

Rust 1.96 (edition 2024).

## Attribution

Original crate: [`xsd-types`](https://crates.io/crates/xsd-types) by [Timothée Haudebourg](https://github.com/timothee-haudebourg/xsd-types). Upstream commits are preserved in this repo's history under their original authorship. On top of the original design, this fork moves to edition 2024, `iri-rs` and `jiff`, follows XSD 1.1 more closely, and adds a small layer of performance work.

## License

Dual-licensed, same as upstream. Pick whichever fits:

- [Apache-2.0](https://github.com/mskvarc/xsd-rs/blob/master/LICENSE-APACHE.md)
- [MIT](https://github.com/mskvarc/xsd-rs/blob/master/LICENSE-MIT.md)
