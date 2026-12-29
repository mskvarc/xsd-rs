# How `xsd-rs` follows XML Schema

This page shows what `xsd-rs` does with unusual input, and which section of the standard decides it. It is for people who need the same result as another program, or who wonder why a text was refused. The [overview](../README.md#standards) lists the standards.

**Rules** · [Whitespace](#whitespace) · [Numbers](#numbers) · [Dates and times](#dates-and-times) · [Durations](#durations) · [Text, names and addresses](#text-names-and-addresses) · [Binary data](#binary-data) · [Comparing](#comparing) · [Your own datatypes](#your-own-datatypes) · [Assertions](#assertions)\
**Choices** · [Limits](#limits) · [What the standard leaves open](#what-the-standard-leaves-open) · [Where the standard contradicts itself](#where-the-standard-contradicts-itself) · [Where other processors differ](#where-other-processors-differ)

The standard is [XSD 1.1 Part 2](https://www.w3.org/TR/xmlschema11-2/). Section numbers without a document name refer to it. A text that stands for a value is called a literal there. Version 1.0 from 2004 differs in some places, and many processors still follow it.

## Whitespace

No operation removes whitespace on its own. A processor for XML documents does that before it looks at the literal, and `normalize_white_space` is the same step ([§&nbsp;4.3.6](https://www.w3.org/TR/xmlschema11-2/#rf-whiteSpace)).

| Literal | Result |
|---|---|
| A space before `42` as an `integer` | Refused, and accepted after `normalize_white_space` |
| A space before `a` as a `token` | Refused, because a `token` has no space at its ends ([§&nbsp;3.4.2](https://www.w3.org/TR/xmlschema11-2/#token)) |
| A space before `a` as an `anyURI` | Accepted, because any text is one ([§&nbsp;3.3.17.2](https://www.w3.org/TR/xmlschema11-2/#anyURI-lexical-representation)) |
| Two spaces between `NMTOKENS` | Refused, because one space separates two items ([§&nbsp;2.4.1.2](https://www.w3.org/TR/xmlschema11-2/#list-datatypes)) |

## Numbers

| Literal | Result |
|---|---|
| `+INF` as a `double` | Accepted, which is new in XSD 1.1 ([§&nbsp;3.3.5.2](https://www.w3.org/TR/xmlschema11-2/#sec-lex-double)) |
| `inf` as a `double` | Refused ([§&nbsp;3.3.5.2](https://www.w3.org/TR/xmlschema11-2/#sec-lex-double)) |
| `1e400` as a `double` | Read as `INF`, because a `double` is rounded ([§&nbsp;3.3.5.2](https://www.w3.org/TR/xmlschema11-2/#sec-lex-double)) |
| `1e3` as a `decimal` | Refused, because a `decimal` has no exponent ([§&nbsp;3.3.3.1](https://www.w3.org/TR/xmlschema11-2/#decimal-lexical-representation)) |
| `.5` and `5.` as a `decimal` | Accepted ([§&nbsp;3.3.3.1](https://www.w3.org/TR/xmlschema11-2/#decimal-lexical-representation)) |
| `0.10` as a `decimal` | Accepted, and written as `0.1` ([§&nbsp;3.3.3.1](https://www.w3.org/TR/xmlschema11-2/#decimal-lexical-representation)) |
| `1.0` as an `integer` | Refused, because an `integer` has no point ([§&nbsp;3.4.13.1](https://www.w3.org/TR/xmlschema11-2/#integer-lexical-representation)) |
| `-0` as an `unsignedByte` | Accepted, because its value is zero ([§&nbsp;3.4.24](https://www.w3.org/TR/xmlschema11-2/#unsignedByte)) |

A `decimal` and an `integer` can have any number of digits, and none is lost.

## Dates and times

| Literal | Result |
|---|---|
| `0000-01-01` | Accepted as the year before the year 1, which is new in XSD 1.1 ([§&nbsp;3.3.9](https://www.w3.org/TR/xmlschema11-2/#date)) |
| `12025-06-01` | Accepted, because a year can have more than four digits ([§&nbsp;3.3.9.2](https://www.w3.org/TR/xmlschema11-2/#date-lexical-mapping)) |
| `02025-06-01` | Refused, because such a year has no zero in front ([§&nbsp;3.3.9.2](https://www.w3.org/TR/xmlschema11-2/#date-lexical-mapping)) |
| `2002-02-30` | Refused, because that February has 28 days ([§&nbsp;3.3.9](https://www.w3.org/TR/xmlschema11-2/#date)) |
| `--02-29` as a `gMonthDay` | Accepted ([§&nbsp;3.3.12](https://www.w3.org/TR/xmlschema11-2/#gMonthDay)) |
| `--03--` as a `gMonth` | Refused. An error in XSD 1.0 had this form ([§&nbsp;3.3.14.2](https://www.w3.org/TR/xmlschema11-2/#gMonth-lexical-repr)) |
| `24:00:00` as a `time` | Read as `00:00:00` ([§&nbsp;3.3.8.2](https://www.w3.org/TR/xmlschema11-2/#time-lexical-mapping)) |
| `2002-01-01T24:00:00` | Read as the start of the next day ([§&nbsp;3.3.7.2](https://www.w3.org/TR/xmlschema11-2/#dateTime-lexical-mapping)) |
| `10:00:60` | Refused, because there are no leap seconds ([§&nbsp;3.3.8.2](https://www.w3.org/TR/xmlschema11-2/#time-lexical-mapping)) |
| `10:00:00+14:01` | Refused, because an offset is 14 hours at most ([§&nbsp;3.3.8.2](https://www.w3.org/TR/xmlschema11-2/#time-lexical-mapping)) |

The canonical text keeps the offset, so `13:00:00+01:00` stays as it is. XSD 1.0 converted it to UTC. The offsets `+00:00` and `-00:00` are written as `Z`.

## Durations

| Literal | Result |
|---|---|
| `PT36H` | Accepted, and written as `P1DT12H` ([§&nbsp;3.3.6.2](https://www.w3.org/TR/xmlschema11-2/#duration-lexical-space)) |
| `P1Y2M3DT` | Refused, because a time has to follow the `T` ([§&nbsp;3.3.6.2](https://www.w3.org/TR/xmlschema11-2/#duration-lexical-space)) |
| `PT.5S` and `PT1.S` | Refused, although the section [contradicts itself](#where-the-standard-contradicts-itself) |
| `P1M` as a `dayTimeDuration` | Refused ([§&nbsp;3.4.27](https://www.w3.org/TR/xmlschema11-2/#dayTimeDuration)) |

## Text, names and addresses

| Literal | Result |
|---|---|
| The character U+0001 in a `string` | Refused, because XML 1.0 can't hold it ([§&nbsp;3.3.1](https://www.w3.org/TR/xmlschema11-2/#string)) |
| `http://a b` and `%zz` as an `anyURI` | Accepted, because XSD 1.1 allows any text ([§&nbsp;3.3.17.2](https://www.w3.org/TR/xmlschema11-2/#anyURI-lexical-representation)) |
| `a·b` as an `NCName` | Accepted, by the names of XML 1.0, fifth edition ([§&nbsp;3.4.7](https://www.w3.org/TR/xmlschema11-2/#NCName)) |
| `german-de-1` as a `language` | Accepted, because only the form is checked ([§&nbsp;3.4.3](https://www.w3.org/TR/xmlschema11-2/#language)) |
| An empty text as `NMTOKENS` | Refused, because the list needs an item ([§&nbsp;3.4.5](https://www.w3.org/TR/xmlschema11-2/#NMTOKENS)) |
| `ex:a` as a `QName` | Accepted by `validate`. `parse` needs a `Context` with the prefix ([§&nbsp;3.3.18](https://www.w3.org/TR/xmlschema11-2/#QName)) |

To find out whether an address is a URI or an IRI, parse it with [`iri-rs`](https://crates.io/crates/iri-rs), a crate that I also write.

## Binary data

| Literal | Result |
|---|---|
| `0fb7` as `hexBinary` | Accepted, and written as `0FB7` ([§&nbsp;3.3.15.2](https://www.w3.org/TR/xmlschema11-2/#hexBinary-lexical-representation)) |
| `T Q = =` as `base64Binary` | Accepted, and written as `TQ==` ([§&nbsp;3.3.16.2](https://www.w3.org/TR/xmlschema11-2/#sec-lex-b64b)) |
| `TQ=` as `base64Binary` | Refused, because the padding isn't complete ([§&nbsp;3.3.16.2](https://www.w3.org/TR/xmlschema11-2/#sec-lex-b64b)) |
| `TR==` as `base64Binary` | Refused, because the `R` has bits that no byte uses ([§&nbsp;3.3.16.2](https://www.w3.org/TR/xmlschema11-2/#sec-lex-b64b)) |

## Comparing

`==` and `<` are the [equality](https://www.w3.org/TR/xmlschema11-2/#equality) and the [order](https://www.w3.org/TR/xmlschema11-2/#order) of the standard. The page on [the types](types.md#why-two-values-are-equal-or-not) explains what follows from that.

| Values | Result |
|---|---|
| `12:00:00Z`, `13:00:00+01:00` | Equal, because both are the same moment ([§&nbsp;3.3.8.1](https://www.w3.org/TR/xmlschema11-2/#time-value-space)) |
| `2` as a `byte`, `2.0` as a `decimal` | Equal, because both are decimals ([§&nbsp;2.2.2](https://www.w3.org/TR/xmlschema11-2/#equality)) |
| `1` as an `integer`, `1` as a `double` | Different, because their primitive datatypes differ ([§&nbsp;2.2.2](https://www.w3.org/TR/xmlschema11-2/#equality)) |
| `P1Y`, `P12M` | Equal ([§&nbsp;3.3.6.1](https://www.w3.org/TR/xmlschema11-2/#sec-vs-duration)) |
| `P1M`, `P30D` | No order, because months have different lengths ([§&nbsp;3.3.6.1](https://www.w3.org/TR/xmlschema11-2/#sec-vs-duration)) |
| `NaN`, `NaN` | Not equal, but identical ([§&nbsp;3.3.5.1](https://www.w3.org/TR/xmlschema11-2/#sec-vs-double)) |
| A time with an offset and one without | No order if they are within 14 hours of each other ([§&nbsp;3.3.7.1](https://www.w3.org/TR/xmlschema11-2/#dateTime-value-space)) |

## Your own datatypes

The regular expressions of XML Schema are a language of their own, defined in [appendix&nbsp;G](https://www.w3.org/TR/xmlschema11-2/#regexs).

| Definition | Result |
|---|---|
| The pattern `b+` | Refuses `abc`, because a pattern has to match the whole literal ([§&nbsp;4.3.4.4](https://www.w3.org/TR/xmlschema11-2/#pattern-validation-rules)) |
| The pattern `^b$` | Accepts only `^b$`, because `^` and `$` stand for themselves ([§&nbsp;G.3](https://www.w3.org/TR/xmlschema11-2/#regex-char-metachar)) |
| The pattern `\d` | Accepts `٣`, because `\d` is every decimal digit of Unicode ([§&nbsp;G.4.2.5](https://www.w3.org/TR/xmlschema11-2/#cces-mce)) |
| The pattern `(a)\1` | An error, because there are no back-references ([§&nbsp;G.4.2.1](https://www.w3.org/TR/xmlschema11-2/#cces-sce)) |
| `length` 2 on a `hexBinary` | Accepts `0FB7`, because it counts bytes ([§&nbsp;4.3.1](https://www.w3.org/TR/xmlschema11-2/#rf-length)) |
| `totalDigits` 3 on a `decimal` | Accepts `0012.30`, because zeros at the ends don't count ([§&nbsp;4.3.11](https://www.w3.org/TR/xmlschema11-2/#rf-totalDigits)) |
| `maxInclusive` 20 on a type that has 10 | An error, because a restriction can't allow more ([§&nbsp;4.3.7.4](https://www.w3.org/TR/xmlschema11-2/#maxInclusive-coss)) |
| A union of `integer` and `string` | Reads `1` as an `integer`, because that comes first ([§&nbsp;2.4.1.3](https://www.w3.org/TR/xmlschema11-2/#union-datatypes)) |

## Assertions

An assertion is a test in [XPath 2.0](https://www.w3.org/TR/xpath20/) with the functions of [XPath 2.0 Functions and Operators](https://www.w3.org/TR/xpath-functions/). [Section 3.13 of Part 1](https://www.w3.org/TR/xmlschema11-1/#cAssertions) leaves some choices to the processor.

- A mistake in the expression refuses the definition. A type error, as in `$value lt 'a'` on an `integer`, only shows when the test runs, and then the test is false.
- `matches($value, 'b+')` accepts `abc`, because the functions of XPath look for a match anywhere.
- The current time is that of the system clock, and the implicit time zone is UTC. A `Context` can set both.
- The only collation compares code points.
- A sum, a difference or a product of integers and decimals is exact. A quotient with endless digits is rounded to 38 digits, or to more if a decimal has more.
- A test that takes too many steps is reported as unsupported. It doesn't count as false.

## Limits

[Section 5.4](https://www.w3.org/TR/xmlschema11-2/#partial-implementation) allows limits, and asks for some minimums. If a value is beyond a limit, `parse` returns an error of the kind `Unsupported`, and never a rounded value. `validate` of a built-in datatype still decides whether the literal is valid.

| What | Limit | Minimum |
|---|---|---|
| Digits of a `decimal` | none | 16 |
| Year | an `i32` | 0 to 9999 |
| Digits of a second after the point | 9 | 3 |
| Months of a duration | 2^64 − 1 | 119,999 |
| Seconds of a duration | All digits together, without the point, up to 2^128 − 1 | 31,622,400 |

The other limits are for definitions and conversions, and `definition::Limits` changes some of them. Its documentation and that of [`error::Limit`](https://docs.rs/xsd-rs/latest/xsd_rs/error/enum.Limit.html) have the numbers.

## What the standard leaves open

[Appendix&nbsp;H.1](https://www.w3.org/TR/xmlschema11-2/#impl-def) lists what a processor has to document. The crate claims minimal conformance, independent of any host language, as [section 5.2](https://www.w3.org/TR/xmlschema11-2/#independent-impl) defines it.

- Characters and names are those of XML 1.0 (Fifth Edition) and Namespaces in XML 1.0 (Third Edition).
- The limits are those above.
- There is no primitive datatype and no facet beyond those of the standard.
- `\p{…}` in a pattern follows Unicode 16.0. A block that it doesn't know, as in `\p{IsX}`, stands for every character. `unknown_blocks` of a `Pattern` names such blocks, and a method of `Restriction` makes them stand for none.

## Where the standard contradicts itself

In the first four of these places, the standard disagrees with itself or with the test suite of the W3C. In the last one, nobody can follow its letter.

- [Section 3.3.12](https://www.w3.org/TR/xmlschema11-2/#gMonthDay) has a value for `--02-29`. The [algorithm in appendix E.3.2](https://www.w3.org/TR/xmlschema11-2/#sec-aux-functions) fills in the year 1, which has no such day. The crate fills in 1972.
- By one sentence of [section 3.3.6.1](https://www.w3.org/TR/xmlschema11-2/#sec-vs-duration), `P400Y` and `P146097D` would be the same. Their months and their seconds differ, so for the crate they are neither equal nor ordered.
- A production of [section 3.3.6.2](https://www.w3.org/TR/xmlschema11-2/#duration-lexical-space) allows `PT1.S` and `PT.5S`. The regular expressions of the same section and the test suite refuse them.
- By the wording of [appendix G](https://www.w3.org/TR/xmlschema11-2/#charclassexps), the range `[b-a]` is allowed and matches nothing. The test suite expects an error, and so did XSD 1.0.
- By its letter, [section 4.3.7](https://www.w3.org/TR/xmlschema11-2/#rf-maxInclusive) forbids a bound whose literals a pattern of the base type refuses. Nobody can decide that for every pattern, so the crate accepts such a bound.

The crate runs the test suites of the W3C for the datatypes and for XPath. Each case with another result is listed with the text that decides it, for the [datatypes](../tests/suites/xsdtests/expected-differences.md) and for [XPath](../src/xpath/tests/qt3/expected-differences.md).

## Where other processors differ

libxml2, Java and .NET follow XSD 1.0. The validator that comes with Java is Xerces. The versions are libxml2 2.15.4, Java 26, .NET 11, `oxsdatatypes` 0.2.5 and `purrdf-xsd` 5.1.5.

| Literal | Results |
|---|---|
| `+INF` as a `double` | `xsd-rs`, `oxsdatatypes` and `purrdf-xsd` accept it. libxml2, Java and .NET refuse it |
| `0000-01-01` as a `date` | The same three accept it, and the other three refuse it |
| `12025-06-01` as a `date` | .NET refuses it, and the others accept it |
| A space before `42` as an `integer` | libxml2, Java and .NET remove the space first and accept it. The Rust crates refuse it |
| `PT1.S` as a `duration` | `xsd-rs` and Java refuse it, and the others accept it |
| `--03--` as a `gMonth` | Java and .NET accept it, and the others refuse it |
| `http://a b` as an `anyURI` | .NET refuses it. libxml2, Java, `xsd-rs` and `purrdf-xsd` accept it |
| `%zz` as an `anyURI` | libxml2 and Java refuse it. .NET, `xsd-rs` and `purrdf-xsd` accept it |
| An `integer` with 40 digits | .NET and `oxsdatatypes` refuse it, and the others keep it |
| A `time` with 13 digits after the point | `oxsdatatypes` and `purrdf-xsd` keep all of them. `xsd-rs` accepts it in `validate`, and `parse` returns an error |
