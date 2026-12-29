# Sources of the test vectors

Each source is pinned. `fetch.sh` downloads all of them into a directory and compares them with `fetch.sha256`. A module of `import/` with the name of the source reads it and writes `vectors/SOURCE.jsonl` and `unread/SOURCE.txt`, the rows that are no vector with the reason for each. A line such as `TestLocalDate.java (216 rows)` stands for that many assertions of a file with the same reason. `candidates.rs` finds the rows of each source in a second and simpler way, and fails for one that is in neither file.

```sh
tests/corpus/fetch.sh "$XSD_CORPUS"
python3 -I tests/corpus/import/run.py "$XSD_CORPUS" tests/corpus
```

A source with expressions of XPath 2.0 also gets `expressions/SOURCE.jsonl`. The unit test `src/xpath/tests/corpus.rs` evaluates them. An assertion of `oxsdatatypes` or `jena` about an operation becomes the expression that means the same, as far as XPath has one. Tests of `elementpath` that need a node, a document, a schema or another version of XPath stay unread. Those that copy an example of XPath 2.0 or of Functions and Operators are never written to a file, because the W3C Document License allows no copy. Neither are those of `elementpath` that a comment attributes to W3C or that stand in `qt3tests` too, because that suite states no licence. `import/examples.py` prints both kinds, and the unit test evaluates them when `XSD_CORPUS` is set.

The scripts need Python 3.10 or later and nothing beside its standard library. `-I` keeps Python from loading code from the environment or the current directory, since the sources are files of other people. The second command writes the vectors of every source that is marked as stored. Nobody edits them by hand, and a test imports them again and compares the bytes. The vectors of the other sources are made when a test runs with `XSD_CORPUS` set, because their licence does not allow a copy or because they are too many.

`Written for` is the edition of XSD that the source follows. A dash stands for a source that is about numbers, dates or characters and not about XSD.

| Source | Content | Address | Version | SHA-256 | Licence | Written for | Stored |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `csvw` | CSV on the Web tests, datatypes and facets of columns | <https://github.com/w3c/csvw> | b3f461db0e | `11bf758c0b1d0de019c9d4d8c6eb19105de44b4efbceb44fe424285b9286a052` | W3C Document License | 1.1 | no, licence |
| `data-shapes` | SHACL tests, shapes for nodes and properties with datatypes and facets | <https://github.com/w3c/data-shapes> | 81ce3541fe | `a4bb3c9a956ecc21b1dd0228dea718be10fd06179d8223245b2c16b47213ded5` | [W3C Software and Document](licenses/w3c-software-and-document.txt) | 1.1 | yes |
| `dectest` | General Decimal Arithmetic tests, comparisons and conversions | <https://speleotrove.com/decimal/dectest.zip> | 2010-10-18 | `beb8cce558ea69794c78c3b0dc903670934437269cef25604ab37e6caaa68c9d` | none stated | - | no, licence |
| `dotnet` | `XmlConvert` tests of the .NET runtime | <https://github.com/dotnet/runtime> | fbef21b333 | `be8c8fc30036527f5158530c2610892d66740000ef801fa2a1a9b124cc1edcf9` | [MIT](licenses/dotnet.txt) | 1.0 | yes |
| `double-conversion` | 100,000 doubles and 10,000 floats with their shortest digits | <https://github.com/google/double-conversion> | 68baaf3a69 | `2e47e8f4ff429f394ef21d43db32355cd7f9972c233db77eb6f78939d8bf76be` | BSD-3-Clause | - | no, size |
| `elementpath` | datatypes, expressions of XPath and XSD patterns | <https://github.com/sissaschool/elementpath> | 62f1f7f586 | `c732f2d061ed032f29710ad209b4bb8ff3ae355cd8e1c14dd22164dc9c976768` | [MIT](licenses/elementpath.txt) | 1.0 and 1.1 | yes |
| `fxx` | numerals with their `f32` and `f64` bits | <https://github.com/nigeltao/parse-number-fxx-test-data> | 55d79b184b | `1fff74ff61e2f52c495625c17702b3ed3db599d197c4d9276cf18d09ef93c380` | Apache-2.0 | - | no, size |
| `iana` | language subtag registry of 2026-11-30, in the copy that CLDR keeps | <https://github.com/unicode-org/cldr> | cc6eb52a00 | `a73c979d214d8eda1937d0c901e36dbd6b3d96b19330a9f474cc30d041a9b35d` | Unicode-3.0 | - | no, size |
| `jena` | typed literals, casts, and the operators and functions of SPARQL that are those of XPath | <https://github.com/apache/jena> | 4ab7c5a1f2 | `2ee52a5ecb586e66b411234e97c0efec9fbd6110e4994163678bd1b81814703d` | [Apache-2.0](licenses/apache-2.0.txt), [notice](licenses/jena-notice.txt) | 1.0 | yes |
| `jing-trang` | `xsdtest.xml`, literals with equality, order and lengths | <https://github.com/relaxng/jing-trang> | 263a35a5e3 | `9b381c22d43ee7c620c7b3161c717eaf44d9e0a29e5ea77325b46284f4e0471a` | [BSD-3-Clause](licenses/jing-trang.txt) | 1.0 | yes |
| `libxml2` | patterns and schemas with their expected results | <https://github.com/GNOME/libxml2> | 83ef3a4651 | `13b513cd1971715b926d3938c72b1b68390938b3515b3e51d154831ece1ef6a1` | [MIT](licenses/libxml2.txt) | 1.0 | yes |
| `oxsdatatypes` | dates, durations, decimals and doubles, and the operators of XPath on them | <https://github.com/oxigraph/oxigraph> | 9f49c79890 | `9a3704c0e082a163cb5261b72ef26dfd20f0f871a651d4b83adfd57ccd60e2df` | [Apache-2.0](licenses/apache-2.0.txt) | 1.1 | yes |
| `pyxb` | one test file for each datatype | <https://github.com/pabigot/pyxb> | 5ee5ba54c9 | `7f6ab814344a19f1f9c1b0061d9ea71fb86ddbcb37f43a4f3a6c6150e5a5a7c4` | [Apache-2.0](licenses/apache-2.0.txt), [notice](licenses/pyxb-notice.txt) | 1.0 | yes |
| `rdf-literal-js` | literals and JavaScript values | <https://github.com/rubensworks/rdf-literal.js> | 173852fa3e | `ebe654cf4b09739973c4c80caff988a3deffc814e86620e45d5002918a0798b8` | [MIT](licenses/rdf-literal-js.txt) | 1.1 | yes |
| `rdf-tests` | RDF entailment of datatypes, and the casts of SPARQL 1.0 | <https://github.com/w3c/rdf-tests> | d50a26826f | `586800507ed7c5c527c478fa49063fcb9afb416a045f155cd39401a69faaeb04` | [W3C 3-clause BSD](licenses/rdf-tests.txt) | 1.1 | yes |
| `rdf-validate-datatype` | a table of valid and invalid literals | <https://github.com/zazuko/rdf-validate-datatype> | aca8e82daa | `ecbe14257b0533a3d64970f94c22e288a6abd3befc50da72564435440ee7b7a0` | [MIT](licenses/rdf-validate-datatype.txt) | 1.1 | yes |
| `rdf-xsd` | dates, durations, integers, binaries and URIs in Ruby | <https://github.com/ruby-rdf/rdf-xsd> | e55b14b7f5 | `40398b644b1484cbcba5c6b2c694133a1db529afb5c38ecd9355edec7563ed1b` | [Unlicense](licenses/rdf-xsd.txt) | 1.0 | yes |
| `rdf4j` | `XMLDatatypeUtilTest` of Eclipse RDF4J | <https://github.com/eclipse-rdf4j/rdf4j> | 35f0512fce | `f266b0e9796176fe3ea90231bcbd7e7bc3e1c0a1bf68886c48227b5d984cca3b` | [BSD-3-Clause](licenses/rdf4j.txt) | 1.0 | yes |
| `rdflib` | ill-typed literals, literals with and without a Python value, and special doubles | <https://github.com/RDFLib/rdflib> | d2082b06cb | `16fbaf040d3a0dec8c88dc1aee92b25751c1f5f5cefa36ac73909d875802f925` | [BSD-3-Clause](licenses/rdflib.txt) | 1.1 | yes |
| `shexTest` | ShEx validation of built-in datatypes and facets | <https://github.com/shexSpec/shexTest> | 1d01117871 | `e3857197f4f51e9271640bfddcb0a7cee1a23b470c1164d7cb2ad9eb793f1333` | [W3C Software and Document](licenses/w3c-software-and-document.txt) | 1.0 and 1.1 | yes |
| `spec` | the literals and the comparisons that Part 2 and Functions and Operators write as examples | <https://www.w3.org/TR/xmlschema11-2/> and three more | 2010 to 2012 | `42305c9e53d2fe7a86e4e24c3d74dc5f6ff006fde5c95145fc756608718a8d3a` | W3C Document License | 1.1 | no, licence |
| `threetenbp` | dates and times of the ThreeTen backport | <https://github.com/ThreeTen/threetenbp> | 01754f00b5 | `4b1425e260e925bdd12463bac4df3bf23e635ad121a9becd91430b93f4e8465d` | [BSD-3-Clause](licenses/threetenbp.txt) | - | yes |
| `ucd` | blocks and general categories of Unicode 16.0.0 | <https://www.unicode.org/Public/16.0.0/ucd/> | 16.0.0 | `79a867a1e390f281cac93f55947c7080be374b2423a6b2b459cb8fc5174f9d24` | Unicode-3.0 | - | no, size |
| `xerces-c` | `XSValueTest.cpp`, validity and canonical forms | <https://github.com/apache/xerces-c> | 84e9231a80 | `9d32de2a32eda7e94fe4e6853670bc5283e007506c4de06fa509513bb46a3caa` | [Apache-2.0](licenses/apache-2.0.txt), [notice](licenses/xerces-c-notice.txt) | 1.0 | yes |
| `xerces-j` | canonical dates and the `gMonth` of JAXP | <https://github.com/apache/xerces-j> | 8de5faa788 | `7467ad7903d561504b7225962402d364063b64c5b326edea95e12ee14860d3da` | [Apache-2.0](licenses/apache-2.0.txt), [notice](licenses/xerces-j-notice.txt) | 1.0 | yes |
| `xmlschema` | built-in datatypes, simple types and facets | <https://github.com/sissaschool/xmlschema> | 627c179541 | `917e7afc90bf07126e02ab3bb3f7f2eb242e953d42c16dc1f6b8bdde8dd3d797` | [MIT](licenses/xmlschema.txt) | 1.0 and 1.1 | yes |
| `xmlts` | names and characters in the XML conformance suite | <https://www.w3.org/XML/Test/xmlts20130923.tar.gz> | 2013-09-23 | `f1619a5d9537dad84b545a6ce4186d97e831b7d1b6839aa4d5009f0833d26543` | none stated | - | no, licence |
| `xsdata` | dates, times, durations and periods | <https://github.com/tefra/xsdata> | 282a164f20 | `8ac417a753bd9b2cc257e3f8c35effcdde0e4bf922e7894974fff8d747919dc2` | [MIT](licenses/xsdata.txt) | 1.0 and 1.1 | yes |
| `xsd-rs` | vectors written for this crate, each named after its rule | `import/xsd_rs.py` | - | - | that of the crate | 1.1 | yes |

`data-shapes` and `shexTest` are W3C material. `vectors/data-shapes.jsonl` includes material derived from the [SHACL test suite](https://w3c.github.io/data-shapes/data-shapes-test-suite/), and `vectors/shexTest.jsonl` material derived from [shexTest](https://github.com/shexSpec/shexTest). Copyright © 2026 W3C® (MIT, ERCIM, Keio, Beihang).

A test compares each licence below `licenses/` with the one in its source. `fetch.sh` takes single files from five repositories, and their licences stand at these addresses.

| Source | Address of the licence |
| --- | --- |
| `dotnet` | <https://github.com/dotnet/runtime/blob/fbef21b333/LICENSE.TXT> |
| `jena` | <https://github.com/apache/jena/blob/4ab7c5a1f2/LICENSE> and <https://github.com/apache/jena/blob/4ab7c5a1f2/NOTICE> |
| `oxsdatatypes` | <https://github.com/oxigraph/oxigraph/blob/9f49c79890/LICENSE-APACHE> |
| `rdf4j` | <https://github.com/eclipse-rdf4j/rdf4j/blob/35f0512fce/LICENSE> |
| `xerces-c` | <https://github.com/apache/xerces-c/blob/84e9231a80/NOTICE> |

The version of `ucd` is the one of the general categories in the crate `regex`, which matches the patterns, and `src/regular_expression/blocks/table.rs` is written from the same `Blocks.txt`. A newer version would have characters that the crate does not know in their category. So it changes here when a new release of `regex-syntax` changes it, together with that table.

The rulings quote the standards of `spec`, and `citations.rs` looks up each quotation there.

## Read without an import

| Source | Address | Version | SHA-256 | Licence | Read by |
| --- | --- | --- | --- | --- | --- |
| `qt3tests` | <https://github.com/w3c/qt3tests> | 201a6e4669 | `ff78682c1a724fb055638eaab5b9607fe86f4513113694fdc55731af131607c3` | none stated | `tests/suites/qt3.rs`, as a whole suite |
| `xsdtests` | <https://github.com/w3c/xsdtests> | 7bc3365c65 | `715afa5d4710395ad38d8ed56f22c1e9fc781d4fbe9689e6aade9b0b6f043420` | W3C Document Notice | `tests/suites/xsdtests.rs`, as a whole suite |
