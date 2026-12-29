# The built-in datatypes

The name, the base type and the fundamental facets of each datatype, from the sections of XSD 1.1 Part 2 that define them and from its appendix F.1. The tests compare the crate with this table.

| XSD name | `Datatype` variant | Base | Variety | Primitive | whiteSpace | ordered | bounded | cardinality | numeric |
|---|---|---|---|---|---|---|---|---|---|
| anySimpleType | `AnySimpleType` | (anyType) | absent | absent | none | none | none | none | none |
| anyAtomicType | `AnyAtomicType` | anySimpleType | atomic | absent | none | none | none | none | none |
| string | `String` | anyAtomicType | atomic | string | preserve | false | false | countably infinite | false |
| boolean | `Boolean` | anyAtomicType | atomic | boolean | collapse | false | false | finite | false |
| decimal | `Decimal` | anyAtomicType | atomic | decimal | collapse | total | false | countably infinite | true |
| float | `Float` | anyAtomicType | atomic | float | collapse | partial | true | finite | true |
| double | `Double` | anyAtomicType | atomic | double | collapse | partial | true | finite | true |
| duration | `Duration` | anyAtomicType | atomic | duration | collapse | partial | false | countably infinite | false |
| dateTime | `DateTime` | anyAtomicType | atomic | dateTime | collapse | partial | false | countably infinite | false |
| time | `Time` | anyAtomicType | atomic | time | collapse | partial | false | countably infinite | false |
| date | `Date` | anyAtomicType | atomic | date | collapse | partial | false | countably infinite | false |
| gYearMonth | `GYearMonth` | anyAtomicType | atomic | gYearMonth | collapse | partial | false | countably infinite | false |
| gYear | `GYear` | anyAtomicType | atomic | gYear | collapse | partial | false | countably infinite | false |
| gMonthDay | `GMonthDay` | anyAtomicType | atomic | gMonthDay | collapse | partial | false | countably infinite | false |
| gDay | `GDay` | anyAtomicType | atomic | gDay | collapse | partial | false | countably infinite | false |
| gMonth | `GMonth` | anyAtomicType | atomic | gMonth | collapse | partial | false | countably infinite | false |
| hexBinary | `HexBinary` | anyAtomicType | atomic | hexBinary | collapse | false | false | countably infinite | false |
| base64Binary | `Base64Binary` | anyAtomicType | atomic | base64Binary | collapse | false | false | countably infinite | false |
| anyURI | `AnyUri` | anyAtomicType | atomic | anyURI | collapse | false | false | countably infinite | false |
| QName | `QName` | anyAtomicType | atomic | QName | collapse | false | false | countably infinite | false |
| NOTATION | `Notation` | anyAtomicType | atomic | NOTATION | collapse | false | false | countably infinite | false |
| normalizedString | `NormalizedString` | string | atomic | string | replace | false | false | countably infinite | false |
| token | `Token` | normalizedString | atomic | string | collapse | false | false | countably infinite | false |
| language | `Language` | token | atomic | string | collapse | false | false | countably infinite | false |
| NMTOKEN | `NmToken` | token | atomic | string | collapse | false | false | countably infinite | false |
| NMTOKENS | `NmTokens` | anonymous list of NMTOKEN (reported as anySimpleType) | list | absent | collapse | false | false | countably infinite | false |
| Name | `Name` | token | atomic | string | collapse | false | false | countably infinite | false |
| NCName | `NcName` | Name | atomic | string | collapse | false | false | countably infinite | false |
| ID | `Id` | NCName | atomic | string | collapse | false | false | countably infinite | false |
| IDREF | `IdRef` | NCName | atomic | string | collapse | false | false | countably infinite | false |
| IDREFS | `IdRefs` | anonymous list of IDREF (reported as anySimpleType) | list | absent | collapse | false | false | countably infinite | false |
| ENTITY | `Entity` | NCName | atomic | string | collapse | false | false | countably infinite | false |
| ENTITIES | `Entities` | anonymous list of ENTITY (reported as anySimpleType) | list | absent | collapse | false | false | countably infinite | false |
| integer | `Integer` | decimal | atomic | decimal | collapse | total | false | countably infinite | true |
| nonPositiveInteger | `NonPositiveInteger` | integer | atomic | decimal | collapse | total | false | countably infinite | true |
| negativeInteger | `NegativeInteger` | nonPositiveInteger | atomic | decimal | collapse | total | false | countably infinite | true |
| long | `Long` | integer | atomic | decimal | collapse | total | true | finite | true |
| int | `Int` | long | atomic | decimal | collapse | total | true | finite | true |
| short | `Short` | int | atomic | decimal | collapse | total | true | finite | true |
| byte | `Byte` | short | atomic | decimal | collapse | total | true | finite | true |
| nonNegativeInteger | `NonNegativeInteger` | integer | atomic | decimal | collapse | total | false | countably infinite | true |
| unsignedLong | `UnsignedLong` | nonNegativeInteger | atomic | decimal | collapse | total | true | finite | true |
| unsignedInt | `UnsignedInt` | unsignedLong | atomic | decimal | collapse | total | true | finite | true |
| unsignedShort | `UnsignedShort` | unsignedInt | atomic | decimal | collapse | total | true | finite | true |
| unsignedByte | `UnsignedByte` | unsignedShort | atomic | decimal | collapse | total | true | finite | true |
| positiveInteger | `PositiveInteger` | nonNegativeInteger | atomic | decimal | collapse | total | false | countably infinite | true |
| yearMonthDuration | `YearMonthDuration` | duration | atomic | duration | collapse | partial | false | countably infinite | false |
| dayTimeDuration | `DayTimeDuration` | duration | atomic | duration | collapse | partial | false | countably infinite | false |
| dateTimeStamp | `DateTimeStamp` | dateTime | atomic | dateTime | collapse | partial | false | countably infinite | false |
