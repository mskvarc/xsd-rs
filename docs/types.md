# The types of `xsd-rs`

This page is for people who start with the crate, or who build their own types around it. It says which type to use, and why the types are made as they are. The [API documentation](https://docs.rs/xsd-rs) has every type and method.

**Choose** · [Which type to use](#which-type-to-use) · [Text, value and datatype](#text-value-and-datatype)\
**Reasons** · [Why a value doesn't know its datatype](#why-a-value-doesnt-know-its-datatype) · [Why two values are equal, or not](#why-two-values-are-equal-or-not) · [Numbers](#numbers) · [Strings](#strings) · [Dates and times](#dates-and-times) · [Definitions](#definitions) · [Enums](#enums)

## Which type to use

| What you have or need | Type |
|---|---|
| You know the datatype when you write the code | A Rust type, such as `DateTime`, `Decimal` or `i64`, and `xsd_rs::parse` |
| You learn it when the program runs, for example from an IRI | `Datatype`, whose `parse` returns a `Value` |
| You defined the datatype yourself | `SimpleType`, which has the same methods |
| The datatype has to stay with the value | `TypedValue`, from `parse_typed` |
| The text has to stay as it was written | `Lexical`, or `LexicalBuf` if it owns the text |
| A key for a map or a database | `EqualityKey` if equal values share an entry, `IdentityKey` for RDF |

The two ways fit together. `Value::from` takes every one of the Rust types, and `try_from` goes back.

## Text, value and datatype

XML Schema tells three things apart. The text `007` is valid for the datatype `integer`, and it stands for the value 7. The same value has other texts, such as `+7`, and one of them is canonical, which is `7`.

Each type holds some of these three.

| Type | What it holds |
|---|---|
| `Lexical` | The text as it was written. Its type parameter is the datatype |
| `Decimal`, `Date` and so on | The value. The Rust type is the datatype |
| `Value` | The value, and with it the primitive datatype |
| `TypedValue` | The value and the datatype |
| `Datatype`, `SimpleType` | The datatype |

No value keeps its text, so `0.10` is written as `0.1`. If you pass data on, keep the text beside the value. That matters for RDF, where `"01"` and `"1"` are two different literals. The example [for RDF literals](../examples/rdf_literal.rs) has a type that holds all three.

A value can't be invalid, because the constructors check it and there is no field that you can set. The one thing that you can vouch for yourself is that a document declares an entity, with `Entity::assume_declared`.

## Why a value doesn't know its datatype

The standard has 19 primitive datatypes, and nearly all others are made from them. Every `byte` is also an `integer` and a `decimal`, with the same value. So `Value` has one variant for each primitive datatype and one for lists. `2` read as a `byte` and `2.0` read as a `decimal` are the same `Value`.

This also works for datatypes that you define. A percentage from 0 to 100 is a `Value::Decimal`, and code that knows nothing of percentages can work with it.

If the difference matters, use a `TypedValue`. It has no `==`, because two people would expect different things from it. You can compare its `value()`, its `simple_type()` or both.

## Why two values are equal, or not

The standard defines three relations, and each has its own name in Rust.

| Question | In Rust |
|---|---|
| Are they the same in every way? | `identical` |
| Do they count as equal? | `==` |
| Which comes first? | `<` |
| In which order do I sort them? | `total_cmp`, which the standard doesn't have |

- `12:00:00Z` and `13:00:00+01:00` are equal, but not identical, because the offset is a part of the value.
- NaN equals nothing, not even itself. Rust allows `Eq` only if every value equals itself, so `Value` has neither `Eq` nor `Hash`. The keys have both.
- Some values have no order, such as one month and 30 days. Then `<` and `>` are both false, and `partial_cmp` returns `None`. `total_cmp` still puts them in order, so a sort never fails.
- Strings have no order in XML Schema. `<` is false for two strings in a `Value`, and `XmlString` doesn't have it at all. `total_cmp` sorts them by their characters.
- `1` as an `integer` and `1` as a `double` aren't equal, because they belong to two primitive datatypes. SPARQL and XPath have an `=` that converts first. If you need that, convert both and compare the results.

A type of this crate has `Eq`, `Ord` or `Hash` only if the relation of the standard allows it. So if the compiler accepts it as the key of a map, equal values find the same entry.

## Numbers

A `decimal` or an `integer` has no largest value, so `Decimal` and `Integer` hold any number of digits. They read, write, compare and convert, but they don't calculate. For that, turn on the feature for `BigDecimal` or `BigInt` and convert them.

The datatypes with a range, such as `int` and `unsignedByte`, are the integers of Rust. A `double` and a `float` have small types of their own, because their text differs from what Rust writes.

A conversion that would lose something isn't silent. `f64::try_from` takes a `double` and refuses a `decimal`, and `to_f64_nearest` says in its name that it rounds.

## Strings

A Rust `String` can hold characters that XML forbids, such as U+0001. So an `xs:string` is an `XmlString`, which checks them once. It derefs to `str`, so everything that takes a `&str` takes it too. `Token`, `NcName`, `Language` and the others work in the same way, and each also checks its own rules.

There is no `From<&str>` for `Value` for the same reason. `XmlString::try_from(text)?.into()` makes one.

## Dates and times

The crate has its own types for dates and times. Those of `jiff` and `chrono` are made for calculating, and they divide the values in another way.

- A `dateTime` can have an offset or none, and one type has to hold both. In `jiff` and `chrono`, these are two types.
- A year can have more digits. `jiff` ends at the year 9999.
- There are parts of a date alone, such as `--12-24` for each Christmas Eve.

The features `jiff-1` and `chrono-0_4` convert in both directions. Only a `Span` of `jiff` doesn't convert back. If a value doesn't fit, you get an error. A type that is only an instant, such as `Timestamp`, doesn't keep the offset.

## Definitions

A `SimpleType` is a handle. The definition behind it never changes, and a clone shares it. Two definitions with the same facets are still two datatypes, as in the standard, so make each one once and keep it.

If many threads refuse a lot of texts with the same definition, they slow each other down, because every error changes the same reference count. A definition for each thread avoids that.

## Enums

`Value`, `Datatype`, `Primitive` and a few others have no further variants in any 1.x release, because the standard is final. You can match them without a wildcard, and the compiler tells you which case is missing. The kinds of errors can grow, so they are marked `#[non_exhaustive]`.
