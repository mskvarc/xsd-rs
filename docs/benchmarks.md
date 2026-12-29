# Benchmarks

These are the times that `xsd-rs` and other libraries take to read, check and write the datatypes of XML Schema. They are nanoseconds for one text, unless a row says otherwise, and lower is better. The lowest time in each column is bold, together with every time within 5% of it.

**Results** · [Read](#read) · [Read by name](#read-with-a-datatype-that-you-learn-at-run-time) · [Check](#check) · [Write](#write) · [Refuse](#refuse) · [Compare](#compare) · [Definitions](#check-your-own-datatypes) · [Texts that I never tuned for](#texts-that-i-never-tuned-for) · [Where other libraries are faster](#where-other-libraries-are-faster) · [Long texts](#long-texts) · [Older x86 CPUs](#older-x86-cpus)\
**Method** · [Inputs](#inputs) · [Computers](#computers) · [How I measured](#how-i-measured) · [Libraries](#libraries) · [Run it yourself](#run-it-yourself)

## In short

`xsd-rs` has the lowest time for reading and checking almost every datatype, on both computers. Libraries made for one job are faster at writing short integers, floats and hexadecimal digits. Others also read a `boolean` faster and refuse many wrong texts sooner. [These cases](#where-other-libraries-are-faster) have their own section.

All of these libraries are quick. The slowest one here reads a thousand timestamps or prices in less than two milliseconds, so the difference matters only if you process a lot of them.

## Inputs

| Input | What it is |
|---|---|
| `dateTime`<br>24&nbsp;bytes | A time from 1970 to 2050. Three of five have a fraction, and seven of ten an offset |
| `date`<br>13&nbsp;bytes | A day of the same years, with or without an offset |
| `decimal`<br>7&nbsp;bytes | Up to six digits before the point and up to four after it, in some with a zero too many |
| `integer`<br>5&nbsp;bytes | One to nine digits |
| `double`<br>7&nbsp;bytes | A number of two to six digits. One in five has an exponent |
| `duration`<br>12&nbsp;bytes | Any mix of years, months, days, hours, minutes and seconds |
| `hexBinary`<br>48&nbsp;bytes | 16 to 32 bytes, half of them in small letters |
| `base64Binary`<br>33&nbsp;bytes | 16 to 32 bytes |
| A mix<br>15&nbsp;bytes | 13 datatypes in random order. 40% are `dateTime` and 20% `double` |

The lengths are averages. All of these are generated, with about 2,000 texts for each datatype. The other datatypes in the tables have texts of the same kind. Real texts have [a section of their own](#texts-that-i-never-tuned-for).

## Computers

The tables show an Intel Core i9-9980HK. It does nothing but benchmarks, and its clock is fixed at 2.4&nbsp;GHz. That keeps the times steady, but they are longer than in normal use.

Below each table you can open the same one for an Apple M3 Max. Compare the libraries with each other and not the two CPUs.

## Read

`xsd_rs::parse::<DateTime>(text)` returns a value of a Rust type.

Some libraries hold less than the standard allows or leave out a check. They are in these tables because people use them for the job, and the text above each table says what they leave out. The tables with the fastest other library only count those that do the same work.

### Dates and times

`iso8601-timestamp` doesn't check that the digits are digits, and it returns the instant without its offset. `speedate` refuses more than six digits after the point of a second. It ends at the year 9999, and so do `jiff`, `xsd` and `xsd-types`.

<!-- table: times read dateTime date -->

| Library | dateTime | date |
|---|--:|--:|
| **`xsd-rs`** | **31** | **20** |
| `iso8601-timestamp` | 56 | – |
| `speedate` | 59 | – |
| `jiff` | 77 | – |
| `purrdf-xsd` | 200 | 70 |
| `xsd-types` | 208 | 112 |
| `oxixml-xsd` | 238 | 97 |
| `oxsdatatypes` | 241 | 93 |
| `xsd` | 302 | 81 |

<details>
<summary>On the Apple M3 Max</summary>

| Library | dateTime | date |
|---|--:|--:|
| **`xsd-rs`** | **5.4** | **3.5** |
| `speedate` | 8.7 | – |
| `iso8601-timestamp` | 10 | – |
| `jiff` | 16 | – |
| `oxixml-xsd` | 58 | 23 |
| `oxsdatatypes` | 59 | 23 |
| `purrdf-xsd` | 63 | 20 |
| `xsd-types` | 82 | 42 |
| `xsd` | 94 | 26 |

</details>

<!-- /table -->

A `dateTimeStamp` always has an offset, so `chrono` can read it into its own type. It takes a year after 9999 only with a sign in front. `jiff` returns the instant without its offset here.

<!-- table: times read dateTimeStamp -->

| Library | dateTimeStamp |
|---|--:|
| **`xsd-rs`** | **38** |
| `speedate` | 68 |
| `iso8601-timestamp` | 69 |
| `chrono` | 74 |
| `jiff` | 91 |
| `purrdf-xsd` | 217 |
| `xsd-types` | 225 |

<details>
<summary>On the Apple M3 Max</summary>

| Library | dateTimeStamp |
|---|--:|
| **`xsd-rs`** | **5.3** |
| `speedate` | 9.2 |
| `iso8601-timestamp` | 12 |
| `chrono` | 12 |
| `jiff` | 17 |
| `purrdf-xsd` | 65 |
| `xsd-types` | 88 |

</details>

<!-- /table -->

### Numbers

A `decimal` or an `integer` can have any number of digits. `rust_decimal`, `xsd`, `oxsdatatypes` and `oxixml-xsd` limit one of them or both, and so do `core`, `lexical-core` and `atoi_simd`. `bigdecimal` and `purrdf-xsd` don't.

<!-- table: times read decimal -->

| Library | decimal |
|---|--:|
| **`xsd-rs`** | **27** |
| `xsd` | 36 |
| `rust_decimal` | 38 |
| `purrdf-xsd` | 71 |
| `oxixml-xsd` | 90 |
| `oxsdatatypes` | 94 |
| `bigdecimal` | 146 |
| `xsd-types` | 1,294 |

<details>
<summary>On the Apple M3 Max</summary>

| Library | decimal |
|---|--:|
| **`xsd-rs`** | **3.8** |
| `rust_decimal` | 5.1 |
| `xsd` | 5.2 |
| `purrdf-xsd` | 9.2 |
| `oxixml-xsd` | 12 |
| `oxsdatatypes` | 12 |
| `bigdecimal` | 63 |
| `xsd-types` | 529 |

</details>

<!-- /table -->

<!-- table: times read integer -->

| Library | integer |
|---|--:|
| **`xsd-rs`** | **15** |
| `oxixml-xsd` | 18 |
| `oxsdatatypes` | 18 |
| `lexical-core` | 18 |
| `atoi_simd` | 19 |
| `xsd` | 20 |
| Rust's `core` | 22 |
| `purrdf-xsd` | 54 |
| `num-bigint` | 68 |
| `xsd-types` | 84 |

<details>
<summary>On the Apple M3 Max</summary>

| Library | integer |
|---|--:|
| **`xsd-rs`** | **2.5** |
| `oxsdatatypes` | 3.1 |
| `oxixml-xsd` | 3.1 |
| Rust's `core` | 3.9 |
| `xsd` | 3.9 |
| `lexical-core` | 4.3 |
| `atoi_simd` | 4.4 |
| `purrdf-xsd` | 11 |
| `num-bigint` | 35 |
| `xsd-types` | 47 |

</details>

<!-- /table -->

<!-- table: times read double float -->

| Library | double | float |
|---|--:|--:|
| **`xsd-rs`** | **33** | **33** |
| `fast-float2` | 42 | 42 |
| `lexical-core` | 44 | 48 |
| Rust's `core` | 45 | 45 |
| `xsd` | 46 | 44 |
| `oxsdatatypes` | 46 | 46 |
| `purrdf-xsd` | 58 | 58 |
| `oxixml-xsd` | 73 | 77 |
| `xsd-types` | 86 | 85 |

<details>
<summary>On the Apple M3 Max</summary>

| Library | double | float |
|---|--:|--:|
| **`xsd-rs`** | **4.6** | **4.6** |
| `fast-float2` | 5.9 | 5.9 |
| `lexical-core` | 6.2 | 6.2 |
| Rust's `core` | 6.8 | 7.2 |
| `oxsdatatypes` | 7.1 | 7.1 |
| `xsd` | 7.1 | 7.2 |
| `purrdf-xsd` | 11 | 11 |
| `oxixml-xsd` | 16 | 17 |
| `xsd-types` | 17 | 18 |

</details>

<!-- /table -->

### Durations

`speedate` counts a year as 365 days and a month as 30. `jiff` limits each unit to 64 bits.

<!-- table: times read duration -->

| Library | duration |
|---|--:|
| **`xsd-rs`** | **58** |
| `speedate` | 90 |
| `jiff` | 119 |
| `tempora` | 166 |
| `xsd-types` | 235 |
| `purrdf-xsd` | 364 |
| `oxixml-xsd` | 944 |
| `oxsdatatypes` | 1,574 |

<details>
<summary>On the Apple M3 Max</summary>

| Library | duration |
|---|--:|
| `speedate` | **15** |
| **`xsd-rs`** | 16 |
| `jiff` | 27 |
| `tempora` | 33 |
| `xsd-types` | 58 |
| `purrdf-xsd` | 96 |
| `oxixml-xsd` | 235 |
| `oxsdatatypes` | 385 |

</details>

<!-- /table -->

### Binary data

The other crates for Base64 don't accept the single spaces that XML Schema allows between the characters.

<!-- table: times read hexBinary -->

| Library | hexBinary |
|---|--:|
| `faster-hex` | **25** |
| `const-hex` | **25** |
| **`xsd-rs`** | 33 |
| `hex-simd` | 39 |
| `purrdf-xsd` | 112 |
| `xsd-datatypes` | 365 |
| `xsd-types` | 769 |

<details>
<summary>On the Apple M3 Max</summary>

| Library | hexBinary |
|---|--:|
| `faster-hex` | **15** |
| **`xsd-rs`** | **15** |
| `const-hex` | **16** |
| `hex-simd` | 21 |
| `purrdf-xsd` | 27 |
| `xsd-datatypes` | 89 |
| `xsd-types` | 281 |

</details>

<!-- /table -->

<!-- table: times read base64Binary -->

| Library | base64Binary |
|---|--:|
| `base64-turbo` | **50** |
| `base64-simd` | 61 |
| **`xsd-rs`** | 65 |
| `data-encoding` | 79 |
| `base64` | 102 |
| `xsd-datatypes` | 489 |
| `xsd-types` | 793 |
| `purrdf-xsd` | 859 |

<details>
<summary>On the Apple M3 Max</summary>

| Library | base64Binary |
|---|--:|
| `base64-turbo` | **22** |
| `base64-simd` | 24 |
| **`xsd-rs`** | 27 |
| `data-encoding` | 32 |
| `base64` | 37 |
| `xsd-datatypes` | 168 |
| `xsd-types` | 279 |
| `purrdf-xsd` | 326 |

</details>

<!-- /table -->

### Every datatype

The last column has the fastest other library that does the same work. It leaves out `string`, `normalizedString` and `token`, because the libraries that I timed for them with a Rust type don't check the characters.

<!-- table: next read -->

|  | `xsd-rs` | Fastest other |
|---|--:|:--|
| `boolean` | 6.0 | **4.7**<br>`xsd` |
| `decimal` | **27** | 71<br>`purrdf-xsd` |
| `integer` | **15** | 54<br>`purrdf-xsd` |
| `long` | **16** | 23<br>`atoi_simd` |
| `int` | **17** | 21<br>`atoi_simd` |
| `short` | 15 | **12**<br>`atoi_simd` |
| `double` | **33** | 42<br>`fast-float2` |
| `float` | **33** | 42<br>`fast-float2` |
| `dateTime` | **31** | 200<br>`purrdf-xsd` |
| `date` | **20** | 70<br>`purrdf-xsd` |
| `time` | **31** | 104<br>`xsd` |
| `gYearMonth` | **20** | 36<br>`xsd` |
| `gYear` | **15** | 33<br>`xsd` |
| `gMonthDay` | **19** | **19**<br>`xsd` |
| `duration` | **58** | 166<br>`tempora` |
| `hexBinary` | 33 | **25**<br>`faster-hex` |
| `base64Binary` | **65** | 489<br>`xsd-datatypes` |
| `NCName` | **29** | 870<br>`xsd-types` |
| `language` | **30** | 116<br>`xsd-types` |
| `anyURI` | **30** | 125<br>`xsd-datatypes` |

<details>
<summary>On the Apple M3 Max</summary>

|  | `xsd-rs` | Fastest other |
|---|--:|:--|
| `boolean` | 1.4 | **1.1**<br>`oxixml-xsd` |
| `decimal` | **3.8** | 9.2<br>`purrdf-xsd` |
| `integer` | **2.5** | 11<br>`purrdf-xsd` |
| `long` | **2.8** | 4.6<br>`atoi_simd` |
| `int` | **2.7** | 3.5<br>`lexical-core` |
| `short` | **2.2** | 2.9<br>`lexical-core` |
| `double` | **4.6** | 5.9<br>`fast-float2` |
| `float` | **4.6** | 5.9<br>`fast-float2` |
| `dateTime` | **5.4** | 58<br>`oxixml-xsd` |
| `date` | **3.5** | 20<br>`purrdf-xsd` |
| `time` | **4.3** | 30<br>`xsd` |
| `gYearMonth` | **4.4** | 9.2<br>`xsd` |
| `gYear` | **2.6** | 8.3<br>`xsd` |
| `gMonthDay` | 4.1 | **3.2**<br>`xsd` |
| `duration` | **16** | 33<br>`tempora` |
| `hexBinary` | **15** | **15**<br>`faster-hex` |
| `base64Binary` | **27** | 168<br>`xsd-datatypes` |
| `NCName` | **20** | 269<br>`xsd-types` |
| `language` | **20** | 56<br>`xsd-types` |
| `anyURI` | **25** | 49<br>`xsd-datatypes` |

</details>

<!-- /table -->

## Read, with a datatype that you learn at run time

`Datatype::parse(text)` returns a `Value`. The libraries for XML and RDF have a call like it.

`xsd` and `xsd-types` have the same limits as above.

<!-- table: times read_run dateTime decimal -->

| Library | dateTime | decimal |
|---|--:|--:|
| **`xsd-rs`** | **42** | **42** |
| libxml2 (C) | 168 | 228 |
| `xsd-types` | 225 | 1,325 |
| `purrdf-xsd` | 242 | 69 |
| `xsd` | 316 | 65 |
| `xsd-datatypes` | 372 | 248 |
| `xsd-schema` | 443 | 76 |

<details>
<summary>On the Apple M3 Max</summary>

| Library | dateTime | decimal |
|---|--:|--:|
| **`xsd-rs`** | **7.0** | **5.3** |
| libxml2 (C) | 56 | 130 |
| `purrdf-xsd` | 79 | 13 |
| `xsd` | 96 | 13 |
| `xsd-types` | 100 | 541 |
| `xsd-datatypes` | 131 | 69 |
| `xsd-schema` | 182 | 20 |

</details>

<!-- /table -->

In a mix of datatypes, the CPU can't guess which one comes next. `oxsdatatypes` limits numbers and has no strings, so its strings were only copied.

<!-- table: times read_run mix -->

| Library | A mix |
|---|--:|
| **`xsd-rs`** | **48** |
| `oxsdatatypes` | 151 |
| `purrdf-xsd` | 172 |
| `xsd` | 204 |
| `xsd-schema` | 264 |
| `xsd-types` | 324 |

<details>
<summary>On the Apple M3 Max</summary>

| Library | A mix |
|---|--:|
| **`xsd-rs`** | **9.5** |
| `oxsdatatypes` | 33 |
| `purrdf-xsd` | 48 |
| `xsd` | 53 |
| `xsd-schema` | 98 |
| `xsd-types` | 116 |

</details>

<!-- /table -->

## Check

`Datatype::validate(text)` says whether a text is valid and builds no value. A library without such a call reads the text instead.

<!-- table: times check_run dateTime decimal -->

| Library | dateTime | decimal |
|---|--:|--:|
| **`xsd-rs`** | **27** | **19** |
| libxml2 (C) | 168 | 69 |
| Xerces (C++) | 206 | 98 |
| `xsd-types` | 233 | 1,325 |
| `purrdf-xsd` | 244 | 69 |
| `xsd` | 317 | 65 |
| `xsd-datatypes` | 375 | 248 |
| `xsd-schema` | 446 | 76 |

<details>
<summary>On the Apple M3 Max</summary>

| Library | dateTime | decimal |
|---|--:|--:|
| **`xsd-rs`** | **4.3** | **3.4** |
| libxml2 (C) | 55 | 14 |
| Xerces (C++) | 75 | 47 |
| `purrdf-xsd` | 78 | 13 |
| `xsd` | 95 | 13 |
| `xsd-types` | 100 | 539 |
| `xsd-datatypes` | 131 | 69 |
| `xsd-schema` | 184 | 20 |

</details>

<!-- /table -->

This table has more datatypes, with the fastest library that does the same work.

<!-- table: next check -->

|  | `xsd-rs` | Fastest other |
|---|--:|:--|
| `boolean` | **13** | 18<br>`purrdf-xsd` |
| `decimal` | **19** | 69<br>`purrdf-xsd` |
| `integer` | **18** | 68<br>`purrdf-xsd` |
| `int` | **21** | 33<br>`xsd` |
| `double` | **27** | 62<br>libxml2 (C) |
| `dateTime` | **27** | 168<br>libxml2 (C) |
| `date` | **19** | 88<br>`purrdf-xsd` |
| `time` | **28** | 97<br>libxml2 (C) |
| `gYear` | **15** | 42<br>`xsd` |
| `duration` | **51** | 171<br>libxml2 (C) |
| `hexBinary` | **14** | 88<br>libxml2 (C) |
| `base64Binary` | **32** | 128<br>`xsd-schema` |
| `string` | **16** | 54<br>`purrdf-xsd` |
| `token` | **18** | 113<br>`purrdf-xsd` |
| `NCName` | **20** | 123<br>`xsd-datatypes` |
| `NMTOKENS` | **22** | 957<br>libxml2 (C) |
| `anyURI` | **18** | 146<br>`purrdf-xsd` |

<details>
<summary>On the Apple M3 Max</summary>

|  | `xsd-rs` | Fastest other |
|---|--:|:--|
| `boolean` | **2.3** | 3.4<br>`xsd` |
| `decimal` | **3.4** | 13<br>`purrdf-xsd` |
| `integer` | **3.2** | 17<br>`purrdf-xsd` |
| `int` | **3.2** | 5.8<br>`xsd` |
| `double` | **4.1** | 15<br>`purrdf-xsd` |
| `dateTime` | **4.3** | 55<br>libxml2 (C) |
| `date` | **4.4** | 30<br>`purrdf-xsd` |
| `time` | **3.7** | 35<br>`xsd` |
| `gYear` | **2.7** | 13<br>`xsd` |
| `duration` | **13** | 50<br>libxml2 (C) |
| `hexBinary` | **3.9** | 30<br>`purrdf-xsd` |
| `base64Binary` | **5.7** | 49<br>`xsd-schema` |
| `string` | **3.6** | 25<br>`xsd-datatypes` |
| `token` | **3.8** | 40<br>`purrdf-xsd` |
| `NCName` | **5.3** | 17<br>`xsd-datatypes` |
| `NMTOKENS` | **5.6** | 273<br>libxml2 (C) |
| `anyURI` | **4.7** | 73<br>`purrdf-xsd` |

</details>

<!-- /table -->

If you know the datatype when you compile, `Lexical::<T>::new(text)` is faster for most datatypes.

## Write

`value.to_string()` returns a new `String` with the canonical text. On the i9, about 15 to 28&nbsp;ns of each time go into the memory for that `String`.

<!-- table: times write dateTime decimal -->

| Library | dateTime | decimal |
|---|--:|--:|
| **`xsd-rs`** | **72** | **60** |
| `speedate` | 197 | – |
| `xsd` | 360 | 128 |
| `xsd-types` | 420 | 882 |
| `purrdf-xsd` | 627 | 256 |
| `oxixml-xsd` | 1,325 | 617 |
| `oxsdatatypes` | 1,353 | 604 |

<details>
<summary>On the Apple M3 Max</summary>

| Library | dateTime | decimal |
|---|--:|--:|
| **`xsd-rs`** | **33** | **30** |
| `speedate` | 106 | – |
| `xsd` | 148 | 45 |
| `xsd-types` | 171 | 358 |
| `purrdf-xsd` | 217 | 93 |
| `oxixml-xsd` | 393 | 180 |
| `oxsdatatypes` | 404 | 177 |

</details>

<!-- /table -->

`ryu` and `zmij` write `1e21` where XML Schema has `1.0E21`.

<!-- table: times write double -->

| Library | double |
|---|--:|
| `zmij` | **69** |
| `lexical-core` | 78 |
| **`xsd-rs`** | 83 |
| `ryu` | 127 |
| `oxsdatatypes` | 186 |
| `xsd` | 193 |
| `xsd-types` | 259 |
| `purrdf-xsd` | 264 |
| `oxixml-xsd` | 292 |

<details>
<summary>On the Apple M3 Max</summary>

| Library | double |
|---|--:|
| `lexical-core` | **24** |
| `zmij` | 35 |
| **`xsd-rs`** | 40 |
| `ryu` | 48 |
| `oxsdatatypes` | 67 |
| `xsd` | 70 |
| `purrdf-xsd` | 95 |
| `oxixml-xsd` | 113 |
| `xsd-types` | 121 |

</details>

<!-- /table -->

This table has more datatypes, with the fastest library that does the same work.

<!-- table: next write -->

|  | `xsd-rs` | Fastest other |
|---|--:|:--|
| `boolean` | **15** | 33<br>`xsd` |
| `decimal` | **60** | 161<br>`bigdecimal` |
| `integer` | **55** | 72<br>`purrdf-xsd` |
| `long` | 43 | **36**<br>`lexical-core` |
| `int` | 37 | **29**<br>`lexical-core` |
| `double` | 83 | **69**<br>`zmij` |
| `float` | 86 | **62**<br>`zmij` |
| `dateTime` | **72** | 627<br>`purrdf-xsd` |
| `date` | **58** | 202<br>`purrdf-xsd` |
| `time` | **53** | 120<br>`xsd` |
| `duration` | **81** | 137<br>`tempora` |
| `hexBinary` | 42 | **21**<br>`const-hex` |
| `base64Binary` | **79** | 88<br>`purrdf-xsd` |
| `NCName` | 42 | **37**<br>`xsd-types` |

<details>
<summary>On the Apple M3 Max</summary>

|  | `xsd-rs` | Fastest other |
|---|--:|:--|
| `boolean` | **16** | 18<br>`xsd-types` |
| `decimal` | **30** | 77<br>`bigdecimal` |
| `integer` | **28** | 35<br>`purrdf-xsd` |
| `long` | 24 | **20**<br>`lexical-core` |
| `int` | 20 | **15**<br>`lexical-core` |
| `double` | 40 | **24**<br>`lexical-core` |
| `float` | 41 | **24**<br>`lexical-core` |
| `dateTime` | **33** | 217<br>`purrdf-xsd` |
| `date` | **25** | 98<br>`purrdf-xsd` |
| `time` | **27** | 65<br>`xsd` |
| `duration` | **35** | 41<br>`tempora` |
| `hexBinary` | 30 | **19**<br>`const-hex` |
| `base64Binary` | 39 | **34**<br>`purrdf-xsd` |
| `NCName` | 26 | **24**<br>`xsd-types` |

</details>

<!-- /table -->

`value.append_to(&mut text)` adds the canonical text to a `String` that you have already. For a `dateTime`, that takes `xsd-rs` 43&nbsp;ns on the i9 and 9.5&nbsp;ns on the M3 Max.

## Refuse

These texts have one wrong character in the middle, and the call is `Datatype::parse(text)`. The error of `xsd-rs` has the datatype and the reason, and the position if there is one. Most other libraries return less.

<!-- table: next refuse -->

|  | `xsd-rs` | Fastest other |
|---|--:|:--|
| `boolean` | 22 | **18**<br>`xsd` |
| `decimal` | 49 | **29**<br>`xsd-datatypes` |
| `integer` | 36 | **24**<br>`xsd-datatypes` |
| `double` | 50 | **47**<br>`xsd-datatypes` |
| `dateTime` | **59** | 68<br>`xsd-datatypes` |
| `date` | 51 | **34**<br>`xsd-datatypes` |
| `duration` | **77** | 94<br>`xsd-datatypes` |
| `hexBinary` | **30** | 35<br>`purrdf-xsd` |
| `NCName` | **26** | 94<br>`xsd-datatypes` |

<details>
<summary>On the Apple M3 Max</summary>

|  | `xsd-rs` | Fastest other |
|---|--:|:--|
| `boolean` | 7.6 | **3.6**<br>`xsd` |
| `decimal` | 9.6 | **4.0**<br>`xsd-datatypes` |
| `integer` | 8.2 | **3.9**<br>`xsd-datatypes` |
| `double` | 10 | **8.3**<br>`xsd-datatypes` |
| `dateTime` | **14** | 18<br>`xsd-datatypes` |
| `date` | 14 | **9.0**<br>`xsd-datatypes` |
| `duration` | 25 | **19**<br>`xsd-datatypes` |
| `hexBinary` | **7.2** | 31<br>`purrdf-xsd` |
| `NCName` | **7.8** | 14<br>`xsd-datatypes` |

</details>

<!-- /table -->

## Compare

<!-- table: next compare -->

|  | `xsd-rs` | Fastest other |
|---|--:|:--|
| `==` of `double` | **2.6** | **2.6**<br>`oxsdatatypes` |
| `==` of `dateTime` | 5.1 | **2.6**<br>`oxixml-xsd` |
| `==` of `duration` | 6.2 | **4.2**<br>`oxsdatatypes` |
| `<` of `dateTime` | 5.8 | **3.3**<br>`oxixml-xsd` |
| `<` of `duration` | **39** | 4,195<br>`oxsdatatypes` |

<details>
<summary>On the Apple M3 Max</summary>

|  | `xsd-rs` | Fastest other |
|---|--:|:--|
| `==` of `double` | **0.6** | **0.6**<br>`oxsdatatypes` |
| `==` of `dateTime` | 1.2 | **0.9**<br>`oxixml-xsd` |
| `==` of `duration` | 1.9 | **1.3**<br>`oxixml-xsd` |
| `<` of `dateTime` | 1.4 | **1.0**<br>`oxixml-xsd` |
| `<` of `duration` | **8.6** | 933<br>`oxixml-xsd` |

</details>

<!-- /table -->

Each pair is compared as XML Schema defines it, so two times with different offsets can be equal.

## Check your own datatypes

These are the times of `xsd-rs` for `validate` on a datatype that you defined. The check of the base type is included.

<!-- table: own definitions -->

|  | `validate` |
|---|--:|
| Three bounds on an `integer` | 54 |
| `fractionDigits` on a `decimal` | 60 |
| One of ten sizes, such as `XL` | 51 |
| The pattern `[A-Z]{2}[0-9]{5}` | 47 |
| `maxLength` on a `string` | 72 |
| The assertion `$value mod 2 = 0` | 80 |

<!-- /table -->

On the M3 Max they take about a third of that.

## Texts that I never tuned for

I used generated texts while I worked on the speed of `xsd-rs`, so they could favour it. These are real ones that I kept apart from that work.

- The times and measurements are from the [earthquakes of one month](https://earthquake.usgs.gov/earthquakes/feed/v1.0/csv.php), published by the U.S. Geological Survey.
- The place names, coordinates, populations and dates are from the [list of towns](https://download.geonames.org/export/dump/) of GeoNames.
- The certificates are the [root certificates of Mozilla](https://curl.se/docs/caextract.html), and the digests are SHA-256.
- The addresses are from the test suites of RDF projects.

<!-- table: next apart -->

|  | `xsd-rs` | Fastest other |
|---|--:|:--|
| Read a time | **22** | 194<br>`purrdf-xsd` |
| Read a measurement | **21** | 53<br>`purrdf-xsd` |
| Read a coordinate | **22** | 42<br>`purrdf-xsd` |
| Read a population | **11** | 48<br>`purrdf-xsd` |
| Read a date | **15** | 51<br>`purrdf-xsd` |
| Read a digest | 33 | **22**<br>`hex-simd` |
| Read a certificate | **283** | 17,930<br>`xsd-datatypes` |
| Check a time | **16** | 140<br>libxml2 (C) |
| Check a measurement | **16** | 59<br>`purrdf-xsd` |
| Check a place name | **17** | 62<br>`purrdf-xsd` |
| Check an address | **19** | 209<br>`purrdf-xsd` |
| Write a time | **64** | 550<br>`purrdf-xsd` |
| Write a measurement | **60** | 186<br>`bigdecimal` |
| Write a `double` | 85 | **58**<br>`zmij` |

<details>
<summary>On the Apple M3 Max</summary>

|  | `xsd-rs` | Fastest other |
|---|--:|:--|
| Read a time | **5.8** | 53<br>`oxsdatatypes` |
| Read a measurement | **4.3** | 10<br>`purrdf-xsd` |
| Read a coordinate | **4.2** | 10<br>`purrdf-xsd` |
| Read a population | **2.6** | 15<br>`purrdf-xsd` |
| Read a date | **3.8** | 17<br>`purrdf-xsd` |
| Read a digest | **15** | **14**<br>`hex-simd` |
| Read a certificate | **160** | 5,709<br>`xsd-datatypes` |
| Check a time | **3.7** | 46<br>libxml2 (C) |
| Check a measurement | **3.9** | 14<br>`purrdf-xsd` |
| Check a place name | **3.5** | 14<br>`purrdf-xsd` |
| Check an address | **5.4** | 97<br>`purrdf-xsd` |
| Write a time | **32** | 197<br>`purrdf-xsd` |
| Write a measurement | **29** | 86<br>`bigdecimal` |
| Write a `double` | 42 | **28**<br>`lexical-core` |

</details>

<!-- /table -->

## Where other libraries are faster

I timed 1,028 pairs of an operation and an input where another library does the same work. In 187 of them on the i9 and 167 on the M3 Max, another library was more than 5% faster. If you also count the libraries that do less, it was 342 and 296 of 1,130. These are the main cases.

<!-- table: lost faster -->

|  | `xsd-rs` | Fastest other |
|---|--:|:--|
| Read a `boolean` | 6.0 | **4.7**<br>`xsd` |
| Read a `short` | 15 | **12**<br>`atoi_simd` |
| Read a `hexBinary` | 33 | **25**<br>`faster-hex` |
| Write an `int` | 37 | **29**<br>`lexical-core` |
| Write a `long` | 43 | **36**<br>`lexical-core` |
| Write a `float` | 86 | **62**<br>`zmij` |
| Write a `double` | 83 | **69**<br>`zmij` |
| Write a `hexBinary` | 42 | **21**<br>`const-hex` |
| Append an `int` | 18 | **11**<br>`lexical-core` |
| Append a `hexBinary` | 13 | **8.0**<br>`const-hex` |
| Refuse a `boolean` | 20 | **4.6**<br>`xsd` |
| Refuse a `decimal` | 18 | **5.2**<br>`purrdf-xsd` |
| Refuse a `dateTime` | 15 | **7.8**<br>`oxsdatatypes` |
| `==` of `dateTime` | 5.1 | **2.6**<br>`oxixml-xsd` |
| Check a pattern | 47 | **42**<br>`regex` |

<details>
<summary>On the Apple M3 Max</summary>

|  | `xsd-rs` | Fastest other |
|---|--:|:--|
| Read a `boolean` | 1.4 | **1.1**<br>`oxixml-xsd` |
| Write an `int` | 20 | **15**<br>`lexical-core` |
| Write a `long` | 24 | **20**<br>`lexical-core` |
| Write a `float` | 41 | **24**<br>`lexical-core` |
| Write a `double` | 40 | **24**<br>`lexical-core` |
| Write a `hexBinary` | 30 | **19**<br>`const-hex` |
| Append an `int` | 4.4 | **2.6**<br>`lexical-core` |
| Append a `hexBinary` | 2.6 | **1.6**<br>`const-hex` |
| Append a `double` | 12 | **10**<br>`lexical-core` |
| Refuse a `boolean` | 4.5 | **1.1**<br>`oxixml-xsd` |
| Refuse a `decimal` | 3.3 | **1.6**<br>`purrdf-xsd` |
| Refuse a `dateTime` | 2.4 | **1.9**<br>`oxsdatatypes` |
| `==` of `dateTime` | 1.2 | **0.9**<br>`oxixml-xsd` |
| Check a pattern | 14 | **11**<br>`regex` |

</details>

<!-- /table -->

- The rows on refusing are for `xsd_rs::parse`. For a `decimal` and a `dateTime`, the mistake is in the first character.
- `xsd-rs` reads a wrong text twice. The first pass only finds out that something is wrong, and the second finds the place and the reason. If the first character is wrong, the second pass ends there.
- `xsd-rs` is made for `String`. A library that writes into an array of fixed size has less to do for a short number.

## Long texts

<!-- table: next long -->

|  | `xsd-rs` | Fastest other |
|---|--:|:--|
| `decimal`, 201&nbsp;bytes | **81** | 1,103<br>`bigdecimal` |
| `NCName`, 4&nbsp;KiB | **362** | 264,100<br>`xsd-types` |
| `anyURI`, 4&nbsp;KiB | **242** | 10,460<br>`xsd-datatypes` |
| Hex digits, 12&nbsp;KiB | **1,014** | **972**<br>`const-hex` |
| Base64, 8&nbsp;KiB | **1,228** | 109,300<br>`xsd-datatypes` |

<details>
<summary>On the Apple M3 Max</summary>

|  | `xsd-rs` | Fastest other |
|---|--:|:--|
| `decimal`, 201&nbsp;bytes | **32** | 462<br>`bigdecimal` |
| `NCName`, 4&nbsp;KiB | **210** | 81,260<br>`xsd-types` |
| `anyURI`, 4&nbsp;KiB | **114** | 2,580<br>`xsd-datatypes` |
| Hex digits, 12&nbsp;KiB | **372** | 400<br>`const-hex` |
| Base64, 8&nbsp;KiB | **765** | 37,200<br>`xsd-datatypes` |

</details>

<!-- /table -->

## Older x86 CPUs

`xsd-rs` picks the instructions when your program runs. These are its times on the i9 when the CPU reports only SSSE3 or SSE2. Those two columns come from a single run, so small differences in this table say nothing.

Most short texts use SSE2 on every CPU. Long names gain from AVX2.

<!-- table: own levels -->

|  | AVX2 | SSSE3 | SSE2 |
|---|--:|--:|--:|
| Read `decimal` | 27 | 23 | 23 |
| Read `dateTime` | 31 | 31 | 31 |
| Read hex digits | 33 | 33 | 33 |
| Read Base64 | 65 | 66 | 70 |
| Read `NCName` | 29 | 30 | 30 |
| Read a name of 64&nbsp;KiB | 6,284 | 8,905 | 10,660 |
| Write hex digits | 42 | 42 | 42 |
| Write Base64 | 79 | 106 | 91 |

<!-- /table -->

## How I measured

- All answers were compared before anything was timed. If one library refuses a text or reads it as another value, that text is left out for all. If that happens with more than a fifth of the texts, the library is left out.
- For each library I timed the fastest call that its documentation offers for the job.
- Each library is linked on its own for each operation, with fat LTO and one codegen unit. Everything is built with Rust 1.101.0 in release mode and without flags for a specific CPU.
- `lexical-core` and `atoi_simd` don't pick their instructions when the program runs. On the i9 I also built them for `x86-64-v3`, and the tables have the faster of the two times.
- libxml2 and Xerces come from the system. A call from Rust to C takes about a nanosecond. Xerces works on UTF-16, and its texts were converted before the measurement.
- The libraries take turns every two milliseconds. A time is the median of eight runs on the i9 and five on the M3 Max. For the real texts it is the median of two. On the i9, the runs have the functions of the program in six different orders.
- A second copy of the same code differed by less than 4.4% on the i9 and 2% on the M3 Max in nine of ten cases. I treat differences below 5% as a tie.
- I haven't timed the processors for Java and .NET.

## Libraries

I measured `xsd-rs` 1.0.0 on 29 December 2026 against these versions.

| Library | What it is |
|---|---|
| [`purrdf-xsd`](https://crates.io/crates/purrdf-xsd) 5.1.5 | The datatypes of an RDF toolkit |
| [`xsd-types`](https://crates.io/crates/xsd-types) 0.12.0 | The datatypes of XML Schema |
| [`xsd`](https://crates.io/crates/xsd) 0.5.0 | The datatypes of XML Schema |
| [`xsd-datatypes`](https://crates.io/crates/xsd-datatypes) 0.1.0-alpha.17 | The datatypes of XML Schema |
| [`oxsdatatypes`](https://crates.io/crates/oxsdatatypes) 0.2.5 | The datatypes of the Oxigraph database |
| [`oxixml-xsd`](https://crates.io/crates/oxixml-xsd) 0.1.3 | The datatypes of an XML toolkit |
| [`xsd-schema`](https://crates.io/crates/xsd-schema) 0.4.1 | A validator for XML Schema |
| [libxml2](https://gitlab.gnome.org/GNOME/libxml2) 2.15.4 | An XML library for C |
| [Xerces-C++](https://xerces.apache.org/xerces-c/) 3.3.0 | An XML library for C++ |
| [`jiff`](https://crates.io/crates/jiff) 1.1.1 | Dates and times |
| [`chrono`](https://crates.io/crates/chrono) 0.4.46 | Dates and times |
| [`speedate`](https://crates.io/crates/speedate) 0.19.0 | The date parser of Pydantic |
| [`iso8601-timestamp`](https://crates.io/crates/iso8601-timestamp) 0.4.0 | Timestamps |
| [`tempora`](https://crates.io/crates/tempora) 0.2.0 | Durations, a crate that I also write |
| [`rust_decimal`](https://crates.io/crates/rust_decimal) 1.43.0 | Decimals of 96 bits |
| [`bigdecimal`](https://crates.io/crates/bigdecimal) 0.4.11 | Decimals of any length |
| [`num-bigint`](https://crates.io/crates/num-bigint) 0.4.8 | Integers of any length |
| [`lexical-core`](https://crates.io/crates/lexical-core) 1.0.6 | Reads and writes numbers |
| [`atoi_simd`](https://crates.io/crates/atoi_simd) 0.18.1 | Reads integers |
| [`fast-float2`](https://crates.io/crates/fast-float2) 0.2.4 | Reads floats |
| [`itoa`](https://crates.io/crates/itoa) 1.0.19 | Writes integers |
| [`ryu`](https://crates.io/crates/ryu) 1.0.23 | Writes floats |
| [`zmij`](https://crates.io/crates/zmij) 1.0.23 | Writes floats |
| [`const-hex`](https://crates.io/crates/const-hex) 1.20.0 | Hexadecimal digits |
| [`faster-hex`](https://crates.io/crates/faster-hex) 2.2.0 | Hexadecimal digits |
| [`hex-simd`](https://crates.io/crates/hex-simd) 0.8.0 | Hexadecimal digits |
| [`base64-turbo`](https://crates.io/crates/base64-turbo) 0.7.0 | Base64 |
| [`base64-simd`](https://crates.io/crates/base64-simd) 0.8.0 | Base64, which `xsd-rs` also uses |
| [`base64`](https://crates.io/crates/base64) 0.23.1 | Base64 |
| [`data-encoding`](https://crates.io/crates/data-encoding) 2.12.0 | Base64 and other encodings |
| [`regex`](https://crates.io/crates/regex) 1.13.2 | Regular expressions |

## Run it yourself

```sh
cargo bench --bench cost -- --clock
```

This prints the times of `xsd-rs` alone, for checking, reading and writing. It compares only integers with the standard library and patterns with `regex`. Without `--clock`, it counts instructions instead of nanoseconds, which hardly depends on what else your computer is doing.

The tables come from a larger program that has all the libraries. It isn't published yet.
