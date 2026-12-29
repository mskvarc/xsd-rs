# Cases of the XPath suite with another result than the evaluator

Each row is a case that the evaluator does not pass, although it runs. The last column has the text that decides it, from XQuery 1.0 and XPath 2.0 Functions and Operators (Second Edition), XPath 2.0 (Second Edition) or XSD 1.1 Part 1 or Part 2. `src/xpath/tests/qt3.rs` reads the table. It fails for a row whose case passes, and for a quotation that none of the four documents has.

- Six cases ask whether a year beyond the range of the crate can be cast. XPath alone would let a processor answer that it cannot. An assertion decides about the validity of a value, though, and XSD forbids a processor to call a value invalid because it is beyond the range of that processor. So the evaluator reports the limit and does not call the cast impossible.
- Four cases expect that 768,614,336,404,564,651 years are beyond the implementation. The number of months fits 64 bits without a sign, which the crate has.
- One case expects that the sum of 768,614,336,404,564,650 years and one year is beyond the implementation, for the same reason.
- Two cases expect that an `xs:double` becomes the nearest `xs:float`. The standard cuts the mantissa off.
- Two cases expect that `fn:max` and `fn:min` leave an `xs:anyURI` as it is where no string is present, which later versions of the functions do.
- Two cases ask for the normalization form `FULLY-NORMALIZED`. The suite has each of them a second time, with the error of an implementation that leaves the form out, and no implementation can pass both.
- Two cases have a carriage return in a string literal and expect that it stays one. XPath 3.0 changed that, and in XPath 2.0 it becomes a line feed before the expression is read. In `cbcl-codepoints-to-string-027` the literal is the expected value, which the suite writes as an expression. What the function gives there is right.
- Two cases have the letters of Unicode before version 7.0. Since then U+037F is the upper-case form of U+03F3.
- Three cases expect that the wildcard leaves out the carriage return, as in XPath 3.0. In XPath 2.0 it leaves out the line feed alone.
- Two cases repeat a character more often than the compiled form of a regular expression has room for.
- Four cases ask for a collection. In an assertion the default collection is empty, and there is no other one. The standard has the error `FODC0004` for that, and the suite wants the one of a missing default collection.

| Test set | Case | The suite expects | The evaluator gives | Rule | Text of the standard |
| --- | --- | --- | --- | --- | --- |
| `prod-CastableExpr` | `cbcl-castable-date-001` | false | limit | AST-7 | When the datatype validity of a value or literal is uncertain because it exceeds the capacity of a partial implementation, the literal or value must not be treated as invalid |
| `prod-CastableExpr` | `cbcl-castable-date-002` | false | limit | AST-7 | When the datatype validity of a value or literal is uncertain because it exceeds the capacity of a partial implementation, the literal or value must not be treated as invalid |
| `prod-CastableExpr` | `cbcl-castable-dateTime-001` | false | limit | AST-7 | When the datatype validity of a value or literal is uncertain because it exceeds the capacity of a partial implementation, the literal or value must not be treated as invalid |
| `prod-CastableExpr` | `cbcl-castable-dateTime-002` | false | limit | AST-7 | When the datatype validity of a value or literal is uncertain because it exceeds the capacity of a partial implementation, the literal or value must not be treated as invalid |
| `prod-CastableExpr` | `cbcl-castable-gYear-001` | false | limit | AST-7 | When the datatype validity of a value or literal is uncertain because it exceeds the capacity of a partial implementation, the literal or value must not be treated as invalid |
| `prod-CastableExpr` | `cbcl-castable-gYearMonth-001` | false | limit | AST-7 | When the datatype validity of a value or literal is uncertain because it exceeds the capacity of a partial implementation, the literal or value must not be treated as invalid |
| `prod-CastableExpr` | `cbcl-castable-duration-001` | false | true | DUR-17 | In casting to a duration value, if the value is too large or too small to be represented by the implementation, error [err:FODT0002] is raised. |
| `prod-CastableExpr` | `cbcl-castable-duration-002` | false | true | DUR-17 | In casting to a duration value, if the value is too large or too small to be represented by the implementation, error [err:FODT0002] is raised. |
| `prod-CastableExpr` | `cbcl-castable-yearMonthDuration-001` | false | true | DUR-17 | In casting to a duration value, if the value is too large or too small to be represented by the implementation, error [err:FODT0002] is raised. |
| `prod-CastableExpr` | `cbcl-castable-yearMonthDuration-002` | false | true | DUR-17 | In casting to a duration value, if the value is too large or too small to be represented by the implementation, error [err:FODT0002] is raised. |
| `fn-avg` | `cbcl-avg-003` | FODT0002 | P384307168202282325Y6M | DUR-17 | If a processor limits the number of digits allowed in the representation of xs:integer and xs:decimal then overflow and underflow situations can arise when it tries to execute the functions in 10.6 Arithmetic Operators on Durations. |
| `prod-CastExpr` | `CastAs206` | -0.00175 | -0.0017499999 | XP-28 | This is integer division (in effect, the binary value of the mantissa is truncated on the right). |
| `fn-floor` | `fn-floor-float-6` | -12345679 | -12345678 | XP-28 | This is integer division (in effect, the binary value of the mantissa is truncated on the right). |
| `fn-max` | `fn-max-17` | xs:anyURI | xs:string | XP-41 | Values of type xs:anyURI are cast to xs:string |
| `fn-min` | `fn-min-17` | xs:anyURI | xs:string | XP-41 | Values of type xs:anyURI are cast to xs:string |
| `fn-normalize-unicode` | `cbcl-fn-normalize-unicode-001` | value | FOCH0003 | XP-34 | If the effective value of the $normalizationForm is other than one of the values supported by the implementation, then an error is raised [err:FOCH0003]. |
| `fn-normalize-unicode` | `cbcl-fn-normalize-unicode-006` | value | FOCH0003 | XP-34 | If the effective value of the $normalizationForm is other than one of the values supported by the implementation, then an error is raised [err:FOCH0003]. |
| `misc-XMLEdition` | `line-ending-P002` | true | false | XP-1 | The XPath processor must behave as if it normalized all line breaks on input, before parsing. |
| `fn-codepoints-to-string` | `cbcl-codepoints-to-string-027` | value | another value | XP-1 | The XPath processor must behave as if it normalized all line breaks on input, before parsing. |
| `fn-lower-case` | `fn-lower-case-19` | value | another value | XP-34 | Returns the value of $arg after translating every character to its lower-case correspondent as defined in the appropriate case mappings section in the Unicode standard |
| `fn-upper-case` | `fn-upper-case-19` | value | another value | XP-34 | Returns the value of $arg after translating every character to its upper-case correspondent as defined in the appropriate case mappings section in the Unicode standard |
| `fn-matches` | `fn-matches-45` | false | true | XP-35 | If the s flag is not specified, the meta-character . matches any character except a newline (#x0A) character. |
| `fn-replace` | `fn-replace-43` | value | another value | XP-35 | If the s flag is not specified, the meta-character . matches any character except a newline (#x0A) character. |
| `fn-tokenize` | `fn-tokenize-34` | value | another value | XP-35 | If the s flag is not specified, the meta-character . matches any character except a newline (#x0A) character. |
| `fn-matches` | `cbcl-matches-004` | false or FORX0002 | limit | RX-19 | For example, limitations may exist on the maximum numbers or sizes of various objects. |
| `fn-matches` | `cbcl-matches-038` | false | limit | RX-19 | For example, limitations may exist on the maximum numbers or sizes of various objects. |
| `fn-collection` | `fn-collection-2` | FODC0002 | FODC0004 | XP-40 | If Available collections provides no mapping for the string, an error is raised [err:FODC0004]. |
| `fn-collection` | `collection-900` | FODC0002 | FODC0004 | XP-40 | If Available collections provides no mapping for the string, an error is raised [err:FODC0004]. |
| `fn-collection` | `collection-901` | FODC0002 | () | XP-40 | The default collection is the empty sequence. |
| `fn-collection` | `collection-903` | FODC0002 | () | XP-40 | The default collection is the empty sequence. |
